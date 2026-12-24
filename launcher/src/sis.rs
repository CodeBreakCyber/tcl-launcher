//! Lo mínimo de libc y la memoria.
use core::ffi::*;
#[repr(C)]
pub struct Ts {
    pub s: c_long,
    pub n: c_long,
}
extern "C" {
    pub fn mlockall(f: c_int) -> c_int;
    pub fn unlink(p: *const c_char) -> c_int;
    pub fn access(p: *const c_char, m: c_int) -> c_int;
    pub fn printf(f: *const c_char, ...) -> c_int;
    pub fn exit(c: c_int) -> !;
    pub fn fflush(f: *mut c_void) -> c_int;
    pub fn alarm(s: c_uint) -> c_uint;
    pub fn usleep(u: c_uint) -> c_int;
    fn malloc(n: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
    pub fn dlopen(n: *const c_char, f: c_int) -> *mut c_void;
    pub fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void;
    pub fn dlerror() -> *const c_char;
    pub fn syscall(n: c_long, ...) -> c_long;
    fn snprintf(b: *mut c_char, n: usize, f: *const c_char, ...) -> c_int;
    fn write(d: c_int, b: *const c_void, n: usize) -> isize;
}
/// Milisegundos monótonos (o32 clock_gettime = 4263).
pub fn ms() -> i32 {
    let mut t = Ts { s: 0, n: 0 };
    unsafe {
        syscall(4263, 1 as c_int, &mut t as *mut Ts);
    }
    (t.s as i32).wrapping_mul(1000).wrapping_add(t.n as i32 / 1000000)
}
struct M;
unsafe impl core::alloc::GlobalAlloc for M {
    unsafe fn alloc(&self, l: core::alloc::Layout) -> *mut u8 {
        malloc(l.size()) as *mut u8
    }
    unsafe fn dealloc(&self, p: *mut u8, _: core::alloc::Layout) {
        free(p as *mut c_void)
    }
    unsafe fn realloc(&self, p: *mut u8, _: core::alloc::Layout, n: usize) -> *mut u8 {
        realloc(p as *mut c_void, n) as *mut u8
    }
}
#[global_allocator]
static A: M = M;
/// Sin este símbolo glibc cree que el programa es de 1999 y usa una consola antigua que pisa memoria.
#[no_mangle]
#[used]
pub static _IO_stdin_used: c_int = 0x20001;
extern "C" {
    fn _exit(c: c_int) -> !;
}
/// Función de despedida del administrador de apps. Si el menú falla, se despide antes de cerrarse: así la TV no se reinicia.
pub static DESPEDIDA: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
static CAIDO: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
pub unsafe fn cierra_limpio(n: c_int) -> ! {
    use core::sync::atomic::Ordering::SeqCst;
    if !CAIDO.swap(true, SeqCst) {
        alarm(5);
        let f = DESPEDIDA.load(SeqCst);
        if f != 0 {
            let g: extern "C" fn() -> c_int = core::mem::transmute(f);
            marca(c"me despido", g());
        }
    }
    _exit(n)
}
#[panic_handler]
fn p(i: &core::panic::PanicInfo) -> ! {
    unsafe {
        if let Some(l) = i.location() {
            let f = l.file().as_bytes();
            let mut b = [0u8; 64];
            let k = f.len().min(63);
            b[..k].copy_from_slice(&f[f.len() - k..]);
            marca(CStr::from_ptr(b.as_ptr() as *const c_char), l.line() as c_int);
        }
        marca(c"FALLO del menu", 0);
        cierra_limpio(99)
    }
}
core::arch::global_asm!(
    ".globl start",
    "start:",
    ".set push",
    ".set noreorder",
    "move $31,$0",
    "bal 1f",
    "nop",
    "1: .cpload $31",
    ".set pop",
    "move $16,$29",
    "li $8,-8",
    "and $29,$29,$8",
    "addiu $29,$29,-32",
    "sw $16,24($29)",
    "sw $2,20($29)",
    "sw $0,16($29)",
    "la $4,principal",
    "lw $5,0($16)",
    "addiu $6,$16,4",
    "move $7,$0",
    "la $25,__libc_start_main",
    "jalr $25",
    "nop",
    "break"
);
/// Una línea de registro, escrita al momento y sin tocar los candados de stdio.
pub fn marca(n: &CStr, r: c_int) {
    unsafe {
        let mut b = [0 as c_char; 200];
        let k = snprintf(b.as_mut_ptr(), 200, c"[%d] %s r=%d\n".as_ptr(), ms(), n.as_ptr(), r);
        if k > 0 {
            write(2, b.as_ptr() as *const c_void, (k as usize).min(199));
        }
    }
}

/// Una tecla para la TV Box, por el tubo que lee `caja`. Si nadie escucha no espera.
pub fn a_la_caja(b: u8) -> bool {
    extern "C" {
        fn open(p: *const c_char, f: c_int, ...) -> c_int;
        fn close(d: c_int) -> c_int;
    }
    unsafe {
        let d = open(c"/tmp/caja.tec".as_ptr(), 1 | 0x80);
        if d < 0 {
            return false;
        }
        let r = write(d, &b as *const u8 as *const c_void, 1);
        close(d);
        r == 1
    }
}
