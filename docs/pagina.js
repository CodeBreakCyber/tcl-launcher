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

  // tomar una app, llevarla, soltarla o quitarla: qué está tomado lo dice el propio menú
  const APPS = [['YouTube', 0], ['TV Box', 7], ['TV en vivo', 6], ['USB', 3], ['Internet', 2], ['Celular', 5]];
  const apps = grupo('orden', 'Toma una app', APPS.map(([n, a]) => `<button type="button" data-a="${a}">${n}</button>`).join(''));
  const lleva = grupo('orden', 'Muévela y suéltala', '<button type="button" data-t="2" aria-label="A la izquierda">◀</button><button type="button" data-t="4">Soltar</button><button type="button" data-t="3" aria-label="A la derecha">▶</button>');
  const quita = grupo('orden', 'O sácala', '<button type="button" data-t="8">Quitar del menú</button><button type="button" data-t="todo">Restaurar todas</button>');
  $('div', quita).style.setProperty('--n', 2);
  const alDia = () => {
    if (va !== 'orden') return;
    const t = m.w.tomada();
    $$('[data-a]', apps).forEach(b => {
      const esta = m.w.esta(+b.dataset.a), n = APPS.find(x => x[1] === +b.dataset.a)[0];
      b.setAttribute('aria-pressed', t === +b.dataset.a + 1);
      b.classList.toggle('fuera', !esta);
      b.textContent = esta ? n : '+ ' + n;
    });
    $$('[data-t]:not([data-t=todo])', $('#orden')).forEach(b => b.disabled = !t);
  };
  m.cambia = alDia;
  ESCENAS.orden.pinta = alDia;
  $('#orden').addEventListener('click', async e => {
    const { a, t } = e.target.closest('button')?.dataset ?? {};
    if (a === undefined && !t) return;
    m.v++;
    m.dibujo = 0;
    if (a !== undefined) { m.w.toma(+a); m.pinta() }
    else if (t === 'todo') await m.escena(ESCENAS.orden.e);
    else if (m.w.tomada()) m.tecla(+t);
    alDia();
  });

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
