//! Diseños de reloj. Cada uno se dibuja con la línea de abajo en `y`; los segundos ocupan siempre el mismo sitio, así se repinta solo ese trozo.
use crate::gfx::*;
use alloc::{format, string::String};
pub const DISENO: [&str; 12] = [
    "Clásico",
    "Dos tonos",
    "Fino",
    "Fichas",
    "Digital",
    "Agujas",
    "Neón",
    "Puntos",
    "Bloques",
    "Anillo",
    "Barra",
    "Palabras",
];
/// Lo que elige el usuario: diseño, tamaño (0 grande, 1 mediano, 2 pequeño), ¿sin segundos?, ¿12 horas?
pub type Est = [usize; 4];
const B: u32 = 0xffffff;
fn txt((h, m): (u32, u32), e: Est) -> String {
    if e[3] == 1 {
        format!("{}:{m:02}", (h + 11) % 12 + 1)
    } else {
        format!("{h:02}:{m:02}")
    }
}
/// Casilla de ancho fijo por cifra: que no baile al pasar los segundos.
fn casilla(f: usize) -> i32 {
    (b'0'..=b'9').map(|c| ancho(f, core::str::from_utf8(&[c]).unwrap_or("0"))).max().unwrap_or(0)
}
fn cifra(l: &mut Lienzo, f: usize, x: i32, w: i32, y: i32, n: u32, c: u32) {
    let t = format!("{n}");
    l.sombra(f, x + (w - ancho(f, &t)) / 2, y, &t, c);
}
fn fuentes(e: Est) -> (usize, usize) {
    match (e[0], e[1]) {
        (2, 0) => (L170, L64),
        (2, 2) => (L96, L64),
        (2, _) => (L128, L64),
        (6, 0) => (N170, N64),
        (6, 2) => (N96, N64),
        (6, _) => (N128, N64),
        (_, 0) => (F170, F64),
        (_, 2) => (F96, F40),
        _ => (F128, F64),
    }
}
// Fichas: ancho y alto de la ficha, letra, y lo mismo de los segundos
fn ficha(e: Est) -> (i32, i32, usize) {
    [(112, 156, F128), (88, 122, F96), (66, 92, F64)][e[1].min(2)]
}
const FS: (i32, i32) = (50, 68);
// Digital: ancho, alto y grueso de la cifra
fn digi(e: Est) -> (i32, i32, i32) {
    [(84, 150, 17), (64, 112, 13), (48, 84, 10)][e[1].min(2)]
}
const DS: (i32, i32, i32) = (36, 62, 8);
fn radio(e: Est) -> i32 {
    [84, 70, 58][e[1].min(2)]
}
// Puntos (5x7) y Bloques (3x5): lado de la casilla grande y de la de los segundos
fn malla(e: Est) -> (i32, i32, i32, i32) {
    if e[0] == 7 {
        (5, 7, [20, 15, 11][e[1].min(2)], 9)
    } else {
        (3, 5, [29, 22, 16][e[1].min(2)], 12)
    }
}
/// Cuánto baja el reloj en el inicio para no tocar el clima ni el saludo.
pub fn base(e: Est) -> i32 {
    match e[0] {
        0 | 1 | 2 | 6 => 224,
        5 | 9 => 244,
        11 => 214,
        _ => 232,
    }
}
/// Lo que mide cada reloj de alto desde su base, en sus tres tamaños.
const ALTOS: [[i32; 3]; 12] = [[112, 86, 64], [112, 86, 64], [121, 91, 69], [156, 122, 92], [150, 112, 84], [168, 140, 116], [112, 86, 64], [136, 101, 75], [141, 106, 76], [168, 140, 116], [140, 114, 92], [111, 74, 57]];
pub fn alto_de(e: Est) -> i32 {
    ALTOS[e[0].min(11)][e[1].min(2)]
}
const MAT: [[u8; 7]; 10] = [
    [14, 17, 19, 21, 25, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [31, 2, 4, 2, 1, 17, 14],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 30, 1, 1, 17, 14],
    [6, 8, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 2, 12],
];
const BLO: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 1, 1],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];
fn mosaico(l: &mut Lienzo, x: i32, y: i32, t: i32, e: Est, n: u32, c: u32) {
    let (a, b, _, _) = malla(e);
    let k = l.alfa;
    let g = if t > 14 { 4 } else { 2 };
    for j in 0..b {
        for i in 0..a {
            let f = if e[0] == 7 { MAT[n as usize % 10][j as usize] } else { BLO[n as usize % 10][j as usize] };
            let on = f >> (a - 1 - i) & 1 == 1;
            if !on && e[0] == 8 {
                continue;
            }
            l.alfa = if on { 255 } else { 30 };
            l.redondo(x + i * t, y - (b - j) * t + g, t - g, t - g, if e[0] == 7 { t } else { t / 5 }, c, true)
        }
    }
    l.alfa = k
}
const NUM: [&str; 30] = [
    "",
    "una",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "once",
    "doce",
    "trece",
    "catorce",
    "quince",
    "dieciséis",
    "diecisiete",
    "dieciocho",
    "diecinueve",
    "veinte",
    "veintiuno",
    "veintidós",
    "veintitrés",
    "veinticuatro",
    "veinticinco",
    "veintiséis",
    "veintisiete",
    "veintiocho",
    "veintinueve",
];
fn palabras((h, m): (u32, u32)) -> (String, String) {
    let k = (h + 11) % 12 + 1;
    (
        format!("{} {}", if k == 1 { "Es la" } else { "Son las" }, NUM[k as usize]),
        match m {
            0 => "en punto".into(),
            1 => "y uno".into(),
            15 => "y cuarto".into(),
            30 => "y media".into(),
            2..=29 => format!("y {}", NUM[m as usize]),
            _ => {
                let d = ["treinta", "cuarenta", "cincuenta"][(m as usize / 10 - 3).min(2)];
                match m % 10 {
                    0 => format!("y {d}"),
                    1 => format!("y {d} y uno"),
                    u => format!("y {d} y {}", NUM[u as usize]),
                }
            }
        },
    )
}
/// (ancho de la hora, ancho total con segundos)
pub fn medida(h: (u32, u32), e: Est) -> (i32, i32) {
    let t = txt(h, e);
    let n = t.len() as i32 - 1;
    let s = e[2] == 0;
    match e[0] {
        3 => {
            let w = ficha(e).0;
            let a = n * (w + 8) + 14;
            (a, if s { a + 6 + 2 * (FS.0 + 6) } else { a - 8 })
        }
        4 => {
            let (w, _, g) = digi(e);
            let a = n * (w + 16) + g + 16;
            (a, if s { a + 6 + 2 * (DS.0 + 9) } else { a - 16 })
        }
        7 | 8 => {
            let (c, _, t, u) = malla(e);
            let w = c * t + if e[0] == 7 { t } else { 16 };
            let a = n * w + t + if e[0] == 7 { t } else { 16 };
            (a, if s { a + 6 + 2 * (c * u + u) } else { a - t })
        }
        9 => {
            let a = 2 * radio(e);
            (a, a)
        }
        10 => {
            let a = ancho([F170, F128, F96][e[1].min(2)], &t);
            (a, a)
        }
        11 => {
            let (p, q) = palabras(h);
            let f = [F64, F40, F30][e[1].min(2)];
            let a = ancho(f, &p).max(ancho(f, &q));
            (a, a)
        }
        5 => {
            let a = 2 * radio(e) + 26 + ancho(F64, &t);
            (a, a)
        }
        _ => {
            let (f, q) = fuentes(e);
            let a = if e[0] == 1 { n * casilla(f) + 18 } else { ancho(f, &t) };
            (a, if s { a + 10 + ancho(q, ":") + 2 * casilla(q) } else { a })
        }
    }
}
/// Trozo que cambia cada segundo, o nada.
pub fn trozo(x: i32, y: i32, h: (u32, u32), e: Est) -> Option<R> {
    if e[2] == 1 || e[0] == 11 {
        return None;
    }
    let (a, b) = medida(h, e);
    Some(if e[0] == 10 {
        (x - 2, y - 14, x + b + 2, y + 4)
    } else if e[0] == 5 || e[0] == 9 {
        let r = radio(e);
        (x - 2, y - 2 * r - 2, x + 2 * r + 2, y + 2)
    } else {
        (x + a + 3, y - 78, x + b + 6, y + 14)
    })
}
/// Siete segmentos: arriba, dos a cada lado, medio y abajo.
const SEG: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
fn siete(l: &mut Lienzo, x: i32, y: i32, (w, h, g): (i32, i32, i32), n: u32, c: u32) {
    let k = l.alfa;
    let m = h / 2;
    for (i, s) in [
        (0, 0, w, g),
        (w - g, 0, g, m + g / 2),
        (w - g, m - g / 2, g, h - m + g / 2),
        (0, h - g, w, g),
        (0, m - g / 2, g, h - m + g / 2),
        (0, 0, g, m + g / 2),
        (0, m - g / 2, w, g),
    ]
    .iter()
    .enumerate()
    {
        let on = SEG[n as usize % 10] >> i & 1 == 1;
        let (sx, sy, sw, sh) = (x + s.0, y - h + s.1, s.2, s.3);
        l.alfa = if on { 255 } else { 26 };
        // hexágono con un respiro de 2 px entre segmentos
        if sw > sh {
            for j in 0..sh {
                let q = (2 * j + 1 - sh).abs() / 2 + g / 2 - g / 2 + 2 + if i == 6 { 1 } else { 0 };
                let r = q.max(2);
                l.rect(sx + r, sy + j, sw - 2 * r, 1, c)
            }
        } else {
            for j in 0..sw {
                let q = ((2 * j + 1 - sw).abs() / 2 + 2).max(2);
                l.rect(sx + j, sy + q, 1, sh - 2 * q, c)
            }
        }
    }
    l.alfa = k
}
/// Seno de 6° en 6° (por 1024) y dirección de una aguja; `p` en sesentavos de vuelta por 12.
const SEN: [i32; 16] = [0, 107, 213, 316, 416, 512, 602, 685, 761, 828, 887, 935, 974, 1002, 1018, 1024];
fn sen(p: i32) -> i32 {
    let p = p.rem_euclid(60);
    match p {
        0..=15 => SEN[p as usize],
        16..=30 => SEN[(30 - p) as usize],
        31..=45 => -SEN[(p - 30) as usize],
        _ => -SEN[(60 - p) as usize],
    }
}
fn punta(cx: i32, cy: i32, p12: i32, r: i32) -> (i32, i32) {
    let (a, q) = (p12.div_euclid(12), p12.rem_euclid(12));
    let i = |f: &dyn Fn(i32) -> i32| (f(a) * (12 - q) + f(a + 1) * q) / 12;
    let (s, c) = (i(&sen), i(&|k| sen(k + 15)));
    (cx * 16 + s * r / 64, cy * 16 - c * r / 64)
}
pub fn dibuja(l: &mut Lienzo, x: i32, y: i32, h: (u32, u32), s: u32, e: Est, ac: u32) {
    let t = txt(h, e);
    let (a, _) = medida(h, e);
    let ss = [s / 10, s % 10];
    let seg = e[2] == 0;
    match e[0] {
        3 => {
            let (w, al, f) = ficha(e);
            let mut q = x;
            let mut tarjeta = |l: &mut Lienzo, x: i32, w: i32, al: i32, r: i32| {
                let k = l.alfa;
                l.alfa = 170;
                l.tarjeta(x, y - al, w, al, r, 0x1c202c, 0x0a0c14);
                l.alfa = k
            };
            for c in t.chars() {
                if c == ':' {
                    q += 14;
                    continue;
                }
                tarjeta(l, q, w, al, 20);
                cifra(l, f, q, w, y - (al - alto(f)) / 2, c as u32 - 48, B);
                q += w + 8
            }
            if seg {
                let mut q = x + a + 6;
                for n in ss {
                    tarjeta(l, q, FS.0, FS.1, 14);
                    cifra(l, F40, q, FS.0, y - (FS.1 - alto(F40)) / 2, n, ac);
                    q += FS.0 + 6
                }
            }
        }
        4 => {
            let d = digi(e);
            let mut q = x;
            for c in t.chars() {
                if c == ':' {
                    for f in [3, 7] {
                        l.redondo(q, y - d.1 * f / 10 - d.2 / 2, d.2, d.2, 3, ac, true)
                    }
                    q += d.2 + 16;
                    continue;
                }
                siete(l, q, y, d, c as u32 - 48, ac);
                q += d.0 + 16
            }
            if seg {
                let mut q = x + a + 6;
                for n in ss {
                    siete(l, q, y, DS, n, ac);
                    q += DS.0 + 9
                }
            }
        }
        5 => {
            let r = radio(e);
            let (cx, cy) = (x + r, y - r);
            let k = l.alfa;
            l.alfa = 150;
            l.redondo(x, y - 2 * r, 2 * r, 2 * r, r, 0x12151f, true);
            l.alfa = k;
            for i in 0..12 {
                let (px, py) = punta(cx, cy, i * 60, r - 13);
                let g = if i % 3 == 0 { 7 } else { 4 };
                l.aguja((px, py), (px, py), g * 16, if i % 3 == 0 { B } else { 0xa8adba })
            }
            let (hh, m) = (h.0 as i32, h.1 as i32);
            l.aguja((cx * 16, cy * 16), punta(cx, cy, (hh % 12) * 60 + m, r * 50 / 100), 144, B);
            l.aguja((cx * 16, cy * 16), punta(cx, cy, m * 12, r * 74 / 100), 96, B);
            if seg {
                l.aguja(
                    punta(cx, cy, s as i32 * 12 + 360, r * 16 / 100),
                    punta(cx, cy, s as i32 * 12, r * 80 / 100),
                    48,
                    ac,
                )
            }
            l.redondo(cx - 8, cy - 8, 16, 16, 8, ac, true);
            l.sombra(F64, x + 2 * r + 26, cy + alto(F64) / 2, &t, B);
        }
        7 | 8 => {
            let (c, b, t, u) = malla(e);
            let paso = c * t + if e[0] == 7 { t } else { 16 };
            let mut q = x;
            let mut col = B;
            for k in txt(h, e).chars() {
                if k == ':' {
                    for f in [2, b - 2] {
                        let g = if t > 14 { 4 } else { 2 };
                        l.redondo(
                            q,
                            y - f * t - if e[0] == 7 { 0 } else { t / 2 } + g,
                            t - g,
                            t - g,
                            if e[0] == 7 { t } else { t / 5 },
                            ac,
                            true,
                        )
                    }
                    q += t + if e[0] == 7 { t } else { 16 };
                    if e[0] == 8 {
                        col = ac
                    }
                    continue;
                }
                mosaico(l, q, y, t, e, k as u32 - 48, col);
                q += paso
            }
            if seg {
                let mut q = x + a + 6;
                for n in ss {
                    mosaico(l, q, y, u, e, n, ac);
                    q += c * u + u
                }
            }
        }
        9 => {
            let r = radio(e);
            let (cx, cy) = (x + r, y - r);
            let k = l.alfa;
            l.alfa = 150;
            l.redondo(x, y - 2 * r, 2 * r, 2 * r, r, 0x12151f, true);
            for i in 0..60 {
                if !seg && i % 5 != 0 {
                    continue;
                }
                let p = punta(cx, cy, i * 12, r - 9);
                let on = seg && i <= s as i32;
                l.alfa = if on { 255 } else { 70 };
                l.aguja(p, p, if i % 5 == 0 { 100 } else { 64 }, if on { ac } else { B })
            }
            l.alfa = k;
            let (p, q) = t.split_once(':').unwrap_or(("", ""));
            let f = [F64, F40, F30][e[1].min(2)];
            let z = alto(f);
            l.sombra(f, cx - ancho(f, p) / 2, cy - 7, p, B);
            l.sombra(f, cx - ancho(f, q) / 2, cy + 7 + z, q, ac);
        }
        10 => {
            let f = [F170, F128, F96][e[1].min(2)];
            let (w, _) = medida(h, e);
            l.sombra(f, x, y - 28, &t, B);
            if seg {
                let k = l.alfa;
                l.alfa = 70;
                l.redondo(x, y - 10, w, 10, 5, B, true);
                l.alfa = k;
                l.redondo(x, y - 10, (w * (s as i32 + 1) / 60).max(10), 10, 5, ac, true)
            }
        }
        11 => {
            let (p, q) = palabras(h);
            let (f, z) = [(F64, 68), (F40, 46), (F30, 36)][e[1].min(2)];
            l.sombra(f, x, y - z, &p, B);
            l.sombra(f, x, y, &q, ac);
        }
        _ => {
            let (f, g) = fuentes(e);
            if e[0] == 1 {
                let w = casilla(f);
                let mut q = x;
                let mut c = B;
                for k in t.chars() {
                    if k == ':' {
                        q += 18;
                        c = ac;
                        continue;
                    }
                    cifra(l, f, q, w, y, k as u32 - 48, c);
                    q += w
                }
            } else {
                l.sombra(f, x, y, &t, if e[0] == 6 { ac } else { B });
            }
            if seg {
                let c = if e[0] == 1 || e[0] == 6 { ac } else { B };
                let mut q = x + a + 10;
                l.sombra(g, q, y - 3, ":", c);
                q += ancho(g, ":");
                let w = casilla(g);
                for n in ss {
                    cifra(l, g, q, w, y, n, c);
                    q += w
                }
            }
        }
    }
}
