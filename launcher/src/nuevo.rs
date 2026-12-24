//! Asistente para añadir un canal propio: dirección, nombre, país y comprobación, con un teclado en pantalla.
use crate::{gfx::*, iconos as ic, ui::K};
use alloc::{format, string::String};

pub const PAIS: [&str; 24] = [
    "Ecuador",
    "Argentina",
    "Bolivia",
    "Brasil",
    "Chile",
    "Colombia",
    "Costa Rica",
    "Cuba",
    "El Salvador",
    "España",
    "Estados Unidos",
    "Guatemala",
    "Honduras",
    "México",
    "Nicaragua",
    "Panamá",
    "Paraguay",
    "Perú",
    "República Dominicana",
    "Uruguay",
    "Venezuela",
    "Deportes",
    "Películas y series",
    "Otros",
];
const LETRAS: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjkl-", "zxcvbnm._/"];
const SIGNOS: [&str; 2] = [":?=&%+~@,#", "áéíóúñ!&()"];
const ANCHAS: [[&str; 5]; 2] =
    [["Mayús", "http/https", ".m3u8", "Borrar", "Siguiente"], ["Mayús", "Espacio", "TV", "Borrar", "Siguiente"]];
const X: i32 = 140;
const Y: i32 = 262;
const AN: i32 = 100;
const AL: i32 = 70;
const CAMPO: R = (130, 150, 1150, 250);

