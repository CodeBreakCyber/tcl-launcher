//! Lo que se usa de la biblioteca C de la TV (glibc 2.8).
use core::alloc::{GlobalAlloc, Layout};
use core::ffi::*;

/// Archivo abierto de la biblioteca C.
#[repr(C)]
pub struct Archivo {
    _nada: [u8; 0],
}

extern "C" {
    pub fn printf(f: *const c_char, ...) -> c_int;
    pub fn snprintf(b: *mut c_char, n: usize, f: *const c_char, ...) -> c_int;
    pub fn fflush(f: *mut Archivo) -> c_int;
    pub fn fopen(n: *const c_char, m: *const c_char) -> *mut Archivo;
    pub fn fread(b: *mut c_void, t: usize, n: usize, f: *mut Archivo) -> usize;
    pub fn fwrite(b: *const c_void, t: usize, n: usize, f: *mut Archivo) -> usize;
    pub fn fseek(f: *mut Archivo, o: c_long, d: c_int) -> c_int;
    pub fn ftell(f: *mut Archivo) -> c_long;
    pub fn fclose(f: *mut Archivo) -> c_int;
    pub fn open(n: *const c_char, f: c_int, ...) -> c_int;
    pub fn read(f: c_int, b: *mut c_void, n: usize) -> isize;
    pub fn write(f: c_int, b: *const c_void, n: usize) -> isize;
    pub fn close(f: c_int) -> c_int;
    pub fn unlink(n: *const c_char) -> c_int;
    pub fn rename(a: *const c_char, b: *const c_char) -> c_int;
    pub fn dlopen(n: *const c_char, f: c_int) -> *mut c_void;
    pub fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void;
    pub fn dlerror() -> *const c_char;
    pub fn alarm(s: c_uint) -> c_uint;
    pub fn nice(n: c_int) -> c_int;
    pub fn signal(s: c_int, f: extern "C" fn(c_int)) -> usize;
    pub fn _exit(c: c_int) -> !;
    fn setrlimit(r: c_int, l: *const [c_ulong; 2]) -> c_int;
    fn prctl(o: c_int, ...) -> c_int;
    fn memalign(a: usize, n: usize) -> *mut c_void;
    fn free(p: *mut c_void);
}

/// Le dice a la biblioteca C que use su forma moderna de archivos.
#[no_mangle]
#[used]
pub static _IO_stdin_used: c_int = 0x20001;

struct Memoria;
unsafe impl GlobalAlloc for Memoria {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        memalign(l.align().max(8), l.size()) as *mut u8
    }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) {
        free(p as *mut c_void)
    }
}
#[global_allocator]
static MEMORIA: Memoria = Memoria;

extern "C" fn caido(_: c_int) {
    unsafe { _exit(97) }
}

/// Si el programa falla, termina en silencio: sin volcado de memoria que llene la TV.
pub fn caer_en_silencio() {
    unsafe {
        setrlimit(4, &[0, 0]);
        prctl(4, 0 as c_ulong);
        for s in [4, 5, 6, 8, 10, 11] {
            signal(s, caido);
        }
    }
}

pub fn limitar_memoria(bytes: usize) {
    unsafe { setrlimit(6, &[bytes as c_ulong, bytes as c_ulong]) };
}

/// Entrada de un programa que usa la biblioteca C. Llama a `principal(argc, argv)`.
#[macro_export]
macro_rules! entrada {
    () => {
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
        #[panic_handler]
        fn panico(_: &core::panic::PanicInfo) -> ! {
            unsafe { $crate::libc::_exit(99) }
        }
    };
}
