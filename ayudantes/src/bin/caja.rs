//! caja <ip> <orden> [tubo]: manda una orden a la TV Box Android por su puerto de control (ADB). Sin bibliotecas.
//! Con un tubo, pasa además las teclas a b i d o v al teclado de la caja por la misma conexión.
//! Termina con 0 si la caja aceptó la orden, 2 sin conexión, 3 si pide clave y 4 si contesta algo raro.
//! Tiene 10 segundos para conectar; después espera a que la orden termine.
#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]
use ayudantes::directo::*;
use core::ffi::{c_char, CStr};

ayudantes::entrada_directa!();

const PUERTO: u16 = 5555;
/// Puerto de aquí, siempre el mismo. La caja atiende a uno solo: si la TV se apagó de golpe, sigue ocupada con la conexión
/// de antes. Al llegar otra desde el mismo puerto, los dos núcleos ven que la vieja ya no vale y la sueltan.
const MIO: u16 = 15555;
const CONECTA: u32 = u32::from_le_bytes(*b"CNXN");
const PIDE_CLAVE: u32 = u32::from_le_bytes(*b"AUTH");
const ABRE: u32 = u32::from_le_bytes(*b"OPEN");
const BIEN: u32 = u32::from_le_bytes(*b"OKAY");
const CIERRA: u32 = u32::from_le_bytes(*b"CLSE");
const ESCRIBE: u32 = u32::from_le_bytes(*b"WRTE");

const SIN_CONEXION: i32 = 2;
const CON_CLAVE: i32 = 3;
const RARA: i32 = 4;

/// Los dos canales de la conexión.
const ORDEN: u32 = 1;
const TECLADO: u32 = 2;

/// Programa que corre en la caja: lee números de tecla y los escribe directo en su teclado.
const TECLEA: &[u8] = b"shell:for i in 0 1 2 3 4 5 6 7; do [ \"`cat /sys/class/input/event$i/device/name`\" = aml_keypad ] && D=/dev/input/event$i; done; Z='\\0000\\0000\\0000\\0000'; k(){ print -n \"$Z$Z\\0001\\0000\\0$1\\0000\\0001\\0000\\0000\\0000$Z$Z$Z$Z$Z$Z\\0001\\0000\\0$1\\0000$Z$Z$Z$Z$Z\" >$D; }; while read x; do k $x; done\0";

/// Número (en octal) que la caja entiende por cada tecla del control.
fn tecla(t: u8) -> Option<&'static [u8]> {
    Some(match t {
        b'a' => b"147\n",
        b'b' => b"154\n",
        b'i' => b"151\n",
        b'd' => b"152\n",
        b'o' => b"141\n",
        b'v' => b"236\n",
        _ => return None,
    })
}

struct Mensaje<'a> {
    clase: u32,
    /// Número del canal en la caja.
    suyo: u32,
    /// Número del canal aquí.
    mio: u32,
    datos: &'a [u8],
}

struct Conexion(usize);

#[repr(C)]
struct Direccion {
    familia: u16,
    puerto: [u8; 2],
    ip: [u8; 4],
    _relleno: [u8; 8],
}

impl Direccion {
    fn nueva(puerto: u16, ip: [u8; 4]) -> Direccion {
        Direccion { familia: 2, puerto: puerto.to_be_bytes(), ip, _relleno: [0; 8] }
    }
}

const ATA: usize = 2;
const PON: usize = 14;

/// Llamada de red con cinco datos. Se escriben a mano: el compilador no sabe que el núcleo lee la lista.
fn red(cual: usize, datos: [usize; 5]) -> isize {
    let mut lista = core::mem::MaybeUninit::<[usize; 5]>::uninit();
    unsafe {
        lista.as_mut_ptr().write_volatile(datos);
        llama(RED, cual, lista.as_ptr() as usize, 0, 0)
    }
}

fn ajusta<const N: usize>(conexion: usize, nivel: usize, cual: usize, valor: &[u32; N]) {
    let mut v = core::mem::MaybeUninit::<[u32; N]>::uninit();
    unsafe { v.as_mut_ptr().write_volatile(*valor) };
    red(PON, [conexion, nivel, cual, v.as_ptr() as usize, 4 * N]);
}

