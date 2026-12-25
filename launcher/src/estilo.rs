//! Los cuatro estilos del menú y dónde va cada cosa en cada uno. Las opciones que no le quedan bien a un estilo no se ofrecen.
use super::*;

pub const ESTILO: [&str; 4] = ["Tarjetas", "Muelle", "Tira", "Panel"];
const ICONOS: [&str; 3] = ["Color", "Vidrio", "Redondos"];
const TAM: [&str; 3] = ["Pequeño", "Mediano", "Grande"];
const HORA: [&str; 3] = ["Izquierda", "Centro", "Derecha"];
const CLIMA: [&str; 5] = ["Con la hora", "Arriba, izquierda", "Arriba, centro", "Arriba, derecha", "Oculto"];
const BARRA: [&str; 4] = ["Izquierda", "Derecha", "Arriba", "Abajo"];
/// Alto de la franja de las tarjetas cuando va arriba o abajo.
const FRANJA: i32 = 70;
const WIFI: [&str; 3] = ["Solo icono", "Con nombre", "Oculto"];
/// Qué se puede elegir; es el sitio de cada cosa en `Ui::est`.
pub const EST: usize = 0;
pub const ICO: usize = 1;
pub const TAMA: usize = 2;
pub const HOR: usize = 3;
pub const CLI: usize = 4;
pub const BAR: usize = 5;
pub const WIF: usize = 6;
pub const VID: usize = 7;
const VIDRIO: [&str; 4] = ["Transparente", "Poco borroso", "Borroso", "Muy borroso"];
pub const FON: usize = 8;
pub const RES: usize = 9;
pub const ANI: usize = 10;
/// Sin tocar el control este rato, lo elegido baja.
const QUIETO: i32 = 2500;
const ANIMA: [&str; 5] = ["Deslizar", "Rebote", "Suave", "Rápida", "Ninguna"];
const RESALTE: [&str; 3] = ["Normal", "De color", "De vidrio"];
#[derive(PartialEq, Clone, Copy)]
enum Modo {
    Vidrio,
    Color,
    Punto,
    Linea,
    Blanco,
}
const BANDEJA: [&str; 2] = ["De vidrio", "Sin bandeja"];
pub const NOMBRE: [&str; 11] = ["Estilo", "Iconos", "Tamaño de las apps", "Hora", "Clima", "Barra", "Wi-Fi", "Vidrio", "Bandeja", "App elegida", "Animación"];
/// Hora, clima y barra con que se estrena cada estilo.
const RECOMIENDA: [[usize; 3]; 4] = [[0, 0, 0], [1, 0, 0], [0, 3, 2], [2, 0, 1]];
/// En el muelle la barra va dentro, con las apps.
pub const MUELLE: usize = 3;

