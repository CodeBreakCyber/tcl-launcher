//! Abre PNG y BMP, endereza cualquier foto y la ajusta a la pantalla.
use alloc::{vec, vec::Vec};
use zune_core::{bytestream::ZCursor, options::DecoderOptions};

pub const ANCHO: usize = 1280;
pub const ALTO: usize = 720;
/// Más puntos que estos no caben con holgura en la memoria de la TV.
const MAXIMO: usize = 9_000_000;

#[derive(Debug)]
pub struct Imagen {
    pub datos: Vec<u8>,
    pub ancho: usize,
    pub alto: usize,
    /// Valores por punto: 1 gris, 2 gris y transparencia, 3 color, 4 color y transparencia.
    pub canales: usize,
}

#[derive(Debug, PartialEq)]
pub enum Fallo {
    Danada,
    Enorme,
}

pub fn abrir(b: &[u8]) -> Result<Imagen, Fallo> {
    let o = DecoderOptions::default().set_max_width(MAXIMO).set_max_height(MAXIMO).png_set_strip_to_8bit(true);
    if b.starts_with(b"BM") {
        return crate::bmp::abrir(b);
    }
    let mut d = zune_png::PngDecoder::new_with_options(ZCursor::new(b), o);
    d.decode_headers().map_err(|_| Fallo::Danada)?;
    let (ancho, alto) = d.dimensions().ok_or(Fallo::Danada)?;
    cabe(ancho, alto)?;
    completa(d.decode_raw().map_err(|_| Fallo::Danada)?, ancho, alto)
}

pub fn cabe(ancho: usize, alto: usize) -> Result<(), Fallo> {
    match ancho as u64 * alto as u64 {
        0 => Err(Fallo::Danada),
        n if n > MAXIMO as u64 => Err(Fallo::Enorme),
        _ => Ok(()),
    }
}

fn completa(datos: Vec<u8>, ancho: usize, alto: usize) -> Result<Imagen, Fallo> {
    let puntos = ancho * alto;
    if datos.len() % puntos != 0 || !(1..=4).contains(&(datos.len() / puntos)) {
        return Err(Fallo::Danada);
    }
    Ok(Imagen { canales: datos.len() / puntos, datos, ancho, alto })
}

/// Giro que anotó la cámara (EXIF 0x0112), de 1 a 8. 1 es derecha.
pub fn giro_exif(d: &[u8]) -> u8 {
    busca_giro(d).filter(|g| (1..=8).contains(g)).unwrap_or(1) as u8
}

fn busca_giro(d: &[u8]) -> Option<u16> {
    let t = d.strip_prefix(b"Exif\0\0")?;
    let chico_primero = t.first()? == &b'I';
    let dos = |i: usize| -> Option<u16> {
        let b = t.get(i..i.checked_add(2)?)?.try_into().ok()?;
        Some(if chico_primero { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) })
    };
    let cuatro = t.get(4..8)?.try_into().ok()?;
    let tabla = if chico_primero { u32::from_le_bytes(cuatro) } else { u32::from_be_bytes(cuatro) } as usize;
    (0..dos(tabla)? as usize)
        .map_while(|k| Some((tabla + 2 + k * 12, dos(tabla + 2 + k * 12)?)))
        .find(|&(_, etiqueta)| etiqueta == 0x112)
        .and_then(|(i, _)| dos(i + 8))
}

/// Foto ya centrada en 1280x720, con el tamaño que ocupa de verdad.
pub struct Pantalla {
    pub puntos: Vec<u16>,
    pub ancho: usize,
    pub alto: usize,
}

