// El menú de la TV (menu.wasm, el mismo código en Rust) dibujado en la página.
const $ = s => document.querySelector(s);
const NOMBRES = ['Clásico', 'Dos tonos', 'Fino', 'Fichas', 'Digital', 'Agujas', 'Neón', 'Puntos', 'Bloques', 'Anillo', 'Barra', 'Palabras'];
const lienzo = $('#tv'), ctx = lienzo.getContext('2d'), dice = $('#dice');
const AYUDA = 'Usa el control, o haz clic en la pantalla y usa las flechas, Enter y Escape.';
const ABRE = {
  caja_youtube: 'En la TV: abre SmartTube en la TV Box y cambia a HDMI 2.',
  caja_netflix: 'En la TV: abre Netflix en la TV Box, si la caja es compatible.',
  caja_internet: 'En la TV: abre el navegador de la TV Box.',
  goui_setting_Air: 'En la TV: pasa a los canales.',
  goui_setting_HDMI1: 'En la TV: cambia a HDMI 1.', goui_setting_HDMI2: 'En la TV: cambia a HDMI 2.', goui_setting_HDMI3: 'En la TV: cambia a HDMI 3.',
  goui_app_widi: 'En la TV: muestra la pantalla de tu celular.'
};
let w, pone = -1, encendida = true, limpia, gira = 0;
const quieto = matchMedia('(prefers-reduced-motion: reduce)').matches, luz = $('#luz'), lctx = luz.getContext('2d');

function avisa(t) { dice.textContent = t; clearTimeout(limpia); limpia = setTimeout(() => dice.textContent = AYUDA, 6000); }
function texto(q, t) { const b = new TextEncoder().encode(t).slice(0, 250); new Uint8Array(w.memory.buffer, w.texto(), 256).set(b); w.pon_texto(q, b.length); }

function pinta() {
  if (!encendida || !w.pinta()) return;
  const a = new Uint32Array(w.memory.buffer, w.lienzo(), 1280 * 720), im = ctx.createImageData(1280, 720), b = new Uint32Array(im.data.buffer);
  for (let i = 0; i < b.length; i++) { const c = a[i]; b[i] = 0xff000000 | (c & 255) << 16 | c & 0xff00 | c >> 16 & 255; }
  ctx.putImageData(im, 0, 0); lctx.drawImage(lienzo, 0, 0, 32, 18); // la luz de la pantalla alrededor de la TV
}

// La foto se convierte a los colores de la TV (565) y se le entrega al menú
async function foto(i) {
  if (i === pone) return;
  pone = i;
  const im = new Image(); im.src = `fondos/${i}.jpg`; await im.decode();
  if (i !== pone) return;
  const c = document.createElement('canvas'); c.width = 1280; c.height = 720;
  const x = c.getContext('2d', { willReadFrequently: true }); x.drawImage(im, 0, 0, 1280, 720);
  const d = x.getImageData(0, 0, 1280, 720).data, f = new Uint16Array(w.memory.buffer, w.foto(), 1280 * 720);
  for (let k = 0, j = 0; k < f.length; k++, j += 4) f[k] = d[j] >> 3 << 11 | d[j + 1] >> 2 << 5 | d[j + 2] >> 3;
  w.todo(); pinta(); marca();
}

function reloj() {
  const h = new Date(), f = h.toLocaleDateString('es', { weekday: 'long', day: 'numeric', month: 'long' }).replace(',', '');
  if (f !== reloj.f) { reloj.f = f; texto(0, f); w.todo(); }
  w.hora(h.getHours(), h.getMinutes(), h.getSeconds()); pinta();
}

function enciende(si) {
  encendida = si; $('#prende').textContent = si ? 'Apagar' : 'Encender';
  document.querySelector('.marco').style.setProperty('--led', si ? '#3a3f52' : '#ff4b3e');
  luz.style.opacity = si ? '' : 0; lienzo.classList.remove('prende', 'apaga'); if (si) { void lienzo.offsetWidth; lienzo.classList.add('prende'); }
  if (si) { w.inicio(); w.todo(); pinta(); avisa(AYUDA); } else {
    const negro = () => { if (!encendida) { ctx.fillStyle = '#000'; ctx.fillRect(0, 0, 1280, 720); lienzo.classList.remove('apaga'); } };
    if (quieto) negro(); else { lienzo.classList.add('apaga'); setTimeout(negro, 640); }
    avisa('TV apagada. Pulsa Encender.');
  }
}

function tecla(k) {
  if (!w || !encendida) return;
  const r = w.tecla(k);
  if (r === 2) {
    const t = new Uint8Array(w.memory.buffer, w.texto(), 256), o = new TextDecoder().decode(t.slice(0, t[255]));
    avisa(ABRE[o] || 'En la TV: abre esa función.');
    if (o.startsWith('caja_')) setTimeout(() => { w.inicio(); pinta(); }, 1800);
  } else if (r === 3) return enciende(false);
  if (w.fondo() !== pone) foto(w.fondo());
  pinta();
}

