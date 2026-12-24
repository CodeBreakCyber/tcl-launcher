//! foto <archivo> <salida.565>: abre una foto JPG, PNG o BMP, la endereza y la ajusta a 1280x720 (RGB565).
//! Va aparte del menú: si la foto está dañada o es enorme, solo termina este programa.
//! Los JPG los abre la biblioteca de la propia TV, que sabe reducirlos mientras lee y gasta mucha menos memoria.
#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]
extern crate alloc;
use alloc::{vec, vec::Vec};
use ayudantes::imagen::{self, Fallo, Imagen};
use ayudantes::libc::*;
use core::ffi::*;
use core::mem::{offset_of, size_of, transmute, zeroed};
use core::ptr::null_mut;

ayudantes::entrada!();

/// Lo que se usa de `jpeg_decompress_struct` (libjpeg 6.2). Lo que no hace falta va como relleno.
#[repr(C)]
struct Jpeg {
    errores: *mut Errores,
    _a: [u32; 6],
    ancho: u32,
    alto: u32,
    _b: u32,
    color: c_int,
    color_salida: c_int,
    escala_num: u32,
    escala_den: u32,
    _c: [u32; 4],
    metodo: c_int,
    _d: [u32; 9],
    ancho_salida: u32,
    alto_salida: u32,
    _e: [u32; 5],
    linea: u32,
    _f: [u32; 40],
    marcas: *const Marca,
    _g: [u32; 39],
}
#[repr(C)]
struct Errores {
    fatal: extern "C" fn(*mut Jpeg),
    emite: extern "C" fn(*mut Jpeg, c_int),
    escribe: extern "C" fn(*mut Jpeg),
    _a: [u32; 2],
    codigo: c_int,
    _b: [u32; 27],
}
#[repr(C)]
struct Marca {
    sigue: *const Marca,
    tipo: u8,
    _largo_original: u32,
    largo: u32,
    datos: *const u8,
}
// Si algo se corre de sitio, no compila.
const _: () = {
    assert!(size_of::<Jpeg>() == 464 && size_of::<Errores>() == 132);
    assert!(offset_of!(Jpeg, ancho) == 28 && offset_of!(Jpeg, color) == 40 && offset_of!(Jpeg, escala_num) == 48);
    assert!(offset_of!(Jpeg, metodo) == 72 && offset_of!(Jpeg, ancho_salida) == 112 && offset_of!(Jpeg, linea) == 140);
    assert!(offset_of!(Jpeg, marcas) == 304 && offset_of!(Errores, codigo) == 20 && offset_of!(Marca, largo) == 12);
};
const RGB: c_int = 2;
const CMYK: c_int = 4;
const YCCK: c_int = 5;
const RAPIDO: c_int = 1;
const EXIF: c_int = 0xe1;

fn falla(n: c_int) -> ! {
    unsafe {
        printf(c"foto: error %d\n".as_ptr(), n);
        fflush(null_mut());
        _exit(n)
    }
}
extern "C" fn jpeg_fatal(j: *mut Jpeg) {
    unsafe { printf(c"foto: jpeg codigo %d\n".as_ptr(), (*(*j).errores).codigo) };
    falla(5)
}
extern "C" fn jpeg_emite(_: *mut Jpeg, _: c_int) {}
extern "C" fn jpeg_escribe(_: *mut Jpeg) {}

/// Reserva sin tumbar el programa si no hay memoria.
fn reserva(n: usize) -> Vec<u8> {
    let mut v = Vec::new();
    if v.try_reserve_exact(n).is_err() {
        falla(6)
    }
    v.resize(n, 0);
    v
}

/// Cuánto reducir mientras se lee: 1, 2, 4 u 8 veces.
fn reduccion(ancho: u32, alto: u32, giro: u8) -> u32 {
    let (w, h) = if giro > 4 { (alto, ancho) } else { (ancho, alto) };
    let mut d = 1;
    while d < 8 && w / (d * 2) >= 1100 && h / (d * 2) >= 620 {
        d *= 2;
    }
    while d < 8 && ancho as u64 * alto as u64 / (d * d) as u64 > 6_000_000 {
        d *= 2;
    }
    d
}