pub fn ajustar(i: &Imagen, giro: u8) -> Pantalla {
    let (w, h) = (i.ancho, i.alto);
    let (gw, gh) = if giro > 4 { (h, w) } else { (w, h) };
    let (mut ow, mut oh) = (ANCHO, (gh as u64 * ANCHO as u64 / gw as u64) as usize);
    if oh > ALTO {
        (ow, oh) = ((gw as u64 * ALTO as u64 / gh as u64) as usize, ALTO);
    }
    (ow, oh) = (ow.max(1), oh.max(1));
    // Una imagen muy chica no se agranda más de tres veces.
    if ow > gw * 3 {
        (ow, oh) = (gw * 3, gh * 3);
    }
    let mut puntos = vec![0u16; ANCHO * ALTO];
    let (x0, y0) = ((ANCHO - ow) / 2, (ALTO - oh) / 2);
    // Posición en la foto, en 1/256 de punto.
    let origen =
        |n: usize, de: usize, a: usize| ((n as u64 * 2 + 1) * de as u64 * 128 / a as u64).saturating_sub(128) as usize;
    let columnas: Vec<usize> = (0..ow).map(|x| origen(x, gw, ow)).collect();
    // Dónde está en los datos el punto (ix, iy) de la foto ya derecha: base + ix * por_x + iy * por_y.
    let (c, fila) = (i.canales as isize, (w * i.canales) as isize);
    let (derecha, abajo) = ((w as isize - 1) * c, (h as isize - 1) * fila);
    let (base, por_x, por_y) = match giro {
        2 => (derecha, -c, fila),
        3 => (derecha + abajo, -c, -fila),
        4 => (abajo, c, -fila),
        5 => (0, fila, c),
        6 => (abajo, -fila, c),
        7 => (derecha + abajo, -fila, -c),
        8 => (derecha, fila, -c),
        _ => (0, c, fila),
    };
    for y in 0..oh {
        let fy = origen(y, gh, oh);
        let (iy, py) = (fy >> 8, (fy & 255) as u32);
        let arriba = base + iy as isize * por_y;
        let debajo = base + (iy + 1).min(gh - 1) as isize * por_y;
        let linea = &mut puntos[(y0 + y) * ANCHO + x0..][..ow];
        for (punto, &fx) in linea.iter_mut().zip(&columnas) {
            let (ix, px) = (fx >> 8, (fx & 255) as u32);
            let (x1, x2) = (ix as isize * por_x, (ix + 1).min(gw - 1) as isize * por_x);
            let pesos = [(256 - px) * (256 - py), px * (256 - py), (256 - px) * py, px * py];
            let mut suma = [0u32; 3];
            for (sitio, peso) in [arriba + x1, arriba + x2, debajo + x1, debajo + x2].into_iter().zip(pesos) {
                let p = &i.datos[sitio as usize..][..i.canales];
                let color = if let [r, g, b, ..] = *p { [r, g, b] } else { [p[0]; 3] };
                for (s, v) in suma.iter_mut().zip(color) {
                    *s += v as u32 * peso;
                }
            }
            let [r, g, z] = suma.map(|s| (s >> 16) as u16);
            *punto = (r >> 3) << 11 | (g >> 2) << 5 | z >> 3;
        }
    }
    Pantalla { puntos, ancho: ow, alto: oh }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn tira(ancho: usize, alto: usize) -> Imagen {
        Imagen { datos: (0..ancho * alto * 3).map(|n| (n * 7) as u8).collect(), ancho, alto, canales: 3 }
    }

    #[test]
    fn centra_y_respeta_la_proporcion() {
        let p = ajustar(&tira(1000, 1000), 1);
        assert_eq!((p.ancho, p.alto), (720, 720));
        assert_eq!(p.puntos[0], 0);
        assert_eq!((ajustar(&tira(1000, 500), 6).ancho, ajustar(&tira(1000, 500), 6).alto), (360, 720));
    }

    #[test]
    fn lo_chico_no_se_agranda_de_mas() {
        let p = ajustar(&tira(10, 10), 1);
        assert_eq!((p.ancho, p.alto), (30, 30));
    }

    #[test]
    fn todos_los_giros_caben() {
        for g in 1..=8 {
            ajustar(&tira(37, 91), g);
            ajustar(&tira(1, 5000), g);
            ajustar(&tira(5000, 1), g);
        }
    }

    #[test]
    fn exif_bueno_y_danado() {
        let mut e = b"Exif\0\0II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0".to_vec();
        assert_eq!(giro_exif(&e), 6);
        for n in 0..e.len() {
            giro_exif(&e[..n]);
        }
        e[10..14].fill(0xff);
        assert_eq!(giro_exif(&e), 1);
    }

    #[test]
    fn lo_danado_no_tumba_nada() {
        assert!(abrir(b"").is_err());
        assert!(abrir(b"BM basura").is_err());
        let mut b = b"BM\0\0\0\0\0\0\0\0\x1a\0\0\0\x0c\0\0\0\x02\0\x02\0\x01\0\x18\0".to_vec();
        b.extend_from_slice(&[7; 16]);
        assert_eq!(abrir(&b).unwrap().datos, [7; 12]);
        for n in 0..b.len() {
            assert!(abrir(&b[..n]).is_err());
        }
        assert!(abrir(b"\x89PNG\r\n\x1a\n basura").is_err());
    }
}
