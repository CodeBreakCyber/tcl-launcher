//! Canal en directo (HLS): elige la calidad que la TV mueve bien y va entregando los trozos en orden.
use crate::conexion::{completa, Da, Red};
use aes::cipher::{BlockDecryptMut, KeyIvInit};
use alloc::{string::String, vec::Vec};

fn dato<'a>(l: &'a str, k: &str) -> Option<&'a str> {
    let mut r = l.split_once(':')?.1;
    while !r.is_empty() {
        let (n, v) = r.split_once('=')?;
        let (v, sigue) = if let Some(q) = v.strip_prefix('"') {
            let (a, b) = q.split_once('"')?;
            (a, b.strip_prefix(',').unwrap_or(b))
        } else {
            v.split_once(',').unwrap_or((v, ""))
        };
        if n.trim() == k {
            return Some(v);
        }
        r = sigue
    }
    None
}
/// Lo más pesado que se pide, en kilobits por segundo.
const TOPE: i64 = 6500;
/// La mejor calidad para esta TV.
fn elige(t: &str) -> Option<&str> {
    let (mut mejor, mut nota) = (None, i64::MIN);
    let mut l = t.lines();
    while let Some(x) = l.next() {
        if !x.starts_with("#EXT-X-STREAM-INF") {
            continue;
        }
        let u = l.by_ref().find(|y| !y.trim().is_empty() && !y.starts_with('#'))?;
        let peso: i64 = dato(x, "BANDWIDTH").and_then(|b| b.parse().ok()).unwrap_or(0) / 1000;
        let alto: i64 = dato(x, "RESOLUTION").and_then(|r| r.split_once('x')?.1.parse().ok()).unwrap_or(0);
        // el panel es de 720 líneas: eso es lo mejor; 1080 sirve si no pesa demasiado, y antes que 576.
        // sin tamaño, el peso dice la calidad; lo que solo trae sonido queda el último
        let n = match alto {
            _ if peso > TOPE => -peso,
            0 if dato(x, "CODECS").map_or(false, |c| c.starts_with("mp4a") && !c.contains(',')) => 0,
            0 => 10_000_000 + peso,
            721.. => 70_000_000 - alto * 1000 + peso,
            _ => alto * 100_000 + peso,
        };
        if n > nota {
            (mejor, nota) = (Some(u.trim()), n)
        }
    }
    mejor
}
fn dieciseis(t: &str) -> Option<[u8; 16]> {
    let t = t.trim_start_matches("0x").trim_start_matches("0X");
    let mut r = [0; 16];
    for (i, b) in r.iter_mut().enumerate() {
        *b = u8::from_str_radix(t.get(i * 2..i * 2 + 2)?, 16).ok()?
    }
    Some(r)
}
pub struct Canal {
    red: Red,
    lista: String,
    texto: Option<String>,
    sigue: Option<u64>,
    clave: Option<(String, [u8; 16])>,
    /// La dirección da el video seguido, sin lista: así emiten muchos aparatos por su IP.
    seguido: bool,
    /// Segundos que conviene esperar si aún no hay nada nuevo.
    pub espera: u32,
}
/// Qué pasó al pedir el siguiente trozo.
pub enum Trozo {
    /// Se entregó entero.
    Dado,
    Nada,
    Fin,
    Error(&'static str),
}
impl Canal {
    pub fn abre(u: &str) -> Result<Canal, &'static str> {
        let mut red = Red::nueva().ok_or("no arranca la conexión")?;
        let mut u = String::from(u);
        for _ in 0..3 {
            let (mut d, mut ts) = (Vec::new(), false);
            let v = red.baja_en(&u, &mut |x| {
                ts |= d.is_empty() && x.first() == Some(&0x47);
                d.extend_from_slice(x);
                (!ts && d.len() < 2 << 20).then_some(())
            });
            if ts {
                return Ok(Canal { red, lista: u, texto: None, sigue: None, clave: None, seguido: true, espera: 1 });
            }
            let v = v.ok_or("el servidor no responde")?;
            let t = String::from_utf8_lossy(&d).into_owned();
            if !t.trim_start_matches('\u{feff}').starts_with("#EXTM3U") {
                return Err("eso no es un canal");
            }
            if let Some(x) = elige(&t) {
                u = completa(&v, x);
                continue;
            }
            if t.contains("#EXT-X-MAP") {
                return Err("formato que la TV no entiende");
            }
            return Ok(Canal { red, lista: v, texto: Some(t), sigue: None, clave: None, seguido: false, espera: 2 });
        }
        Err("lista sin fin")
    }
    /// Entrega el siguiente trozo a `da`, poco a poco: nunca hay un trozo entero en la memoria.
    pub fn trozo(&mut self, da: &mut Da) -> Trozo {
        if self.seguido {
            let u = self.lista.clone();
            // no acaba nunca: si vuelve es que se cortó
            let _ = self.red.baja_en(&u, da);
            return Trozo::Error("se cortó el video");
        }
        let t = match self.texto.take() {
            Some(t) => t,
            None => match self.red.baja(&self.lista) {
                Some((_, d)) => String::from_utf8_lossy(&d).into_owned(),
                None => return Trozo::Error("se perdió la lista"),
            },
        };
        let (mut n, mut clave, mut fin) = (0u64, None, false);
        let mut v: Vec<(u64, &str, Option<&str>)> = Vec::new();
        for l in t.lines().map(|l| l.trim()) {
            if let Some(x) = l.strip_prefix("#EXT-X-MEDIA-SEQUENCE:") {
                n = x.trim().parse().unwrap_or(0)
            } else if let Some(x) = l.strip_prefix("#EXT-X-TARGETDURATION:") {
                self.espera = (x.trim().parse::<u32>().unwrap_or(4) / 2).clamp(1, 6)
            } else if l.starts_with("#EXT-X-KEY") {
                clave = (dato(l, "METHOD") != Some("NONE")).then_some(l)
            } else if l == "#EXT-X-ENDLIST" {
                fin = true
            } else if !l.is_empty() && !l.starts_with('#') {
                v.push((n, l, clave));
                n += 1
            }
        }
        let Some(ultimo) = v.last().map(|x| x.0) else { return Trozo::Nada };
        // se empieza tres trozos por detrás del directo; si se quedó atrás o el servidor reinició la cuenta, igual
        let debe = match self.sigue {
            Some(s) if s >= v[0].0 && s <= ultimo + 1 => s,
            _ if fin => v[0].0,
            _ => ultimo.saturating_sub(2).max(v[0].0),
        };
        let Some(&(n, u, clave)) = v.iter().find(|x| x.0 >= debe) else {
            return if fin { Trozo::Fin } else { Trozo::Nada };
        };
        let queda = n < ultimo;
        let base = self.lista.clone();
        self.sigue = Some(n + 1);
        let u = completa(&base, u);
        let bien = if let Some(k) = clave {
            if dato(k, "METHOD") != Some("AES-128") {
                return Trozo::Error("canal con protección");
            }
            let Some(ku) = dato(k, "URI").map(|x| completa(&base, x)) else { return Trozo::Error("sin clave") };
            if self.clave.as_ref().map(|x| &x.0) != Some(&ku) {
                let c = self.red.baja(&ku).and_then(|x| <[u8; 16]>::try_from(x.1.as_slice()).ok());
                let Some(c) = c else { return Trozo::Error("sin clave") };
                self.clave = Some((ku, c))
            }
            let mut iv = [0u8; 16];
            iv[8..].copy_from_slice(&n.to_be_bytes());
            let iv = dato(k, "IV").and_then(dieciseis).unwrap_or(iv);
            let c = self.clave.as_ref().unwrap().1;
            let mut x = cbc::Decryptor::<aes::Aes128>::new(&c.into(), &iv.into());
            // el último bloque se guarda: lleva el relleno, que no es video
            let mut r: Vec<u8> = Vec::new();
            let bajo = self.red.baja_en(&u, &mut |d| {
                r.extend_from_slice(d);
                let n = r.len().saturating_sub(1) / 16 * 16;
                for b in r[..n].chunks_exact_mut(16) {
                    x.decrypt_block_mut(b.into())
                }
                if n > 0 {
                    da(&r[..n])?;
                    r.drain(..n);
                }
                Some(())
            });
            bajo.is_some() && r.len() == 16 && {
                x.decrypt_block_mut((&mut r[..]).into());
                let q = r[15] as usize;
                (1..=16).contains(&q) && da(&r[..16 - q]).is_some()
            }
        } else {
            self.red.baja_en(&u, da).is_some()
        };
        if !bien {
            return Trozo::Error("se perdió un trozo");
        }
        // la misma lista sirve para el trozo siguiente
        if queda {
            self.texto = Some(t)
        }
        Trozo::Dado
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn direcciones() {
        let b = "https://a.b:81/x/y/z.m3u8?k=1/2";
        assert_eq!(completa(b, "s.ts?q=a/b"), "https://a.b:81/x/y/s.ts?q=a/b");
        assert_eq!(completa(b, "../s.ts"), "https://a.b:81/x/s.ts");
        assert_eq!(completa(b, "/s.ts"), "https://a.b:81/s.ts");
        assert_eq!(completa(b, "//c/s.ts"), "https://c/s.ts");
        assert_eq!(completa("http://a.b", "s.ts"), "http://a.b/s.ts");
    }
    #[test]
    fn calidad() {
        let t = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=9,RESOLUTION=1920x1080,CODECS=\"a,b\"\na\n#EXT-X-STREAM-INF:CODECS=\"a,b\",RESOLUTION=1280x720\nb\n#EXT-X-STREAM-INF:RESOLUTION=640x360\nc\n";
        assert_eq!(elige(t), Some("b"));
        // Pluto TV no dice el tamaño: antes se cogía la peor
        let t = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1042180,CODECS=\"avc1.64001F,mp4a.40.2\"\na\n#EXT-X-STREAM-INF:BANDWIDTH=3321280\nb\n#EXT-X-STREAM-INF:BANDWIDTH=9000000\nc\n#EXT-X-STREAM-INF:BANDWIDTH=2294080\nd\n";
        assert_eq!(elige(t), Some("b"));
        let t = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=5000000,RESOLUTION=1920x1080\na\n#EXT-X-STREAM-INF:BANDWIDTH=900000,RESOLUTION=854x480\nb\n";
        assert_eq!(elige(t), Some("a"));
    }
    /// Con red: `CANALES=lista.txt cargo test --release -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn de_verdad() {
        let l = std::fs::read_to_string(std::env::var("CANALES").unwrap()).unwrap();
        let h: Vec<_> = l
            .lines()
            .map(String::from)
            .map(|u| {
                std::thread::spawn(move || {
                    let r = Canal::abre(&u).and_then(|mut c| {
                        let mut n = 0;
                        for _ in 0..2 {
                            let mut d = Vec::new();
                            match c.trozo(&mut |x| {
                                d.extend_from_slice(x);
                                Some(())
                            }) {
                                // cada paquete de 188 empieza por 0x47: si algo se descolocó, se nota
                                Trozo::Dado if d.len() % 188 == 0 && d.chunks(188).all(|p| p[0] == 0x47) => {
                                    n += d.len()
                                }
                                Trozo::Dado => return Err("no es TS"),
                                Trozo::Error(e) => return Err(e),
                                _ => {}
                            }
                        }
                        Ok(n)
                    });
                    std::println!("{r:?}\t{u}")
                })
            })
            .collect();
        for x in h {
            x.join().unwrap()
        }
    }
}
