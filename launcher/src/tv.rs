//! Datos y control reales de la TV: libSNApi, /proc y la red.
use crate::{
    sis::*,
    ui::{Vivo, NV, V},
};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::ffi::*;
use core::mem::transmute;
extern "C" {
    fn open(p: *const c_char, f: c_int, ...) -> c_int;
    fn read(d: c_int, b: *mut c_void, n: usize) -> isize;
    fn close(d: c_int) -> c_int;
    fn write(d: c_int, b: *const c_void, n: usize) -> isize;
    fn rename(a: *const c_char, b: *const c_char) -> c_int;
    fn socket(a: c_int, b: c_int, c: c_int) -> c_int;
    fn connect(s: c_int, a: *const c_void, n: u32) -> c_int;
    fn gethostbyname(n: *const c_char) -> *const Host;
    fn statfs(p: *const c_char, b: *mut u32) -> c_int;
}
#[repr(C)]
struct Host {
    n: *const c_char,
    a: *const c_void,
    t: c_int,
    l: c_int,
    d: *const *const u8,
}
pub fn leer(p: &CStr) -> Option<Vec<u8>> {
    unsafe {
        let d = open(p.as_ptr(), 0);
        if d < 0 {
            return None;
        }
        let mut v = Vec::new();
        let mut b = [0u8; 8192];
        loop {
            let n = read(d, b.as_mut_ptr() as *mut c_void, 8192);
            if n <= 0 {
                break;
            }
            v.extend_from_slice(&b[..n as usize])
        }
        close(d);
        Some(v)
    }
}
extern "C" {
    fn opendir(p: *const c_char) -> *mut c_void;
    fn readdir(d: *mut c_void) -> *const u8;
    fn closedir(d: *mut c_void) -> c_int;
}
/// Dónde montó la TV las memorias USB.
fn memorias() -> Vec<String> {
    txt(c"/proc/mounts")
        .lines()
        .filter_map(|l| {
            let mut q = l.split(' ');
            let a = q.next()?;
            let b = q.next()?;
            if a.starts_with("/dev/sd") || b.starts_with("/mnt/sd") {
                Some(b.replace("\\040", " "))
            } else {
                None
            }
        })
        .collect()
}
pub fn tipo(n: &str) -> u8 {
    let e = n.rsplit_once('.').map_or("", |x| x.1).to_ascii_lowercase();
    match e.as_str() {
        "jpg" | "jpeg" | "png" | "bmp" => 1,
        "mp4" | "mkv" | "avi" | "mov" | "m4v" | "ts" | "m2ts" | "mpg" | "mpeg" | "wmv" | "flv" | "3gp" | "vob"
        | "webm" | "rmvb" | "asf" | "divx" => 2,
        "mp3" | "m4a" | "aac" | "wav" | "flac" | "ogg" | "wma" | "ac3" => 3,
        _ => 9,
    }
}
/// Contenido de una carpeta del USB: primero carpetas, luego lo que la TV sabe abrir. `ruta` vacía = la raíz.
pub fn carpeta(ruta: &mut String, dir: &str) -> Vec<crate::ui::Arch> {
    use crate::ui::Arch;
    let m = memorias();
    let mut v: Vec<Arch> = Vec::new();
    if dir.is_empty() {
        ruta.clear();
        if m.len() != 1 {
            for x in &m {
                v.push(Arch { n: x.trim_start_matches("/mnt/").into(), t: 0 })
            }
            if !m.is_empty() {
                *ruta = "/mnt".into()
            }
            return v;
        }
        *ruta = m[0].clone()
    }
    let p = format!("{ruta}{}{dir}\0", if dir.is_empty() { "" } else { "/" });
    unsafe {
        let d = opendir(p.as_ptr() as *const c_char);
        if d.is_null() {
            return v;
        }
        loop {
            let e = readdir(d);
            if e.is_null() || v.len() >= 600 {
                break;
            }
            let t = *e.add(10);
            let n = String::from_utf8_lossy(CStr::from_ptr(e.add(11) as *const c_char).to_bytes()).into_owned();
            if n.starts_with('.')
                || n.starts_with('$')
                || n == "System Volume Information"
                || n == "LOST.DIR"
                || n == "lost+found"
            {
                continue;
            }
            let c = if t == 0 || t == 10 {
                let q = format!("{}/{n}\0", &p[..p.len() - 1]);
                let h = opendir(q.as_ptr() as *const c_char);
                if h.is_null() {
                    false
                } else {
                    closedir(h);
                    true
                }
            } else {
                t == 4
            };
            let k = if c { 0 } else { tipo(&n) };
            if k < 9 {
                v.push(Arch { n, t: k })
            }
        }
        closedir(d);
    }
    v.sort_by_cached_key(|a| (a.t != 0, a.n.to_lowercase()));
    v
}
/// Todas las fotos, videos y canciones de las memorias, con su ruta desde `ruta`. Se corta a los 3 s o 1500 para no congelar el menú (true = quedó cortado).
pub fn todos(ruta: &mut String) -> (Vec<crate::ui::Arch>, bool) {
    use crate::ui::Arch;
    let m = memorias();
    ruta.clear();
    if m.is_empty() {
        return (Vec::new(), false);
    }
    let mut pend: Vec<(String, u8)> = Vec::new();
    if m.len() == 1 {
        *ruta = m[0].clone();
        pend.push((String::new(), 0))
    } else {
        *ruta = "/mnt".into();
        for x in &m {
            pend.push((x.trim_start_matches("/mnt/").into(), 0))
        }
    }
    let mut v: Vec<Arch> = Vec::new();
    let t0 = ms();
    while let Some((c, h)) = pend.pop() {
        if v.len() >= 1500 || ms() - t0 > 3000 {
            return (v, true);
        }
        let p = format!("{ruta}/{c}\0");
        unsafe {
            let d = opendir(p.as_ptr() as *const c_char);
            if d.is_null() {
                continue;
            }
            loop {
                let e = readdir(d);
                if e.is_null() {
                    break;
                }
                let t = *e.add(10);
                let n = String::from_utf8_lossy(CStr::from_ptr(e.add(11) as *const c_char).to_bytes()).into_owned();
                if n.starts_with('.')
                    || n.starts_with('$')
                    || n == "System Volume Information"
                    || n == "LOST.DIR"
                    || n == "lost+found"
                    || n == "Android"
                {
                    continue;
                }
                let q = if c.is_empty() { n } else { format!("{c}/{n}") };
                let k = tipo(&q);
                let es = t == 4
                    || ((t == 0 || t == 10) && k == 9 && {
                        let z = format!("{ruta}/{q}\0");
                        let h = opendir(z.as_ptr() as *const c_char);
                        if h.is_null() {
                            false
                        } else {
                            closedir(h);
                            true
                        }
                    });
                if es {
                    if h < 8 && t != 10 {
                        pend.push((q, h + 1))
                    }
                } else if k < 9 {
                    v.push(Arch { n: q, t: k })
                }
            }
            closedir(d);
        }
    }
    (v, false)
}
/// Escribe en un archivo aparte y lo renombra: nunca queda a medias.
pub fn guardar(p: &CStr, tmp: &CStr, b: &[u8]) -> bool {
    unsafe {
        let d = open(tmp.as_ptr(), 1 | 0x100 | 0x200, 0o644 as c_int);
        if d < 0 {
            return false;
        }
        let k = write(d, b.as_ptr() as *const c_void, b.len());
        close(d);
        k == b.len() as isize && rename(tmp.as_ptr(), p.as_ptr()) == 0
    }
}
fn txt(p: &CStr) -> String {
    leer(p).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}
