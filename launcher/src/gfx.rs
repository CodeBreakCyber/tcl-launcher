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
pub const L96: usize = 13;
pub const N96: usize = 14;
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
/// Punto (x, y) de una imagen cuadrada de lado `s` llevada a lado `t`: media de los cuatro vecinos.
#[inline(always)]
fn muestra(s: i32, t: i32, x: i32, y: i32, dame: impl Fn(usize) -> u32) -> u32 {
    if s == t {
        return dame((y * s + x) as usize);
    }
    let q = |p: i32| {
        let q = (((2 * p + 1) * s * 32 / t) - 32).clamp(0, (s - 1) * 64);
        (q >> 6, (q & 63) as u32)
    };
    let ((a, f), (b, g)) = (q(x), q(y));
    let (c, d) = ((a + 1).min(s - 1), (b + 1).min(s - 1));
    let en = |x: i32, y: i32| dame((y * s + x) as usize);
    ((en(a, b) * (64 - f) + en(c, b) * f) * (64 - g) + (en(a, d) * (64 - f) + en(c, d) * f) * g) >> 12
}
/// El fondo borroso, a 160x90: se calcula una vez por foto y con él se dibuja el vidrio. `n` es cuánto, de 1 a 3; 0 lo deja transparente.
pub fn borroso(f: &[u16], n: usize) -> Vec<u32> {
    let (veces, m) = [(0, 0), (1, 1), (3, 2), (4, 5)][n.min(3)];
    if n == 0 || f.len() < 1280 * 720 {
        return Vec::new();
    }
    let mut v: Vec<[u32; 3]> = Vec::with_capacity(160 * 90);
    for y in 0..90 {
        for x in 0..160 {
            let mut s = [0; 3];
            for k in 0..16 {
                let p = f[(y * 8 + k / 4 * 2) * 1280 + x * 8 + k % 4 * 2] as u32;
                s[0] += p >> 11 << 3;
                s[1] += (p >> 5 & 63) << 2;
                s[2] += (p & 31) << 3
            }
            v.push(s.map(|x| x / 16))
        }
    }
    // pasadas a lo ancho y a lo alto
    for _ in 0..veces {
        for (n, salto, lineas, linea) in [(160i32, 1i32, 90, 160), (90, 160, 160, 1)] {
            for l in 0..lineas {
                let o = (l * linea) as i32;
                let u: Vec<[u32; 3]> = (0..n).map(|i| v[(o + i * salto) as usize]).collect();
                for i in 0..n {
                    let mut s = [0; 3];
                    for k in -m..=m {
                        let p = u[(i + k).clamp(0, n - 1) as usize];
                        for c in 0..3 {
                            s[c] += p[c]
                        }
                    }
                    v[(o + i * salto) as usize] = s.map(|x| x / (2 * m as u32 + 1))
                }
            }
        }
    }
    v.iter().map(|p| p[0] << 16 | p[1] << 8 | p[2]).collect()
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
    /// Vidrio esmerilado: el fondo borroso `b` (160x90) teñido, en un rectángulo redondeado.
    pub fn esmerila(&mut self, b: &[u32], x: i32, y: i32, w: i32, h: i32, r: i32, c: u32, (o0, o1): (u32, u32)) {
        // sin fondo borroso el vidrio es transparente: se tiñe lo que haya detrás
        let claro = b.len() < 160 * 90;
        let r = r.min(h / 2).min(w / 2);
        let v = self.clip;
        let (a0, a1) = (x.max(v.0), (x + w).min(v.2));
        if a0 >= a1 {
            return;
        }
        // mezcla de 16 pasos, dos colores a la vez
        let entre = |a: u32, b: u32, f: u32| {
            ((a & 0xff00ff) * (16 - f) + (b & 0xff00ff) * f) >> 4 & 0xff00ff | ((a & 0xff00) * (16 - f) + (b & 0xff00) * f) >> 4 & 0xff00
        };
        let casilla = |p: i32, n: i32| {
            let q = (2 * p - 7).max(0);
            ((q >> 4).min(n - 1) as usize, (q & 15) as u32)
        };
        let mut fila = [0u32; 161];
        for j in y.max(v.1)..(y + h).min(v.3) {
            // más cuerpo abajo que arriba, o al revés: así no queda plano
            let op = (o0 * (y + h - j) as u32 + o1 * (j - y) as u32) / h as u32;
            let (q, f) = casilla(j, 90);
            if !claro {
                let (u, s) = (&b[q * 160..q * 160 + 160], (q + 1).min(89) * 160);
                for (i, d) in fila[..160].iter_mut().enumerate() {
                    *d = mezcla(entre(u[i], b[s + i], f), c, op)
                }
                fila[160] = fila[159]
            }
            let dy = if j - y < r { r - (j - y) } else { r - (y + h - 1 - j) };
            let o = (j * self.w) as usize;
            for i in a0..a1 {
                let (q, f) = casilla(i, 160);
                let dx = if i - x < r { r - (i - x) } else { r - (x + w - 1 - i) };
                let d = &mut self.b[o + i as usize];
                let k = if claro { mezcla(*d, c, op) } else { 0xff000000 | entre(fila[q], fila[q + 1], f) };
                if dx > 0 && dy > 0 {
                    let (p, q) = ((2 * dx - 1) as u32, (2 * dy - 1) as u32);
                    let a = ((r * 64 + 32 - raiz((p * p + q * q) * 1024) as i32) * 4).clamp(0, 255) as u32;
                    if a > 0 {
                        *d = mezcla(*d, k, a)
                    }
                } else {
                    *d = k
                }
            }
        }
    }
    /// Copia de un trozo.
    pub fn saca(&self, (x, y, x1, y1): (i32, i32, i32, i32)) -> Vec<u32> {
        let mut v = Vec::with_capacity(((x1 - x) * (y1 - y)) as usize);
        for j in y..y1 {
            let o = (j * self.w) as usize;
            v.extend_from_slice(&self.b[o + x as usize..o + x1 as usize])
        }
        v
    }
    /// Lo que se ha dibujado encima de `f`; 0 donde sigue igual.
    pub fn nuevo(&self, r: R, f: &[u32]) -> Vec<u32> {
        let mut v = self.saca(r);
        for (p, q) in v.iter_mut().zip(f) {
            *p = if *p == *q { 0 } else { *p | 0xff000000 }
        }
        v
    }
    /// Cambio de página: lo de antes `a` se apaga en su sitio mientras `b` llega corrida `d` sobre el fondo `f`, que no se mueve; `k` de 0 a 256.
    pub fn cruza(&mut self, (x, y, x1, y1): R, (f, a, b): (&[u32], &[u32], &[u32]), d: (i32, i32), k: u32) {
        let (w, h) = ((x1 - x) as usize, y1 - y);
        let n = 256 - k;
        let une = |p: u32, q: u32| {
            if p == q {
                return q;
            }
            0xff000000 | ((p & 0xff00ff) * n + (q & 0xff00ff) * k) >> 8 & 0xff00ff | ((p & 0xff00) * n + (q & 0xff00) * k) >> 8 & 0xff00
        };
        // columnas donde cae lo nuevo
        let (i, j) = ((-d.0).clamp(0, w as i32) as usize, (w as i32 - d.0).clamp(0, w as i32) as usize);
        for t in 0..h {
            let o = t as usize * w;
            let (f, a) = (&f[o..o + w], &a[o..o + w]);
            let s = ((y + t) * self.w + x) as usize;
            let sale = &mut self.b[s..s + w];
            let u = t + d.1;
            let (i, j) = if u < 0 || u >= h { (w, w) } else { (i, j) };
            for (p, (f, a)) in sale[..i].iter_mut().zip(f[..i].iter().zip(&a[..i])) {
                *p = une(*a, *f)
            }
            if i < j {
                let c = (u as usize * w + i).wrapping_add_signed(d.0 as isize);
                let b = &b[c..c + j - i];
                for ((p, b), (f, a)) in sale[i..j].iter_mut().zip(b).zip(f[i..j].iter().zip(&a[i..j])) {
                    *p = une(*a, if *b == 0 { *f } else { *b })
                }
            }
            for (p, (f, a)) in sale[j.max(i)..].iter_mut().zip(f[j.max(i)..].iter().zip(&a[j.max(i)..])) {
                *p = une(*a, *f)
            }
        }
    }
    /// Oscurece todo menos un rectángulo redondeado.
    pub fn atenua(&mut self, (x, y, x1, y1): (i32, i32, i32, i32), r: i32, a: u32) {
        let v = self.clip;
        for j in v.1..v.3 {
            let dy = (y + r - j).max(j - (y1 - 1 - r)).max(0);
            for i in v.0..v.2 {
                let dx = (x + r - i).max(i - (x1 - 1 - r)).max(0);
                let k = if dy > r || dx > r {
                    a
                } else if dx == 0 || dy == 0 {
                    0
                } else {
                    a * (raiz(((dx * dx + dy * dy) * 256) as u32) as i32 - r * 16 + 8).clamp(0, 16) as u32 / 16
                };
                if k > 0 {
                    self.px(i, j, 0x06060a, k)
                }
            }
        }
    }
    /// Sombra suave alrededor de un rectángulo redondeado, en una pasada. Cae 4 puntos más abajo
    /// y queda toda por fuera: a través de un vidrio transparente se vería como un borde negro.
    pub fn sombra_caja(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32) {
        const L: i32 = 20;
        let (v, y) = (self.clip, y + 4);
        for j in (y - L).max(v.1)..(y + h + L).min(v.3) {
            let dy = (y + r - j).max(j - (y + h - 1 - r)).max(0);
            // lo mismo desde la caja, que está 4 puntos más arriba
            let ey = (y - 4 + r - j).max(j - (y + h - 5 - r)).max(0);
            let mut i = (x - L).max(v.0);
            while i < (x + w + L).min(v.2) {
                let dx = (x + r - i).max(i - (x + w - 1 - r)).max(0);
                if dx == 0 && (dy < r || ey < r) {
                    // el centro: salta al otro borde
                    i = i.max(x + w - r);
                    continue;
                }
                let lejos = |dy: i32| {
                    if dx == 0 {
                        dy * 8
                    } else if dy == 0 {
                        dx * 8
                    } else {
                        raiz(((dx * dx + dy * dy) * 64) as u32) as i32
                    }
                };
                let d = lejos(dy) - r * 8;
                let fuera = if d > -48 && d < L * 8 { (lejos(ey) - r * 8 + 4).clamp(0, 8) as u32 } else { 0 };
                if fuera > 0 {
                    let k = (L * 8 - d.max(0)) as u32;
                    self.px(i, j, 0, k * k * 88 / (L * L * 64) as u32 * self.alfa / 255 * fuera / 8)
                }
                i += 1
            }
        }
    }
    /// Polígono convexo relleno, con los bordes suaves. Puntos en dieciseisavos.
    pub fn figura(&mut self, p: &[(i32, i32)], c: u32) {
        let (x0, x1) = (p.iter().map(|q| q.0).min().unwrap_or(0) >> 4, (p.iter().map(|q| q.0).max().unwrap_or(0) >> 4) + 1);
        let (y0, y1) = (p.iter().map(|q| q.1).min().unwrap_or(0) >> 4, (p.iter().map(|q| q.1).max().unwrap_or(0) >> 4) + 1);
        let v = self.clip;
        for y in y0.max(v.1)..y1.min(v.3) {
            for x in x0.max(v.0)..x1.min(v.2) {
                let mut n = 0;
                for s in 0..16 {
                    let (qx, qy) = (x * 16 + s % 4 * 4 + 2, y * 16 + s / 4 * 4 + 2);
                    n += (0..p.len()).all(|i| {
                        let (a, b) = (p[i], p[(i + 1) % p.len()]);
                        (b.0 - a.0) * (qy - a.1) - (b.1 - a.1) * (qx - a.0) >= 0
                    }) as u32
                }
                if n > 0 {
                    self.px(x, y, c, n * 255 / 16 * self.alfa / 255)
                }
            }
        }
    }
    /// Icono a cualquier tamaño.
    pub fn icono_en(&mut self, i: u8, x: i32, y: i32, t: i32, c: u32) {
        let n = crate::iconos::N;
        let (s, o) = if t <= 40 { (40, 0) } else if t <= 60 { (60, 1600 * n) } else { (84, 5200 * n) };
        let m = &ICONOS[o + i as usize * s * s..][..s * s];
        let v = self.clip;
        for j in y.max(v.1)..(y + t).min(v.3) {
            for k in x.max(v.0)..(x + t).min(v.2) {
                let a = muestra(s as i32, t, k - x, j - y, |q| m[q] as u32);
                if a > 0 {
                    self.px(k, j, c, a * self.alfa / 255)
                }
            }
        }
    }
    /// Imagen RGBA de 64x64 a cualquier tamaño. Con `quita`, lo que tenga ese color se vuelve transparente.
    pub fn imagen_en(&mut self, m: &[u8], x: i32, y: i32, t: i32, quita: Option<u32>) {
        if m.len() < 64 * 64 * 4 {
            return;
        }
        let v = self.clip;
        for j in y.max(v.1)..(y + t).min(v.3) {
            for i in x.max(v.0)..(x + t).min(v.2) {
                let c = [0, 1, 2, 3].map(|q| muestra(64, t, i - x, j - y, |p| m[p * 4 + q] as u32));
                let mut a = c[3];
                if let Some(f) = quita {
                    let d = c[0].abs_diff(f >> 16 & 255) + c[1].abs_diff(f >> 8 & 255) + c[2].abs_diff(f & 255);
                    a = a * (d * 4).saturating_sub(40).min(255) / 255
                }
                if a > 0 {
                    self.px(i, j, c[0] << 16 | c[1] << 8 | c[2], a * self.alfa / 255)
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
    /// La foto con un velo del color `c` encima, en una sola pasada.
    pub fn foto_velada(&mut self, f: &[u16], c: u32, a: u32) {
        let v = self.clip;
        if f.len() < (self.w * self.h) as usize {
            self.foto(f);
            self.alfa = a;
            self.rect(0, 0, self.w, self.h, c);
            self.alfa = 255;
            return;
        }
        let tono = |x: u32, s: u32| ((x * (255 - a) + (c >> s & 255) * a) / 255) << s;
        let r: [u32; 32] = core::array::from_fn(|i| 0xff000000 | tono((i << 3 | i >> 2) as u32, 16));
        let g: [u32; 64] = core::array::from_fn(|i| tono((i << 2 | i >> 4) as u32, 8));
        let z: [u32; 32] = core::array::from_fn(|i| tono((i << 3 | i >> 2) as u32, 0));
        for y in v.1..v.3 {
            let o = (y * self.w) as usize;
            let (i, j) = (o + v.0 as usize, o + v.2 as usize);
            for (p, &v) in self.b[i..j].iter_mut().zip(&f[i..j]) {
                *p = r[(v >> 11) as usize] | g[(v >> 5 & 63) as usize] | z[(v & 31) as usize]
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
