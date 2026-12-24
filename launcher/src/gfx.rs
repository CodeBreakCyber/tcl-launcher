//! Lienzo ARGB por software, sólo enteros. Todo respeta el recorte `clip`.
use alloc::vec::Vec;
static FUENTE: &[u8] = include_bytes!("../assets/fuente.bin");
static NETFLIX: &[u8] = include_bytes!("../assets/netflix.bin");
static MARCAS: &[u8] = include_bytes!("../assets/marcas.bin");
static ICONOS: &[u8] = include_bytes!("../assets/iconos.bin");
pub const F26: usize = 0;
pub const F30: usize = 1;
pub const F40: usize = 2;
pub const F64: usize = 3;
pub const F170: usize = 4;
pub const F128: usize = 5;
pub const F96: usize = 6;
pub const L170: usize = 7;
pub const L128: usize = 8;
pub const L64: usize = 9;
pub const N170: usize = 10;
pub const N128: usize = 11;
pub const N64: usize = 12;
fn u16a(o: usize) -> i32 {
    u16::from_le_bytes([FUENTE[o], FUENTE[o + 1]]) as i32
}
fn i16a(o: usize) -> i32 {
    i16::from_le_bytes([FUENTE[o], FUENTE[o + 1]]) as i32
}
fn u32a(o: usize) -> usize {
    u32::from_le_bytes([FUENTE[o], FUENTE[o + 1], FUENTE[o + 2], FUENTE[o + 3]]) as usize
}
struct Glifo {
    off: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    adv: i32,
}
fn glifo(f: usize, c: char) -> Glifo {
    let n = u32a(12 + f * 16);
    let base = u32a(16 + f * 16);
    let (mut a, mut b) = (0, n);
    let k = c as usize;
    while a < b {
        let m = (a + b) / 2;
        if u32a(base + m * 20) < k {
            a = m + 1
        } else {
            b = m
        }
    }
    if a >= n || u32a(base + a * 20) != k {
        if c == '?' || f >= F170 {
            a = 0
        } else {
            return glifo(f, '?');
        }
    }
    let o = base + a * 20;
    Glifo {
        off: u32a(4) + u32a(o + 4),
        x: i16a(o + 8),
        y: i16a(o + 10),
        w: u16a(o + 12),
        h: u16a(o + 14),
        adv: u16a(o + 16),
    }
}
/// Alto de una cifra.
pub fn alto(f: usize) -> i32 {
    -glifo(f, '1').y
}
pub fn ancho(f: usize, s: &str) -> i32 {
    s.chars().map(|c| glifo(f, c).adv).sum()
}
#[inline(always)]
pub fn mezcla(d: u32, s: u32, a: u32) -> u32 {
    let a = a + (a >> 7);
    let n = 256 - a;
    let rb = ((d & 0xff00ff) * n + (s & 0xff00ff) * a) >> 8 & 0xff00ff;
    let g = ((d & 0xff00) * n + (s & 0xff00) * a) >> 8 & 0xff00;
    0xff000000 | rb | g
}
pub type R = (i32, i32, i32, i32); // x0,y0,x1,y1
pub struct Lienzo {
    pub b: Vec<u32>,
    pub w: i32,
    pub h: i32,
    pub clip: R,
    pub alfa: u32,
}
fn raiz(n: u32) -> u32 {
    let (mut r, mut b, mut n) = (0u32, 1u32 << 30, n);
    while b > n {
        b >>= 2
    }
    while b != 0 {
        if n >= r + b {
            n -= r + b;
            r = (r >> 1) + b
        } else {
            r >>= 1
        }
        b >>= 2
    }
    r
}
impl Lienzo {
    pub fn new(w: i32, h: i32) -> Self {
        let mut b = Vec::new();
        b.resize((w * h) as usize, 0xff000000);
        Lienzo { b, w, h, clip: (0, 0, w, h), alfa: 255 }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (a, b, d, e) = (x.max(self.clip.0), y.max(self.clip.1), (x + w).min(self.clip.2), (y + h).min(self.clip.3));
        if a >= d {
            return;
        }
        for j in b..e {
            let o = (j * self.w) as usize;
            let f = &mut self.b[o + a as usize..o + d as usize];
            if self.alfa >= 255 {
                f.fill(0xff000000 | c)
            } else {
                for p in f {
                    *p = mezcla(*p, c, self.alfa)
                }
            }
        }
    }
    /// Deja transparente lo que hay dentro del recorte: se ve el video o el HDMI de detrás.
    pub fn borra(&mut self) {
        let (a, b, c, d) = self.clip;
        for y in b..d {
            let o = (y * self.w) as usize;
            self.b[o + a as usize..o + c as usize].fill(0)
        }
    }
    #[inline(always)]
    fn px(&mut self, x: i32, y: i32, c: u32, a: u32) {
        if x >= self.clip.0 && x < self.clip.2 && y >= self.clip.1 && y < self.clip.3 {
            let o = (y * self.w + x) as usize;
            self.b[o] = mezcla(self.b[o], c, a)
        }
    }
    /// Rectángulo redondeado; `iz` redondea también el lado izquierdo.
    pub fn redondo(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32, iz: bool) {
        let r = r.min(h / 2).min(w / 2);
        self.rect(x, y + r, w, h - 2 * r, c);
        self.rect(if iz { x + r } else { x }, y, if iz { w - 2 * r } else { w - r }, r, c);
        self.rect(if iz { x + r } else { x }, y + h - r, if iz { w - 2 * r } else { w - r }, r, c);
        for j in 0..r {
            for i in 0..r {
                let (dx, dy) = ((2 * (r - i) - 1) as u32, (2 * (r - j) - 1) as u32);
                let d = raiz((dx * dx + dy * dy) * 1024) as i32; // distancia*64
                let a = (((r * 64 + 32 - d) * 4).clamp(0, 255) as u32) * self.alfa / 255;
                if a == 0 {
                    continue;
                }
                if iz {
                    self.px(x + i, y + j, c, a);
                    self.px(x + i, y + h - 1 - j, c, a)
                }
                self.px(x + w - 1 - i, y + j, c, a);
                self.px(x + w - 1 - i, y + h - 1 - j, c, a);
            }
        }
    }
    fn masc(&mut self, m: &[u8], x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (cx0, cy0, cx1, cy1) = self.clip;
        let (x0, x1) = (x.max(cx0), (x + w).min(cx1));
        if x0 >= x1 {
            return;
        }
        for j in y.max(cy0)..(y + h).min(cy1) {
            let s = &m[((j - y) * w + x0 - x) as usize..((j - y) * w + x1 - x) as usize];
            let o = (j * self.w + x0) as usize;
            if self.alfa < 255 {
                let k = self.alfa;
                for (d, &a) in self.b[o..o + s.len()].iter_mut().zip(s) {
                    if a != 0 {
                        *d = mezcla(*d, c, a as u32 * k / 255)
                    }
                }
                continue;
            }
            for (d, &a) in self.b[o..o + s.len()].iter_mut().zip(s) {
                if a == 255 {
                    *d = 0xff000000 | c
                } else if a != 0 {
                    *d = mezcla(*d, c, a as u32)
                }
            }
        }
    }
    /// Imagen RGBA de `w` por `h`.
    pub fn imagen(&mut self, m: &[u8], x: i32, y: i32, w: i32, h: i32) {
        let v = self.clip;
        for j in y.max(v.1)..(y + h).min(v.3) {
            for i in x.max(v.0)..(x + w).min(v.2) {
                let o = (((j - y) * w + i - x) * 4) as usize;
                let Some(p) = m.get(o..o + 4) else { return };
                let c = (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32;
                let d = &mut self.b[(j * self.w + i) as usize];
                match p[3] as u32 * self.alfa / 255 {
                    0 => {}
                    255 => *d = 0xff000000 | c,
                    a => *d = mezcla(*d, c, a),
                }
            }
        }
    }
    /// Texto con línea base en `y`. Devuelve la x final.
    pub fn texto(&mut self, f: usize, x: i32, y: i32, s: &str, c: u32) -> i32 {
        let mut x = x;
        for ch in s.chars() {
            let g = glifo(f, ch);
            if g.w > 0 && x + g.x < self.clip.2 && x + g.x + g.w > self.clip.0 {
                self.masc(&FUENTE[g.off..g.off + (g.w * g.h) as usize], x + g.x, y + g.y, g.w, g.h, c)
            }
            x += g.adv
        }
        x
    }
    /// Texto que nunca pasa de `max`: acorta con puntos suspensivos.
    pub fn texto_en(&mut self, f: usize, x: i32, y: i32, max: i32, s: &str, c: u32) -> i32 {
        if ancho(f, s) <= max {
            return self.texto(f, x, y, s, c);
        }
        let mut w = ancho(f, "…");
        let mut n = 0;
        for (i, ch) in s.char_indices() {
            w += glifo(f, ch).adv;
            if w > max {
                break;
            }
            n = i + ch.len_utf8()
        }
        let x = self.texto(f, x, y, s[..n].trim_end(), c);
        self.texto(f, x, y, "…", c)
    }
    pub fn derecha(&mut self, f: usize, x: i32, y: i32, s: &str, c: u32) -> i32 {
        let x0 = x - ancho(f, s);
        self.texto(f, x0, y, s, c);
        x0
    }
    /// Párrafo ajustado; devuelve la siguiente línea base.
    pub fn parrafo(&mut self, f: usize, x: i32, y: i32, max: i32, alto: i32, s: &str, c: u32) -> i32 {
        let (mut y, mut l, mut w) = (y, 0usize, 0);
        let e = glifo(f, ' ').adv;
        let mut fin = 0usize;
        for p in s.split(' ') {
            let pw = ancho(f, p);
            let ini = p.as_ptr() as usize - s.as_ptr() as usize;
            if w > 0 && w + e + pw > max {
                self.texto(f, x, y, &s[l..fin], c);
                y += alto;
                l = ini;
                w = pw
            } else {
                w += pw + if w > 0 { e } else { 0 }
            }
            fin = ini + p.len();
        }
        self.texto_en(f, x, y, max, &s[l..fin], c);
        y + alto
    }
    /// Icono de tamaño 0:40 1:60 2:84
    pub fn netflix(&mut self, cx: i32, cy: i32, c: u32) {
        self.masc(NETFLIX, cx - 88, cy - 23, 176, 47, c)
    }
    /// Tarjeta de esquinas redondas con degradado vertical de `a` (arriba) a `b` (abajo).
    pub fn tarjeta(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, a: u32, b: u32) {
        let v = self.clip;
        for j in 0..h {
            if y + j < v.1 || y + j >= v.3 {
                continue;
            }
            let c = mezcla(a, b, (j * 255 / (h - 1)) as u32) & 0xffffff;
            let q = if j < r {
                r - j
            } else if j >= h - r {
                r - (h - 1 - j)
            } else {
                0
            };
            if q == 0 {
                self.rect(x, y + j, w, 1, c);
                continue;
            }
            self.rect(x + r, y + j, w - 2 * r, 1, c);
            for i in 0..r {
                let (dx, dy) = ((2 * (r - i) - 1) as u32, (2 * q - 1) as u32);
                let d = raiz((dx * dx + dy * dy) * 1024) as i32;
                let k = ((r * 64 + 32 - d) * 4).clamp(0, 255) as u32 * self.alfa / 255;
                if k == 0 {
                    continue;
                }
                self.px(x + i, y + j, c, k);
                self.px(x + w - 1 - i, y + j, c, k)
            }
        }
    }
    /// Trazo de puntas redondas, bordes suaves. Puntos y grosor en dieciseisavos de píxel.
    pub fn aguja(&mut self, a: (i32, i32), b: (i32, i32), g: i32, c: u32) {
        let r = g / 2;
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let n = raiz((vx * vx + vy * vy) as u32) as i32;
        let v = self.clip;
        let (x0, x1) = ((a.0.min(b.0) - r) / 16 - 1, (a.0.max(b.0) + r) / 16 + 1);
        let (y0, y1) = ((a.1.min(b.1) - r) / 16 - 1, (a.1.max(b.1) + r) / 16 + 1);
        for y in y0.max(v.1)..=y1.min(v.3 - 1) {
            for x in x0.max(v.0)..=x1.min(v.2 - 1) {
                let (px, py) = (x * 16 + 8 - a.0, y * 16 + 8 - a.1);
                let t = px * vx + py * vy;
                let d = if n > 0 && t > 0 && t < n * n {
                    ((px * vy - py * vx) / n).abs()
                } else {
                    let (qx, qy) = if t <= 0 { (px, py) } else { (x * 16 + 8 - b.0, y * 16 + 8 - b.1) };
                    raiz((qx * qx + qy * qy) as u32) as i32
                };
                let k = ((r + 8 - d) * 16).clamp(0, 255) as u32 * self.alfa / 255;
                if k > 0 {
                    self.px(x, y, c, k)
                }
            }
        }
    }
    /// Nota musical grande, centrada.
    pub fn marca_nota(&mut self, x: i32, y: i32, c: u32) {
        self.redondo(x - 62, y + 26, 50, 40, 20, c, true);
        self.redondo(x + 18, y + 12, 50, 40, 20, c, true);
        self.rect(x - 22, y - 52, 10, 100, c);
        self.rect(x + 58, y - 66, 10, 100, c);
        for j in 0..90 {
            self.rect(x - 22 + j, y - 56 - j * 14 / 90, 1, 26, c)
        }
    }
    /// Icono grande (112 px) de las tarjetas de apps.
    pub fn marca(&mut self, i: u8, x: i32, y: i32, c: u32) {
        let o = i as usize * 112 * 112;
        self.masc(&MARCAS[o..o + 112 * 112], x, y, 112, 112, c)
    }
    pub fn icono(&mut self, i: u8, t: usize, x: i32, y: i32, c: u32) {
        let n = crate::iconos::N;
        let l = [40usize, 60, 84];
        let mut o = 0;
        for k in 0..t {
            o += l[k] * l[k] * n
        }
        let s = l[t];
        let o = o + i as usize * s * s;
        self.masc(&ICONOS[o..o + s * s], x, y, s as i32, s as i32, c)
    }
    /// Foto de fondo en RGB565, del tamaño del lienzo, sólo dentro del recorte.
    pub fn foto(&mut self, f: &[u16]) {
        let (a, b, c, d) = self.clip;
        if f.len() < (self.w * self.h) as usize {
            let k = self.alfa;
            self.alfa = 255;
            self.rect(0, 0, self.w, self.h, 0x14121a);
            self.alfa = k;
            return;
        }
        for y in b..d {
            let o = (y * self.w) as usize;
            let (i, j) = (o + a as usize, o + c as usize);
            for (p, &v) in self.b[i..j].iter_mut().zip(&f[i..j]) {
                let v = v as u32;
                let (r, g, z) = (v >> 11, v >> 5 & 63, v & 31);
                *p = 0xff000000 | (r << 3 | r >> 2) << 16 | (g << 2 | g >> 4) << 8 | (z << 3 | z >> 2)
            }
        }
    }
    /// Texto sobre foto: con sombra corta para que se lea en cualquier fondo.
    pub fn sombra(&mut self, f: usize, x: i32, y: i32, s: &str, c: u32) -> i32 {
        let k = self.alfa;
        self.alfa = 120;
        self.texto(f, x, y + 3, s, 0);
        self.texto(f, x + 1, y + 2, s, 0);
        self.alfa = k;
        self.texto(f, x, y, s, c)
    }
}
