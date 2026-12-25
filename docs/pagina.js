// La página: una sola TV que viaja por las secciones, los pasos como una mano de cartas y el recorrido.
document.documentElement.classList.add('js');
// x: 1 = TV a la derecha; g, rx, rz: cómo se inclina; z: tamaño; l: luz; e: qué enseña; k: teclas que repite
const ESCENAS = {
  prueba: { x: 1, g: -13, rx: 3, l: '#1d6a86', e: {}, k: [3, 3, 1, { le: 1, fondo: 12, an: 1 }, 3, 3, 3, 3, { le: 2, fondo: 6 }, 3, 3, 3, { le: 3, fondo: 0 }, 3, 1, 2, { le: 1, li: 2, fondo: 5, an: 0 }, 3, 3, 3, { le: 0, li: 0, fondo: 3 }] },
  estilos: { x: 1, g: -9, rx: -4, rz: 1.5, l: '#2f7fa6', e: { le: 1, fondo: 5 }, k: [3, 3, 3, { le: 2, fondo: 6 }, 3, 3, 3, { le: 3, fondo: 0 }, 3, 1, 2, { le: 0, fondo: 3 }, 3, 3, 1, { le: 1, li: 1, fondo: 5 }, 3, 3, 3, { li: 2 }, 3, 3, 3, { li: 0 }] },
  mover: { x: 0, g: 13, rx: 3, l: '#8a5fc0', e: { le: 1, fondo: 12, an: 0 }, k: [3, 3, 3, -1, { an: 1 }, 3, 3, 3, 2, { an: 2, ls: 2 }, 3, 3, 3, 2, { an: 3, ls: 1 }, 3, 3, 3, 2, { an: 0, ls: 0 }] },
  orden: { x: 1, g: -15, rx: 6, rz: -2, z: .96, l: '#35a06b', e: { le: 2, fondo: 6 }, k: [7, 8, -1, 0, 3, 3, 3, 4, -1, 8, -1, 6, -1] },
  canales: { x: 0, g: 9, rx: -5, rz: -1.5, z: 1.03, l: '#c4643f', e: { fondo: 3, teclas: [3, 3, 4] }, k: [1, 1, 1, m => m.canal(0), -1, m => m.canal(1), -1, m => m.cierra(), 0, 0, 0] },
  imagen: { x: 1, g: -11, rx: 5, l: '#5a62c8', e: { le: 3, fondo: 0, teclas: [9, 1, 1, 4, 4] }, k: [1, 3, 3, 2, 2, 0] },
  relojes: { x: 0, g: 12, rx: 2, rz: 1.5, l: '#c99734', e: { le: 1, fondo: 1 } },
};

// instalar
// las tarjetas son un carrusel que se desliza con el dedo; aquí solo se les dice qué tan lejos del centro van
let abierta = 0, reloj = 0, tocado = false, ancho = innerWidth;
const mazos = $$('.mazo'), pasos = $('#pasos'), mazo = () => mazos.find(z => !z.hidden);
const flecha = (d, n) => `<button type="button" class="ir" data-d="${d}" aria-label="${n}"><svg viewBox="0 0 24 24"><path d="${d < 0 ? 'M15 5l-7 7 7 7' : 'M9 5l7 7-7 7'}"/></svg></button>`;
pasos.innerHTML = flecha(-1, 'Paso anterior') + [1, 2, 3, 4, 5, 6].map(n => `<button type="button" class="p" aria-label="Paso ${n}"><i></i></button>`).join('') + flecha(1, 'Paso siguiente');
$$('.mazo svg *').forEach(e => e.setAttribute('pathLength', 1));
const coloca = () => {
  const z = mazo(), c = z.scrollLeft + z.clientWidth / 2, ls = $$('li', z);
  const lejos = ls.map(a => (a.offsetLeft + a.offsetWidth / 2 - c) / (a.offsetWidth + parseFloat(getComputedStyle(z).columnGap)));
  abierta = lejos.reduce((m, d, k) => Math.abs(d) < Math.abs(lejos[m]) ? k : m, 0);
  ls.forEach((a, k) => {
    const d = Math.max(-1, Math.min(1, lejos[k]));
    a.style.setProperty('--d', d.toFixed(3));
    a.style.setProperty('--a', Math.abs(d).toFixed(3));
    a.classList.toggle('on', k === abierta);
  });
  $$('.p', pasos).forEach((b, k) => k === abierta ? b.setAttribute('aria-current', 'step') : b.removeAttribute('aria-current'));
  const [antes, sigue] = $$('.ir', pasos);
  antes.disabled = !abierta;
  sigue.disabled = abierta === ls.length - 1;
};
const abre = (k, suave = !quieto) => {
  const z = mazo(), a = $$('li', z)[Math.max(0, Math.min(5, k))];
  z.scrollTo({ left: a.offsetLeft + a.offsetWidth / 2 - z.clientWidth / 2, behavior: suave ? 'smooth' : 'instant' });
};
const mide = () => $('#instalar').style.setProperty('--v', document.documentElement.clientWidth + 'px');
mide();
sistemas($('#so'), s => { mazos.forEach(z => z.hidden = z.dataset.s !== s); abre(0, false); coloca() });
const para = () => { tocado = true; clearInterval(reloj) };
mazos.forEach(z => {
  let pide = 0;
  z.addEventListener('scroll', () => pide ||= requestAnimationFrame(() => { pide = 0; coloca() }), { passive: true });
  for (const e of ['pointerdown', 'wheel', 'focusin']) z.addEventListener(e, para, { passive: true });
  z.addEventListener('click', e => { const i = $$('li', z).indexOf(e.target.closest('li')); if (i >= 0 && i !== abierta) { e.preventDefault(); abre(i) } });
});
pasos.onclick = e => {
  const b = e.target.closest('button');
  if (!b) return;
  para();
  abre(b.dataset.d ? abierta + +b.dataset.d : $$('.p', pasos).indexOf(b));
};
addEventListener('resize', () => {
  if (innerWidth === ancho) return; // en el celular también avisa al esconderse la barra
  ancho = innerWidth;
  mide();
  abre(abierta, false); coloca() });
