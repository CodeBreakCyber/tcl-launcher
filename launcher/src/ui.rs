//! Diseño «Riel»: menú lateral, reloj grande y tablero. Sin nada específico de la TV: se prueba igual en la laptop.
use crate::{gfx::*, iconos as ic, nuevo::*, reloj::*};
use alloc::{format, string::String, vec::Vec};
#[path = "estilo.rs"]
pub mod estilo;
use estilo::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum P {
    Inicio,
    Fuentes,
    Ajustes,
    Imagen,
    Sonido,
    Aspecto,
    Sistema,
    Apagar,
    Reposo,
    Red,
    Apps,
    Usb,
    Foto,
    Toca,
    Panel,
    Reloj,
    Nuevo,
    Posicion,
    Mover,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum K {
    Arriba,
    Abajo,
    Izq,
    Der,
    Ok,
    Largo,
    Atras,
    Inicio,
    Menu,
    CanalMas,
    CanalMenos,
}
/// Lo que la pantalla le pide a la TV.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pide {
    Nada,
    Orden(&'static str),
    Pon(V, i32),
    Fabrica,
    Apagar,
    Fondo,
    Redes,
    Usb,
    Archivos,
    Canales,
    Abre(usize),
    /// De la lista de canales: pasar a ese canal, mirar un grupo, añadir uno propio.
    Salta(usize),
    /// Del asistente para añadir un canal, y quitar uno propio.
    Prueba,
    Guarda,
/// Abre esa app de la TV Box.
    Caja(usize),
    /// Añade o quita de favoritos el canal de esa fila.
    Favorito(usize),
    Borra(usize),
    Ver(usize),
    Anade,
    Sube,
    Toca(u8),
    Cierra,
}
/// Un elemento del USB. Tipo: 0 carpeta, 1 foto, 2 video, 3 canción.
#[derive(Clone, Default)]
pub struct Arch {
    pub n: String,
    pub t: u8,
}
pub const CANALES: u8 = 11;
/// Valores vivos de la TV; `i32::MIN` = la TV no respondió.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum V {
    Volumen,
    Mudo,
    ModoImagen,
    Brillo,
    Contraste,
    Color,
    Nitidez,
    /// Guardado por la TV pero sin efecto: en este chasis la función de fábrica está vacía. No se muestra.
    Luz,
    ModoSonido,
    Graves,
    Agudos,
    Dormir,
    Formato,
    Tono,
    Ruido,
    Dinamico,
}
pub const NV: usize = 16;
#[derive(Clone, Default)]
pub struct Vivo {
    pub v: [i32; NV],
    pub hora: Option<(u32, u32)>,
    pub seg: u32,
    pub base: Option<i64>,
    pub fecha: String,
    pub wifi: i32,
    pub red: String,
    pub ip: String,
    pub mem: String,
    pub disco: String,
    pub encendida: String,
    pub clima: Option<Clima>,
    pub usb: i32,
    pub fuente: i32,
    pub senal: i32,
    pub redes: Vec<(String, i32, bool)>,
    pub buscando: bool,
    pub dir: String,
    pub arch: Vec<Arch>,
    pub viendo: usize,
    /// Nombre del canal que suena, aunque la lista abierta sea otra.
    pub canal: String,
    /// País o filtro del canal que suena, lo demás que se sabe de él, y si se acaba de pasar a otro país o filtro.
    pub lugar: String,
    pub resto: String,
    pub salto: bool,
    pub num: usize,
    /// Dirección de lo que suena, para marcarlo en cualquier lista donde salga.
    pub suena: String,
    /// Temas y países, con cuántos canales trae cada uno. `arch` es lo que hay en el que se está mirando.
    pub grupos: Vec<(String, usize)>,
    pub foto: Vec<u16>,
    pub pos: i32,
    pub dur: i32,
    pub pausa: bool,
    pub barra: bool,
    /// 0 carpetas, 1 a 4 archivos por tipo, `CANALES` canales de internet.
    pub cat: u8,
    pub pais: String,
    pub cuenta: [usize; 3],
    pub parcial: bool,
}
#[derive(Clone)]
pub struct Clima {
    pub icono: u8,
    pub ahora: i32,
    pub ciudad: String,
    pub dias: Vec<(String, u8, i32)>,
}
pub struct Pal {
    pub ac: u32,
    pub nombre: &'static str,
}
pub const PAL: [Pal; 4] = [
    Pal { ac: 0xffc46b, nombre: "Ámbar" },
    Pal { ac: 0xf59a86, nombre: "Coral" },
    Pal { ac: 0x9fd8b4, nombre: "Menta" },
    Pal { ac: 0xf2ede4, nombre: "Marfil" },
];
struct Tono {
    caja: u32,
    op: u32,
    tinta: u32,
    sub: u32,
}
const OSC: Tono = Tono { caja: 0x14121a, op: 188, tinta: 0xffffff, sub: 0xd3cfda };
const CLA: Tono = Tono { caja: 0xf7f3ec, op: 226, tinta: 0x1d1922, sub: 0x4d4756 };
const SOBRE: u32 = 0x1b1410;
pub struct App {
    pub nombre: &'static str,
    pub icono: u8,
    pub orden: &'static str,
    pub tono: u32,
}
pub const APPS: [App; 8] = [
    App { nombre: "YouTube", icono: ic::VIDEO, orden: "caja_youtube", tono: 0x2a2a30 },
    App { nombre: "Netflix", icono: ic::CINE, orden: "caja_netflix", tono: 0x1c1c20 },
    App { nombre: "Internet", icono: ic::WEB, orden: "caja_internet", tono: 0x1b8a78 },
    App { nombre: "Mi USB", icono: ic::USB, orden: "goui_setting_USB", tono: 0xc27a1a },
    App { nombre: "Archivos", icono: ic::DISCO, orden: "goui_app_fileshare", tono: 0x2f9a5a },
    App { nombre: "Ver mi celular", icono: ic::ESPEJO, orden: "goui_app_widi", tono: 0x7a4bd0 },
    App { nombre: "TV en vivo", icono: ic::TV, orden: "envivo", tono: 0x2f74d0 },
    App { nombre: "TV Box", icono: ic::HDMI, orden: "goui_setting_HDMI2", tono: 0xd8472b },
];
pub const NA: usize = APPS.len();
/// Una app instalada en la TV Box. Va detrás de las de siempre: su número es `NA` más su sitio en la lista.
#[derive(Clone, Default)]
pub struct Extra {
    pub paquete: String,
    /// La pantalla con que se abre.
    pub clase: String,
    pub nombre: String,
    /// Emblema RGBA de 64x64, ya con nuestro estilo; vacío si no trae icono.
    pub cara: Vec<u8>,
    pub color: u32,
}
/// Las que ya tienen tarjeta propia.
const YA: [&str; 3] = ["org.smarttube.stable", "com.netflix.mediaclient", "com.android.chrome"];
fn base64(t: &str) -> Vec<u8> {
    let (mut o, mut n, mut k) = (Vec::with_capacity(t.len() * 3 / 4), 0u32, 0);
    for c in t.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        n = n << 6 | v as u32;
        k += 6;
        if k >= 8 {
            k -= 8;
            o.push((n >> k) as u8)
        }
    }
    o
}
/// Lo que contó la TV Box: «paquete TAB pantalla TAB nombre TAB color TAB emblema» por línea.
pub fn extras(t: &str) -> Vec<Extra> {
    // van a una orden de consola: solo letras, números y . _ /
    let sano = |s: &str| !s.is_empty() && s.len() < 120 && s.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_'));
    t.lines()
        .filter_map(|l| {
            let mut c = l.trim_end().splitn(5, '\t');
            let (paquete, clase, nombre) = (c.next()?, c.next()?, c.next()?);
            let (color, cara) = (c.next()?, c.next().unwrap_or(""));
            if YA.contains(&paquete) || !sano(paquete) || !sano(clase) {
                return None;
            }
            let mut cara = base64(cara);
            if cara.len() < 64 * 64 * 4 {
                cara.clear()
            }
            let color = u32::from_str_radix(color, 16).unwrap_or(0x5d6372) & 0xffffff;
            Some(Extra { paquete: paquete.into(), clase: clase.into(), nombre: nombre.into(), cara, color })
        })
        .take(24)
        .collect()
}
pub const RIEL: [(&str, u8, P); 6] = [
    ("Inicio", ic::CASA, P::Inicio),
    ("Fuentes", ic::HDMI, P::Fuentes),
    ("Ajustes", ic::AJUSTES, P::Ajustes),
    ("Aspecto", ic::FOTO, P::Aspecto),
    ("Reposo", ic::LUNA, P::Reposo),
    ("Apagar", ic::ENERGIA, P::Apagar),
];
enum Ac {
    Nada,
    Ir(P),
    Orden(&'static str),
    Aj(V),
    Fondo,
    Acento,
    Tema,
    Reloj(usize),
    Est(usize),
    Apaga,
    Vuelve,
    Edita(usize),
    Criterio,
    Busca,
    Abre(usize),
    AFuentes,
    Fabrica,
    Canales,
}
struct Fila {
    i: u8,
    n: String,
    d: String,
    niv: Option<i32>,
    ac: Ac,
}
pub struct Ui {
    pub p: P,
    pub f: usize,
    pub riel: bool,
    pub rf: usize,
    pub acento: usize,
    pub fondo: usize,
    pub claro: bool,
    pub reloj: Est,
    pub nfondos: usize,
    pila: Vec<(P, usize)>,
    pub sucio: Vec<R>,
    pub apps: Vec<usize>,
    pub usos: Vec<u32>,
    /// Estilo, iconos, tamaño y sitio de cada cosa; ver `estilo`.
    pub est: [usize; 11],
    /// Lo que se movió a mano en cada estilo: hora, clima y apps.
    pub mov: [[(i32, i32); 3]; 4],
    pub paso: Option<Paso>,
    /// Mientras algo se desliza: lo de detrás ya dibujado y dónde va.
    pub capa: (R, Vec<u32>),
    /// Cambio de página en marcha, y si se está dibujando el fondo sin lo que se mueve.
    pub pasa: Option<Pasa>,
    pub vacia: bool,
    /// Lo de detrás ya está puesto: solo se dibujan las apps.
    pub sobre: bool,
    /// Cuánto ha bajado lo elegido por falta de uso, de 0 a 256; desde cuándo no se toca y último cuadro.
    pub posado: i32,
    pub toque: Option<i32>,
    pub tic: Option<i32>,
    borroso: Vec<u32>,
    de_quien: u64,
    pub extra: Vec<Extra>,
    pub por_uso: bool,
    /// La app que se está moviendo.
    pub ed: usize,
    pub toma: bool,
    /// La app se da la vuelta y por detrás están sus opciones, mover arriba y quitar abajo: hacia dónde va, cuánto ha girado (0 a 256) y último cuadro.
    pub voltea: bool,
    /// Abajo pide quitar: antes de hacerlo se muestra un visto y se confirma con OK.
    pub confirma: bool,
    pub gira: i32,
    pub tgira: Option<i32>,
    /// El letrero de ayuda cambió.
    pub letra: bool,
    /// Lista de canales abierta encima del canal, y por dónde va.
    pub lado: bool,
    pub lf: usize,
    /// Lista de canales: columna (0 temas y países, 1 canales), grupo que se mira y grupo del canal que suena.
    pub col: u8,
    pub gf: usize,
    pub gs: usize,
    pub nuevo: Nuevo,
    pub cambio: bool,
    pub abre: Option<usize>,
    pub aviso: &'static str,
}
pub const TODO_MUNDO: &str = "Todo el mundo";
pub const MIOS: &str = "Mis canales";
pub const FAVORITOS: &str = "Favoritos";
pub const ANADIR: &str = "Añadir un canal";
/// Un grupo que empieza así no tiene canales: es el título de una sección de la lista.
pub const TITULO: char = '#';
/// Lista de canales: una línea «@Grupo» (un filtro o un país) y debajo, uno por línea, «nombre TAB lugar TAB calidad TAB dirección»;
/// la calidad puede faltar. Cada canal se escribe una vez, en «Todo el mundo»: los demás grupos llevan «=» y sus números, desde 0.
fn grupos(t: &str) -> impl Iterator<Item = &str> {
    t.strip_prefix('@').unwrap_or("").split("\n@").filter(|g| !g.is_empty())
}
/// Junta la lista de la TV con los canales propios, «país TAB nombre TAB dirección» por línea: cada uno va en su país y en «Mis canales».
pub fn junta(t: &str, mios: &str) -> String {
    let v: Vec<(&str, &str, &str)> = mios
        .lines()
        .filter_map(|l| {
            let mut x = l.splitn(3, '\t');
            Some((x.next()?, x.next()?, x.next()?))
        })
        .collect();
    let mut o = String::with_capacity(t.len() + 3 * mios.len() + 64);
    let mut puestos: Vec<&str> = Vec::new();
    let medio = |o: &mut String| {
        if !v.is_empty() {
            o.push_str(&format!("@{MIOS}\n"));
            for (p, n, u) in &v {
                o.push_str(&format!("{n}\t{p}\t{u}\n"))
            }
        }
        o.push_str(&format!("@{ANADIR}\n"))
    };
    let (mut primero, mut secciones) = (true, 0);
    for g in grupos(t) {
        let (n, r) = g.split_once('\n').unwrap_or((g, ""));
        // lo propio va detrás de los temas, que son la primera sección
        if n.starts_with(TITULO) {
            secciones += 1;
            if secciones == 2 {
                medio(&mut o);
                primero = false
            }
        }
        o.push_str(&format!("@{n}\n"));
        for (p, m, u) in v.iter().filter(|x| x.0 == n) {
            puestos.push(p);
            o.push_str(&format!("{m}\tTuyo\t{u}\n"))
        }
        o.push_str(r);
        if !r.is_empty() && !r.ends_with('\n') {
            o.push('\n')
        }
    }
    if primero {
        medio(&mut o)
    }
    for i in 0..v.len() {
        let p = v[i].0;
        if !puestos.contains(&p) {
            puestos.push(p);
            o.push_str(&format!("@{p}\n"));
            for (_, m, u) in v.iter().filter(|x| x.0 == p) {
                o.push_str(&format!("{m}\tTuyo\t{u}\n"))
            }
        }
    }
    o
}
/// Pone los favoritos, «nombre TAB detalle TAB dirección» por línea, como primer grupo de la lista.
pub fn con_favoritos(t: String, fav: &str) -> String {
    if fav.trim().is_empty() {
        return t;
    }
    // detrás del título de la primera sección, si la hay
    let i = if t.starts_with("@#") { t.find('\n').map_or(t.len(), |i| i + 1) } else { 0 };
    let mut o = String::with_capacity(t.len() + fav.len() + 16);
    o.push_str(&t[..i]);
    o.push_str(&format!("@{FAVORITOS}\n{}\n", fav.trim_end_matches('\n')));
    o.push_str(&t[i..]);
    o
}
/// Añade el canal a los favoritos, o lo quita si ya estaba. Dice cómo quedan y si se añadió.
pub fn marca_favorito(fav: &str, canal: &str, dir: &str) -> (String, bool) {
    let mut o = String::new();
    let mut estaba = false;
    for l in fav.lines().filter(|l| !l.is_empty()) {
        if l.rsplit('\t').next() == Some(dir) {
            estaba = true
        } else {
            o.push_str(l);
            o.push('\n')
        }
    }
    if !estaba {
        o.push_str(&format!("{canal}\t{dir}\n"))
    }
    (o, !estaba)
}
/// El grupo que sigue a `j`, o el anterior, saltando los que no tienen canales.
pub fn otro_grupo(t: &str, j: usize, mas: bool) -> usize {
    let hay: Vec<bool> = grupos(t).map(|g| g.lines().nth(1).is_some()).collect();
    let n = hay.len().max(1);
    let mut i = j;
    for _ in 0..n {
        i = (i + if mas { 1 } else { n - 1 }) % n;
        if hay.get(i) == Some(&true) {
            break;
        }
    }
    i
}
/// Anota en `d` qué grupos hay.
pub fn apunta(t: &str, d: &mut Vivo) {
    d.cat = CANALES;
    d.dir.clear();
    d.grupos = grupos(t)
        .map(|g| {
            let mut l = g.lines();
            let n = l.next().unwrap_or("").into();
            (n, l.map(|x| x.strip_prefix('=').map_or(!x.is_empty() as usize, |v| v.split(' ').count())).sum())
        })
        .collect()
}
/// Abre el grupo `j`: los nombres van a la pantalla y las direcciones a `dires`, en el mismo orden.
pub fn canales(t: &str, d: &mut Vivo, dires: &mut Vec<String>, j: usize) {
    d.cat = CANALES;
    d.arch.clear();
    dires.clear();
    if let Some(g) = grupos(t).nth(j) {
        let mut l = g.lines();
        d.pais = l.next().unwrap_or("").into();
        let pais = d.pais.clone();
        let mut pon = |x: &str| {
            let Some((n, u)) = x.rsplit_once('\t') else { return };
            let mut c = n.splitn(3, '\t');
            let (n, lugar, q) = (c.next().unwrap_or(""), c.next().unwrap_or(""), c.next());
            // dentro de un país sobra repetirlo: se dice la calidad
            let r = if lugar == pais { q.unwrap_or("") } else { lugar };
            d.arch.push(Arch { n: format!("{n}\t{r}"), t: 2 });
            dires.push(u.into())
        };
        let mut todos: Vec<&str> = Vec::new();
        for x in l {
            let Some(v) = x.strip_prefix('=') else {
                pon(x);
                continue;
            };
            if todos.is_empty() {
                todos = grupos(t).find(|g| g.lines().next() == Some(TODO_MUNDO)).map_or(Vec::new(), |g| g.lines().skip(1).collect())
            }
            for i in v.split(' ').filter_map(|i| i.parse::<usize>().ok()) {
                if let Some(x) = todos.get(i) {
                    pon(x)
                }
            }
        }
    }
}
/// Deja en `d` el nombre y el lugar del canal que se va a ver, y si es de otro país o filtro que el de antes.
pub fn anota(d: &mut Vivo) {
    let Some(a) = d.arch.get(d.viendo) else { return };
    let (n, q) = a.n.split_once('\t').unwrap_or((&a.n, ""));
    let (lugar, resto) = if d.pais == TODO_MUNDO { (q, "") } else { (d.pais.as_str(), q) };
    let (n, lugar, resto): (String, String, String) = (n.into(), lugar.into(), resto.into());
    d.salto = !d.lugar.is_empty() && d.lugar != lugar;
    d.canal = n;
    d.num = d.viendo + 1;
    d.lugar = lugar;
    d.resto = resto
}
/// Parte de la pantalla que ocupa la barra del reproductor o el aviso del canal.
pub fn zona(d: &Vivo) -> R {
    if d.cat == CANALES { (0, 24, 1280, 88) } else { (100, 500, 1180, 700) }
}
fn modos(v: V) -> &'static [&'static str] {
    match v {
        V::ModoImagen => &["Vívida", "Estándar", "Suave", "Usuario", "Cine"],
        V::ModoSonido => &["Estándar", "Música", "Cine", "Deporte", "Usuario"],
        V::Mudo | V::Dinamico => &["No", "Sí"],
        V::Tono => &["Frío", "Normal", "Cálido"],
        V::Ruido => &["No", "Baja", "Media", "Alta"],
        V::Dormir => &["Nunca", "10 minutos", "20 minutos", "30 minutos", "60 minutos", "90 minutos", "2 horas"],
        V::Formato => &["De fábrica", "16:9", "4:3", "Automático", "Panorámico", "Sin recorte", "Zoom 1", "Zoom 2"],
        _ => &[],
    }
}
pub fn barras(w: i32) -> usize {
    if w >= 60 {
        3
    } else if w >= 30 {
        2
    } else if w > 0 {
        1
    } else {
        0
    }
}
const TODO: R = (0, 0, 1280, 720);
const PX: i32 = 44;
const PY: i32 = 112;
const PH: i32 = 58;
const PW: i32 = 472;
fn mz(a: u32, b: u32, k: u32) -> u32 {
    crate::gfx::mezcla(a, b, k) & 0xffffff
}
/// Dónde va el reloj: inicio, reposo o la muestra de Aspecto → Reloj.
fn sitio(p: P, h: (u32, u32), e: Est) -> (i32, i32) {
    let w = medida(h, e).1;
    match p {
        P::Reposo => ((1280 - w) / 2, 412),
        P::Reloj => (628 - w / 2, 694),
        _ => (if matches!(e[0], 0 | 1 | 2 | 6 | 10) && e[1] == 0 { 156 } else { 164 }, base(e)),
    }
}
impl Ui {
    pub fn new() -> Self {
        Ui {
            lado: false,
            lf: 0,
            col: 0,
            gf: 0,
            gs: 0,
            nuevo: Nuevo::new(),
            p: P::Inicio,
            f: 0,
            riel: false,
            rf: 0,
            acento: 0,
            fondo: 0,
            claro: false,
            reloj: [0; 4],
            nfondos: 1,
            pila: Vec::new(),
            sucio: alloc::vec![TODO],
            apps: alloc::vec![0, 7, 6, 3, 2, 5, 4],
            usos: alloc::vec![0; NA],
            est: [1, 0, 1, 1, 0, 0, 0, 2, 1, 0, 0],
            mov: [[(0, 0); 3]; 4],
            paso: None,
            capa: ((0, 0, 0, 0), Vec::new()),
            pasa: None,
            vacia: false,
            sobre: false,
            posado: 0,
            toque: None,
            tic: None,
            borroso: Vec::new(),
            de_quien: 0,
            extra: Vec::new(),
            por_uso: false,
            ed: 0,
            toma: false,
            voltea: false,
            confirma: false,
            gira: 0,
            tgira: None,
            letra: false,
            cambio: false,
            abre: None,
            aviso: "",
        }
    }
    pub fn nombre(&self, a: usize) -> &str {
        if a < NA { APPS[a].nombre } else { self.extra.get(a - NA).map_or("", |e| &e.nombre) }
    }
    /// Cambia las apps de la TV Box por las que hay ahora, sin perder su puesto ni su cuenta. Dice si alguna no estaba.
    pub fn pon_extras(&mut self, v: Vec<Extra>) -> bool {
        let nueva = v.iter().any(|e| !self.extra.iter().any(|x| x.paquete == e.paquete));
        let c = self.conf();
        self.extra = v;
        self.usos = alloc::vec![0; NA + self.extra.len()];
        self.cargar(&c);
        // la que se estuviera mirando pudo cambiar de número
        self.suelta_app();
        self.todo();
        nueva
    }
    /// Apps del inicio, en el orden elegido o por veces abiertas de verdad.
    pub fn visibles(&self) -> Vec<usize> {
        let mut v = self.apps.clone();
        if self.por_uso {
            v.sort_by_key(|&i| core::cmp::Reverse(self.usos.get(i).copied().unwrap_or(0)))
        }
        v
    }
    pub fn conf(&self) -> String {
        let mut s = format!("v1 {} {} {} {}\napps", self.acento, self.fondo, self.claro as u8, self.por_uso as u8);
        for a in &self.apps {
            // las de la TV Box se guardan por su paquete: su número cambia al instalar o quitar otras
            match self.extra.get(a.wrapping_sub(NA)) {
                Some(e) => s.push_str(&format!(" {}", e.paquete)),
                None => s.push_str(&format!(" {a}")),
            }
        }
        s.push_str("\nusos");
        for u in &self.usos[..NA] {
            s.push_str(&format!(" {u}"))
        }
        for (e, u) in self.extra.iter().zip(&self.usos[NA..]).filter(|x| *x.1 > 0) {
            s.push_str(&format!("\nuso {} {u}", e.paquete))
        }
        s.push_str("\nestilo");
        for u in &self.est {
            s.push_str(&format!(" {u}"))
        }
        s.push_str("\nmover");
        for (x, y) in self.mov.iter().flatten() {
            s.push_str(&format!(" {x} {y}"))
        }
        s.push_str(&format!("\nreloj {} {} {} {}\n", self.reloj[0], self.reloj[1], self.reloj[2], self.reloj[3]));
        s
    }
    /// Lee lo guardado; cualquier cosa rara se ignora y queda el valor de fábrica.
    pub fn cargar(&mut self, t: &str) {
        for l in t.lines() {
            let mut q = l.split(' ');
            let k = q.next().unwrap_or("");
            let n: Vec<usize> = q.filter_map(|x| x.parse().ok()).collect();
            match k {
                "v1" if n.len() == 4 => {
                    self.acento = n[0].min(PAL.len() - 1);
                    self.fondo = n[1].min(self.nfondos.max(1) - 1);
                    self.claro = n[2] == 1;
                    self.por_uso = n[3] == 1
                }
                "apps" => {
                    let mut v: Vec<usize> = Vec::new();
                    for x in l.split(' ').skip(1) {
                        let i = match x.parse::<usize>() {
                            Ok(i) if i < NA => i,
                            _ => match self.extra.iter().position(|e| e.paquete == x) {
                                Some(i) => NA + i,
                                None => continue,
                            },
                        };
                        if !v.contains(&i) {
                            v.push(i)
                        }
                    }
                    self.apps = v
                }
                "reloj" if n.len() == 4 => {
                    self.reloj = [n[0].min(DISENO.len() - 1), n[1].min(2), n[2].min(1), n[3].min(1)]
                }
                "mover" => {
                    let v: Vec<i32> = l.split(' ').skip(1).filter_map(|x| x.parse().ok()).filter(|x: &i32| x.abs() < 1280).collect();
                    if v.len() == 24 {
                        self.mov = core::array::from_fn(|e| core::array::from_fn(|q| (v[e * 6 + q * 2], v[e * 6 + q * 2 + 1])))
                    }
                }
                "estilo" if n.len() >= 8 => {
                    let mut n = n;
                    if n.len() == 8 {
                        n.push((n[0] == 1) as usize)
                    }
                    // lo que se guardó antes de que hubiera más opciones
                    while n.len() < 11 {
                        n.push(0)
                    }
                    let t = [ESTILO.len(), 3, 3, 3, 5, 3, 3, 4, 2, 3, 5];
                    self.est = core::array::from_fn(|i| if n[i] < t[i] { n[i] } else { 0 })
                }
                "uso" => {
                    let mut q = l.split(' ').skip(1);
                    let (p, u) = (q.next().unwrap_or(""), q.next().and_then(|x| x.parse().ok()));
                    if let (Some(i), Some(u)) = (self.extra.iter().position(|e| e.paquete == p), u) {
                        self.usos[NA + i] = u
                    }
                }
                "usos" => {
                    for (i, u) in n.iter().take(NA).enumerate() {
                        self.usos[i] = *u as u32
                    }
                }
                _ => {}
            }
        }
    }
    fn filas(&self, d: &Vivo) -> Vec<Fila> {
        let ir = |i, n: &str, s: &str, p| Fila { i, n: n.into(), d: s.into(), niv: None, ac: Ac::Ir(p) };
        let dato = |i, n: &str, s: &str| Fila {
            i,
            n: n.into(),
            d: if s.is_empty() { "Sin respuesta".into() } else { s.into() },
            niv: None,
            ac: Ac::Nada,
        };
        let or = |i, n: &str, s: &str, o| Fila { i, n: n.into(), d: s.into(), niv: None, ac: Ac::Orden(o) };
        let es = |i, k: usize| Fila { i, n: NOMBRE[k].into(), d: self.dice(k).into(), niv: None, ac: Ac::Est(k) };
        let aj = |i, n: &str, v: V| {
            let x = d.v[v as usize];
            let m = modos(v);
            if x == i32::MIN {
                return dato(i, n, "");
            }
            if m.is_empty() {
                Fila { i, n: n.into(), d: format!("{x}"), niv: Some(x), ac: Ac::Aj(v) }
            } else {
                Fila {
                    i,
                    n: n.into(),
                    d: m.get(x as usize).map_or(format!("{x}"), |s| (*s).into()),
                    niv: None,
                    ac: Ac::Aj(v),
                }
            }
        };
        let fu = |i, n: &str, s: &str, o, id: &[i32]| {
            let mut f = or(i, n, s, o);
            if d.fuente != 24 && id.contains(&d.fuente) {
                f.d = if d.senal == 1 { "Viendo ahora, con señal" } else { "Viendo ahora, sin señal" }.into()
            }
            f
        };
        let us = match d.usb {
            1 => "Memoria conectada",
            0 => "Nada conectado",
            _ => "",
        };
        match self.p {
            P::Fuentes => alloc::vec![
                fu(ic::HDMI, "HDMI 1", "Puerto 1", "goui_setting_HDMI1", &[25]),
                fu(ic::HDMI, "HDMI 2", "Puerto 2", "goui_setting_HDMI2", &[23]),
                fu(ic::HDMI, "HDMI 3", "Puerto 3", "goui_setting_HDMI3", &[24]),
                ir(ic::USB, "USB", us, P::Usb),
                Fila {
                    i: ic::WEB,
                    n: "TV en vivo".into(),
                    d: "Canales por internet".into(),
                    niv: None,
                    ac: Ac::Canales
                },
                fu(ic::ANTENA, "Antena", "Canales de aire", "goui_setting_Air", &[1, 28]),
                or(ic::CABLE, "Cable", "Canales por cable", "goui_setting_Cable"),
                fu(ic::AV, "AV", "Amarillo, blanco y rojo", "goui_setting_AV", &[2])
            ],
            P::Ajustes => alloc::vec![
                ir(ic::SOL, "Imagen", "Modo, brillo y color", P::Imagen),
                ir(ic::SONIDO, "Sonido", "Volumen, graves y agudos", P::Sonido),
                ir(ic::FOTO, "Aspecto", "Fondo, color y modo claro", P::Aspecto),
                ir(ic::TIENDA, "Apps", "Ordenar, agregar y quitar", P::Apps),
                ir(ic::WIFI4, "Red", if d.wifi > 0 { &d.red } else { "Sin conexión" }, P::Red),
                aj(ic::RELOJ, "Apagar en", V::Dormir),
                ir(ic::INFO, "Sistema", "Memoria, espacio y tiempo", P::Sistema),
                or(ic::TV, "Menú de la TV", "Canales y opciones de fábrica", "goui_setting_Menu")
            ],
            P::Imagen => alloc::vec![
                aj(ic::TV, "Modo", V::ModoImagen),
                aj(ic::SOL, "Brillo", V::Brillo),
                aj(ic::LUNA, "Contraste", V::Contraste),
                aj(ic::NUBESOL, "Color", V::Color),
                aj(ic::ESTRELLA, "Nitidez", V::Nitidez),
                aj(ic::NUBESOL, "Tono", V::Tono),
                aj(ic::AJUSTES, "Reducir ruido", V::Ruido),
                aj(ic::LUNA, "Contraste dinámico", V::Dinamico),
                Fila {
                    i: ic::VOLVER,
                    n: "Valores por defecto".into(),
                    d: "Imagen Estándar".into(),
                    niv: None,
                    ac: Ac::Fabrica
                }
            ],
            P::Sonido => alloc::vec![
                aj(ic::SONIDO, "Volumen", V::Volumen),
                aj(ic::MUDO, "Silencio", V::Mudo),
                aj(ic::ESTRELLA, "Modo", V::ModoSonido),
                aj(ic::SONIDO, "Graves", V::Graves),
                aj(ic::SONIDO, "Agudos", V::Agudos)
            ],
            P::Aspecto => {
                let mut v = alloc::vec![
                es(ic::CASA, EST),
                es(ic::TIENDA, ICO),
                es(ic::NIEBLA, VID),
                ir(ic::AJUSTES, "Posiciones", "Hora, clima, barra", P::Posicion),
                Fila {
                    i: ic::FOTO,
                    n: "Fondo".into(),
                    d: format!("{} de {}", self.fondo + 1, self.nfondos),
                    niv: None,
                    ac: Ac::Fondo
                },
                Fila {
                    i: ic::ESTRELLA,
                    n: "Color".into(),
                    d: PAL[self.acento].nombre.into(),
                    niv: None,
                    ac: Ac::Acento
                },
                Fila {
                    i: if self.claro { ic::SOL } else { ic::LUNA },
                    n: "Tarjetas".into(),
                    d: if self.claro { "Claras" } else { "Oscuras" }.into(),
                    niv: None,
                    ac: Ac::Tema
                },
                ir(ic::RELOJ, "Reloj", DISENO[self.reloj[0]], P::Reloj)
                ];
                if !self.opciones(FON).is_empty() {
                    v.insert(3, es(ic::ESPEJO, FON))
                }
                v.insert(3, es(ic::OK, RES));
                v.insert(4, es(ic::DER, ANI));
                v
            }
            P::Posicion => [
                ir(ic::ESTRELLA, "Mover a mi gusto", "Con las flechas", P::Mover),
                Fila { i: ic::RELOJ, n: "Tamaño de la hora".into(), d: ["Grande", "Mediano", "Pequeño"][self.reloj[1]].into(), niv: None, ac: Ac::Reloj(1) },
            ].into_iter().chain([(TAMA, ic::TIENDA), (HOR, ic::RELOJ), (CLI, ic::NUBESOL), (BAR, ic::DER), (WIF, ic::WIFI4)]
                .iter()
                .filter(|q| !self.opciones(q.0).is_empty())
                .map(|q| es(q.1, q.0)))
                .collect(),
            P::Reloj => [
                ("Diseño", ic::RELOJ, DISENO[self.reloj[0]]),
                ("Tamaño", ic::AJUSTES, ["Grande", "Mediano", "Pequeño"][self.reloj[1]]),
                ("Segundos", ic::ESTRELLA, ["Sí", "No"][self.reloj[2]]),
                ("Horas", ic::SOL, ["24 horas", "12 horas"][self.reloj[3]]),
            ]
            .iter()
            .enumerate()
            .map(|(k, q)| Fila { i: q.1, n: q.0.into(), d: q.2.into(), niv: None, ac: Ac::Reloj(k) })
            .collect(),
            P::Sistema => alloc::vec![
                dato(ic::INFO, "Memoria", &d.mem),
                dato(ic::DISCO, "Espacio", &d.disco),
                dato(ic::RELOJ, "Encendida", &d.encendida)
            ],
            P::Red => {
                let mut v = alloc::vec![
                    dato(ic::WIFI4, "Conectada a", if d.wifi > 0 { &d.red } else { "Ninguna red" }),
                    dato(ic::ESTRELLA, "Señal", &format!("{} de 100", d.wifi.max(0))),
                    dato(ic::WEB, "Dirección", &d.ip),
                    Fila {
                        i: ic::BUSCAR,
                        n: "Buscar redes".into(),
                        d: if d.buscando {
                            "Buscando…".into()
                        } else if d.redes.is_empty() {
                            String::new()
                        } else {
                            format!("{} encontradas", d.redes.len())
                        },
                        niv: None,
                        ac: Ac::Busca
                    }
                ];
                for (n, q, c) in &d.redes {
                    v.push(Fila {
                        i: if *q >= 60 {
                            ic::WIFI4
                        } else if *q >= 30 {
                            ic::WIFI3
                        } else {
                            ic::WIFI2
                        },
                        n: n.clone(),
                        d: if *c { "Con clave" } else { "Abierta" }.into(),
                        niv: None,
                        ac: Ac::Nada,
                    })
                }
                v
            }
            P::Apps => {
                let mut v = alloc::vec![Fila {
                    i: ic::AJUSTES,
                    n: "Orden".into(),
                    d: if self.por_uso { "Más usadas primero" } else { "A mi manera" }.into(),
                    niv: None,
                    ac: Ac::Criterio
                }];
                let vi = self.visibles();
                for i in vi.iter().copied().chain((0..NA + self.extra.len()).rev().filter(|i| !vi.contains(i))) {
                    let u = self.usos[i];
                    v.push(Fila {
                        i: if i < NA { APPS[i].icono } else { ic::TIENDA },
                        n: self.nombre(i).into(),
                        d: if self.toma && self.ed == i {
                            if self.voltea { "Abajo: quitar" } else { "Menú: quitar" }.into()
                        } else if !vi.contains(&i) {
                            "OK para ponerla".into()
                        } else if u == 0 {
                            "Sin abrir aún".into()
                        } else if u == 1 {
                            "Abierta 1 vez".into()
                        } else {
                            format!("Abierta {u} veces")
                        },
                        niv: None,
                        ac: Ac::Edita(i),
                    })
                }
                v
            }
            // Archivos: primero los tipos con su cuenta y luego todo lo de ese tipo, esté en la carpeta que esté
            P::Usb if d.cat == 1 => d
                .arch
                .iter()
                .enumerate()
                .map(|(j, a)| {
                    let c = d.cuenta[j.min(2)];
                    Fila {
                        i: [ic::FOTO, ic::CINE, ic::SONIDO][j.min(2)],
                        n: a.n.clone(),
                        d: if c == 0 {
                            "Nada".into()
                        } else if d.parcial {
                            format!("Más de {c}")
                        } else {
                            format!("{c}")
                        },
                        niv: None,
                        ac: Ac::Abre(j),
                    }
                })
                .collect(),
            P::Usb if d.cat == CANALES => Vec::new(),
            P::Usb if d.cat > 1 => d
                .arch
                .iter()
                .enumerate()
                .map(|(j, a)| {
                    let (c, n) = a.n.rsplit_once('/').unwrap_or(("", &a.n));
                    Fila {
                        i: [ic::FOTO, ic::CINE, ic::SONIDO][(d.cat - 2).min(2) as usize],
                        n: n.into(),
                        d: c.rsplit('/').next().unwrap_or("").into(),
                        niv: None,
                        ac: Ac::Abre(j),
                    }
                })
                .collect(),
            P::Usb => d
                .arch
                .iter()
                .enumerate()
                .map(|(j, a)| Fila {
                    i: match a.t {
                        0 => ic::DISCO,
                        1 => ic::FOTO,
                        2 => ic::CINE,
                        _ => ic::SONIDO,
                    },
                    n: a.n.clone(),
                    d: ["Carpeta", "Foto", "Video", "Canción"][a.t.min(3) as usize].into(),
                    niv: None,
                    ac: Ac::Abre(j),
                })
                .collect(),
            P::Panel => alloc::vec![
                Fila { i: ic::CASA, n: "Volver al menú".into(), d: String::new(), niv: None, ac: Ac::Ir(P::Inicio) },
                Fila { i: ic::HDMI, n: "Fuentes".into(), d: String::new(), niv: None, ac: Ac::AFuentes },
                aj(ic::SONIDO, "Volumen", V::Volumen),
                aj(ic::FOTO, "Formato", V::Formato),
                aj(ic::TV, "Imagen", V::ModoImagen),
                aj(ic::SOL, "Brillo", V::Brillo),
                aj(ic::ESTRELLA, "Sonido", V::ModoSonido),
                aj(ic::RELOJ, "Apagar en", V::Dormir)
            ],
            P::Apagar => alloc::vec![
                Fila { i: ic::VOLVER, n: "Seguir viendo".into(), d: String::new(), niv: None, ac: Ac::Vuelve },
                Fila { i: ic::ENERGIA, n: "Apagar la TV".into(), d: String::new(), niv: None, ac: Ac::Apaga }
            ],
            _ => Vec::new(),
        }
    }
    fn ir(&mut self, p: P) {
        self.suelta_app();
        if p == P::Inicio {
            self.pila.clear();
            self.f = 0
        } else {
            self.pila.push((self.p, self.f));
            self.f = 0
        }
        self.p = p;
        self.riel = false;
        self.todo()
    }
    pub fn todo(&mut self) {
        (self.paso, self.pasa) = (None, None);
        self.sucio.clear();
        self.sucio.push(TODO)
    }
    fn caja_de(&self, i: usize) -> R {
        let (x, y, w, h) = if self.casa() {
            let q = self.casilla(i - self.desde());
            let (ox, oy) = self.corre(2);
            (q.0 + self.dx() + ox, q.1 + oy - 4, q.2, q.3 + 12)
        } else if self.p == P::Panel {
            (PX, PY + i as i32 * PH, PW, PH - 6)
        } else {
            let (v, q) = (i - self.desde(), self.dentro(false));
            (q.x, q.y + v as i32 * q.paso, q.w, q.alto)
        };
        (x - 32, y - 32, x + w + 32, y + h + 32)
    }
    fn desde(&self) -> usize {
        // el inicio enseña dos filas; baja cuando hay más
        if self.casa() {
            let c = if self.est[EST] == 0 { self.columnas() } else { 4 };
            return (self.f / c).saturating_sub(1) * c;
        }
        if self.p == P::Panel {
            0
        } else {
            self.f.saturating_sub(5)
        }
    }
    /// Menú encima de lo que se está viendo (HDMI, canales), sin quitarlo.
    pub fn panel(&mut self) {
        // una app a medio mover o a media vuelta se queda donde está
        self.suelta_app();
        self.pila.clear();
        self.p = P::Panel;
        self.f = 0;
        self.riel = false;
        self.abre = None;
        self.todo()
    }
    pub fn al_inicio(&mut self) {
        self.ir(P::Inicio)
    }
    /// Vuelve a la lista después de una foto o un video.
    pub fn vuelve_usb(&mut self, f: usize) {
        if let Some((p, _)) = self.pila.pop() {
            self.p = p;
            self.f = f;
            self.todo()
        }
    }
    /// Abre el asistente para añadir un canal, desde el principio.
    pub fn anade(&mut self) {
        self.nuevo = Nuevo::new();
        self.ir(P::Nuevo)
    }
    /// Teclas de la lista de canales; es la misma con el menú de fondo que encima del canal.
    fn tecla_canales(&mut self, k: K, d: &Vivo) -> Pide {
        let (n, g) = (d.arch.len(), d.grupos.len());
        let anadir = d.grupos.get(self.gf).map_or(false, |x| x.0 == ANADIR);
        match (k, self.col) {
            (K::Arriba | K::Abajo, 0) if g > 0 => {
                for _ in 0..g {
                    self.gf = (self.gf + if k == K::Abajo { 1 } else { g - 1 }) % g;
                    if !d.grupos[self.gf].0.starts_with(TITULO) {
                        break;
                    }
                }
                self.lf = 0;
                self.sucio.push(self.zona_lista());
                return Pide::Ver(self.gf);
            }
            (K::Der | K::Ok, 0) if n > 0 => self.col = 1,
            (K::Ok, 0) if anadir && !self.lado => return Pide::Anade,
            (K::Izq, 0) if !self.lado => {
                self.a_riel();
                return Pide::Nada;
            }
            (K::Arriba, 1) if n > 0 => self.lf = (self.lf + n - 1) % n,
            (K::Abajo, 1) if n > 0 => self.lf = (self.lf + 1) % n,
            // con la lista abierta, CH+ y CH− saltan de diez en diez
            (K::CanalMas, _) if n > 0 => self.lf = (self.lf + 10).min(n - 1),
            (K::CanalMenos, _) => self.lf = self.lf.saturating_sub(10),
            (K::Menu | K::Largo, 1) if d.pais == MIOS && !self.lado => return Pide::Borra(self.lf),
            (K::Menu | K::Largo, 1) if self.lf < n => return Pide::Favorito(self.lf),
            (K::Ok, 1) if self.lf < n => {
                self.gs = self.gf;
                return if self.lado { Pide::Salta(self.lf) } else { Pide::Abre(self.lf) };
            }
            (K::Izq | K::Atras, 1) => self.col = 0,
            (K::Menu | K::Atras, _) if self.lado => {
                // se cierra sin elegir: vuelve la lista del canal que suena, que es la que siguen CH+ y CH−
                self.lado = false;
                self.todo();
                if self.gf != self.gs {
                    self.gf = self.gs;
                    return Pide::Ver(self.gs);
                }
                return Pide::Nada;
            }
            (K::Atras, _) => return Pide::Sube,
            _ => return Pide::Nada,
        }
        self.sucio.push(self.zona_lista());
        Pide::Nada
    }
    /// La lista con la sombra de lo elegido, que sobresale un poco.
    fn zona_lista(&self) -> R {
        let (r, m) = (self.marco().0, if self.lado { 0 } else { 26 });
        (r.0 - m, r.1 - m, r.2 + m, r.3 + m)
    }
    /// Sitio de la lista de canales, y el ancho de sus dos columnas.
    fn marco(&self) -> (R, i32, i32) {
        if self.lado {
            ((24, 24, 896, 696), 352, 500)
        } else {
            let r = self.marco_vivo();
            (r, 350, r.2 - r.0 - 370)
        }
    }
    pub fn ve(&mut self, p: P) {
        self.lado = false;
        if self.p == P::Usb {
            let f = self.f;
            self.pila.push((P::Usb, f));
            self.p = p;
            self.todo()
        }
    }
    pub fn mueve(&mut self, n: usize) {
        let de = self.donde();
        if self.est[EST] != 0 && self.p == P::Inicio {
            let antes = self.ventana();
            self.f = n;
            let (a, b) = (antes.0 as i32, self.ventana().0 as i32);
            if a != b {
                self.paso = None;
                return self.pagina(b - a);
            }
            return self.desliza(de);
        }
        let a = self.desde();
        let v = self.caja_de(self.f);
        if self.p == P::Inicio && self.f / self.columnas() != n / self.columnas() {
            // las marcas de fila
            let (ox, oy) = self.corre(2);
            self.sucio.push((1238 + self.dx() + ox, 360 + self.dy().1 + oy, 1264 + self.dx() + ox, 672 + self.dy().1 + oy))
        }
        self.f = n;
        if self.desde() != a {
            self.paso = None;
            self.pagina(self.desde() as i32 - a as i32)
        } else {
            if self.p != P::Panel {
                return self.desliza(de);
            }
            let q = self.caja_de(n);
            self.sucio.push(v);
            self.sucio.push(q)
        }
    }
    /// Tras cambiar los datos, el foco no puede quedar fuera de la lista.
    pub fn ajustar(&mut self, d: &Vivo) {
        let n = if self.p == P::Mover {
            3
        } else if self.p == P::Inicio {
            self.apps.len() + 1
        } else { self.filas(d).len() };
        if self.f >= n.max(1) {
            self.f = n.max(1) - 1;
            self.todo()
        }
    }
    pub fn tecla(&mut self, k: K, d: &Vivo) -> Pide {
        (self.toque, self.tic) = (None, None);
        if self.p == P::Reposo {
            let (p, f) = self.pila.pop().unwrap_or((P::Inicio, 0));
            self.p = p;
            self.f = f;
            self.todo();
            if k == K::Atras {
                self.riel = true;
                self.rf = RIEL.iter().position(|r| r.2 == P::Reposo).unwrap_or(0)
            }
            return Pide::Nada;
        }
        if self.abre.take().is_some() {
            self.todo()
        }
        if k == K::Inicio {
            self.ir(P::Inicio);
            return Pide::Nada;
        }
        if self.toma && matches!(self.p, P::Inicio | P::Apps) {
            self.tecla_toma(k);
            return Pide::Nada;
        }
        match self.p {
            P::Panel if k == K::Menu || k == K::Atras => return Pide::Cierra,
            P::Foto => {
                return match k {
                    K::Izq | K::Arriba => Pide::Toca(b'-'),
                    K::Der | K::Abajo | K::Ok => Pide::Toca(b'+'),
                    K::Atras => {
                        self.vuelve_usb(d.viendo);
                        Pide::Nada
                    }
                    _ => Pide::Nada,
                }
            }
            P::Mover => {
                match k {
                    K::Izq => self.arrastra((-1, 0), d),
                    K::Der => self.arrastra((1, 0), d),
                    K::Arriba => self.arrastra((0, -1), d),
                    K::Abajo => self.arrastra((0, 1), d),
                    K::Ok => self.otra(d),
                    K::CanalMas => self.agranda(true, d),
                    K::CanalMenos => self.agranda(false, d),
                    K::Menu => {
                        self.mov[self.est[EST]] = [(0, 0); 3];
                        self.cambio = true;
                        self.todo()
                    }
                    K::Atras => self.atras(),
                    _ => {}
                }
                return Pide::Nada;
            }
            P::Nuevo => {
                return match self.nuevo.tecla(k, &mut self.sucio) {
                    Hace::Nada => Pide::Nada,
                    Hace::Prueba => Pide::Prueba,
                    Hace::Guarda => Pide::Guarda,
                    Hace::Sale => {
                        self.atras();
                        Pide::Nada
                    }
                };
            }
            P::Usb if d.cat == CANALES && !self.riel && (k != K::Menu || self.col == 1) => return self.tecla_canales(k, d),
            P::Toca if d.cat == CANALES && self.lado => return self.tecla_canales(k, d),
            // en un canal las flechas no cambian nada: para eso están CH+ y CH−
            P::Toca if d.cat == CANALES => {
                return match k {
                    K::Menu | K::Ok => {
                        self.lado = true;
                        self.col = 1;
                        self.lf = if d.viendo < d.arch.len() { d.viendo } else { 0 };
                        self.todo();
                        Pide::Nada
                    }
                    K::CanalMas => Pide::Toca(b'd'),
                    K::CanalMenos => Pide::Toca(b'a'),
                    K::Atras => {
                        self.col = 1;
                        self.lf = if d.viendo < d.arch.len() { d.viendo } else { 0 };
                        self.vuelve_usb(0);
                        Pide::Nada
                    }
                    _ => Pide::Toca(0),
                }
            }
            P::Toca => {
                return match k {
                    K::Izq => Pide::Toca(b'-'),
                    K::Der => Pide::Toca(b'+'),
                    K::Ok => Pide::Toca(b'p'),
                    K::Arriba => Pide::Toca(b'a'),
                    K::Abajo => Pide::Toca(b'd'),
                    K::Atras => {
                        self.vuelve_usb(d.viendo);
                        Pide::Nada
                    }
                    _ => Pide::Toca(0),
                }
            }
            _ => {}
        }
        // Menú lleva al menú lateral; para editar una app se mantiene Menú, que llega como Largo
        if k == K::Menu {
            if self.riel {
                self.riel = false;
                self.todo()
            } else {
                self.a_riel()
            }
            return Pide::Nada;
        }
        if k == K::Atras && !self.riel && self.p == P::Usb && (!d.dir.is_empty() || d.cat > 1) {
            return Pide::Sube;
        }
        if self.riel {
            let b = self.barra();
            // en el muelle del inicio no hay botón de inicio: se sale a las apps
            let min = (self.est[EST] == 1 && self.p == P::Inicio) as usize;
            let (menos, mas) = if b < 2 { (K::Arriba, K::Abajo) } else { (K::Izq, K::Der) };
            let sale = [K::Der, K::Izq, K::Abajo, K::Arriba][b];
            match k {
                k if k == menos && self.rf > min => {
                    self.rf -= 1;
                    self.sucio.push(self.zona_barra())
                }
                k if k == mas && self.rf + 1 < RIEL.len() => {
                    self.rf += 1;
                    self.sucio.push(self.zona_barra())
                }
                k if k == menos && min == 1 => {
                    self.riel = false;
                    self.f = self.apps.len();
                    self.foco()
                }
                K::Atras if self.p != P::Inicio => self.ir(P::Inicio),
                k if k == sale || k == K::Atras => {
                    self.riel = false;
                    self.foco()
                }
                K::Ok => {
                    let p = RIEL[self.rf].2;
                    self.pila.clear();
                    if p != P::Inicio {
                        self.p = P::Inicio;
                        self.f = 0
                    }
                    self.ir(p)
                }
                _ => {}
            }
            return Pide::Nada;
        }
        // Atrás deshace un paso: subpantalla -> sección -> menú lateral -> inicio
        if k == K::Atras {
            self.atras();
            return Pide::Nada;
        }
        if self.p == P::Inicio {
            let vi = self.visibles();
            let n = vi.len() + 1;
            let f = self.f.min(n - 1);
            self.f = f;
            let app = vi.get(f).copied();
            let (b, c) = (self.barra(), self.columnas());
            match k {
                K::Izq => {
                    if f % c == 0 {
                        if b == 0 {
                            self.a_riel()
                        }
                    } else {
                        self.mueve(f - 1)
                    }
                }
                K::Der => {
                    if f % c < c - 1 && f + 1 < n {
                        self.mueve(f + 1)
                    } else if b == 1 || self.est[EST] == 1 {
                        self.a_riel()
                    }
                }
                K::Arriba => {
                    if f >= c {
                        self.mueve(f - c)
                    } else if b == 2 {
                        self.a_riel()
                    }
                }
                K::Abajo => {
                    if f / c < (n - 1) / c {
                        self.mueve((f + c).min(n - 1))
                    } else if b == MUELLE && self.est[EST] == 0 {
                        self.a_riel()
                    }
                }
                K::Ok => match app {
                    Some(a) => {
                        self.usos[a] = self.usos[a].saturating_add(1);
                        self.cambio = true;
                        if a >= NA {
                            self.abre = Some(a);
                            self.todo();
                            return Pide::Caja(a - NA);
                        }
                        if APPS[a].orden == "goui_setting_USB" {
                            self.ir(P::Usb);
                            return Pide::Usb;
                        }
                        if APPS[a].orden == "envivo" {
                            self.ir(P::Usb);
                            return Pide::Canales;
                        }
                        if APPS[a].orden == "goui_app_fileshare" {
                            self.ir(P::Usb);
                            return Pide::Archivos;
                        }
                        self.abre = if APPS[a].orden.starts_with("caja_") { Some(a) } else { None };
                        self.todo();
                        return Pide::Orden(APPS[a].orden);
                    }
                    None => self.ir(P::Apps),
                },
                K::Largo => match app {
                    Some(a) => {
                        self.agarra(a);
                        self.voltea = true
                    }
                    None => self.ir(P::Apps),
                },
                _ => {}
            }
            return Pide::Nada;
        }
        let fs = self.filas(d);
        let n = fs.len();
        if n == 0 {
            if k == K::Izq {
                self.a_riel()
            }
            return Pide::Nada;
        }
        let k = if k == K::Largo { K::Ok } else { k };
        match k {
            K::Arriba if self.f > 0 => self.mueve(self.f - 1),
            K::Abajo if self.f + 1 < n => self.mueve(self.f + 1),
            K::Arriba if self.barra() == 2 => self.a_riel(),
            K::Abajo if self.barra() == MUELLE && self.p != P::Panel => self.a_riel(),
            K::Izq | K::Der | K::Ok | K::Largo => {
                let s = if k == K::Izq { -1 } else { 1 };
                let q = self.caja_de(self.f);
                match &fs[self.f].ac {
                    Ac::Ir(p) if k != K::Izq => {
                        self.ir(*p);
                        if *p == P::Usb {
                            return Pide::Usb;
                        }
                    }
                    Ac::Abre(j) if k != K::Izq => return Pide::Abre(*j),
                    Ac::AFuentes if k == K::Ok => {
                        self.ir(P::Inicio);
                        self.ir(P::Fuentes)
                    }
                    Ac::Orden(o) if k == K::Ok => return Pide::Orden(o),
                    Ac::Fabrica if k == K::Ok => return Pide::Fabrica,
                    Ac::Canales if k != K::Izq => {
                        self.ir(P::Usb);
                        return Pide::Canales;
                    }
                    Ac::Apaga if k == K::Ok => return Pide::Apagar,
                    Ac::Vuelve if k == K::Ok => self.atras(),
                    Ac::Aj(v) => {
                        let x = d.v[*v as usize];
                        let m = modos(*v).len() as i32;
                        let y = if *v == V::Formato {
                            // los mismos que ofrecía el menú de fábrica; dos solo valen para HDMI
                            let l: &[i32] = if (23..=25).contains(&d.fuente) { &[1, 3, 5, 2] } else { &[1, 2] };
                            let i =
                                l.iter().position(|a| *a == x).map_or(0, |i| (i as i32 + s).rem_euclid(l.len() as i32));
                            l[i as usize]
                        } else if m > 0 {
                            (x + s).rem_euclid(m)
                        } else {
                            (x + s * if *v == V::Volumen { 1 } else { 5 }).clamp(0, 100)
                        };
                        self.sucio.push(q);
                        if y != x {
                            return Pide::Pon(*v, y);
                        }
                    }
                    Ac::Fondo => {
                        self.fondo = (self.fondo as i32 + s).rem_euclid(self.nfondos as i32) as usize;
                        self.cambio = true;
                        self.todo();
                        return Pide::Fondo;
                    }
                    Ac::Criterio => {
                        self.por_uso = !self.por_uso;
                        self.cambio = true;
                        self.todo()
                    }
                    Ac::Edita(i) if k == K::Ok => {
                        self.agarra(*i)
                    }
                    Ac::Busca if k == K::Ok => return Pide::Redes,
                    Ac::Acento => {
                        self.acento = (self.acento as i32 + s).rem_euclid(PAL.len() as i32) as usize;
                        self.cambio = true;
                        self.todo()
                    }
                    Ac::Tema => {
                        self.claro = !self.claro;
                        self.cambio = true;
                        self.todo()
                    }
                    Ac::Est(k) => self.elige(*k, s),
                    Ac::Reloj(k) => {
                        let n = [DISENO.len(), 3, 2, 2][*k] as i32;
                        self.reloj[*k] = (self.reloj[*k] as i32 + s).rem_euclid(n) as usize;
                        self.cambio = true;
                        self.todo()
                    }
                    _ if k == K::Izq && self.p != P::Panel => self.a_riel(),
                    _ => {}
                }
            }
            _ => {}
        }
        Pide::Nada
    }
    pub fn atras(&mut self) {
        if self.p != P::Inicio && self.pila.len() <= 1 && RIEL.iter().any(|r| r.2 == self.p) {
            self.a_riel()
        } else if let Some((p, f)) = self.pila.pop() {
            self.p = p;
            self.f = f;
            self.todo()
        } else {
            self.a_riel()
        }
    }
    pub fn a_riel(&mut self) {
        self.riel = true;
        let p = self.pila.get(1).map_or(self.p, |x| x.0);
        self.rf = RIEL.iter().position(|r| r.2 == p).unwrap_or(0);
        if self.est[EST] == 1 && self.p == P::Inicio {
            self.rf = 1
        }
        self.foco()
    }
    /// Pinta sólo lo sucio y devuelve los rectángulos tocados.
    pub fn pintar(&mut self, l: &mut Lienzo, foto: &[u16], d: &Vivo) -> Vec<R> {
        if l.w < 1280 || l.b.len() < 1280 * 720 {
            return Vec::new();
        }
        if core::mem::take(&mut self.letra) {
            let z = self.zona_letrero(d);
            self.sucio.push(z)
        }
        let mut v = core::mem::take(&mut self.sucio);
        // nunca fuera de la pantalla
        for r in &mut v {
            *r = (r.0.max(0), r.1.max(0), r.2.min(1280), r.3.min(720))
        }
        v.retain(|r| r.0 < r.2 && r.1 < r.3);
        if v.is_empty() {
            return v;
        }
        // otra foto: se prepara su vidrio
        let k = foto.iter().step_by(9973).fold(foto.len() as u64, |s, p| s.wrapping_mul(31).wrapping_add(*p as u64));
        if k != self.de_quien {
            self.de_quien = k;
            self.borroso = borroso(foto, self.est[VID])
        }
        // lo último es el cambio de página, encima de lo demás
        let va = self.pasa.take();
        if let Some(mut p) = va {
            v.retain(|r| *r != p.zona);
            if p.vieja.is_empty() {
                p.vieja = l.saca(p.zona);
                l.clip = p.zona;
                self.vacia = true;
                self.escena(l, foto, d, false);
                self.vacia = false;
                let fondo = l.saca(p.zona);
                self.sobre = self.casa();
                self.escena(l, foto, d, false);
                self.sobre = false;
                p.nueva = l.nuevo(p.zona, &fondo);
                p.fondo = fondo
            }
            self.pasa = Some(p)
        }
        for r in &mut v {
            l.clip = *r;
            // un cuadro del deslizamiento: lo de detrás se pone tal cual y solo se dibuja lo que se mueve
            let z = self.paso.as_ref().filter(|p| p.cuadro == *r && self.aviso.is_empty()).map(|p| p.zona);
            let z = z.or_else(|| Some(self.fila()).filter(|z| z == r && self.tic.is_some() && self.casa() && self.est[EST] == 1 && self.aviso.is_empty()));
            let z = z.or_else(|| Some(self.vuelta()).filter(|z| z == r && self.tgira.is_some() && self.aviso.is_empty()));
            let Some(z) = z.filter(|z| z.0 <= r.0 && z.1 <= r.1 && z.2 >= r.2 && z.3 >= r.3) else {
                self.capa.0 = (0, 0, 0, 0);
                self.escena(l, foto, d, false);
                continue;
            };
            let an = (z.2 - z.0) as usize;
            if self.capa.0 != z {
                // el primer cuadro lleva la zona entera
                *r = z;
                l.clip = z;
                self.escena(l, foto, d, true);
                self.capa.1.clear();
                for y in z.1..z.3 {
                    let o = (y * l.w + z.0) as usize;
                    self.capa.1.extend_from_slice(&l.b[o..o + an])
                }
                self.capa.0 = z;
                l.clip = *r
            }
            let n = (r.2 - r.0) as usize;
            for y in r.1..r.3 {
                let (o, q) = ((y * l.w + r.0) as usize, (y - z.1) as usize * an + (r.0 - z.0) as usize);
                l.b[o..o + n].copy_from_slice(&self.capa.1[q..q + n])
            }
            self.alta(l, d)
        }
        if let Some(p) = &self.pasa {
            // llega frenando
            let q = 256 - p.t;
            let k = 256 - q * q / 256 * q / 256;
            l.cruza(p.zona, (&p.fondo, &p.vieja, &p.nueva), (p.dir.0 * (k - 256) / 256, p.dir.1 * (k - 256) / 256), k as u32);
            v.push(p.zona)
        }
        // al llegar, lo dibujado ya es lo definitivo
        if self.pasa.as_ref().map_or(false, |p| p.t == 256) {
            self.pasa = None
        }
        if self.paso.is_none() && self.tic.is_none() && !self.capa.1.is_empty() {
            self.capa = ((0, 0, 0, 0), Vec::new())
        }
        l.clip = TODO;
        v
    }
    /// Cambió la hora, el clima o el Wi-Fi: se repinta solo ese trozo, nunca la pantalla entera.
    /// Solo cambian los segundos: se repinta nada más ese trocito.
    pub fn segundo(&mut self, h: (u32, u32)) {
        if self.abre.is_some() || !matches!(self.p, P::Inicio | P::Reposo | P::Reloj) {
            return;
        }
        let (x, y, e) = self.reloj_en(h);
        if let Some(r) = trozo(x, y, h, e) {
            self.sucio.push(r)
        }
    }
    pub fn vivo(&mut self, hora: bool, clima: bool, red: bool) {
        if !(hora || clima || red) {
            return;
        }
        if self.abre.is_some() {
            return;
        }
        if self.p == P::Mover || self.toma || self.p == P::Inicio && self.mov[self.est[EST]] != [(0, 0); 3] {
            return self.todo();
        }
        if (self.est[EST] != 0 || self.barra() > 1) && !matches!(self.p, P::Reposo | P::Foto | P::Toca | P::Panel | P::Nuevo) {
            // solo cambia lo de arriba; las apps y las filas se quedan como están
            return match (self.p, self.est[EST]) {
                (P::Inicio, 1 | 2) => self.sucio.push((0, 0, 1280, if hora || clima { 470 } else { 100 })),
                (P::Inicio, _) if !hora && !clima => self.sucio.push((0, 0, 1280, 100)),
                (P::Red | P::Sistema | P::Reloj | P::Ajustes | P::Inicio, _) => self.todo(),
                _ if hora => self.todo(),
                _ => {}
            };
        }
        if self.p == P::Inicio && self.est[HOR..=WIF] != [0; 4] {
            return self.sucio.push((0, 0, 1280, 356));
        }
        match self.p {
            P::Inicio => {
                if hora {
                    self.sucio.push((140, 60, 900, 350))
                }
                if clima {
                    self.sucio.push((140, 0, 900, 90))
                }
                if red {
                    self.sucio.push((720, 10, 1280, 120));
                    if !hora {
                        self.sucio.push((140, 140, 900, 350))
                    }
                }
            }
            P::Reposo => {
                if hora {
                    self.sucio.push((0, 220, 1280, 520))
                }
            }
            P::Reloj if hora => self.todo(),
            P::Foto | P::Toca => {}
            P::Panel => {
                if hora {
                    self.sucio.push((24, 24, 540, 110))
                }
            }
            P::Red | P::Sistema => self.todo(),
            _ => {
                if hora {
                    self.sucio.push((900, 20, 1280, 110))
                }
                if red {
                    self.sucio.push((150, 104, 1280, 720))
                }
            }
        }
    }
    /// Panel lateral sobre la imagen: todo lo demás queda transparente.
    fn dib_panel(&self, l: &mut Lienzo, d: &Vivo, ac: u32, t: &Tono) {
        l.borra();
        l.redondo(24, 24, PW + 40, 672, 28, t.caja, true);
        let n = match d.fuente {
            25 => "HDMI 1",
            23 => "HDMI 2",
            24 => "HDMI 3",
            1 | 28 => "TV",
            2 => "AV",
            _ => "Menú",
        };
        l.texto(F40, PX + 16, 84, n, t.tinta);
        if let Some((h, m)) = d.hora {
            l.derecha(F40, PX + PW - 16, 84, &format!("{h:02}:{m:02}"), t.sub);
        }
        for (i, f) in self.filas(d).iter().enumerate() {
            let y = PY + i as i32 * PH;
            let s = i == self.f;
            if s {
                l.redondo(PX, y, PW, PH - 6, 18, self.llano(), true)
            }
            let (c, u) = if s { self.encima() } else { (t.tinta, t.sub) };
            l.icono(f.i, 0, PX + 14, y + 6, c);
            l.texto_en(F30, PX + 70, y + 37, 230, &f.n, c);
            let fin = PX + PW - 16;
            if let Some(v) = f.niv {
                l.derecha(F30, fin, y + 37, &f.d, c);
                l.alfa = 70;
                l.redondo(PX + 224, y + 21, 160, 10, 5, c, true);
                l.alfa = 255;
                let a = 160 * v.clamp(0, 100) / 100;
                if a >= 10 {
                    l.redondo(PX + 224, y + 21, a, 10, 5, c, true)
                }
            } else if !f.d.is_empty() {
                l.derecha(F26, fin, y + 36, &f.d, u);
            }
        }
        l.texto(F26, PX + 16, 668, "Menú o Atrás: seguir viendo", t.sub);
    }
    /// Lista de canales: temas y países a la izquierda, canales a la derecha.
    fn dib_vivo(&self, l: &mut Lienzo, d: &Vivo, ac: u32, t: &Tono) {
        const AL: i32 = 50;
        let ((x, y, x1, y1), wi, wd) = self.marco();
        // encima de un canal no hay fondo que esmerilar
        if self.lado {
            l.redondo(x, y, x1 - x, y1 - y, 28, t.caja, true)
        } else {
            self.vidrio(l, (x, y, x1 - x, y1 - y), 28)
        }
        if d.grupos.len() < 2 {
            l.texto(F30, x + 32, y + 60, "Falta la lista de canales", t.tinta);
            return;
        }
        let raya = mezcla(t.caja, t.sub, 50) & 0xffffff;
        let caben = ((y1 - y - 28) / AL) as usize;
        let (aqui, v) = (self.gf, &d.grupos);
        let ini = if aqui + 1 < caben { 0 } else { (aqui - caben / 2).min(v.len().saturating_sub(caben)) };
        for (i, (n, q)) in v.iter().enumerate().skip(ini).take(caben) {
            let ry = y + 14 + (i - ini) as i32 * AL;
            if let Some(n) = n.strip_prefix(TITULO) {
                l.texto(F26, x + 30, ry + 36, n, ac);
                continue;
            }
            let (s, foco) = (i == self.gf, self.col == 0 && !self.riel);
            if s {
                if foco && !self.lado {
                    self.alza(l, (x + 12, ry - 2, wi - 10, AL), 18)
                } else {
                    l.alfa = if foco || self.lado { 255 } else { 60 };
                    l.redondo(x + 14, ry, wi - 14, AL - 4, 16, if foco { self.llano() } else if self.lado { raya } else { t.tinta }, true);
                    l.alfa = 255
                }
            }
            let c = if s && foco { self.encima().0 } else { t.tinta };
            let cu = if *q > 0 { format!("{q}") } else { "+".into() };
            l.texto_en(F30, x + 30, ry + 34, wi - 110, n, c);
            l.derecha(F26, x + wi - 16, ry + 33, &cu, if s && foco { self.encima().1 } else { t.sub });
        }
        let dx = x + wi + 14;
        l.alfa = if self.lado { 255 } else { 50 };
        l.rect(dx - 7, y + 24, 2, y1 - y - 48, if self.lado { raya } else { t.tinta });
        l.alfa = 255;
        // derecha
        let q = d.arch.len();
        let titulo = d.grupos.get(self.gf).map_or("", |g| g.0.as_str());
        // un aviso ocupa por unos segundos el renglón del título
        if !self.aviso.is_empty() {
            l.texto_en(F30, dx + 16, y + 52, wd - 40, self.aviso, ac);
        } else {
            l.texto_en(F40, dx + 16, y + 54, wd - if self.lado { 200 } else { 420 }, titulo, t.tinta);
        }
        if q == 0 {
            l.texto(F30, dx + 16, y + 118, "Pulsa OK: dirección, nombre y país", t.sub);
            return;
        }
        if self.aviso.is_empty() {
            let n = format!("{} de {q}", self.lf.min(q - 1) + 1);
            let ayuda = if self.col == 0 { "" } else if d.pais == MIOS && !self.lado { "Menú: quitar  ·  " } else { "Menú: favorito  ·  " };
            l.derecha(F26, x1 - 28, y + 52, &format!("{ayuda}{n}"), t.sub);
        }
        let ry0 = y + 76;
        let caben = ((y1 - ry0 - 12) / AL) as usize;
        let ini = self.lf.saturating_sub(caben / 2).min(q.saturating_sub(caben));
        for (i, a) in d.arch.iter().enumerate().skip(ini).take(caben) {
            let ry = ry0 + (i - ini) as i32 * AL;
            let s = i == self.lf && self.col == 1 && !self.riel;
            if s {
                if self.lado {
                    l.redondo(dx, ry, wd - 14 + 6, AL - 4, 16, self.llano(), true)
                } else {
                    self.alza(l, (dx - 2, ry - 2, wd - 4, AL), 18)
                }
            }
            let suena = self.lado && i == d.viendo;
            let (n, r) = a.n.split_once('\t').unwrap_or((&a.n, ""));
            let (c, u) = if s { self.encima() } else if suena { (ac, ac) } else { (t.tinta, t.sub) };
            l.derecha(F26, dx + 62, ry + 33, &format!("{}", i + 1), u);
            let r = if suena { "Viendo" } else { r };
            let ar = ancho(F26, r).min(230);
            l.texto_en(F30, dx + 78, ry + 34, wd - 120 - ar, n, c);
            l.texto_en(F26, dx + wd - 24 - ar, ry + 33, 230, r, u);
        }
    }
    /// Qué canal es, al cambiar: una franja delgada con los colores del menú, que se va sola.
    /// Si se pasó a otro país o tema, ese nombre va en color.
    fn dib_aviso(&self, l: &mut Lienzo, d: &Vivo, ac: u32, t: &Tono) {
        const AL: i32 = 48;
        let num = format!("{}", d.num);
        let caja = (ancho(F30, &num) + 28).max(AL);
        let resto = if !self.aviso.is_empty() { self.aviso } else if d.pos == 0 { "Abriendo…" } else { "" };
        let (a, b) = (ancho(F30, &d.canal).min(460), ancho(F26, &d.lugar));
        let c = if resto.is_empty() { 0 } else { ancho(F26, resto) + 20 };
        let (x, y) = (40, 32);
        l.redondo(x, y, caja + a + b + c + 60, AL, 24, t.caja, true);
        l.redondo(x, y, caja, AL, 24, ac, true);
        l.texto(F30, x + (caja - ancho(F30, &num)) / 2, y + 35, &num, SOBRE);
        l.texto_en(F30, x + caja + 16, y + 35, 460, &d.canal, t.tinta);
        let q = x + caja + a + 38;
        l.texto(F26, q, y + 34, &d.lugar, if d.salto { ac } else { t.sub });
        l.texto(F26, q + b + 20, y + 34, resto, t.sub);
    }
    /// Barra del reproductor. En los videos aparece al tocar el control y se va sola.
    fn dib_toca(&self, l: &mut Lienzo, d: &Vivo, ac: u32, musica: bool) {
        let n = d.arch.get(d.viendo).map_or("", |a| a.n.rsplit('/').next().unwrap_or(""));
        let canal = d.cat == CANALES;
        let n = if canal { d.canal.as_str() } else { n.rsplit_once('.').map_or(n, |x| x.0) };
        if musica {
            l.redondo(520, 130, 240, 240, 48, ac, true);
            l.marca_nota(640, 250, SOBRE);
        }
        if !(musica || d.barra || d.pausa || d.pos == 0) {
            return;
        }
        if canal {
            return self.dib_aviso(l, d, ac, if self.claro { &CLA } else { &OSC });
        }
        l.redondo(120, 520, 1040, 152, 30, 0x14121a, true);
        let tx = |s: i32| {
            if s >= 3600 {
                format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
            } else {
                format!("{}:{:02}", s / 60, s % 60)
            }
        };
        l.texto_en(F40, 156, 574, 720, n, 0xffffff);
        let e = if d.pausa {
            "En pausa"
        } else if d.pos == 0 && d.dur == 0 {
            "Abriendo…"
        } else {
            ""
        };
        l.derecha(F30, 1124, 572, e, ac);
        let a = l.texto(F26, 156, 640, &tx(d.pos), 0xd3cfda);
        let b = l.derecha(F26, 1124, 640, &tx(d.dur), 0xd3cfda);
        let (x, w) = (a.max(250) + 16, b.min(1030) - 16 - a.max(250) - 16);
        l.alfa = 70;
        l.redondo(x, 626, w, 12, 6, 0xffffff, true);
        l.alfa = 255;
        if d.dur > 0 {
            let q = (w as i64 * d.pos.min(d.dur) as i64 / d.dur as i64) as i32;
            if q >= 12 {
                l.redondo(x, 626, q, 12, 6, ac, true)
            }
            l.redondo(x + q.clamp(0, w - 24), 620, 24, 24, 12, 0xffffff, true);
        }
    }
    /// Icono, nombre y valor de una fila. `c` es el color del nombre y `u` el del valor.
    fn dib_texto(&self, l: &mut Lienzo, q: &Dentro, y: i32, f: &Fila, (c, u): (u32, u32), flechas: bool) {
        let (t, m) = (if q.alto > 80 { 60 } else { 44 }, y + q.alto / 2);
        l.icono_en(f.i, q.x + 52 - t / 2, m - t / 2, t, c);
        let largo = if self.p == P::Usb { q.w - 300 } else { 300 };
        l.texto_en(F40, q.x + 104, m + 14, largo, &f.n, c);
        let fin = q.x + q.w - 28;
        let y = m - 42;
        let resto = (fin - q.x - 104 - ancho(F40, &f.n).min(largo) - 60).clamp(0, 420);
        if let Some(n) = f.niv {
            l.derecha(F40, fin, y + 56, &f.d, c);
            let w = if q.w > 850 { 360 } else { 190 };
            let x = fin - 100 - w;
            l.alfa = 70;
            l.redondo(x, y + 35, w, 14, 7, c, true);
            l.alfa = 255;
            let a = w * n.clamp(0, 100) / 100;
            if a >= 14 {
                l.redondo(x, y + 35, a, 14, 7, c, true)
            }
        } else {
            let camb =
                matches!(f.ac, Ac::Aj(_) | Ac::Est(_) | Ac::Fondo | Ac::Acento | Ac::Tema | Ac::Reloj(_) | Ac::Criterio)
                    && flechas;
            let mut x = fin;
            if camb {
                x = l.derecha(F40, x, y + 54, "›", c) - 14
            }
            let a = ancho(F30, &f.d).min(resto);
            l.texto_en(F30, x - a, y + 53, resto, &f.d, u);
            if camb {
                l.derecha(F40, x - a - 14, y + 54, "‹", c);
            }
        }
    }
    /// Lo elegido, encima de todo lo demás.
    fn alta(&self, l: &mut Lienzo, d: &Vivo) {
        if self.riel || self.vacia {
            return;
        }
        let (x, y) = self.donde();
        let aqui = self.cual();
        if self.casa() {
            if self.est[EST] != 0 {
                return self.alta_app(l, PAL[self.acento].ac);
            }
            let (_, _, w, h) = self.casilla(0);
            let a = self.alto();
            let (m, y) = (7 * a / 256, y - 12 * a / 256);
            let r = (x - m, y, w + 2 * m, h + 2 * m);
            self.alza(l, r, 28);
            return self.tarjeta(l, r, self.visibles().get(aqui).copied(), true);
        }
        let (fs, q, de) = (self.filas(d), self.dentro(false), self.desde());
        if fs.is_empty() {
            return;
        }
        self.dib_fila(l, &q, y, true);
        // los textos cambian de color justo donde los cubre
        let v = l.clip;
        l.clip = (v.0.max(q.x - 6), v.1.max(y - 4), v.2.min(q.x + q.w + 6), v.3.min(y + q.alto + 4));
        if l.clip.0 < l.clip.2 && l.clip.1 < l.clip.3 {
            for (i, f) in fs.iter().enumerate().skip(de).take(6) {
                let fy = q.y + (i - de) as i32 * q.paso;
                if (fy - y).abs() < q.paso {
                    self.dib_texto(l, &q, fy, f, self.encima(), i == aqui)
                }
            }
        }
        l.clip = v
    }
    /// La pantalla entera. Con `quieto`, sin lo elegido, que se dibuja aparte.
    fn escena(&self, l: &mut Lienzo, foto: &[u16], d: &Vivo, quieto: bool) {
        let ac = PAL[self.acento].ac;
        let t = if self.claro { &CLA } else { &OSC };
        l.alfa = 255;
        if self.p == P::Foto {
            l.foto(&d.foto);
            return;
        }
        if self.p == P::Panel {
            return self.dib_panel(l, d, ac, t);
        }
        if self.sobre && self.est[EST] != 0 {
            self.dib_apps(l, ac);
            return self.alta(l, d);
        }
        let musica = d.cat != CANALES && d.arch.get(d.viendo).map_or(true, |a| a.t == 3);
        if self.sobre {
        } else if self.p == P::Toca && !musica {
            l.borra()
        } else {
            let velo = match self.p {
                P::Nuevo | P::Toca => 0,
                P::Reposo => 150,
                _ if self.abre.is_some() => 190,
                _ if self.casa() => 0,
                _ if self.est[EST] == 0 => 110,
                _ => 64,
            };
            if velo == 0 { l.foto(foto) } else { l.foto_velada(foto, if self.p == P::Reposo { 0 } else { 0x0a0810 }, velo) }
        }
        if self.p == P::Nuevo {
            return self.nuevo.dibuja(l, ac, t.caja, t.tinta, t.sub);
        }
        if self.p == P::Toca {
            if self.lado && d.cat == CANALES {
                return self.dib_vivo(l, d, ac, t);
            }
            return self.dib_toca(l, d, ac, musica);
        }
        let hora = d.hora.map(|(h, m)| format!("{h:02}:{m:02}")).unwrap_or_default();
        if self.p == P::Reposo {
            if let Some(h) = d.hora {
                let (x, y) = sitio(P::Reposo, h, self.reloj);
                dibuja(l, x, y, h, d.seg, self.reloj, ac);
            }
            l.sombra(F40, (1280 - ancho(F40, &d.fecha)) / 2, 500, &d.fecha, 0xffffff);
            return;
        }
        if let Some(a) = self.abre {
            self.tarjeta(l, (490, 245, 300, 180), Some(a), false);
            let q = format!("Abriendo {}…", self.nombre(a));
            l.texto(F40, (1280 - ancho(F40, &q)) / 2, 500, &q, 0xffffff);
            return;
        }
        if self.casa() {
            // arriba, el Wi-Fi y el clima van sobre la franja
            if self.est[EST] == 0 && self.barra() == 2 && !self.sobre {
                self.dib_franja(l)
            }
            if !self.sobre {
                self.dib_arriba(l, d, ac)
            }
            if self.est[EST] != 0 {
                self.dib_apps(l, ac);
                if !quieto {
                    self.alta(l, d)
                }
                self.dib_barra(l, ac);
                if self.p == P::Mover {
                    return self.dib_mover(l, d);
                }
                if self.toma {
                    self.dib_toma(l, d)
                }
                return self.dib_nota(l);
            }
            if !self.sobre {
                self.dib_nota(l)
            }
            let (ox, oy) = self.corre(2);
            let dx = self.dx() + ox;
            let vi = self.visibles();
            let (n, de) = (vi.len() + 1, self.desde());
            // más filas que las que caben: una marca por fila a la derecha
            let c = self.columnas();
            let filas = n.div_ceil(c) as i32;
            for q in (0..filas).filter(|_| filas > 2 && !self.vacia) {
                let aqui = q as usize == self.f / c;
                l.redondo(1246 + dx, 516 + self.dy().1 + oy - filas * 12 + q * 24, 8, if aqui { 20 } else { 8 }, 4, if aqui { ac } else { 0xffffff }, true)
            }
            let aqui = self.cual();
            for i in de..n.min(de + 2 * c) {
                let (x, y, w, h) = self.casilla(i - de);
                let (x, y) = (x + dx, y + oy);
                if !self.vacia && (self.riel || i != aqui || self.paso.is_some()) {
                    self.tarjeta(l, (x, y, w, h), vi.get(i).copied(), false)
                }
            }
            // la elegida al final, para que su sombra caiga sobre las vecinas
            if !quieto {
                self.alta(l, d)
            }
        } else {
            let ti = match self.p {
                P::Fuentes => "Fuentes",
                P::Ajustes => "Ajustes",
                P::Imagen => "Imagen",
                P::Sonido => "Sonido",
                P::Aspecto => "Aspecto",
                P::Reloj => "Reloj",
                P::Posicion => "Posiciones",
                P::Sistema => "Sistema",
                P::Red => "Red",
                P::Apps => "Organizar",
                P::Usb => {
                    if d.cat == CANALES {
                        "TV en vivo"
                    } else if d.cat > 0 {
                        "Archivos"
                    } else {
                        "USB"
                    }
                }
                _ => "¿Apagar la TV?",
            };
            let q = self.dentro(self.p == P::Usb && d.cat == CANALES);
            let vivo = self.p == P::Usb && d.cat == CANALES;
            if !vivo {
                self.dib_hoja(l, &q)
            }
            let al: String = match self.p {
                P::Apps => if self.voltea { "Arriba: mover" } else if self.toma { "OK: soltar" } else { "OK: mover" }.into(),
                P::Usb if !d.dir.is_empty() => d.dir.trim_start_matches('/').into(),
                P::Usb if d.cat > 1 && !vivo => ["Fotos", "Videos", "Música"][(d.cat as usize - 2).min(2)].into(),
                _ => String::new(),
            };
            self.dib_titulo(l, &q, ti, &al, &hora, &d.fecha);
            if self.p == P::Reloj {
                let h = d.hora.unwrap_or((10, 9));
                let (x, y, e) = self.reloj_en(h);
                dibuja(l, x, y, h, d.seg, e, ac);
            }
            let fs = self.filas(d);
            if self.p == P::Usb && d.cat == CANALES {
                self.dib_vivo(l, d, ac, t)
            } else if self.p == P::Usb && fs.is_empty() {
                self.dib_fila(l, &q, q.y, false);
                l.texto(
                    F30,
                    q.x + 28,
                    q.y + q.alto / 2 + 10,
                    if d.dir.is_empty() && d.cat < 2 {
                        "Conecta una memoria USB a la TV"
                    } else {
                        "Aquí no hay fotos, videos ni música"
                    },
                    t.tinta,
                );
            }
            let de = self.desde();
            let alto = 5 * q.paso + q.alto;
            if fs.len() > 6 {
                let (a, b) = (de as i32 * alto / fs.len() as i32, 6 * alto / fs.len() as i32);
                l.alfa = 80;
                l.redondo(q.marca, q.y, 8, alto, 4, 0xffffff, true);
                l.alfa = 255;
                l.redondo(q.marca, q.y + a, 8, b, 4, 0xffffff, true);
            }
            // primero las filas y luego la elegida, que se desliza por encima
            let aqui = if self.riel { usize::MAX } else { self.cual() };
            if !vivo && !self.vacia {
                for i in (de..fs.len()).take(6).filter(|i| *i != aqui || self.paso.is_some()) {
                    self.dib_fila(l, &q, q.y + (i - de) as i32 * q.paso, false)
                }
                for (i, f) in fs.iter().enumerate().skip(de).take(6).filter(|x| x.0 != aqui || self.paso.is_some()) {
                    self.dib_texto(l, &q, q.y + (i - de) as i32 * q.paso, f, (t.tinta, t.sub), false)
                }
                if !quieto {
                    self.alta(l, d)
                }
            }
        }
        if self.sobre {
        } else if self.est[EST] != 0 {
            self.dib_barra(l, ac)
        } else if !(self.casa() && self.barra() == 2) {
            self.dib_franja(l)
        }
        if self.p == P::Mover {
            self.dib_mover(l, d)
        } else if self.toma && self.p == P::Inicio {
            self.dib_toma(l, d)
        }
    }
}
