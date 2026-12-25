// La página: una TV en cada tarjeta, los pasos como una mano de cartas y el recorrido.
document.documentElement.classList.add('js');
const VIDA = {
  estilos: { e: { le: 1, fondo: 5 }, k: [3, 3, 3, 3, 2, 2, 2, 2], q: ['le', 'ba', 'li', 'lv'] },
  mover: { e: { le: 1, fondo: 12, an: 1 }, k: [3, 3, 3, -1, -1, -1, 2, 2, 2], q: ['an', 'lt', 'ls', 'lc'] },
  orden: { e: { le: 2, fondo: 6 }, k: [7, 5, 3, 3, 3, 4, -1] },
  canales: { e: { fondo: 3, teclas: [3, 3, 4] }, k: [1, 1, 1, 0, 0, 0] },
  imagen: { e: { le: 3, fondo: 0, teclas: [8, 1, 1, 4, 4] }, k: [1, 3, 3, 2, 2, 0] },
  relojes: { e: { le: 1, fondo: 1 } },
};
const tarjetas = $$('.k');
mira(tarjetas, async e => {
  e.classList.add('ya');
  const s = VIDA[e.id];
  if (s.hecho) return;
  s.hecho = 1;
  const m = await Menu.crea($('canvas', e));
  juega(m);
  const y = await m.escena(s.e);
  if (s.q) mandos($('.tx', e), m, s.q);
  if (s.k) return void m.vive(s.k, y);
  // relojes y fondos: cambian solos hasta que alguien toca uno
  let r = 0, f = 1, solo = !quieto;
  const pon = async (a, b) => {
    r = a; m.w.pon_reloj(r); m.w.todo();
    if (b !== f) await m.foto(f = b);
    m.pinta();
    $$('[data-r]', e).forEach(x => x.setAttribute('aria-pressed', +x.dataset.r === r));
    $$('[data-f]', e).forEach(x => x.setAttribute('aria-pressed', +x.dataset.f === f));
  };
  pon(0, 1);
  e.addEventListener('click', ev => {
    const b = ev.target.closest('[data-r],[data-f]');
    if (!b) return;
    solo = false;
    pon(+(b.dataset.r ?? r), +(b.dataset.f ?? f));
  });
  setInterval(() => solo && m.ve && !m.mia && !document.hidden && pon((r + 1) % 12, r % 2 ? (f + 5) % 17 : f), 1600);
}, { threshold: .15 });

// la tarjeta que queda debajo se encoge un poco; una más alta que la pantalla se deja leer entera antes de taparse
const mide = () => tarjetas.forEach(k => k.style.setProperty('--to', Math.min(innerHeight * .04, innerHeight - k.offsetHeight - 70) + 'px'));
let pide = 0;
const encoge = () => {
  pide = 0;
  const t = tarjetas.map(k => k.getBoundingClientRect().top), alto = tarjetas.map(k => k.offsetHeight);
  tarjetas.forEach((k, i) => {
    const q = i + 1 < t.length ? Math.max(0, Math.min(1, 1 - (t[i + 1] - t[i]) / innerHeight)) : 0;
    k.style.setProperty('--e', quieto ? 1 : (1 - q * .06).toFixed(4));
    // más larga que la que la tapa: se apaga para no asomar por debajo
    k.style.opacity = Math.min(...alto.slice(i)) < alto[i] ? Math.max(0, Math.min(1, 1 - (q - .45) / .35)).toFixed(3) : 1;
  });
};
addEventListener('scroll', () => pide ||= requestAnimationFrame(encoge), { passive: true });
addEventListener('resize', mide);
new ResizeObserver(mide).observe($('#cascada'));
mide();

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

// la TV de arriba: recorrido, control y teclado
(async () => {
  const m = await Menu.crea($('#tv')), pant = $('#pant'), dice = $('#dice'), saludo = dice.textContent;
  const suelta = () => { m.corta(); pant.classList.remove('va'); dice.textContent = saludo };
  const va = recorrido(m, pant, t => dice.textContent = t || saludo, () => pant.classList.add('va'));
  juega(m, suelta);
  $('#rec').onclick = va;
  m.avisa = k => { const b = $(`#control [data-k="${k === 5 ? 4 : k}"]`); if (b) { b.classList.add('da'); setTimeout(() => b.classList.remove('da'), 180) } };
  $('#control').onclick = e => {
    const b = e.target.closest('[data-k]');
    if (!b) return;
    if (!m.mia) { suelta(); m.v++; m.mia = 1 }
    m.tecla(+b.dataset.k);
  };
  if (!quieto && matchMedia('(hover:hover)').matches) $('.h').addEventListener('pointermove', e => {
    pant.style.setProperty('--gx', (e.clientX / innerWidth - .5) * 14);
    pant.style.setProperty('--gy', (.5 - e.clientY / innerHeight) * 8);
  });
  m.vive([3, 3, 1, 2, 2, 0], await m.escena({}));
})();
