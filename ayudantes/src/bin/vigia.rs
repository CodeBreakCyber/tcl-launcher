//! Vigilante de memoria. Sin bibliotecas: unas pocas páginas fijas en RAM.
//! Si la memoria libre más la caché bajan de 64 MB durante 3 segundos, cierra la app web y el reproductor antes de que la TV se apague.
#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]
use ayudantes::directo::*;
use core::ffi::{c_char, CStr};
use core::ptr::null;

ayudantes::entrada_directa!();

const LIMITE_MB: u32 = 64;
const SEGUNDOS: u32 = 3;
const CIERRA_LA_WEB: &CStr = c": >/tmp/indice.aviso; echo \"[`cut -d. -f1 /proc/uptime`] vigilante: poca memoria, cierro la web y los canales\" >>/tmp/indice.log; killall -9 toca 2>/dev/null; for p in `ps | grep -E '/MstarLauncher|opera-tv-browser|gogiopera' | grep -v grep | awk '{print $1}'`; do kill -9 $p; done";

fn duerme(segundos: usize) {
    let t = [segundos, 0];
    unsafe { llama(NANOSLEEP, t.as_ptr() as usize, 0, 0, 0) };
}

/// Megas que anota /proc/meminfo en la línea que empieza por `nombre`.
fn megas(texto: &[u8], nombre: &[u8]) -> Option<u32> {
    let linea = texto.split(|&b| b == b'\n').find_map(|l| l.strip_prefix(nombre))?;
    let cifras = linea.iter().skip_while(|&&b| b == b' ').take_while(|b| b.is_ascii_digit());
    Some(cifras.fold(0u32, |v, b| v.wrapping_mul(10).wrapping_add((b - b'0') as u32)) / 1024)
}

fn disponible() -> Option<u32> {
    let mut b = [0u8; 2048];
    let n = unsafe {
        let f = llama(OPEN, c"/proc/meminfo".as_ptr() as usize, 0, 0, 0);
        if f < 0 {
            return None;
        }
        let n = llama(READ, f as usize, b.as_mut_ptr() as usize, b.len(), 0);
        llama(CLOSE, f as usize, 0, 0, 0);
        n
    };
    let texto = b.get(..usize::try_from(n).ok()?)?;
    Some(megas(texto, b"MemFree:")? + megas(texto, b"Cached:")?)
}

fn ejecuta(orden: &CStr) {
    let argumentos: [*const c_char; 4] = [c"sh".as_ptr(), c"-c".as_ptr(), orden.as_ptr(), null()];
    let entorno: [*const c_char; 2] = [c"PATH=/bin:/usr/bin:/sbin:/usr/sbin".as_ptr(), null()];
    unsafe {
        let p = llama(FORK, 0, 0, 0, 0);
        if p == 0 {
            llama(EXECVE, c"/bin/sh".as_ptr() as usize, argumentos.as_ptr() as usize, entorno.as_ptr() as usize, 0);
            salir(1)
        }
        if p > 0 {
            llama(WAITPID, p as usize, 0, 0, 0);
        }
    }
}

#[no_mangle]
unsafe extern "C" fn principal(_: *const usize) -> ! {
    llama(MLOCKALL, 3, 0, 0, 0);
    let mut poca = 0;
    loop {
        duerme(1);
        let Some(mb) = disponible() else { continue };
        poca = if mb < LIMITE_MB { poca + 1 } else { 0 };
        if poca >= SEGUNDOS {
            poca = 0;
            ejecuta(CIERRA_LA_WEB);
            duerme(5);
        }
    }
}
