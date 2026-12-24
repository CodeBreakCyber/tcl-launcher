//! Conversación con el gestor de aplicaciones de la TV (libAPM).
//! Sus avisos llegan en otro hilo: aquí sólo se anotan en atómicos y el bucle principal los lee.
use crate::sis::*;
use core::ffi::*;
use core::mem::transmute;
use core::sync::atomic::{AtomicBool, AtomicI32, Ordering::SeqCst};
pub static FOCO: AtomicBool = AtomicBool::new(false);
pub static FIN: AtomicBool = AtomicBool::new(false);
/// usb, red, wifi, intensidad; -1 = la TV aún no lo ha dicho
pub static BARRA: [AtomicI32; 4] = [const { AtomicI32::new(-1) }; 4];
pub static AVISO: AtomicI32 = AtomicI32::new(0);
extern "C" fn gana() -> c_int {
    FOCO.store(true, SeqCst);
    0
}
extern "C" fn pierde() -> c_int {
    FOCO.store(false, SeqCst);
    0
}
extern "C" fn fin() -> c_int {
    FIN.store(true, SeqCst);
    0
}
extern "C" fn recurso(_: c_int) -> c_int {
    0
}
extern "C" fn aviso(_: c_int, e: *const u32) -> c_int {
    if e.is_null() {
        return 0;
    }
    unsafe {
        let c = e.read_unaligned();
        AVISO.store(c as i32, SeqCst);
        if c == 0x194 {
            for i in 0..4 {
                BARRA[i].store(e.add(1 + i).read_unaligned() as i32, SeqCst)
            }
        }
    }
    0
}
#[repr(transparent)]
struct Tabla([*const c_void; 6]);
unsafe impl Sync for Tabla {}
static T: Tabla = Tabla([
    gana as *const c_void,
    pierde as *const c_void,
    fin as *const c_void,
    recurso as *const c_void,
    recurso as *const c_void,
    aviso as *const c_void,
]);
pub struct Apm {
    h: *mut c_void,
}
impl Apm {
    pub unsafe fn unir() -> Result<Self, c_int> {
        for l in [c"libpthread.so.0", c"librt.so.1", c"libstdc++.so.6"] {
            dlopen(l.as_ptr(), 6);
        }
        let h = dlopen(c"libAPM.so".as_ptr(), 6);
        if h.is_null() {
            printf(c"%s\n".as_ptr(), dlerror());
            return Err(-1000);
        }
        let a = Apm { h };
        let f: extern "C" fn(*const Tabla) -> c_int = transmute(a.f(c"APM_Join")?);
        let r = f(&T);
        if r < 0 {
            return Err(r);
        }
        DESPEDIDA.store(a.f(c"APM_Leave")? as usize, SeqCst);
        let g: extern "C" fn(*mut u8, c_int) -> c_int = transmute(a.f(c"APM_RequestToReadEnv")?);
        let mut b = [0u8; 512];
        for _ in 0..6 {
            if g(b.as_mut_ptr(), 512) >= 0 && b[0] != 0 {
                break;
            }
            usleep(100000);
        }
        b[511] = 0;
        printf(c"entorno: %s\n".as_ptr(), b.as_ptr());
        Ok(a)
    }
    unsafe fn f(&self, n: &CStr) -> Result<*mut c_void, c_int> {
        let p = dlsym(self.h, n.as_ptr());
        if p.is_null() {
            Err(-1001)
        } else {
            Ok(p)
        }
    }
    fn cero(&self, n: &CStr) -> c_int {
        unsafe {
            match self.f(n) {
                Ok(p) => {
                    let g: extern "C" fn() -> c_int = transmute(p);
                    g()
                }
                Err(e) => e,
            }
        }
    }
    fn uno(&self, n: &CStr, s: &CStr) -> c_int {
        unsafe {
            match self.f(n) {
                Ok(p) => {
                    let g: extern "C" fn(*const c_char) -> c_int = transmute(p);
                    g(s.as_ptr())
                }
                Err(e) => e,
            }
        }
    }
    pub fn pedir_foco(&self) -> c_int {
        self.cero(c"APM_RequestFocus")
    }
    /// Nombre de la app que tiene la pantalla ahora.
    pub fn quien(&self) -> [u8; 64] {
        let mut b = [0u8; 64];
        unsafe {
            if let Ok(p) = self.f(c"APM_GetFocusApp") {
                let g: extern "C" fn(*mut u8, u32) -> c_int = transmute(p);
                g(b.as_mut_ptr(), 63);
            }
        }
        b[63] = 0;
        b
    }
    pub fn soltar_foco(&self) -> c_int {
        self.cero(c"APM_ReleaseFocus")
    }
    pub fn salir(&self) -> c_int {
        if DESPEDIDA.swap(0, SeqCst) == 0 {
            return 0;
        }
        self.cero(c"APM_Leave")
    }
    /// Orden de texto para el programa de TV. Devuelve error si no cabe, nunca recorta.
    pub fn orden(&self, o: &CStr) -> c_int {
        let b = o.to_bytes_with_nul();
        let mut e = [0u8; 256];
        if b.len() > 252 {
            return -1002;
        }
        e[4..4 + b.len()].copy_from_slice(b);
        unsafe {
            match self.f(c"APM_PostEvent") {
                Ok(p) => {
                    let g: extern "C" fn(*const c_char, *const u8) -> c_int = transmute(p);
                    g(c"SN".as_ptr(), e.as_ptr())
                }
                Err(e) => e,
            }
        }
    }
}