// las tarjetas solo se pasan solas mientras se ve la sección, no cuando ya la dejaste atrás
let veInst = false;
new IntersectionObserver(([e]) => { veInst = e.isIntersecting }, { threshold: .15 }).observe($('#instalar'));
mira([$('#instalar')], () => {
  if (reloj) return;
  mazos.forEach(z => z.classList.add('ya'));
  setTimeout(() => mazos.forEach(z => z.classList.add('lista')), 1500);
  // enseña los pasos una vez y vuelve al primero; si alguien toca, se queda donde lo dejó
  reloj = quieto ? 1 : setInterval(() => {
    if (tocado || document.hidden || !veInst) return;
    if (abierta === 5) para();
    abre((abierta + 1) % 6);
  }, 4200);
}, { threshold: .15 });

// los enlaces de la página saltan a su sitio sin cruzar todas las secciones
document.addEventListener('click', async e => {
  const a = e.target.closest('a[href^="#"]'), z = a && $(a.hash || 'body');
  if (!z || e.ctrlKey || e.metaKey || e.shiftKey) return;
  e.preventDefault();
  document.documentElement.classList.add('salta');
  if (!quieto) await ms(150);
  if (location.hash !== a.hash) location.hash = a.hash;
  z.scrollIntoView();
  requestAnimationFrame(() => requestAnimationFrame(() => document.documentElement.classList.remove('salta')));
});

mira([$('.banda')], e => e.classList.add('ya'));

