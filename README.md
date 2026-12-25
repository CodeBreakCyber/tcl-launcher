<div align="center">

# TCL Launcher

**Un menú rápido, personalizable y en español para TV TCL con Linux.**<br>
Se maneja solo con el control. Libre, gratis y hecho en Rust.

[![Versión](https://img.shields.io/badge/versi%C3%B3n-1.2_beta-ffc46b)](https://github.com/CodeBreakCyber/tcl-launcher/releases/latest) [![Licencia MIT](https://img.shields.io/badge/licencia-MIT-ffc46b)](LICENSE) ![Probado en TCL L32S4600](https://img.shields.io/badge/probado_en-TCL_L32S4600-ffc46b)

**[Probar en el navegador](https://codebreakcyber.github.io/tcl-launcher/)** · **[Instalar](#instalar)** · **[Documentación](https://codebreakcyber.github.io/tcl-launcher/documentacion.html)**

![El menú encendiendo, pasando por cada apartado y apagándose](docs/recorrido.gif)

</div>

> **Versión beta**, probada en la TCL L32S4600.

¿No sabes qué sistema tiene tu TV? [Cómo saber si tu TCL es Linux o Android](https://codebreakcyber.github.io/tcl-launcher/tcl-linux-o-android.html).

**English:** a free, open-source custom launcher for TCL smart TVs that run Linux instead of Android. Tested on the TCL L32S4600. [Read more](https://codebreakcyber.github.io/tcl-launcher/en.html).

En la [página](https://codebreakcyber.github.io/tcl-launcher/) puedes probar el menú de verdad con un control como el de la TV: elegir estilo, mover apps, explorar canales y cambiar relojes y fondos.

## Qué trae

### Inicio

Hora, clima y tus tarjetas. OK abre. El botón @ le da la vuelta a la app y muestra sus opciones: arriba para moverla con las flechas, abajo para quitarla y Atrás para regresar.

<table><tr><td width="50%"><img src="docs/tomas/inicio.jpg" alt="Pantalla de inicio"><br><sub>Pantalla de inicio</sub></td><td width="50%"><img src="docs/tomas/organizar.jpg" alt="Organizar las tarjetas"><br><sub>Organizar las tarjetas</sub></td></tr></table>

### Fuentes y panel rápido

HDMI, antena y cable en una sola lista. Mientras ves algo, la tecla Menú abre volumen, formato, brillo y apagado programado sin sacarte de ahí.

<table><tr><td width="50%"><img src="docs/tomas/fuentes.jpg" alt="Fuentes"><br><sub>Fuentes</sub></td><td width="50%"><img src="docs/tomas/panel.jpg" alt="Panel rápido"><br><sub>Panel rápido</sub></td></tr></table>

### Cuatro estilos
Tarjetas, Muelle, Tira y Panel. Cada uno cambia el inicio y las pantallas interiores, y se combina a tu gusto:

| | Opciones |
|---|---|
| Iconos | De color, de vidrio o redondos; con bandeja o sueltos |
| App elegida | Normal, de color o de vidrio |
| Movimiento | Deslizar, rebote, suave, rápida o ninguna |
| Vidrio | De transparente a muy borroso |
| Tamaño y lugar | Apps, hora, clima y barra, sin que se encimen |

<table><tr><td width="50%"><img src="docs/estilos/0.jpg" alt="Estilo Tarjetas"><br><sub>Tarjetas</sub></td><td width="50%"><img src="docs/estilos/1.jpg" alt="Estilo Muelle"><br><sub>Muelle</sub></td></tr><tr><td><img src="docs/estilos/2.jpg" alt="Estilo Tira"><br><sub>Tira</sub></td><td><img src="docs/estilos/3.jpg" alt="Estilo Panel"><br><sub>Panel</sub></td></tr></table>

### TV en vivo
Canales públicos por internet, por país, idioma y tema, con favoritos y un asistente para añadir los tuyos.

### Relojes y fondos

12 relojes, 17 fotos y 4 colores. En reposo queda solo la hora.

<table><tr><td width="50%"><img src="docs/tomas/reloj.jpg" alt="Elegir reloj"><br><sub>Elegir reloj</sub></td><td width="50%"><img src="docs/tomas/reposo.jpg" alt="Reposo"><br><sub>Reposo</sub></td></tr></table>

### Ajustes

Imagen, sonido, aspecto, red y sistema, sin pasar por el menú de fábrica.

<table><tr><td width="50%"><img src="docs/tomas/imagen.jpg" alt="Imagen"><br><sub>Imagen</sub></td><td width="50%"><img src="docs/tomas/aspecto.jpg" alt="Aspecto"><br><sub>Aspecto</sub></td></tr></table>

### Y además

- **Sigue sin internet:** conserva la hora y usa el pronóstico guardado de 7 días.
- **Fotos desde USB:** JPG, PNG y BMP. Video y música están en prueba.
- **TV Box Android, opcional:** abre SmartTube y el navegador de la caja en HDMI 2, y la mueves con el control de la TV. Si se corta la conexión, vuelve sola. [Cómo configurarla](tvbox/README.md).

<sub>Las capturas las dibuja el mismo programa que corre en la TV, con datos de ejemplo.</sub>

## ¿Sirve en mi TV?

No sirve en cualquier TCL. Tiene que cumplir las tres:

- Es una TCL **con Linux**, sin Google TV, Android TV, Roku ni Fire TV.
- Tiene el **mismo programa de fábrica** que la L32S4600.
- Ya tiene **root**, es decir, acceso de administrador por la red local (telnet).

El instalador lo comprueba primero. Si algo no coincide, te lo dice y no cambia nada.

> **Sin root no se instala.** Estas TV vienen cerradas y no dejan cambiar el menú. Conseguir ese acceso es un trabajo aparte que no se incluye ni se explica aquí: cambia según la versión y, mal hecho, puede dejar la TV sin funcionar.

## Instalar

Necesitas una computadora en el mismo Wi-Fi que la TV.

1. **Descarga** la versión de tu computadora y descomprímela toda.
2. **Abre el instalador.** Busca la TV solo.
3. **Apaga la TV**, espera 10 segundos y enciéndela.

| | Windows | Mac | Linux |
|---|---|---|---|
| Descarga | [.zip](https://github.com/CodeBreakCyber/tcl-launcher/releases/latest/download/tcl-launcher-windows.zip) | [.zip](https://github.com/CodeBreakCyber/tcl-launcher/releases/latest/download/tcl-launcher-mac.zip) | [.tar.gz](https://github.com/CodeBreakCyber/tcl-launcher/releases/latest/download/tcl-launcher-linux.tar.gz) |
| Instalador | `INSTALAR.bat` | `INSTALAR.command` | `./INSTALAR.sh` |

- **Actualizar:** descarga la última versión y repite los pasos. Conserva tus ajustes.
- **Volver al menú original:** abre `QUITAR` en la misma carpeta.

### Verificar la descarga

Para confirmar que el archivo es el auténtico y nadie lo cambió por el camino, compara su huella SHA‑256. En una terminal, dentro de la carpeta donde lo descargaste:

```sh
sha256sum tcl-launcher-linux.tar.gz                   # Linux
shasum -a 256 tcl-launcher-mac.zip                    # Mac
certutil -hashfile tcl-launcher-windows.zip SHA256    # Windows
```

Debe coincidir con una de estas (de la versión 1.2 beta):

| Archivo | SHA‑256 |
|---|---|
| `tcl-launcher-windows.zip` | `adc2a95238b491ec01b47400dc7bc2bf1531ad1030e6163b373bd4d810d6fd8b` |
| `tcl-launcher-mac.zip` | `2d57134372c851a9c95450a779b74dfe77d8a7acba8e91361d12d25c05623b95` |
| `tcl-launcher-linux.tar.gz` | `4a45b39f029cc38026cd4b2632b1a5687b3759c25d1feb114811bb31ccf219d0` |

Si no coincide, no lo instales: vuelve a descargarlo desde los [enlaces oficiales](https://github.com/CodeBreakCyber/tcl-launcher/releases/latest).

## ¿Es seguro para mi TV?

- **No toca el firmware.** Guarda copia de los dos archivos de arranque que cambia.
- **Se recupera solo.** Si tres encendidos seguidos salen mal, vuelve el menú original.
- **Sin cuentas ni seguimiento.** Internet se usa para la hora, el clima de la ciudad que elijas y los canales en vivo que abras.

Aun así, modificar una TV tiene riesgo y esto se ofrece sin garantía. No abras el telnet de la TV hacia internet. Lee los [términos y la privacidad](https://codebreakcyber.github.io/tcl-launcher/terminos.html) o [avisa de un fallo de seguridad](SECURITY.md).

## Cómo funciona

**Linux de la TV** → **programa de fábrica** (canales, HDMI e imagen) → **TCL Launcher**, en lugar del menú original → **DirectFB**, que lleva la imagen al panel.

El menú se dibuja sin navegador ni motor gráfico y solo repinta lo que cambia. Por eso responde rápido en una TV de un núcleo y 228 MB de memoria: aparece a los 8,6 segundos de encender y usa unos 10 MB.

<details>
<summary><strong>Datos completos de la TV y del menú</strong></summary>
<br>

| La TV | |
|---|---|
| Sistema | Linux 3.1.10, no Android |
| Procesador | MStar, MIPS 34Kc de 32 bits y 1 núcleo, sin FPU |
| Memoria | 228 MB para el sistema |
| Espacio para apps | 183 MB |
| Bibliotecas | glibc 2.8, GLib 2.24 |
| Gráficos y video | DirectFB 1.4, GStreamer 0.10 |
| Consola | BusyBox 1.14.2 |

| El menú | |
|---|---|
| Aparece | 8,6 segundos después de encender |
| Memoria | Unos 10 MB; 13 MB como máximo medido |
| Procesador en reposo | 0,3 % en una muestra de 10 segundos |
| Tamaño | 2,4 MB el programa; 34 MB con los fondos. Pide 60 MB libres |
| Imagen | 1280 × 720, dibujada por software y solo donde algo cambia |
| Internet | La hora, el clima y los canales que abras |

</details>

## Para desarrolladores

No necesitas la TV para empezar. El mismo código dibuja cada pantalla en tu computadora y la guarda como imagen:

```sh
rustup toolchain install nightly --component rust-src
python3 -m pip install pillow numpy
git clone https://github.com/CodeBreakCyber/tcl-launcher
cd tcl-launcher
python3 launcher/herr/fondos.py
cd vista
cargo +nightly run --release
```

| Quiero… | Empieza por |
|---|---|
| Cambiar pantallas o textos | [`launcher/src/ui.rs`](launcher/src/ui.rs) |
| Agregar un reloj | [`launcher/src/reloj.rs`](launcher/src/reloj.rs) |
| Usar mis fotos de fondo | [`fotos/`](fotos) y [`launcher/herr/fondos.py`](launcher/herr/fondos.py) |
| Entender cada función | [Documentación del código](https://codebreakcyber.github.io/tcl-launcher/documentacion.html#codigo) |
| Compilar para la TV | [`COMPILAR.md`](COMPILAR.md) |
| Llevarlo a otro modelo | [`apm.rs`](launcher/src/apm.rs), [`dfb.rs`](launcher/src/dfb.rs) y [`tv/`](tv) |

> El instalador comprueba el modelo para no dañar otras TV. No quites esa comprobación sin haber adaptado y probado el arranque.

## Dudas y ayuda

[Abre un aviso](https://github.com/CodeBreakCyber/tcl-launcher/issues/new) con el modelo de tu TV y el mensaje del instalador. Es público: no pongas claves ni datos de tu red.

## Licencia

Código con licencia [MIT](LICENSE). Las fotos, las letras y otras piezas ajenas están en [TERCEROS.md](TERCEROS.md). Proyecto personal, sin relación con TCL, YouTube, Netflix ni SmartTube.

---

*In English: open-source launcher for non-Android TCL Linux TVs (MStar), written in Rust. Beta, tested only on the TCL L32S4600. Root access is required and not provided; the installer checks compatibility before changing anything.*