function marca() { document.querySelectorAll('#lf .pieza').forEach((b, i) => b.setAttribute('aria-pressed', i === pone)); }
function pieza(donde, src, nombre, ver, an, al, hace) {
  const b = document.createElement('button'); b.className = 'pieza'; b.type = 'button'; b.setAttribute('aria-pressed', 'false');
  const im = new Image(an, al); im.loading = 'lazy'; im.alt = ver ? '' : nombre; im.src = src; b.append(im);
  if (ver) { const s = document.createElement('span'); s.textContent = nombre; b.append(s); }
  b.onclick = () => { if (!w) return; para(); if (!encendida) enciende(true); hace(b); $('#prueba').scrollIntoView({ block: 'center' }); };
  $(donde).append(b); return b;
}
NOMBRES.forEach((n, i) => pieza('#lr', `relojes/${i}.jpg`, n, true, 752, 200, b => {
  w.inicio(); w.pon_reloj(i); pinta(); document.querySelectorAll('#lr .pieza').forEach(x => x.setAttribute('aria-pressed', x === b));
}));
for (let i = 0; i < 17; i++) pieza('#lf', `mini/${i}.jpg`, `Fondo ${i + 1}`, false, 400, 225, () => { w.inicio(); w.pon_fondo(i); foto(i); });

// Recorrido: el menú se maneja solo, tecla por tecla, hasta que alguien toca el control
const PASOS = [[2, 'Con ◀ sale el menú lateral.'], [1, 'Bajas con las flechas…'], [4, '…y entras a Fuentes: HDMI, antena o cable.'], [1], [1], [6, 'Atrás regresa un paso.'], [1], [1], [4, 'Aspecto: aquí cambias cómo se ve.'], [3, 'Otro fondo, al momento.'], [3], [3], [1, 'También el color y las tarjetas.'], [1], [1], [4, 'Y el reloj, con muestra en vivo.'], [3, 'Doce diseños.'], [3], [3], [3], [3], [7, 'Inicio te devuelve a tus tarjetas.'], [3], [3], [1], [2], [0], [2]];
function para() { if (gira) { clearTimeout(gira); gira = 0; $('#gira').textContent = 'Ver recorrido'; dice.textContent = AYUDA; } }
function recorre() {
  let i = 0; $('#gira').textContent = 'Detener recorrido'; if (!encendida) enciende(true); w.inicio(); pinta();
  const paso = () => {
    if (document.hidden) { gira = setTimeout(paso, 1500); return; }
    const [k, t] = PASOS[i++ % PASOS.length], b = document.querySelector(`.control [data-k="${k}"]`);
    b.classList.add('pulsa'); setTimeout(() => b.classList.remove('pulsa'), 260); tecla(k);
    if (t) { clearTimeout(limpia); dice.textContent = t; }
    gira = setTimeout(paso, t ? 1900 : 900);
  };
  gira = setTimeout(paso, 1200);
}
$('#gira').onclick = () => w && (gira ? para() : recorre());
document.querySelectorAll('.control [data-k]').forEach(b => b.onclick = () => { para(); tecla(+b.dataset.k); });
$('#prende').onclick = () => { if (w) { para(); enciende(!encendida); } };
const TECLAS = { ArrowUp: 0, ArrowDown: 1, ArrowLeft: 2, ArrowRight: 3, Enter: 4, Escape: 6, Backspace: 6, Home: 7, m: 8 };
lienzo.addEventListener('keydown', e => { if (e.key in TECLAS) { e.preventDefault(); para(); tecla(TECLAS[e.key]); } });

// Clima real de Quito, como ejemplo; si no hay red, el menú simplemente no lo muestra
const icono = c => c === 0 ? 12 : c < 3 ? 30 : c === 3 ? 29 : c === 45 || c === 48 ? 34 : c > 70 && c < 78 || c === 85 || c === 86 ? 33 : c > 94 ? 32 : 31;
async function clima() {
  const r = await (await fetch('https://api.open-meteo.com/v1/forecast?latitude=-0.23&longitude=-78.52&current=temperature_2m,weather_code')).json();
  w.clima(icono(r.current.weather_code), Math.round(r.current.temperature_2m)); texto(1, 'Quito'); w.todo(); pinta();
}

(async () => {
  try {
    const r = await fetch('menu.wasm'); if (!r.ok) throw 0;
    w = (await WebAssembly.instantiate(await r.arrayBuffer(), {})).instance.exports;
    w.pon_fondo(3); w.pon_reloj(0); await foto(3); reloj(); enciende(true); setInterval(reloj, 1000); clima().catch(() => {}); if (!quieto) recorre();
  } catch { w = null; dice.textContent = 'Tu navegador no pudo cargar la demostración. La imagen es una captura del menú.'; }
})();

// Lo que entra en pantalla aparece con suavidad; sin JavaScript o con «menos movimiento» ya está visible
if (!quieto && 'IntersectionObserver' in window) {
  const o = new IntersectionObserver(l => l.forEach(e => { if (e.isIntersecting) { e.target.classList.add('ya'); o.unobserve(e.target); } }), { rootMargin: '0px 0px -8% 0px' });
  document.querySelectorAll('section:not(.entrada) h2, .flujo li, .tomas a, .pieza, .caja, .ficha div, .pasos li').forEach(e => {
    e.classList.add('sale'); e.style.setProperty('--d', [...e.parentNode.children].indexOf(e) % 4 * 70 + 'ms'); o.observe(e);
  });
}
// Destaca la descarga del sistema que usa quien visita
const so = /Windows/.test(navigator.userAgent) ? 'windows' : /Mac/.test(navigator.userAgent) && !/iPhone|iPad/.test(navigator.userAgent) ? 'mac' : /Linux/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent) ? 'linux' : '';
document.querySelectorAll('[data-so]').forEach(a => a.classList.toggle('si', !so || a.dataset.so === so));
