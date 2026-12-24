//! Ventana y teclas por DirectFB 1.4 (tablas de funciones por desplazamiento).
use crate::{
    gfx::{Lienzo, R},
    sis::*,
};
use core::ffi::*;
use core::mem::transmute;
use core::ptr::null_mut;
type P = *mut c_void;
unsafe fn f(o: P, d: usize) -> *const c_void {
    *((o as *const u8).add(d) as *const *const c_void)
}
macro_rules! ll{($o:expr,$d:expr $(,$a:expr=>$t:ty)*)=>{{let g:extern "C" fn(P $(,$t)*)->c_int=transmute(f($o,$d));g($o $(,$a)*)}}}
/// Deja constancia inmediata de cada paso (sin búfer), para saber dónde se cae.
pub fn hito(n: &CStr, r: c_int) {
    marca(n, r)
}
pub struct Pantalla {
    ve: bool,
    dfb: P,
    capa: P,
    win: P,
    sup: P,
    ev: P,
    pub w: i32,
    pub h: i32,
}
#[repr(C)]
struct Desc {
    flags: u32,
    caps: u32,
    w: i32,
    h: i32,
    pf: u32,
    x: i32,
    y: i32,
    scaps: u32,
    resto: [u32; 12],
}
impl Pantalla {
    pub unsafe fn abrir() -> Result<Self, (&'static CStr, c_int)> {
        for l in [c"libpthread.so.0", c"librt.so.1", c"libstdc++.so.6"] {
            dlopen(l.as_ptr(), 6);
        }
        let h = dlopen(c"libdirectfb-1.4.so.0".as_ptr(), 6);
        if h.is_null() {
            printf(c"%s\n".as_ptr(), dlerror());
            return Err((c"dlopen", 0));
        }
        let ini: extern "C" fn(*mut c_int, *mut *mut *mut c_char) -> c_int =
            transmute(dlsym(h, c"DirectFBInit".as_ptr()));
        let cre: extern "C" fn(*mut P) -> c_int = transmute(dlsym(h, c"DirectFBCreate".as_ptr()));
        macro_rules! ok {
            ($e:expr,$n:expr) => {{
                let r = $e;
                hito($n, r);
                if r != 0 {
                    return Err(($n, r));
                }
            }};
        }
        ok!(ini(null_mut(), null_mut()), c"Init");
        let mut s = Pantalla {
            ve: false,
            dfb: null_mut(),
            capa: null_mut(),
            win: null_mut(),
            sup: null_mut(),
            ev: null_mut(),
            w: 0,
            h: 0,
        };
        ok!(cre(&mut s.dfb), c"Create");
        ok!(ll!(s.dfb,0x34,0=>c_int,&mut s.capa=>*mut P), c"Layer");
        ok!(ll!(s.capa,0x28,2=>c_int), c"Coop");
        let mut cfg = [0u32; 16];
        ok!(ll!(s.capa,0x2c,cfg.as_mut_ptr()=>*mut u32), c"Config");
        s.w = cfg[1] as i32;
        s.h = cfg[2] as i32;
        let mut d =
            Desc { flags: 0x7f, caps: 3, w: s.w, h: s.h, pf: 0x00418c04, x: 0, y: 0, scaps: 0x1010, resto: [0; 12] };
        ok!(ll!(s.capa,0x78,&mut d=>*mut Desc,&mut s.win=>*mut P), c"Window");
        ok!(ll!(s.win,0x24,&mut s.sup=>*mut P), c"Surface");
        ok!(ll!(s.dfb,0x44,7=>c_int,1=>c_int,&mut s.ev=>*mut P), c"Eventos");
        ok!(ll!(s.win,0x54,0=>c_int), c"Opacity");
        Ok(s)
    }
    pub fn copiar(&mut self, l: &Lienzo, r: R) -> c_int {
        unsafe {
            let (mut p, mut pitch) = (null_mut::<u8>(), 0i32);
            let e = ll!(self.sup,0x34,2=>c_int,&mut p=>*mut *mut u8,&mut pitch=>*mut c_int);
            if e != 0 {
                return e;
            }
            let n = (r.2 - r.0) as usize;
            for y in r.1..r.3 {
                core::ptr::copy_nonoverlapping(
                    l.b.as_ptr().add((y * l.w + r.0) as usize),
                    (p.add((y * pitch) as usize) as *mut u32).add(r.0 as usize),
                    n,
                )
            }
            ll!(self.sup, 0x3c);
            let mut g = [r.0, r.1, r.2 - 1, r.3 - 1];
            ll!(self.sup,0x40,g.as_mut_ptr()=>*mut c_int,1=>c_int)
        }
    }
    /// (1 pulsada / 2 soltada, código)
    pub fn evento(&mut self) -> Option<(u32, u32)> {
        unsafe {
            loop {
                let mut e = [0u32; 32];
                if ll!(self.ev,0x1c,e.as_mut_ptr()=>*mut u32) != 0 {
                    return None;
                }
                if e[0] == 1 {
                    return Some((e[1], e[6]));
                }
            }
        }
    }
    /// Hay una tecla esperando.
    pub fn hay_evento(&mut self) -> bool {
        unsafe { ll!(self.ev,0x18,0=>c_uint,1=>c_int) == 0 }
    }
    /// Duerme hasta que haya una tecla o pasen `m` milisegundos, como hace el original.
    pub fn esperar(&mut self, m: c_int) {
        unsafe {
            ll!(self.ev,0x18,0=>c_uint,m=>c_int);
        }
    }
    /// Aparece con una transición corta (unos 200 ms), nunca de golpe; al ocultarse es inmediato.
    pub fn mostrar(&mut self, si: bool) {
        unsafe {
            if si && !self.ve {
                for o in [28, 60, 96, 134, 172, 208, 236] {
                    ll!(self.win,0x54,o=>c_int);
                    usleep(28000);
                }
            }
            self.ve = si;
            ll!(self.win,0x54,if si{255}else{0}=>c_int);
        }
    }
    /// Al encender: sin transición, para que el negro dure menos.
    pub fn de_golpe(&mut self) {
        unsafe {
            self.ve = true;
            ll!(self.win,0x54,255=>c_int);
        }
    }
    pub fn visible(&self) -> bool {
        self.ve
    }
    pub fn cerrar(&mut self) {
        unsafe {
            self.mostrar(false);
            for o in [self.ev, self.sup, self.win, self.capa, self.dfb] {
                ll!(o, 0xc);
            }
        }
    }
}