pub struct Tv {
    h: *mut c_void,
}
const N: [(&CStr, &CStr, bool); NV] = [
    (c"SNApi_GetAudioVolume", c"SNApi_SetAudioVolume", false),
    (c"SNApi_GetAudioMute", c"SNApi_SetAudioMute", true),
    (c"SNApi_GetPicMode", c"SNApi_SetPicMode", false),
    (c"SNApi_GetBrightness", c"SNApi_SetBrightness", false),
    (c"SNApi_GetContrast", c"SNApi_SetContrast", false),
    (c"SNApi_GetColor", c"SNApi_SetColor", false),
    (c"SNApi_GetSharpness", c"SNApi_SetSharpness", false),
    (c"SNApi_GetBacklightPWM", c"SNApi_SetBacklightPWM", false),
    (c"SNApi_GetSoundMode", c"SNApi_SetSoundMode", false),
    (c"SNApi_GetBass", c"SNApi_SetBass", false),
    (c"SNApi_GetTreble", c"SNApi_SetTreble", false),
    (c"SNApi_GetSleepTime", c"SNApi_SetSleepTime", false),
    (c"SNApi_GetAspectRatio", c"SNApi_SetAspectRatio", false),
    (c"SNApi_GetColorTemperature", c"SNApi_SetColorTemperature", false),
    (c"SNApi_GetNoiseReduction", c"SNApi_SetNoiseReduction", false),
    (c"SNApi_GetDynamicContrastEnhancementOnOff", c"SNApi_SetDynamicContrastEnhancementOnOff", true),
];
/// Lo que cada modo de imagen guarda por su cuenta y se puede copiar a Usuario.
pub const IMAGEN: [V; 5] = [V::Brillo, V::Contraste, V::Color, V::Nitidez, V::Tono];
impl Tv {
    /// Imagen como vino: tono de cada modo según la tabla de TCL, Usuario igual que Estándar, y Estándar puesto.
    pub fn fabrica(&self) -> bool {
        let mut bien = true;
        let mut pon = |k: V, x: i32| {
            self.set(k, x);
            bien &= self.get(k as usize) == x
        };
        for (m, tono) in [(0, 0), (2, 2), (4, 1), (3, 1), (1, 1)] {
            pon(V::ModoImagen, m);
            if m == 3 {
                pon(V::Brillo, 50);
                pon(V::Contraste, 100);
                pon(V::Color, 50);
                pon(V::Nitidez, 50)
            }
            pon(V::Tono, tono);
            pon(V::Ruido, 2);
            pon(V::Dinamico, 1)
        }
        bien
    }
    pub fn abrir() -> Self {
        unsafe {
            let h = dlopen(c"libSNApi.so".as_ptr(), 2);
            if h.is_null() {
                marca(c"SNApi no carga", 0)
            }
            Tv { h }
        }
    }
    pub fn get(&self, i: usize) -> i32 {
        unsafe {
            if self.h.is_null() {
                return i32::MIN;
            }
            let p = dlsym(self.h, N[i].0.as_ptr());
            if p.is_null() {
                return i32::MIN;
            }
            let f: extern "C" fn(*mut c_int) -> c_int = transmute(p);
            let mut v = [0 as c_int; 64];
            if f(v.as_mut_ptr()) != 0 {
                return i32::MIN;
            }
            if N[i].2 {
                v[0] & 255
            } else {
                v[0]
            }
        }
    }
    pub fn set(&self, k: V, x: i32) -> c_int {
        unsafe {
            if self.h.is_null() {
                return -1;
            }
            let p = dlsym(self.h, N[k as usize].1.as_ptr());
            if p.is_null() {
                return -1;
            }
            let f: extern "C" fn(c_int) -> c_int = transmute(p);
            f(x)
        }
    }
    pub fn todo(&self, d: &mut Vivo) {
        for i in 0..NV {
            d.v[i] = self.get(i)
        }
        self.fuente(d)
    }
    fn otro(&self, n: &CStr) -> i32 {
        unsafe {
            if self.h.is_null() {
                return i32::MIN;
            }
            let p = dlsym(self.h, n.as_ptr());
            if p.is_null() {
                return i32::MIN;
            }
            let f: extern "C" fn(*mut c_int) -> c_int = transmute(p);
            let mut v = [0 as c_int; 64];
            if f(v.as_mut_ptr()) != 0 {
                i32::MIN
            } else {
                v[0]
            }
        }
    }
    /// Cambia la entrada. 34 = memoria: sin canal, sin HDMI, sin sonido de fondo.
    pub fn entrada(&self, n: c_int) -> c_int {
        unsafe {
            if self.h.is_null() {
                return -1;
            }
            let p = dlsym(self.h, c"TVApi_SourceSelect".as_ptr());
            if p.is_null() {
                return -1;
            }
            let f: extern "C" fn(c_int) -> c_int = transmute(p);
            f(n)
        }
    }
    pub fn apagar(&self) -> c_int {
        unsafe {
            if self.h.is_null() {
                return -1;
            }
            let p = dlsym(self.h, c"SNApi_SetPowerOff".as_ptr());
            if p.is_null() {
                return -1;
            }
            let f: extern "C" fn() -> c_int = transmute(p);
            f()
        }
    }
    /// Entrada actual y si tiene señal.
    pub fn fuente(&self, d: &mut Vivo) {
        d.fuente = self.otro(c"SNApi_GetCurrentSource");
        let s = self.otro(c"SNApi_GetSignalState");
        d.senal = if s == i32::MIN { s } else { s & 255 };
    }
    /// Lo que se lee de /proc; barato, se puede repetir.
    pub fn sistema(&self, d: &mut Vivo) {
        let w = txt(c"/proc/net/wireless");
        d.wifi = w
            .lines()
            .find(|l| l.trim_start().starts_with("wlan0"))
            .and_then(|l| l.split_whitespace().nth(2))
            .and_then(|s| s.trim_end_matches('.').parse().ok())
            .unwrap_or(0);
        let c = txt(c"/tmp/indice.red");
        let mut it = c.lines();
        d.red = it.next().unwrap_or("").into();
        d.ip = it.next().unwrap_or("").into();
        let m = txt(c"/proc/meminfo");
        let g = |k: &str| -> u32 {
            m.lines()
                .find(|l| l.starts_with(k))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|s| s.parse().ok())
                .unwrap_or(0)
        };
        d.mem = format!("{} MB libres de {}", (g("MemFree:") + g("Cached:")) / 1024, g("MemTotal:") / 1024);
        let u: u32 = txt(c"/proc/uptime").split('.').next().and_then(|s| s.parse().ok()).unwrap_or(0);
        d.encendida = if u < 3600 { format!("{} min", u / 60) } else { format!("{} h {} min", u / 3600, u / 60 % 60) };
        let mut b = [0u32; 64];
        d.disco = if unsafe { statfs(c"/OAD".as_ptr(), b.as_mut_ptr()) } == 0 {
            format!("{} MB libres", (b[1] / 1024).saturating_mul(b[5]) / 1024)
        } else {
            String::new()
        };
        if let Some(b) = leer(c"/tmp/indice.clima") {
            let t = String::from_utf8_lossy(&b).into_owned();
            let mut i = t.lines();
            if let (Some(ci), Some(a)) = (i.next(), i.next()) {
                let mut q = a.split(' ');
                if let (Some(ic), Some(g)) =
                    (q.next().and_then(|x| x.parse().ok()), q.next().and_then(|x| x.parse().ok()))
                {
                    d.clima = Some(crate::ui::Clima {
                        icono: ic,
                        ahora: g,
                        ciudad: ci.into(),
                        dias: i
                            .filter_map(|l| {
                                let mut q = l.split(' ');
                                Some((q.next()?.into(), q.next()?.parse().ok()?, q.next()?.parse().ok()?))
                            })
                            .collect(),
                    })
                }
            }
        }
        let up: i64 = u as i64;
        if let Some(base) = txt(c"/tmp/indice.hora").trim().parse::<i64>().ok() {
            d.base = Some(base);
            let t = base + up;
            let (dia, s) = (t.div_euclid(86400), t.rem_euclid(86400));
            d.hora = Some(((s / 3600) as u32, (s / 60 % 60) as u32));
            d.seg = (s % 60) as u32;
            d.fecha = fecha(dia);
        }
    }
}
fn fecha(z: i64) -> String {
    let ds = ["jueves", "viernes", "sábado", "domingo", "lunes", "martes", "miércoles"];
    let ms = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];
    let w = ds[z.rem_euclid(7) as usize];
    let z = z + 719468;
    let e = z.div_euclid(146097);
    let o = z.rem_euclid(146097);
    let y = (o - o / 1460 + o / 36524 - o / 146096) / 365;
    let dy = o - (365 * y + y / 4 - y / 100);
    let mp = (5 * dy + 2) / 153;
    let dd = dy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let _ = e;
    format!("{w} {dd} de {}", ms[m as usize - 1])
}
/// HTTP sencillo, para el proceso auxiliar: si la red tarda, el launcher no se entera.
pub fn http(host: &str, ruta: &str) -> Option<Vec<u8>> {
    unsafe {
        let mut h = host.to_string();
        h.push('\0');
        let e = gethostbyname(h.as_ptr() as *const c_char);
        if e.is_null() || (*(*e).d).is_null() {
            return None;
        }
        let ip = core::slice::from_raw_parts(*(*e).d, 4);
        let mut a = [0u8; 16];
        a[0] = 2;
        a[2] = 0;
        a[3] = 80;
        a[4..8].copy_from_slice(ip);
        let s = socket(2, 2, 0);
        if s < 0 {
            return None;
        }
        if connect(s, a.as_ptr() as *const c_void, 16) != 0 {
            close(s);
            return None;
        }
        let q = format!("GET {ruta} HTTP/1.0\r\nHost: {host}\r\nConnection: close\r\n\r\n");
        write(s, q.as_ptr() as *const c_void, q.len());
        let mut v = Vec::new();
        let mut b = [0u8; 2048];
        loop {
            let n = read(s, b.as_mut_ptr() as *mut c_void, 2048);
            if n <= 0 || v.len() > 65536 {
                break;
            }
            v.extend_from_slice(&b[..n as usize])
        }
        close(s);
        Some(v)
    }
}
/// «Date: Thu, 24 Dec 2026 01:45:08 GMT» → segundos UTC
pub fn hora_http(r: &[u8]) -> Option<i64> {
    let t = String::from_utf8_lossy(r);
    let l = t.lines().find(|l| l.len() > 6 && l[..5].eq_ignore_ascii_case("date:"))?;
    let p: Vec<&str> = l.split_whitespace().collect();
    if p.len() < 6 {
        return None;
    }
    let d: i64 = p[2].parse().ok()?;
    let m = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
        .iter()
        .position(|x| *x == p[3])? as i64
        + 1;
    let y: i64 = p[4].parse().ok()?;
    let mut h = p[5].split(':');
    let (a, b, c): (i64, i64, i64) = (h.next()?.parse().ok()?, h.next()?.parse().ok()?, h.next()?.parse().ok()?);
    let (y2, mp) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let e = y2.div_euclid(400);
    let yo = y2.rem_euclid(400);
    let dias = e * 146097 + yo * 365 + yo / 4 - yo / 100 + (153 * mp + 2) / 5 + d - 1 - 719468;
    Some(dias * 86400 + a * 3600 + b * 60 + c)
}
/// Resultado de `wpa_cli scan_results`: bssid, frecuencia, señal, opciones, nombre. Sin repetidas, la más fuerte primero.
pub fn redes(b: &[u8]) -> Vec<(String, i32, bool)> {
    let t = String::from_utf8_lossy(b);
    let mut v: Vec<(String, i32, bool)> = Vec::new();
    for l in t.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 5 || c[4].trim().is_empty() {
            continue;
        }
        let q: i32 = match c[2].parse() {
            Ok(x) => x,
            _ => continue,
        };
        let q = (if q < 0 { (q + 100) * 2 } else { q }).clamp(1, 100);
        let k = c[3].contains("WPA") || c[3].contains("WEP");
        if let Some(e) = v.iter_mut().find(|e| e.0 == c[4]) {
            e.1 = e.1.max(q)
        } else {
            v.push((c[4].into(), q, k))
        }
    }
    v.sort_by_key(|e| -e.1);
    v
}
/// Código meteorológico de la OMM → icono
pub fn icono_clima(c: i32) -> u8 {
    use crate::iconos as i;
    match c {
        0 => i::SOL,
        1 | 2 => i::NUBESOL,
        3 => i::NUBE,
        45 | 48 => i::NIEBLA,
        71..=77 | 85 | 86 => i::NIEVE,
        95..=99 => i::TORMENTA,
        _ => i::LLUVIA,
    }
}
fn entero(s: &str) -> Option<i32> {
    let s = s.trim();
    let (n, f) = s.split_once('.').unwrap_or((s, ""));
    let v: i32 = n.trim_start_matches('-').parse().ok()?;
    let v = if f.as_bytes().first().map_or(false, |c| *c >= b'5') { v + 1 } else { v };
    Some(if n.starts_with('-') { -v } else { v })
}
fn lista<'a>(j: &'a str, k: &str) -> Vec<&'a str> {
    let q = format!("\"{k}\":[");
    j.find(&q)
        .and_then(|a| {
            let r = &j[a + q.len()..];
            r.find(']').map(|e| r[..e].split(',').collect())
        })
        .unwrap_or_default()
}
/// Respuesta de open-meteo → (texto para /tmp/indice.clima, huso en segundos)
pub fn clima(r: &[u8], ciudad: &str) -> Option<(String, i64)> {
    let t = String::from_utf8_lossy(r);
    let j = &t[t.find("\r\n\r\n")?..];
    let uno = |sec: &str, k: &str| -> Option<&str> {
        let a = j.find(sec)? + sec.len();
        let r = &j[a..];
        let q = format!("\"{k}\":");
        let b = r.find(&q)? + q.len();
        let r = &r[b..];
        Some(&r[..r.find(|c| c == ',' || c == '}')?])
    };
    let mut s = format!(
        "{ciudad}\n{} {}\n",
        icono_clima(entero(uno("\"current\":{", "weather_code")?)?),
        entero(uno("\"current\":{", "temperature_2m")?)?
    );
    let d = &j[j.find("\"daily\":{")?..];
    let (f, c, m) = (lista(d, "time"), lista(d, "weather_code"), lista(d, "temperature_2m_max"));
    for i in 1..f.len().min(c.len()).min(m.len()).min(4) {
        let q: Vec<i64> = f[i].trim_matches('"').split('-').filter_map(|x| x.parse().ok()).collect();
        if q.len() < 3 {
            return None;
        }
        let (y, mo, da) = (q[0], q[1], q[2]);
        let (y, mo) = if mo < 3 { (y - 1, mo + 12) } else { (y, mo) };
        let w = (da + (13 * (mo + 1)) / 5 + y + y / 4 - y / 100 + y / 400) % 7;
        s.push_str(&format!(
            "{} {} {}\n",
            ["sáb", "dom", "lun", "mar", "mié", "jue", "vie"][w as usize],
            icono_clima(entero(c[i])?),
            entero(m[i])?
        ))
    }
    Some((s, uno("{", "utc_offset_seconds")?.parse().ok()?))
}
/// Días desde 1970 de «2026-12-24» (con o sin comillas).
fn dia_de(f: &str) -> Option<i64> {
    let q: Vec<i64> = f.trim_matches('"').split('-').filter_map(|x| x.parse().ok()).collect();
    if q.len() < 3 {
        return None;
    }
    let (y, m, d) = (q[0], q[1], q[2]);
    let (y, mp) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let e = y.div_euclid(400);
    let yo = y.rem_euclid(400);
    Some(e * 146097 + yo * 365 + yo / 4 - yo / 100 + (153 * mp + 2) / 5 + d - 1 - 719468)
}
/// Pronóstico de 7 días para usar sin red: «día ciudad», 168 horas «icono temperatura» y los días «icono máxima».
pub fn semana(r: &[u8], ciudad: &str) -> Option<String> {
    let t = String::from_utf8_lossy(r);
    let j = &t[t.find("\r\n\r\n")?..];
    let h = &j[j.find("\"hourly\":{")?..];
    let d = &j[j.find("\"daily\":{")?..];
    let par = |s: &str, k: &str| -> Option<String> {
        let (c, g) = (lista(s, "weather_code"), lista(s, k));
        let mut o = String::new();
        for i in 0..c.len().min(g.len()) {
            o.push_str(&format!("{} {} ", icono_clima(entero(c[i])?), entero(g[i])?))
        }
        Some(o)
    };
    let d0 = dia_de(lista(d, "time").first()?)?;
    Some(format!("{d0} {ciudad}\n{}\n{}\n", par(h, "temperature_2m")?, par(d, "temperature_2m_max")?))
}
/// De ese pronóstico guardado, lo que toca a la hora local `t`, con el formato de /tmp/indice.clima. Nada si ya caducó.
pub fn de_semana(s: &str, t: i64) -> Option<String> {
    let mut l = s.lines();
    let (d0, ciudad) = l.next()?.split_once(' ')?;
    let i = t.div_euclid(86400) - d0.parse::<i64>().ok()?;
    if i < 0 {
        return None;
    }
    let i = i as usize;
    let n = |l: &str| -> Vec<i32> { l.split_whitespace().filter_map(|x| x.parse().ok()).collect() };
    let (h, d) = (n(l.next()?), n(l.next()?));
    let k = (i * 24 + (t.rem_euclid(86400) / 3600) as usize) * 2;
    let mut o = format!("{ciudad}\n{} {}\n", h.get(k)?, h.get(k + 1)?);
    for j in 1..4usize {
        if let (Some(a), Some(b)) = (d.get((i + j) * 2), d.get((i + j) * 2 + 1)) {
            let w = (t.div_euclid(86400) + j as i64).rem_euclid(7) as usize;
            o.push_str(&format!("{} {a} {b}\n", ["jue", "vie", "sáb", "dom", "lun", "mar", "mié"][w]))
        }
    }
    Some(o)
}
/// Memoria que queda de verdad (libre + caché), en MB.
pub fn queda() -> i32 {
    let b = leer(c"/proc/meminfo").unwrap_or_default();
    let t = String::from_utf8_lossy(&b);
    let v = |k: &str| {
        t.lines()
            .find(|l| l.starts_with(k))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|x| x.parse::<i32>().ok())
            .unwrap_or(0)
            / 1024
    };
    v("MemFree:") + v("Cached:")
}

