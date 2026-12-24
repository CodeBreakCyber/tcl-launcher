//! toca <ruta>: reproduce un video o una canción con el decodificador de la TV (GStreamer 0.10 de fábrica).
//! Órdenes en /tmp/toca.mando: p pausa o sigue, + adelanta, - atrasa, s termina.
//! Estado en /tmp/toca.est: «segundo total pausa». Al acabar escribe /tmp/toca.fin: 0 terminó, 1 error, 2 detenido.
#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]
use ayudantes::libc::*;
use core::ffi::*;
use core::mem::transmute;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

ayudantes::entrada!();

const MANDO: &CStr = c"/tmp/toca.mando";
const ESTADO: &CStr = c"/tmp/toca.est";
const FIN: &CStr = c"/tmp/toca.fin";
const TERMINO: c_int = 0;
const ERROR: c_int = 1;
const DETENIDO: c_int = 2;

const SEGUNDO: i64 = 1_000_000_000;
const SALTO: i64 = 15 * SEGUNDO;
// Valores de GStreamer 0.10.
const APAGADO: c_int = 1;
const PAUSA: c_int = 3;
const SONANDO: c_int = 4;
const EN_TIEMPO: c_int = 3;
const SALTO_LIMPIO: c_int = 1 | 4;
const AVISO_FIN: c_int = 1;
const AVISO_ERROR: c_int = 2;
const PEREZOSA_Y_COMPARTIDA: c_int = 1 | 4;

type Cosa = *mut c_void;

static PARAR: AtomicBool = AtomicBool::new(false);
extern "C" fn detener(_: c_int) {
    PARAR.store(true, Relaxed);
}

/// Escribe el archivo de una vez: quien lo lea nunca lo ve a medias.
unsafe fn escribe(nombre: &CStr, texto: *const c_char) {
    let mut previo = [0 as c_char; 64];
    snprintf(previo.as_mut_ptr(), previo.len(), c"%s.n".as_ptr(), nombre.as_ptr());
    let f = open(previo.as_ptr(), 0x301, 0o644 as c_int);
    if f >= 0 {
        let t = CStr::from_ptr(texto).to_bytes();
        write(f, t.as_ptr() as _, t.len());
        close(f);
        rename(previo.as_ptr(), nombre.as_ptr());
    }
}

unsafe fn acaba(como: c_int) -> ! {
    let mut t = [0 as c_char; 8];
    snprintf(t.as_mut_ptr(), t.len(), c"%d".as_ptr(), como);
    escribe(FIN, t.as_ptr());
    printf(c"toca: fin %d\n".as_ptr(), como);
    fflush(null_mut());
    _exit(if como == ERROR { 1 } else { 0 })
}

unsafe fn busca(lib: Cosa, nombre: &CStr) -> Cosa {
    let p = dlsym(lib, nombre.as_ptr());
    if p.is_null() {
        printf(c"toca: falta %s\n".as_ptr(), nombre.as_ptr());
        acaba(ERROR)
    }
    p
}

unsafe fn carga(nombre: &CStr) -> Cosa {
    let l = dlopen(nombre.as_ptr(), PEREZOSA_Y_COMPARTIDA);
    if l.is_null() {
        printf(c"toca: %s\n".as_ptr(), dlerror());
        acaba(ERROR)
    }
    l
}

type Consulta = extern "C" fn(Cosa, *mut c_int, *mut i64) -> c_int;

struct Reproductor {
    aparato: Cosa,
    avisos: Cosa,
    estado: extern "C" fn(Cosa, c_int) -> c_int,
    espera: extern "C" fn(Cosa, u64, c_int) -> Cosa,
    error: extern "C" fn(Cosa, *mut Cosa, *mut *mut c_char),
    posicion: Consulta,
    duracion: Consulta,
    salta: extern "C" fn(Cosa, c_int, c_int, i64) -> c_int,
}

