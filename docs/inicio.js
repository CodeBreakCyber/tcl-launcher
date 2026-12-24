// Tres preguntas: cada respuesta lleva a otra pregunta o a un resultado
{
  const P = {
    menu: [1, '¿Qué sale al encender tu TV?', [['Google TV, Android, Roku o Fire TV', 'otra'], ['Un menú propio de TCL', 'modelo']]],
    modelo: [2, '¿Qué modelo es? Míralo en la etiqueta de atrás.', [['L32S4600', 'root'], ['Otro o no sé', 'rootq']]],
    root: [3, '¿Tiene root?', [['Sí', 'si'], ['No', 'noroot'], ['No sé', 'nose']]],
    rootq: [3, '¿Tiene root?', [['Sí', 'quiza'], ['No', 'noroot'], ['No sé', 'nose']]],
  }, R = {
    si: ['bien', '✓', 'Debería servir', 'El instalador lo confirma antes de cambiar algo.', 1],
    quiza: ['duda', '?', 'Quizá', 'Depende de la versión. El instalador lo revisa y, si no coincide, no cambia nada.', 1],
    nose: ['duda', '?', 'Compruébalo', 'Abre el instalador: si no puede entrar a tu TV, te avisa y no cambia nada.', 1],
    noroot: ['mal', '✕', 'Todavía no', 'Sin root la TV está cerrada y el instalador no puede entrar.'],
    otra: ['mal', '✕', 'No sirve en esa TV', 'Usa otro sistema. Este menú es solo para TCL con Linux.'],
  }, q = document.getElementById('q'), puntos = document.querySelectorAll('.puntos i');
  const boton = (texto, hace) => { const b = document.createElement('button'); b.type = 'button'; b.textContent = texto; b.onclick = hace; return b; };
  const ve = (n, foco) => {
    const caja = document.createElement('div'); caja.className = 'opciones'; q.classList.remove('entra'); void q.offsetWidth; q.classList.add('entra');
    if (P[n]) {
      const [paso, texto, ops] = P[n], h = document.createElement('h3'); h.textContent = texto;
      caja.append(...ops.map(([t, a]) => boton(t, () => ve(a, true)))); q.replaceChildren(h, caja);
      puntos.forEach((p, i) => p.classList.toggle('ya-va', i < paso));
    } else {
      const [tipo, signo, titulo, texto, baja] = R[n], f = document.createElement('div'); f.className = 'fallo ' + tipo;
      const b = document.createElement('b'), h = document.createElement('h3'), p = document.createElement('p'); b.textContent = signo; b.ariaHidden = 'true'; h.textContent = titulo; p.textContent = texto; p.className = 'sub'; f.append(b, h, p);
      if (baja) caja.append(boton('Ir a instalar', () => document.getElementById('instalar').scrollIntoView()));
      if (n === 'noroot') caja.append(boton('¿Qué es el root?', () => document.getElementById('root').scrollIntoView({ block: 'center' })));
      if (n !== 'si') caja.append(boton('Preguntar en GitHub', () => { location.href = 'https://github.com/CodeBreakCyber/tcl-launcher/issues/new'; }));
      caja.append(boton('Empezar otra vez', () => ve('menu', true))); q.replaceChildren(f, caja); puntos.forEach(p => p.classList.add('ya-va'));
    }
    if (foco) caja.firstChild.focus({ preventScroll: true });
  };
  ve('menu');
}
// Abre los pasos del sistema que usa quien visita
{ const so = /Mac/.test(navigator.userAgent) ? 'mac' : /Linux|X11/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent) ? 'linux' : 'windows'; document.getElementById('so-' + so).checked = true; }
