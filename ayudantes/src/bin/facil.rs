#![feature(asm_experimental_arch)]
#![no_std]
#![no_main]
use core::ffi::*;
extern "C" {
    fn printf(f: *const c_char, ...) -> c_int;
    fn exit(c: c_int) -> !;
    fn alarm(s: c_uint) -> c_uint;
    fn atoi(s: *const c_char) -> c_int;
    fn open(n: *const c_char, f: c_int, ...) -> c_int;
    fn close(f: c_int) -> c_int;
    fn read(f: c_int, b: *mut c_void, n: usize) -> isize;
    fn pread64(f: c_int, b: *mut c_void, n: usize, o: i64) -> isize;
    fn ptrace(r: c_int, p: c_int, a: usize, d: usize) -> c_long;
    fn waitpid(p: c_int, s: *mut c_int, o: c_int) -> c_int;
    fn malloc(n: usize) -> *mut u8;
    fn snprintf(b: *mut c_char, n: usize, f: *const c_char, ...) -> c_int;
    fn strtoul(s: *const c_char, e: *mut *mut c_char, b: c_int) -> c_ulong;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn strstr(a: *const c_char, b: *const c_char) -> *mut c_char;
}
#[panic_handler]
fn p(_: &core::panic::PanicInfo) -> ! {
    unsafe { exit(99) }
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
// facil <pid> [w]: busca en el programa de la TV los ajustes guardados (iguales al archivo) y, con w, pone "Facil navegacion" en 0.
const FIRMA: u32 = 0x33fb8b60;
const LARGO: usize = 0xc78;
const TROZO: usize = 0x40000;
const FLAG: usize = 0xc65; // desde la posicion 0x10 del archivo
#[no_mangle]
unsafe extern "C" fn principal(c: c_int, v: *const *const c_char) -> c_int {
    if c < 2 {
        exit(2)
    }
    let pid = atoi(*v.add(1));
    // facil <pid> p: solo lee. En que funcion esta el hilo principal: registros y direcciones de vuelta que hay en su pila.
    if c > 2 && *(*v.add(2)) as u8 == b'p' {
        alarm(3);
        if ptrace(16, pid, 0, 0) != 0 {
            exit(5)
        }
        let mut s = 0;
        waitpid(pid, &mut s, 0x40000000);
        let mut g = [0u64; 38];
        let r = ptrace(12, pid, 0, g.as_mut_ptr() as usize);
        let sp = g[29] as u32 as usize;
        let mut n = [0 as c_char; 64];
        snprintf(n.as_mut_ptr(), 64, c"/proc/%d/mem".as_ptr(), pid);
        let f = open(n.as_ptr(), 0);
        let mut w = [0u32; 2048];
        let k = pread64(f, w.as_mut_ptr() as _, 8192, sp as i64);
        ptrace(17, pid, 0, 0);
        close(f);
        printf(c"pc=%08x ra=%08x r=%d:".as_ptr(), g[34] as u32, g[31] as u32, r as c_int);
        let k = if k > 0 { k as usize / 4 } else { 0 };
        let mut m = 0;
        for x in &w[..k] {
            let x = *x;
            if x & 3 == 0 && ((0x400000..0xd30000).contains(&x) || (0x2b000000..0x35800000).contains(&x)) {
                printf(c" %x".as_ptr(), x);
                m += 1;
                if m > 150 {
                    break;
                }
            }
        }
        printf(c"\n".as_ptr());
        exit(0)
    }
    // facil <hilo PlayLogo> c: el dibujo del circulo pasa a ocultarse (salta a SetOpacity(0)). Solo si la instruccion es la esperada.
    if c > 2 && *(*v.add(2)) as u8 == b'c' {
        const D: usize = 0x329e9498;
        const VA: u32 = 0x8fb10040;
        const NU: u32 = 0x100000b3;
        alarm(5);
        if ptrace(16, pid, 0, 0) != 0 {
            printf(c"sin acceso\n".as_ptr());
            exit(5)
        }
        let mut s = 0;
        waitpid(pid, &mut s, 0x40000000);
        let mut n = [0 as c_char; 64];
        snprintf(n.as_mut_ptr(), 64, c"/proc/%d/mem".as_ptr(), pid);
        let f = open(n.as_ptr(), 0);
        let (mut a, mut z) = ([0u32; 1], [0u32; 1]);
        pread64(f, a.as_mut_ptr() as _, 4, D as i64);
        let r = if a[0] == VA { ptrace(5, pid, D, NU as usize) as c_int } else { -1 };
        pread64(f, z.as_mut_ptr() as _, 4, D as i64);
        ptrace(17, pid, 0, 0);
        printf(c"circulo antes=%08x ahora=%08x r=%d\n".as_ptr(), a[0], z[0], r);
        exit(if z[0] == NU { 0 } else { 6 })
    }
    let w = c > 2 && *(*v.add(2)) as u8 == b'w';
    let f = open(c"/CustomerBackup/user_setting.bin".as_ptr(), 0);
    let m = malloc(0x1000);
    if pread64(f, m as _, LARGO, 0x10) != LARGO as isize {
        exit(3)
    }
    close(f);
    let mut n = [0 as c_char; 64];
    snprintf(n.as_mut_ptr(), 64, c"/proc/%d/maps".as_ptr(), pid);
    let f = open(n.as_ptr(), 0);
    let t = malloc(0x40000);
    let mut k = 0usize;
    loop {
        let r = read(f, t.add(k) as _, 0x3f000 - k);
        if r <= 0 {
            break;
        }
        k += r as usize
    }
    *t.add(k) = 0;
    close(f);
    let b = malloc(TROZO + 0x1000);
    if b.is_null() || m.is_null() || t.is_null() {
        exit(4)
    }
    // si algo se traba, al terminar este proceso el nucleo suelta solo al programa de la TV
    alarm(8);
    if ptrace(16, pid, 0, 0) != 0 {
        printf(c"no se pudo mirar\n".as_ptr());
        exit(5)
    }
    let mut s = 0;
    waitpid(pid, &mut s, 0x40000000);
    snprintf(n.as_mut_ptr(), 64, c"/proc/%d/mem".as_ptr(), pid);
    let f = open(n.as_ptr(), 0);
    let (mut hay, mut sitio, mut leido) = (0, 0usize, 0usize);
    let mut l = t as *mut c_char;
    while *l != 0 {
        let mut e = l;
        while *e != 0 && *e as u8 != b'\n' {
            e = e.add(1)
        }
        let fin = *e == 0;
        *e = 0;
        let mut q = l;
        let a = strtoul(l, &mut q, 16) as usize;
        let z = strtoul(q.add(1), &mut q, 16) as usize;
        let pr = q.add(1);
        if *pr as u8 == b'r'
            && *pr.add(1) as u8 == b'w'
            && *pr.add(3) as u8 == b'p'
            && strstr(l, c"/dev/".as_ptr()).is_null()
            && z - a < 0x1000000
        {
            let mut o = a;
            while o < z {
                let q = (z - o).min(TROZO + LARGO);
                let r = pread64(f, b as _, q, o as i64);
                if r < LARGO as isize {
                    break;
                }
                leido += TROZO.min(q);
                let r = r as usize;
                let mut i = 0;
                while i + LARGO <= r && i < TROZO {
                    if *b.add(i) == *m && memcmp(b.add(i) as _, m as _, LARGO) == 0 {
                        let mut q = [0u32; 1];
                        pread64(f, q.as_mut_ptr() as _, 4, (o + i - 0x270) as i64);
                        printf(c"copia %08x firma %08x\n".as_ptr(), o + i, q[0]);
                        if q[0] == FIRMA {
                            hay += 1;
                            sitio = o + i;
                        }
                    }
                    i += 4;
                }
                o += TROZO;
            }
        }
        if fin {
            break;
        }
        l = e.add(1);
    }
    let mut b4 = [0u8; 4];
    let d = sitio + FLAG;
    let pal = d & !3;
    let mut hecho = 0;
    let mut ahora = [0u8; 4];
    if hay == 1 {
        pread64(f, b4.as_mut_ptr() as _, 4, pal as i64);
        ahora = b4;
        if w && b4[d & 3] == 1 {
            let mut x = b4;
            x[d & 3] = 0;
            hecho = if ptrace(5, pid, pal, u32::from_le_bytes(x) as usize) == 0 { 1 } else { -1 };
            pread64(f, ahora.as_mut_ptr() as _, 4, pal as i64);
        }
    }
    ptrace(17, pid, 0, 0);
    close(f);
    printf(
        c"copias=%d sitio=%08x leido=%u KB antes=%02x%02x%02x%02x ahora=%02x%02x%02x%02x ajuste=%d escrito=%d\n"
            .as_ptr(),
        hay,
        sitio,
        leido / 1024,
        b4[0] as c_int,
        b4[1] as c_int,
        b4[2] as c_int,
        b4[3] as c_int,
        ahora[0] as c_int,
        ahora[1] as c_int,
        ahora[2] as c_int,
        ahora[3] as c_int,
        ahora[d & 3] as c_int,
        hecho,
    );
    exit(0)
}