/// Espera a que el programa de la TV tenga lista la pantalla: existe su hilo "Picture Monitor", que nace justo después. Así el menú va ligado a la TV y no a un tiempo fijo.
pub fn pantalla_lista() -> bool {
    unsafe {
        let lista = |r: &str, f: &mut dyn FnMut(&str) -> bool| -> bool {
            let q = format!("{r}\0");
            let d = opendir(q.as_ptr() as *const c_char);
            if d.is_null() {
                return false;
            }
            let mut hay = false;
            loop {
                let e = readdir(d);
                if e.is_null() {
                    break;
                }
                let n = CStr::from_ptr(e.add(11) as *const c_char).to_bytes();
                if n.first().map_or(true, |c| !c.is_ascii_digit()) {
                    continue;
                }
                if let Ok(n) = core::str::from_utf8(n) {
                    if f(n) {
                        hay = true;
                        break;
                    }
                }
            }
            closedir(d);
            hay
        };
        let lee = |r: String| -> Vec<u8> {
            let q = format!("{r}\0");
            CStr::from_bytes_with_nul(q.as_bytes()).ok().and_then(|c| leer(c)).unwrap_or_default()
        };
        let mut pid = String::new();
        lista("/proc", &mut |n| {
            let b = lee(format!("/proc/{n}/cmdline"));
            if b.starts_with(b"/applications/bin/autorun") {
                pid = n.into();
                true
            } else {
                false
            }
        });
        if pid.is_empty() {
            return false;
        }
        let t = format!("/proc/{pid}/task");
        lista(&t, &mut |n| lee(format!("{t}/{n}/comm")).starts_with(b"Picture Monitor"))
    }
}
