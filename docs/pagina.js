// La página: una sola TV que viaja por las secciones, los pasos como una mano de cartas y el recorrido.
document.documentElement.classList.add('js');
// x: 1 = TV a la derecha; g, rx, rz: cómo se inclina; z: tamaño; l: luz; e: qué enseña; k: teclas que repite; q: qué se puede cambiar
const ESCENAS = {
  prueba: { x: 1, g: -13, rx: 3, l: '#1d6a86', e: {}, k: [3, 3, 1, 2, 2, 0] },
  estilos: { x: 1, g: -9, rx: -4, rz: 1.5, l: '#2f7fa6', e: { le: 1, fondo: 5 }, k: [3, 3, 3, 3, 2, 2, 2, 2], q: ['le', 'ba', 'li', 'lv'] },
  mover: { x: 0, g: 13, rx: 3, l: '#8a5fc0', e: { le: 1, fondo: 12, an: 1 }, k: [3, 3, 3, -1, -1, -1, 2, 2, 2], q: ['an', 'lt', 'ls', 'lc'] },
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
  let va = '', gira = 0, r = 0, f = 1;
  const suelta = () => { clearInterval(gira); m.corta(); pant.classList.remove('va'); dice.textContent = saludo };
  const recorre = recorrido(m, pant, t => dice.textContent = t || saludo, () => pant.classList.add('va'));
  juega(m, suelta);
  $('#rec').onclick = recorre;
  for (const x of xs) if (ESCENAS[x.id].q) ESCENAS[x.id].pinta = mandos($('.t', x), m, ESCENAS[x.id].q);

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
    if (!quieto) gira = setInterval(() => m.ve && !document.hidden && pon((r + 1) % 12, r % 2 ? (f + 5) % 17 : f), 1600);
  };
  const centro = new IntersectionObserver(l => l.forEach(e => e.isIntersecting && llega(e.target.id)), { rootMargin: matchMedia('(max-width:820px)').matches ? '-62% 0px -37% 0px' : '-49% 0px -49% 0px' });
  xs.forEach(x => centro.observe(x));

  m.avisa = k => { const b = $(`#control [data-k="${k === 5 ? 4 : k}"]`); if (b) { b.classList.add('da'); setTimeout(() => b.classList.remove('da'), 180) } };
  control.onclick = e => {
    const b = e.target.closest('[data-k]');
    if (!b) return;
    if (!m.mia) { suelta(); m.v++; m.mia = 1 }
    m.tecla(+b.dataset.k);
  };
  if (!quieto && matchMedia('(hover:hover)').matches) addEventListener('pointermove', e => {
    pant.style.setProperty('--mx', ((e.clientX / innerWidth - .5) * 7).toFixed(2));
    pant.style.setProperty('--my', ((.5 - e.clientY / innerHeight) * 5).toFixed(2));
  }, { passive: true });
})();