impl Conexion {
    fn abre(ip: &CStr) -> Conexion {
        let mut yo = core::mem::MaybeUninit::<Direccion>::uninit();
        let mut ella = core::mem::MaybeUninit::<Direccion>::uninit();
        unsafe {
            let s = llama(SOCKET, 2, 2, 0, 0); // en MIPS el tipo «flujo» es 2
            if s < 0 {
                salir(SIN_CONEXION)
            }
            // al terminar corta en seco, sin dejar el puerto ocupado; si otra orden lo está usando, sale por uno cualquiera
            ajusta(s as usize, 0xffff, 0x80, &[1, 0]);
            yo.as_mut_ptr().write_volatile(Direccion::nueva(MIO, [0; 4]));
            red(ATA, [s as usize, yo.as_ptr() as usize, 16, 0, 0]);
            ella.as_mut_ptr().write_volatile(Direccion::nueva(PUERTO, direccion(ip)));
            if llama(CONNECT, s as usize, ella.as_ptr() as usize, 16, 0) < 0 {
                salir(SIN_CONEXION)
            }
            Conexion(s as usize)
        }
    }

    /// Si a la caja le quitan la corriente no se despide: la conexión parecería viva para siempre y las teclas se perderían.
    /// Con esto el núcleo le pregunta cada pocos segundos y, si no contesta, la da por cortada en unos 10.
    fn vigila(&self) {
        const TCP: usize = 6;
        for (nivel, cual, cuanto) in [(0xffff, 8, 1), (TCP, 4, 4), (TCP, 5, 2), (TCP, 6, 3), (TCP, 18, 6000)] {
            ajusta(self.0, nivel, cual, &[cuanto]);
        }
    }

    fn escribe(&self, mut b: &[u8]) {
        while !b.is_empty() {
            match unsafe { llama(WRITE, self.0, b.as_ptr() as usize, b.len(), 0) } {
                n if n > 0 => b = b.get(n as usize..).unwrap_or(&[]),
                _ => salir(SIN_CONEXION),
            }
        }
    }

    fn lee(&self, b: &mut [u8]) {
        let mut van = 0;
        while van < b.len() {
            match unsafe { llama(READ, self.0, b.as_mut_ptr() as usize + van, b.len() - van, 0) } {
                n if n > 0 => van += n as usize,
                _ => salir(RARA),
            }
        }
    }

    fn manda(&self, clase: u32, a: u32, b: u32, datos: &[u8]) {
        let suma = datos.iter().fold(0u32, |s, &x| s.wrapping_add(x as u32));
        let mut cabeza = [0u8; 24];
        for (sitio, n) in cabeza.chunks_exact_mut(4).zip([clase, a, b, datos.len() as u32, suma, !clase]) {
            sitio.copy_from_slice(&n.to_le_bytes());
        }
        self.escribe(&cabeza);
        self.escribe(datos);
    }

    fn recibe<'a>(&self, b: &'a mut [u8; 4096]) -> Mensaje<'a> {
        let mut cabeza = [0u8; 24];
        self.lee(&mut cabeza);
        let n = |i: usize| u32::from_le_bytes([cabeza[i], cabeza[i + 1], cabeza[i + 2], cabeza[i + 3]]);
        let Some(datos) = b.get_mut(..n(12) as usize) else { salir(RARA) };
        self.lee(datos);
        Mensaje { clase: n(0), suyo: n(4), mio: n(8), datos }
    }
}

fn direccion(texto: &CStr) -> [u8; 4] {
    let mut ip = [0u8; 4];
    for (n, parte) in ip.iter_mut().zip(texto.to_bytes().split(|&b| b == b'.')) {
        *n = parte.iter().filter(|b| b.is_ascii_digit()).fold(0, |v, b| v.wrapping_mul(10).wrapping_add(b - b'0'));
    }
    ip
}