impl Reproductor {
    unsafe fn nuevo(ruta: *const c_char) -> Reproductor {
        // La TV necesita estas a la vista antes de cargar sus decodificadores.
        for n in [
            c"libpthread.so.0",
            c"librt.so.1",
            c"libstdc++.so.6",
            c"liblinux.so",
            c"libMMAPInfo.so",
            c"libsysteminfo.so",
            c"libDBC.so",
        ] {
            if dlopen(n.as_ptr(), PEREZOSA_Y_COMPARTIDA).is_null() {
                printf(c"toca: %s\n".as_ptr(), dlerror());
            }
        }
        let (gst, objetos, glib) =
            (carga(c"libgstreamer-0.10.so.0"), carga(c"libgobject-2.0.so.0"), carga(c"libglib-2.0.so.0"));
        let inicia: extern "C" fn(*mut c_int, *mut *mut *mut c_char) = transmute(busca(gst, c"gst_init"));
        let fabrica: extern "C" fn(*const c_char, *const c_char) -> Cosa =
            transmute(busca(gst, c"gst_element_factory_make"));
        let avisos: extern "C" fn(Cosa) -> Cosa = transmute(busca(gst, c"gst_element_get_bus"));
        let pon: unsafe extern "C" fn(Cosa, *const c_char, ...) = transmute(busca(objetos, c"g_object_set"));
        let direccion: extern "C" fn(*const c_char, *const c_char, Cosa) -> *mut c_char =
            transmute(busca(glib, c"g_filename_to_uri"));

        inicia(null_mut(), null_mut());
        let aparato = fabrica(c"playbin2".as_ptr(), c"p".as_ptr());
        let uri = direccion(ruta, null(), null_mut());
        if aparato.is_null() || uri.is_null() {
            printf(c"toca: no se pudo preparar\n".as_ptr());
            acaba(ERROR)
        }
        pon(aparato, c"uri".as_ptr(), uri, null::<c_void>());
        let r = Reproductor {
            aparato,
            avisos: avisos(aparato),
            estado: transmute(busca(gst, c"gst_element_set_state")),
            espera: transmute(busca(gst, c"gst_bus_timed_pop_filtered")),
            error: transmute(busca(gst, c"gst_message_parse_error")),
            posicion: transmute(busca(gst, c"gst_element_query_position")),
            duracion: transmute(busca(gst, c"gst_element_query_duration")),
            salta: transmute(busca(gst, c"gst_element_seek_simple")),
        };
        printf(c"toca: empieza r=%d %s\n".as_ptr(), (r.estado)(aparato, SONANDO), uri);
        fflush(null_mut());
        r
    }

    /// Espera hasta 0,15 s. Dice cómo terminó, si terminó.
    unsafe fn aviso(&self) -> Option<c_int> {
        let m = (self.espera)(self.avisos, 150_000_000, AVISO_FIN | AVISO_ERROR);
        if m.is_null() {
            return None;
        }
        if *(m as *const c_int).add(6) == AVISO_FIN {
            return Some(TERMINO);
        }
        let (mut e, mut detalle): (Cosa, *mut c_char) = (null_mut(), null_mut());
        (self.error)(m, &mut e, &mut detalle);
        let texto = if e.is_null() { c"?".as_ptr() } else { *(e as *const *const c_char).add(2) };
        printf(c"toca: error %s | %s\n".as_ptr(), texto, if detalle.is_null() { c"".as_ptr() } else { detalle });
        Some(ERROR)
    }

    fn tiempo(&self, cual: Consulta) -> Option<i64> {
        let (mut formato, mut t) = (EN_TIEMPO, 0);
        (cual(self.aparato, &mut formato, &mut t) != 0 && t > 0).then_some(t)
    }
}

/// Órdenes que dejó el menú desde la última vez.
unsafe fn ordenes(b: &mut [u8; 8]) -> &[u8] {
    let f = open(MANDO.as_ptr(), 0);
    if f < 0 {
        return &[];
    }
    let n = read(f, b.as_mut_ptr() as _, b.len());
    close(f);
    unlink(MANDO.as_ptr());
    &b[..n.max(0) as usize]
}

#[no_mangle]
unsafe extern "C" fn principal(c: c_int, v: *const *const c_char) -> c_int {
    caer_en_silencio();
    if c < 2 {
        return 2;
    }
    signal(15, detener);
    signal(2, detener);
    for n in [FIN, ESTADO, MANDO] {
        unlink(n.as_ptr());
    }
    let r = Reproductor::nuevo(*v.add(1));
    let (mut pausa, mut total) = (false, 0i64);
    let como = loop {
        let mut fin = r.aviso();
        if PARAR.load(Relaxed) {
            fin = Some(DETENIDO);
        }
        let mut va = r.tiempo(r.posicion).unwrap_or(0);
        total = r.tiempo(r.duracion).unwrap_or(total);
        let mut b = [0u8; 8];
        for &o in ordenes(&mut b) {
            match o {
                b'p' => {
                    pausa = !pausa;
                    (r.estado)(r.aparato, if pausa { PAUSA } else { SONANDO });
                }
                b's' => fin = Some(DETENIDO),
                b'+' | b'-' => {
                    va += if o == b'+' { SALTO } else { -SALTO };
                    if total > 0 {
                        va = va.min(total - 2 * SEGUNDO);
                    }
                    va = va.max(0);
                    (r.salta)(r.aparato, EN_TIEMPO, SALTO_LIMPIO, va);
                }
                _ => {}
            }
        }
        let mut t = [0 as c_char; 64];
        let segundos = |n: i64| (n / SEGUNDO) as c_int;
        snprintf(t.as_mut_ptr(), t.len(), c"%d %d %d".as_ptr(), segundos(va), segundos(total), pausa as c_int);
        escribe(ESTADO, t.as_ptr());
        if let Some(como) = fin {
            break como;
        }
    };
    (r.estado)(r.aparato, APAGADO);
    acaba(como)
}
