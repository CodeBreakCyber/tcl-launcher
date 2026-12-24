//! Lector de BMP sin comprimir: 1, 4, 8, 16, 24 y 32 bits por punto.
use crate::imagen::{cabe, Fallo, Imagen};
use alloc::vec::Vec;

const SIN_COMPRIMIR: u32 = 0;
const CON_MASCARAS: u32 = 3;

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn dos(&self, i: usize) -> Result<u32, Fallo> {
        let b = self.0.get(i..i + 2).ok_or(Fallo::Danada)?;
        Ok(u16::from_le_bytes([b[0], b[1]]) as u32)
    }
    fn cuatro(&self, i: usize) -> Result<u32, Fallo> {
        Ok(self.dos(i)? | self.dos(i + 2)? << 16)
    }
}

/// Saca un color de un número según su máscara y lo lleva a 0-255.
fn canal(v: u32, mascara: u32) -> u8 {
    if mascara == 0 {
        return 0;
    }
    let corre = mascara.trailing_zeros();
    (((v & mascara) >> corre) as u64 * 255 / (mascara >> corre) as u64) as u8
}

pub fn abrir(b: &[u8]) -> Result<Imagen, Fallo> {
    let d = Bytes(b);
    let (inicio, cabecera) = (d.cuatro(10)? as usize, d.cuatro(14)? as usize);
    if cabecera != 12 && !(40..=124).contains(&cabecera) {
        return Err(Fallo::Danada);
    }
    let vieja = cabecera == 12;
    let (ancho, alto, bits) = if vieja {
        (d.dos(18)? as i32, d.dos(20)? as i32, d.dos(24)?)
    } else {
        (d.cuatro(18)? as i32, d.cuatro(22)? as i32, d.dos(28)?)
    };
    let compresion = if vieja { SIN_COMPRIMIR } else { d.cuatro(30)? };
    let de_arriba = alto < 0;
    let (ancho, alto) = (usize::try_from(ancho).map_err(|_| Fallo::Danada)?, alto.unsigned_abs() as usize);
    cabe(ancho, alto)?;

    let mascaras = match (compresion, bits) {
        (CON_MASCARAS, 16 | 32) => [d.cuatro(54)?, d.cuatro(58)?, d.cuatro(62)?],
        (SIN_COMPRIMIR, 16) => [0x7c00, 0x03e0, 0x001f],
        (SIN_COMPRIMIR, 1 | 4 | 8 | 24 | 32) => [0xff0000, 0xff00, 0xff],
        _ => return Err(Fallo::Danada),
    };
    // La paleta va justo después de la cabecera; cada color ocupa 3 o 4 bytes.
    let paleta = b.get(14 + cabecera..).ok_or(Fallo::Danada)?;
    let por_color = if vieja { 3 } else { 4 };
    let bytes_fila = (ancho * bits as usize).div_ceil(32) * 4;
    let puntos = b.get(inicio..).ok_or(Fallo::Danada)?;

    let mut datos = Vec::new();
    datos.try_reserve_exact(ancho * alto * 3).map_err(|_| Fallo::Enorme)?;
    for y in 0..alto {
        let y = if de_arriba { y } else { alto - 1 - y };
        let fila = puntos.get(y * bytes_fila..(y + 1) * bytes_fila).ok_or(Fallo::Danada)?;
        for x in 0..ancho {
            let color = match bits {
                24 => [fila[x * 3 + 2], fila[x * 3 + 1], fila[x * 3]],
                16 | 32 => {
                    let v = if bits == 16 { Bytes(fila).dos(x * 2)? } else { Bytes(fila).cuatro(x * 4)? };
                    mascaras.map(|m| canal(v, m))
                }
                _ => {
                    let bit = x * bits as usize;
                    let n = fila[bit / 8] >> (8 - bits as usize - bit % 8) & (0xff >> (8 - bits)) as u8;
                    let c = paleta.get(n as usize * por_color..).and_then(|p| p.get(..3)).ok_or(Fallo::Danada)?;
                    [c[2], c[1], c[0]]
                }
            };
            datos.extend_from_slice(&color);
        }
    }
    Ok(Imagen { datos, ancho, alto, canales: 3 })
}
