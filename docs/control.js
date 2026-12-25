// El control de la TV y las pantallas que abre: YouTube y lo demás son simulaciones hechas aquí, sin cargar nada de fuera.
const TECLAS_CONTROL = `<button type="button" class="po" data-k="on" aria-label="Encender o apagar"><svg viewBox="0 0 24 24"><path d="M12 3v9M6.500 6.500a8 8 0 1 0 11 0"/></svg></button>
<button type="button" class="fu" data-k="fu">Fuente</button>
<div class="aro"><button type="button" data-k="0" aria-label="Arriba"></button><button type="button" data-k="3" aria-label="Derecha"></button><button type="button" data-k="1" aria-label="Abajo"></button><button type="button" data-k="2" aria-label="Izquierda"></button><button type="button" class="ok" data-k="4">OK</button></div>
<button type="button" data-k="6" aria-label="Atrás"><svg viewBox="0 0 24 24"><path d="M9 6L4 11l5 5M4 11h10a5 5 0 0 1 0 10h-3"/></svg></button>
<button type="button" data-k="7" aria-label="Inicio"><svg viewBox="0 0 24 24"><path d="M4 11l8-7 8 7v9h-5v-6H9v6H4z"/></svg></button>
<button type="button" data-k="8" aria-label="Menú"><svg viewBox="0 0 24 24"><path d="M5 7h14M5 12h14M5 17h14"/></svg></button>
<div class="vol"><button type="button" data-k="v-" aria-label="Bajar volumen">−</button><span>VOL</span><button type="button" data-k="v+" aria-label="Subir volumen">+</button></div>
<button type="button" class="yt" data-k="yt" aria-label="YouTube"><i></i>YouTube</button><b class="tcl" aria-hidden="true">TCL</b>`;
const VIDEOS = [[3, 'Un lago al amanecer', '12:40'], [6, 'Auroras en el norte', '8:15'], [12, 'La cueva y el mar', '21:03'], [0, 'La ciudad de noche', '15:27'], [5, 'Nieve en la cumbre', '9:52'], [8, 'La Vía Láctea', '18:30']];
const APARTE = {
  caja_internet: ['Internet', '#0a8fb0', 'El navegador se abre en tu TV Box.'], goui_app_widi: ['Celular', '#8b4df0', 'La TV espera la pantalla de tu celular.'],
  goui_app_fileshare: ['Archivos', '#2a9a58', 'Los archivos compartidos de tu red.'], goui_setting_USB: ['USB', '#c98a10', 'Conecta una memoria para ver tus fotos y videos.'],
};
const aparte = o => APARTE[o] ?? (/HDMI(\d)/.test(o) ? ['HDMI ' + o.match(/HDMI(\d)/)[1], '#ea6a25', 'Aquí se ve lo que esté conectado a ese puerto.'] : ['Entrada de TV', '#2f74d0', 'Aquí se ve la señal de la TV.']);

