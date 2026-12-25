#![feature(asm_experimental_arch)]
#![no_std]
#![no_main]
extern crate alloc;
mod apm;
mod dfb;
mod gfx;
mod iconos;
mod nuevo;
mod reloj;
mod sis;
mod tv;
mod ui;
use alloc::string::ToString;
use nuevo::PAIS;
use alloc::{format, string::String, vec::Vec};
use core::ffi::*;
use core::sync::atomic::Ordering::SeqCst;
use dfb::hito;
use sis::*;
use ui::*;
extern "C" {
    fn system(c: *const c_char) -> c_int;
    fn _exit(c: c_int) -> !;
    fn setrlimit(r: c_int, l: *const [u32; 2]) -> c_int;
    fn prctl(o: c_int, ...) -> c_int;
    fn signal(n: c_int, f: unsafe extern "C" fn(c_int)) -> *mut c_void;
}
/// Señal fatal (memoria): se anota y se despide para no arrastrar a la TV.
unsafe extern "C" fn fatal(n: c_int) {
    hito(c"senal fatal", n);
    cierra_limpio(98)
}
const HUSO: i64 = -5 * 3600;
/// Entrada en la que queda la TV con el menú a la vista: HDMI 3, sin nada conectado. La TV guarda la última entrada y enciende en ella:
/// así no se ve ni un canal ni la imagen de la TV Box antes del menú. (Con la 34 guardada, su arranque abre un canal.)
const VACIA: i32 = 24;
/// Modo de imagen «Usuario»: el único en el que la TV acepta brillo, contraste, color y nitidez.
const USUARIO: i32 = 3;
/// Segundos del reloj de la TV y segundos encendida.
fn reloj_tv() -> i64 {
    unsafe {
        let mut t = [0i32; 2];
        syscall(4263, 0 as c_int, t.as_mut_ptr());
        t[0] as i64
    }
}
fn encendida() -> i64 {
    tv::leer(c"/proc/uptime")
        .and_then(|b| String::from_utf8_lossy(&b).split('.').next().and_then(|s| s.parse().ok()))
        .unwrap_or(0)
}
fn numero(p: &CStr) -> Option<i64> {
    tv::leer(p).and_then(|b| String::from_utf8_lossy(&b).trim().parse().ok())
}
fn desvio() -> (i64, i64) {
    tv::leer(c"/OAD/indice/reloj")
        .and_then(|b| {
            let t = String::from_utf8_lossy(&b).into_owned();
            let (a, n) = t.trim().split_once(' ')?;
            Some((a.parse().ok()?, n.parse().ok()?))
        })
        .unwrap_or((0, 0))
}
/// Anota qué queda a la vista, para el próximo encendido.
/// El menú está vivo, así que este encendido fue bueno aunque se apague pronto; y se anota en qué estaba ocupada la TV.
unsafe fn marca_apagado() {
    unlink(c"/Customer/arranque.n".as_ptr());
    unlink(c"/Customer/comun.n".as_ptr());
    unlink(c"/Customer/entrada.n".as_ptr());
    unlink(c"/OAD/indice/intento".as_ptr());
    system(c"(P=`pidof autorun`; F=/OAD/indice/apagado.log; echo == >>$F; for i in 1 2 3 4 5 6 7 8 9 10; do echo \"`cut -d' ' -f1 /proc/uptime` `sed 's/.*) //' /proc/$P/stat | cut -c1` `cat /proc/$P/wchan` `pidof MstarLauncher indice dialserver appmgr | tr ' ' ,` `tail -n 1 /tmp/indice.log`\" >>$F; sync; usleep 500000; done) 2>&1 &".as_ptr());
}
const TRABADA: &str = "La TV Box no contesta. Desenchúfala 10 segundos y vuelve a probar";
const APAGADA: &str = "No encuentro la TV Box en el Wi-Fi. Enciéndela y prueba otra vez";
unsafe fn conecta_caja() {
    unlink(c"/tmp/caja.fin".as_ptr());
    unlink(c"/tmp/caja.sal".as_ptr());
    system(c"sh /OAD/indice/yt.sh mando &".as_ptr());
}
unsafe fn recuerda(n: i32) {
    hito(c"recuerdo para el encendido", n);
    tv::guardar(c"/OAD/indice/ultimo", c"/OAD/indice/ultimo.n", if n == 1 { b"1" } else { b"0" });
    system(c"sync &".as_ptr());
}
/// Reloj propio de la TV: cuenta segundos aunque esté apagada, pero nadie lo pone en hora. No se toca: se guarda cuánto le falta
/// para la hora real («diferencia contador») y así cada encendido sabe la hora sin red. Si la TV se desenchufa, el contador
/// empieza de nuevo; se nota porque va por detrás del último visto, y entonces se espera a la red una vez.
fn contador() -> Option<i64> {
    numero(c"/tmp/indice.rtc0").map(|a| a + encendida())
}
fn propio() -> Option<i64> {
    let b = tv::leer(c"/OAD/indice/reloj2")?;
    let t = String::from_utf8_lossy(&b).into_owned();
    let (d, u) = t.trim().split_once(' ')?;
    let (d, u): (i64, i64) = (d.parse().ok()?, u.parse().ok()?);
    let c = contador()?;
    if c > u && c + d > 1780000000 {
        Some(c + d)
    } else {
        None
    }
}
fn local() -> Option<i64> {
    numero(c"/tmp/indice.hora").map(|b| b + encendida())
}
/// Clima sin red: la hora que toca del pronóstico de 7 días guardado.
unsafe fn clima_guardado() {
    if let (Some(t), Some(b)) = (local(), tv::leer(c"/OAD/indice/clima7")) {
        if let Some(s) = tv::de_semana(&String::from_utf8_lossy(&b), t) {
            hito(
                c"clima del pronostico guardado",
                tv::guardar(c"/tmp/indice.clima", c"/tmp/indice.c2", s.as_bytes()) as c_int,
            );
        }
    }
}
/// Hora: la del encabezado de cualquier respuesta de internet, más el huso de la ciudad.
/// La primera vez de cada encendido anota cuánto se desvía el reloj de la TV: «desvío veces». Solo se usa si se repite.
unsafe fn pon_hora(r: &[u8], huso: i64) {
    if let Some(t) = tv::hora_http(r) {
        if access(c"/tmp/indice.desvio".as_ptr(), 0) != 0 {
            let c = reloj_tv();
            tv::guardar(c"/tmp/indice.desvio", c"/tmp/indice.d1", b"1");
            if c > 1780000000 {
                let (a, n) = desvio();
                let v = t - c;
                let n = if n > 0 && (a - v).abs() < 120 { (n + 1).min(9) } else { 1 };
                hito(c"desvio del reloj, s", v as c_int);
                tv::guardar(c"/OAD/indice/reloj", c"/OAD/indice/reloj.n", format!("{v} {n}").as_bytes());
            }
        }
        if let Some(c) = contador() {
            if access(c"/tmp/indice.rel2".as_ptr(), 0) != 0 {
                hito(c"reloj propio, error s", propio().map_or(-1, |p| (p - t).unsigned_abs().min(999999) as c_int));
                if tv::guardar(c"/OAD/indice/reloj2", c"/OAD/indice/reloj2.n", format!("{} {c}", t - c).as_bytes()) {
                    tv::guardar(c"/tmp/indice.rel2", c"/tmp/indice.rel3", b"1");
                }
            }
        }
        let s = format!("{}", t + huso - encendida());
        hito(c"hora guardada", tv::guardar(c"/tmp/indice.hora", c"/tmp/indice.h1", s.as_bytes()) as c_int);
    } else {
        hito(c"sin hora de internet", 0)
    }
}
/// Proceso auxiliar: red, hora y clima, cada uno por su lado para que ninguno espere a otro. Escribe archivos en /tmp y termina.
unsafe fn auxiliar(solo_hora: bool) -> ! {
    alarm(25);
    let huso = numero(c"/OAD/indice/huso").unwrap_or(HUSO);
    if solo_hora {
        let r = tv::http("api.open-meteo.com", "/").unwrap_or_default();
        pon_hora(&r, huso);
        exit(0)
    }
    system(c"(wpa_cli -iwlan0 status 2>/dev/null | sed -n 's/^ssid=//p' > /tmp/indice.r1; ifconfig wlan0 | sed -n 's/.*inet addr:\\([0-9.]*\\).*/\\1/p' >> /tmp/indice.r1; mv /tmp/indice.r1 /tmp/indice.red) & /OAD/indice/indice N h &".as_ptr());
    // /OAD/indice/ciudad: «Nombre|latitud|longitud»
    let c = tv::leer(c"/OAD/indice/ciudad").map(|b| String::from_utf8_lossy(&b).trim().into()).unwrap_or(String::new());
    let q: Vec<&str> = c.split('|').collect();
    if q.len() != 3 {
        exit(0)
    }
    let ruta=format!("/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code&daily=weather_code,temperature_2m_max&hourly=temperature_2m,weather_code&timezone=auto&forecast_days=7",q[1],q[2]);
    let r = tv::http("api.open-meteo.com", &ruta).unwrap_or_default();
    if let Some((s, h)) = tv::clima(&r, q[0]) {
        hito(c"clima guardado", tv::guardar(c"/tmp/indice.clima", c"/tmp/indice.c1", s.as_bytes()) as c_int);
        if h != huso {
            tv::guardar(c"/OAD/indice/huso", c"/OAD/indice/huso.n", format!("{h}").as_bytes());
            pon_hora(&r, h);
        }
        // copia para el próximo encendido; con la hora de internet para saber si sigue siendo reciente
        // el pronóstico de la semana se renueva cada 6 horas como mucho, para no gastar la memoria de la TV
        if let (Some(t), Some(s)) = (tv::hora_http(&r), tv::semana(&r, q[0])) {
            let v = tv::leer(c"/OAD/indice/clima7")
                .and_then(|b| String::from_utf8_lossy(&b).lines().nth(3).and_then(|x| x.parse::<i64>().ok()))
                .unwrap_or(0);
            if (t - v).abs() > 21600 {
                hito(
                    c"pronostico de la semana",
                    tv::guardar(c"/OAD/indice/clima7", c"/OAD/indice/clima7.n", format!("{s}{t}\n").as_bytes())
                        as c_int,
                );
            }
        }
        if let Some(t) = tv::hora_http(&r) {
            tv::guardar(c"/OAD/indice/clima", c"/OAD/indice/clima.n", format!("{t}\n{s}").as_bytes());
        }
    } else {
        hito(c"clima no entendido", r.len() as c_int);
        clima_guardado()
    }
    if tv::hora_http(&r).is_some() {
        system(c"rdate -s rdate.cpanel.net >/dev/null 2>&1".as_ptr());
    } // la TV enciende en 1970
    exit(0)
}
/// Texto entre comillas simples para la consola, aunque el nombre del archivo traiga comillas.
fn comillas(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
/// La carpeta DLNA va primero: trae la versión del decodificador que TCL hizo para programas aparte.
const GST:&str="LD_LIBRARY_PATH=/vendor/lib/DLNA:/vendor/lib:/vendor/lib/utopia:/vendor/lib/gstreamer-0.10:/config GST_PLUGIN_PATH=/vendor/lib/gstreamer-0.10 GST_REGISTRY=/tmp/toca.reg GST_REGISTRY_FORK=no HOME=/tmp ";
fn consola(s: String) {
    let mut s = s;
    s.push('\0');
    unsafe {
        system(s.as_ptr() as *const c_char);
    }
}
/// Proceso auxiliar: buscar redes tarda unos segundos.
unsafe fn buscar() -> ! {
    alarm(20);
    system(c"wpa_cli -iwlan0 scan >/dev/null 2>&1; sleep 5; wpa_cli -iwlan0 scan_results > /tmp/indice.rd1 2>/dev/null; mv /tmp/indice.rd1 /tmp/indice.redes".as_ptr());
    exit(0)
}
/// Proceso aparte, sin conexión con el administrador de apps. Si una web se come la memoria, el programa
/// de TV se ahoga y la TV se apaga: aquí se cierra la web antes de llegar a eso.
unsafe fn vigilante() -> ! {
    mlockall(3);
    let mut poca = 0;
    loop {
        usleep(1000000);
        let q = tv::queda();
        if q > 0 && q < 48 {
            poca += 1
        } else {
            poca = 0
        }
        if poca >= 3 {
            poca = 0;
            hito(c"poca memoria, cierro la web", q);
            system(c": >/tmp/indice.aviso; for p in `ps | grep -E '/MstarLauncher|opera-tv-browser|gogiopera' | grep -v grep | awk '{print $1}'`; do kill -9 $p; done".as_ptr());
            usleep(5000000);
        }
    }
}
/// Pide al motor web de la TV que abra "NOMBRE^dirección". No pasa por el administrador de apps.
unsafe fn web(o: &CStr) -> c_int {
    let h = dlopen(c"libWebAppMgr.so".as_ptr(), 2);
    if h.is_null() {
        hito(c"no carga WebAppMgr", 0);
        return 2;
    }
    let p = dlsym(h, c"WebAppMgr_SendCommand".as_ptr());
    if p.is_null() {
        return 3;
    }
    let f: extern "C" fn(c_int, *const c_char) -> c_int = core::mem::transmute(p);
    let r = f(3, o.as_ptr());
    hito(c"orden web", r);
    if r < 0 {
        4
    } else {
        0
    }
}
/// Abre una foto, video o canción con su ayudante.
/// Pide al reproductor que termine y espera a que suelte el video; a los 6 s ya no se le espera más.
const SUELTA: &str = "killall toca 2>/dev/null; n=0; while pidof toca >/dev/null && [ $n -lt 60 ]; do n=$((n+1)); usleep 100000; done; killall -9 toca 2>/dev/null;";
const LIBRE: &CStr = c"/tmp/toca.libre";
/// Cierra el reproductor. Mientras no exista `LIBRE` no se puede cambiar la entrada: si se cambia con el video a medio soltar, el programa de la TV aborta y la TV se apaga.
fn cierra_toca() -> i32 {
    unlink_libre();
    consola(format!("echo 0 >/tmp/toca.id; ({SUELTA} usleep 1000000; : >/tmp/toca.libre) &"));
    ms().max(1)
}
fn unlink_libre() {
    unsafe {
        unlink(LIBRE.as_ptr());
    }
}
/// ¿Se puede ya cambiar de entrada? `s`: cuándo se cerró el reproductor, 0 si no hay nada pendiente.
fn libre(s: i32) -> bool {
    s == 0 || unsafe { access(LIBRE.as_ptr(), 0) == 0 } || ms() - s > 12000
}
/// Lo mismo, esperando: solo cuando se pide otra fuente justo después de salir de un canal.
fn espera_libre(s: i32) {
    while !libre(s) {
        unsafe {
            usleep(100000);
        }
    }
}
fn abre_arch(base: &str, d: &mut Vivo, dires: &[String]) {
    if d.cat == CANALES {
        anota(d);
        d.suena = dires.get(d.viendo).cloned().unwrap_or_default()
    }
    let a = &d.arch[d.viendo];
    let canal = if d.cat == CANALES { dires.get(d.viendo) } else { None };
    let r = if let Some(u) = canal { comillas(u) } else { comillas(&format!("{base}{}{}/{}", if d.dir.is_empty() { "" } else { "/" }, d.dir, a.n)) };
    if a.t == 1 {
        consola(format!("rm -f /tmp/foto.mal /tmp/foto.565; (LD_LIBRARY_PATH=/vendor/lib /OAD/indice/foto {r} /tmp/foto.565 >/tmp/foto.log 2>&1 || : >/tmp/foto.mal) &"))
    } else {
        // cada apertura lleva su número: si mientras espera se pide otro canal o se sale, esta ya no arranca nada
        let n = ms();
        unlink_libre();
        consola(format!("echo {n} >/tmp/toca.id; ({SUELTA} [ \"`cat /tmp/toca.id`\" = {n} ] || exit; rm -f /tmp/toca.est /tmp/toca.fin; {GST}/OAD/indice/toca {r} >/tmp/toca.log 2>&1 || {{ [ \"`cat /tmp/toca.id`\" = {n} ] && echo 1 >/tmp/toca.fin; }}) &"))
    }
}
/// Lista de canales que trae la TV; ver `ui::paises`.
fn lista() -> String {
    let (t, m) = (tv::leer(c"/OAD/indice/canales").unwrap_or_default(), tv::leer(PROPIOS).unwrap_or_default());
    let f = tv::leer(FAVS).unwrap_or_default();
    con_favoritos(junta(&String::from_utf8_lossy(&t), &String::from_utf8_lossy(&m)), &String::from_utf8_lossy(&f))
}
/// Canales que añadió quien usa la TV; aparte, para que una lista nueva no los borre.
const FAVS: &CStr = c"/OAD/indice/favoritos";
const PROPIOS: &CStr = c"/OAD/indice/mios";
/// Último canal que se vio de verdad: «grupo» y «dirección», una por línea.
const ULTIMO: &CStr = c"/OAD/indice/canal";
/// Primera pantalla de Archivos: los tres tipos; vacía si no hay memoria conectada.
fn raiz_cat(d: &mut Vivo) {
    d.cat = 1;
    d.dir.clear();
    d.arch = ["Fotos", "Videos", "Música"].iter().map(|n| Arch { n: (*n).into(), t: 0 }).collect();
}
fn categorias(todo: &mut Vec<Arch>, ruta: &mut String, d: &mut Vivo) {
    let (v, corto) = tv::todos(ruta);
    *todo = v;
    d.parcial = corto;
    for i in 0..3 {
        d.cuenta[i] = todo.iter().filter(|a| a.t as usize == i + 1).count();
    }
    raiz_cat(d);
    if ruta.is_empty() {
        d.arch.clear()
    }
}
fn hay_foto(i: usize) -> bool {
    let n = format!("/OAD/indice/fondos/{i}.565\0");
    unsafe { access(n.as_ptr() as *const c_char, 4) == 0 }
}
fn foto(i: usize) -> Vec<u16> {
    let mut n = format!("/OAD/indice/fondos/{i}.565\0");
    let r = tv::leer(CStr::from_bytes_with_nul(n.as_bytes()).unwrap())
        .or_else(|| {
            n = format!("/tmp/fondos/{i}.565\0");
            tv::leer(CStr::from_bytes_with_nul(n.as_bytes()).unwrap())
        })
        .unwrap_or_default();
    r.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect()
}
/// Las apps que la TV Box dijo tener la última vez.
fn lee_extras() -> Vec<Extra> {
    extras(&String::from_utf8_lossy(&tv::leer(c"/OAD/indice/apps.caja").unwrap_or_default()))
}
fn guarda_conf(u: &mut Ui) {
    u.cambio = false;
    hito(c"guardar", tv::guardar(c"/OAD/indice/conf", c"/OAD/indice/conf.n", u.conf().as_bytes()) as c_int);
}
fn tecla(k: u32) -> Option<K> {
    Some(match k & 0xffff {
        0x70a6 => K::Arriba,
        0x70a7 => K::Abajo,
        0x70a9 => K::Izq,
        0x70a8 => K::Der,
        0x700b => K::Ok,
        0x70d8 | 0x70f9 => K::Atras,
        0x70ea => K::Ok,
        0x70e3 | 0x70ac => K::Der,
        0x70e2 | 0x7045 => K::Izq,
        0x70c4 | 0x7015 => K::Inicio,
        0x70f7 => K::Menu,
        0x7033 | 0x7067 => K::Largo, // el botón @ (sin navegador aquí) edita: voltea la app; manda ambos códigos alternando
        0x70d2 => K::CanalMas,
        0x70d3 => K::CanalMenos,
        _ => return None,
    })
}
#[no_mangle]
unsafe extern "C" fn principal(c: c_int, v: *const *const c_char) -> c_int {
    // en esta TV el volcado de un programa caído la deja colgada y se reinicia: nunca se hace
    setrlimit(4, &[0, 0]);
    prctl(4, 0 as c_int);
    for n in [4, 6, 8, 10, 11] {
        signal(n, fatal);
    }
    let modo = if c > 1 { *(*v.add(1)) as u8 } else { 0 };
    if modo == b'N' {
        auxiliar(c > 2)
    }
    if modo == b'R' {
        buscar()
    }
    if modo == b'W' && c > 2 {
        exit(web(CStr::from_ptr(*v.add(2))))
    }
    if modo == b'V' {
        vigilante()
    }
    if modo == b'F' {
        let t = tv::Tv::abrir();
        let a = t.get(12);
        hito(c"formato ahora", a);
        if c > 2 {
            for x in [1, 2, 3, 5, a] {
                let r = t.set(V::Formato, x);
                usleep(700000);
                printf(c"F pongo %d r=%d leo %d\n".as_ptr(), x, r, t.get(12));
            }
        }
        exit(0)
    }
    if modo == b'Q' {
        let t = tv::Tv::abrir();
        for i in 0..NV {
            if i >= 11 {
                continue;
            }
            let v: V = core::mem::transmute(i as u8);
            let a = t.get(i);
            let b = if a >= 50 { a - 7 } else { a + 7 };
            let b = if matches!(v, V::ModoImagen | V::ModoSonido) {
                (a + 1) % 3
            } else if v == V::Mudo {
                a
            } else {
                b
            };
            let r = t.set(v, b);
            let c = t.get(i);
            let z = t.set(v, a);
            let e = t.get(i);
            printf(c"Q %d: %d ->%d r=%d queda %d; vuelve r=%d %d\n".as_ptr(), i as c_int, a, b, r, c, z, e);
            fflush(core::ptr::null_mut());
        }
        exit(0)
    }
    // diagnóstico: «X ajuste valor» fija un valor y lo relee; «X ajuste» solo lee
    if modo == b'X' && c > 2 {
        let num = |i: usize| String::from_utf8_lossy(CStr::from_ptr(*v.add(i)).to_bytes()).parse::<i32>().unwrap_or(-1);
        let i = num(2);
        if !(0..NV as i32).contains(&i) {
            exit(1)
        }
        let t = tv::Tv::abrir();
        let r = if c > 3 { t.set(core::mem::transmute(i as u8), num(3)) } else { 0 };
        printf(c"X %d r=%d leo %d\n".as_ptr(), i, r, t.get(i as usize));
        exit(0)
    }
    // diagnóstico: «Y» dice la entrada actual; «Y número» la cambia
    if modo == b'Y' {
        let t = tv::Tv::abrir();
        if c > 2 {
            t.entrada(String::from_utf8_lossy(CStr::from_ptr(*v.add(2)).to_bytes()).parse().unwrap_or(23));
        }
        let mut d = Vivo::default();
        t.fuente(&mut d);
        printf(c"Y %d senal %d\n".as_ptr(), d.fuente, d.senal);
        exit(0)
    }
    // diagnóstico: valores de imagen por defecto, lo mismo que el botón del menú
    if modo == b'D' {
        let bien = tv::Tv::abrir().fabrica();
        printf(c"D %d\n".as_ptr(), bien as c_int);
        exit(if bien { 0 } else { 1 })
    }
    if modo == b'K' && c > 2 {
        let mut n = 0;
        for x in CStr::from_ptr(*v.add(2)).to_bytes() {
            n = n * 16 + (*x as char).to_digit(16).unwrap_or(0)
        }
        // tecla del control enviada al programa de la TV: suceso DirectFB de 72 bytes (pulsar y soltar)
        let _ = tv::Tv::abrir();
        let h = dlopen(c"libSNApi.so".as_ptr(), 2);
        let f = dlsym(h, c"TVApi_TransferRemoteKey".as_ptr());
        if f.is_null() {
            hito(c"sin tecla", 0);
            _exit(1)
        }
        let f: extern "C" fn(c_int, *mut u8) -> c_int = core::mem::transmute(f);
        let mut e = [0u32; 18];
        e[0] = 1;
        e[3] = 0x38;
        e[8] = n;
        e[1] = 1;
        let r = f(72, e.as_mut_ptr() as *mut u8);
        usleep(60000);
        e[1] = 2;
        let q = f(72, e.as_mut_ptr() as *mut u8);
        hito(c"tecla", r);
        hito(c"tecla fuera", q);
        _exit(0)
    }
    if modo == b'P' {
        let f = dlsym(
            core::ptr::null_mut(),
            c"_ZN19MSrv_Control_common14SetInputSourceE22MAPI_INPUT_SOURCE_TYPEhhh15MAPI_SCALER_WINh".as_ptr(),
        );
        let g = dlsym(
            core::ptr::null_mut(),
            c"_ZN16MSrv_Control_DVB17SetInputSourceCmdE22MAPI_INPUT_SOURCE_TYPEh15MAPI_SCALER_WIN".as_ptr(),
        );
        if f.is_null() || g.is_null() {
            exit(3)
        }
        let f: extern "C" fn(*mut c_void, c_int, c_int, c_int, c_int, c_int, c_int) -> c_int = core::mem::transmute(f);
        let g: extern "C" fn(*mut c_void, c_int, c_int, c_int) -> c_int = core::mem::transmute(g);
        let z = core::ptr::null_mut();
        hito(c"r", f(z, 28, 1, 0, 1, 0, 1));
        hito(c"r", g(z, 23, 1, 0));
        exit(0)
    }
    if modo == b'S' {
        let t = tv::Tv::abrir();
        let mut d = Vivo::default();
        t.fuente(&mut d);
        hito(c"entrada antes", d.fuente);
        if c > 2 {
            let m = ms();
            hito(
                c"cambio",
                t.entrada(match CStr::from_ptr(*v.add(2)).to_bytes() {
                    b"23" => 23,
                    _ => 34,
                }),
            );
            hito(c"ms", ms() - m);
            t.fuente(&mut d);
            hito(c"entrada despues", d.fuente);
        }
        exit(0)
    }
    if modo != b'A' && modo != b'B' {
        exit(9)
    } // nunca unirse al administrador por una orden desconocida
      // PRUEBA: con segundo argumento se cierra solo a los N segundos
    let lim = if c > 2 {
        let q = *v.add(2) as *const u8;
        (*q - b'0') as i32 * 10 + (*q.add(1) - b'0') as i32
    } else {
        0
    };
    if lim > 0 {
        alarm(lim as c_uint + 10);
    }
    if modo == b'A' {
        system(c"sh /OAD/indice/sincirculo.sh >/tmp/sincirculo.log 2>&1 &".as_ptr());
    }
    let a = match apm::Apm::unir() {
        Ok(a) => a,
        Err(e) => {
            hito(c"APM_Join", e);
            exit(2)
        }
    };
    hito(c"APM_Join", 0);
    // Quien se une al administrador de apps SIEMPRE debe despedirse (salir): si no, él falla y se apaga la TV.
    let mut u = Ui::new();
    let mut n = 0;
    while n < 20 && hay_foto(n) {
        n += 1
    }
    u.nfondos = n.max(1);
    // antes que lo guardado, que las nombra
    u.extra = lee_extras();
    u.usos.resize(NA + u.extra.len(), 0);
    if let Some(b) = tv::leer(c"/OAD/indice/conf") {
        u.cargar(&String::from_utf8_lossy(&b))
    }
    let habla = modo != b'B';
    let mut d = Vivo::default();
    d.v = [i32::MIN; NV];
    d.fuente = -1;
    d.senal = -1;
    d.usb = -1;
    let mut fo = foto(u.fondo);
    hito(c"fondos", n as c_int);
    // lo último sabido se enseña desde el primer cuadro: el clima solo si es de hace menos de 3 h; internet lo corrige después
    {
        let (de, ve) = desvio();
        let c = reloj_tv();
        hito(c"reloj de la TV", c as c_int);
        if c < 1780000000 && access(c"/tmp/indice.rtc0".as_ptr(), 0) != 0 {
            tv::guardar(c"/tmp/indice.rtc0", c"/tmp/indice.rt", format!("{}", c - encendida()).as_bytes());
        }
        let suyo = propio();
        if suyo.is_none() {
            hito(c"reloj propio sin hora todavia", unlink(c"/OAD/indice/reloj2".as_ptr()));
        }
        if let Some(r) = suyo.or(if c > 1780000000 && ve >= 2 { Some(c + de) } else { None }) {
            let hu = numero(c"/OAD/indice/huso").unwrap_or(HUSO);
            if tv::leer(c"/tmp/indice.hora").is_none() {
                hito(
                    c"hora del reloj de la TV",
                    tv::guardar(c"/tmp/indice.hora", c"/tmp/indice.h1", format!("{}", r + hu - encendida()).as_bytes())
                        as c_int,
                );
            }
            if tv::leer(c"/tmp/indice.clima").is_none() {
                if let Some(b) = tv::leer(c"/OAD/indice/clima") {
                    let t = String::from_utf8_lossy(&b);
                    if let Some((x, q)) = t.split_once('\n') {
                        let e = x.parse::<i64>().map_or(-1, |x| r - x);
                        if (0..10800).contains(&e) {
                            hito(
                                c"clima reciente",
                                tv::guardar(c"/tmp/indice.clima", c"/tmp/indice.c1", q.as_bytes()) as c_int,
                            );
                        }
                    }
                }
            }
            if tv::leer(c"/tmp/indice.clima").is_none() {
                clima_guardado()
            }
        }
    }
    let t = tv::Tv::abrir();
    t.sistema(&mut d);
    let mut l = gfx::Lienzo::new(1280, 720);
    u.pintar(&mut l, &fo, &d);
    // el menú ya está dibujado: se muestra en cuanto la TV tiene lista su pantalla
    hito(c"menu dibujado", 0);
    while ms() < 13000 && !tv::pantalla_lista() {
        usleep(50000);
    }
    hito(c"pantalla de la TV lista", 0);
    let mut p = match dfb::Pantalla::abrir() {
        Ok(p) => p,
        Err(e) => {
            hito(e.0, e.1);
            a.salir();
            exit(1)
        }
    };
    p.copiar(&l, (0, 0, 1280, 720));
    let mut repasa = 0;
    // /OAD/indice/ultimo: qué había a la vista al apagar. 1 = el menú; 0 = un canal o un HDMI, y entonces la TV enciende ahí sin que el menú se ponga encima
    let mut ultimo = numero(c"/OAD/indice/ultimo").unwrap_or(-1);
    let mut lejos = 0;
    let mut fuera = habla && ultimo == 0 && ms() < 40000 && access(c"/tmp/indice.listo".as_ptr(), 0) != 0;
    let mut callado = fuera;
    hito(c"enciendo fuera del menu", fuera as c_int);
    if !fuera {
        p.de_golpe();
    }
    tv::guardar(c"/tmp/indice.listo", c"/tmp/indice.listo.n", b"1");
    hito(c"primera pantalla", 0);
    if habla && unlink(c"/Customer/comun.n".as_ptr()) == 0 {
        system(c"sync &".as_ptr());
    } // con esta marca se retira el logo TCL
    let (mut con, mut ruta) = (false, 0);
    let mut aviso = 0;
    let mut abierta = 0;
    let (mut cedida, mut otra, mut vuelta, mut mira, mut antes) = (false, false, 0, 0, [0u8; 64]);
    let t0 = ms();
    let (mut foco, mut reloj, mut leido, mut guarda, mut red, mut busca) = (-1, ms(), false, 0, ms(), 0);
    let mut sano = false;
    let (mut pedido, mut tk, mut callo) = (false, -9000, 0);
    let mut quieta = false;
    let mut suelta = 0i32;
    let (mut ruta_usb, mut foto_t, mut toco, mut barra, mut pide_panel) = (String::new(), 0, false, 0, 0);
    let mut tnf = 0;
    let mut tap = 0; // botón rojo visto por infrarrojo
    let mut casita = 0;
    let mut todo_usb: Vec<Arch> = Vec::new();
    let mut dires: Vec<String> = Vec::new();
    let mut lis = String::new();
    let (mut caidas, mut pasa) = (0, false);
    // apps de la TV Box: se pregunta al encender, al volver de ella y al entrar en Organizar
    let (mut pregunta, mut tapps, mut fue) = (true, 0, false);
    let mut sigue: Option<usize> = None;
    let mut prueba = 0;
    let mut tabre = -1000;
    // último aviso del OK, y si sigue apretado
    let (mut tok, mut baja) = (-1000, false);
    let mut quita: Option<usize> = None;
    let mut tquita = 0;
    let mut visto = 0usize;
    let mut mira_usb = 0;
    let mut renueva = ms();
    let mut al_dia = false;
    let (mut pw, mut nw) = (d.wifi, 0);
    let (mut caja, mut tcaja) = (0, 0);
    let (mut control, mut tcon, mut tred) = (false, 0, 0);
    // la TV encendió en la entrada de la caja y todavía no se sabe si la caja contesta
    let (mut espera_caja, mut trabada) = (false, false);
    let mut fallos = 0;
    let mut sinred = ms(); // control: se ve la TV Box y las teclas van para ella
                           // caja: 1 abriendo YouTube en la TV Box, 2 a la vista
                           // si la TV enciende en el HDMI de la caja, las teclas son de la caja desde el principio; la conexión se hace en cuanto haya Wi-Fi
    if fuera && tv::leer(c"/CustomerBackup/user_setting.bin").map_or(false, |b| b.get(16) == Some(&23)) {
        fuera = false;
        control = true;
        caja = 3;
        espera_caja = true;
        tcon = ms();
        abierta = ms().max(1);
        cedida = true;
        l = gfx::Lienzo::new(1, 1);
        fo = Vec::new();
        tv::guardar(c"/tmp/caja.fin", c"/tmp/caja.fin.n", b"0");
        hito(c"enciendo en la caja", 0);
    }
    while !apm::FIN.load(SeqCst) && (lim == 0 || ms() - t0 < lim * 1000) {
        p.esperar(if u.paso.is_some() || u.tic.is_some() || u.pasa.is_some() || u.tgira.is_some() { 1 } else { 200 });
        let g = apm::FOCO.load(SeqCst) as c_int;
        if control && g != 1 && ms() < 40000 {
            if ms() - mira > 400 {
                mira = ms();
                tcon = ms();
                if CStr::from_ptr(a.quien().as_ptr() as *const c_char).to_bytes() == b"SN" {
                    a.pedir_foco();
                }
            }
        } else if control && g != 1 && ms() - tcon > 1500 {
            control = false;
            tcon = ms() - 2500;
            hito(c"suelto el control de la caja", caja);
        }
        let g = if control { 0 } else { g };
        if fuera {
            if g == 1 && casita == 0 {
                if callado {
                    callado = false;
                    hito(c"dejo la pantalla a la TV", a.soltar_foco());
                }
                if ms() < 45000 {
                    continue;
                }
            }
            if !callado || casita != 0 || ms() > 30000 {
                fuera = false;
                callado = true;
                cedida = true;
                l = gfx::Lienzo::new(1, 1);
                fo = Vec::new();
            }
        }
        // la TV retira su logo casi a la vez: se repasa el dibujo por si lo pisa
        if repasa < 4 && ms() - t0 > [500, 1200, 2500, 5000][repasa] {
            repasa += 1;
            if g == 1 && p.visible() && l.w == 1280 {
                p.copiar(&l, (0, 0, 1280, 720));
                p.de_golpe();
            }
        }
        let panel = u.p == P::Panel;
        if habla && g == 1 && !panel {
            lejos = 0;
            if ultimo != 1 {
                ultimo = 1;
                recuerda(1)
            }
        } else if g != 1 && ultimo != 0 {
            if lejos == 0 {
                lejos = ms().max(1)
            } else if ms() - lejos > 6000 {
                lejos = ms();
                t.fuente(&mut d);
                if d.fuente != 34
                    && d.fuente >= 0
                    && (control || CStr::from_ptr(a.quien().as_ptr() as *const c_char).to_bytes() == b"SN")
                {
                    ultimo = 0;
                    recuerda(0)
                }
            }
        }
        if casita != 0 {
            if g == 1 {
                casita = 0
            } else if ms() - casita > 600 {
                casita = 0;
                let q = a.quien();
                let q = CStr::from_ptr(q.as_ptr() as *const c_char).to_bytes();
                if q == b"SN" || q.is_empty() {
                    hito(c"casita: pido la pantalla", a.pedir_foco())
                }
            }
        }
        if pide_panel != 0 && g != 1 && ms() - pide_panel > 2500 {
            pide_panel = 0;
            hito(c"no me dan la pantalla", 0);
            u.al_inicio()
        }
        if g != foco && g == 1 && panel {
            pide_panel = 0;
            foco = 1;
            hito(c"panel a la vista", d.fuente);
            if cedida {
                cedida = false;
                l = gfx::Lienzo::new(1280, 720)
            }
            u.todo();
            for r in u.pintar(&mut l, &fo, &d) {
                p.copiar(&l, r);
            }
            p.mostrar(true);
            leido = true;
            pedido = true;
        }
        if g != foco {
            if g != 1 && panel {
                u.al_inicio()
            }
            hito(c"foco", g);
            if g == 1 {
                if cedida {
                    cedida = false;
                    l = gfx::Lienzo::new(1280, 720);
                    fo = foto(u.fondo);
                    u.abre = None;
                    u.tecla(K::Inicio, &d);
                    u.todo();
                    for r in u.pintar(&mut l, &fo, &d) {
                        p.copiar(&l, r);
                    }
                }
                if foco != -1 {
                    abierta = 0;
                    otra = false;
                    vuelta = 0;
                    u.abre = None
                }
            }
            let pesada = abierta != 0 && u.abre.is_some();
            if (foco != -1 || g == 1) && !(g != 1 && pesada) {
                p.mostrar(g == 1)
            }
            foco = g;
            leido = false;
            pedido = false;
            if g == 1 {
                u.tecla(K::Inicio, &d);
                u.todo()
            }
        }
        if !sano && ms() - t0 > 40000 {
            sano = true;
            unlink(c"/Customer/arranque.n".as_ptr());
            unlink(c"/Customer/entrada.n".as_ptr());
            unlink(c"/Customer/comun.n".as_ptr());
            hito(c"sano", unlink(c"/OAD/indice/intento".as_ptr()));
            system(c"cd /OAD/indice; (tail -n 200 encendidos.log 2>/dev/null; echo ==; grep '^\\[' /tmp/indice.log; dmesg | grep 11Key | tail -n 6) > encendidos.n; mv encendidos.n encendidos.log; sync".as_ptr());
        }
        if !fuera && !cedida && ms() < 30000 && abierta == 0 && g != 1 && ms() - mira > 400 {
            mira = ms();
            if CStr::from_ptr(a.quien().as_ptr() as *const c_char).to_bytes() == b"SN" {
                hito(c"la TV tomo la pantalla, la recupero", a.pedir_foco())
            }
        }
        if g == 1 && aviso == 0 && access(c"/tmp/indice.aviso".as_ptr(), 0) == 0 {
            unlink(c"/tmp/indice.aviso".as_ptr());
            aviso = ms().max(1);
            u.aviso = "La app se cerró: la TV se quedaba sin memoria";
            u.todo()
        }
        if aviso != 0 && ms() - aviso > 9000 {
            aviso = 0;
            u.aviso = "";
            u.todo()
        }
        // app abierta: se devuelve la memoria del dibujo pero el launcher sigue vivo, para volver al instante
        if abierta != 0 && g != 1 && !cedida && ms() - abierta > (if u.abre.is_some() { 4000 } else { 1500 }) {
            cedida = true;
            p.mostrar(false);
            l = gfx::Lienzo::new(1, 1);
            fo = Vec::new();
            hito(c"cedo memoria", 0)
        }
        // si la app termina, la pantalla vuelve al programa de TV: ahí se pide el foco para mostrar el menú y no el canal
        if abierta != 0 && g != 1 && ms() - mira > 600 {
            mira = ms();
            let q = a.quien();
            let n = CStr::from_ptr(q.as_ptr() as *const c_char).to_bytes();
            if q != antes {
                antes = q;
                hito(CStr::from_ptr(q.as_ptr() as *const c_char), ms() - abierta)
            }
            if n.is_empty() || n == b"GO_UI_UPDATE" {
            } else if n != b"SN" {
                otra = true;
                vuelta = 0
            } else if otra {
                if vuelta == 0 {
                    vuelta = ms().max(1)
                } else if ms() - vuelta > 300 {
                    otra = false;
                    vuelta = 0;
                    hito(c"la app termino, vuelvo", a.pedir_foco())
                }
            }
        }
        // YouTube vive en la TV Box: se abre allá y solo se cambia al HDMI cuando ya está en pantalla
        // la TV puede llegar al HDMI de la caja sin pasar por el menú (al encender, o con el botón de fuentes): se conecta igual
        if habla
            && caja == 0
            && !control
            && !fuera
            && g != 1
            && !panel
            && pide_panel == 0
            && casita == 0
            && ms() > 20000
            && ms() > tcon + 4000
        {
            tcon = ms();
            if CStr::from_ptr(a.quien().as_ptr() as *const c_char).to_bytes() == b"SN" {
                t.fuente(&mut d);
                if d.fuente == 23 {
                    caja = 3;
                    abierta = ms().max(1);
                    hito(c"se ve la caja, me conecto", 0);
                    conecta_caja();
                }
            }
        }
        if (caja == 2 || caja == 3)
            && !control
            && g != 1
            && !panel
            && pide_panel == 0
            && casita == 0
            && abierta != 0
            && ms() - abierta > (if caja == 3 { 300 } else { 1500 })
            && ms() > tcon + 500
        {
            tcon = ms();
            if CStr::from_ptr(a.quien().as_ptr() as *const c_char).to_bytes() == b"SN" {
                t.fuente(&mut d);
                if d.fuente == 23 {
                    control = true;
                    hito(c"el control pasa a la caja", a.pedir_foco());
                }
            }
        }
        if espera_caja && (caja != 3 || !control) {
            espera_caja = false
        } else if espera_caja {
            // si la caja no contesta, su entrada se ve en negro: se vuelve al menú en vez de dejar la TV así
            let s = tv::leer(c"/tmp/caja.sal").unwrap_or_default();
            trabada |= s.starts_with(b"TRABADA");
            if s.starts_with(b"LISTO") {
                espera_caja = false
            } else if ms() > (if trabada { 32000 } else { 45000 }) {
                espera_caja = false;
                control = false;
                aviso = ms().max(1);
                u.aviso = if trabada { TRABADA } else { APAGADA };
                hito(c"la caja no contesta, vuelvo al menu", trabada as c_int);
            }
        }
        if caja == 1 {
            if u.abre.is_none() {
                caja = 0;
                hito(c"YouTube cancelado", 0);
                system(c"sh /OAD/indice/yt.sh fuera &".as_ptr());
            } else if tv::leer(c"/tmp/caja.sal").map_or(false, |b| String::from_utf8_lossy(&b).contains("LISTO")) {
                caja = 2;
                hito(c"app lista en la caja, ms", ms() - tcaja);
                u.abre = None;
                if u.cambio {
                    guarda_conf(&mut u)
                }
                tv::guardar(c"/tmp/indice.fuente", c"/tmp/indice.fuente.n", b"1");
                hito(c"paso al HDMI", a.orden(c"goui_setting_HDMI2"));
                a.soltar_foco();
                abierta = ms().max(1);
            } else if access(c"/tmp/caja.fin".as_ptr(), 0) == 0 || ms() - tcaja > (if tcaja < 90000 { 100000 } else { 45000 }) {
                caja = 0;
                hito(c"la caja no abrio la app", ms() - tcaja);
                u.abre = None;
                aviso = ms().max(1);
                let s = tv::leer(c"/tmp/caja.sal").unwrap_or_default();
                let s = String::from_utf8_lossy(&s);
                u.aviso = if s.contains("FALLO") {
                    "Esa app se cierra sola en tu TV Box. Prueba a reinstalarla"
                } else if s.contains("TRABADA") {
                    TRABADA
                } else {
                    APAGADA
                };
                u.todo()
            }
        } else if caja == 3 {
            if g == 1 && !panel && ms() - abierta > 3000 {
                caja = 0;
                system(c"sh /OAD/indice/yt.sh suelta &".as_ptr());
            }
            // se cortó: las flechas se quedan aquí (si se sueltan, abren el menú de formato de fábrica) y se reintenta
            else if control && access(c"/tmp/caja.fin".as_ptr(), 0) == 0 {
                if ms() - tred > (if fallos < 40 { 1500 } else { 4000 }) {
                    tred = ms();
                    fallos += 1;
                    t.fuente(&mut d);
                    if fallos % 20 == 1 {
                        hito(c"conecto con la caja, entrada", d.fuente);
                    }
                    if d.fuente == 23 {
                        if con || ms() > 60000 {
                            conecta_caja()
                        }
                    } else {
                        caja = 0;
                        fallos = 0;
                        a.soltar_foco();
                    }
                }
            } else if fallos > 0
                && access(c"/tmp/caja.sal".as_ptr(), 0) == 0
                && tv::leer(c"/tmp/caja.sal").map_or(false, |b| b.starts_with(b"LISTO"))
            {
                hito(c"la caja responde, intentos", fallos);
                fallos = 0;
            } else if access(c"/tmp/caja.fin".as_ptr(), 0) == 0 {
                // se cortó antes de tomar las flechas: se toman igual (arriba) y luego se reintenta; sueltas abren el menú de formato
                let toma = !control && g != 1 && !panel && pide_panel == 0 && casita == 0 && abierta != 0 && ms() - abierta < 5000;
                if toma {
                    t.fuente(&mut d)
                }
                if !toma || d.fuente != 23 {
                    caja = 0;
                    tcon = ms() - 2500;
                    hito(c"sin conexion con la caja", 0);
                    if control {
                        a.soltar_foco();
                    }
                }
            }
        } else if caja == 2 {
            if g == 1 && !panel && ms() - abierta > 3000 {
                caja = 0;
                hito(c"vuelve al menu, cierro YouTube", 0);
                system(c"sh /OAD/indice/yt.sh fuera &".as_ptr());
            } else if g != 1 && access(c"/tmp/caja.fin".as_ptr(), 0) == 0 {
                caja = 0;
                t.fuente(&mut d);
                hito(c"salio de YouTube, entrada", d.fuente);
                if control
                    && d.fuente == 23
                    && !tv::leer(c"/tmp/caja.sal").map_or(false, |b| String::from_utf8_lossy(&b).contains("SALIO"))
                {
                    caja = 3;
                    hito(c"fue un corte, sigo en la caja", 0)
                } else if control {
                    control = false
                } else if d.fuente == 23 && CStr::from_ptr(a.quien().as_ptr() as *const c_char).to_bytes() == b"SN" {
                    a.pedir_foco();
                }
            }
        }
        if g == 1 && !panel && caja != 1 && ms() - abierta > 8000 {
            abierta = 0;
            if u.abre.take().is_some() {
                u.todo()
            }
        }
        // botones Netflix y YouTube del control: los dos abren YouTube en la TV Box (la caja no tiene Widevine y Netflix la rechaza; pedido 24-12)
        for (i, arch, ord) in [
            (0usize, c"/tmp/indice.netflix", c"sh /OAD/indice/yt.sh abre youtube &"),
            (0, c"/tmp/indice.youtube", c"sh /OAD/indice/yt.sh abre youtube &"),
        ] {
            if ms() - tnf > 900 && access(arch.as_ptr(), 0) == 0 {
                tnf = ms();
                if control {
                    control = false
                } else if g != 1 {
                    hito(c"boton de app, pido pantalla", a.pedir_foco());
                } else if caja == 0 {
                    unlink(arch.as_ptr());
                    hito(c"boton de app", i as c_int);
                    if u.p != P::Inicio {
                        u.al_inicio()
                    }
                    if toco {
                        toco = false;
                        suelta = cierra_toca()
                    }
                    caja = 1;
                    tcaja = ms();
                    u.abre = Some(i);
                    u.todo();
                    unlink(c"/tmp/caja.sal".as_ptr());
                    unlink(c"/tmp/caja.fin".as_ptr());
                    system(ord.as_ptr());
                }
            }
        }
        if habla && ms() > 14500 {
            // versiones anteriores callaban el canal: si quedó en silencio por eso, se devuelve el sonido una vez
            // con el menú a la vista no hay canal detrás: la TV queda en HDMI 2, tapada, y así enciende la próxima vez. Al entrar en TV o en una fuente vuelve a sonar
            if g == 1 && !panel && !toco && libre(suelta) && abierta == 0 && caja == 0 && !quieta && u.sucio.is_empty() {
                suelta = 0;
                quieta = true;
                t.fuente(&mut d);
                if d.fuente != VACIA {
                    let m0 = ms();
                    hito(c"dejo la TV en HDMI 3, estaba en", d.fuente);
                    t.entrada(VACIA);
                    hito(c"tardo ms", ms() - m0);
                    t.fuente(&mut d);
                    hito(c"entrada ahora", d.fuente);
                    u.todo()
                }
                renueva = ms()
            }
            // sin señal la TV se apaga sola a los 15 min: cada 10 se pasa un momento por HDMI 2, tapado por el menú, para que no lo haga
            if g == 1
                && quieta
                && !panel
                && !toco
                && abierta == 0
                && caja == 0
                && ms() - renueva > 600000
                && ms() - tk > 5000
            {
                t.entrada(23);
                usleep(2500000);
                hito(c"renuevo la espera", t.entrada(VACIA));
                renueva = ms();
            }
            if g != 1 {
                quieta = false
            }
            if callo == 0 {
                callo = 2;
                if access(c"/OAD/indice/mudo".as_ptr(), 0) == 0 {
                    hito(c"devuelvo el sonido", t.set(V::Mudo, 0));
                    unlink(c"/OAD/indice/mudo".as_ptr());
                }
            }
        }
        // con la pantalla ya puesta se pregunta a la TV; cada paso deja marca por si alguno se cuelga
        // al encender la TV tarda hasta 7 s en contestar y congelaría el menú: se espera a que acabe de arrancar y a que nadie use el control
        let quieto = ms() - tk > 2500;
        if habla
            && g == 1
            && !toco
            && !leido
            && u.sucio.is_empty()
            && ms() > 14500
            && ((ms() > 30000 && quieto) || matches!(u.p, P::Ajustes | P::Imagen | P::Sonido | P::Fuentes))
        {
            leido = true;
            let m0 = ms();
            t.todo(&mut d);
            if callo == 1 {
                d.v[V::Mudo as usize] = 0
            }
            hito(c"leo ajustes, ms", ms() - m0);
            hito(c"entrada", d.fuente);
            u.todo()
        }
        if habla && g == 1 && !pedido && u.sucio.is_empty() && ms() > 32000 && quieto {
            pedido = true;
            let m0 = ms();
            a.orden(c"goui_getstatusbar");
            hito(c"pido estado, ms", ms() - m0);
        }
        // la TV atiende el botón rojo en su hilo principal, que al encender puede estar ocupado: si no reacciona, se le ordena por su servicio, sin red
        if tap > 0 && ms() - tap > 6000 {
            tap = 0
        } // solo se anota: nunca se da una segunda orden de apagado (24-12: la TV quedó sin luz)
        let mut ks: Vec<K> = Vec::new();
        while let Some((ty, k)) = p.evento() {
            let q = match tecla(k) {
                Some(q) => q,
                None => {
                    if ty == 1 && k & 0xffff == 0x70d5 && habla && tap == 0 {
                        tap = ms().max(1);
                        hito(c"boton de apagar", 0);
                        marca_apagado();
                    }
                    if ty == 1 && habla && matches!(k & 0xffff, 0x7010 | 0x7059) {
                        let n = k & 0xffff == 0x7010;
                        hito(c"tecla de app", (k & 0xffff) as c_int);
                        tv::guardar(
                            if n { c"/tmp/indice.netflix" } else { c"/tmp/indice.youtube" },
                            c"/tmp/indice.tec",
                            b"1",
                        );
                        continue;
                    }
                    if ty == 1 {
                        hito(c"tecla sin uso", (k & 0xffff) as c_int)
                    }
                    continue;
                }
            };
            // la casita también llega aquí mientras se ve otra cosa: si la TV no nos da la pantalla pronto, se pide
            if g != 1 && !control && q == K::Inicio && ty == 1 && casita == 0 {
                casita = ms().max(1)
            }
            if g != 1 && !control && q != K::Menu {
                continue;
            }
            if q == K::Ok {
                // mantenido no vale por varios; si el infrarrojo perdió el «soltar», pasado un momento es otra pulsación
                let sigue = ty == 1 && baja && ms() - tok < 700;
                (tok, baja) = (ms(), ty == 1);
                if sigue {
                    continue;
                }
            }
            if ty == 1 {
                ks.push(q)
            }
        }
        let va = caja > 1 || u.p == P::Apps;
        if va && !fue || !va && fue && u.p != P::Apps {
            pregunta = true
        }
        fue = va;
        if pregunta && con && caja == 0 && g == 1 && !toco && ms() > 40000 && (tapps == 0 || ms() - tapps > 15000) {
            pregunta = false;
            tapps = ms();
            unlink(c"/tmp/apps.fin".as_ptr());
            system(c"sh /OAD/indice/yt.sh apps &".as_ptr());
        }
        if tapps != 0 && access(c"/tmp/apps.fin".as_ptr(), 0) == 0 {
            let cambio = tv::leer(c"/tmp/apps.fin").map_or(false, |b| b.starts_with(b"1"));
            unlink(c"/tmp/apps.fin".as_ptr());
            if cambio {
                let nueva = u.pon_extras(lee_extras());
                hito(c"apps de la TV Box", u.extra.len() as c_int);
                if nueva {
                    aviso = ms().max(1);
                    u.aviso = "App nueva en la TV Box: ponla desde Organizar"
                }
            }
        }
        if pasa && !u.lado {
            pasa = false;
            if toco && d.cat == CANALES {
                ks.push(K::CanalMas)
            }
        }
        if access(c"/tmp/indice.mando".as_ptr(), 4) == 0 {
            if let Some(b) = tv::leer(c"/tmp/indice.mando") {
                unlink(c"/tmp/indice.mando".as_ptr());
                for c in b {
                    ks.push(match c {
                        b'a' => K::Arriba,
                        b'b' => K::Abajo,
                        b'i' => K::Izq,
                        b'd' => K::Der,
                        b'o' => K::Ok,
                        b'l' => K::Largo,
                        b'v' => K::Atras,
                        b'n' => {
                            if g != 1 {
                                casita = ms().max(1)
                            }
                            K::Inicio
                        }
                        b'm' => K::Menu,
                        _ => continue,
                    })
                }
            }
        }
        if !ks.is_empty() {
            tk = ms()
        }
        let cuantas = ks.len();
        for (nq, q) in ks.into_iter().enumerate() {
            let m0 = ms();
            if control {
                match q {
                    K::Inicio => {
                        control = false;
                        hito(c"vuelvo al menu", 0)
                    }
                    K::Menu => {
                        t.todo(&mut d);
                        t.sistema(&mut d);
                        pide_panel = ms().max(1);
                        u.panel();
                        control = false;
                        hito(c"panel sobre la caja", 0)
                    }
                    _ => {
                        let b = match q {
                            K::Arriba => b'a',
                            K::Abajo => b'b',
                            K::Izq => b'i',
                            K::Der => b'd',
                            K::Atras => b'v',
                            K::CanalMas | K::CanalMenos => continue,
                            _ => b'o',
                        };
                        if !a_la_caja(b) {
                            hito(c"la caja no escucha", 0);
                            // alguien quiere usarla: se reintenta ya
                            tred = tred.min(ms() - 6000)
                        }
                    }
                }
                continue;
            }
            if g != 1 {
                // Menú mientras se ve el HDMI o un canal: nuestro panel encima, sin quitar la imagen
                if q == K::Menu
                    && pide_panel == 0
                    && caja != 1
                    && ms() > 14500
                    && CStr::from_ptr(a.quien().as_ptr() as *const c_char).to_bytes() == b"SN"
                {
                    t.todo(&mut d);
                    t.sistema(&mut d);
                    pide_panel = ms().max(1);
                    u.panel();
                    hito(c"abro el panel, entrada", d.fuente);
                    a.pedir_foco();
                }
                continue;
            }
            if u.p == P::Toca {
                barra = ms().max(1);
                if !d.barra {
                    d.barra = true;
                    u.sucio.push(zona(&d))
                }
            }
            // un doble clic cuenta como uno: mientras algo se abre, el OK no se repite
            if matches!(q, K::Ok | K::Largo) && (caja == 1 || ms() - tabre < 450) {
                continue;
            }
            let (veia, tenia) = (u.p, u.toma);
            let pide = u.tecla(q, &d);
            // recién soltada o quitada una app, otro OK no abre la que quedó debajo
            if tenia && !u.toma {
                tabre = ms() + 350
            }
            if q == K::Ok && (u.p != veia || matches!(pide, Pide::Orden(_) | Pide::Caja(_))) {
                tabre = ms()
            }
            match pide {
                Pide::Nada => {}
                Pide::Cierra => {
                    hito(c"cierro el panel", 0);
                    p.mostrar(false);
                    u.al_inicio();
                    u.sucio.clear();
                    abierta = ms().max(1);
                    a.soltar_foco();
                }
                Pide::Archivos => {
                    categorias(&mut todo_usb, &mut ruta_usb, &mut d);
                    hito(c"archivos", todo_usb.len() as c_int);
                    u.f = 0;
                    u.todo()
                }
                Pide::Canales => {
                    // entra directo al último canal; si no hay, a la lista
                    lis = lista();
                    let b = tv::leer(ULTIMO).unwrap_or_default();
                    let b = String::from_utf8_lossy(&b);
                    let mut n = b.lines();
                    let (g0, dir) = (n.next().unwrap_or(""), n.next().unwrap_or(""));
                    apunta(&lis, &mut d);
                    hito(c"canales, grupos", d.grupos.len() as c_int);
                    d.viendo = usize::MAX;
                    d.suena.clear();
                    u.col = 0;
                    u.lf = 0;
                    u.gf = d.grupos.iter().position(|g| g.0 == g0).unwrap_or_else(|| otro_grupo(&lis, 0, true));
                    canales(&lis, &mut d, &mut dires, u.gf);
                    if let Some(j) = dires.iter().position(|x| x == dir) {
                        sigue = Some(j)
                    }
                    u.todo()
                }
                Pide::Sube if d.cat == CANALES => {
                    d.cat = 0;
                    d.arch.clear();
                    d.grupos = Vec::new();
                    dires = Vec::new();
                    lis = String::new();
                    u.atras()
                }
                Pide::Ver(j) => {
                    canales(&lis, &mut d, &mut dires, j);
                    d.viendo = dires.iter().position(|x| *x == d.suena).unwrap_or(usize::MAX);
                    if u.lado && d.viendo < dires.len() {
                        u.lf = d.viendo
                    }
                }
                Pide::Anade => u.anade(),
                Pide::Prueba => {
                    unlink(c"/tmp/prueba.fin".as_ptr());
                    let r = comillas(&u.nuevo.dir);
                    consola(format!("({GST}nice -n 5 /OAD/indice/toca -r {r} >/tmp/prueba.log 2>&1; mv /tmp/prueba.log /tmp/prueba.fin) &"));
                    prueba = ms().max(1)
                }
                Pide::Guarda => {
                    let m = tv::leer(PROPIOS).unwrap_or_default();
                    let mut m = String::from_utf8_lossy(&m).into_owned();
                    let limpio = |s: &str| s.replace(['\t', '\n'], " ").trim().trim_start_matches('@').to_string();
                    let (n, x) = (limpio(&u.nuevo.nombre), limpio(&u.nuevo.dir));
                    m.push_str(&format!("{}\t{n}\t{x}\n", PAIS[u.nuevo.pais % PAIS.len()]));
                    tv::guardar(PROPIOS, c"/OAD/indice/mios.n", m.as_bytes());
                    hito(c"canal propio guardado", m.lines().count() as c_int);
                    lis = lista();
                    apunta(&lis, &mut d);
                    u.gf = d.grupos.iter().position(|g| g.0 == MIOS).unwrap_or(0);
                    canales(&lis, &mut d, &mut dires, u.gf);
                    prueba = 0;
                    u.vuelve_usb(0);
                    if !dires.is_empty() {
                        sigue = Some(dires.len() - 1)
                    }
                }
                Pide::Favorito(j) if j < dires.len() => {
                    let f = tv::leer(FAVS).unwrap_or_default();
                    // el lugar acompaña al nombre: en un grupo de país es el país, no la calidad
                    let a = &d.arch[j].n;
                    let (n, q) = a.split_once('\t').unwrap_or((a, ""));
                    let tema = matches!(q, "" | "Tuyo") || q.starts_with(|c: char| c.is_ascii_digit());
                    let canal = format!("{n}\t{}", if tema { &d.pais } else { q });
                    let (f, puesto) = marca_favorito(&String::from_utf8_lossy(&f), &canal, &dires[j]);
                    tv::guardar(FAVS, c"/OAD/indice/favoritos.n", f.as_bytes());
                    hito(c"favoritos", f.lines().count() as c_int);
                    // los grupos se corren si aparece o desaparece «Favoritos»: se buscan por nombre
                    let nombre = |i: usize| d.grupos.get(i).map(|g| g.0.clone()).unwrap_or_default();
                    let (gf, gs) = (nombre(u.gf), nombre(u.gs));
                    lis = lista();
                    apunta(&lis, &mut d);
                    let sitio = |g: &str| d.grupos.iter().position(|x| x.0 == g).unwrap_or_else(|| otro_grupo(&lis, 0, true));
                    (u.gf, u.gs) = (sitio(&gf), sitio(&gs));
                    canales(&lis, &mut d, &mut dires, u.gf);
                    d.viendo = dires.iter().position(|x| *x == d.suena).unwrap_or(usize::MAX);
                    u.lf = u.lf.min(dires.len().saturating_sub(1));
                    aviso = ms().max(1);
                    u.aviso = if puesto { "Guardado en Favoritos" } else { "Quitado de Favoritos" };
                    u.todo()
                }
                Pide::Favorito(_) => {}
                // se pide dos veces, para no quitarlo sin querer
                Pide::Borra(j) => {
                    aviso = ms().max(1);
                    if quita == Some(j) && ms() - tquita < 6000 {
                        let m = tv::leer(PROPIOS).unwrap_or_default();
                        let m = String::from_utf8_lossy(&m);
                        let v: String =
                            m.lines().enumerate().filter(|x| x.0 != j).map(|x| format!("{}\n", x.1)).collect();
                        tv::guardar(PROPIOS, c"/OAD/indice/mios.n", v.as_bytes());
                        quita = None;
                        u.aviso = "Canal quitado";
                        lis = lista();
                        apunta(&lis, &mut d);
                        u.gf = d.grupos.iter().position(|g| g.0 == MIOS).unwrap_or(0);
                        u.col = !v.is_empty() as u8;
                        u.lf = 0;
                        canales(&lis, &mut d, &mut dires, u.gf)
                    } else {
                        quita = Some(j);
                        tquita = ms();
                        u.aviso = "Menú otra vez para quitarlo"
                    }
                    u.todo()
                }
                Pide::Sube if d.cat > 1 => {
                    let f = d.cat as usize - 2;
                    raiz_cat(&mut d);
                    u.f = f;
                    u.todo()
                }
                Pide::Abre(j) if d.cat == 1 => {
                    d.cat = 2 + j.min(2) as u8;
                    let k = d.cat - 1;
                    d.arch = todo_usb.iter().filter(|a| a.t == k).cloned().collect();
                    d.arch.sort_by_cached_key(|a| a.n.to_lowercase());
                    u.f = 0;
                    u.todo()
                }
                Pide::Usb => {
                    d.cat = 0;
                    d.dir.clear();
                    d.arch = tv::carpeta(&mut ruta_usb, "");
                    hito(c"usb, elementos", d.arch.len() as c_int);
                    u.todo()
                }
                Pide::Sube => {
                    let v = d.dir.clone();
                    let (padre, hijo) = v.rsplit_once('/').unwrap_or(("", &v));
                    d.dir = padre.into();
                    d.arch = tv::carpeta(&mut ruta_usb, padre);
                    u.f = d.arch.iter().position(|a| a.n == hijo).unwrap_or(0);
                    u.todo()
                }
                Pide::Abre(j) => {
                    if let Some(x) = d.arch.get(j).cloned() {
                        if x.t == 0 {
                            d.dir = if d.dir.is_empty() { x.n } else { format!("{}/{}", d.dir, x.n) };
                            let q = d.dir.clone();
                            d.arch = tv::carpeta(&mut ruta_usb, &q);
                            u.f = 0;
                            u.todo()
                        } else {
                            d.viendo = j;
                            if x.t != 1 && !toco {
                                espera_libre(suelta);
suelta = 0;
t.fuente(&mut d);
if d.fuente != 34 {
hito(c"reproductor: sin entrada", t.entrada(34));
}
                            }
                            abre_arch(&ruta_usb, &mut d, &dires);
                            if x.t == 1 {
                                foto_t = ms().max(1);
                                aviso = 0
                            } else {
                                d.pos = 0;
                                d.dur = 0;
                                d.pausa = false;
                                d.barra = true;
                                barra = ms().max(1);
                                toco = true;
                                u.ve(P::Toca)
                            }
                        }
                    }
                }
                Pide::Toca(b) => {
                    if veia == P::Foto || b == b'a' || b == b'd' {
                        // otra foto, o la canción anterior/siguiente
                        // al acabar un país se sigue con el siguiente
                        if d.cat == CANALES && d.viendo < d.arch.len() {
                            let mas = b == b'd';
                            if d.viendo == if mas { d.arch.len() - 1 } else { 0 } {
                                u.gs = otro_grupo(&lis, u.gs, mas);
                                u.gf = u.gs;
                                canales(&lis, &mut d, &mut dires, u.gs);
                                d.viendo = usize::MAX;
                            }
                        }
                        if foto_t == 0 {
                            let n = d.arch.len();
                            let ty = d.arch.get(d.viendo).map_or(9, |a| a.t);
                            let s = if b == b'-' || b == b'a' { n - 1 } else { 1 };
                            // el canal que suena puede no estar en el grupo abierto: se empieza por una punta
                            let mut i = if d.viendo < n { d.viendo } else if s == 1 { n - 1 } else { 0 };
                            for _ in 0..n {
                                i = (i + s) % n;
                                if d.arch[i].t == ty {
                                    break;
                                }
                            }
                            if i != d.viendo {
                                d.viendo = i;
                                if veia == P::Foto {
                                    foto_t = ms().max(1)
                                } else {
                                    d.pos = 0;
                                    d.dur = 0;
                                    d.pausa = false;
                                    u.todo()
                                }
                                abre_arch(&ruta_usb, &mut d, &dires);
                                u.lf = i
                            }
                        }
                    } else if b != 0 {
                        tv::guardar(c"/tmp/toca.mando", c"/tmp/toca.mando.n", &[b]);
                    }
                }
                Pide::Salta(j) => {
                    if j != d.viendo {
                        d.viendo = j;
                        d.pos = 0;
                        d.dur = 0;
                        d.pausa = false;
                        abre_arch(&ruta_usb, &mut d, &dires)
                    }
                    d.barra = true;
                    barra = ms().max(1);
                    u.lado = false;
                    u.todo()
                }
                Pide::Fabrica => {
                    if habla {
                        let bien = t.fabrica();
                        hito(c"imagen por defecto", bien as c_int);
                        t.todo(&mut d);
                        if callo == 1 {
                            d.v[V::Mudo as usize] = 0
                        }
                        aviso = ms().max(1);
                        u.aviso = if bien { "Imagen como vino de fábrica" } else { "La TV no aplicó todos los valores" };
                        u.todo()
                    }
                }
                Pide::Fondo => fo = foto(u.fondo),
                Pide::Pon(v, x) => {
                    if habla {
                        if v == V::Mudo {
                            callo = 2;
                            unlink(c"/OAD/indice/mudo".as_ptr());
                        }
                        // la TV contesta que sí pero ignora estos ajustes fuera del modo Usuario: se pasa a él primero, como hace el menú de fábrica
                        let propio = matches!(v, V::Brillo | V::Contraste | V::Color | V::Nitidez);
                        let cambia = propio && t.get(V::ModoImagen as usize) != USUARIO;
                        if cambia {
                            // Usuario empieza con lo que se está viendo: así solo cambia lo que se toca
                            let antes = tv::IMAGEN.map(|k| t.get(k as usize));
                            hito(c"paso a imagen Usuario", t.set(V::ModoImagen, USUARIO));
                            for (k, y) in tv::IMAGEN.iter().zip(antes) {
                                if y != i32::MIN {
                                    t.set(*k, y);
                                }
                            }
                        }
                        let r = t.set(v, x);
                        if r != 0 {
                            hito(c"la TV rechaza el valor", r)
                        }
                        if propio && t.get(v as usize) != x {
                            hito(c"la TV no guardo el valor", x);
                            aviso = ms().max(1);
                            u.aviso = "La TV no aplicó ese cambio";
                            u.todo()
                        }
                        if cambia || matches!(v, V::ModoImagen | V::ModoSonido) {
                            t.todo(&mut d);
                            if callo == 1 {
                                d.v[V::Mudo as usize] = 0
                            }
                            u.todo()
                        } else {
                            d.v[v as usize] = t.get(v as usize)
                        }
                    }
                }
                Pide::Caja(j) if j < u.extra.len() => {
                    caja = 1;
                    tcaja = ms();
                    unlink(c"/tmp/caja.sal".as_ptr());
                    unlink(c"/tmp/caja.fin".as_ptr());
                    let e = &u.extra[j];
                    let s = format!("sh /OAD/indice/yt.sh abre {}/{} &\0", e.paquete, e.clase);
                    hito(c"abro app de la caja", j as c_int);
                    system(s.as_ptr() as *const c_char);
                }
                Pide::Caja(_) => u.abre = None,
                Pide::Orden(o) if o.starts_with("caja_") => {
                    caja = 1;
                    tcaja = ms();
                    unlink(c"/tmp/caja.sal".as_ptr());
                    unlink(c"/tmp/caja.fin".as_ptr());
                    let s = format!("sh /OAD/indice/yt.sh abre {} &\0", &o[5..]);
                    hito(c"abro en la caja", 0);
                    system(s.as_ptr() as *const c_char);
                }
                Pide::Orden(o) => {
                    tv::guardar(c"/tmp/indice.fuente", c"/tmp/indice.fuente.n", b"1");
                    let s = format!("{o}\0");
                    let c = CStr::from_bytes_with_nul(s.as_bytes()).unwrap();
                    if habla {
                        for r in u.pintar(&mut l, &fo, &d) {
                            p.copiar(&l, r);
                        }
                        if toco {
                            toco = false;
                            suelta = cierra_toca()
                        }
                        espera_libre(suelta);
                        if u.cambio {
                            guarda_conf(&mut u)
                        }
                        // si la TV quedó en un HDMI (la TV Box), las apps propias se dibujan encima de esa imagen: antes se vuelve a la entrada de TV
                        if !o.starts_with("goui_setting_HDMI")
                            && !matches!(o, "goui_setting_Air" | "goui_setting_Cable" | "goui_setting_AV")
                            && ms() > 14500
                        {
                            t.fuente(&mut d);
                            if (23..=25).contains(&d.fuente) {
                                hito(c"dejo el HDMI", t.entrada(34));
                                t.fuente(&mut d);
                                hito(c"entrada ahora", d.fuente);
                            }
                        }
                        if callo == 1 {
                            t.set(V::Mudo, 0);
                            unlink(c"/OAD/indice/mudo".as_ptr());
                            callo = 0;
                        }
                        if o == "goui_setting_HDMI2" {
                            caja = 3;
                            conecta_caja();
                        }
                        let m1 = ms();
                        hito(c, a.orden(c));
                        hito(c"orden ms", ms() - m1);
                        hito(c"soltar foco", a.soltar_foco());
                        abierta = ms().max(1);
                    } else {
                        hito(c, -1)
                    }
                }
                Pide::Redes => {
                    if !d.buscando {
                        d.buscando = true;
                        busca = ms();
                        system(c"rm -f /tmp/indice.redes; /OAD/indice/indice R &".as_ptr());
                        u.todo()
                    }
                }
                Pide::Apagar => {
                    // apagado oficial de la TV (reposo); si no responde se dice en pantalla
                    if u.cambio {
                        guarda_conf(&mut u)
                    }
                    unlink(c"/OAD/indice/intento".as_ptr());
                    unlink(c"/Customer/arranque.n".as_ptr());
                    system(c"sync".as_ptr());
                    if callo == 1 {
                        t.set(V::Mudo, 0);
                        unlink(c"/OAD/indice/mudo".as_ptr());
                        callo = 2;
                    }
                    let r = if habla && ms() > 14500 {
                        hito(c"apago la TV", 0);
                        t.apagar()
                    } else {
                        -1
                    };
                    hito(c"respuesta al apagar", r);
                    if r != 0 {
                        aviso = ms().max(1);
                        u.aviso = "La TV no aceptó apagarse. Usa el botón rojo del control";
                        u.todo()
                    }
                }
            }
            if veia == P::Panel && u.p != P::Panel && p.visible() {
                abierta = 0;
                quieta = false;
                leido = false;
                fo = foto(u.fondo);
                hito(c"del panel al menu", 0);
                u.todo()
            }
            if toco && u.p != P::Toca {
                toco = false;
                suelta = cierra_toca();
                quieta = false
            }
            if u.p != P::Foto && !d.foto.is_empty() {
                d.foto = Vec::new()
            }
            u.ajustar(&d);
            // con varias flechas en espera se dibuja solo donde se acaba: así el control no se atrasa
            if nq + 1 < cuantas && matches!(q, K::Arriba | K::Abajo | K::Izq | K::Der) {
                continue;
            }
            for r in u.pintar(&mut l, &fo, &d) {
                p.copiar(&l, r);
            }
            if ms() - m0 > 60 {
                hito(c"lenta ms", ms() - m0);
            }
        }
        // la foto la prepara un proceso aparte; aquí solo se muestra cuando está lista
        if foto_t != 0 {
            if let Some(b) = tv::leer(c"/tmp/foto.565") {
                unlink(c"/tmp/foto.565".as_ptr());
                hito(c"foto lista, ms", ms() - foto_t);
                foto_t = 0;
                if matches!(u.p, P::Usb | P::Foto) {
                    d.foto = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                    if u.p == P::Usb {
                        u.ve(P::Foto)
                    } else {
                        u.todo()
                    }
                }
            } else if access(c"/tmp/foto.mal".as_ptr(), 0) == 0 || ms() - foto_t > 27000 {
                foto_t = 0;
                hito(c"foto que no abre", 0);
                if u.p == P::Foto {
                    u.vuelve_usb(d.viendo)
                }
                aviso = ms().max(1);
                u.aviso = "No se pudo abrir esa foto";
                u.todo()
            }
        }
        if prueba != 0 {
            let b = tv::leer(c"/tmp/prueba.fin");
            if b.is_some() || ms() - prueba > 45000 {
                let b = b.unwrap_or_default();
                let kb: i32 = String::from_utf8_lossy(&b)
                    .lines()
                    .find_map(|l| l.strip_prefix("red: ")?.strip_suffix(" KB")?.parse().ok())
                    .unwrap_or(0);
                hito(c"canal propio, KB recibidos", kb);
                prueba = 0;
                unlink(c"/tmp/prueba.fin".as_ptr());
                if u.p == P::Nuevo && u.nuevo.paso == 3 {
                    u.nuevo.res = if kb > 0 { 1 } else { 2 };
                    u.todo()
                }
            }
        }
        if let Some(j) = sigue.take() {
            d.viendo = j;
            u.gs = u.gf;
            u.lf = j;
            u.col = 1;
            hito(c"sigo en el ultimo canal", j as c_int);
            espera_libre(suelta);
suelta = 0;
t.fuente(&mut d);
if d.fuente != 34 {
hito(c"reproductor: sin entrada", t.entrada(34));
}
            abre_arch(&ruta_usb, &mut d, &dires);
            d.pos = 0;
            d.dur = 0;
            d.pausa = false;
            d.barra = true;
            barra = ms().max(1);
            toco = true;
            u.ve(P::Toca)
        }
        // se recuerda solo un canal que de verdad se vio 10 s
        if toco && !u.lado && d.cat == CANALES && d.pos >= 10 && visto != d.viendo.wrapping_add(1) {
            visto = d.viendo.wrapping_add(1);
            caidas = 0;
            if let Some(x) = dires.get(d.viendo) {
                tv::guardar(ULTIMO, c"/OAD/indice/canal.n", format!("{}\n{x}\n", d.pais).as_bytes());
            }
        }
        if !toco {
            visto = 0
        }
        if toco {
            let v = (d.pos, d.dur, d.pausa, d.barra);
            if let Some(b) = tv::leer(c"/tmp/toca.est") {
                let t = String::from_utf8_lossy(&b);
                let n: Vec<i32> = t.split(' ').filter_map(|x| x.trim().parse().ok()).collect();
                if n.len() == 3 {
                    d.pos = n[0];
                    d.dur = n[1];
                    d.pausa = n[2] == 1
                }
            }
            if d.pos == 0 {
                barra = ms().max(1)
            }
            d.barra = ms() - barra < 4500;
            if v != (d.pos, d.dur, d.pausa, d.barra)
                && (d.barra || v.3 || d.pausa || d.arch.get(d.viendo).map_or(false, |a| a.t == 3))
            {
                u.sucio.push(zona(&d))
            }
            // un 2 es del canal anterior, que se cerró porque se pidió otro
            if let Some(b) = tv::leer(c"/tmp/toca.fin").filter(|b| b.first() != Some(&b'2')) {
                unlink(c"/tmp/toca.fin".as_ptr());
                let mal = b.first() == Some(&b'1');
                hito(c"termino el reproductor", mal as c_int);
                let i = d.viendo + 1;
                if !mal && d.arch.get(d.viendo).map_or(false, |a| a.t == 3) && d.arch.get(i).map_or(false, |a| a.t == 3)
                {
                    d.viendo = i;
                    d.pos = 0;
                    d.dur = 0;
                    abre_arch(&ruta_usb, &mut d, &dires);
                    u.todo()
                } else if d.cat == CANALES && caidas < 4 && !dires.is_empty() {
                    // un canal que se cae no saca a nadie de aquí: si se estaba viendo se reabre, y si no abre se pasa al siguiente
                    caidas += 1;
                    if d.pos >= 10 && d.viendo < dires.len() {
                        d.pos = 0;
                        abre_arch(&ruta_usb, &mut d, &dires)
                    } else {
                        pasa = true
                    }
                    aviso = ms().max(1);
                    u.aviso = if pasa { "No responde, paso al siguiente" } else { "Se cortó, lo abro de nuevo" };
                    barra = ms().max(1);
                    u.sucio.push(zona(&d))
                } else {
                    caidas = 0;
                    toco = false;
                    suelta = cierra_toca();
                    quieta = false;
                    u.vuelve_usb(if d.viendo < d.arch.len() { d.viendo } else { 0 });
                    if mal {
                        aviso = ms().max(1);
                        u.aviso = if d.cat == CANALES {
                            "Varios canales seguidos no responden. Revisa el Wi-Fi o prueba otro"
                        } else {
                            "La TV no puede reproducir ese archivo"
                        };
                        u.todo()
                    }
                }
            }
        }
        // memoria conectada o quitada con la lista abierta
        if g == 1 && u.p == P::Usb && d.arch.is_empty() && d.dir.is_empty() && d.cat < 2 && ms() - mira_usb > 2000 {
            mira_usb = ms();
            if d.cat == 1 {
                categorias(&mut todo_usb, &mut ruta_usb, &mut d)
            } else {
                d.arch = tv::carpeta(&mut ruta_usb, "")
            }
            if !d.arch.is_empty() {
                hito(c"memoria nueva", d.arch.len() as c_int);
                u.f = 0;
                u.todo()
            }
        }
        // segundos: con el reloj de la propia TV, sin leer nada
        if g == 1 && matches!(u.p, P::Inicio | P::Reposo | P::Reloj) {
            if let Some(b) = d.base {
                let s = (b + ms() as i64 / 1000).rem_euclid(86400) as u32;
                if s % 60 != d.seg || d.hora != Some((s / 3600, s / 60 % 60)) {
                    let hm = Some((s / 3600, s / 60 % 60));
                    d.seg = s % 60;
                    if d.hora != hm {
                        d.hora = hm;
                        u.vivo(true, false, false)
                    } else {
                        u.segundo((s / 3600, s / 60 % 60))
                    }
                }
            }
        }
        if u.cambio {
            if guarda == 0 {
                guarda = ms().max(1)
            } else if ms() - guarda > 1500 {
                guarda = 0;
                guarda_conf(&mut u)
            }
        }
        if d.buscando && ms() - busca > 1000 {
            if let Some(b) = tv::leer(c"/tmp/indice.redes") {
                d.redes = tv::redes(&b);
                d.buscando = false;
                hito(c"redes", d.redes.len() as c_int);
                u.todo()
            } else if ms() - busca > 18000 {
                d.buscando = false;
                u.todo()
            }
        }
        // sin hora o clima (p. ej. al encender, antes del Wi-Fi) reintenta cada 15 s; con datos, cada 20 min
        let falta = d.hora.is_none() || d.clima.is_none();
        if !al_dia && con {
            al_dia = access(c"/tmp/indice.desvio".as_ptr(), 0) == 0
        }
        let hay = !con && ms() - ruta > 1000 && {
            ruta = ms();
            tv::leer(c"/proc/net/route").map_or(false, |b| String::from_utf8_lossy(&b).contains("wlan0\t00000000"))
        };
        if hay {
            if !con {
                hito(c"hay Wi-Fi", 0)
            }
            con = true
        }
        if !con && ms() - sinred > 900000 {
            sinred = ms();
            clima_guardado()
        }
        // sin red no se intenta nada: así no se gastan procesos mientras el Wi-Fi se conecta
        if con
            && (g == 1 || !al_dia)
            && (hay
                || ms() - red
                    > (if falta {
                        6000
                    } else if !al_dia {
                        60000
                    } else {
                        1200000
                    }))
        {
            red = ms();
            system(c"/OAD/indice/indice N &".as_ptr());
        }
        if g == 1 && ms() - reloj > (if falta && con { 500 } else { 2000 }) {
            reloj = ms();
            let (h, nr, cl, us) = (d.hora, d.red.clone(), d.clima.as_ref().map(|k| (k.icono, k.ahora)), d.usb);
            t.sistema(&mut d);
            d.usb = apm::BARRA[0].load(SeqCst);
            // la señal sube y baja sola: solo se cambia el dibujo si el cambio se mantiene unos segundos
            if ui::barras(d.wifi) == ui::barras(pw) {
                nw = 0;
                pw = d.wifi
            } else {
                nw += 1;
                if nw >= 4 {
                    nw = 0;
                    pw = d.wifi;
                    u.vivo(false, false, true)
                } else {
                    d.wifi = pw
                }
            }
            if us != d.usb {
                hito(c"usb", d.usb);
                if matches!(u.p, P::Usb | P::Foto) && foto_t == 0 && d.cat < CANALES {
                    if u.p == P::Foto {
                        u.vuelve_usb(0)
                    }
                    if d.cat > 0 {
                        categorias(&mut todo_usb, &mut ruta_usb, &mut d)
                    } else {
                        d.dir.clear();
                        d.arch = tv::carpeta(&mut ruta_usb, "")
                    }
                    u.f = 0;
                    u.todo()
                }
            }
            if us != d.usb || u.p == P::Sistema {
                u.todo()
            } else {
                u.vivo(h != d.hora, cl != d.clima.as_ref().map(|k| (k.icono, k.ahora)), nr != d.red)
            }
        }
        if g == 1 {
            u.ajustar(&d);
            // lo elegido se desliza a su sitio; si llega otra tecla se atiende y sigue desde donde iba
            loop {
                let sigue = u.anima(ms());
                for r in u.pintar(&mut l, &fo, &d) {
                    p.copiar(&l, r);
                }
                if !sigue || p.hay_evento() {
                    break;
                }
            }
        }
    }
    // cierre normal: se quita la marca ANTES de despedirse, porque el administrador puede terminar el proceso ahí mismo
    if callo == 1 {
        t.set(V::Mudo, 0);
        unlink(c"/OAD/indice/mudo".as_ptr());
    }
    if toco {
        suelta = cierra_toca()
    }
    espera_libre(suelta);
    if habla && !cedida && quieta {
        t.fuente(&mut d);
        if d.fuente != VACIA {
            hito(c"cierro en HDMI 3", t.entrada(VACIA));
        }
    }
    hito(c"cerrando", unlink(c"/OAD/indice/intento".as_ptr()));
    p.cerrar();
    a.soltar_foco();
    a.salir();
    hito(c"fin", 0);
    exit(0)
}
