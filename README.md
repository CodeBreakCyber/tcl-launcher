# TCL Launcher: un menú nuevo para TV TCL con Linux

**[▶ Pruébalo en tu navegador](https://codebreakcyber.github.io/tcl-launcher/)** · **[Documentación](https://codebreakcyber.github.io/tcl-launcher/documentacion.html)** · **[Descargar](https://github.com/CodeBreakCyber/tcl-launcher/releases/latest)**

![El menú encendiendo, pasando por cada apartado y apagándose](docs/recorrido.gif)

Launcher libre para Smart TV TCL sin Android. Reemplaza el menú de fábrica por uno rápido, en español y manejado solo con el control. Hecho en Rust, probado en una **TCL L32S4600** (procesador MStar, Linux).

> **Beta.** Ya funciona en la TV donde se hizo, pero todavía faltan cosas y pruebas en otras TV. Irá recibiendo actualizaciones; las novedades salen en [Releases](https://github.com/CodeBreakCyber/tcl-launcher/releases).

## ¿Sirve en mi TV?

**No sirve en cualquier TCL.** Tiene que cumplir las tres:

- Es una TCL con Linux, sin Google TV, Android TV, Roku ni Fire TV.
- Tiene el mismo programa de fábrica que la L32S4600.
- Ya tiene **root**: acceso de administrador por la red local (telnet). **Sin root no se instala.**

El instalador lo comprueba primero. Si tu TV no coincide, te lo dice y **no cambia nada**.

### Sobre el root

Estas TV son un sistema cerrado: de fábrica no dejan cambiar el menú. En la TV de prueba, su dueño consiguió primero el acceso de administrador, en un trabajo aparte y anterior a este proyecto. Ese paso no viene incluido ni se explica aquí: cambia según la versión y, mal hecho, puede dejar la TV sin funcionar.

**¿Dudas?** [Escríbeme aquí](https://github.com/CodeBreakCyber/tcl-launcher/issues/new) con el modelo y el mensaje del instalador. Es público: no pongas claves ni datos de tu red.

## Instalar

Necesitas una computadora en el mismo Wi-Fi que la TV.

1. Descarga la versión de tu sistema y descomprímela toda: [Windows](https://github.com/CodeBreakCyber/tcl-launcher/releases/latest/download/tcl-launcher-windows.zip) · [Mac](https://github.com/CodeBreakCyber/tcl-launcher/releases/latest/download/tcl-launcher-mac.zip) · [Linux](https://github.com/CodeBreakCyber/tcl-launcher/releases/latest/download/tcl-launcher-linux.tar.gz)
2. Abre `INSTALAR` (`.bat` en Windows, `.command` en Mac, `.sh` en Linux). Busca la TV solo.
3. Apaga la TV, espera 10 segundos y enciéndela.

**Para volver al menú original**, abre `QUITAR` en la misma carpeta.

## Qué trae

| | |
|---|---|
| **Inicio** | Hora, clima y tarjetas que puedes ordenar |
| **Relojes** | 12 diseños, 2 tamaños, con o sin segundos, 12 o 24 horas |
| **Fondos** | 17 fotos y 4 colores |
| **Fuentes** | HDMI 1, 2 y 3, antena y cable |
| **Ajustes** | Imagen, sonido, formato, apagado programado y red |
| **Panel rápido** | Con la tecla Menú, encima de lo que estás viendo |
| **USB** | Fotos. Video y música están en prueba |
| **Sin internet** | La hora sigue y el clima usa el pronóstico guardado de 7 días |
| **TV Box (opcional)** | Abre SmartTube y el navegador de una caja Android en HDMI 2, y la mueve con el control de la TV |

## Pantallas

| Inicio | Fuentes | Panel rápido |
|---|---|---|
| ![Inicio](docs/tomas/inicio.jpg) | ![Fuentes](docs/tomas/fuentes.jpg) | ![Panel rápido](docs/tomas/panel.jpg) |
| **Imagen** | **Aspecto** | **Reloj** |
| ![Imagen](docs/tomas/imagen.jpg) | ![Aspecto](docs/tomas/aspecto.jpg) | ![Reloj](docs/tomas/reloj.jpg) |

Están dibujadas por el mismo programa que corre en la TV, con datos de ejemplo. Hay más en [la página](https://codebreakcyber.github.io/tcl-launcher/#tomas).

## Especificaciones

Medidas en la TV de prueba, una TCL L32S4600.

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
| Tamaño | 2 MB el programa; 34 MB con los fondos. Pide 60 MB libres |
| Imagen | 1280 × 720, dibujada por software y solo donde algo cambia |
| Internet | Solo para el clima y ajustar la hora |

**Cómo arranca:** Linux → programa de fábrica (canales, HDMI e imagen) → **TCL Launcher**, en lugar del menú original → DirectFB, que lleva la imagen al panel.

## Seguridad

- No toca el firmware. Escribe en `/OAD/indice`, `/OAD/GO_UI` y dos archivos de `/Customer`, de los que guarda copia.
- Si tres encendidos seguidos salen mal, la TV vuelve sola al menú original.
- El instalador entra por telnet sin clave, si la TV lo tiene abierto. No abras ese puerto hacia internet.
- Modificar una TV tiene riesgo. Esto se ofrece **sin garantía**.

## Úsalo como guía

Cópialo, cámbialo y haz el tuyo. Puedes empezar sin la TV, porque el menú también se dibuja en la computadora:

```sh
git clone https://github.com/CodeBreakCyber/tcl-launcher
cd tcl-launcher
python3 launcher/herr/fondos.py
cd vista
cargo +nightly run --release
```

Lo que hace falta está en [COMPILAR.md](COMPILAR.md). Para otro modelo hay que revisar `apm.rs`, `dfb.rs` y el arranque; no quites la comprobación del instalador sin haberlo hecho.

| Carpeta | Contenido |
|---|---|
| `launcher/` | El menú, en Rust (`no_std`): `ui.rs` pantallas, `reloj.rs` relojes, `gfx.rs` dibujo, `tv.rs` datos de la TV, `apm.rs` y `dfb.rs` conexión con el sistema |
| `demo/` | El mismo menú compilado para la web |
| `vista/` | Pruebas y capturas en la computadora |
| `ayudantes/` | Programas pequeños, también en Rust: fotos, video, control de la TV Box y memoria |
| `tv/` | Lo que se copia a la TV, con el instalador que corre en ella |
| `tvbox/` | Opcional para la TV Box |

Si tu TV no es compatible, [abre un aviso](https://github.com/CodeBreakCyber/tcl-launcher/issues/new) con el modelo y el mensaje.

## Licencia

Código con licencia [MIT](LICENSE). [Términos y privacidad](https://codebreakcyber.github.io/tcl-launcher/terminos.html). Lo de terceros está en [TERCEROS.md](TERCEROS.md). Proyecto personal, sin relación con TCL, YouTube, Netflix ni SmartTube.

---

*In English: open-source launcher for non-Android TCL Linux TVs (MStar), written in Rust. Tested only on the TCL L32S4600; the installer checks compatibility before changing anything.*
