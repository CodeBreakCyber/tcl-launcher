//! Descargas por http y https con cifrado moderno (TLS 1.2 y 1.3), sin usar la biblioteca de 2010 que trae la TV.
use alloc::{format, string::String, sync::Arc, vec::Vec};
use core::ffi::*;
use core::ptr::{null, null_mut};
use core::time::Duration;
use rustls::client::{ClientConfig, UnbufferedClientConnection};
use rustls::pki_types::{ServerName, UnixTime};
use rustls::unbuffered::{ConnectionState, UnbufferedStatus};

#[repr(C)]
struct Direccion {
    flags: c_int,
    familia: c_int,
    tipo: c_int,
    protocolo: c_int,
    largo: u32,
    #[cfg(target_arch = "mips")]
    dir: *const c_void,
    #[cfg(target_arch = "mips")]
    nombre: *const c_char,
    #[cfg(not(target_arch = "mips"))]
    dir: *const c_void,
    #[cfg(not(target_arch = "mips"))]
    nombre: *const c_char,
    sigue: *mut Direccion,
}
extern "C" {
    fn getaddrinfo(n: *const c_char, s: *const c_char, h: *const Direccion, r: *mut *mut Direccion) -> c_int;
    fn freeaddrinfo(r: *mut Direccion);
    fn socket(f: c_int, t: c_int, p: c_int) -> c_int;
    fn connect(s: c_int, d: *const c_void, l: u32) -> c_int;
    fn setsockopt(s: c_int, n: c_int, o: c_int, v: *const c_void, l: u32) -> c_int;
    fn send(s: c_int, b: *const c_void, n: usize, f: c_int) -> isize;
    fn recv(s: c_int, b: *mut c_void, n: usize, f: c_int) -> isize;
    #[link_name = "close"]
    fn cierra(s: c_int) -> c_int;
    fn time(t: *mut c_long) -> c_long;
}
// Los números de Linux cambian en MIPS.
#[cfg(target_arch = "mips")]
const NUM: (c_int, c_int, c_int, c_int) = (2, 0xffff, 0x1006, 0x1005);
#[cfg(not(target_arch = "mips"))]
const NUM: (c_int, c_int, c_int, c_int) = (1, 1, 20, 21);
const SIN_SENAL: c_int = 0x4000;
/// Lo más que puede ocupar una lista de canal.
const TOPE: usize = 2 << 20;
/// En qué paso falló la última conexión, para el registro: 1 nombre, 2 conectar, 3 mandar, 4 recibir, 5 cifrado.
pub static PASO: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);
fn paso(n: i32) {
    PASO.store(n, core::sync::atomic::Ordering::Relaxed)
}

