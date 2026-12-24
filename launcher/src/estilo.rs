//! Los cuatro estilos del menú y dónde va cada cosa en cada uno. Las opciones que no le quedan bien a un estilo no se ofrecen.
use super::*;

pub const ESTILO: [&str; 4] = ["Tarjetas", "Muelle", "Tira", "Panel"];
const ICONOS: [&str; 3] = ["Color", "Vidrio", "Redondos"];
const TAM: [&str; 3] = ["Pequeño", "Mediano", "Grande"];
const HORA: [&str; 3] = ["Izquierda", "Centro", "Derecha"];
const CLIMA: [&str; 5] = ["Con la hora", "Arriba, izquierda", "Arriba, centro", "Arriba, derecha", "Oculto"];
const BARRA: [&str; 3] = ["Izquierda", "Derecha", "Arriba"];
const WIFI: [&str; 3] = ["Solo icono", "Con nombre", "Oculto"];
/// Qué se puede elegir; es el sitio de cada cosa en `Ui::est`.
pub const EST: usize = 0;
pub const ICO: usize = 1;
pub const TAMA: usize = 2;
pub const HOR: usize = 3;
pub const CLI: usize = 4;
pub const BAR: usize = 5;
pub const WIF: usize = 6;
pub const NOMBRE: [&str; 7] = ["Estilo", "Iconos", "Tamaño", "Hora", "Clima", "Barra", "Wi-Fi"];
/// Hora, clima y barra con que se estrena cada estilo.
const RECOMIENDA: [[usize; 3]; 4] = [[0, 0, 0], [1, 0, 0], [0, 3, 2], [2, 0, 1]];
/// En el muelle la barra va dentro, con las apps.
pub const MUELLE: usize = 3;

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
    l.sombra_caja(x, y + 4, w, h, r)
}
fn centrado(l: &mut Lienzo, f: usize, cx: i32, y: i32, max: i32, s: &str, c: u32) {
    let a = ancho(f, s).min(max);
    l.texto_en(f, cx - a / 2, y, max, s, c);
}
/// Nombre de la app levantada: si no cabe en grande va en pequeño.
fn elegido(l: &mut Lienzo, cx: i32, y: i32, max: i32, s: &str) {
    centrado(l, if ancho(F30, s) > max { F26 } else { F30 }, cx, y, max, s, SOBRE)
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
impl Ui {
    /// Valores que este estilo admite para la opción `k`; el primero es el que mejor le va.
    pub fn opciones(&self, k: usize) -> &'static [usize] {
        let e = self.est[EST];
        match k {
            EST => &[0, 1, 2, 3],
            TAMA if e == 0 => &[],
            // en el panel las apps ocupan un lado y la hora va en el otro
            HOR if e == 3 => &[2, 0],
            // la barra de arriba empieza a la izquierda
            CLI if self.barra() == 2 => &[3, 0, 2, 4],
            CLI => &[0, 1, 2, 3, 4],
            BAR => [&[0, 1][..], &[], &[2, 0, 1], &[1, 0, 2]][e],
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
            (self.est[HOR], self.est[CLI], self.est[BAR]) = (r[0], r[1], r[2])
        }
        self.cambio = true;
        self.todo()
    }
    /// Lo que se corre el diseño de tarjetas cuando la barra va a la derecha.
    pub fn dx(&self) -> i32 {
        if self.barra() == 1 { -108 } else { 0 }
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
            0 => 4,
            3 => [4, 3, 3][self.val(TAMA)],
            _ => usize::MAX,
        }
    }
    /// Panel de apps: rectángulo, lado de cada casilla y filas a la vista.
    fn cuadro(&self) -> (R, i32, usize) {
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
    /// Lo que cambia al pasar de la app `v` a la elegida. Si se desplaza la fila o el muelle cambia de forma, todo.
    pub fn zona_paso(&self, v: usize, antes: (usize, usize)) -> R {
        let z = self.zona_apps();
        let (de, m) = self.ventana();
        if (de, m) != antes || v < de || v >= de + m {
            return z;
        }
        let k = self.val(TAMA);
        let (a, b) = (v.min(self.f), v.max(self.f));
        match self.est[EST] {
            2 => {
                let w = [112, 128, 150][k];
                let (x0, x1) = self.area();
                let x = anclado(self.val(HOR), x0, x1, w * m as i32 + 24) + 12;
                (x + w * (a - de) as i32 - 34, z.1, x + w * (b - de + 1) as i32 + 34, z.3)
            }
            3 => {
                let ((x, y, ..), g, _) = self.cuadro();
                let c = self.columnas();
                let (c0, c1) = ((v % c).min(self.f % c), (v % c).max(self.f % c));
                let (f0, f1) = ((a - de) / c, (b - de) / c);
                (
                    x + 14 + g * c0 as i32 - 34,
                    y + 14 + g * f0 as i32 - 38,
                    x + 14 + g * (c1 + 1) as i32 + 34,
                    y + 14 + g * (f1 + 1) as i32 + 34,
                )
            }
            _ => z,
        }
    }
    /// Lo que hay que repintar al moverse entre las apps.
    pub fn zona_apps(&self) -> R {
        if self.est[EST] == 3 {
            let (x, y, w, h) = self.cuadro().0;
            (x - 44, y - 50, x + w + 44, y + h + 50)
        } else {
            (0, 440, 1280, 720)
        }
    }
    /// Lo que hay que repintar al moverse por la barra.
    pub fn zona_barra(&self) -> R {
        match (self.est[EST], self.barra()) {
            (0, 0) => (0, 0, 340, 720),
            (_, 0) => (0, 130, 380, 600),
            (_, 1) => (900, 130, 1280, 600),
            (_, 2) => (30, 10, 700, 150),
            _ => (0, 440, 1280, 720),
        }
    }
    pub fn dentro(&self, canales: bool) -> Dentro {
        let (a, b) = self.area();
        let arriba = self.barra() == 2;
        let mut q = match self.est[EST] {
            0 => {
                let x = 168 + self.dx();
                Dentro { x, w: 920, y: 124, paso: 96, alto: 84, hoja: None, tit: (x - 2, 86, 0), marca: x + 944 }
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
        if self.p == P::Reloj && self.est[EST] != 0 {
            (q.paso, q.alto) = (62, 58)
        }
        q
    }
    /// Sitio de la lista de canales con el menú de fondo.
    pub fn marco_vivo(&self) -> R {
        let (a, b) = self.area();
        match self.est[EST] {
            0 => (150 + self.dx(), 112, 1256 + self.dx(), 700),
            1 => (60, 104, 1220, 598),
            _ => (a, if self.barra() == 2 { 172 } else { 112 }, b, 700),
        }
    }
    /// Dónde va el reloj en esta pantalla, y cómo: si no cabe entero se queda sin segundos o más pequeño.
    pub fn reloj_en(&self, h: (u32, u32)) -> (i32, i32, Est) {
        let e = self.reloj;
        let (a, b, y, ancla) = match self.p {
            P::Inicio => {
                let (a, b) = self.area();
                let s = self.est[EST];
                let (a, b) = if s != 3 {
                    (a, b)
                } else {
                    let (x, _, w, _) = self.cuadro().0;
                    if self.val(HOR) == 0 { (a, x - 30) } else { (x + w + 30, b) }
                };
                let baja = match s {
                    0 => 0,
                    1 => 40,
                    2 => 100,
                    _ => 160,
                };
                (a, b, base(e) + baja, self.val(HOR))
            }
            P::Reloj if self.est[EST] != 0 => {
                let q = self.dentro(false);
                (q.x, q.x + q.w, q.hoja.map_or(692, |r| r.1 + r.3 - 20), 1)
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
        // en tarjetas a la izquierda queda como siempre
        if self.est[EST] == 0 && self.p == P::Inicio && ancla == 0 {
            let (x, y) = sitio(P::Inicio, h, e);
            return (x + self.dx(), y, e);
        }
        let mut e = e;
        if medida(h, e).1 > b - a {
            e[2] = 1
        }
        if medida(h, e).1 > b - a {
            e[1] = 1
        }
        let y = if self.p == P::Inicio { y - base(self.reloj) + base(e) } else { y };
        (anclado(ancla, a, b, medida(h, e).1), y, e)
    }
    fn vidrio(&self, l: &mut Lienzo, (x, y, w, h): R, r: i32) {
        let (c, op) = if self.claro { (0xf7f3ec, 176) } else { (0x0e1018, 112) };
        l.esmerila(&self.borroso, x, y, w, h, r, c, op)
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
        let (x, y, r) = (cx - t / 2, cy - t / 2, t * 28 / 100);
        let ex = a.and_then(|a| self.extra.get(a.wrapping_sub(NA)));
        let orden = a.filter(|a| *a < NA).map_or("", |a| APPS[a].orden);
        let c = match (a, ex) {
            (_, Some(e)) => e.color,
            (Some(a), _) if a < NA => cara_de(a).1,
            _ => 0x5d6372,
        };
        let juego = self.val(ICO);
        // el fondo del emblema de la caja, para que las esquinas no dejen un borde y para quitarlo en los otros juegos
        let piel = ex.and_then(|e| e.cara.get(32 * 4..32 * 4 + 3)).map(|p| (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32);
        let k = l.alfa;
        let tinta = match juego {
            1 => {
                // sobre la tarjeta de color necesita más cuerpo
                l.alfa = k * if t >= 72 && self.est[EST] > 1 { 225 } else { 130 } / 255;
                l.redondo(x, y, t, t, r, 0x0a0c13, true);
                l.alfa = k;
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
        if let Some(e) = ex.filter(|e| !e.cara.is_empty()) {
            return if juego == 0 {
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
                let (o, v) = if juego == 0 { (0xb1060f, 0xe50914) } else { (mezcla(tinta, 0, 60) & 0xffffff, tinta) };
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
    pub fn tarjeta(&self, l: &mut Lienzo, r: R, a: Option<usize>) {
        let (x, y, w, h) = r;
        vidrio(l, r);
        let cy = y + h / 2;
        let x0 = x + w / 2 - 103; // mismo punto en todas: la columna de emblemas queda alineada
        self.app(l, a, x0 + 32, cy, 64);
        l.texto_en(F30, x0 + 80, cy + 11, x + w - x0 - 92, self.corto(a), 0xffffff);
    }
    /// Apps del inicio en los tres estilos nuevos.
    pub fn dib_apps(&self, l: &mut Lienzo, ac: u32) {
        let t = self.tono();
        let vi = self.visibles();
        let (n, k) = (vi.len() + 1, self.val(TAMA));
        let (de, m) = self.ventana();
        let sel = if self.riel { usize::MAX } else { self.f.min(n - 1) };
        let quien = |i: usize| vi.get(i).copied();
        match self.est[EST] {
            1 => {
                let (b, sep) = ([52, 66, 80][k], [12, 16, 18][k]);
                let lado = |i: usize| {
                    if i == sel {
                        b * 164 / 100
                    } else if sel != usize::MAX && i.abs_diff(sel) == 1 {
                        b * 124 / 100
                    } else {
                        b
                    }
                };
                let apps: i32 = (de..de + m).map(|i| lado(i) + sep).sum();
                let w = 48 + apps + 34 + 5 * 52 - 8;
                let (x0, y0) = (640 - w / 2, 652 - b);
                elevado(l, (x0, y0, w, b + 32), 32);
                self.vidrio(l, (x0, y0, w, b + 32), 32);
                let mut x = x0 + 24;
                // hay más hacia ese lado
                if de > 0 {
                    l.redondo(x0 + 9, 662 - b / 2, 6, 12, 3, t.sub, true)
                }
                for i in de..de + m {
                    let q = lado(i);
                    let cx = x + q / 2;
                    if i == sel {
                        let cy = 650 - q / 2;
                        elevado(l, (cx - q / 2, cy - q / 2, q, q), q * 28 / 100);
                        self.app(l, quien(i), cx, cy, q);
                        let s = self.corto(quien(i));
                        let a = ancho(F30, s).min(360) + 40;
                        let xx = (cx - a / 2).clamp(12, 1268 - a);
                        self.vidrio(l, (xx, cy - q / 2 - 60, a, 46), 23);
                        l.texto_en(F30, xx + 20, cy - q / 2 - 27, 360, s, t.tinta);
                        l.redondo(cx - 7, 672, 14, 6, 3, ac, true)
                    } else {
                        self.app(l, quien(i), cx, 668 - q / 2, q)
                    }
                    x += q + sep
                }
                l.alfa = 90;
                l.redondo(x + 6, y0 + 20, 2, b - 8, 1, t.sub, true);
                l.alfa = 255;
                if de + m < n {
                    l.redondo(x - 6, 662 - b / 2, 6, 12, 3, t.sub, true)
                }
                for (i, (s, ico, _)) in RIEL.iter().enumerate().skip(1) {
                    let cx = x + 48 + (i as i32 - 1) * 52;
                    let cy = 668 - b / 2;
                    self.boton(l, *ico, s, (cx, cy), self.riel && i == self.rf, self.riel && i == self.rf, ac)
                }
            }
            2 => {
                let (w, y0) = ([112, 128, 150][k], [548, 528, 506][k]);
                let (a, b) = self.area();
                let an = w * m as i32 + 24;
                let x0 = anclado(self.val(HOR), a, b, an);
                let r = (x0, y0, an, 672 - y0);
                elevado(l, r, 30);
                self.vidrio(l, r, 30);
                for (j, i) in (de..de + m).enumerate() {
                    let cx = x0 + 12 + w * j as i32 + w / 2;
                    if i == sel {
                        continue;
                    }
                    let q = w * 47 / 100;
                    self.app(l, quien(i), cx, y0 + 18 + q / 2, q);
                    centrado(l, F26, cx, 672 - 20, w - 8, self.corto(quien(i)), t.tinta);
                    if j + 1 < m && i + 1 != sel {
                        l.alfa = 60;
                        l.rect(cx + w / 2, y0 + 30, 1, 612 - y0, t.sub);
                        l.alfa = 255
                    }
                }
                for (x, hay) in [(x0 + 5, de > 0), (x0 + an - 10, de + m < n)] {
                    if hay {
                        l.redondo(x, (y0 + 672) / 2 - 8, 5, 16, 2, t.tinta, true)
                    }
                }
                if sel != usize::MAX {
                    let cx = x0 + 12 + w * (sel - de) as i32 + w / 2;
                    let (q, an) = (w * 70 / 100, w * 116 / 100);
                    let r = (cx - an / 2, y0 - 42, an, 702 - y0);
                    elevado(l, r, 30);
                    l.redondo(r.0, r.1, r.2, r.3, 30, ac, true);
                    self.app(l, quien(sel), cx, y0 - 22 + q / 2, q);
                    elegido(l, cx, 636, an - 14, self.corto(quien(sel)))
                }
            }
            _ => {
                let (r, g, _) = self.cuadro();
                let c = self.columnas();
                elevado(l, r, 36);
                self.vidrio(l, r, 36);
                let sitio = |j: usize| (r.0 + 14 + g * (j % c) as i32 + g / 2, r.1 + 14 + g * (j / c) as i32 + g / 2);
                for (j, i) in (de..n.min(de + m)).enumerate().filter(|x| x.1 != sel) {
                    let (cx, cy) = sitio(j);
                    self.app(l, quien(i), cx, cy - 15, g / 2);
                    centrado(l, F26, cx, cy + g / 4 + 16, g - 10, self.corto(quien(i)), t.tinta)
                }
                // más filas arriba o abajo
                for (y, hay) in [(r.1 + 6, de > 0), (r.1 + r.3 - 10, de + m < n)] {
                    if hay {
                        l.redondo(r.0 + r.2 / 2 - 14, y, 28, 5, 2, t.tinta, true)
                    }
                }
                if sel != usize::MAX {
                    let (cx, cy) = sitio(sel - de);
                    let (an, q) = (g * 106 / 100, g * 60 / 100);
                    let k = (cx - an / 2, cy - an / 2 - 5, an, an);
                    elevado(l, k, 30);
                    l.redondo(k.0, k.1, an, an, 30, ac, true);
                    self.app(l, quien(sel), cx, k.1 + 14 + q / 2, q);
                    elegido(l, cx, k.1 + an - 16, an - 14, self.corto(quien(sel)))
                }
            }
        }
    }
    /// Un botón de la barra; con el foco enseña su nombre por el lado libre.
    fn boton(&self, l: &mut Lienzo, ico: u8, n: &str, (cx, cy): (i32, i32), s: bool, letrero: bool, ac: u32) {
        let t = self.tono();
        if s {
            l.redondo(cx - 25, cy - 25, 50, 50, 25, ac, true)
        }
        l.icono_en(ico, cx - 16, cy - 16, 32, if s { SOBRE } else { t.tinta });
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
        if b == MUELLE && self.p == P::Inicio {
            return;
        }
        let (r, x, y, px, py) = match b {
            0 => ((24, 150, 60, 420), 54, 184, 0, 70),
            1 => ((1196, 150, 60, 420), 1226, 184, 0, 70),
            2 => ((52, 24, 384, 58), 89, 53, 62, 0),
            _ => ((448, 620, 384, 64), 485, 652, 62, 0),
        };
        self.vidrio(l, r, 29);
        let act = self.pila.get(1).map_or(self.p, |x| x.0);
        for (i, (n, ico, p)) in RIEL.iter().enumerate() {
            let s = if self.riel { i == self.rf } else { *p == act };
            let i = i as i32;
            self.boton(l, *ico, n, (x + px * i, y + py * i), s, s && self.riel, ac)
        }
    }
    /// Hora, fecha, clima, Wi-Fi y avisos del inicio.
    pub fn dib_arriba(&self, l: &mut Lienzo, d: &Vivo, ac: u32) {
        let s = self.est[EST];
        let (a, b) = self.area();
        let h = d.hora.unwrap_or((20, 45));
        let (rx, ry, e) = self.reloj_en(h);
        let an = medida(h, e).1;
        // la fecha y el clima siguen el borde del reloj
        let anc = self.val(HOR);
        let (x0, x1) = match (anc, s) {
            (0, 0) => (166 + self.dx(), b),
            (0, _) => (rx + 4, b),
            (1, _) => (rx + an / 2 - 600, rx + an / 2 + 600),
            _ => (a, rx + an - 4),
        };
        let pon = |l: &mut Lienzo, f: usize, y: i32, t: &str| {
            l.sombra(f, anclado(anc, x0, x1, ancho(f, t)), y, t, 0xffffff);
        };
        let y = if s == 0 { 292 } else { ry - base(e) + base(self.reloj).max(232) + 58 };
        if let Some((q, _)) = d.hora {
            dibuja(l, rx, ry, h, d.seg, e, ac);
            if s == 0 {
                pon(
                    l,
                    F40,
                    y,
                    if q < 5 || q >= 19 {
                        "Buenas noches"
                    } else if q < 12 {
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
        // Wi-Fi, y lo que ocupa
        let mut libre = b;
        if self.val(WIF) != 2 {
            let i = [ic::WIFI0, ic::WIFI2, ic::WIFI3, ic::WIFI4][barras(d.wifi)];
            l.icono(i, 0, b - 39, if s == 0 { 44 } else { 33 }, 0xffffff);
            libre = b - 39 - 22;
            let t = if d.wifi <= 0 { "Sin internet" } else if self.val(WIF) == 1 { &d.red } else { "" };
            if !t.is_empty() {
                let w = ancho(F26, t).min(300);
                l.sombra(F26, b - 53 - w, if s == 0 { 72 } else { 61 }, t, 0xffffff);
                libre = b - 53 - w - 26
            }
        }
        if let (Some(k), v @ 0..=3) = (&d.clima, self.val(CLI)) {
            let g = format!("{}°", k.ahora);
            let w = 52 + ancho(F40, &g) + 16 + ancho(F30, &k.ciudad);
            let (x, y) = match v {
                // en tarjetas va encima de la hora; en los demás, debajo de la fecha
                0 if s == 0 => (anclado(anc, x0 - 2, if anc == 2 { libre.min(x1) } else { x1 }, w), 57),
                0 => (anclado(anc, x0 - 2, x1, w), y + 56),
                1 => (a + 4, 62),
                2 => (640 - w / 2, 62),
                _ => (libre - w, 62),
            };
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
        let (x, y) = if self.est[EST] == 0 { (self.area().1 + 1 - an, 272) } else { (640 - an / 2, 92) };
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
                l.sombra(F40, b + 1 - ancho(F40, hora), 82, hora, 0xffffff);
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
            if self.est[EST] == 0 {
                l.redondo(x - 6, y - 6, w + 12, h + 12, 28, 0xffffff, true);
                l.redondo(x, y, w, h, 22, ac_de(self), true)
            } else {
                l.redondo(x - 6, y - 3, w + 12, h + 6, 24, ac_de(self), true)
            }
        } else if self.est[EST] == 0 {
            let t = self.tono();
            l.alfa = t.op;
            l.redondo(x, y, w, h, 22, t.caja, true);
            l.alfa = 255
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
