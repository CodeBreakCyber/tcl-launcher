//! toca <ruta o dirección>: reproduce un video, una canción o un canal de internet con el decodificador de la TV (GStreamer 0.10 de fábrica).
//! toca -r <dirección>: descarga hasta 300 KB o 12 s y cuenta lo recibido; no usa pantalla ni sonido.
//! Órdenes en /tmp/toca.mando: p pausa o sigue, + adelanta, - atrasa, s termina.
//! Estado en /tmp/toca.est: «segundo total pausa». Al acabar escribe /tmp/toca.fin: 0 terminó, 1 error, 2 detenido.
#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]
use ayudantes::envivo::{Canal, Trozo};
use ayudantes::libc::*;
use core::ffi::*;
use core::mem::transmute;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering::Relaxed};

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

/// La TV necesita estas a la vista antes de cargar sus piezas.
unsafe fn previas() {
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
}

extern "C" {
    fn sleep(s: c_uint) -> c_uint;
    fn __errno_location() -> *mut c_int;
    fn memcpy(a: *mut c_void, b: *const c_void, n: usize) -> *mut c_void;
}
/// Dirección que baja nuestra conexión, y la entrada del reproductor donde se deja lo que llega.
static DIRECTO: AtomicPtr<c_char> = AtomicPtr::new(null_mut());
static CAIDO: AtomicBool = AtomicBool::new(false);