pub struct Nuevo {
    /// 0 dirección, 1 nombre, 2 país, 3 comprobación.
    pub paso: u8,
    pub dir: String,
    pub nombre: String,
    pub pais: usize,
    /// De la comprobación: 0 en curso, 1 se recibe, 2 no.
    pub res: u8,
    mayus: bool,
    fila: usize,
    col: usize,
    op: usize,
}
/// Qué hace falta después de una tecla.
#[derive(PartialEq, Eq, Debug)]
pub enum Hace {
    Nada,
    Sale,
    Prueba,
    Guarda,
}
impl Nuevo {
    pub fn new() -> Self {
        Nuevo {
            paso: 0,
            dir: "https://".into(),
            nombre: String::new(),
            pais: 0,
            res: 0,
            mayus: false,
            fila: 1,
            col: 0,
            op: 0,
        }
    }
    fn letra(&self, f: usize, c: usize) -> char {
        let r = if f < 4 { LETRAS[f] } else { SIGNOS[self.paso as usize & 1] };
        let x = r.chars().nth(c).unwrap_or(' ');
        if self.mayus {
            x.to_uppercase().next().unwrap_or(x)
        } else {
            x
        }
    }
    fn va(&mut self, p: u8, s: &mut alloc::vec::Vec<R>) {
        self.paso = p;
        self.fila = 1;
        self.col = 0;
        self.op = 0;
        self.mayus = p == 1 && self.nombre.is_empty();
        s.clear();
        s.push((0, 0, 1280, 720))
    }
    fn listo(&self) -> bool {
        if self.paso == 0 {
            let r = self.dir.split_once("://").map_or("", |x| x.1);
            r.split(['/', ':']).next().map_or(false, |h| h.contains('.') && h.len() > 3)
        } else {
            !self.nombre.trim().is_empty()
        }
    }
    pub fn tecla(&mut self, k: K, s: &mut alloc::vec::Vec<R>) -> Hace {
        let k = if k == K::Largo { K::Ok } else { k };
        if k == K::Atras {
            if self.paso == 0 {
                return Hace::Sale;
            }
            self.va(if self.paso == 3 { 2 } else { self.paso - 1 }, s);
            return Hace::Nada;
        }
        match self.paso {
            2 => {
                let p = self.pais;
                self.pais = match k {
                    K::Arriba if p >= 3 => p - 3,
                    K::Abajo if p + 3 < PAIS.len() => p + 3,
                    K::Izq if p % 3 > 0 => p - 1,
                    K::Der if p % 3 < 2 && p + 1 < PAIS.len() => p + 1,
                    K::Ok => {
                        self.res = 0;
                        self.va(3, s);
                        return Hace::Prueba;
                    }
                    _ => p,
                };
                if p != self.pais {
                    s.push((130, 150, 1150, 700))
                }
            }
            3 => match (k, self.res) {
                (K::Ok, 1) => return Hace::Guarda,
                (K::Ok, 2) if self.op == 1 => return Hace::Guarda,
                (K::Ok, 2) => self.va(0, s),
                (K::Izq | K::Der | K::Arriba | K::Abajo, 2) => {
                    self.op ^= 1;
                    s.push((130, 380, 1150, 520))
                }
                _ => {}
            },
            _ => {
                let antes = (self.fila, self.col);
                match k {
                    K::Arriba => self.fila = (self.fila + 5) % 6,
                    K::Abajo => self.fila = (self.fila + 1) % 6,
                    K::Izq | K::Der => {
                        // en la fila de abajo cada tecla ocupa dos columnas
                        let d = if self.fila == 5 { 2 } else { 1 };
                        let c = if self.fila == 5 { self.col & !1 } else { self.col };
                        self.col = (c + if k == K::Der { d } else { 10 - d }) % 10
                    }
                    K::Ok if self.fila == 5 => return self.ancha(s),
                    K::Ok => {
                        let c = self.letra(self.fila, self.col);
                        let t = if self.paso == 0 { &mut self.dir } else { &mut self.nombre };
                        if t.len() < if self.paso == 0 { 400 } else { 40 } {
                            t.push(c)
                        }
                        // en un nombre solo va en mayúscula la primera
                        if self.paso == 1 && self.mayus {
                            self.mayus = false;
                            s.push((130, Y - 4, 1150, 700))
                        }
                        s.push(CAMPO)
                    }
                    _ => {}
                }
                if antes != (self.fila, self.col) {
                    for (f, c) in [antes, (self.fila, self.col)] {
                        let c = if f == 5 { c & !1 } else { c } as i32;
                        let w = if f == 5 { 2 * AN } else { AN };
                        let y = Y + f as i32 * AL;
                        s.push((X + c * AN, y, X + c * AN + w, y + AL))
                    }
                }
            }
        }
        Hace::Nada
    }
    fn ancha(&mut self, s: &mut alloc::vec::Vec<R>) -> Hace {
        let nom = self.paso == 1;
        match self.col / 2 {
            0 => {
                self.mayus = !self.mayus;
                s.push((130, Y - 4, 1150, 700))
            }
            1 if nom => self.nombre.push(' '),
            1 => {
                let r: String = self.dir.split_once("://").map_or(self.dir.as_str(), |x| x.1).into();
                self.dir = format!("{}{r}", if self.dir.starts_with("https") { "http://" } else { "https://" })
            }
            2 if nom => self.nombre.push_str("TV"),
            2 => self.dir.push_str(".m3u8"),
            3 if nom => {
                self.nombre.pop();
            }
            3 => {
                if !self.dir.ends_with("://") {
                    self.dir.pop();
                }
            }
            _ => {
                if self.listo() {
                    self.va(self.paso + 1, s);
                    return Hace::Nada;
                }
            }
        }
        s.push(CAMPO);
        Hace::Nada
    }
    pub fn dibuja(&self, l: &mut Lienzo, ac: u32, caja: u32, tinta: u32, sub: u32) {
        const SOBRE: u32 = 0x1c1206;
        l.sombra(F64, X, 86, "Añadir un canal", 0xffffff);
        let que = ["1 de 4: la dirección", "2 de 4: el nombre", "3 de 4: dónde guardarlo", "4 de 4: comprobar"];
        l.sombra(F30, X, 132, que[self.paso as usize & 3], 0xffffff);
        let tecla = |l: &mut Lienzo, x: i32, y: i32, w: i32, h: i32, s: bool| {
            l.alfa = if s { 255 } else { 225 };
            l.redondo(x, y, w, h, 16, if s { ac } else { caja }, true);
            l.alfa = 255
        };
        let medio = |l: &mut Lienzo, x: i32, y: i32, w: i32, t: &str, c: u32| {
            l.texto(F30, x + (w - ancho(F30, t)) / 2, y, t, c);
        };
        match self.paso {
            2 => {
                for (i, p) in PAIS.iter().enumerate() {
                    let (x, y) = (X + (i % 3) as i32 * 334, 160 + (i / 3) as i32 * 66);
                    let s = i == self.pais;
                    tecla(l, x, y, 324, 58, s);
                    medio(l, x, y + 39, 324, p, if s { SOBRE } else { tinta })
                }
            }
            3 => {
                tecla(l, X, 160, 1000, 190, false);
                l.icono(ic::TV, 2, X + 30, 212, ac);
                l.texto_en(F40, X + 140, 220, 830, &self.nombre, tinta);
                l.texto_en(F26, X + 140, 262, 830, &self.dir, sub);
                let r = [
                    "Comprobando si la TV lo recibe…",
                    "La TV lo recibe bien",
                    "No llegó video. Revisa la dirección o prueba más tarde",
                ];
                l.texto(F30, X + 140, 314, r[self.res as usize % 3], if self.res == 1 { ac } else { tinta });
                let b: &[&str] = match self.res {
                    1 => &["Guardar y ver"],
                    2 => &["Corregir", "Guardar igual"],
                    _ => &[],
                };
                for (i, t) in b.iter().enumerate() {
                    let x = X + i as i32 * 334;
                    let s = i == self.op;
                    tecla(l, x, 390, 324, 84, s);
                    medio(l, x, 443, 324, t, if s { SOBRE } else { tinta })
                }
            }
            _ => {
                tecla(l, X, 160, 1000, 80, false);
                let t = if self.paso == 0 { &self.dir } else { &self.nombre };
                // si no cabe se ve el final, que es lo que se está escribiendo
                let mut v = t.as_str();
                while ancho(F30, v) > 930 {
                    let mut c = v.chars();
                    c.next();
                    v = c.as_str()
                }
                let x = l.texto(F30, X + 28, 211, v, tinta);
                l.rect(x + 4, 182, 3, 38, ac);
                for f in 0..5usize {
                    for c in 0..10usize {
                        let (x, y) = (X + c as i32 * AN, Y + f as i32 * AL);
                        let s = (f, c) == (self.fila, self.col);
                        tecla(l, x + 4, y + 4, AN - 8, AL - 8, s);
                        let mut b = [0; 4];
                        medio(l, x, y + 46, AN, self.letra(f, c).encode_utf8(&mut b), if s { SOBRE } else { tinta })
                    }
                }
                for (i, t) in ANCHAS[self.paso as usize & 1].iter().enumerate() {
                    let (x, y) = (X + i as i32 * 2 * AN, Y + 5 * AL);
                    let s = self.fila == 5 && self.col / 2 == i;
                    tecla(l, x + 4, y + 4, 2 * AN - 8, AL - 8, s);
                    let apaga = i == 4 && !self.listo();
                    let on = i == 0 && self.mayus;
                    medio(
                        l,
                        x,
                        y + 46,
                        2 * AN,
                        t,
                        if s {
                            SOBRE
                        } else if apaga {
                            sub
                        } else if on {
                            ac
                        } else {
                            tinta
                        },
                    )
                }
            }
        }
    }
}