unsafe fn abre_jpeg(f: *mut Archivo) -> (Imagen, u8) {
    let lib = dlopen(c"libjpeg.so.62".as_ptr(), 2);
    if lib.is_null() {
        falla(7)
    }
    let busca = |n: &CStr| -> *mut c_void {
        let p = dlsym(lib, n.as_ptr());
        if p.is_null() {
            falla(8)
        }
        p
    };
    let std_error: extern "C" fn(*mut Errores) -> *mut Errores = transmute(busca(c"jpeg_std_error"));
    let crea: extern "C" fn(*mut Jpeg, c_int, usize) = transmute(busca(c"jpeg_CreateDecompress"));
    let desde: extern "C" fn(*mut Jpeg, *mut Archivo) = transmute(busca(c"jpeg_stdio_src"));
    let guarda: extern "C" fn(*mut Jpeg, c_int, c_uint) = transmute(busca(c"jpeg_save_markers"));
    let cabecera: extern "C" fn(*mut Jpeg, c_int) -> c_int = transmute(busca(c"jpeg_read_header"));
    let empieza: extern "C" fn(*mut Jpeg) -> c_int = transmute(busca(c"jpeg_start_decompress"));
    let lineas: extern "C" fn(*mut Jpeg, *mut *mut u8, u32) -> u32 = transmute(busca(c"jpeg_read_scanlines"));

    // La biblioteca los toca por su cuenta: se manejan siempre por puntero.
    let mut errores = core::mem::MaybeUninit::<Errores>::zeroed();
    let mut jpeg: Jpeg = zeroed();
    let (e, j) = (errores.as_mut_ptr(), &raw mut jpeg);
    (*j).errores = std_error(e);
    (*e).fatal = jpeg_fatal;
    (*e).emite = jpeg_emite;
    (*e).escribe = jpeg_escribe;
    crea(j, 62, size_of::<Jpeg>());
    desde(j, f);
    guarda(j, EXIF, 0xffff);
    cabecera(j, 1);

    let mut giro = 1;
    let mut m = (*j).marcas;
    while !m.is_null() {
        if (*m).tipo as c_int == EXIF {
            let g = imagen::giro_exif(core::slice::from_raw_parts((*m).datos, (*m).largo as usize));
            if g > 1 {
                giro = g;
            }
        }
        m = (*m).sigue;
    }
    if [CMYK, YCCK].contains(&(*j).color) {
        falla(9)
    }
    (*j).escala_num = 1;
    (*j).escala_den = reduccion((*j).ancho, (*j).alto, giro);
    (*j).color_salida = RGB;
    (*j).metodo = RAPIDO;
    empieza(j);
    let (ancho, alto) = ((*j).ancho_salida as usize, (*j).alto_salida as usize);
    let mut datos = reserva(ancho * alto * 3);
    while (*j).linea < (*j).alto_salida {
        let mut fila = datos.as_mut_ptr().add((*j).linea as usize * ancho * 3);
        if lineas(j, &mut fila, 1) < 1 {
            break;
        }
    }
    (Imagen { datos, ancho, alto, canales: 3 }, giro)
}

unsafe fn abre_otra(f: *mut Archivo) -> Imagen {
    fseek(f, 0, 2);
    let n = ftell(f);
    fseek(f, 0, 0);
    if n <= 0 || n > 30 << 20 {
        falla(10)
    }
    let mut b = reserva(n as usize);
    if fread(b.as_mut_ptr() as _, 1, b.len(), f) != b.len() {
        falla(6)
    }
    match imagen::abrir(&b) {
        Ok(i) => i,
        Err(Fallo::Enorme) => falla(11),
        Err(Fallo::Danada) => falla(12),
    }
}

#[no_mangle]
unsafe extern "C" fn principal(c: c_int, v: *const *const c_char) -> c_int {
    caer_en_silencio();
    if c < 3 {
        return 2;
    }
    alarm(25);
    nice(5);
    limitar_memoria(90 << 20);
    let (entrada, salida) = (*v.add(1), *v.add(2));
    let f = fopen(entrada, c"rb".as_ptr());
    if f.is_null() {
        falla(3)
    }
    let mut firma = [0u8; 4];
    if fread(firma.as_mut_ptr() as _, 1, 4, f) != 4 {
        falla(4)
    }
    fseek(f, 0, 0);
    let (foto, giro) = if firma.starts_with(&[0xff, 0xd8]) { abre_jpeg(f) } else { (abre_otra(f), 1) };
    let p = imagen::ajustar(&foto, giro);

    // Se escribe con otro nombre y se cambia al final: el menú nunca ve una foto a medias.
    let mut previo = vec![0 as c_char; CStr::from_ptr(salida).to_bytes().len() + 3];
    snprintf(previo.as_mut_ptr(), previo.len(), c"%s.n".as_ptr(), salida);
    let g = fopen(previo.as_ptr(), c"wb".as_ptr());
    if g.is_null() || fwrite(p.puntos.as_ptr() as _, 2, p.puntos.len(), g) != p.puntos.len() || fclose(g) != 0 {
        falla(13)
    }
    if rename(previo.as_ptr(), salida) != 0 {
        falla(14)
    }
    printf(c"foto: bien %dx%d giro %d\n".as_ptr(), p.ancho, p.alto, giro as c_int);
    0
}
