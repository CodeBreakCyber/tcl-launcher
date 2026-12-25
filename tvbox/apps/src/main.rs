//! apps: cuenta qué apps instaladas hay en la TV Box, para que el menú de la TV les haga su tarjeta.
//! Una línea por app: paquete, pantalla que la abre, nombre, color y el emblema de 64x64 (RGBA en base 64), separados por tabuladores.
//! Al final, FIN. `apps ruta.apk…` mira esos archivos en vez de los instalados.
use image::{imageops, Rgba, RgbaImage};
use std::io::Read;
mod recursos;
use recursos::*;

const LADO: u32 = 64;

fn lee(z: &mut zip::ZipArchive<std::fs::File>, n: &str) -> Option<Vec<u8>> {
    let mut v = Vec::new();
    z.by_name(n).ok()?.read_to_end(&mut v).ok()?;
    Some(v)
}
/// El color que más se ve en el icono; los vivos pesan más que los grises.
fn color(i: &RgbaImage) -> [u8; 3] {
    let mut c = vec![[0u64; 4]; 512];
    for p in i.pixels().filter(|p| p[3] > 200) {
        let [r, g, b, _] = p.0.map(|x| x as u64);
        let (a, z) = (r.max(g).max(b), r.min(g).min(b));
        let peso = 1 + (a - z) * a / 512;
        let k = &mut c[(r / 32 * 64 + g / 32 * 8 + b / 32) as usize];
        for (s, x) in k.iter_mut().zip([r, g, b, 1]) {
            *s += x * peso
        }
    }
    let k = c.iter().max_by_key(|k| k[3]).unwrap();
    let n = k[3].max(1);
    [k[0] / n, k[1] / n, k[2] / n].map(|x| x as u8)
}
/// El icono pasado al estilo del menú: cuadro de esquinas redondas lleno de color, como los demás emblemas.
fn emblema(i: &RgbaImage) -> ([u8; 3], RgbaImage) {
    // fuera el borde vacío
    let (mut x0, mut y0, mut x1, mut y1) = (i.width(), i.height(), 0, 0);
    for (x, y, p) in i.enumerate_pixels() {
        if p[3] > 24 {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1))
        }
    }
    if x1 <= x0 || y1 <= y0 {
        (x0, y0, x1, y1) = (0, 0, i.width(), i.height())
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let i = imageops::crop_imm(i, x0, y0, w, h).to_image();
    let c = color(&i);
    // si ya es un cuadro lleno, ocupa todo; si es una figura suelta o un círculo, va centrada sobre su color
    let lleno = [(8, 8), (w * 9 / 10, 8), (8, h * 9 / 10), (w * 9 / 10, h * 9 / 10)]
        .iter()
        .all(|&(x, y)| i.get_pixel((x * w / w.max(1)).min(w - 1).max(w / 10).min(w * 9 / 10), y.max(h / 10).min(h * 9 / 10))[3] > 200)
        && w * 10 > h * 8
        && h * 10 > w * 8;
    let cabe = if lleno { LADO } else { 46 };
    let k = cabe as f32 / w.max(h) as f32;
    let (nw, nh) = if lleno { (LADO, LADO) } else { (((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1)) };
    let d = imageops::resize(&i, nw, nh, imageops::FilterType::Lanczos3);
    // fondo: su color en oscuro si la figura es clara, o en claro si es oscura, para que se distinga
    let luz = (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10;
    let fondo = if luz < 40 { [236, 236, 240] } else { c.map(|x| (x as u32 * 34 / 100) as u8) };
    let mut o = RgbaImage::from_pixel(LADO, LADO, Rgba([fondo[0], fondo[1], fondo[2], 255]));
    imageops::overlay(&mut o, &d, ((LADO - nw) / 2) as i64, ((LADO - nh) / 2) as i64);
    // esquinas de radio 18, iguales a las del menú, suavizadas
    for (x, y, p) in o.enumerate_pixels_mut() {
        let mut n = 0;
        for s in 0..16 {
            let q = |a: u32, s: u32| {
                let a = a as f32 + s as f32 / 4. + 0.125;
                (18. - a).max(a - (LADO as f32 - 18.)).max(0.)
            };
            let (dx, dy) = (q(x, s % 4), q(y, s / 4));
            n += (dx * dx + dy * dy <= 324.) as u32
        }
        p[3] = (n * 255 / 16) as u8
    }
    (c, o)
}
fn base64(b: &[u8]) -> String {
    const L: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as usize) << 16 | (*c.get(1).unwrap_or(&0) as usize) << 8 | *c.get(2).unwrap_or(&0) as usize;
        for i in 0..4 {
            o.push(L[n >> (18 - 6 * i) & 63] as char)
        }
    }
    o
}
/// Paquete vacío: se dice el nombre del archivo.
fn mira(ruta: &str, paquete: &str) -> Option<String> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(ruta).ok()?).ok()?;
    let m = manifiesto(&lee(&mut z, "AndroidManifest.xml")?)?;
    let (clase, _) = m.abre?;
    let r = lee(&mut z, "resources.arsc").unwrap_or_default();
    let limpio = |t: String| t.replace(|c: char| c.is_control(), " ").trim().to_string();
    let nombre = m.nombre.and_then(|n| texto(&r, &n, 0)).map(limpio).filter(|n| !n.is_empty());
    let nombre = nombre.unwrap_or_else(|| paquete.rsplit('.').next().unwrap_or(paquete).into());
    let dibujo = m.icono.map(|i| dibujos(&r, &i, 0)).unwrap_or_default().into_iter().find_map(|n| {
        let b = (n.ends_with(".png") || n.ends_with(".webp")).then(|| lee(&mut z, &n))??;
        Some(image::load_from_memory(&b).ok()?.to_rgba8())
    });
    let (c, e) = dibujo.map(|i| emblema(&i)).map_or((None, String::new()), |(c, e)| (Some(c), base64(&e)));
    let [r, g, b] = c.unwrap_or([0x4a, 0x55, 0x68]);
    Some(format!("{paquete}\t{clase}\t{nombre}\t{r:02x}{g:02x}{b:02x}\t{e}"))
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let v: Vec<(String, String)> = if a.is_empty() {
        // las instaladas y la tienda de Google, también si duermen: al abrirlas se activan
        let pm = |q: [&str; 2]| {
            let o = std::process::Command::new("/system/bin/sh").args(["/system/bin/pm", "list", "packages"]).args(q).output();
            o.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
        };
        (pm(["-3", "-f"]) + "\n" + &pm(["-f", "com.android.vending"]))
            .lines()
            .filter_map(|l| l.trim().strip_prefix("package:")?.rsplit_once('='))
            .map(|(r, p)| (r.into(), p.into()))
            .collect()
    } else {
        a.into_iter().map(|r| (r.clone(), r)).collect()
    };
    for (ruta, paquete) in v {
        if let Some(l) = mira(&ruta, &paquete) {
            println!("{l}")
        }
    }
    println!("FIN")
}