function controlTV(donde, m, pant, toma) {
  donde.innerHTML = TECLAS_CONTROL;
  pant.insertAdjacentHTML('beforeend', '<div class="app" hidden></div><div class="volu" aria-hidden="true"><span></span><i><b></b></i></div>');
  const app = $('.app', pant), volu = $('.volu', pant);
  let modo = '', foco = 0, vez = 0, nivel = 15, tv = 0;
  const cierra = () => { vez++; modo = ''; app.hidden = true; app.className = 'app'; app.innerHTML = '' };
  const pone = (n, html, clase = '') => { modo = n; app.className = 'app ' + clase; app.innerHTML = html; app.hidden = false };
  const marca = () => $$('.vi', app).forEach((v, i) => v.classList.toggle('e', i === foco));
  const lista = () => { pone('lista', `<div class="cabe"><i class="lo"></i><b>YouTube</b><em>Simulación</em></div><p>Recomendados</p><div class="rej">${VIDEOS.map(([f, t, d]) => `<div class="vi"><img src="mini/${f}.jpg" alt=""><u>${d}</u><span>${t}</span></div>`).join('')}</div>`, 'tube'); marca() };
  const youtube = async () => {
    const y = ++vez;
    foco = 0;
    pone('espera', '<i class="lo gr"></i>', 'tube cen');
    await ms(quieto ? 200 : 1100);
    if (y === vez) lista();
  };
  const video = () => { const [f, t, d] = VIDEOS[foco]; pone('video', `<img class="todo" src="fondos/${f}.jpg" alt=""><div class="barra"><b>${t}</b><i><u></u></i><span>${d}</span></div>`, 'ver') };
  const abre = o => {
    if (o === 'caja_youtube') return void youtube();
    const [n, c, t] = aparte(o);
    vez++;
    pone('otra', `<b>${n}</b><p>${t}</p><small>Atrás vuelve al menú</small>`, 'cen');
    app.style.setProperty('--ca', c);
  };
  const apaga = () => { vez++; pone('off', '', 'off') };
  // un canal en vivo de muestra; d: cuántos se avanza
  const CANALES = [['Naturaleza', 12], ['Noticias', 0], ['Viajes', 5], ['Música', 4], ['Documentales', 6]];
  let canal = 0;
  m.canal = d => {
    if (modo === 'canal' || d < 0) canal = (canal + d + CANALES.length) % CANALES.length;
    const [n, f] = CANALES[canal];
    vez++;
    pone('canal', `<img class="todo" src="fondos/${f}.jpg" alt=""><div class="barra"><b>${canal + 1} · ${n}</b><small><u class="rojo"></u>En vivo · Simulación</small></div>`, 'ver');
  };
  // devuelve true si la tecla era para lo que está abierto
  m.capa = k => {
    if (!modo) return false;
    if (modo === 'off') return true;
    if (k === 7) { cierra(); return false }
    if (modo === 'canal') { if (k === 6) cierra(); else if (k < 2) m.canal(k ? 1 : -1) }
    else if (modo === 'video') { if (k === 6) lista(); else if (k === 4) app.classList.toggle('pausa') }
    else if (modo === 'lista') {
      const [c, l] = [foco % 3, foco / 3 | 0];
      if (k === 6) cierra(); else if (k === 4) return video(), true;
      else if (k === 2 && c) foco--; else if (k === 3 && c < 2) foco++; else if (k === 0 && l) foco -= 3; else if (k === 1 && !l) foco += 3;
      if (modo) marca();
    } else if (k === 6) cierra();
    return true;
  };
  m.pide = abre;
  m.fin = apaga;
  m.cierra = cierra;
  const sube = d => {
    nivel = Math.max(0, Math.min(100, nivel + d));
    m.w.pon_valor(0, nivel); m.pinta();
    $('span', volu).textContent = nivel; $('b', volu).style.width = nivel + '%';
    volu.classList.add('ve'); clearTimeout(tv); tv = setTimeout(() => volu.classList.remove('ve'), 1400);
  };
  const pulsa = k => {
    toma();
    if (k === 'on') { if (modo === 'off') { cierra(); m.w.inicio(); m.pinta() } else apaga(); return }
    if (modo === 'off') return;
    if (k === 'yt') { if (modo !== 'lista') { m.w.inicio(); m.pinta(); youtube() } return }
    if (k === 'fu') { cierra(); m.w.inicio(); m.w.tecla(8); for (const q of [1, 4]) m.w.tecla(q); return void m.pinta() }
    if (k === 'v+' || k === 'v-') return sube(k === 'v+' ? 5 : -5);
    m.tecla(+k);
  };
  // OK mantenido: tomar una app, como en la TV
  let largo = 0, hecho = false;
  donde.addEventListener('pointerdown', e => { hecho = false; if (e.target.closest('[data-k="4"]')) largo = setTimeout(() => { hecho = true; pulsa(5) }, 650) });
  for (const q of ['pointerup', 'pointerleave', 'pointercancel']) donde.addEventListener(q, () => clearTimeout(largo));
  donde.addEventListener('click', e => { const b = e.target.closest('[data-k]'); if (b && !hecho) pulsa(b.dataset.k); hecho = false });
}
