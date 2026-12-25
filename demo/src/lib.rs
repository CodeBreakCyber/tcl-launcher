//! El menú de la TV dentro del navegador: son los mismos archivos de dibujo y teclas que corren en la TV.
//! Aquí los datos (volumen, red, hora) los pone la página; en la TV los da el aparato.

extern crate alloc;
#[path = "../../launcher/src/gfx.rs"]
#[allow(dead_code)]
mod gfx;
#[path = "../../launcher/src/iconos.rs"]
#[allow(dead_code)]
mod iconos;
#[path = "../../launcher/src/nuevo.rs"]
#[allow(dead_code)]
mod nuevo;
#[path = "../../launcher/src/reloj.rs"]
mod reloj;
#[path = "../../launcher/src/ui.rs"]
#[allow(dead_code)]
mod ui;
use alloc::{vec, vec::Vec};
use core::ptr::addr_of_mut;
use ui::*;
struct S {
    u: Ui,
    l: gfx::Lienzo,
    d: Vivo,
    foto: Vec<u16>,
    txt: Vec<u8>,
}
static mut E: Option<S> = None;
fn s() -> &'static mut S {
    unsafe {
        (*addr_of_mut!(E)).get_or_insert_with(|| {
            let mut u = Ui::new();
            u.nfondos = 17;
            let mut d = Vivo::default();
            d.v = [15, 0, 1, 50, 100, 50, 50, 100, 0, 50, 50, 0, 1, 1, 2, 1];
            d.wifi = 90;
            d.red = "Wi-Fi".into();
            d.fuente = 24;
            // Datos de ejemplo: en la TV salen los de verdad.
            d.ip = "192.168.1.20".into();
            d.mem = "96 MB libres de 228".into();
            d.disco = "150 MB libres".into();
            d.encendida = "2 h 14 min".into();
            d.redes = vec![("Mi casa".into(), 95, true), ("Vecino".into(), 48, true)];
            S { u, l: gfx::Lienzo::new(1280, 720), d, foto: vec![0; 1280 * 720], txt: vec![0; 256] }
        })
    }
}
const LISTA: &str = include_str!("../canales");
#[no_mangle]
pub extern "C" fn lienzo() -> *const u32 {
    s().l.b.as_ptr()
}
#[no_mangle]
pub extern "C" fn foto() -> *mut u16 {
    s().foto.as_mut_ptr()
}
#[no_mangle]
pub extern "C" fn texto() -> *mut u8 {
    s().txt.as_mut_ptr()
}
/// Texto que la página dejó en `texto()`: 0 fecha, 1 ciudad, 2 encendida.
#[no_mangle]
pub extern "C" fn pon_texto(q: u32, n: usize) {
    let e = s();
    let t = alloc::string::String::from_utf8_lossy(&e.txt[..n.min(256)]).into_owned();
    match q {
        0 => e.d.fecha = t,
        1 => {
            if let Some(c) = &mut e.d.clima {
                c.ciudad = t
            }
        }
        _ => e.d.encendida = t,
    }
}
#[no_mangle]
pub extern "C" fn clima(icono: u32, grados: i32) {
    s().d.clima =
        Some(Clima { icono: icono as u8, ahora: grados, ciudad: alloc::string::String::new(), dias: Vec::new() });
    s().u.todo()
}
#[no_mangle]
pub extern "C" fn hora(h: u32, m: u32, g: u32) {
    let e = s();
    let n = Some((h, m));
    e.d.seg = g;
    if e.d.hora != n {
        e.d.hora = n;
        e.u.vivo(true, false, false)
    } else {
        e.u.segundo((h, m))
    }
}
#[no_mangle]
pub extern "C" fn fondo() -> u32 {
    s().u.fondo as u32
}
#[no_mangle]
pub extern "C" fn pon_fondo(i: u32) {
    let e = s();
    e.u.fondo = i as usize % 17;
    e.u.todo()
}
/// Toma una app para moverla; si no está en el menú, la pone.
#[no_mangle]
pub extern "C" fn toma(a: u32) {
    let e = s();
    e.u.suelta_app();
    e.u.al_inicio();
    e.u.agarra(a as usize % NA)
}
/// La app tomada más uno; 0 si ninguna.
#[no_mangle]
pub extern "C" fn tomada() -> u32 {
    let u = &s().u;
    if u.toma { u.ed as u32 + 1 } else { 0 }
}
/// La app tomada está dada la vuelta, con «Quitar» detrás.
#[no_mangle]
pub extern "C" fn volteada() -> u32 {
    s().u.voltea as u32
}
/// Volteada y esperando el OK para quitar (muestra el visto).
#[no_mangle]
pub extern "C" fn confirmando() -> u32 {
    s().u.confirma as u32
}
/// La app del puesto `i`, o -1.
#[no_mangle]
pub extern "C" fn cual(i: u32) -> i32 {
    s().u.visibles().get(i as usize).map_or(-1, |a| *a as i32)
}
/// Dónde está en la Tira el puesto `i`: 0 x, 1 y, 2 ancho, 3 alto.
#[no_mangle]
pub extern "C" fn caja(i: u32, q: u32) -> i32 {
    let r = s().u.caja_tira(i as usize);
    [r.0, r.1, r.2, r.3][q as usize % 4]
}
#[no_mangle]
pub extern "C" fn lleva(j: u32) {
    s().u.lleva_app(j as usize)
}
#[no_mangle]
pub extern "C" fn esta(a: u32) -> u32 {
    s().u.apps.contains(&(a as usize)) as u32
}
/// Una opción de Aspecto: 1 iconos, 2 tamaño, 7 vidrio, 8 bandeja, 9 lo elegido, 10 animación, 5 barra.
#[no_mangle]
pub extern "C" fn pon_opcion(k: u32, v: u32) {
    let e = s();
    if (k, v) == (1, v.min(2)) || (k, v) == (2, v.min(2)) || (k, v) == (7, v.min(3)) || (k, v) == (8, v.min(1)) || (k, v) == (9, v.min(2)) || (k, v) == (10, v.min(4)) || (k, v) == (5, v.min(3)) {
        while e.u.val(k as usize) != v as usize && e.u.opciones(k as usize).contains(&(v as usize)) {
            e.u.elige(k as usize, 1)
        }
    }
}
/// Un nivel de imagen o de sonido, en el orden de `V`.
#[no_mangle]
pub extern "C" fn pon_valor(i: u32, x: i32) {
    let e = s();
    if let Some(v) = e.d.v.get_mut(i as usize) {
        *v = x
    }
    e.u.todo()
}
/// Tamaño de la hora: 0 grande, 1 mediano, 2 pequeño.
#[no_mangle]
pub extern "C" fn pon_tam_hora(v: u32) {
    let e = s();
    e.u.reloj[1] = v.min(2) as usize;
    e.u.todo()
}
#[no_mangle]
pub extern "C" fn pon_color(v: u32) {
    let e = s();
    e.u.acento = v as usize % 4;
    e.u.todo()
}
/// Estilo del menú, con sus posiciones de fábrica: 0 tarjetas, 1 muelle, 2 tira, 3 panel.
#[no_mangle]
pub extern "C" fn pon_estilo(i: u32) {
    let e = s();
    e.u.est = [[0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 0], [1, 0, 1, 1, 0, 0, 0, 2, 1, 0, 0], [2, 0, 1, 0, 3, 2, 0, 2, 0, 0, 0], [3, 0, 1, 2, 0, 1, 0, 2, 0, 0, 0]][i as usize % 4];
    e.u.todo()
}
#[no_mangle]
pub extern "C" fn pon_reloj(i: u32) {
    let e = s();
    e.u.reloj[0] = i as usize % reloj::DISENO.len();
    e.u.todo()
}
/// Como recién instalado: las apps en su orden y sin nada movido.
#[no_mangle]
pub extern "C" fn de_cero() {
    let e = s();
    e.u = Ui::new();
    e.u.nfondos = 17;
    e.d.cat = 0;
    e.d.arch.clear()
}
#[no_mangle]
pub extern "C" fn todo() {
    s().u.todo()
}
#[no_mangle]
pub extern "C" fn inicio() {
    let e = s();
    e.u.abre = None;
    e.u.al_inicio()
}
/// 0 nada, 1 cambió el fondo, 2 pidió abrir algo (cuál: `que()`), 3 apagar.
#[no_mangle]
pub extern "C" fn tecla(k: u32) -> u32 {
    let e = s();
    // 9: directo a la barra, para las escenas de la página
    if k == 9 {
        e.u.a_riel();
        return 0;
    }
    let k = [K::Arriba, K::Abajo, K::Izq, K::Der, K::Ok, K::Largo, K::Atras, K::Inicio, K::Menu][k as usize % 9];
    let r = match e.u.tecla(k, &e.d) {
        Pide::Fondo => 1,
        Pide::Pon(v, x) => {
            e.d.v[v as usize] = x;
            0
        }
        Pide::Fabrica => {
            for (k, x) in [(2, 1), (3, 50), (4, 100), (5, 50), (6, 50), (13, 1), (14, 2), (15, 1)] {
                e.d.v[k] = x
            }
            e.u.todo();
            0
        }
        Pide::Canales => {
            let t = ui::junta(LISTA, "");
            ui::apunta(&t, &mut e.d);
            ui::canales(&t, &mut e.d, &mut Vec::new(), 1);
            e.u.gf = 1;
            e.u.col = 0;
            e.u.todo();
            0
        }
        Pide::Ver(j) => {
            ui::canales(&ui::junta(LISTA, ""), &mut e.d, &mut Vec::new(), j);
            0
        }
        Pide::Anade => {
            e.u.anade();
            0
        }
        // la página no reproduce canales
        Pide::Abre(_) if e.d.cat == ui::CANALES => 0,
        // en la página no hay TV que lo compruebe: se enseña cómo queda el último paso
        Pide::Prueba => {
            e.u.nuevo.res = 1;
            e.u.todo();
            0
        }
        Pide::Guarda => {
            e.u.atras();
            0
        }
        Pide::Sube if e.d.cat == ui::CANALES => {
            e.d.cat = 0;
            e.d.arch.clear();
            e.u.atras();
            0
        }
        Pide::Orden(o) => {
            let n = o.len().min(256);
            e.txt[..n].copy_from_slice(&o.as_bytes()[..n]);
            e.txt[255] = n as u8;
            2
        }
        Pide::Apagar => 3,
        Pide::Redes => {
            e.u.todo();
            0
        }
        _ => 0,
    };
    e.u.ajustar(&e.d);
    r
}
/// Un cuadro más de la animación; 1 si todavía sigue.
#[no_mangle]
pub extern "C" fn anima(ms: i32) -> u32 {
    s().u.anima(ms) as u32
}
#[no_mangle]
pub extern "C" fn pinta() -> u32 {
    let e = s();
    let f = core::mem::take(&mut e.foto);
    let n = e.u.pintar(&mut e.l, &f, &e.d).len();
    e.foto = f;
    n as u32
}