/// El reproductor acaba de crear su entrada: se prepara y empieza la descarga en otro hilo.
unsafe extern "C" fn entrada_lista(aparato: Cosa, _: Cosa, _: Cosa) {
    let (gst, objetos) = (carga(c"libgstreamer-0.10.so.0"), carga(c"libgobject-2.0.so.0"));
    let lee: unsafe extern "C" fn(Cosa, *const c_char, ...) = transmute(busca(objetos, c"g_object_get"));
    let pon: unsafe extern "C" fn(Cosa, *const c_char, ...) = transmute(busca(objetos, c"g_object_set"));
    let tipo: extern "C" fn(*const c_char) -> Cosa = transmute(busca(gst, c"gst_caps_from_string"));
    let mut e: Cosa = null_mut();
    lee(aparato, c"source".as_ptr(), &mut e as *mut Cosa, null::<c_void>());
    if e.is_null() {
        return;
    }
    let ts = tipo(c"video/mpegts, systemstream=(boolean)true, packetsize=(int)188".as_ptr());
    pon(e, c"caps".as_ptr(), ts, null::<c_void>());
    pon(e, c"block".as_ptr(), 1 as c_int, null::<c_void>());
    pon(e, c"max-bytes".as_ptr(), 1_500_000u64, null::<c_void>());
    let mut h: c_ulong = 0;
    let hilo: extern "C" fn(*mut c_ulong, *const c_void, extern "C" fn(Cosa) -> Cosa, Cosa) -> c_int =
        transmute(busca(carga(c"libpthread.so.0"), c"pthread_create"));
    hilo(&mut h, null(), descarga, e);
}
extern "C" fn descarga(entrada: Cosa) -> Cosa {
    unsafe {
        let (gst, app) = (carga(c"libgstreamer-0.10.so.0"), carga(c"libgstapp-0.10.so.0"));
        let nuevo: extern "C" fn(c_uint) -> Cosa = transmute(busca(gst, c"gst_buffer_new_and_alloc"));
        let mete: extern "C" fn(Cosa, Cosa) -> c_int = transmute(busca(app, c"gst_app_src_push_buffer"));
        let acabo: extern "C" fn(Cosa) -> c_int = transmute(busca(app, c"gst_app_src_end_of_stream"));
        let u = CStr::from_ptr(DIRECTO.load(Relaxed)).to_str().unwrap_or("");
        let mut mal = 0;
        // si se corta, se vuelve a entrar en el directo; a la quinta seguida se deja
        while mal < 5 && !PARAR.load(Relaxed) {
            let mut c = match Canal::abre(u) {
                Ok(c) => c,
                Err(e) => {
                    di(c"no abre", e);
                    mal += 1;
                    sleep(1);
                    continue;
                }
            };
            loop {
                // la entrada espera cuando está llena: así la descarga va al paso del video
                let mut cerrada = false;
                let r = c.trozo(&mut |p| {
                    let b = nuevo(p.len() as c_uint);
                    memcpy(*(b as *const Cosa).add(4), p.as_ptr() as _, p.len());
                    cerrada = mete(entrada, b) != 0 || PARAR.load(Relaxed);
                    (!cerrada).then_some(())
                });
                if cerrada {
                    return null_mut();
                }
                match r {
                    Trozo::Dado => mal = 0,
                    Trozo::Nada => {
                        sleep(c.espera);
                    }
                    Trozo::Fin => {
                        acabo(entrada);
                        return null_mut();
                    }
                    Trozo::Error(e) => {
                        di(c"corte", e);
                        mal += 1;
                        sleep(1);
                        break;
                    }
                }
            }
        }
        CAIDO.store(true, Relaxed);
        null_mut()
    }
}
unsafe fn di(que: &CStr, texto: &str) {
    printf(c"toca: %s: %.*s\n".as_ptr(), que.as_ptr(), texto.len() as c_int, texto.as_ptr());
    fflush(null_mut());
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
        previas();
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
        // «algo://» ya es una dirección; lo demás es un archivo
        let es_red = CStr::from_ptr(ruta).to_bytes().windows(3).any(|x| x == b"://");
        let uri = if es_red { ruta as *mut c_char } else { direccion(ruta, null(), null_mut()) };
        if aparato.is_null() || uri.is_null() {
            printf(c"toca: no se pudo preparar\n".as_ptr());
            acaba(ERROR)
        }
        // con candado, o video seguido sin lista: la descarga es nuestra y el reproductor solo recibe el video
        let u = CStr::from_ptr(uri).to_bytes();
        if u.starts_with(b"https://") || u.starts_with(b"http://") && !u.windows(5).any(|x| x == b".m3u8") {
            DIRECTO.store(uri, Relaxed);
            let une: extern "C" fn(Cosa, *const c_char, Cosa, Cosa, Cosa, c_int) -> c_ulong =
                transmute(busca(objetos, c"g_signal_connect_data"));
            une(aparato, c"notify::source".as_ptr(), entrada_lista as Cosa, null_mut(), null_mut(), 0);
            pon(aparato, c"uri".as_ptr(), c"appsrc://".as_ptr(), null::<c_void>());
        } else {
            pon(aparato, c"uri".as_ptr(), uri, null::<c_void>());
        }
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

static LLEGO: AtomicUsize = AtomicUsize::new(0);
unsafe extern "C" fn cuenta(_: Cosa, bufer: Cosa, _: Cosa, _: Cosa) {
    // GstBuffer 0.10: el tamaño va detrás de los datos
    LLEGO.fetch_add(*(bufer as *const u32).add(5) as usize, Relaxed);
}
/// Comprueba si la TV puede bajar un canal, sin tocar imagen ni sonido.
unsafe fn red(uri: *const c_char) -> ! {
    let u = CStr::from_ptr(uri).to_str().unwrap_or("");
    if u.contains("://") && !u.ends_with("#fabrica") {
        let mut n = 0;
        match Canal::abre(u) {
            Ok(mut c) => {
                di(c"abre", "bien");
                for _ in 0..2 {
                    let mut bien = n > 0;
                    let r = c.trozo(&mut |p| {
                        bien |= p.first() == Some(&0x47);
                        n += p.len();
                        // un video seguido no acaba: con 600 KB ya se sabe que llega
                        (bien && n < 600_000).then_some(())
                    });
                    match r {
                        Trozo::Error(e) => {
                            if !bien || n < 100_000 {
                                di(c"red", if bien { e } else { "no es TS" });
                                n = 0
                            }
                            break;
                        }
                        _ => {}
                    }
                }
            }
            Err(e) => {
                di(c"red", e);
                let m = ayudantes::conexion::MOTIVO.load(Relaxed);
                printf(c"paso %d, errno %d\n".as_ptr(), ayudantes::conexion::PASO.load(Relaxed), *__errno_location());
                if !m.is_null() {
                    di(c"motivo", &*m)
                }
            }
        }
        printf(c"red: %d KB\n".as_ptr(), (n / 1024) as c_int);
        fflush(null_mut());
        _exit(0)
    }
    previas();
    let (gst, objetos) = (carga(c"libgstreamer-0.10.so.0"), carga(c"libgobject-2.0.so.0"));
    let inicia: extern "C" fn(*mut c_int, *mut *mut *mut c_char) = transmute(busca(gst, c"gst_init"));
    let linea: extern "C" fn(*const c_char, *mut Cosa) -> Cosa = transmute(busca(gst, c"gst_parse_launch"));
    let toma: extern "C" fn(Cosa, *const c_char) -> Cosa = transmute(busca(gst, c"gst_bin_get_by_name"));
    let avisos: extern "C" fn(Cosa) -> Cosa = transmute(busca(gst, c"gst_element_get_bus"));
    let estado: extern "C" fn(Cosa, c_int) -> c_int = transmute(busca(gst, c"gst_element_set_state"));
    let espera: extern "C" fn(Cosa, u64, c_int) -> Cosa = transmute(busca(gst, c"gst_bus_timed_pop_filtered"));
    let error: extern "C" fn(Cosa, *mut Cosa, *mut *mut c_char) = transmute(busca(gst, c"gst_message_parse_error"));
    let une: extern "C" fn(Cosa, *const c_char, Cosa, Cosa, Cosa, c_int) -> c_ulong =
        transmute(busca(objetos, c"g_signal_connect_data"));
    inicia(null_mut(), null_mut());
    let mut t = [0 as c_char; 1024];
    snprintf(
        t.as_mut_ptr(),
        t.len(),
        c"hlssrc location=\"%s\" ! fakesink name=f signal-handoffs=true sync=false".as_ptr(),
        uri,
    );
    let mut mal: Cosa = null_mut();
    let p = linea(t.as_ptr(), &mut mal);
    if p.is_null() {
        let m = if mal.is_null() { c"?".as_ptr() } else { *(mal as *const *const c_char).add(2) };
        printf(c"red: no se pudo preparar: %s\n".as_ptr(), m);
        acaba(ERROR)
    }
    une(toma(p, c"f".as_ptr()), c"handoff".as_ptr(), cuenta as Cosa, null_mut(), null_mut(), 0);
    estado(p, SONANDO);
    let (av, mut m) = (avisos(p), null_mut());
    for _ in 0..24 {
        m = espera(av, 500_000_000, AVISO_FIN | AVISO_ERROR);
        if !m.is_null() || LLEGO.load(Relaxed) > 300_000 {
            break;
        }
    }
    if !m.is_null() && *(m as *const c_int).add(6) == AVISO_ERROR {
        let (mut e, mut detalle): (Cosa, *mut c_char) = (null_mut(), null_mut());
        error(m, &mut e, &mut detalle);
        printf(c"red: error %s\n".as_ptr(), if e.is_null() { c"?".as_ptr() } else { *(e as *const *const c_char).add(2) });
    }
    printf(c"red: %d KB\n".as_ptr(), (LLEGO.load(Relaxed) / 1024) as c_int);
    fflush(null_mut());
    _exit(0)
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
    // si a la TV le falta memoria, que cierre esto y no el programa de la TV
    let f = open(c"/proc/self/oom_score_adj".as_ptr(), 1);
    if f >= 0 {
        write(f, c"1000".as_ptr() as _, 4);
        close(f);
    }
    if c > 2 && CStr::from_ptr(*v.add(1)) == c"-r" {
        red(*v.add(2))
    }
    let canal = CStr::from_ptr(*v.add(1)).to_bytes().windows(3).any(|x| x == b"://");
    let r = Reproductor::nuevo(*v.add(1));
    let (mut ultimo, mut quieto) = (0i64, 0);
    let (mut pausa, mut total) = (false, 0i64);
    let como = loop {
        let mut fin = r.aviso();
        if CAIDO.load(Relaxed) {
            fin = Some(ERROR);
        }
        if PARAR.load(Relaxed) {
            fin = Some(DETENIDO);
        }
        let mut va = r.tiempo(r.posicion).unwrap_or(0);
        total = r.tiempo(r.duracion).unwrap_or(total);
        // en directo la TV inventa una duración de semanas
        if canal {
            total = 0
        }
        let mut b = [0u8; 8];
        for &o in ordenes(&mut b) {
            match o {
                b'p' => {
                    pausa = !pausa;
                    (r.estado)(r.aparato, if pausa { PAUSA } else { SONANDO });
                }
                b's' => fin = Some(DETENIDO),
                // un canal en directo no tiene adónde saltar
                b'+' | b'-' if total > 0 || !canal => {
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
        // canal que no arranca o se queda parado unos 25 s: se da por caído
        if canal && !pausa {
            quieto = if va != ultimo { 0 } else { quieto + 1 };
            ultimo = va;
            if quieto > 165 {
                printf(c"toca: canal parado\n".as_ptr());
                fin = Some(ERROR)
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