(async () => {
  const pant = $('#pant'), caja = $('.caja3'), dice = $('#dice'), control = $('#control'), saludo = dice.textContent, xs = $$('.x');
  // el control ocupa su sitio desde el principio, sin esperar al menú: en el celular va debajo del texto; en pantalla grande, al lado de la TV
  const angosta = matchMedia('(max-width:820px)'), casa = control.parentNode;
  const mueve = () => angosta.matches ? $('#prueba .t').append(control) : casa.append(control);
  control.innerHTML = TECLAS_CONTROL;
  // una pista «Pruébalo» con flecha encima del control, hasta que alguien lo usa
  control.insertAdjacentHTML('beforeend', '<b class="prueb" aria-hidden="true">Pruébalo</b>');
  for (const ev of ['pointerdown', 'keydown']) control.addEventListener(ev, () => control.classList.add('usado'));
  angosta.addEventListener('change', mueve);
  mueve();
  // y ahí cada cosa aparece cuando el dedo llega a ella
  mira($$('.x .t > *'), e => e.classList.add('sale'), { rootMargin: '0px 0px -7% 0px', threshold: .12 });
  const m = await Menu.crea($('#tv'));
  // la luz de la foto llena la pantalla y cambia con ella
  const luces = $$('.amb canvas'), chica = document.createElement('canvas');
  let cual = 0, vez = 0;
  chica.width = 12; chica.height = 7;
  // se desenfoca una sola vez por foto: se achica mucho y se vuelve a agrandar
  m.luz = async i => {
    const foto = new Image(), v = ++vez;
    foto.src = `mini/${i}.jpg`;
    await foto.decode();
    if (v !== vez) return;
    luces[cual].classList.remove('ve');
    cual ^= 1;
    const c = chica.getContext('2d'), x = luces[cual].getContext('2d');
    c.drawImage(foto, 0, 0, 12, 7);
    x.imageSmoothingQuality = 'high';
    x.drawImage(chica, .5, .5, 11, 6, 0, 0, 160, 90);
    x.fillStyle = '#0b0d1470';
    x.fillRect(0, 0, 160, 90);
    luces[cual].classList.add('ve');
  };
  let va = '', gira = 0, r = 0, f = 1;
  const esc = $('#esc'), sub = $('#sub');
  const suelta = () => { clearInterval(gira); m.corta(); m.cierra?.(); esc.classList.remove('cine'); pant.classList.remove('va'); dice.textContent = saludo };
  const recorre = recorrido(m, pant, t => { dice.textContent = t || saludo; sub.textContent = t }, () => {
    // la TV pasa al centro, tan grande como quepa, y al terminar ofrece repetir
    pant.classList.add('va');
    const z = Math.min(innerWidth * .9 / pant.offsetWidth, (innerHeight - 130) / pant.offsetHeight);
    // la escala parte del centro de la caja, que incluye el control de abajo
    caja.style.setProperty('--cz', z);
    caja.style.setProperty('--cy', (innerHeight - 90) / 2 - caja.offsetTop - caja.offsetHeight / 2 + (caja.offsetHeight - pant.offsetHeight) / 2 * z + 'px');
    esc.classList.add('cine');
    scrollTo({ top: esc.offsetTop, behavior: quieto ? 'auto' : 'smooth' });
  });
  const sale = () => { suelta(); m.v++; va = ''; llega('prueba') };
  $('#sal').onclick = sale;
  $('.tu', pant).addEventListener('click', suelta);
  addEventListener('keydown', e => e.key === 'Escape' && esc.classList.contains('cine') && sale());
  juega(m, suelta);
  controlTV(control, m, pant, () => { if (!m.mia) { suelta(); m.v++; m.mia = 1 } });
  $('#rec').onclick = recorre;
  // Los iconos se agarran en la propia TV: hay un botón invisible sobre cada uno,
  // así el navegador acierta aunque la TV esté inclinada, y también sirve el teclado.
  const NOMBRES = ['YouTube', 'Netflix', 'Internet', 'Mi USB', 'Archivos', 'Ver mi celular', 'TV en vivo', 'TV Box'];
  pant.insertAdjacentHTML('beforeend', '<div class="agarra" hidden><p role="status"></p></div>');
  const agarra = $('.agarra', pant), pista = $('p', agarra);
  let yo = false, sabe = false, movio = false, dedo = null, antes = false;
  const puestos = () => $$('.p', agarra).filter(b => !b.hidden);
  const alDia = () => {
    agarra.hidden = va !== 'orden';
    if (agarra.hidden) return;
    const w = m.w, t = w.tomada() - 1;
    let n = 0, en = 0;
    for (; w.cual(n) >= 0; n++) {
      if (!$$('.p', agarra)[n]) agarra.insertAdjacentHTML('beforeend', '<button type="button" class="p"></button>');
      const b = $$('.p', agarra)[n];
      const [x, y, an, al] = [0, 1, 2, 3].map(q => w.caja(n, q)), a = w.cual(n);
      b.hidden = false;
      b.style.cssText = `left:${x / 12.8}%;top:${y / 7.2}%;width:${an / 12.8}%;height:${al / 7.2}%`;
      b.setAttribute('aria-label', a === t ? `${NOMBRES[a]}, tomada: flechas para mover, Supr dos veces para quitar` : `Mover ${NOMBRES[a]}`);
      if (a === t) en = n;
    }
    $$('.p', agarra).slice(n).forEach(b => b.hidden = true);
    agarra.classList.toggle('con', t >= 0);
    agarra.classList.toggle('yo', yo && t >= 0);
    pista.textContent = t < 0 ? (sabe ? '' : 'Agarra un icono') : w.volteada() ? 'Arriba: mover · Abajo: quitar' : movio ? 'Suéltalo donde quieras' : yo ? 'Muévelo, o tócalo para ver opciones' : 'Muévelo';
    pista.style.left = Math.max(yo && !movio ? 24 : 12, Math.min(yo && !movio ? 76 : 88, (w.caja(en, 0) + w.caja(en, 2) / 2) / 12.8)) + '%';
    pista.style.top = w.caja(en, 1) / 7.2 + '%';
  };
  const mio = () => { m.v++; m.dibujo = 0; yo = true };
  const toma = a => { mio(); movio = false; m.w.toma(a); m.pinta(); alDia() };
  const lleva = j => { if (m.w.cual(j) !== m.w.tomada() - 1) { movio = true; m.w.lleva(j); m.pinta() } alDia() };
  const deja = () => {
    const a = m.w.tomada() - 1;
    if (a < 0) return;
    sabe = true;
    m.tecla(4);
    movio = false;
    alDia();
  };
  const cerca = x => {
    let j = 0, d = 1e9;
    puestos().forEach((b, i) => { const r = b.getBoundingClientRect(), q = Math.abs(r.left + r.width / 2 - x); if (q < d) [d, j] = [q, i] });
    return j;
  };
  agarra.addEventListener('pointerdown', e => {
    const b = e.target.closest('.p'), t = m.w.tomada() - 1;
    if (!b || e.button || dedo !== null) return;
    dedo = e.pointerId;
    // si ya estaba tomada de un toque, el segundo toque dice dónde dejarla
    antes = yo && t >= 0;
    const i = puestos().indexOf(b), misma = m.w.cual(i) === t;
    // lo mismo que en la TV: Editar la voltea; tocar arriba la mueve, abajo la quita y fuera la regresa
    if (antes && (misma || m.w.volteada())) {
      antes = false;
      dedo = null;
      sabe = true;
      const z = b.getBoundingClientRect();
      m.tecla(!m.w.volteada() ? 5 : !misma ? 6 : m.w.confirmando() ? 4 : e.clientY < z.top + z.height * .3 ? 0 : 1);
    } else if (antes) lleva(i);
    else toma(m.w.cual(i));
  });
  addEventListener('pointermove', e => {
    if (e.pointerId === dedo) lleva(cerca(e.clientX));
  });
  const alza = e => {
    if (e.pointerId !== dedo) return;
    dedo = null;
    // si el dedo iba a bajar la página, el icono se suelta donde estaba
    if (antes || movio || e.type === 'pointercancel') deja();
  };
  addEventListener('pointerup', alza);
  addEventListener('pointercancel', alza);
  agarra.addEventListener('keydown', e => {
    const i = puestos().indexOf(e.target), t = m.w.tomada() - 1, d = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (i < 0) return;
    const ir = j => puestos()[Math.max(0, Math.min(puestos().length - 1, j))]?.focus({ preventScroll: true });
    if (e.key === 'Enter' || e.key === ' ') t >= 0 && yo ? deja() : toma(m.w.cual(i));
    else if (d && t >= 0 && yo) { lleva(Math.max(0, i + d)); ir(i + d) }
    else if (d) ir(i + d);
    else if (e.key === 'Delete' && t >= 0 && yo) m.tecla(m.w.confirmando() ? 4 : m.w.volteada() ? 1 : 5);
    else if (e.key === 'Escape' && t >= 0 && yo) m.tecla(6);
    else return;
    e.preventDefault();
  });
  m.cambia = k => { if (!yo) movio = k === 2 || k === 3; alDia() };
  ESCENAS.orden.pinta = () => { yo = movio = false; dedo = null; alDia() };

  const pon = async (a, b) => {
    m.w.pon_reloj(r = a); m.w.todo();
    if (b !== f) await m.foto(f = b);
    m.pinta();
  };

  // la TV va a la sección que está en el centro
  const llega = async id => {
    if (id === va) return;
    const primera = !va, s = ESCENAS[va = id], q = caja.style;
    suelta();
    m.mia = 0;
    xs.forEach(x => x.classList.toggle('on', x.id === id));
    control.classList.toggle('no', id !== 'prueba');
    agarra.hidden = true;
    q.setProperty('--x', s.x ? '65%' : '0%');
    for (const [k, v] of [['g', s.g], ['rx', s.rx], ['rz', s.rz ?? 0], ['z', s.z ?? 1], ['l', s.l]]) q.setProperty('--' + k, v);
    // se cambia lo que enseña a mitad del viaje
    if (!primera && !quieto) await ms(260);
    if (va !== id) return;
    const y = await m.escena(s.e);
    if (!y || va !== id) return;
    s.pinta?.();
    if (s.k) return void m.vive(s.k, y);
    f = s.e.fondo; pon(0, f);
    if (!quieto) gira = setInterval(() => m.ve && !document.hidden && pon((r + 1) % 12, r % 5 === 4 ? (f + 5) % 17 : f), 1800);
  };
  const centro = new IntersectionObserver(l => l.forEach(e => e.isIntersecting && llega(e.target.id)), { rootMargin: matchMedia('(max-width:820px)').matches ? '-62% 0px -37% 0px' : '-49% 0px -49% 0px' });
  xs.forEach(x => centro.observe(x));

  m.avisa = k => { const b = $(`#control [data-k="${k === 5 ? 4 : k}"]`); if (b) { b.classList.add('da'); setTimeout(() => b.classList.remove('da'), 180) } };
  if (!quieto && matchMedia('(hover:hover)').matches) addEventListener('pointermove', e => {
    pant.style.setProperty('--mx', ((e.clientX / innerWidth - .5) * 7).toFixed(2));
    pant.style.setProperty('--my', ((.5 - e.clientY / innerHeight) * 5).toFixed(2));
  }, { passive: true });
})();
