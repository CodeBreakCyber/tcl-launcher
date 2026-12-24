// Marca en el índice dónde vas; en el celular el índice empieza cerrado
const chico = matchMedia('(max-width:900px)'), menu = document.querySelector('.menu'), enlaces = [...document.querySelectorAll('.indice a')];
const acomoda = () => { menu.open = !chico.matches; }; acomoda(); chico.onchange = acomoda;
enlaces.forEach(a => a.addEventListener('click', () => { if (chico.matches) menu.open = false; }));
const partes = [...document.querySelectorAll('main section, main article')];
let va; const mira = () => { va = 0; const y = partes.filter(p => p.getBoundingClientRect().top < innerHeight * .3).pop(); enlaces.forEach(a => a.classList.toggle('aqui', !!y && a.hash === '#' + y.id)); const e = document.querySelector('.aqui'), n = document.querySelector('.indice'); if (e && !chico.matches) n.scrollTop = e.offsetTop - n.clientHeight / 2; };
addEventListener('scroll', () => { if (!va) va = requestAnimationFrame(mira); }, { passive: true }); mira();

// Botón para copiar cada bloque de código
const HOJAS = '<svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true"><rect x="9" y="9" width="11" height="11" rx="2.500"/><path d="M5 15H4.500A1.500 1.500 0 0 1 3 13.500v-9A1.500 1.500 0 0 1 4.500 3h9A1.500 1.500 0 0 1 15 4.500V5"/></svg>';
const VISTO = '<svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true"><path d="M5 12.500l4.500 4.500L19 7.500"/></svg>';
async function copia(codigo) {
  try { await navigator.clipboard.writeText(codigo.textContent); return true; } catch {
    const s = getSelection(), r = document.createRange(); r.selectNodeContents(codigo); s.removeAllRanges(); s.addRange(r);
    return document.execCommand('copy');
  }
}
document.querySelectorAll('pre').forEach(p => {
  const marco = document.createElement('div'), b = document.createElement('button'); let vuelve;
  marco.className = 'copiable'; p.replaceWith(marco); b.type = 'button'; b.setAttribute('aria-live', 'polite');
  const pon = (icono, texto) => { b.innerHTML = icono; b.append(texto); };
  b.onclick = async () => {
    const bien = await copia(p.firstElementChild); clearTimeout(vuelve);
    pon(bien ? VISTO : HOJAS, bien ? 'Copiado' : 'Usa Ctrl+C'); vuelve = setTimeout(() => pon(HOJAS, 'Copiar'), 2000);
  };
  pon(HOJAS, 'Copiar'); marco.append(p, b);
});