/// Espera hasta que haya algo que leer en la conexión o, si se pide, en el tubo.
fn espera(conexion: usize, tubo: Option<usize>) -> Option<(bool, bool)> {
    #[repr(C)]
    struct Mira {
        archivo: i32,
        pide: i16,
        hay: i16,
    }
    let mut m = [conexion, tubo.unwrap_or(0)].map(|a| Mira { archivo: a as i32, pide: 1, hay: 0 });
    let cuantos = if tubo.is_some() { 2 } else { 1 };
    let r = unsafe { llama(POLL, m.as_mut_ptr() as usize, cuantos, usize::MAX, 0) };
    // Se relee por puntero: lo cambió el núcleo.
    let hay = |i: usize| unsafe { (&raw const m[i].hay).read_volatile() };
    (r >= 0).then(|| (hay(0) != 0, tubo.is_some() && hay(1) & 1 != 0))
}

fn abre_tubo(nombre: &CStr) -> Option<usize> {
    let n = nombre.as_ptr() as usize;
    unsafe {
        llama(MKNOD, n, 0o010600, 0, 0);
        usize::try_from(llama(OPEN, n, 2 | 0x80, 0, 0)).ok()
    }
}

#[no_mangle]
unsafe extern "C" fn principal(pila: *const usize) -> ! {
    let argumento = |i: usize| (i < *pila).then(|| CStr::from_ptr(*pila.add(1 + i) as *const c_char));
    let (Some(ip), Some(orden)) = (argumento(1), argumento(2)) else { salir(1) };
    let mut b = [0u8; 4096];

    llama(ALARM, 10, 0, 0, 0);
    let caja = Conexion::abre(ip);
    caja.vigila();
    caja.manda(CONECTA, 0x0100_0000, 4096, b"host::\0");
    match caja.recibe(&mut b).clase {
        CONECTA => {}
        PIDE_CLAVE => salir(CON_CLAVE),
        _ => salir(RARA),
    }

    let mut texto = [0u8; 1400];
    let cabe = orden.to_bytes().len().min(texto.len() - 7);
    texto[..6].copy_from_slice(b"shell:");
    texto[6..6 + cabe].copy_from_slice(&orden.to_bytes()[..cabe]);
    caja.manda(ABRE, ORDEN, 0, &texto[..cabe + 7]);

    let mut tubo = argumento(3).and_then(abre_tubo);
    if tubo.is_some() {
        caja.manda(ABRE, TECLADO, 0, TECLEA);
    }
    // El canal de teclas acepta una a la vez: `Some` cuando está listo para la siguiente.
    let mut teclado: Option<u32> = None;
    let mut aceptada = false;
    loop {
        let Some((hay_mensaje, hay_tecla)) = espera(caja.0, tubo.filter(|_| teclado.is_some())) else { continue };
        if let (true, Some(t), Some(canal)) = (hay_tecla, tubo, teclado) {
            let mut una = [0u8; 1];
            if llama(READ, t, una.as_mut_ptr() as usize, 1, 0) == 1 {
                if let Some(numero) = tecla((&raw const una[0]).read_volatile()) {
                    teclado = None;
                    caja.manda(ESCRIBE, TECLADO, canal, numero);
                }
            }
        }
        if !hay_mensaje {
            continue;
        }
        let m = caja.recibe(&mut b);
        match (m.clase, m.mio) {
            (BIEN, TECLADO) => teclado = Some(m.suyo),
            (BIEN, _) if !aceptada => {
                aceptada = true;
                llama(ALARM, 0, 0, 0, 0);
            }
            (ESCRIBE, canal) => {
                if canal == ORDEN {
                    llama(WRITE, 1, m.datos.as_ptr() as usize, m.datos.len(), 0);
                }
                caja.manda(BIEN, canal, m.suyo, &[]);
            }
            (CIERRA, TECLADO) => (teclado, tubo) = (None, None),
            (CIERRA, _) => {
                caja.manda(CIERRA, ORDEN, m.suyo, &[]);
                salir(if aceptada { 0 } else { RARA })
            }
            _ => {}
        }
    }
}
