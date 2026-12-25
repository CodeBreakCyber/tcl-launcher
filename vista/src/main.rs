extern crate alloc;
#[path = "../../launcher/src/gfx.rs"]
mod gfx;
#[path = "../../launcher/src/iconos.rs"]
mod iconos;
#[path = "../../launcher/src/nuevo.rs"]
#[allow(dead_code)]
mod nuevo;
#[path = "../../launcher/src/reloj.rs"]
mod reloj;
#[path = "../../launcher/src/ui.rs"]
mod ui;
use iconos as ic;
use std::io::Write;
use ui::*;
/// Menú con el estilo de tarjetas, para las tomas que cuentan teclas.
fn clasico() -> Ui {
    let mut u = Ui::new();
    u.est = [0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 0];
    u
}
/// Un estilo con su nivel de vidrio.
fn con(e: [usize; 7], v: usize, b: usize) -> [usize; 11] {
    core::array::from_fn(|i| if i < 7 { e[i] } else { [v, b, (v + b) % 3, (v * 2 + b + e[0] + e[1]) % 5][i - 7] })
}
/// Pinta hasta que lo elegido llega a su sitio. Por el camino, cada cuadro es igual que pintarlo entero.
fn anda(u: &mut Ui, l: &mut gfx::Lienzo, f: &[u16], d: &Vivo, m: Option<&mut gfx::Lienzo>) {
    let (mut t, mut m) = (1000, m);
    while u.anima(t) {
        u.pintar(l, f, d);
        t += 37;
        // a mitad de un cambio de página no hay con qué comparar; se compara al llegar
        if let Some(m) = m.as_mut().filter(|_| u.pasa.is_none()) {
            u.sucio.push((0, 0, 1280, 720));
            u.pintar(m, f, d);
            if l.b != m.b {
                let q: Vec<usize> = (0..l.b.len()).filter(|i| l.b[*i] != m.b[*i]).collect();
                let x = q.iter().map(|i| i % 1280);
                panic!("cuadro distinto {:?} {:?} f{} x{:?}-{:?} y{}-{}", u.p, u.est, u.f, x.clone().min(), x.max(), q[0] / 1280, q[q.len() - 1] / 1280)
            }
        }
    }
    u.pintar(l, f, d);
}
fn main() {
    // «vista estilos» y «vista resto» hacen media prueba cada una, para correrlas a la vez; sin nada, entera
    let parte = std::env::args().nth(1).unwrap_or_default();
    let t0 = std::time::Instant::now();
    let paso = |n: &str| println!("{n}: {:.1} s", t0.elapsed().as_secs_f32());
    let fo = |i: usize| -> Vec<u16> {
        std::fs::read(format!("../launcher/assets/fondos/{i}.565"))
            .unwrap()
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect()
    };
    let mut d = Vivo {
        v: [15, 0, 1, 50, 100, 50, 50, 100, 0, 50, 50, 0, 1, 1, 2, 1],
        hora: Some((20, 45)),
        fecha: "miércoles 23 de diciembre".into(),
        wifi: 100,
        red: "Mi casa".into(),
        ip: "192.168.1.20".into(),
        mem: "20 MB libres de 228".into(),
        disco: "169 MB libres".into(),
        encendida: "2 h 14 min".into(),
        clima: Some(Clima {
            icono: ic::NUBE,
            ahora: 26,
            ciudad: "Tu ciudad".into(),
            dias: vec![("jue".into(), ic::SOL, 28), ("vie".into(), ic::NUBESOL, 27), ("sáb".into(), ic::NUBE, 26)],
        }),
        ..Default::default()
    };
    use K::*;
    let g = |n: &str, ks: &[K], bg: usize, cl: bool, ac: usize, d: &Vivo| {
        let mut u = clasico();
        u.nfondos = 8;
        u.fondo = bg;
        u.claro = cl;
        u.acento = ac;
        let mut l = gfx::Lienzo::new(1280, 720);
        let f = fo(bg);
        u.pintar(&mut l, &f, d);
        for k in ks {
            u.tecla(*k, d);
            anda(&mut u, &mut l, &f, d, None);
        } // el repintado parcial tiene que dar lo mismo que uno completo
        let parcial = l.b.clone();
        u.todo();
        u.pintar(&mut l, &f, d);
        assert!(parcial == l.b, "repintado parcial distinto en {n}");
        let mut o = std::fs::File::create(format!("{n}.ppm")).unwrap();
        o.write_all(b"P6 1280 720 255\n").unwrap();
        o.write_all(&l.b.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>()).unwrap();
    };
    d.usb = 1;
    d.fuente = 1;
    d.senal = 1;
    d.redes = vec![("Casa".into(), 95, true), ("Vecino 5G".into(), 48, true), ("Cafetería".into(), 22, false)];
    g("a1", &[Largo], 0, false, 0, &d);
    g("a2", &[Largo, Abajo, Ok, Ok], 1, true, 1, &d);
    g("a3", &[Izq, Abajo, Ok, Abajo, Abajo, Abajo], 2, false, 2, &d);
    g("a4", &[Izq, Abajo, Abajo, Ok, Abajo, Abajo, Abajo, Ok, Abajo, Der], 3, false, 0, &d);
    g(
        "a5",
        &[Izq, Abajo, Abajo, Ok, Abajo, Abajo, Abajo, Abajo, Ok, Abajo, Abajo, Abajo, Abajo, Abajo, Abajo],
        4,
        false,
        1,
        &d,
    );
    g("a6", &[Largo, Abajo, Abajo, Ok, Abajo, Ok], 6, false, 2, &d);
    let mut q = vec![];
    for _ in 0..7 {
        q.extend([Largo, Abajo, Abajo, Ok, Inicio])
    }
    g("a7", &q, 5, false, 0, &d);
    g("a8", &[Izq, Abajo, Abajo, Ok, Abajo, Abajo, Abajo, Abajo, Abajo, Abajo, Abajo], 7, true, 0, &d);
    g("b1", &[], 0, false, 0, &d);
    g("b2", &[Der], 1, true, 1, &d);
    g("b3", &[Abajo, Der], 2, false, 2, &d);
    g("b4", &[Izq, Abajo, Abajo, Ok, Atras], 6, false, 3, &d);
    g("b5", &[Der, Der, Ok], 5, false, 0, &d);
    g("b6", &[Abajo, Der, Der, Der], 7, false, 1, &d);
    d.arch = [
        "Vacaciones|0",
        "Cumpleaños de mamá|0",
        "IMG_20260112_playa con toda la familia en Salinas.jpg|1",
        "Película.mp4|2",
        "01 - Canción favorita.mp3|3",
        "otra.mp3|3",
        "foto.png|1",
    ]
    .iter()
    .map(|x| {
        let (n, t) = x.split_once('|').unwrap();
        Arch { n: n.into(), t: t.parse().unwrap() }
    })
    .collect();
    d.foto = fo(3);
    d.dir = "Fotos".into();
    g("c1", &[Der, Der, Der, Der, Ok], 0, false, 0, &d);
    {
        let f = fo(1);
        let mut pi = |n: &str, p: P, j: usize, d: &mut Vivo| {
            let mut l = gfx::Lienzo::new(1280, 720);
            let mut u = clasico();
            if p == P::Panel {
                u.panel();
                u.tecla(Abajo, d);
                u.tecla(Abajo, d);
            } else {
                u.p = P::Usb;
                d.viendo = j;
                u.ve(p);
            }
            u.pintar(&mut l, &f, d);
            let mut o = std::fs::File::create(format!("{n}.ppm")).unwrap();
            o.write_all(b"P6 1280 720 255\n").unwrap();
            o.write_all(
                &l.b.iter()
                    .flat_map(|c| if *c == 0 { [70, 110, 90] } else { [(c >> 16) as u8, (c >> 8) as u8, *c as u8] })
                    .collect::<Vec<_>>(),
            )
            .unwrap();
        };
        d.fuente = 23;
        pi("c2", P::Panel, 0, &mut d);
        d.pos = 754;
        d.dur = 5400;
        d.barra = true;
        pi("c3", P::Toca, 3, &mut d);
        d.pos = 63;
        d.dur = 215;
        pi("c4", P::Toca, 4, &mut d);
        let ar = core::mem::take(&mut d.arch);
        d.cat = ui::CANALES;
        d.pais = "Ecuador".into();
        d.arch = ["MakroDigital Television\t720p", "Unsion TV\t1080p"].iter().map(|n| Arch { n: (*n).into(), t: 2 }).collect();
        d.barra = true;
        d.canal = "Unsion TV".into();
        pi("e3", P::Toca, 1, &mut d);
        d.pos = 5;
        d.lugar = "Ecuador".into();
        d.resto = "1080p".into();
        d.canal = "Real Madrid TV".into();
        d.lugar = "Deportes".into();
        d.salto = true;
        d.num = 7;
        pi("e5", P::Toca, 1, &mut d);
        d.arch = ["Oromar TV", "Telerama", "Unsion TV", "UTN Canal"].iter().map(|n| Arch { n: format!("{n}\t1080p"), t: 2 }).collect();
        d.canal = "Unsion TV".into();
        d.lugar = "Ecuador".into();
        d.resto = "1080p".into();
        d.salto = false;
        pi("e6", P::Toca, 2, &mut d);
        d.salto = false;
        d.cat = 0;
        d.arch = ar;
    }
    {
        let mut e = Vivo { v: d.v, hora: d.hora, cat: 1, cuenta: [128, 14, 0], ..Default::default() };
        let a5 = [Abajo, Der, Der, Der, Ok];
        g("d3", &a5, 2, false, 0, &e);
        e.arch = ["Fotos", "Videos", "Música"].iter().map(|n| Arch { n: (*n).into(), t: 0 }).collect();
        g("d1", &a5, 2, false, 0, &e);
        e.cat = 2;
        e.arch = ["DCIM/Playa/IMG_2026.jpg", "Vacaciones/Mamá en Baños.jpg", "portada.png"]
            .iter()
            .map(|n| Arch { n: (*n).into(), t: 1 })
            .collect();
        g("d2", &a5, 2, true, 1, &e);
    }
    for (n, ap, b) in [("todas1", vec![0, 1, 2, 3, 4, 5, 6], 0usize), ("todas2", vec![6, 7, 1, 0], 3), ("caja1", vec![0, 7, 6, 3, 2, 5, 4, 1, 8, 9], 5), ("caja2", vec![0, 7, 6, 3, 2, 5, 4, 1, 8, 9], 5), ("caja3", vec![0, 7, 6], 5)] {
        let mut u = clasico();
        u.nfondos = 8;
        u.fondo = b;
        let t = std::fs::read_to_string("../vista/apps.txt").unwrap_or_default();
        assert!(u.pon_extras(ui::extras(&t)) != t.is_empty());
        u.apps = ap;
        if n == "caja3" {
            u.p = P::Apps;
            u.f = 4
        }
        if n == "caja2" {
            u.f = 8;
            // lo guardado las nombra por su paquete y vuelve igual
            u.usos[8] = 3;
            let c = u.conf();
            assert!(c.contains(" org.xbmc.kodi") && c.contains("\nuso org.xbmc.kodi 3"));
            let v = u.apps.clone();
            u.pon_extras(u.extra.clone());
            assert!(u.apps == v && u.conf() == c)
        }
        let mut l = gfx::Lienzo::new(1280, 720);
        u.pintar(&mut l, &fo(b), &d);
        let mut o = std::fs::File::create(format!("{n}.ppm")).unwrap();
        o.write_all(b"P6 1280 720 255\n").unwrap();
        o.write_all(&l.b.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>()).unwrap();
    }
    // tomas para la página: cada apartado, con datos de ejemplo
    {
        let mut e = Vivo {
            v: d.v,
            hora: Some((20, 45)),
            seg: 18,
            fecha: "jueves 24 de diciembre".into(),
            wifi: 92,
            red: "Mi casa".into(),
            ip: "192.168.1.20".into(),
            mem: "96 MB libres de 228".into(),
            disco: "150 MB libres".into(),
            encendida: "2 h 14 min".into(),
            clima: Some(Clima { icono: ic::NUBESOL, ahora: 18, ciudad: "Tu ciudad".into(), dias: vec![] }),
            ..Default::default()
        };
        e.fuente = 24;
        e.redes = d.redes.clone();
        for (n, p, bg, r, ks) in [
            ("inicio", P::Inicio, 3usize, 0usize, &[Der][..]),
            ("lateral", P::Inicio, 0, 2, &[Izq, Abajo, Abajo]),
            ("fuentes", P::Fuentes, 5, 0, &[Abajo]),
            ("ajustes", P::Ajustes, 9, 0, &[]),
            ("imagen", P::Imagen, 10, 0, &[Abajo]),
            ("aspecto", P::Aspecto, 4, 0, &[]),
            ("reloj", P::Reloj, 8, 3, &[]),
            ("red", P::Red, 13, 0, &[]),
            ("sistema", P::Sistema, 16, 0, &[]),
            ("organizar", P::Apps, 7, 0, &[Abajo, Abajo]),
            ("reposo", P::Reposo, 1, 5, &[]),
            ("apagar", P::Apagar, 14, 0, &[]),
        ] {
            let mut u = clasico();
            u.nfondos = 17;
            u.fondo = bg;
            u.p = p;
            u.reloj[0] = r;
            let mut l = gfx::Lienzo::new(1280, 720);
            let f = fo(bg);
            for k in ks {
                u.tecla(*k, &e);
            }
            u.todo();
            u.pintar(&mut l, &f, &e);
            let mut o = std::fs::File::create(format!("toma_{n}.ppm")).unwrap();
            o.write_all(b"P6 1280 720 255\n").unwrap();
            o.write_all(&l.b.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>())
                .unwrap();
        }
        // panel rápido: transparente sobre lo que se está viendo (aquí, una foto)
        e.fuente = 25;
        let mut u = clasico();
        u.nfondos = 17;
        u.panel();
        u.tecla(Abajo, &e);
        u.tecla(Abajo, &e);
        u.todo();
        let mut l = gfx::Lienzo::new(1280, 720);
        u.pintar(&mut l, &fo(15), &e);
        let f = fo(15);
        let mut o = std::fs::File::create("toma_panel.ppm").unwrap();
        o.write_all(b"P6 1280 720 255\n").unwrap();
        o.write_all(
            &l.b.iter()
                .zip(&f)
                .flat_map(|(c, b)| {
                    let a = c >> 24;
                    let b = *b as u32;
                    let q = [(b >> 11) * 255 / 31, (b >> 5 & 63) * 255 / 63, (b & 31) * 255 / 31];
                    let c = [c >> 16 & 255, c >> 8 & 255, c & 255];
                    core::array::from_fn::<u8, 3, _>(|i| ((c[i] * a + q[i] * (255 - a)) / 255) as u8)
                })
                .collect::<Vec<_>>(),
        )
        .unwrap();
    }
    // asistente de canales: cada paso, y teclas al azar pintando por partes igual que entero
    {
        let guarda = |n: &str, l: &gfx::Lienzo| {
            let mut o = std::fs::File::create(format!("{n}.ppm")).unwrap();
            o.write_all(b"P6 1280 720 255\n").unwrap();
            o.write_all(&l.b.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>())
                .unwrap()
        };
        let e = Vivo { cat: ui::CANALES, ..Default::default() };
        let f = fo(4);
        let (mut l, mut m) = (gfx::Lienzo::new(1280, 720), gfx::Lienzo::new(1280, 720));
        let mut u = clasico();
        u.p = P::Usb;
        u.anade();
        u.nuevo.dir = "https://ejemplo.com/vivo/canal.m3u8".into();
        u.pintar(&mut l, &f, &e);
        guarda("n0", &l);
        for k in [Arriba, Arriba, Izq, Ok] {
            u.tecla(k, &e);
        }
        assert!(u.nuevo.paso == 1);
        u.nuevo.nombre = "Mi canal".into();
        for k in [Arriba, Arriba, Izq, Ok, Der] {
            u.tecla(k, &e);
        }
        assert!(u.nuevo.paso == 2);
        u.pintar(&mut l, &f, &e);
        guarda("n2", &l);
        assert!(u.tecla(Ok, &e) == Pide::Prueba);
        u.nuevo.res = 1;
        u.pintar(&mut l, &f, &e);
        guarda("n3", &l);
        assert!(u.tecla(Ok, &e) == Pide::Guarda);
        let mut z = 777u32;
        for i in 0..900 {
            z = z.wrapping_mul(1664525).wrapping_add(1013904223);
            let k = [Arriba, Abajo, Abajo, Izq, Der, Der, Ok, Ok, Ok, Largo, Menu, Atras][(z >> 16) as usize % 12];
            if u.tecla(k, &e) == Pide::Prueba {
                u.nuevo.res = 1 + (i % 2) as u8;
                u.todo()
            }
            if u.p != P::Nuevo {
                u.p = P::Usb;
                u.anade();
                u.nuevo.dir = "http://a.bc/d".into();
                u.nuevo.nombre = "x".into()
            }
            u.pintar(&mut l, &f, &e);
            if i % 3 == 0 {
                u.todo();
                u.pintar(&mut m, &f, &e);
                assert!(l.b == m.b, "asistente distinto en {i} {k:?} paso {}", u.nuevo.paso)
            }
        }
    }
    // la lista propia se junta con la de la TV
    {
        let t = ui::junta(
            "@#TEMAS\n@Todo el mundo\nA\tPerú\t720p\thttp://a/@x\nB\tPerú\t\thttp://b\n@Anime\n=1\n@#PAÍSES\n@Perú\n=0 1\n",
            "Perú\tM\thttp://m\nCuba\tC\thttp://c\n",
        );
        let (mut e, mut v) = (Vivo::default(), Vec::new());
        ui::apunta(&t, &mut e);
        let n: Vec<_> = e.grupos.iter().map(|a| (a.0.as_str(), a.1)).collect();
        assert_eq!(n, [("#TEMAS", 0), ("Todo el mundo", 2), ("Anime", 1), ("Mis canales", 2), ("Añadir un canal", 0), ("#PAÍSES", 0), ("Perú", 3), ("Cuba", 1)]);
        ui::canales(&t, &mut e, &mut v, 6);
        assert_eq!(v, ["http://m", "http://a/@x", "http://b"]);
        assert_eq!(e.arch[1].n, "A\t720p");
        ui::canales(&t, &mut e, &mut v, 2);
        assert_eq!((v[0].as_str(), e.arch[0].n.as_str()), ("http://b", "B\tPerú"));
        assert_eq!((ui::otro_grupo(&t, 3, true), ui::otro_grupo(&t, 6, false), ui::otro_grupo(&t, 7, true)), (6, 3, 1));
        // favoritos: se ponen, van los primeros y se quitan
        let (fa, si) = ui::marca_favorito("", "A\tPerú", "http://a/@x");
        let t = ui::con_favoritos(t, &fa);
        ui::apunta(&t, &mut e);
        assert_eq!((si, e.grupos[1].0.as_str(), e.grupos[1].1, e.grupos[2].0.as_str()), (true, "Favoritos", 1, "Todo el mundo"));
        ui::canales(&t, &mut e, &mut v, 1);
        assert_eq!((v[0].as_str(), e.arch[0].n.as_str()), ("http://a/@x", "A\tPerú"));
        assert_eq!(ui::marca_favorito(&fa, "A\tPerú", "http://a/@x"), (String::new(), false));
        ui::apunta(&ui::junta("", ""), &mut e);
        assert_eq!(e.grupos.len(), 1)
    }
    // lista de canales: tomas, y teclas al azar con el menú de fondo y encima de un canal
    {
        let t = ui::junta(&std::fs::read_to_string("../tv/canales").unwrap(), "Ecuador\tMi canal\thttp://m\n");
        let t = ui::con_favoritos(t, "Ecuavisa\tEcuador\thttp://e\nDragon Ball\tPluto TV\thttp://d\n");
        let f = fo(4);
        let (mut l, mut m) = (gfx::Lienzo::new(1280, 720), gfx::Lienzo::new(1280, 720));
        let (mut u, mut v) = (clasico(), Vec::new());
        u.nfondos = 17;
        let mut e = Vivo { v: d.v, hora: Some((20, 45)), ..Default::default() };
        let guarda = |n: &str, l: &gfx::Lienzo| {
            let mut o = std::fs::File::create(format!("{n}.ppm")).unwrap();
            o.write_all(b"P6 1280 720 255\n").unwrap();
            o.write_all(
                &l.b.iter()
                    .flat_map(|c| if *c == 0 { [70, 110, 90] } else { [(c >> 16) as u8, (c >> 8) as u8, *c as u8] })
                    .collect::<Vec<_>>(),
            )
            .unwrap()
        };
        u.p = P::Usb;
        ui::apunta(&t, &mut e);
        u.gf = 1;
        ui::canales(&t, &mut e, &mut v, 1);
        e.viendo = usize::MAX;
        let mut z = 4242u32;
        let guion = [Abajo, Abajo, Abajo, Der, Abajo, Ok, Menu, Izq, Abajo];
        for i in 0..2500 {
            z = z.wrapping_mul(1664525).wrapping_add(1013904223);
            let al = [Arriba, Abajo, Abajo, Izq, Der, Der, Ok, Ok, Largo, Atras, Menu, CanalMas, CanalMenos][(z >> 16) as usize % 13];
            let k = guion.get(i).copied().unwrap_or(al);
            match u.tecla(k, &e) {
                Pide::Ver(j) => {
                    ui::canales(&t, &mut e, &mut v, j);
                    e.viendo = v.iter().position(|x| *x == e.suena).unwrap_or(usize::MAX);
                    if u.lado && e.viendo < v.len() {
                        u.lf = e.viendo
                    }
                }
                Pide::Abre(j) | Pide::Salta(j) => {
                    e.viendo = j;
                    ui::anota(&mut e);
                    e.suena = v[j].clone();
                    e.pos = 9;
                    e.barra = true;
                    u.lado = false;
                    u.ve(P::Toca);
                    u.todo()
                }
                _ => {}
            }
            if !matches!(u.p, P::Usb | P::Toca) || e.arch.is_empty() && u.col == 1 {
                u = clasico();
                u.nfondos = 17;
                u.p = P::Usb;
                u.gf = 1;
                ui::canales(&t, &mut e, &mut v, 1)
            }
            if u.p == P::Toca && !u.lado {
                assert!(e.viendo < v.len(), "se perdió el canal en {i}")
            }
            u.ajustar(&e);
            u.pintar(&mut l, &f, &e);
            match i {
                4 => guarda("e1", &l),
                2 => {
                    u.aviso = "Guardado en Favoritos";
                    u.todo();
                    u.pintar(&mut l, &f, &e);
                    guarda("e7", &l);
                    u.aviso = "";
                    u.todo()
                }
                5 => guarda("e6", &l),
                8 => guarda("e4", &l),
                _ => {}
            }
            if i % 9 == 0 {
                u.todo();
                u.pintar(&mut m, &f, &e);
                assert!(l.b == m.b, "lista distinta en {i} {k:?}")
            }
        }
    }
    paso("pantallas y canales");
    let foto0 = fo(0);
    let f = &foto0;
    let mut u = clasico();
    // estilo, iconos, tamaño, hora, clima, barra, Wi-Fi: cada estilo con sus posiciones
    let estilos: Vec<[usize; 7]> = vec![
        [0; 7],
        [0; 7],
        [0, 1, 1, 1, 3, 1, 1],
        [0, 1, 1, 1, 3, 1, 1],
        [0, 2, 2, 2, 0, 1, 0],
        [0, 2, 2, 2, 0, 1, 0],
        [0, 0, 1, 0, 3, 2, 0],
        [0, 1, 2, 2, 3, 2, 1],
        [0, 0, 1, 0, 3, 3, 0],
        [0, 1, 0, 1, 1, 3, 1],
        [1, 0, 1, 1, 0, 0, 0],
        [1, 0, 1, 1, 0, 0, 0],
        [1, 2, 0, 0, 2, 0, 2],
        [1, 2, 0, 0, 2, 0, 2],
        [1, 1, 2, 2, 1, 0, 1],
        [1, 1, 2, 2, 1, 0, 1],
        [2, 0, 1, 0, 3, 2, 0],
        [2, 0, 1, 0, 3, 2, 0],
        [2, 1, 2, 1, 1, 0, 1],
        [2, 1, 2, 1, 1, 0, 1],
        [2, 2, 0, 2, 4, 1, 2],
        [2, 2, 0, 2, 4, 1, 2],
        [3, 0, 1, 2, 0, 1, 0],
        [3, 0, 1, 2, 0, 1, 0],
        [3, 1, 0, 0, 1, 0, 1],
        [3, 1, 0, 0, 1, 0, 1],
        [3, 2, 2, 2, 2, 2, 0],
        [3, 2, 2, 2, 2, 2, 0],
    ];
    let extras = ui::extras(&std::fs::read_to_string("../vista/apps.txt").unwrap_or_default());
    // de fábrica, ninguna combinación encima una cosa con otra
    {
        let clima = Some(Clima { icono: ic::NUBE, ahora: 18, ciudad: "Tu ciudad".into(), dias: vec![] });
        let e = Vivo { v: d.v, wifi: 80, red: "Mi casa".into(), hora: Some((20, 48)), fecha: "jueves 24 de diciembre".into(), clima, ..Default::default() };
        let mut n = 0;
        for c in 0..4 * 4 * 3 * 3 * 5 * 3 * 12 * 3usize {
            let mut q = c;
            let mut de = |m: usize| (q % m, q /= m).0;
            let mut u = clasico();
            u.est = [de(4), 0, de(3), de(3), de(5), de(4), de(3), 2, 0, 0, 0];
            u.reloj = [de(12), de(3), 0, 0];
            if (2..7).any(|k| u.val(k) != u.est[k] && !(u.est[0] == 1 && k == 5 && u.est[5] == 0)) {
                continue;
            }
            n += 1;
            assert!(u.choque(&e, 0).0 == 0, "encimado {:?} reloj {:?}: {}", u.est, u.reloj, u.choque(&e, 0).0);
        }
        println!("sin choques: {n} combinaciones")
    }
    std::thread::scope(|hilos| for (nv, est) in estilos.iter().enumerate().filter(|_| parte != "resto") {
        let (mut d, extras, foto) = (d.clone(), extras.clone(), &foto0);
        hilos.spawn(move || {
        let f = foto;
        let mut u = clasico();
        u.est = con(*est, nv / 2 % 4, nv % 2);
        u.nfondos = 8;
        // con apps de la TV Box, para que haya más de las que caben
        u.pon_extras(extras.clone());
        u.apps.extend([1, 8, 9]);
        let (mut l, mut m) = (gfx::Lienzo::new(1280, 720), gfx::Lienzo::new(1280, 720));
        let mut z = 12345u32;
        d.viendo = 0;
        u.pintar(&mut l, f, &d);
        // mover cosas a mano: nada se sale ni pinta distinto, y lo movido se guarda
        if est[6] == 0 {
            u.p = P::Mover;
            u.f = 0;
            for i in 0..60 {
                z = z.wrapping_mul(1664525).wrapping_add(1013904223);
                let k = [Arriba, Abajo, Izq, Der, Der, Abajo, Ok, Arriba, Izq, Arriba, CanalMas, CanalMenos][(z >> 16) as usize % 12];
                u.tecla(k, &d);
                u.pintar(&mut l, f, &d);
                assert!(u.p == P::Mover, "se sale de mover en {i}");
            }
            u.tecla(Atras, &d);
            let mut w = clasico();
            w.nfondos = 8;
            w.pon_extras(extras.clone());
            w.cargar(&u.conf());
            assert!(w.mov == u.mov && w.est == u.est && w.reloj == u.reloj);
            u.al_inicio();
            u.pintar(&mut l, f, &d);
        }
        for i in 0..700 {
            z = z.wrapping_mul(1664525).wrapping_add(1013904223);
            let k = [Arriba, Abajo, Abajo, Izq, Der, Der, Ok, Ok, Largo, Atras, Inicio, Menu][(z >> 16) as usize % 12];
            match u.tecla(k, &d) {
                Pide::Abre(j) => {
                    d.viendo = j;
                    match d.arch[j].t {
                        1 => u.ve(P::Foto),
                        2 | 3 => u.ve(P::Toca),
                        _ => {}
                    }
                }
                Pide::Cierra => u.al_inicio(),
                _ => {}
            }
            if i % 97 == 0 {
                u.panel()
            }
            u.ajustar(&d);
            if i % 11 == 5 && u.p == P::Inicio {
                // sin tocar nada, lo elegido baja; con la tecla siguiente vuelve a alzarse
                anda(&mut u, &mut l, f, &d, None);
                for t in [2000, 6100, 6180, 6260, 6900, 7400] {
                    u.anima(t);
                    u.pintar(&mut l, f, &d);
                    u.todo();
                    u.pintar(&mut m, f, &d);
                    assert!(l.b == m.b, "distinto al bajar, paso {i} t{t} {:?}", u.est);
                }
                assert!(u.riel || u.toma || u.abre.is_some() || u.posado == 256);
                continue;
            }
            if i % 7 == 3 {
                // otra tecla a mitad de camino
                u.anima(1000);
                u.pintar(&mut l, f, &d);
                u.anima(1040);
                u.pintar(&mut l, f, &d);
                continue;
            }
            anda(&mut u, &mut l, f, &d, if i % 6 == 1 { Some(&mut m) } else { None });
            if i % 5 == 0 {
                u.todo();
                u.pintar(&mut m, f, &d);
                if l.b != m.b {
                    let q: Vec<usize> = (0..l.b.len()).filter(|i| l.b[*i] != m.b[*i]).collect();
                    let x = q.iter().map(|i| i % 1280);
                    panic!("distinto en el paso {i} {k:?} {:?} {:?} f{} toma{} {} puntos x{:?}-{:?} y{}-{}", u.p, u.est, u.f, u.toma, q.len(), x.clone().min(), x.max(), q[0] / 1280, q[q.len() - 1] / 1280)
                }
            }
        }
        // hora, segundos, clima y Wi-Fi por trozos
        for (j, p) in [P::Inicio, P::Reloj, P::Ajustes, P::Red, P::Sistema, P::Aspecto, P::Posicion, P::Reposo].into_iter().enumerate() {
            for disf in 0..12 {
                let mut e = Vivo { v: d.v, wifi: 80, red: "Mi casa".into(), hora: Some((9, 37)), fecha: "jueves 24 de diciembre".into(), ..Default::default() };
                let mut u = clasico();
                u.est = con(*est, nv / 2 % 4, nv % 2);
                u.nfondos = 8;
                u.p = p;
                u.reloj = [disf, (disf + j) % 3, 0, j % 2];
                u.pintar(&mut l, f, &e);
                for q in 0..5 {
                    let (h, c, w) = (e.hora, e.clima.as_ref().map(|x| x.ahora), e.wifi);
                    match q {
                        0 | 3 => {
                            e.seg += 13;
                            u.segundo(h.unwrap())
                        }
                        1 => e.hora = Some((23, 48)),
                        2 => e.clima = Some(Clima { icono: ic::NUBE, ahora: -3, ciudad: "Tu ciudad".into(), dias: vec![] }),
                        _ => e.wifi = 0,
                    }
                    u.vivo(h != e.hora, c != e.clima.as_ref().map(|x| x.ahora), w != e.wifi);
                    u.pintar(&mut l, f, &e);
                    u.todo();
                    u.pintar(&mut m, f, &e);
                    assert!(l.b == m.b, "trozo {q} distinto {p:?} reloj {disf} {est:?}");
                }
            }
        }
        });
    });
    paso("estilos");
    if parte == "estilos" {
        return;
    }
    // tomar una app, moverla, soltarla y quitarla, en cada estilo y en la lista
    for (n, est, al, v0) in [("t6", [1, 0, 1, 1, 0, 0, 0], false, 1), ("t7", [2, 0, 1, 0, 3, 2, 0], false, 0), ("t8", [0, 0, 1, 0, 0, 0, 0], false, 0), ("t9", [3, 0, 1, 2, 0, 1, 0], true, 0)] {
        let (mut l, mut m) = (gfx::Lienzo::new(1280, 720), gfx::Lienzo::new(1280, 720));
        let mut u = clasico();
        u.nfondos = 17;
        u.por_uso = true;
        u.est = con(est, 2, v0);
        u.est[9] = 0;
        u.apps = vec![0, 7, 6, 3, 2, 5, 4];
        u.pintar(&mut l, f, &d);
        let mas = if al {
            u.p = P::Apps;
            u.f = 1;
            u.todo();
            Abajo
        } else {
            Der
        };
        u.tecla(if al { Ok } else { Largo }, &d);
        u.tecla(if al { Inicio } else { Arriba }, &d);
        if al {
            u.p = P::Apps;
            u.f = 1;
            u.tecla(Ok, &d);
        }
        assert!(u.toma && !u.por_uso && u.ed == 0);
        u.pintar(&mut l, f, &d);
        u.todo();
        u.pintar(&mut m, f, &d);
        assert!(l.b == m.b, "al tomar, distinto {n}");
        for _ in 0..2 {
            u.tecla(mas, &d);
            anda(&mut u, &mut l, f, &d, Some(&mut m));
        }
        assert_eq!((&u.apps[..], u.f), (&[7, 6, 0, 3, 2, 5, 4][..], 2 + al as usize));
        let mut o = std::fs::File::create(format!("{n}.ppm")).unwrap();
        o.write_all(b"P6 1280 720 255\n").unwrap();
        o.write_all(&l.b.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>()).unwrap();
        u.cambio = false;
        u.tecla(Ok, &d);
        assert!(!u.toma && u.cambio);
        let mut w = clasico();
        w.nfondos = 17;
        w.cargar(&u.conf());
        assert_eq!(w.apps, u.apps);
        // Largo la voltea; por detrás, arriba la pasa a mover y Menú la vuelve a voltear
        u.tecla(if al { Ok } else { Largo }, &d);
        if al {
            u.tecla(Menu, &d); // en la lista se toma para mover; Menú la voltea
        }
        for (k, hasta, vol) in [(Arriba, 0, false), (Menu, 256, true)] {
            u.tecla(k, &d);
            u.pintar(&mut l, f, &d);
            anda(&mut u, &mut l, f, &d, Some(&mut m));
            u.todo();
            u.pintar(&mut m, f, &d);
            assert!(l.b == m.b, "vuelta distinta {n}");
            assert_eq!((u.gira, u.toma, u.voltea, u.apps.len(), u.f), (hasta, true, vol, 7, 2 + al as usize))
        }
        let mut o = std::fs::File::create(format!("{n}q.ppm")).unwrap();
        o.write_all(b"P6 1280 720 255\n").unwrap();
        o.write_all(&l.b.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>()).unwrap();
        u.tecla(Atras, &d);
        assert_eq!((u.apps.len(), u.toma, u.gira), (7, false, 0));
        if al {
            u.p = P::Apps;
            u.f = 3
        }
        u.pintar(&mut l, f, &d);
        u.tecla(if al { Ok } else { Largo }, &d);
        if al {
            u.tecla(Menu, &d);
        }
        assert!(u.toma && u.voltea);
        u.tecla(Abajo, &d); // pide confirmación
        assert!(u.toma && u.voltea && u.confirma);
        u.tecla(Ok, &d); // confirma quitar
        assert_eq!((&u.apps[..], u.toma, u.gira), (&[7, 6, 3, 2, 5, 4][..], false, 0));
        u.agarra(0);
        assert_eq!((u.apps.last(), u.toma), (Some(&0), true));
        u.tecla(Inicio, &d);
        assert!(!u.toma && u.p == P::Inicio)
    }
    // tomas de los estilos
    for (n, est, bg, ac, p, f0) in [
        ("s1a", [1usize, 0, 1, 1, 0, 0, 0], 5usize, 0usize, P::Inicio, 2usize),
        ("s1b", [1, 1, 1, 1, 0, 0, 0], 3, 3, P::Inicio, 5),
        ("s1c", [1, 2, 1, 1, 0, 0, 0], 6, 1, P::Inicio, 4),
        ("s2a", [2, 0, 1, 0, 3, 2, 0], 6, 1, P::Inicio, 3),
        ("s2b", [2, 1, 1, 0, 3, 2, 0], 0, 0, P::Inicio, 1),
        ("s2c", [2, 2, 1, 0, 3, 2, 0], 2, 2, P::Inicio, 2),
        ("s3a", [3, 0, 1, 2, 0, 1, 0], 3, 0, P::Inicio, 4),
        ("s3b", [3, 1, 1, 2, 0, 1, 0], 5, 2, P::Inicio, 1),
        ("s3c", [3, 2, 1, 2, 0, 1, 0], 0, 3, P::Inicio, 0),
        ("s0a", [0, 0, 1, 0, 0, 0, 0], 3, 0, P::Inicio, 1),
        ("s0b", [0, 1, 1, 1, 0, 0, 0], 5, 1, P::Inicio, 1),
        ("s0c", [0, 2, 1, 0, 3, 1, 0], 6, 2, P::Inicio, 1),
        ("i1a", [1, 0, 1, 1, 0, 0, 0], 5, 0, P::Aspecto, 0),
        ("i1b", [1, 0, 1, 1, 0, 0, 0], 5, 0, P::Imagen, 1),
        ("i1c", [1, 0, 1, 1, 0, 0, 0], 5, 0, P::Reloj, 0),
        ("i1d", [1, 0, 1, 1, 0, 0, 0], 5, 0, P::Apps, 1),
        ("i2a", [2, 0, 1, 0, 3, 2, 0], 6, 1, P::Aspecto, 1),
        ("i2b", [2, 0, 1, 0, 3, 2, 0], 6, 1, P::Imagen, 1),
        ("i2c", [2, 0, 1, 0, 3, 2, 0], 6, 1, P::Reloj, 0),
        ("i2d", [2, 0, 1, 0, 3, 2, 0], 6, 1, P::Posicion, 1),
        ("i3a", [3, 0, 1, 2, 0, 1, 0], 3, 0, P::Aspecto, 0),
        ("i3b", [3, 0, 1, 2, 0, 1, 0], 3, 0, P::Imagen, 1),
        ("i3c", [3, 0, 1, 2, 0, 1, 0], 3, 0, P::Reloj, 0),
        ("i3d", [3, 0, 1, 2, 0, 1, 0], 3, 0, P::Red, 1),
        ("i0a", [0, 0, 1, 0, 0, 0, 0], 3, 0, P::Aspecto, 1),
        ("t1", [1, 0, 1, 1, 0, 0, 0], 5, 0, P::Inicio, 2),
        ("t2", [1, 2, 1, 1, 0, 0, 0], 3, 2, P::Inicio, 5),
        ("t3", [2, 0, 1, 0, 3, 2, 0], 6, 1, P::Inicio, 3),
        ("t4", [3, 1, 1, 2, 0, 1, 0], 0, 0, P::Inicio, 4),
        ("t5", [3, 0, 1, 2, 0, 1, 0], 3, 1, P::Apps, 3),
        ("p0", [0, 0, 0, 0, 0, 0, 0], 5, 0, P::Inicio, 6),
        ("p2", [0, 0, 2, 0, 0, 0, 0], 5, 0, P::Inicio, 1),
        ("p4", [1, 0, 1, 1, 0, 0, 0], 3, 0, P::Mover, 0),
        ("p5", [0, 0, 0, 0, 0, 0, 0], 6, 0, P::Mover, 2),
        ("v4", [1, 1, 0, 0, 0, 0, 0], 5, 0, P::Inicio, 2),
        ("v5", [2, 1, 1, 0, 3, 2, 0], 0, 0, P::Inicio, 2),
        ("v1", [1, 0, 1, 1, 0, 0, 0], 5, 0, P::Aspecto, 2),
        ("v2", [3, 0, 1, 2, 0, 1, 0], 0, 0, P::Inicio, 4),
        ("v3", [3, 0, 1, 2, 0, 1, 0], 0, 0, P::Inicio, 4),
        ("m1", [1, 0, 1, 1, 0, 0, 0], 5, 0, P::Mover, 0),
        ("m2", [2, 1, 1, 0, 3, 2, 0], 6, 1, P::Mover, 2),
        ("m3", [3, 0, 1, 2, 0, 1, 0], 3, 0, P::Mover, 1),
    ] {
        let mut u = clasico();
        u.nfondos = 17;
        u.pon_extras(extras.clone());
        u.apps = vec![0, 7, 8, 3, 9, 5, 4, 1];
        let v = [2, 0, 1, 3, 0, 0][n.strip_prefix('v').and_then(|x| x.parse().ok()).unwrap_or(0)];
        (u.est, u.fondo, u.acento, u.p, u.f) = (con(est, v, n.starts_with('t') as usize), bg, ac, p, f0);
        (u.est[9], u.est[10]) = (0, 0);
        if n == "p4" {
            u.tecla(CanalMenos, &d);
            u.tecla(CanalMenos, &d);
            assert!(u.reloj[1] == 2)
        }
        if n == "p5" {
            u.tecla(CanalMas, &d);
            assert!(u.est[2] == 1);
            u.tecla(CanalMenos, &d);
        }
        if n == "m1" {
            for k in [Izq; 14].iter().chain(&[Arriba, Arriba, Ok, Der, Der, Der, Ok, Ok]) {
                u.tecla(*k, &d);
            }
        }
        if n == "m2" {
            for k in [Arriba; 3] {
                u.tecla(k, &d);
            }
        }
        let mut l = gfx::Lienzo::new(1280, 720);
        u.pintar(&mut l, &fo(bg), &d);
        let mut o = std::fs::File::create(format!("{n}.ppm")).unwrap();
        o.write_all(b"P6 1280 720 255\n").unwrap();
        o.write_all(&l.b.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>()).unwrap();
    }
    paso("tomas");
    // segundos por trozos: igual que repintar todo
    std::thread::scope(|hilos| for parte in 0..8usize {
        let mut e = Vivo { v: d.v, hora: Some((14, 8)), fecha: "jueves 24 de diciembre".into(), ..Default::default() };
        hilos.spawn(move || for (p, k, hh) in
            (0..144usize).filter(move |k| k % 8 == parte).flat_map(|k| [(P::Reloj, k, (9, 37)), (P::Reposo, k, (23, 46)), (P::Inicio, k, (20, 48))])
        {
            e.hora = Some(hh);
            e.clima = Some(Clima { icono: ic::NUBE, ahora: 17, ciudad: "Tu ciudad".into(), dias: vec![] });
            let mut u = clasico();
            u.nfondos = 17;
            u.p = p;
            u.reloj = [k % 12, k / 12 % 3, k / 36 % 2, k / 72];
            u.fondo = k % 17;
            let f = fo(k % 17);
            let (mut l, mut m) = (gfx::Lienzo::new(1280, 720), gfx::Lienzo::new(1280, 720));
            e.seg = 11;
            u.pintar(&mut l, &f, &e);
            for s in [48, 0, 7, 11, 59] {
                e.seg = s;
                u.segundo(hh);
                u.pintar(&mut l, &f, &e);
                if k < 36 && s == 59 {
                    let mut o = std::fs::File::create(format!("r{k}{p:?}.ppm")).unwrap();
                    o.write_all(b"P6 1280 720 255\n").unwrap();
                    o.write_all(
                        &l.b.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect::<Vec<_>>(),
                    )
                    .unwrap();
                }
                let mut w = clasico();
                w.nfondos = 8;
                w.p = p;
                w.reloj = u.reloj;
                w.pintar(&mut m, &f, &e);
                assert!(l.b == m.b, "segundos {s}");
            }
        });
    });
    // hora, clima y Wi-Fi por trozos: igual que repintar todo, en cada pantalla
    {
        let mut e = Vivo { v: d.v, wifi: 80, red: "Mi casa".into(), ..Default::default() };
        e.arch = d.arch.clone();
        let cl = |a| Clima { icono: ic::NUBE, ahora: a, ciudad: "Tu ciudad".into(), dias: vec![] };
        for p in
            [P::Inicio, P::Reposo, P::Ajustes, P::Fuentes, P::Imagen, P::Red, P::Sistema, P::Apps, P::Usb, P::Panel]
        {
            let mut u = clasico();
            u.nfondos = 8;
            u.p = p;
            e.hora = None;
            e.fecha = String::new();
            e.clima = None;
            e.wifi = 0;
            let (mut l, mut m) = (gfx::Lienzo::new(1280, 720), gfx::Lienzo::new(1280, 720));
            u.pintar(&mut l, f, &e);
            for (h, k, w) in [
                (None, None, 80),
                (Some((9, 5)), None, 80),
                (Some((9, 5)), Some(26), 80),
                (Some((22, 48)), Some(-3), 80),
                (Some((22, 48)), Some(-3), 40),
                (Some((22, 48)), Some(-3), 0),
                (Some((10, 0)), Some(18), 90),
            ] {
                let (a, b, c) = (e.hora, e.clima.as_ref().map(|x| x.ahora), e.wifi);
                e.hora = h;
                e.fecha = if h.is_some() { "miércoles 23 de diciembre".into() } else { String::new() };
                e.clima = k.map(cl);
                e.wifi = w;
                u.vivo(a != h, b != k, c != w);
                u.pintar(&mut l, &f, &e);
                u.todo();
                u.pintar(&mut m, &f, &e);
                if p == P::Fuentes && c != w {
                    l.b = m.b.clone()
                }
                assert!(l.b == m.b, "trozo distinto {p:?} {h:?} {k:?} {w}");
            }
        }
    }
    let c = u.conf();
    let mut w = clasico();
    w.nfondos = 8;
    w.pon_extras(u.extra.clone());
    w.cargar(&c);
    assert!(w.conf() == c);
    w.cargar("v1 99 99 7\napps 9 9 x 2 2\nusos z");
    paso("trozos");
    println!("azar y guardado: bien");
}
