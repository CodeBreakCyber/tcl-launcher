//! Lo justo de los formatos binarios de Android: el manifiesto y la tabla de recursos de una app.
fn n16(b: &[u8], o: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?) as usize)
}
fn n32(b: &[u8], o: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?) as usize)
}
/// Lista de textos que empieza en `o`.
#[derive(Clone, Copy)]
struct Textos<'a>(&'a [u8]);
impl<'a> Textos<'a> {
    fn dame(&self, i: usize) -> Option<String> {
        let b = self.0;
        if i >= n32(b, 8)? {
            return None;
        }
        let mut o = n32(b, 20)? + n32(b, n16(b, 2)? + 4 * i)?;
        if n32(b, 16)? & 256 != 0 {
            // UTF-8: largo en letras y largo en bytes, de uno o dos bytes cada uno
            o += if *b.get(o)? & 128 != 0 { 2 } else { 1 };
            let mut n = *b.get(o)? as usize;
            o += 1;
            if n & 128 != 0 {
                n = (n & 127) << 8 | *b.get(o)? as usize;
                o += 1
            }
            Some(String::from_utf8_lossy(b.get(o..o + n)?).into_owned())
        } else {
            let mut n = n16(b, o)?;
            o += 2;
            if n & 0x8000 != 0 {
                n = (n & 0x7fff) << 16 | n16(b, o)?;
                o += 2
            }
            let v: Vec<u16> = b.get(o..o + 2 * n)?.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            Some(String::from_utf16_lossy(&v))
        }
    }
}
/// Un valor: un texto ya resuelto o la referencia a un recurso.
#[derive(Clone, Debug)]
pub enum Valor {
    Texto(String),
    Recurso(usize),
}
#[derive(Default, Debug)]
pub struct Manifiesto {
    pub nombre: Option<Valor>,
    pub icono: Option<Valor>,
    /// La pantalla con que se abre, y si es la propia para televisores.
    pub abre: Option<(String, bool)>,
}
const NOMBRE: usize = 0x01010001;
const ICONO: usize = 0x01010002;
const CLASE: usize = 0x01010003;
const ACTIVA: usize = 0x0101000e;
pub fn manifiesto(b: &[u8]) -> Option<Manifiesto> {
    let mut m = Manifiesto::default();
    let mut o = n16(b, 2)?;
    let (mut textos, mut ids) = (None, Vec::new());
    // actividad abierta: clase, nombre, icono; y qué dice su filtro
    let mut act: Option<(String, Option<Valor>, Option<Valor>)> = None;
    let (mut principal, mut lanza, mut tele) = (false, false, false);
    while let (Some(t), Some(largo)) = (n16(b, o), n32(b, o + 4)) {
        if largo < 8 {
            break;
        }
        let c = b.get(o..o + largo)?;
        match t {
            1 => textos = Some(Textos(c)),
            0x180 => ids = c[8..].chunks_exact(4).filter_map(|x| n32(x, 0)).collect(),
            0x102 => {
                let tx = textos?;
                let que = tx.dame(n32(c, 20)?).unwrap_or_default();
                let (ini, paso, cuantos) = (16 + n16(c, 24)?, n16(c, 26)?, n16(c, 28)?);
                let mut v: Vec<(usize, Valor)> = Vec::new();
                for i in 0..cuantos {
                    let a = ini + i * paso;
                    let id = ids.get(n32(c, a + 4)?).copied().unwrap_or(0);
                    let x = n32(c, a + 16)?;
                    match *c.get(a + 15)? {
                        3 => v.push((id, Valor::Texto(tx.dame(x)?))),
                        1 => v.push((id, Valor::Recurso(x))),
                        // booleano: solo importa «no activa»
                        18 if id == ACTIVA && x == 0 => v.push((id, Valor::Recurso(0))),
                        _ => {}
                    }
                }
                let mira = |k| v.iter().find(|x| x.0 == k).map(|x| x.1.clone());
                let clase = || match mira(CLASE) {
                    Some(Valor::Texto(t)) => t,
                    _ => String::new(),
                };
                match que.as_str() {
                    "application" => (m.nombre, m.icono) = (mira(NOMBRE), mira(ICONO)),
                    "activity" | "activity-alias" => {
                        act = mira(ACTIVA).is_none().then(|| (clase(), mira(NOMBRE), mira(ICONO)))
                    }
                    "intent-filter" => (principal, lanza, tele) = (false, false, false),
                    "action" => principal |= clase() == "android.intent.action.MAIN",
                    "category" => {
                        let k = clase();
                        lanza |= k == "android.intent.category.LAUNCHER";
                        tele |= k == "android.intent.category.LEANBACK_LAUNCHER"
                    }
                    _ => {}
                }
            }
            0x103 => {
                let que = textos?.dame(n32(c, 20)?).unwrap_or_default();
                if que == "intent-filter" && principal && (lanza || tele) {
                    if let Some((k, n, i)) = &act {
                        // la primera sirve; la de televisores gana
                        if m.abre.as_ref().map_or(true, |a| tele && !a.1) {
                            m.abre = Some((k.clone(), tele));
                            m.nombre = m.nombre.take().or(n.clone());
                            m.icono = m.icono.take().or(i.clone())
                        }
                    }
                } else if que.starts_with("activity") {
                    act = None
                }
            }
            _ => {}
        }
        o += largo
    }
    Some(m)
}
/// Todas las versiones de un recurso: (idioma, densidad, versión de Android que pide, valor).
fn versiones(b: &[u8], id: usize) -> Vec<([u8; 2], usize, usize, Valor)> {
    let mut v = Vec::new();
    let _ = (|| -> Option<()> {
        let mut o = n16(b, 2)?;
        let mut textos = None;
        while let (Some(t), Some(largo)) = (n16(b, o), n32(b, o + 4)) {
            if largo < 8 {
                break;
            }
            let c = b.get(o..o + largo)?;
            if t == 1 {
                textos = Some(Textos(c))
            } else if t == 0x200 && n32(c, 8)? == id >> 24 {
                let mut p = n16(c, 2)?;
                while let (Some(t), Some(largo)) = (n16(c, p), n32(c, p + 4)) {
                    if largo < 8 {
                        break;
                    }
                    let e = c.get(p..p + largo)?;
                    if t == 0x201 && e[8] as usize == id >> 16 & 255 {
                        if let Some(x) = entrada(e, id & 0xffff, textos?) {
                            v.push(x)
                        }
                    }
                    p += largo
                }
            }
            o += largo
        }
        Some(())
    })();
    v
}
fn entrada(e: &[u8], i: usize, textos: Textos) -> Option<([u8; 2], usize, usize, Valor)> {
    let (cab, modo, cuantas, datos) = (n16(e, 2)?, e[9], n32(e, 12)?, n32(e, 16)?);
    let o = if modo & 1 != 0 {
        // dispersa: pares de número y sitio
        (0..cuantas).find(|k| n16(e, cab + 4 * k) == Some(i)).and_then(|k| n16(e, cab + 4 * k + 2))? * 4
    } else if i >= cuantas {
        return None;
    } else if modo & 2 != 0 {
        let x = n16(e, cab + 2 * i)?;
        if x == 0xffff {
            return None;
        }
        x * 4
    } else {
        let x = n32(e, cab + 4 * i)?;
        if x == 0xffff_ffff {
            return None;
        }
        x
    } + datos;
    let marcas = n16(e, o + 2)?;
    let (tipo, x) = if marcas & 8 != 0 {
        (marcas >> 8, n32(e, o + 4)?)
    } else if marcas & 1 != 0 {
        return None;
    } else {
        let q = o + n16(e, o)?;
        (*e.get(q + 3)? as usize, n32(e, q + 4)?)
    };
    let valor = match tipo {
        3 => Valor::Texto(textos.dame(x)?),
        1 => Valor::Recurso(x),
        _ => return None,
    };
    let q = 20;
    Some(([*e.get(q + 8)?, *e.get(q + 9)?], n16(e, q + 14)?, if n32(e, q)? >= 28 { n16(e, q + 24)? } else { 0 }, valor))
}
/// El texto de un recurso, en español si lo hay.
pub fn texto(b: &[u8], v: &Valor, hondo: u8) -> Option<String> {
    match v {
        Valor::Texto(t) => Some(t.clone()),
        Valor::Recurso(_) if hondo > 5 => None,
        Valor::Recurso(id) => {
            let v = versiones(b, *id);
            let x = v.iter().find(|x| &x.0 == b"es").or_else(|| v.iter().find(|x| x.0 == [0, 0])).or(v.first())?;
            texto(b, &x.3, hondo + 1)
        }
    }
}
/// Los dibujos de un recurso, del mejor al peor para una TV.
pub fn dibujos(b: &[u8], v: &Valor, hondo: u8) -> Vec<String> {
    match v {
        Valor::Texto(t) => vec![t.clone()],
        Valor::Recurso(_) if hondo > 5 => Vec::new(),
        Valor::Recurso(id) => {
            let mut v = versiones(b, *id);
            // 0xfffe y 0xffff son «cualquiera» y «ninguna»: casi siempre dibujos que no son una imagen
            v.sort_by_key(|x| core::cmp::Reverse(if x.1 > 1000 { 0 } else { x.1 }));
            v.iter().flat_map(|x| dibujos(b, &x.3, hondo + 1)).collect()
        }
    }
}
