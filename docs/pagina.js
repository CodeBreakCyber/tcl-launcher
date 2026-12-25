// La página: una sola TV que viaja por las secciones, los pasos como una mano de cartas y el recorrido.
document.documentElement.classList.add('js');
// x: 1 = TV a la derecha; g, rx, rz: cómo se inclina; z: tamaño; l: luz; e: qué enseña; k: teclas que repite; q: qué se puede cambiar
const ESCENAS = {
  prueba: { x: 1, g: -13, rx: 3, l: '#1d6a86', e: {}, k: [3, 3, 1, { le: 1, fondo: 12, an: 1 }, 3, 3, 3, 3, { le: 2, fondo: 6 }, 3, 3, 3, { le: 3, fondo: 0 }, 3, 1, 2, { le: 1, li: 2, fondo: 5, an: 0 }, 3, 3, 3, { le: 0, li: 0, fondo: 3 }] },
  estilos: { x: 1, g: -9, rx: -4, rz: 1.5, l: '#2f7fa6', e: { le: 1, fondo: 5 }, k: [3, 3, 3, 3, 2, 2, 2, 2], q: ['le', 'li'] },
  mover: { x: 0, g: 13, rx: 3, l: '#8a5fc0', e: { le: 1, fondo: 12, an: 1, ls: 2 }, k: [3, 3, 3, -1, -1, -1, 2, 2, 2], q: ['an', 'ls', 'lc'] },
  orden: { x: 1, g: -15, rx: 6, rz: -2, z: .96, l: '#35a06b', e: { le: 2, fondo: 6 }, k: [7, 5, 3, 3, 3, 4, -1] },
  canales: { x: 0, g: 9, rx: -5, rz: -1.5, z: 1.03, l: '#c4643f', e: { fondo: 3, teclas: [3, 3, 4] }, k: [1, 1, 1, 0, 0, 0] },
  imagen: { x: 1, g: -11, rx: 5, l: '#5a62c8', e: { le: 3, fondo: 0, teclas: [8, 1, 1, 4, 4] }, k: [1, 3, 3, 2, 2, 0] },
  relojes: { x: 0, g: 12, rx: 2, rz: 1.5, l: '#c99734', e: { le: 1, fondo: 1 } },
};

// instalar
let abierta = 0, reloj = 0;
const mazos = $$('.mazo');
const abre = i => { abierta = i; mazos.forEach(z => $$('li', z).forEach((a, k) => a.classList.toggle('on', k === i))) };
sistemas($('#so'), s => { mazos.forEach(z => z.hidden = z.dataset.s !== s); abre(0) });
mazos.forEach(z => z.addEventListener('click', e => {
  const a = e.target.closest('li');
  if (a && !e.target.closest('a')) { clearInterval(reloj); abre($$('li', z).indexOf(a)) }
}));
mira([$('#instalar')], () => {
  if (reloj) return;
  mazos.forEach(z => z.classList.add('ya'));
  setTimeout(() => mazos.forEach(z => z.classList.add('lista')), 1300);
  reloj = quieto ? 1 : setInterval(() => abre((abierta + 1) % 6), 4200);
}, { threshold: .15 });

mira([$('.banda')], e => e.classList.add('ya'));

