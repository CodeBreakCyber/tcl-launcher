//! Llamadas al núcleo sin pasar por ninguna biblioteca, para los programas que deben ocupar casi nada.
use core::arch::asm;

pub const EXIT: usize = 4001;
pub const FORK: usize = 4002;
pub const READ: usize = 4003;
pub const WRITE: usize = 4004;
pub const OPEN: usize = 4005;
pub const CLOSE: usize = 4006;
pub const WAITPID: usize = 4007;
pub const EXECVE: usize = 4011;
pub const MKNOD: usize = 4014;
pub const ALARM: usize = 4027;
/// Las llamadas de red con más de cuatro datos van por aquí, en una lista.
pub const RED: usize = 4102;
pub const MLOCKALL: usize = 4156;
pub const NANOSLEEP: usize = 4166;
pub const CONNECT: usize = 4170;
pub const SOCKET: usize = 4183;
pub const POLL: usize = 4188;

/// Devuelve lo que contesta el núcleo, o -1 si hubo un error.
///
/// # Safety
/// Los argumentos tienen que ser los que espera la llamada `n`.
pub unsafe fn llama(n: usize, a: usize, b: usize, c: usize, d: usize) -> isize {
    let (r, error): (isize, usize);
    asm!(
        // el núcleo no devuelve $1, hi ni lo como estaban, y el compilador a veces guarda algo ahí: se conservan a mano
        ".set push",
        ".set noat",
        "move $16, $1",
        "mfhi $17",
        "mflo $18",
        "syscall",
        "mtlo $18",
        "mthi $17",
        "move $1, $16",
        ".set pop",
        out("$16") _, out("$17") _, out("$18") _,
        inlateout("$2") n as isize => r,
        in("$4") a, in("$5") b, in("$6") c,
        inlateout("$7") d => error,
        lateout("$3") _, lateout("$8") _, lateout("$9") _, lateout("$10") _, lateout("$11") _,
        lateout("$12") _, lateout("$13") _, lateout("$14") _, lateout("$15") _, lateout("$24") _, lateout("$25") _,
        options(nostack)
    );
    if error != 0 {
        -1
    } else {
        r
    }
}

pub fn salir(codigo: i32) -> ! {
    loop {
        unsafe { llama(EXIT, codigo as usize, 0, 0, 0) };
    }
}

/// Entrada de un programa sin bibliotecas: llama a `principal` con la pila tal como la deja el núcleo.
#[macro_export]
macro_rules! entrada_directa {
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
            "move $4,$29",
            "li $8,-8",
            "and $29,$29,$8",
            "addiu $29,$29,-32",
            "la $25,principal",
            "jalr $25",
            "nop",
            "break"
        );
        #[panic_handler]
        fn panico(_: &core::panic::PanicInfo) -> ! {
            $crate::directo::salir(99)
        }
    };
}