/// Raíz cuadrada entera.
fn raiz(n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    let (mut x, mut y) = (n, (n + 1) / 2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}
/// Un trazo grueso entre dos puntos, en píxeles (figura va en 1/16).
fn raya(l: &mut Lienzo, (x0, y0): (i32, i32), (x1, y1): (i32, i32), th: i32, c: u32) {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let len = raiz(dx * dx + dy * dy).max(1);
    let (ox, oy) = (-dy * (th / 2) / len, dx * (th / 2) / len);
    l.figura(
        &[((x0 + ox) * 16, (y0 + oy) * 16), ((x0 - ox) * 16, (y0 - oy) * 16), ((x1 - ox) * 16, (y1 - oy) * 16), ((x1 + ox) * 16, (y1 + oy) * 16)],
        c,
    );
}

/// Pantallas de adentro: la columna de filas, su hoja si la tiene, el título (x, línea base, 0 izquierda o 1 centro) y la marca de avance.
pub struct Dentro {
    pub x: i32,
    pub w: i32,
    pub y: i32,
    pub paso: i32,
    pub alto: i32,
    pub hoja: Option<R>,
    pub tit: (i32, i32, i32),
    pub marca: i32,
}
/// Lo elegido, de camino a su nuevo sitio: de dónde salió, cuánto lleva (de 256) y cuándo empezó.
pub struct Paso {
    pub de: (i32, i32),
    pub t: i32,
    pub ini: Option<i32>,
    /// Por dónde pasa entero, y lo que cambia en este cuadro.
    pub zona: R,
    /// Su parte, sin lo que dejó a medias el anterior.
    pub suya: R,
    pub cuadro: R,
}
/// Paso de una página de apps o de filas a otra: lo que había, lo que viene y lo de detrás, que no se mueve.
pub struct Pasa {
    pub zona: R,
    pub dir: (i32, i32),
    pub t: i32,
    pub ini: Option<i32>,
    pub fondo: Vec<u32>,
    pub vieja: Vec<u32>,
    pub nueva: Vec<u32>,
}
/// Sitio de cada cosa del inicio; `x0` y `x1` son los bordes que siguen la fecha y el saludo.
struct Sitios {
    reloj: (i32, i32, Est),
    x0: i32,
    x1: i32,
    y: i32,
    wifi: R,
    clima: Option<(i32, i32, i32)>,
    hora: R,
}
/// La x de algo de ancho `w` puesto a la izquierda, al centro o a la derecha.
fn anclado(a: usize, x0: i32, x1: i32, w: i32) -> i32 {
    match a {
        0 => x0,
        1 => (x0 + x1 - w) / 2,
        _ => x1 - w,
    }
}
/// Sombra suave alrededor de lo que se levanta.
fn elevado(l: &mut Lienzo, (x, y, w, h): R, r: i32) {
    l.sombra_caja(x, y, w, h, r)
}
fn centrado(l: &mut Lienzo, f: usize, cx: i32, y: i32, max: i32, s: &str, c: u32) {
    let a = ancho(f, s).min(max);
    l.texto_en(f, cx - a / 2, y, max, s, c);
}
/// Cuánto crece, en centésimas de 256, la app `i` del muelle cuando lo elegido está en `p`.
fn crece(i: i32, p: i32) -> i32 {
    match (i * 256 - p).abs() {
        d @ 0..=255 => 64 * 256 - 40 * d,
        d @ 256..=511 => 24 * (512 - d),
        _ => 0,
    }
}
/// El trozo que contiene a los dos.
fn une(a: R, b: R) -> R {
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
}
/// Lo que se pasa de largo el rebote.
fn de_mas(a: i32, b: i32) -> i32 {
    ((b - a) / 9).clamp(-24, 24)
}
fn recorta(r: R) -> R {
    (r.0.max(0), r.1.max(0), r.2.min(1280), r.3.min(720))
}
/// Nombre centrado sobre la foto, con sombra.
fn sombreado(l: &mut Lienzo, f: usize, cx: i32, y: i32, max: i32, s: &str) {
    l.alfa = 130;
    centrado(l, f, cx + 1, y + 2, max, s, 0);
    l.alfa = 255;
    centrado(l, f, cx, y, max, s, 0xffffff)
}
/// Nombre de la app levantada: si no cabe en grande va en pequeño.
fn elegido(l: &mut Lienzo, cx: i32, y: i32, max: i32, s: &str, c: u32) {
    centrado(l, if ancho(F30, s) > max { F26 } else { F30 }, cx, y, max, s, c)
}
fn cara_de(a: usize) -> (&'static str, u32) {
    let ap = &APPS[a];
    match ap.orden {
        "caja_youtube" => ("YouTube", 0xf0002f),
        "caja_netflix" => ("Netflix", 0x0b0a0c),
        "caja_internet" => ("Internet", 0x0a8fb0),
        "goui_setting_HDMI2" => ("TV Box", 0xea6a25),
        "goui_setting_USB" => ("USB", 0xc98a10),
        "goui_app_widi" => ("Celular", 0x8b4df0),
        "goui_app_fileshare" => ("Archivos", 0x2a9a58),
        _ => (ap.nombre, ap.tono),
    }
}
/// Letreros mientras se organiza el inicio: con una app tomada y volteada.
const AYUDA: [&str; 3] = ["Flechas: mover  ·  OK: listo", "Arriba: mover  ·  Abajo: quitar", "OK: quitar  ·  Atrás: no"];
impl Ui {
    /// Valores que este estilo admite para la opción `k`; el primero es el que mejor le va.
    pub fn opciones(&self, k: usize) -> &'static [usize] {
        let e = self.est[EST];
        match k {
            EST | VID => &[0, 1, 2, 3],
            FON if e == 0 => &[],
            FON => &[0, 1],
            ANI => &[0, 1, 2, 3, 4],
            RES => &[0, 2, 1],
            // en el panel las apps ocupan un lado y la hora va en el otro
            HOR if e == 3 => &[2, 0],
            // la barra de arriba empieza a la izquierda
            // en las tarjetas, arriba queda un renglón: junto al Wi-Fi
            CLI if e == 0 && self.barra() == 2 => &[3, 4],
            CLI if e == 0 && self.barra() == 3 => &[3, 1, 2, 4],
            CLI if self.barra() == 2 => &[3, 0, 2, 4],
            CLI => &[0, 1, 2, 3, 4],
            BAR => [&[0, 1, 2, 3][..], &[], &[2, 0, 1], &[1, 0, 2]][e],
            _ => &[0, 1, 2],
        }
    }
    /// Lo elegido, o lo más parecido que admita el estilo.
    pub fn val(&self, k: usize) -> usize {
        let o = self.opciones(k);
        if o.contains(&self.est[k]) { self.est[k] } else { o.first().copied().unwrap_or(0) }
    }
    pub fn barra(&self) -> usize {
        if self.est[EST] == 1 { MUELLE } else { self.val(BAR) }
    }
    pub fn dice(&self, k: usize) -> &'static str {
        let v = self.val(k);
        match k {
            EST => ESTILO[v],
            ICO => ICONOS[v],
            TAMA => TAM[v],
            HOR => HORA[v],
            CLI => CLIMA[v],
            BAR => BARRA[v],
            VID => VIDRIO[v],
            FON => BANDEJA[v],
            RES => RESALTE[v],
            ANI => ANIMA[v],
            _ => WIFI[v],
        }
    }
    pub fn elige(&mut self, k: usize, s: i32) {
        let o = self.opciones(k);
        if o.is_empty() {
            return;
        }
        let i = o.iter().position(|x| *x == self.val(k)).unwrap_or(0) as i32;
        self.est[k] = o[(i + s).rem_euclid(o.len() as i32) as usize];
        if k == EST {
            let r = RECOMIENDA[self.est[EST]];
            (self.est[HOR], self.est[CLI], self.est[BAR]) = (r[0], r[1], r[2]);
            // en el muelle los iconos lucen más sueltos sobre la foto
            self.est[FON] = (self.est[EST] == 1) as usize
        }
        // si cambia el sitio o el tamaño de algo, lo movido a mano de ese algo vuelve a su lugar
        let m = &mut self.mov[self.est[EST]];
        match k {
            HOR => (m[0], m[2]) = ((0, 0), (0, 0)),
            CLI => m[1] = (0, 0),
            TAMA | BAR => *m = [(0, 0); 3],
            VID => self.de_quien = 0,
            _ => {}
        }
        self.cambio = true;
        self.todo()
    }
    /// Lo que se corre el diseño de tarjetas cuando la barra va a la derecha.
    pub fn dx(&self) -> i32 {
        match (self.est[EST], self.barra()) {
            (_, 1) => -108,
            (0, 2 | 3) => -51,
            _ => 0,
        }
    }
    /// Lo que suben la hora y las tarjetas para dejar sitio a la franja de abajo.
    pub fn dy(&self) -> (i32, i32) {
        if self.est[EST] == 0 && self.barra() == 3 { (-48, -54) } else { (0, 0) }
    }
    /// Lo que deja libre la barra, de izquierda a derecha.
    pub fn area(&self) -> (i32, i32) {
        match (self.est[EST], self.barra()) {
            (0, _) => (160 + self.dx(), 1223 + self.dx()),
            (_, 0) => (124, 1228),
            (_, 1) => (52, 1156),
            _ => (52, 1228),
        }
    }
    /// Apps por fila del inicio.
    pub fn columnas(&self) -> usize {
        match self.est[EST] {
            0 => [5, 4, 3][self.val(TAMA)],
            3 => [4, 3, 3][self.val(TAMA)],
            _ => usize::MAX,
        }
    }
    /// En tarjetas, el sitio de la que va en el puesto `j` de las que se ven: dos filas pegadas abajo.
    pub fn casilla(&self, j: usize) -> R {
        let (w, h, px, py) = [(196, 118, 213, 136), (250, 150, 271, 172), (340, 150, 361, 172)][self.val(TAMA)];
        let c = self.columnas();
        let j = j.min(2 * c - 1);
        (160 + px * (j % c) as i32, 688 + self.dy().1 - h - py * (1 - (j / c) as i32), w, h)
    }
    /// Panel de apps: rectángulo, lado de cada casilla y filas a la vista.
    fn cuadro(&self) -> (R, i32, usize) {
        let ((x, y, w, h), g, f) = self.cuadro_fijo();
        let (ox, oy) = self.corre(2);
        ((x + ox, y + oy, w, h), g, f)
    }
    fn cuadro_fijo(&self) -> (R, i32, usize) {
        let k = self.val(TAMA);
        let (g, c) = ([116, 150, 168][k], self.columnas());
        let n = (self.apps.len() + c) / c;
        let filas = n.min([4, 3, 3][k]);
        let (w, h) = (g * c as i32 + 28, g * filas as i32 + 28);
        let (a, b) = self.area();
        let x = if self.val(HOR) == 0 { b - w } else { a };
        ((x, ((720 - h) / 2).max(108), w, h), g, filas)
    }
    /// Primera app a la vista en los tres estilos nuevos, y cuántas caben.
    pub fn ventana(&self) -> (usize, usize) {
        let n = self.apps.len() + 1;
        let f = self.f.min(n - 1);
        let k = self.val(TAMA);
        let m = match self.est[EST] {
            1 => {
                let b = [52, 66, 80][k];
                ((1180 - 48 - 286 - b * 112 / 100) / (b + [12, 16, 18][k])) as usize
            }
            2 => {
                let (a, b) = self.area();
                ((b - a - 24) / [112, 128, 150][k]) as usize
            }
            _ => {
                let (c, r) = (self.columnas(), self.cuadro().2);
                return ((f / c + 1).saturating_sub(r) * c, c * r);
            }
        }
        .min(n);
        (f.saturating_sub(m / 2).min(n - m), m)
    }
    /// Sitio de lo elegido cuando es el número `i`: en el muelle, su posición en 256avos; en lo demás, píxeles.
    fn punto(&self, i: usize) -> (i32, i32) {
        if !self.casa() {
            let q = self.dentro(false);
            return (0, q.y + i.saturating_sub(self.desde()) as i32 * q.paso);
        }
        let i = i.min(self.apps.len());
        let (de, m) = self.ventana();
        let j = i.saturating_sub(de) as i32;
        let (ox, oy) = self.corre(2);
        match self.est[EST] {
            0 => {
                let q = self.casilla(i - self.desde().min(i));
                (q.0 + self.dx() + ox, q.1 + oy)
            }
            1 => (i as i32 * 256, 0),
            2 => {
                let w = [112, 128, 150][self.val(TAMA)];
                let (a, b) = self.area();
                (anclado(self.val(HOR), a, b, w * m as i32 + 24) + ox + 12 + w * j + w / 2, 0)
            }
            _ => {
                let ((x, y, ..), g, _) = self.cuadro();
                let c = self.columnas() as i32;
                (x + 14 + g * (j % c) + g / 2, y + 14 + g * (j / c) + g / 2)
            }
        }
    }
    /// Dónde está ahora lo elegido: en su sitio, o de camino.
    pub fn donde(&self) -> (i32, i32) {
        let b = self.punto(self.f);
        match &self.paso {
            None => b,
            Some(p) => {
                // sale rápido y llega frenando
                let frena = |q: i32| 256 - q * q / 256;
                let (k, pasa) = match self.est[ANI] {
                    // llega a la mitad del tiempo, se pasa un poco y vuelve
                    1 if p.t < 128 => (p.t * 3 - p.t * p.t / 128, 0),
                    1 => (256, (p.t - 128) * (256 - p.t) / 64),
                    // responde al instante y se va posando
                    2 => (256 - (256 - p.t) * (256 - p.t) / 256 * (256 - p.t) / 256, 0),
                    _ => (frena(256 - p.t), 0),
                };
                let va = |a: i32, b: i32| a + (b - a) * k / 256 + de_mas(a, b) * pasa / 256;
                (va(p.de.0, b.0), va(p.de.1, b.1))
            }
        }
    }
    /// Qué hay justo debajo de lo elegido mientras se desliza.
    pub fn cual(&self) -> usize {
        // la app tomada es la que viaja
        if self.paso.is_none() || self.toma {
            return self.f;
        }
        let p = self.donde();
        let (de, m) = match (self.casa(), self.est[EST]) {
            (true, 1..) => self.ventana(),
            (true, _) => (self.desde(), 2 * self.columnas()),
            _ => (self.desde(), 6),
        };
        (de..de + m)
            .filter(|i| !self.casa() || *i <= self.apps.len())
            .min_by_key(|i| {
                let q = self.punto(*i);
                (q.0 - p.0).abs() + (q.1 - p.1).abs()
            })
            .unwrap_or(self.f)
    }
    /// Lo elegido echa a andar desde donde estaba.
    pub fn desliza(&mut self, de: (i32, i32)) {
        if let Some(p) = self.pasa.take() {
            self.sucio.push(p.zona)
        }
        let b = self.punto(self.f);
        let mut zona = recorta(self.zona_entre(de, b));
        if self.est[ANI] == 4 {
            self.paso = None;
            return self.sucio.push(zona);
        }
        if self.est[ANI] == 1 {
            let z = recorta(self.zona_entre(de, (b.0 + de_mas(de.0, b.0), b.1 + de_mas(de.1, b.1))));
            zona = une(zona, z)
        }
        // en el muelle, al volver a abrirse se mueven todas
        if self.est[EST] == 1 && self.posado > 0 {
            zona = self.fila()
        }
        // si se corta un movimiento a medias, lo que ese tocaba también se repinta
        let suya = zona;
        if let Some(p) = &self.paso {
            zona = une(zona, if p.ini.is_none() { p.zona } else { p.suya })
        }
        // la capa de detrás es de otro movimiento, aunque ocupe el mismo sitio
        self.capa.0 = (0, 0, 0, 0);
        self.paso = Some(Paso { de, t: 0, ini: None, zona, suya, cuadro: (0, 0, 0, 0) })
    }
    /// Entran `n` lugares nuevos: lo que se ve corre hacia el otro lado.
    pub fn pagina(&mut self, n: i32) {
        if self.est[ANI] == 4 || !self.casa() && self.p == P::Usb {
            return self.todo();
        }
        let (r, m) = (self.ocupa(), n.clamp(-3, 3));
        let (zona, dir) = if !self.casa() {
            let q = self.dentro(false);
            // la marca de avance
            self.sucio.push((q.marca - 4, q.y - 4, q.marca + 12, q.y + 5 * q.paso + q.alto + 4));
            ((q.x - 30, q.y - 26, q.x + q.w + 14, q.y + 5 * q.paso + q.alto + 32), (0, m * q.paso))
        } else {
            match self.est[EST] {
                0 => ((r.0 - 20, r.1 - 14, r.2 + 14, r.3 + 16), (0, n.signum() * [136, 172, 172][self.val(TAMA)])),
                1 => (self.fila(), (m * (self.muelle().0 + self.muelle().1), 0)),
                2 => ((r.0 - 30, r.1 - 40, r.2 + 30, r.3 + 40), (m * self.celda(), 0)),
                _ => (self.zona_apps(), (0, n.signum() * self.cuadro().1)),
            }
        };
        // su marca va fuera de esa zona en algunos estilos
        if self.casa() {
            self.sucio.push(recorta((r.0 - 60, r.1 - 60, r.2 + 60, r.3 + 60)))
        }
        self.posado = 0;
        self.capa.0 = (0, 0, 0, 0);
        self.pasa = Some(Pasa { zona: recorta(zona), dir, t: 0, ini: None, fondo: Vec::new(), vieja: Vec::new(), nueva: Vec::new() })
    }
    /// Un cuadro más de la animación; `ahora` en milisegundos. Falso cuando ya no se mueve nada.
    pub fn anima(&mut self, ahora: i32) -> bool {
        if let Some(p) = &mut self.pasa {
            let ini = *p.ini.get_or_insert(ahora - 20);
            p.t = (ahora.wrapping_sub(ini) * 256 / 240).clamp(0, 256);
            let (z, fin) = (p.zona, p.t == 256);
            self.sucio.push(z);
            (self.toque, self.tic) = (Some(ahora), None);
            return !fin;
        }
        let zona = self.paso.as_ref().map(|p| p.zona);
        let sigue = self.anda(ahora);
        let antes = self.posado;
        let t0 = *self.toque.get_or_insert(ahora);
        if self.p != P::Inicio || self.riel || self.toma || self.abre.is_some() {
            self.posado = 0;
            (self.toque, self.tic) = (Some(ahora), None);
        } else if zona.is_some() {
            // al moverse, vuelve a alzarse por el camino
            self.posado = self.posado.min(self.paso.as_ref().map_or(0, |p| (256 - 2 * p.t).max(0)))
        } else {
            let meta = if ahora.wrapping_sub(t0) > QUIETO { 256 } else { 0 };
            if self.posado != meta {
                let v = (ahora.wrapping_sub(self.tic.unwrap_or(ahora - 30)) * 256 / if self.est[ANI] == 4 { 1 } else { 340 }).clamp(1, 256);
                self.posado = if meta > 0 { (self.posado + v).min(256) } else { (self.posado - v).max(0) };
                self.tic = Some(ahora)
            }
            if self.posado == meta {
                self.tic = None
            }
        }
        if self.posado == 0 && antes > 0 {
            // desde aquí solo se mueven las de alrededor
            self.capa.0 = (0, 0, 0, 0)
        }
        // solo cambia lo elegido: si va de camino, su cuadro ya lo repinta
        if self.posado != antes && zona.is_none() {
            let b = self.punto(self.f);
            let z = if self.est[EST] == 1 { self.fila() } else { self.zona_entre(b, b) };
            if antes == 0 || self.posado == 0 {
                self.capa.0 = (0, 0, 0, 0)
            }
            self.sucio.push(recorta(z))
        }
        let meta = if self.voltea { 256 } else { 0 };
        if self.gira != meta && !sigue {
            let v = (ahora.wrapping_sub(self.tgira.unwrap_or(ahora - 30)) * 256 / if self.est[ANI] == 4 { 1 } else { 280 }).clamp(1, 256);
            self.gira = if self.voltea { (self.gira + v).min(256) } else { (self.gira - v).max(0) };
            self.tgira = Some(ahora).filter(|_| self.gira != meta);
            self.sucio.push(self.vuelta())
        }
        sigue || self.tic.is_some() || self.tgira.is_some()
    }
    /// Lo que se repinta mientras la app tomada se da la vuelta.
    pub fn vuelta(&self) -> R {
        let b = self.punto(self.f);
        recorta(self.zona_entre(b, b))
    }
    fn girada(&self, a: Option<usize>) -> bool {
        self.toma && self.gira > 0 && a == Some(self.ed)
    }
    /// Lo ancho que se ve algo de lado `t` a esta altura de la vuelta.
    fn canto(&self, t: i32) -> i32 {
        let q = 256 - (256 - 2 * self.gira).abs();
        (t * (65536 - q * q) / 65536).max(4)
    }
    /// La app tomada a media vuelta: el icono se estrecha y vuelve a abrirse por detrás con sus dos opciones.
    fn dorso(&self, l: &mut Lienzo, a: Option<usize>, (cx, cy): (i32, i32), t: i32) {
        let w = self.canto(t);
        let r = self.radio(t) * w / t;
        let (x, y) = (cx - w / 2, cy - t / 2);
        if self.gira < 128 {
            // primera mitad: la cara de la app se va de canto
            l.redondo(x, y, w, t, r, self.color(a), true);
            if w > t / 2 {
                self.dibujo(l, a, (cx, cy), w, 0xffffff, true)
            }
            return;
        }
        // segunda mitad: el dorso con dos zonas, arriba mover y abajo quitar, a juego con el tema
        let to = self.tono();
        l.redondo(x, y, w, t, r, to.caja, true);
        if w < t * 55 / 100 {
            return; // aún muy de canto: el contenido esperaría, para no amontonarse
        }
        let rojo = if self.claro { 0xd23b32 } else { 0xe4675f };
        if self.confirma {
            // esperando el OK para quitar: un visto grande en rojo
            let s = t * 30 / 100;
            let th = (t * 12 / 100).max(3);
            raya(l, (cx - s * 6 / 10, cy + s / 10), (cx - s / 10, cy + s / 2), th, rojo);
            raya(l, (cx - s / 10, cy + s / 2), (cx + s * 7 / 10, cy - s / 2), th, rojo);
            return;
        }
        // un filo sutil separa las dos zonas
        l.alfa = 50;
        l.redondo(cx - t * 20 / 100, cy - 1, t * 40 / 100, 2, 1, to.sub, true);
        l.alfa = 255;
        // mover (arriba): una flecha hacia arriba, punta clara y tallo corto (figura va en 1/16 de px)
        let aw = (t * 16 / 100).max(5);
        let ym = y + t * 30 / 100;
        l.figura(&[((cx - aw) * 16, ym * 16), (cx * 16, (ym - aw * 5 / 4) * 16), ((cx + aw) * 16, ym * 16)], to.tinta);
        l.redondo(cx - aw * 3 / 10, ym - 1, aw * 3 / 5, aw * 4 / 5, 1, to.tinta, true);
        // quitar (abajo): una equis en rojo
        let (xr, xt, yq) = ((t * 14 / 100).max(4), (t * 5 / 100).max(2), y + t * 72 / 100);
        let e = xt * 7 / 10;
        for s in [1i32, -1] {
            l.figura(
                &[
                    ((cx - xr - e * s) * 16, (yq - s * xr + e) * 16),
                    ((cx - xr + e * s) * 16, (yq - s * xr - e) * 16),
                    ((cx + xr + e * s) * 16, (yq + s * xr - e) * 16),
                    ((cx + xr - e * s) * 16, (yq + s * xr + e) * 16),
                ],
                rojo,
            );
        }
    }
    /// La fila de apps del muelle con su letrero, sin los botones de la barra.
    pub fn fila(&self) -> R {
        let r = self.ocupa();
        recorta((r.0 - 150, r.1 - 8, r.2 - 140, r.3 + 24))
    }
    /// Cuánto está alzado lo elegido, de 0 a 256: baja cuando nadie toca el control.
    pub fn alto(&self) -> i32 {
        let q = 256 - self.posado;
        q * q * (768 - 2 * q) / 65536
    }
    fn anda(&mut self, ahora: i32) -> bool {
        let dura = [150, 250, 270, 85, 1][self.est[ANI]];
        let de = self.donde();
        let Some(p) = &mut self.paso else { return false };
        // el primer cuadro ya se nota: la tecla responde al instante
        let ini = *p.ini.get_or_insert(ahora - 30);
        p.t = (ahora.wrapping_sub(ini) * 256 / dura).clamp(0, 256);
        let (fin, toda) = (p.t == 256, p.zona);
        let z = if self.est[EST] == 1 && self.posado > 0 { toda } else { recorta(self.zona_entre(de, self.donde())) };
        // el rebote vuelve sobre sus pasos: al acabar se repinta por donde pasó
        self.sucio.push(if fin && self.est[ANI] == 1 { toda } else { z });
        if fin {
            self.paso = None
        } else if let Some(p) = &mut self.paso {
            p.cuadro = z
        }
        !fin
    }
    /// Lo que cambia cuando lo elegido va de `a` a `b`, con su sombra.
    fn zona_entre(&self, a: (i32, i32), b: (i32, i32)) -> R {
        let (x0, x1, y0, y1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
        if !self.casa() {
            let q = self.dentro(false);
            return (q.x - 30, y0 - 26, q.x + q.w + 30, y1 + q.alto + 32);
        }
        let (z, k) = (self.zona_apps(), self.val(TAMA));
        match self.est[EST] {
            0 => {
                let (_, _, w, h) = self.casilla(0);
                (x0 - 30, y0 - 34, x1 + w + 30, y1 + h + 28)
            }
            1 => {
                let (b, sep, m, _) = self.muelle();
                let de = self.ventana().0 as i32;
                let (i, j) = (x0.div_euclid(256) - 1, (x1 + 255).div_euclid(256) + 2);
                let c = self.ocupa();
                let izq = c.0 + 24;
                // el nombre puede ser más ancho que su icono
                let vi = self.visibles();
                let a = (i.max(0)..j).map(|i| ancho(F30, self.corto(vi.get(i as usize).copied())).min(360)).max().unwrap_or(0) / 2 + 26;
                let lado = b + sep;
                let (p, q) = (izq + (i - de) * lado - 28, izq + (j - de) * lado + m + 28);
                let (g, h) = (izq + (i + 1 - de) * lado + b / 2, izq + (j - 2 - de) * lado + b + m);
                (p.min(g - a).max(0), c.1 - 8, q.max(h + a), 720.min(c.3 + 24))
            }
            2 => {
                let w = self.celda() * if self.solo() { 152 } else { 58 } / 100 + 26;
                (x0 - w, z.1, x1 + w, z.3)
            }
            _ => {
                let g = self.cuadro().1 * if self.solo() { 152 } else { 53 } / 100;
                (x0 - g - 26, y0 - g - 28, x1 + g + 26, y1 + g + 26)
            }
        }
    }
    /// Medidas del muelle: lado de una app, separación, lo que crece alrededor de la elegida y ancho total.
    fn muelle(&self) -> (i32, i32, i32, i32) {
        let k = self.val(TAMA);
        let (b, sep) = ([52, 66, 80][k], [12, 16, 18][k]);
        let m = b * 112 / 100;
        (b, sep, m, 48 + self.ventana().1 as i32 * (b + sep) + if self.riel { 0 } else { m } + 34 + 5 * 52 - 8)
    }
    /// Cambió el foco entre las apps y la barra. En el muelle están juntas y basta con repintarlo.
    pub fn foco(&mut self) {
        if let Some(p) = self.pasa.take() {
            self.sucio.push(p.zona)
        }
        if self.est[EST] == 1 && self.casa() {
            self.paso = None;
            self.sucio.push(self.zona_apps())
        } else {
            self.todo()
        }
    }
    /// Lo que hay que repintar al moverse entre las apps.
    pub fn zona_apps(&self) -> R {
        if self.est[EST] == 3 {
            let (x, y, w, h) = self.cuadro().0;
            (x - 44, y - 50, x + w + 44, y + h + 50)
        } else {
            let y = self.corre(2).1;
            (0, (440 + y).max(0), 1280, (720 + y).min(720))
        }
    }
    /// Lo que hay que repintar al moverse por la barra.
    pub fn zona_barra(&self) -> R {
        match (self.est[EST], self.barra()) {
            (0, 0) => (0, 0, 340, 720),
            (0, 1) => (940, 0, 1280, 720),
            (0, 2) => (0, 0, 1280, FRANJA + 2),
            (0, _) => (0, 718 - FRANJA, 1280, 720),
            (_, 0) => (0, 130, 380, 600),
            (_, 1) => (900, 130, 1280, 600),
            (_, 2) => (30, 10, 700, 150),
            _ if self.casa() => self.zona_apps(),
            _ => (0, 440, 1280, 720),
        }
    }
    pub fn dentro(&self, canales: bool) -> Dentro {
        let (a, b) = self.area();
        let arriba = self.barra() == 2;
        let mut q = match self.est[EST] {
            0 => {
                let x = 168 + self.dx();
                let (y, paso, alto, tit) = [(124, 96, 84, 86), (124, 96, 84, 86), (152, 90, 80, 130), (98, 90, 80, 72)][self.barra()];
                Dentro { x, w: 920, y, paso, alto, hoja: None, tit: (x - 2, tit, 0), marca: x + 944 }
            }
            1 => Dentro {
                x: 268,
                w: 736,
                y: 118,
                paso: 78,
                alto: 74,
                hoja: Some((250, 104, 780, 490)),
                tit: (640, 80, 1),
                marca: 1015,
            },
            3 if !canales => {
                let x = if self.val(HOR) == 0 { b - 680 } else { a };
                let (y, h) = if arriba { (100, 592) } else { (36, 648) };
                let paso = (h - 112) / 6;
                Dentro {
                    x: x + 18,
                    w: 634,
                    y: y + 98,
                    paso,
                    alto: paso - 4,
                    hoja: Some((x, y, 680, h)),
                    tit: (x + 30, y + 74, 0),
                    marca: x + 663,
                }
            }
            _ => {
                let (y, paso) = if arriba { (184, 86) } else { (124, 95) };
                Dentro { x: a + 6, w: b - a - 40, y, paso, alto: paso - 10, hoja: None, tit: (a + 6, y - 34, 0), marca: b - 16 }
            }
        };
        // debajo de estas filas va la muestra del reloj
        if self.p == P::Reloj && (self.est[EST] != 0 || self.barra() > 1) {
            (q.paso, q.alto) = (62, 58)
        }
        q
    }
    /// Sitio de la lista de canales con el menú de fondo.
    pub fn marco_vivo(&self) -> R {
        let (a, b) = self.area();
        match self.est[EST] {
            0 => {
                let (a, b) = [(112, 700), (112, 700), (142, 706), (86, 640)][self.barra()];
                (150 + self.dx(), a, 1256 + self.dx(), b)
            }
            1 => (60, 104, 1220, 598),
            _ => (a, if self.barra() == 2 { 172 } else { 112 }, b, 700),
        }
    }
    /// Dónde va el reloj en esta pantalla, y cómo: si no cabe entero se queda sin segundos o más pequeño.
    pub fn reloj_en(&self, h: (u32, u32)) -> (i32, i32, Est) {
        let (x, y, e) = self.reloj_fijo(h);
        if !self.casa() {
            return (x, y, e);
        }
        let (ox, oy) = self.corre(0);
        ((x + ox).min(1268 - medida(h, e).1).max(12), y + oy, e)
    }
    fn reloj_fijo(&self, h: (u32, u32)) -> (i32, i32, Est) {
        let e = self.reloj;
        let (a, b, y, ancla) = match self.p {
            P::Inicio | P::Mover => {
                let (a, b) = self.area();
                let s = self.est[EST];
                let (a, b) = if s != 3 {
                    (a, b)
                } else {
                    let (x, _, w, _) = self.cuadro_fijo().0;
                    if self.val(HOR) == 0 { (a, x - 30) } else { (x + w + 30, b) }
                };
                let baja = match s {
                    0 => self.dy().0,
                    1 => 40,
                    2 => 87,
                    _ => 160,
                };
                (a, b, base(e) + baja, self.val(HOR))
            }
            P::Reloj if self.est[EST] != 0 || self.barra() > 1 => {
                let q = self.dentro(false);
                (q.x, q.x + q.w, q.hoja.map_or(if self.est[EST] == 0 && self.barra() == 3 { 636 } else { 692 }, |r| r.1 + r.3 - 20), 1)
            }
            P::Reloj => {
                let (x, y) = sitio(P::Reloj, h, e);
                return (x + self.dx(), y, e);
            }
            p => {
                let (x, y) = sitio(p, h, e);
                return (x, y, e);
            }
        };
        let mut e = e;
        if self.est[EST] == 0 && self.casa() {
            // entre la fila de arriba y el saludo; el que es muy alto se achica
            let techo = match self.barra() {
                2 => FRANJA,
                3 => 62,
                _ if ancla == 2 && self.val(WIF) != 2 => 92,
                _ => 76,
            };
            while e[1] < 2 && y - crate::reloj::alto_de(e) < techo {
                e[1] += 1
            }
        }
        // en tarjetas a la izquierda queda como siempre
        if self.est[EST] == 0 && self.casa() && ancla == 0 {
            let (x, y) = sitio(P::Inicio, h, e);
            return (x + self.dx(), y + self.dy().0, e);
        }
        if medida(h, e).1 > b - a {
            e[2] = 1
        }
        if medida(h, e).1 > b - a {
            e[1] = e[1].max(1)
        }
        let y = if self.casa() { y - base(self.reloj) + base(e) } else { y };
        (anclado(ancla, a, b, medida(h, e).1), y, e)
    }
    pub fn vidrio(&self, l: &mut Lienzo, (x, y, w, h): R, r: i32) {
        let (c, op) = if self.claro { (0xf7f3ec, (196, 164)) } else { (0x0e1018, (92, 140)) };
        l.esmerila(&self.borroso, x, y, w, h, r, c, op)
    }
    /// Cómo se resalta lo elegido. Cada estilo tiene su forma, la misma en el inicio y en sus listas.
    fn modo(&self) -> Modo {
        match (self.est[RES], self.est[EST]) {
            (1, _) => Modo::Color,
            (2, _) | (_, 0) => Modo::Vidrio,
            (_, 1) => Modo::Punto,
            (_, 2) => Modo::Linea,
            // sobre el tema claro el blanco no se vería
            _ if self.claro => Modo::Color,
            _ => Modo::Blanco,
        }
    }
    /// Lo elegido lleva fondo lleno, con el texto oscuro encima.
    fn lleno(&self) -> bool {
        matches!(self.modo(), Modo::Color | Modo::Blanco)
    }
    /// Vidrio limpio: apenas toma el color del menú, para que no se ensucie con la foto.
    fn limpio(&self) -> u32 {
        mezcla(ac_de(self), if self.claro { 0xffffff } else { 0x454b5a }, 216) & 0xffffff
    }
    pub fn alza(&self, l: &mut Lienzo, r: R, radio: i32) {
        let (x, y, w, h) = r;
        let ac = ac_de(self);
        let m = self.modo();
        let radio = if m == Modo::Punto { radio.max(h / 2).min(38) } else { radio };
        elevado(l, r, radio);
        let (c, op) = match m {
            Modo::Color => (ac, if self.est[VID] == 0 { (244, 226) } else { (236, 196) }),
            Modo::Blanco => (0xf6f4f0, (244, 228)),
            _ if self.claro => (self.limpio(), (214, 236)),
            Modo::Linea => (0x10131c, (150, 196)),
            _ => (self.limpio(), (150, 186)),
        };
        l.esmerila(&self.borroso, x, y, w, h, radio, c, op);
        match m {
            // como el punto que lleva debajo la app del muelle
            Modo::Punto => l.redondo(x + 9, y + h / 2 - 8, 5, 16, 2, ac, true),
            Modo::Linea => l.redondo(x + radio, y + h - 6, w - 2 * radio, 4, 2, ac, true),
            _ => {}
        }
    }
    /// Los colores del texto que va encima de lo elegido.
    pub fn encima(&self) -> (u32, u32) {
        if self.lleno() { (SOBRE, 0x4a3a26) } else { (self.tono().tinta, self.tono().sub) }
    }
    /// Lo elegido donde no hay foto detrás: encima de un canal.
    pub fn llano(&self) -> u32 {
        match self.modo() {
            Modo::Color => ac_de(self),
            Modo::Blanco => 0xf6f4f0,
            _ if self.claro => mezcla(ac_de(self), 0xffffff, 130) & 0xffffff,
            _ => self.limpio(),
        }
    }
    /// La marca de la barra: más viva cuando se está en ella.
    pub fn marca_barra(&self, l: &mut Lienzo, (x, y, w, h): R, r: i32, foco: bool) {
        let c = match self.modo() {
            Modo::Color => ac_de(self),
            Modo::Blanco => 0xf6f4f0,
            _ => self.tono().tinta,
        };
        l.alfa = if self.lleno() { 255 } else if foco { 96 } else { 50 };
        l.redondo(x, y, w, h, r, c, true);
        l.alfa = 255
    }
    fn tono(&self) -> &'static Tono {
        if self.claro { &CLA } else { &OSC }
    }
    pub fn corto(&self, a: Option<usize>) -> &str {
        match a {
            None => "Organizar",
            Some(a) if a < NA => cara_de(a).0,
            // «Google Play Store» no cabe: basta con «Play Store»
            Some(a) => self.nombre(a).strip_prefix("Google ").unwrap_or(self.nombre(a)),
        }
    }
    /// El icono de una app, de lado `t` y centrado; `None` es Organizar.
    pub fn app(&self, l: &mut Lienzo, a: Option<usize>, cx: i32, cy: i32, t: i32) {
        if self.girada(a) {
            return self.dorso(l, a, (cx, cy), t);
        }
        let (x, y, r) = (cx - t / 2, cy - t / 2, t * 28 / 100);
        let ex = a.and_then(|a| self.extra.get(a.wrapping_sub(NA)));
        let orden = a.filter(|a| *a < NA).map_or("", |a| APPS[a].orden);
        let c = self.color(a);
        let juego = self.val(ICO);
        // el fondo del emblema de la caja, para que las esquinas no dejen un borde y para quitarlo en los otros juegos
        let piel = ex.and_then(|e| e.cara.get(32 * 4..32 * 4 + 3)).map(|p| (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32);
        let k = l.alfa;
        let tinta = match juego {
            1 => {
                // sobre una tarjeta llena necesita más cuerpo
                if t >= 72 && self.est[EST] > 1 && !self.solo() && self.lleno() {
                    l.alfa = k * 225 / 255;
                    l.redondo(x, y, t, t, r, 0x0a0c13, true);
                    l.alfa = k
                } else {
                    l.esmerila(&self.borroso, x, y, t, t, r, 0x0a0c13, (118, 142))
                }
                if orden == "caja_netflix" { 0xf0303a } else { mezcla(c, 0xffffff, 105) & 0xffffff }
            }
            2 => {
                let c = if orden == "caja_netflix" { 0xb80a14 } else { c };
                l.tarjeta(x, y, t, t, t / 2, mezcla(c, 0xffffff, 78) & 0xffffff, mezcla(c, 0, 70) & 0xffffff);
                0xffffff
            }
            _ => {
                l.redondo(x, y, t, t, r, piel.unwrap_or(c), true);
                0xffffff
            }
        };
        self.dibujo(l, a, (cx, cy), t, tinta, juego != 0)
    }
    fn color(&self, a: Option<usize>) -> u32 {
        match (a, a.and_then(|a| self.extra.get(a.wrapping_sub(NA)))) {
            (_, Some(e)) => e.color,
            (Some(a), _) if a < NA => cara_de(a).1,
            _ => 0x5d6372,
        }
    }
    /// La figura de una app, sin su fondo. `suelto`: el emblema de la caja va sin el suyo.
    fn dibujo(&self, l: &mut Lienzo, a: Option<usize>, (cx, cy): (i32, i32), t: i32, tinta: u32, suelto: bool) {
        let ex = a.and_then(|a| self.extra.get(a.wrapping_sub(NA)));
        let orden = a.filter(|a| *a < NA).map_or("", |a| APPS[a].orden);
        if let Some(e) = ex.filter(|e| !e.cara.is_empty()) {
            let (x, y) = (cx - t / 2, cy - t / 2);
            let piel = e.cara.get(32 * 4..32 * 4 + 3).map(|p| (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32);
            return if !suelto {
                l.imagen_en(&e.cara, x, y, t, None)
            } else {
                let q = t * 88 / 100;
                l.imagen_en(&e.cara, cx - q / 2, cy - q / 2, q, piel)
            };
        }
        // figuras en milésimas del lado
        let pt = |px: i32, py: i32| (cx * 16 + px * t * 16 / 1000, cy * 16 + py * t * 16 / 1000);
        match orden {
            "caja_youtube" => l.figura(&[pt(-140, -215), pt(215, 0), pt(-140, 215)], tinta),
            "caja_netflix" => {
                let (o, v) = if !suelto { (0xb1060f, 0xe50914) } else { (mezcla(tinta, 0, 60) & 0xffffff, tinta) };
                l.figura(&[pt(-205, -300), pt(-70, -300), pt(-70, 300), pt(-205, 300)], o);
                l.figura(&[pt(70, -300), pt(205, -300), pt(205, 300), pt(70, 300)], o);
                l.figura(&[pt(-205, -300), pt(-70, -300), pt(205, 300), pt(70, 300)], v)
            }
            _ => {
                let i = match a {
                    None => ic::AJUSTES,
                    Some(a) if a < NA => APPS[a].icono,
                    _ => ic::TIENDA,
                };
                let q = t * 62 / 100;
                l.icono_en(i, cx - q / 2, cy - q / 2, q, tinta)
            }
        }
    }
    /// Tarjeta suelta: vidrio, icono y nombre al lado.
    pub fn tarjeta(&self, l: &mut Lienzo, r: R, a: Option<usize>, alta: bool) {
        let (x, y, w, h) = r;
        if !alta {
            self.vidrio(l, r, 22)
        }
        let cy = y + h / 2;
        // lado del emblema, dónde empieza, dónde va el nombre y su letra
        let (q, ini, tx, f, baja) = [(48, 90, 55, F26, 9), (64, 103, 80, F30, 11), (88, 145, 108, F40, 14)][self.val(TAMA)];
        let x0 = x + w / 2 - ini; // mismo punto en todas: la columna de emblemas queda alineada
        self.app(l, a, x0 + q / 2, cy, if alta { q + q / 8 * self.alto() / 256 } else { q });
        l.texto_en(f, x0 + tx, cy + baja, x + w - x0 - tx - 4, self.corto(a), if alta { self.encima().0 } else { 0xffffff });
    }
    /// Apps del inicio en los tres estilos nuevos.
    pub fn dib_apps(&self, l: &mut Lienzo, ac: u32) {
        let t = self.tono();
        let vi = self.visibles();
        let (n, k) = (vi.len() + 1, self.val(TAMA));
        let (de, m) = self.ventana();
        // mientras se desliza están todas: lo elegido las va tapando
        let sel = if self.riel || self.paso.is_some() { usize::MAX } else { self.f.min(n - 1) };
        let quien = |i: usize| vi.get(i).copied();
        let (ox, oy) = self.corre(2);
        // sin bandeja, los iconos van directos sobre la foto
        let solo = self.solo();
        let tinta = if solo { 0xffffff } else { t.tinta };
        match self.est[EST] {
            1 => {
                let (b, sep, _, w) = self.muelle();
                let (x0, y0) = (640 - w / 2 + ox, 652 - b + oy);
                if !solo && !self.sobre {
                    elevado(l, (x0, y0, w, b + 32), 32);
                    self.vidrio(l, (x0, y0, w, b + 32), 32)
                }
                // hay más hacia ese lado
                if de > 0 && !self.vacia {
                    l.redondo(x0 + 9, 662 - b / 2 + oy, 6, 12, 3, t.sub, true)
                }
                // cuánto crece cada app según lo lejos que está de la elegida: la suma no cambia, así que las lejanas no se mueven
                let p = if self.riel { i32::MIN / 2 } else { self.donde().0 };
                let crece = |i: i32| crece(i, p);
                let mut va = (1..3).map(|j| crece(de as i32 - j)).sum::<i32>() * b;
                let (lo, hi) = self.tramo();
                let mut lejos = Vec::new();
                for i in de..de + m {
                    let g = crece(i as i32);
                    let x = x0 + 24 + (i - de) as i32 * (b + sep) + va / 25600;
                    va += b * g;
                    if !self.vacia && (self.riel || i as i32 * 256 <= lo - 512 || i as i32 * 256 >= hi + 512) {
                        lejos.push(((i as i32 * 256 - p).abs(), i, x + b / 2))
                    }
                }
                // de fuera hacia lo elegido, como al deslizarse: las sombras se cruzan siempre igual
                lejos.sort_unstable();
                for (_, i, cx) in lejos.into_iter().rev() {
                    self.suelta(l, quien(i), cx, 668 - b / 2 + oy, b)
                }
                let x = x0 + w - 34 - 252 - 24;
                l.alfa = if solo || self.sobre { 0 } else { 90 };
                l.redondo(x + 6, y0 + 20, 2, b - 8, 1, t.sub, true);
                l.alfa = 255;
                if de + m < n && !self.vacia {
                    l.redondo(x - 6, 662 - b / 2 + oy, 6, 12, 3, t.sub, true)
                }
                for (i, (s, ico, _)) in RIEL.iter().enumerate().skip(1).filter(|_| !self.sobre) {
                    let cx = x + 48 + (i as i32 - 1) * 52;
                    let cy = 668 - b / 2 + oy;
                    self.boton(l, *ico, s, (cx, cy), self.riel && i == self.rf, self.riel && i == self.rf, ac)
                }
            }
            2 => {
                let (w, y0, y1) = ([112, 128, 150][k], [548, 528, 506][k] + oy, 672 + oy);
                let (a, b) = self.area();
                let an = w * m as i32 + 24;
                let x0 = anclado(self.val(HOR), a, b, an) + ox;
                let r = (x0, y0, an, y1 - y0);
                if !solo && !self.sobre {
                    elevado(l, r, 30);
                    self.vidrio(l, r, 30)
                }
                for (j, i) in (de..de + m).enumerate() {
                    let cx = x0 + 12 + w * j as i32 + w / 2;
                    if self.vacia || solo && self.vecina(i) || !solo && i == sel {
                        continue;
                    }
                    let q = w * 47 / 100;
                    if solo {
                        self.crecida(l, quien(i), (cx, 0), 0);
                        continue;
                    }
                    self.app(l, quien(i), cx, y0 + 18 + q / 2, q);
                    centrado(l, F26, cx, y1 - 20, w - 8, self.corto(quien(i)), t.tinta);
                    if j + 1 < m && i + 1 != sel {
                        l.alfa = 60;
                        l.rect(cx + w / 2, y0 + 30, 1, y1 - 60 - y0, t.sub);
                        l.alfa = 255
                    }
                }
                for (x, hay) in [(x0 + 5, de > 0), (x0 + an - 10, de + m < n)] {
                    if hay && !self.vacia {
                        l.redondo(x, (y0 + y1) / 2 - 8, 5, 16, 2, tinta, true)
                    }
                }
            }
            _ => {
                let (r, g, _) = self.cuadro();
                let c = self.columnas();
                if !solo && !self.sobre {
                    elevado(l, r, 36);
                    self.vidrio(l, r, 36)
                }
                let sitio = |j: usize| (r.0 + 14 + g * (j % c) as i32 + g / 2, r.1 + 14 + g * (j / c) as i32 + g / 2);
                for (j, i) in (de..n.min(de + m)).enumerate().filter(|_| !self.vacia).filter(|x| if solo { !self.vecina(x.1) } else { x.1 != sel }) {
                    let (cx, cy) = sitio(j);
                    if solo {
                        self.crecida(l, quien(i), (cx, cy), 0);
                        continue;
                    }
                    self.app(l, quien(i), cx, cy - 15, g / 2);
                    centrado(l, F26, cx, cy + g / 4 + 16, g - 10, self.corto(quien(i)), t.tinta)
                }
                // más filas arriba o abajo
                for (y, hay) in [(r.1 + 6, de > 0), (r.1 + r.3 - 10, de + m < n)] {
                    if hay && !self.vacia {
                        l.redondo(r.0 + r.2 / 2 - 14, y, 28, 5, 2, tinta, true)
                    }
                }
            }
        }
    }
    /// Los iconos van sueltos sobre la foto, sin bandeja ni tarjeta.
    fn solo(&self) -> bool {
        self.val(FON) == 1 && self.est[EST] != 0
    }
    fn radio(&self, q: i32) -> i32 {
        if self.val(ICO) == 2 { q / 2 } else { q * 28 / 100 }
    }
    /// Lo que mide la casilla de una app.
    fn celda(&self) -> i32 {
        if self.est[EST] == 2 { [112, 128, 150][self.val(TAMA)] } else { self.cuadro().1 }
    }
    /// Un icono del muelle; sin bandeja lleva su propia sombra.
    fn suelta(&self, l: &mut Lienzo, a: Option<usize>, cx: i32, cy: i32, q: i32) {
        if self.solo() {
            l.alfa = 150;
            elevado(l, (cx - q / 2, cy - q / 2, q, q), self.radio(q));
            l.alfa = 255
        }
        self.app(l, a, cx, cy, q)
    }
    /// Un icono que se levanta; `cerca`, de 0 a 256, es cuánto. Si lo elegido va de vidrio o de color,
    /// el propio icono pasa poco a poco a serlo: sin aros ni nada alrededor.
    fn posa(&self, l: &mut Lienzo, a: Option<usize>, (cx, cy): (i32, i32), q: i32, cerca: i32) {
        let (x, y) = (cx - q / 2, cy - q / 2);
        let w = if self.girada(a) { self.canto(q) } else { q };
        elevado(l, (cx - w / 2, y, w, q), self.radio(q) * w / q);
        l.alfa = 255;
        if self.girada(a) || self.est[RES] == 0 || cerca < 8 {
            return self.app(l, a, cx, cy, q);
        }
        let k = (cerca as u32).min(255);
        let entre = |a: u32, b: u32| mezcla(a, b, k) & 0xffffff;
        let c = self.color(a);
        let vidrio = self.val(ICO) == 1;
        let (de, op) = if vidrio { (0x0a0c13, 142) } else { (c, 255) };
        let viva = mezcla(c, 0xffffff, 105) & 0xffffff;
        let antes = if vidrio { viva } else { 0xffffff };
        let (fondo, fin, tinta) = match self.modo() {
            Modo::Color => (ac_de(self), 244, SOBRE),
            _ if self.claro => (self.limpio(), 214, mezcla(c, 0, 60) & 0xffffff),
            _ => (self.limpio(), 168, viva),
        };
        let op = (op * (255 - k) + fin * k) / 255;
        l.esmerila(&self.borroso, x, y, q, q, self.radio(q), entre(de, fondo), (op, op));
        self.dibujo(l, a, (cx, cy), q, entre(antes, tinta), true)
    }
    /// La casilla `i` cambia mientras lo elegido va de camino, o es la elegida.
    fn vecina(&self, i: usize) -> bool {
        if self.riel {
            return false;
        }
        let (p, b, g) = (self.punto(i), self.punto(self.f), self.celda());
        let a = self.paso.as_ref().map_or(b, |p| p.de);
        let entre = |p: i32, a: i32, b: i32| p > a.min(b) - g && p < a.max(b) + g;
        entre(p.0, a.0, b.0) && entre(p.1, a.1, b.1)
    }
    /// Icono suelto con su nombre; `cerca`, de 0 a 256, es cuánto se ha levantado.
    fn crecida(&self, l: &mut Lienzo, a: Option<usize>, (cx, cy): (i32, i32), cerca: i32) {
        let g = self.celda();
        let (chico, grande) = (g * 47 / 100, g * 72 / 100);
        let q = chico + (grande - chico) * cerca / 256;
        // el pie del icono apenas sube: crece hacia arriba
        let (pie, letra) = if self.est[EST] == 2 {
            let k = self.val(TAMA);
            let oy = self.corre(2).1;
            ([548, 528, 506][k] + 18 + chico + oy, 652 + oy)
        } else {
            (cy - 15 + g / 4, cy + g / 4 + 16)
        };
        let y = pie - q / 2 - 8 * cerca / 256;
        l.alfa = 150 + cerca as u32 * 105 / 256;
        self.posa(l, a, (cx, y), q, cerca);
        let s = self.corto(a);
        let f = if cerca > 128 && ancho(F30, s) < g - 6 { F30 } else { F26 };
        sombreado(l, f, cx, letra, g - 8, s)
    }
    /// Entre qué dos puntos del muelle se mueve lo elegido.
    fn tramo(&self) -> (i32, i32) {
        let b = self.punto(self.f).0;
        let a = self.paso.as_ref().map_or(b, |p| p.de.0);
        // bajando o volviendo a alzarse se mueven todas
        if self.posado > 0 {
            return (i32::MIN / 4, i32::MAX / 4);
        }
        // el rebote se pasa un poco del sitio
        let c = if self.est[ANI] == 1 { b + de_mas(a, b) } else { b };
        (a.min(c), a.max(c))
    }
    /// La app elegida, levantada; en el muelle, también las de al lado, que crecen con ella.
    pub fn alta_app(&self, l: &mut Lienzo, ac: u32) {
        let t = self.tono();
        let vi = self.visibles();
        let k = self.val(TAMA);
        let (de, m) = self.ventana();
        let (ox, oy) = self.corre(2);
        let quien = |i: usize| vi.get(i).copied();
        let (pt, sel) = (self.donde(), self.cual());
        let solo = self.solo();
        if solo && self.est[EST] != 1 {
            // cada icono crece según lo cerca que pasa lo elegido
            let g = self.celda();
            let mut v: Vec<_> = (de..(de + m).min(vi.len() + 1))
                .filter(|i| self.vecina(*i))
                .map(|i| {
                    let p = self.punto(i);
                    let lejos = (p.0 - pt.0).abs().max((p.1 - pt.1).abs());
                    ((256 - lejos * 256 / g).max(0) * self.alto() / 256, i)
                })
                .collect();
            v.sort_unstable();
            for (cerca, i) in v {
                self.crecida(l, quien(i), self.punto(i), cerca)
            }
            // ya en su sitio, una marca dice cuál es
            let y = if self.est[EST] == 2 { 664 + oy } else { pt.1 + g / 4 + 27 };
            l.alfa = (256 - self.alto()).min(255) as u32;
            l.redondo(pt.0 - 7, y, 14, 5, 2, ac, true);
            l.alfa = 255;
            return;
        }
        match self.est[EST] {
            1 => {
                let (b, sep, ancha, w) = self.muelle();
                let x0 = 640 - w / 2 + ox;
                let (lo, hi) = self.tramo();
                let alto = self.alto();
                let crece = |i: i32| crece(i, pt.0);
                let mut va = (1..3).map(|j| crece(de as i32 - j)).sum::<i32>() * b;
                let (mut altas, mut lejos) = (Vec::new(), Vec::new());
                let mut centro = 0;
                for i in de..de + m {
                    let g = crece(i as i32);
                    let x = x0 + 24 + (i - de) as i32 * (b + sep) + va / 25600;
                    let q = b + b * g / 25600;
                    va += b * g;
                    // en reposo todas miden igual y se reparten el mismo ancho
                    let j = (i - de) as i32;
                    let suyo = x0 + 24 + j * (b + sep) + (2 * j + 1) * ancha / (2 * m as i32) + b / 2;
                    let cx = suyo + (x + q / 2 - suyo) * alto / 256;
                    let q = b + (q - b) * alto / 256;
                    let cerca = (256 - (i as i32 * 256 - pt.0).abs()).max(0);
                    centro += cx * cerca;
                    if cerca > 0 {
                        altas.push((cerca, i, cx, q))
                    } else if i as i32 * 256 > lo - 512 && (i as i32 * 256) < hi + 512 {
                        lejos.push(((i as i32 * 256 - pt.0).abs(), i, cx, q))
                    }
                }
                lejos.sort_unstable();
                for (_, i, cx, q) in lejos.into_iter().rev() {
                    self.suelta(l, quien(i), cx, 668 - q / 2 + oy, q)
                }
                altas.sort_unstable();
                for (cerca, i, cx, q) in altas {
                    let cy = 668 - q / 2 - 18 * cerca / 256 * alto / 256 + oy;
                    l.alfa = cerca as u32 * 255 / 256;
                    self.posa(l, quien(i), (cx, cy), q, cerca)
                }
                let cx = centro / 256;
                let s = self.corto(quien(sel));
                let a = ancho(F30, s).min(360) + 40;
                let (xx, y) = ((cx - a / 2).clamp(12, 1268 - a), 650 - b * (100 + 64 * alto / 256) / 100 + oy);
                if solo {
                    sombreado(l, F30, xx + a / 2, y - 24, 360, s)
                } else {
                    self.vidrio(l, (xx, y - 60, a, 46), 23);
                    l.texto_en(F30, xx + 20, y - 27, 360, s, t.tinta);
                }
                l.redondo(cx - 7, 672 + oy, 14, 6, 3, ac, true)
            }
            2 => {
                let (w, y0, y1) = ([112, 128, 150][k], [548, 528, 506][k] + oy, 672 + oy);
                let cx = pt.0;
                let a = self.alto();
                let (q, an) = (w * (47 + 23 * a / 256) / 100, w * (98 + 18 * a / 256) / 100);
                let (y, pie) = (y0 + 8 - 50 * a / 256, y1 - 4 - 8 * a / 256);
                let r = (cx - an / 2, y, an, pie - y);
                self.alza(l, r, 30);
                self.app(l, quien(sel), cx, y0 + 18 - 40 * a / 256 + q / 2, q);
                elegido(l, cx, y1 - 20 - 16 * a / 256, an - 14, self.corto(quien(sel)), self.encima().0)
            }
            _ => {
                let g = self.cuadro().1;
                let (cx, cy) = pt;
                let a = self.alto();
                let (an, q) = (g * (96 + 10 * a / 256) / 100, g * (50 + 10 * a / 256) / 100);
                let k = (cx - an / 2, cy - an / 2 - 5 * a / 256, an, an);
                self.alza(l, k, 30);
                self.app(l, quien(sel), cx, k.1 + 14 + q / 2, q);
                elegido(l, cx, k.1 + an - 16, an - 14, self.corto(quien(sel)), self.encima().0)
            }
        }
    }
    /// Barra de las tarjetas: una franja de lado a lado, por cualquiera de los cuatro bordes.
    pub fn dib_franja(&self, l: &mut Lienzo) {
        let (b, t) = (self.barra(), self.tono());
        let act = if self.casa() { P::Inicio } else { self.pila.get(1).map_or(self.p, |x| x.0) };
        let es = |i: usize| if self.riel { i == self.rf } else { RIEL[i].2 == act };
        if b < 2 {
            // con foco se abre y muestra los nombres
            let w = if self.riel { 324 } else { 120 };
            let x = if b == 0 { 0 } else { 1280 - w };
            self.vidrio(l, (x, 0, w, 720), 0);
            for (i, (n, ico, _)) in RIEL.iter().enumerate() {
                let y = 84 + i as i32 * 94;
                if es(i) {
                    self.marca_barra(l, (x + 20, y, w - 40, 74), 22, self.riel)
                }
                let c = if es(i) { self.encima().0 } else { t.tinta };
                l.icono(*ico, 0, x + 40, y + 17, c);
                if self.riel {
                    l.texto(F30, x + 100, y + 48, n, c);
                }
            }
            return;
        }
        let y = if b == 2 { 0 } else { 720 - FRANJA };
        self.vidrio(l, (0, y, 1280, FRANJA), 0);
        // tumbada, solo la elegida lleva nombre
        let mut x = 101;
        for (i, (n, ico, _)) in RIEL.iter().enumerate() {
            let w = if es(i) { 78 + ancho(F30, n) } else { 64 };
            if es(i) {
                self.marca_barra(l, (x, y + 9, w, FRANJA - 18), 18, self.riel)
            }
            let c = if es(i) { self.encima().0 } else { t.tinta };
            l.icono_en(*ico, x + 16, y + FRANJA / 2 - 16, 32, c);
            if es(i) {
                l.texto(F30, x + 58, y + FRANJA / 2 + 10, n, c);
            }
            x += w + 4
        }
    }
    /// Un botón de la barra; con el foco enseña su nombre por el lado libre.
    fn boton(&self, l: &mut Lienzo, ico: u8, n: &str, (cx, cy): (i32, i32), s: bool, letrero: bool, ac: u32) {
        let t = self.tono();
        if s {
            self.marca_barra(l, (cx - 25, cy - 25, 50, 50), 25, letrero)
        }
        let solo = self.solo() && self.casa() && self.barra() == MUELLE;
        if solo && !s {
            l.alfa = 110;
            l.icono_en(ico, cx - 15, cy - 13, 32, 0);
            l.alfa = 255
        }
        l.icono_en(ico, cx - 16, cy - 16, 32, if s && (!solo || self.lleno()) { self.encima().0 } else if solo { 0xffffff } else { t.tinta });
        if letrero {
            let a = ancho(F30, n) + 40;
            let (x, y) = match self.barra() {
                0 => (cx + 42, cy - 23),
                1 => (cx - 42 - a, cy - 23),
                2 => ((cx - a / 2).max(40), cy + 38),
                _ => (cx - a / 2, cy - 96),
            };
            self.vidrio(l, (x, y, a, 46), 23);
            l.texto(F30, x + 20, y + 33, n, t.tinta);
        }
    }
    /// Barra de los estilos nuevos. En el muelle, solo por dentro: en el inicio va con las apps.
    pub fn dib_barra(&self, l: &mut Lienzo, ac: u32) {
        let b = self.barra();
        if b == MUELLE && self.casa() {
            return;
        }
        let (r, x, y, px, py) = match b {
            0 => ((24, 150, 60, 420), 54, 184, 0, 70),
            1 => ((1196, 150, 60, 420), 1226, 184, 0, 70),
            2 => ((52, 24, 384, 58), 89, 53, 62, 0),
            _ => ((448, 620, 384, 64), 485, 652, 62, 0),
        };
        self.vidrio(l, r, 29);
        let act = if self.casa() { P::Inicio } else { self.pila.get(1).map_or(self.p, |x| x.0) };
        for (i, (n, ico, p)) in RIEL.iter().enumerate() {
            let s = if self.riel { i == self.rf } else { *p == act };
            let i = i as i32;
            self.boton(l, *ico, n, (x + px * i, y + py * i), s, s && self.riel, ac)
        }
    }
    /// El inicio, o el inicio mientras se mueven sus cosas.
    pub fn casa(&self) -> bool {
        matches!(self.p, P::Inicio | P::Mover)
    }
    /// Lo que se movió a mano, en este estilo: 0 hora, 1 clima, 2 apps.
    pub fn corre(&self, q: usize) -> (i32, i32) {
        self.mov[self.est[EST]][q]
    }
    /// Dónde va cada cosa del inicio. La fecha y el clima siguen al reloj.
    fn coloca(&self, d: &Vivo) -> Sitios {
        let s = self.est[EST];
        let (a, b) = self.area();
        let h = d.hora.unwrap_or((20, 45));
        let (fx, fy, _) = self.reloj_fijo(h);
        let (rx, ry, e) = self.reloj_en(h);
        let (ox, oy) = (rx - fx, ry - fy);
        let an = medida(h, e).1;
        let anc = self.val(HOR);
        let (x0, x1) = match (anc, s) {
            (0, 0) => (166 + self.dx() + ox, b + ox),
            (0, _) => (rx + 4, b),
            (1, _) => (rx + an / 2 - 600, rx + an / 2 + 600),
            (_, 0) => (a, b + ox),
            _ => (a, rx + an - 4),
        };
        let y = if s == 0 { 292 + self.dy().0 + oy } else { ry - base(e) + base(self.reloj).max(232) + 58 };
        // Wi-Fi, y lo que ocupa
        let renglon = s == 0 && self.barra() > 1;
        let mut libre = b;
        let mut wifi = (0, 0, 0, 0);
        if self.val(WIF) != 2 {
            let t = if d.wifi <= 0 { "Sin internet" } else if self.val(WIF) == 1 { &d.red } else { "" };
            let w = ancho(F26, t).min(300);
            libre = b - 39 - if w > 0 { 40 + w } else { 22 };
            wifi = (b - 44 - if w > 0 { 14 + w } else { 0 }, if renglon { 12 } else if s == 0 { 36 } else { 24 }, b, if renglon { 62 } else if s == 0 { 92 } else { 78 })
        }
        let clima = d.clima.as_ref().filter(|_| self.val(CLI) < 4).map(|k| {
            let w = 52 + ancho(F40, &format!("{}°", k.ahora)) + 16 + ancho(F30, &k.ciudad);
            let (x, y) = match self.val(CLI) {
                // en tarjetas va encima de la hora; en los demás, debajo de la fecha
                0 if s == 0 => (anclado(anc, x0 - 2, if anc == 2 { libre.min(x1) } else { x1 }, w), 57 + oy),
                0 => (anclado(anc, x0 - 2, x1, w), y + 56),
                1 => (a + 4, 62),
                2 => (640 - w / 2, 62),
                _ => (libre - w, 62),
            };
            let (ox, oy) = self.corre(1);
            let y = if renglon { 47 } else { y };
            ((x + ox).min(1268 - w).max(12), (y + oy).clamp(44, 700), w)
        });
        // lo que ocupa la hora con su fecha
        let f = ancho(F30, &d.fecha).max(200);
        let fx = anclado(anc, x0, x1, f);
        let cae = if s == 0 { 56 } else { 14 };
        let hora = (rx.min(fx) - 6, ry - crate::reloj::alto_de(e), (rx + an).max(fx + f) + 6, y + cae);
        Sitios { reloj: (rx, ry, e), x0, x1, y, wifi, clima, hora }
    }
    /// Lo que ocupan las apps, con la elegida levantada.
    fn ocupa(&self) -> R {
        let k = self.val(TAMA);
        let (ox, oy) = self.corre(2);
        match self.est[EST] {
            0 => (150 + self.dx() + ox, self.casilla(0).1 - 12 + oy, 1254 + self.dx() + ox, 704 + self.dy().1 + oy),
            1 => {
                let b = [52, 66, 80][k];
                let (n, m) = (self.ventana().1 as i32, b * 112 / 100);
                let w = 48 + n * (b + [12, 16, 18][k]) + m + 34 + 5 * 52 - 8;
                (640 - w / 2 + ox, 650 - b * 164 / 100 - 62 + oy, 640 + w / 2 + ox, 686 + oy)
            }
            2 => {
                let (a, b) = self.area();
                let w = [112, 128, 150][k] * self.ventana().1 as i32 + 24;
                let x = anclado(self.val(HOR), a, b, w) + ox;
                (x - 10, [548, 528, 506][k] - 46 + oy, x + w + 10, 686 + oy)
            }
            _ => {
                let (x, y, w, h) = self.cuadro().0;
                (x - 6, y - 6, x + w + 6, y + h + 6)
            }
        }
    }
    fn hueco_barra(&self) -> R {
        match (self.est[EST], self.barra()) {
            (0, 0) => (0, 0, 122, 720),
            (0, 1) => (1158, 0, 1280, 720),
            // el clima y el Wi-Fi van en la misma franja
            (0, 2) => (0, 0, 640, FRANJA),
            (0, 3) => (0, 720 - FRANJA, 1280, 720),
            (_, 0) => (24, 150, 86, 570),
            (_, 1) => (1194, 150, 1256, 570),
            (_, 2) => (52, 24, 436, 82),
            _ => (0, 0, 0, 0),
        }
    }
    /// Cuánto se pisan entre sí las cosas del inicio o se salen de la pantalla, y dónde está la `q`.
    pub fn choque(&self, d: &Vivo, q: usize) -> (i32, R) {
        let s = self.coloca(d);
        let c = s.clima.map_or((0, 0, 0, 0), |(x, y, w)| (x - 6, y - 38, x + w + 6, y + 14));
        let v = [s.hora, c, self.ocupa(), s.wifi, self.hueco_barra()];
        let pisa = |a: R, b: R| (a.2.min(b.2) - a.0.max(b.0)).max(0) * (a.3.min(b.3) - a.1.max(b.1)).max(0);
        let choque: i32 = (0..5).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| pisa(v[i], v[j])).sum();
        // lo que se salga de la pantalla cuenta igual que pisar algo
        let fuera: i32 = v[..3].iter().filter(|r| r.2 > r.0).map(|r| ((8 - r.0).max(0) + (r.2 - 1272).max(0) + (6 - r.1).max(0) + (r.3 - 714).max(0)) * 1000).sum();
        let franja = if self.est[EST] == 0 && self.barra() == 2 { (640, 0, 1280, FRANJA) } else { (0, 0, 0, 0) };
        (choque + fuera + pisa(v[0], franja) + pisa(v[2], franja), v[q])
    }
    /// Agranda o achica lo que se está moviendo. Si así ya no cabe donde estaba, vuelve a su sitio de fábrica.
    pub fn agranda(&mut self, mas: bool, d: &Vivo) {
        let (e, hay) = (self.est[EST], self.choque(d, 0).0);
        let antes = self.mov[e];
        match self.f {
            0 => {
                let k = self.reloj[1];
                self.reloj[1] = if mas { k.saturating_sub(1) } else { (k + 1).min(2) }
            }
            2 => {
                let k = self.val(TAMA);
                self.est[TAMA] = if mas { (k + 1).min(2) } else { k.saturating_sub(1) }
            }
            _ => return,
        }
        if self.choque(d, 0).0 > hay {
            self.mov[e] = [(0, 0); 3];
            if self.choque(d, 0).0 > hay {
                self.mov[e] = antes
            }
        }
        self.cambio = true;
        self.todo()
    }
    /// Mueve una cosa del inicio con las flechas. Si en medio hay otra, salta al otro lado; si no cabe, se queda.
    pub fn arrastra(&mut self, (dx, dy): (i32, i32), d: &Vivo) {
        const PASO: i32 = 16;
        let (e, q) = (self.est[EST], self.f.min(2));
        let antes = self.mov[e][q];
        let mide = |u: &Ui| u.choque(d, q);
        let (hay, r0) = mide(self);
        for n in 1..80 {
            self.mov[e][q] = (antes.0 + dx * PASO * n, antes.1 + dy * PASO * n);
            let (c, r) = mide(self);
            if c <= hay && r != r0 {
                self.cambio = true;
                return self.todo();
            }
        }
        self.mov[e][q] = antes
    }
    /// Cuántas cosas se pueden mover ahora, y la siguiente a la elegida.
    pub fn otra(&mut self, d: &Vivo) {
        self.f = (self.f + 1) % 3;
        if self.f == 1 && self.coloca(d).clima.is_none() {
            self.f = 2
        }
        self.todo()
    }
    /// Encima del inicio: qué se está moviendo y con qué teclas.
    pub fn dib_mover(&self, l: &mut Lienzo, d: &Vivo) {
        let s = self.coloca(d);
        let r = match self.f {
            0 => s.hora,
            1 => s.clima.map_or(s.hora, |(x, y, w)| (x - 6, y - 38, x + w + 6, y + 14)),
            _ => self.ocupa(),
        };
        // se atenúa lo demás
        l.atenua((r.0 - 14, r.1 - 10, r.2 + 14, r.3 + 10), 28, 84);
        self.letrero(l, d, r, if self.f == 1 { "OK: otra cosa  ·  Atrás: listo" } else { "CH+ CH-: tamaño  ·  OK: otra cosa  ·  Atrás: listo" })
    }
    /// Con una app tomada en el inicio.
    pub fn dib_toma(&self, l: &mut Lienzo, d: &Vivo) {
        self.letrero(l, d, self.ocupa(), AYUDA[if self.confirma { 2 } else { self.voltea as usize }])
    }
    /// Donde puede salir cualquiera de esos letreros.
    pub fn zona_letrero(&self, d: &Vivo) -> R {
        let z = AYUDA.map(|m| {
            let (x, y, w) = self.sitio_letrero(d, self.ocupa(), m);
            (x - 30, y - 30, x + w + 30, y + 74)
        });
        recorta(une(une(z[0], z[1]), z[2]))
    }
    /// Se tomó, se volteó o se soltó una app sin cambiar nada más: basta con su icono y el letrero.
    fn cambia_toma(&mut self) {
        if self.p != P::Inicio || self.riel || self.paso.is_some() || self.pasa.is_some() || self.abre.is_some() {
            return self.todo();
        }
        self.capa.0 = (0, 0, 0, 0);
        self.letra = true;
        self.sucio.push(self.vuelta())
    }
    /// Ayuda en un renglón pequeño, donde menos tape; `r` es lo que no debe tapar.
    fn sitio_letrero(&self, d: &Vivo, r: R, m: &str) -> (i32, i32, i32) {
        let s = self.coloca(d);
        let w = ancho(F26, m) + 36;
        let c = s.clima.map_or((0, 0, 0, 0), |(x, y, w)| (x, y - 38, x + w, y + 14));
        let pisa = |(x, y): (i32, i32), b: R| (b.2.min(x + w + 10) - b.0.max(x - 10)).max(0) as i64 * (b.3.min(y + 48) - b.1.max(y - 10)).max(0) as i64;
        let tapa = |p| pisa(p, r) * 50 + pisa(p, self.ocupa()) * 9 + pisa(p, s.hora) + pisa(p, c) + pisa(p, s.wifi) + pisa(p, self.hueco_barra());
        // primero al centro; si ahí tapa algo, a un lado
        let (x, y) = [640 - w / 2, 1240 - w, 140].into_iter().flat_map(|x| (0..33).map(move |i| (x, 20 + i * 20))).min_by_key(|p| tapa(*p)).unwrap_or((40, 24));
        (x, y, w)
    }
    fn letrero(&self, l: &mut Lienzo, d: &Vivo, r: R, m: &str) {
        let (x, y, w) = self.sitio_letrero(d, r, m);
        let m0 = x + w / 2;
        let t = self.tono();
        self.vidrio(l, (x, y, w, 38), 19);
        centrado(l, F26, m0, y + 27, w, m, t.tinta)
    }
    /// Toma una app para moverla con las flechas; si no estaba en el inicio, la pone.
    pub fn agarra(&mut self, a: usize) {
        // moverla a mano es elegir el orden
        self.apps = self.visibles();
        self.por_uso = false;
        let nueva = !self.apps.contains(&a);
        if nueva {
            self.apps.push(a)
        }
        let (antes, iba) = (self.f, self.paso.is_some());
        let i = self.apps.iter().position(|x| *x == a).unwrap_or(0);
        (self.ed, self.toma, self.paso) = (a, true, None);
        (self.voltea, self.confirma, self.gira, self.tgira) = (false, false, 0, None);
        self.f = i + (self.p == P::Apps) as usize;
        if nueva || iba || self.f != antes { self.todo() } else { self.cambia_toma() }
    }
    /// En la Tira, dónde está la app del puesto `i`. La página lo usa para tomarla con el dedo o el ratón.
    #[allow(dead_code)]
    pub fn caja_tira(&self, i: usize) -> R {
        let (k, (de, m)) = (self.val(TAMA), self.ventana());
        let w = [112, 128, 150][k];
        let (a, b) = self.area();
        let ((ox, oy), y) = (self.corre(2), [548, 528, 506][k]);
        let x = anclado(self.val(HOR), a, b, w * m as i32 + 24) + ox;
        (x + 12 + w * (i as i32 - de as i32), y + oy - 24, w, 696 - y)
    }
    /// Lleva la app tomada al puesto `j`.
    #[allow(dead_code)]
    pub fn lleva_app(&mut self, j: usize) {
        if let Some(i) = self.apps.iter().position(|x| self.toma && *x == self.ed) {
            let (a, j) = (self.apps.remove(i), j.min(self.apps.len()));
            self.apps.insert(j, a);
            if i != j {
                self.mueve(j)
            }
        }
    }
    pub fn suelta_app(&mut self) {
        if self.toma {
            let iba = self.paso.is_some();
            (self.toma, self.cambio, self.paso) = (false, true, None);
            (self.voltea, self.confirma, self.gira, self.tgira) = (false, false, 0, None);
            if iba { self.todo() } else { self.cambia_toma() }
        }
    }
    /// Las teclas con una app tomada.
    pub fn tecla_toma(&mut self, k: K) {
        let Some(i) = self.apps.iter().position(|x| *x == self.ed) else { return self.suelta_app() };
        if self.voltea {
            // ya mostrando el visto: OK quita, cualquier otra lo cancela
            if self.confirma {
                return match k {
                    K::Ok => {
                        self.apps.remove(i);
                        self.suelta_app();
                        self.todo()
                    }
                    _ => {
                        self.confirma = false;
                        self.cambia_toma()
                    }
                };
            }
            // por detrás: arriba la mueve, abajo pide quitarla (se confirma con OK), a un lado ya la va moviendo
            match k {
                K::Abajo => {
                    self.confirma = true;
                    return self.cambia_toma();
                }
                K::Atras | K::Menu => return self.suelta_app(),
                K::Izq | K::Der if self.p != P::Apps => {
                    self.voltea = false;
                    self.cambia_toma()
                }
                _ => {
                    self.voltea = false;
                    return self.cambia_toma();
                }
            }
        }
        let (n, lista) = (self.apps.len(), self.p == P::Apps);
        let c = if lista { 1 } else { self.columnas() };
        let j = match k {
            K::Izq if !lista && i % c > 0 => i - 1,
            K::Der if !lista && i % c + 1 < c => i + 1,
            K::Arriba if i >= c => i - c,
            K::Abajo if i / c < (n - 1) / c => (i + c).min(n - 1),
            K::Menu => {
                self.voltea = true;
                return self.cambia_toma();
            }
            K::Ok | K::Largo | K::Atras => return self.suelta_app(),
            _ => return,
        };
        if j < n {
            self.apps.swap(i, j);
            self.mueve(j + lista as usize)
        }
    }
    /// Hora, fecha, clima, Wi-Fi y avisos del inicio.
    pub fn dib_arriba(&self, l: &mut Lienzo, d: &Vivo, ac: u32) {
        let s = self.est[EST];
        let q = self.coloca(d);
        let ((rx, ry, e), b) = (q.reloj, self.area().1);
        let anc = self.val(HOR);
        let pon = |l: &mut Lienzo, f: usize, y: i32, t: &str| {
            l.sombra(f, anclado(anc, q.x0, q.x1, ancho(f, t)), y, t, 0xffffff);
        };
        let y = q.y;
        if let Some(h) = d.hora {
            dibuja(l, rx, ry, h, d.seg, e, ac);
            if s == 0 {
                pon(
                    l,
                    F40,
                    y,
                    if h.0 < 5 || h.0 >= 19 {
                        "Buenas noches"
                    } else if h.0 < 12 {
                        "Buenos días"
                    } else {
                        "Buenas tardes"
                    },
                );
                pon(l, F30, y + 42, &d.fecha)
            } else {
                pon(l, F30, y, &d.fecha)
            }
        } else {
            pon(l, F64, y - 100, "Bienvenido");
            pon(l, F30, y - 50, if d.wifi > 0 { "Conectado. Trayendo hora y clima" } else { "Conectando el Wi-Fi" })
        }
        if self.val(WIF) != 2 {
            let i = [ic::WIFI0, ic::WIFI2, ic::WIFI3, ic::WIFI4][barras(d.wifi)];
            let y = if s != 0 { 33 } else if self.barra() > 1 { 18 } else { 44 };
            l.icono(i, 0, b - 39, y, 0xffffff);
            let t = if d.wifi <= 0 { "Sin internet" } else if self.val(WIF) == 1 { &d.red } else { "" };
            let w = ancho(F26, t).min(300);
            l.sombra(F26, b - 53 - w, y + 28, t, 0xffffff);
        }
        if let (Some(k), Some((x, y, _))) = (&d.clima, q.clima) {
            let g = format!("{}°", k.ahora);
            l.icono(k.icono, 0, x, y - 35, 0xffffff);
            l.sombra(F40, x + 52, y, &g, 0xffffff);
            l.sombra(F30, x + 52 + ancho(F40, &g) + 16, y - 2, &k.ciudad, 0xffffff);
        }
    }
    pub fn dib_nota(&self, l: &mut Lienzo) {
        if self.aviso.is_empty() {
            return;
        }
        let an = ancho(F30, self.aviso) + 48;
        let (x, y) = if self.est[EST] == 0 { (self.area().1 + 1 - an, 272 + self.dy().0) } else { (640 - an / 2, 92) };
        l.redondo(x, y, an, 60, 18, 0x24222c, true);
        l.texto(F30, x + 24, y + 40, self.aviso, 0xffffff);
    }
    /// Título de una pantalla de adentro, con algo pequeño al lado, y la hora donde quede libre.
    pub fn dib_titulo(&self, l: &mut Lienzo, q: &Dentro, ti: &str, al: &str, hora: &str, fecha: &str) {
        let (x, y, centro) = q.tit;
        let (a, b) = self.area();
        let limite = if centro == 1 { 560 } else { q.hoja.map_or(b - 150, |r| r.0 + r.2 - 20) - x - ancho(F64, ti) - 28 };
        let w = if al.is_empty() { 0 } else { ancho(F30, al).min(limite.max(0)) };
        let x = if centro == 1 { x - (ancho(F64, ti) + if w > 0 { 28 + w } else { 0 }) / 2 } else { x };
        l.sombra(F64, x, y, ti, 0xffffff);
        if w > 0 {
            l.texto_en(F30, x + ancho(F64, ti) + 28, y - 4, limite, al, 0xffffff);
        }
        if hora.is_empty() {
            return;
        }
        match (self.est[EST], q.hoja) {
            (3, Some(r)) => {
                // la hora, grande, en el lado que deja la hoja
                let (a, b) = if self.val(HOR) == 0 { (a, r.0) } else { (r.0 + r.2, b) };
                let m = (a + b) / 2;
                l.sombra(F128, m - ancho(F128, hora) / 2, 360, hora, 0xffffff);
                l.sombra(F30, m - ancho(F30, fecha) / 2, 412, fecha, 0xffffff);
            }
            (0, _) => {
                l.sombra(F40, b + 1 - ancho(F40, hora), y - 4, hora, 0xffffff);
            }
            _ => {
                l.sombra(F40, b - 4 - ancho(F40, hora), 66, hora, 0xffffff);
            }
        }
    }
    /// Fondo de una fila: con el foco se levanta en el color del menú.
    pub fn dib_fila(&self, l: &mut Lienzo, q: &Dentro, y: i32, s: bool) {
        let (x, w, h) = (q.x, q.w, q.alto);
        if s {
            self.alza(l, (x - 6, y - 4, w + 12, h + 8), 24)
        } else if q.hoja.is_none() {
            self.vidrio(l, (x, y, w, h), 22)
        }
    }
    pub fn dib_hoja(&self, l: &mut Lienzo, q: &Dentro) {
        if let Some(r) = q.hoja {
            self.vidrio(l, r, 34)
        }
    }
}
fn ac_de(u: &Ui) -> u32 {
    PAL[u.acento].ac
}