(async () => {
  const pant = $('#pant'), caja = $('.caja3'), dice = $('#dice'), control = $('#control'), saludo = dice.textContent, xs = $$('.x');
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
  for (const x of xs) if (ESCENAS[x.id].q) ESCENAS[x.id].pinta = mandos($('.t', x), m, ESCENAS[x.id].q);

  // tarjetas con mandos propios: cada botón mueve la TV
  const grupo = (id, titulo, dentro, antes) => {
    const g = document.createElement('div');
    g.className = 'mando';
    g.innerHTML = `<span>${titulo}</span><div style="--n:3">${dentro}</div>`;
    $('#' + id + ' .t').insertBefore(g, antes ?? null);
    return g;
  };
  const marca = (z, b) => $$('button', z).forEach(q => q.setAttribute('aria-pressed', q === b));

  // Los iconos se agarran en la propia TV: hay un botón invisible sobre cada uno,
  // así el navegador acierta aunque la TV esté inclinada, y también sirve el teclado.
  const NOMBRES = ['YouTube', 'Netflix', 'Internet', 'Mi USB', 'Archivos', 'Ver mi celular', 'TV en vivo', 'TV Box'];
  pant.insertAdjacentHTML('beforeend', '<div class="agarra" hidden><div class="saca"><svg viewBox="0 0 24 24"><path d="M4 7h16M9 7V4h6v3M6.500 7l1 13h9l1-13M10 11v5M14 11v5"/></svg>Quitar</div><p role="status"></p></div>');
  const agarra = $('.agarra', pant), saca = $('.saca', agarra), pista = $('p', agarra);
  const vuelve = grupo('orden', 'Volver a agregar', '');
  let yo = false, sabe = false, movio = false, fuera = false, dedo = null, antes = false;
  const puestos = () => $$('button', agarra).filter(b => !b.hidden);
  const alDia = () => {
    agarra.hidden = va !== 'orden';
    if (agarra.hidden) return;
    const w = m.w, t = w.tomada() - 1;
    let n = 0, en = 0;
    for (; w.cual(n) >= 0; n++) {
      const b = $$('button', agarra)[n] ?? agarra.appendChild(Object.assign(document.createElement('button'), { type: 'button' }));
      const [x, y, an, al] = [0, 1, 2, 3].map(q => w.caja(n, q)), a = w.cual(n);
      b.hidden = false;
      b.style.cssText = `left:${x / 12.8}%;top:${y / 7.2}%;width:${an / 12.8}%;height:${al / 7.2}%`;
      b.setAttribute('aria-label', a === t ? `${NOMBRES[a]}, tomada: flechas para mover, Supr para quitar` : `Mover ${NOMBRES[a]}`);
      if (a === t) en = n;
    }
    $$('button', agarra).slice(n).forEach(b => b.hidden = true);
    agarra.classList.toggle('con', t >= 0);
    agarra.classList.toggle('yo', yo && t >= 0);
    saca.classList.toggle('ya', fuera);
    pista.textContent = t < 0 ? (sabe ? '' : 'Agarra un icono') : fuera ? 'Suéltalo para quitarlo' : movio ? 'Suéltalo donde quieras' : 'Muévelo';
    pista.style.left = Math.max(12, Math.min(88, (w.caja(en, 0) + w.caja(en, 2) / 2) / 12.8)) + '%';
    pista.style.top = w.caja(en, 1) / 7.2 + '%';
    const no = NOMBRES.map((_, a) => a).filter(a => !w.esta(a) && quitadas.has(a));
    vuelve.hidden = !no.length;
    $('div', vuelve).innerHTML = no.map(a => `<button type="button" data-a="${a}">+ ${NOMBRES[a]}</button>`).join('');
  };
  const quitadas = new Set();
  const mio = () => { m.v++; m.dibujo = 0; yo = true };
  const toma = a => { mio(); movio = fuera = false; m.w.toma(a); m.pinta(); alDia() };
  const lleva = j => { if (m.w.cual(j) !== m.w.tomada() - 1) { movio = true; m.w.lleva(j); m.pinta() } alDia() };
  const deja = () => {
    const a = m.w.tomada() - 1;
    if (a < 0) return;
    if (fuera) quitadas.add(a);
    sabe = true;
    m.tecla(fuera ? 8 : 4);
    fuera = movio = false;
    alDia();
  };
  const cerca = x => {
    let j = 0, d = 1e9;
    puestos().forEach((b, i) => { const r = b.getBoundingClientRect(), q = Math.abs(r.left + r.width / 2 - x); if (q < d) [d, j] = [q, i] });
    return j;
  };
  agarra.addEventListener('pointerdown', e => {
    if (e.button || dedo !== null) return;
    const b = e.target.closest('button'), t = m.w.tomada() - 1;
    if (!b && !e.target.closest('.saca')) return;
    dedo = e.pointerId;
    // si ya estaba tomada de un toque, el segundo toque dice dónde dejarla
    antes = yo && t >= 0;
    if (!b) { fuera = true; alDia() }
    else if (antes) lleva(puestos().indexOf(b));
    else toma(m.w.cual(puestos().indexOf(b)));
  });
  addEventListener('pointermove', e => {
    if (e.pointerId !== dedo) return;
    fuera = !!document.elementFromPoint(e.clientX, e.clientY)?.closest('.saca');
    if (fuera) { movio = true; alDia() } else lleva(cerca(e.clientX));
  });
  const alza = e => {
    if (e.pointerId !== dedo) return;
    dedo = null;
    if (e.type === 'pointercancel') fuera = false;
    if (antes || movio) deja();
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
    else if (e.key === 'Delete' && t >= 0 && yo) { fuera = true; deja(); ir(i) }
    else return;
    e.preventDefault();
  });
  vuelve.addEventListener('click', e => {
    const a = e.target.dataset.a;
    if (a === undefined) return;
    quitadas.delete(+a);
    m.w.toma(+a);
    mio();
    m.tecla(4);
  });
  m.cambia = k => { if (!yo) movio = k === 2 || k === 3; alDia() };
  ESCENAS.orden.pinta = () => { yo = movio = fuera = false; dedo = null; quitadas.clear(); alDia() };

  const vivo = grupo('canales', 'Pruébalo', [['ver', 'Ver un canal'], ['otro', 'Cambiar de canal'], ['lista', 'Volver a la lista'], ['mio', 'Añadir el tuyo']].map(([k, n]) => `<button type="button" data-c="${k}">${n}</button>`).join(''));
  $('div', vivo).style.setProperty('--n', 2);
  vivo.onclick = e => {
    const k = e.target.dataset.c, base = ESCENAS.canales.e;
    if (!k) return;
    marca(vivo, k === 'otro' ? $('[data-c=ver]', vivo) : e.target);
    if (k === 'ver' || k === 'otro') { m.v++; return m.canal(k === 'otro' ? 1 : 0) }
    m.cierra();
    m.escena(k === 'mio' ? { ...base, teclas: [...base.teclas, 1, 1, 1, 1, 4] } : base);
  };
  ESCENAS.canales.pinta = () => marca(vivo);

  // [nombre, valor de fábrica, número del ajuste, teclas para llegar a su renglón]
  const NIVELES = [['Brillo', 50, 3, [4, 1]], ['Color', 50, 5, [4, 1, 1, 1]], ['Graves', 50, 9, [1, 4, 1, 1, 1]]];
  const imagen = $('#imagen');
  $('.t', imagen).insertAdjacentHTML('beforeend', `<div class="niveles">${NIVELES.map(([n, v], i) => `<label><span>${n}</span><input type="range" min="0" max="100" value="${v}" data-i="${i}"><output>${v}</output></label>`).join('')}</div>`);
  let renglon = '';
  const nivel = async q => {
    const [, , cual, teclas] = NIVELES[q.dataset.i];
    q.nextElementSibling.value = q.value;
    m.w.pon_valor(cual, +q.value);
    if (renglon !== q.dataset.i + '/' + m.v) {
      const y = m.v + 1;
      renglon = q.dataset.i + '/' + y;
      await m.escena({ ...ESCENAS.imagen.e, teclas: [8, 1, 1, 4, ...teclas] });
    } else m.pinta();
  };
  imagen.addEventListener('input', e => nivel(e.target));
  const fabrica = () => $$('input', imagen).forEach((q, i) => { q.value = q.nextElementSibling.value = NIVELES[i][1]; m.w.pon_valor(NIVELES[i][2], NIVELES[i][1]) });
  ESCENAS.imagen.pinta = fabrica;

  const relojes = $('#relojes');
  const pon = async (a, b) => {
    r = a; m.w.pon_reloj(r); m.w.todo();
    if (b !== f) await m.foto(f = b);
    m.pinta();
    $$('[data-r]', relojes).forEach(q => q.setAttribute('aria-pressed', +q.dataset.r === r));
    $$('[data-f]', relojes).forEach(q => q.setAttribute('aria-pressed', +q.dataset.f === f));
  };
  relojes.addEventListener('click', e => {
    const b = e.target.closest('[data-r],[data-f]');
    if (b) { clearInterval(gira); pon(+(b.dataset.r ?? r), +(b.dataset.f ?? f)) }
  });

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
  // en el celular el control va debajo del texto; en pantalla grande, al lado de la TV
  const angosta = matchMedia('(max-width:820px)'), casa = control.parentNode;
  const mueve = () => angosta.matches ? $('#prueba .t').append(control) : casa.append(control);
  angosta.addEventListener('change', mueve);
  mueve();

  m.avisa = k => { const b = $(`#control [data-k="${k === 5 ? 4 : k}"]`); if (b) { b.classList.add('da'); setTimeout(() => b.classList.remove('da'), 180) } };
  if (!quieto && matchMedia('(hover:hover)').matches) addEventListener('pointermove', e => {
    pant.style.setProperty('--mx', ((e.clientX / innerWidth - .5) * 7).toFixed(2));
    pant.style.setProperty('--my', ((.5 - e.clientY / innerHeight) * 5).toFixed(2));
  }, { passive: true });
})();