/// Motivo del último fallo de cifrado.
pub static MOTIVO: core::sync::atomic::AtomicPtr<String> = core::sync::atomic::AtomicPtr::new(null_mut());
fn fallo(e: &rustls::Error) {
    paso(5);
    let n = alloc::boxed::Box::into_raw(alloc::boxed::Box::new(format!("{e:?}")));
    let v = MOTIVO.swap(n, core::sync::atomic::Ordering::Relaxed);
    if !v.is_null() {
        unsafe { drop(alloc::boxed::Box::from_raw(v)) }
    }
}
#[derive(Debug)]
struct Reloj;
impl rustls::time_provider::TimeProvider for Reloj {
    fn current_time(&self) -> Option<UnixTime> {
        Some(UnixTime::since_unix_epoch(Duration::from_secs(unsafe { time(null_mut()) } as u64)))
    }
}
struct Enchufe(c_int);
impl Drop for Enchufe {
    fn drop(&mut self) {
        unsafe {
            cierra(self.0);
        }
    }
}
impl Enchufe {
    fn abre(host: &str, puerto: u16) -> Option<Enchufe> {
        unsafe {
            let (n, p) = (format!("{host}\0"), format!("{puerto}\0"));
            let pide = Direccion {
                flags: 0,
                familia: 2,
                tipo: NUM.0,
                protocolo: 0,
                largo: 0,
                dir: null(),
                nombre: null(),
                sigue: null_mut(),
            };
            let mut r = null_mut();
            if getaddrinfo(n.as_ptr() as _, p.as_ptr() as _, &pide, &mut r) != 0 {
                paso(1);
                return None;
            }
            let mut a = r;
            let mut listo = None;
            while !a.is_null() && listo.is_none() {
                let e = Enchufe(socket((*a).familia, (*a).tipo, (*a).protocolo));
                if e.0 >= 0 {
                    let t: [c_long; 2] = [8, 0];
                    for o in [NUM.2, NUM.3] {
                        setsockopt(e.0, NUM.1, o, t.as_ptr() as _, size_of_val(&t) as u32);
                    }
                    if connect(e.0, (*a).dir, (*a).largo) == 0 {
                        listo = Some(e)
                    }
                }
                a = (*a).sigue
            }
            freeaddrinfo(r);
            if listo.is_none() {
                paso(2)
            }
            listo
        }
    }
    fn manda(&self, mut b: &[u8]) -> Option<()> {
        while !b.is_empty() {
            let n = unsafe { send(self.0, b.as_ptr() as _, b.len(), SIN_SENAL) };
            if n <= 0 {
                paso(3);
                return None;
            }
            b = &b[n as usize..]
        }
        Some(())
    }
    /// Añade lo que llegue a `b`. `Some(0)`: el otro lado cerró.
    fn recibe(&self, b: &mut Vec<u8>) -> Option<usize> {
        let l = b.len();
        b.resize(l + 16384, 0);
        let n = unsafe { recv(self.0, b[l..].as_mut_ptr() as _, 16384, 0) };
        b.truncate(l + n.max(0) as usize);
        if n < 0 {
            paso(4)
        }
        (n >= 0).then_some(n as usize)
    }
}
struct Cifrada {
    c: UnbufferedClientConnection,
    llega: Vec<u8>,
}
/// Una conexión abierta con un servidor; se reutiliza mientras el servidor quiera.
struct Conexion {
    e: Enchufe,
    t: Option<Cifrada>,
    host: String,
    puerto: u16,
    sobra: Vec<u8>,
}
impl Conexion {
    fn abre(conf: &Arc<ClientConfig>, seguro: bool, host: &str, puerto: u16) -> Option<Conexion> {
        let e = Enchufe::abre(host, puerto)?;
        let t = if seguro {
            let n = ServerName::try_from(String::from(host)).ok()?;
            Some(Cifrada { c: UnbufferedClientConnection::new(conf.clone(), n).ok()?, llega: Vec::new() })
        } else {
            None
        };
        Some(Conexion { e, t, host: host.into(), puerto, sobra: Vec::new() })
    }
    /// Mueve la conversación cifrada: manda `pide` si hay y deja lo descifrado en `sobra`.
    /// Con `pide`, vuelve al haberlo mandado; sin él, en cuanto llega algo. `Some(false)`: cerraron.
    fn cifra(&mut self, mut pide: Option<&[u8]>) -> Option<bool> {
        let t = self.t.as_mut()?;
        let mut sale: Vec<u8> = Vec::new();
        loop {
            let (mut hay, mut falta, mut fin, mut mando) = (false, false, false, false);
            let UnbufferedStatus { mut discard, state } = t.c.process_tls_records(&mut t.llega);
            match state.inspect_err(|e| fallo(e)).ok()? {
                ConnectionState::ReadTraffic(mut r) => {
                    while let Some(x) = r.next_record() {
                        let x = x.ok()?;
                        discard += x.discard;
                        self.sobra.extend_from_slice(x.payload);
                        hay = true
                    }
                }
                ConnectionState::EncodeTlsData(mut x) => {
                    let l = sale.len();
                    sale.resize(l + 18000, 0);
                    let n = x.encode(&mut sale[l..]).ok()?;
                    sale.truncate(l + n)
                }
                ConnectionState::TransmitTlsData(x) => {
                    self.e.manda(&sale)?;
                    sale.clear();
                    x.done()
                }
                ConnectionState::WriteTraffic(mut x) => {
                    if let Some(p) = pide.take() {
                        let mut b = Vec::new();
                        b.resize(p.len() + 512, 0u8);
                        let n = x.encrypt(p, &mut b).ok()?;
                        self.e.manda(&b[..n])?;
                        mando = true
                    } else {
                        falta = true
                    }
                }
                ConnectionState::BlockedHandshake => falta = true,
                ConnectionState::PeerClosed | ConnectionState::Closed => fin = true,
                _ => return None,
            }
            t.llega.drain(..discard);
            if fin {
                return Some(false);
            }
            if mando || (hay && pide.is_none()) {
                return Some(true);
            }
            if falta && self.e.recibe(&mut t.llega)? == 0 {
                return Some(false);
            }
        }
    }
    fn manda(&mut self, b: &[u8]) -> Option<()> {
        if self.t.is_some() {
            self.cifra(Some(b))?.then_some(())
        } else {
            self.e.manda(b)
        }
    }
    /// Espera a que llegue algo más a `sobra`.
    fn mas(&mut self) -> Option<bool> {
        if self.t.is_some() {
            self.cifra(None)
        } else {
            Some(self.e.recibe(&mut self.sobra)? > 0)
        }
    }
    fn linea(&mut self) -> Option<String> {
        loop {
            if let Some(i) = self.sobra.iter().position(|x| *x == b'\n') {
                let l = String::from_utf8_lossy(&self.sobra[..i]).trim_end().into();
                self.sobra.drain(..=i);
                return Some(l);
            }
            if self.sobra.len() > 65536 || !self.mas()? {
                return None;
            }
        }
    }
    /// Pasa a `da` los `n` bytes que siguen, según van llegando.
    fn junta(&mut self, mut n: usize, da: &mut Da) -> Option<()> {
        while n > 0 {
            if self.sobra.is_empty() && !self.mas()? {
                return None;
            }
            let k = self.sobra.len().min(n);
            da(&self.sobra[..k])?;
            self.sobra.drain(..k);
            n -= k
        }
        Some(())
    }
}
/// Quien recibe lo descargado, a trozos pequeños. `None`: ya no quiere más.
pub type Da<'a> = dyn FnMut(&[u8]) -> Option<()> + 'a;
pub struct Partes<'a> {
    pub seguro: bool,
    pub host: &'a str,
    pub puerto: u16,
    pub ruta: &'a str,
}
pub fn parte(u: &str) -> Option<Partes<'_>> {
    let (seguro, r) =
        if let Some(r) = u.strip_prefix("https://") { (true, r) } else { (false, u.strip_prefix("http://")?) };
    let i = r.find(['/', '?']).unwrap_or(r.len());
    let (h, ruta) = r.split_at(i);
    let h = h.rsplit('@').next()?;
    let (host, puerto) = match h.rsplit_once(':') {
        Some((a, b)) => (a, b.parse().ok()?),
        None => (h, if seguro { 443 } else { 80 }),
    };
    (!host.is_empty()).then_some(Partes { seguro, host, puerto, ruta })
}
/// Dirección completa de `x`, escrita dentro de la página `base`.
pub fn completa(base: &str, x: &str) -> String {
    if x.starts_with("http://") || x.starts_with("https://") {
        return x.into();
    }
    let esquema = base.split("//").next().unwrap_or("http:");
    if x.starts_with("//") {
        return format!("{esquema}{x}");
    }
    let sin = base.split(['?', '#']).next().unwrap_or(base);
    let ini = esquema.len() + 2;
    let raiz = sin[ini..].find('/').map_or(sin.len(), |i| ini + i);
    if x.starts_with('/') {
        return format!("{}{x}", &sin[..raiz]);
    }
    if x.starts_with('?') {
        return format!("{sin}{x}");
    }
    let mut dir: Vec<&str> = sin[raiz..].split('/').skip(1).collect();
    dir.pop();
    let (camino, cola) = x.split_at(x.find('?').unwrap_or(x.len()));
    for p in camino.split('/') {
        match p {
            "." => {}
            ".." => {
                dir.pop();
            }
            p => dir.push(p),
        }
    }
    format!("{}/{}{cola}", &sin[..raiz], dir.join("/"))
}
/// Cliente con sus conexiones abiertas.
pub struct Red {
    conf: Arc<ClientConfig>,
    abiertas: Vec<Conexion>,
}
impl Red {
    pub fn nueva() -> Option<Red> {
        let mut raices = rustls::RootCertStore::empty();
        raices.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let conf = ClientConfig::builder_with_details(Arc::new(rustls_rustcrypto::provider()), Arc::new(Reloj))
            .with_safe_default_protocol_versions()
            .ok()?
            .with_root_certificates(raices)
            .with_no_client_auth();
        Some(Red { conf: Arc::new(conf), abiertas: Vec::new() })
    }
    /// Baja una dirección siguiendo las redirecciones. Devuelve la dirección final y el contenido, que ha de ser corto.
    pub fn baja(&mut self, u: &str) -> Option<(String, Vec<u8>)> {
        let mut d = Vec::new();
        let u = self.baja_en(u, &mut |x| {
            d.extend_from_slice(x);
            (d.len() < TOPE).then_some(())
        })?;
        Some((u, d))
    }
    /// Lo mismo sin guardar nada: el contenido pasa a `da` según llega.
    pub fn baja_en(&mut self, u: &str, da: &mut Da) -> Option<String> {
        let mut u: String = u.into();
        for _ in 0..6 {
            // una conexión guardada puede haber caducado: si no llegó a dar nada se intenta con otra nueva
            let mut dio = false;
            let mut mira = |x: &[u8]| {
                dio = true;
                da(x)
            };
            let r = match self.pide(&u, true, &mut mira) {
                Some(r) => r,
                None if dio => return None,
                None => self.pide(&u, false, da)?,
            };
            match r {
                (200 | 206, _) => return Some(u),
                (301 | 302 | 303 | 307 | 308, Some(l)) => u = completa(&u, &l),
                _ => return None,
            }
        }
        None
    }
    fn pide(&mut self, u: &str, guardada: bool, da: &mut Da) -> Option<(u32, Option<String>)> {
        let p = parte(u)?;
        let i =
            self.abiertas.iter().position(|c| c.host == p.host && c.puerto == p.puerto && c.t.is_some() == p.seguro);
        let mut c = match i {
            Some(i) => {
                let c = self.abiertas.remove(i);
                if guardada {
                    c
                } else {
                    Conexion::abre(&self.conf, p.seguro, p.host, p.puerto)?
                }
            }
            None if guardada => return None,
            None => Conexion::abre(&self.conf, p.seguro, p.host, p.puerto)?,
        };
        let normal = p.puerto == if p.seguro { 443 } else { 80 };
        let puerto = if normal { String::new() } else { format!(":{}", p.puerto) };
        let raya = if p.ruta.starts_with('/') { "" } else { "/" };
        let q = format!(
            "GET {raya}{} HTTP/1.1\r\nHost: {}{puerto}\r\nUser-Agent: Mozilla/5.0 (Linux) TV\r\nAccept: */*\r\nAccept-Encoding: identity\r\n\r\n",
            p.ruta, p.host
        );
        c.manda(q.as_bytes())?;
        let cab = c.linea()?;
        let estado: u32 = cab.split(' ').nth(1)?.parse().ok()?;
        let (mut largo, mut trozos, mut cerrar, mut va) = (None, false, cab.starts_with("HTTP/1.0"), None);
        loop {
            let l = c.linea()?;
            if l.is_empty() {
                break;
            }
            let Some((k, v)) = l.split_once(':') else { continue };
            let v = v.trim();
            match k.to_ascii_lowercase().as_str() {
                "content-length" => largo = v.parse::<usize>().ok(),
                "transfer-encoding" => trozos = v.to_ascii_lowercase().contains("chunked"),
                "connection" => cerrar = v.eq_ignore_ascii_case("close"),
                "location" => va = Some(String::from(v)),
                _ => {}
            }
        }
        // lo que acompaña a un error o a una redirección no interesa
        let mut nada = |_: &[u8]| Some(());
        let da: &mut Da = if matches!(estado, 200 | 206) { da } else { &mut nada };
        if trozos {
            loop {
                let l = c.linea()?;
                let n = usize::from_str_radix(l.split(';').next()?.trim(), 16).ok()?;
                if n == 0 {
                    while !c.linea()?.is_empty() {}
                    break;
                }
                c.junta(n, da)?;
                c.linea()?;
            }
        } else if let Some(n) = largo {
            c.junta(n, da)?
        } else {
            cerrar = true;
            loop {
                if !c.sobra.is_empty() {
                    da(&c.sobra)?;
                    c.sobra.clear()
                }
                if !c.mas()? {
                    break;
                }
            }
        }
        if !cerrar {
            if self.abiertas.len() > 3 {
                self.abiertas.remove(0);
            }
            self.abiertas.push(c)
        }
        Some((estado, va))
    }
}
