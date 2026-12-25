// Recorrido por el menú: qué se pulsa o se cambia, qué se cuenta y cuánto dura (en milésimas).
// Un número es una tecla del control; un objeto, un cambio de aspecto.
const ARRIBA = 0, ABAJO = 1, IZQ = 2, DER = 3, OK = 4, EDITAR = 5, ATRAS = 6, INICIO = 7;
const PASOS = [
  [DER, 'Inicio: hora, clima y tus apps.', 1500], [DER], [IZQ], [IZQ],
  [EDITAR, 'Editar le da la vuelta a la app: mover o quitar.', 2000], [ARRIBA, 'Arriba, para moverla.', 1000], [DER, 'Las flechas la mueven.', 900], [DER, '', 900], [OK, 'OK la deja ahí.', 1400],
  [INICIO], [DER], [OK, 'TV en vivo: canales por tema, idioma y país.', 2000], [ABAJO], [ABAJO], [ABAJO], [DER], [ABAJO], [ABAJO], [ATRAS], [INICIO],
  [IZQ, 'La barra lleva a todo lo demás.', 1300], [ABAJO], [OK, 'Fuentes: HDMI, antena o cable.', 1700], [ABAJO], [ATRAS], [ABAJO],
  [OK, 'Ajustes: todo en un solo lugar.', 1500], [OK, 'Imagen: modo, brillo, contraste y color.', 1500], [ABAJO], [ABAJO], [DER], [DER], [IZQ], [ATRAS], [INICIO],
  [{ le: 1, fondo: 5 }, 'Estilo Muelle: los iconos crecen al pasar.', 1700], [DER, '', 480], [DER, '', 480], [DER, '', 480], [DER, '', 480], [DER, '', 900],
  [{ le: 2, fondo: 6 }, 'Estilo Tira: una fila y la foto despejada.', 1700], [DER, '', 480], [DER, '', 480], [DER, '', 480], [DER, '', 900],
  [{ le: 3, fondo: 0 }, 'Estilo Panel: las apps a un lado y la hora al otro.', 1700], [DER, '', 480], [ABAJO, '', 480], [DER, '', 480], [ABAJO, '', 900],
  [{ lv: 0 }, 'Vidrio transparente…', 1500], [{ lv: 3 }, '…o muy borroso.', 1500],
  [{ li: 1 }, 'Tres juegos de iconos.', 1200], [{ li: 2 }, '', 1200], [{ lc: 2, ls: 2 }, 'El color que prefieras.', 1300], [{ lc: 1 }, '', 1100],
  [{ le: 0, li: 0, lv: 0, lc: 0, ls: 0, fondo: 5 }, 'Tarjetas pequeñas, medianas o grandes.', 1300], [{ lt: 0 }, '', 1100], [{ lt: 2 }, '', 1100], [{ lt: 1, lh: 2 }, 'La hora también cambia de tamaño.', 1300], [{ lh: 0 }, '', 900],
  [{ ba: 2 }, 'La barra va donde prefieras.', 1100], [{ ba: 3 }, '', 1100], [{ ba: 1 }, '', 1100], [{ ba: 0 }, '', 700],
  [{ le: 1, an: 1, fondo: 12 }, 'Y tú eliges cómo se mueve.', 900], [DER, '', 480], [DER, '', 480], [DER, '', 480], [{ le: 0, an: 0, fondo: 5 }, '', 700],
  [{ reloj: 3 }, 'Doce relojes.', 900], [{ reloj: 5 }, '', 900], [{ reloj: 7 }, '', 900], [{ reloj: 11 }, '', 1100],
  [{ reloj: 0, fondo: 3 }, 'Y diecisiete fondos.', 1100], [{ fondo: 12 }, '', 1100], [{ fondo: 3 }, '', 1100],
  [IZQ], [ABAJO, '', 350], [ABAJO, '', 350], [ABAJO, '', 350], [ABAJO, '', 500], [OK, 'Reposo: solo la hora sobre tu fondo.', 2300], [ATRAS], [ABAJO],
  [OK, 'Apagar pregunta antes.', 1500], [ABAJO], [OK, 'Y se apaga.', 1100],
];
