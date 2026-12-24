# TCL Launcher: un menú nuevo para TV TCL con Linux

**[▶ Pruébalo en tu navegador](https://codebreakcyber.github.io/tcl-launcher/)** · **[Descargar](https://github.com/CodeBreakCyber/tcl-launcher/releases/latest)**

![El menú en movimiento](docs/recorrido.gif)

Launcher libre para Smart TV TCL sin Android. Reemplaza el menú de fábrica por uno rápido, en español y manejado solo con el control. Hecho en Rust, probado en una **TCL L32S4600** (procesador MStar, Linux).

## ¿Sirve en mi TV?

**No sirve en cualquier TCL.** Hoy solo funciona en las que tienen el mismo programa de fábrica que la L32S4600 y ya tienen abierto el acceso por red local (telnet, como administrador). La TV de prueba lo tenía abierto de antes; otras pueden venir cerradas, y este proyecto no lo abre ni explica cómo hacerlo. No funciona en TCL con Google TV, Android TV, Roku ni Fire TV.

El instalador lo comprueba primero. Si tu TV no coincide, te lo dice y **no cambia nada**.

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

![Ajustes](docs/tomas/ajustes.jpg)

## Seguridad

- No toca el firmware. Escribe en `/OAD/indice`, `/OAD/GO_UI` y dos archivos de `/Customer`, de los que guarda copia.
- Si tres encendidos seguidos salen mal, la TV vuelve sola al menú original.
- El instalador entra por telnet sin clave, si la TV lo tiene abierto. No abras ese puerto hacia internet.
- Modificar una TV tiene riesgo. Esto se ofrece **sin garantía**.

## Úsalo como guía

Cópialo, cámbialo y haz el tuyo. Con `vista/` puedes dibujar y probar el menú en la computadora, sin tener la TV. Para otro modelo hay que revisar `apm.rs`, `dfb.rs` y el arranque.

| Carpeta | Contenido |
|---|---|
| `launcher/` | El menú, en Rust (`no_std`): `ui.rs` pantallas, `reloj.rs` relojes, `gfx.rs` dibujo, `tv.rs` datos de la TV, `apm.rs` y `dfb.rs` conexión con el sistema |
| `demo/` | El mismo menú compilado para la web |
| `vista/` | Pruebas y capturas en la computadora |
| `ayudantes/` | Programas pequeños: fotos, control de la TV Box, memoria |
| `tv/` | Lo que se copia a la TV, con el instalador que corre en ella |
| `tvbox/` | Opcional para la TV Box |

Pasos en [COMPILAR.md](COMPILAR.md). Si tu TV no es compatible, [abre un aviso](https://github.com/CodeBreakCyber/tcl-launcher/issues/new) con el modelo y el mensaje.

## Licencia

Código con licencia [MIT](LICENSE). Lo de terceros está en [TERCEROS.md](TERCEROS.md). Proyecto personal, sin relación con TCL, YouTube, Netflix ni SmartTube.

---

*In English: open-source launcher for non-Android TCL Linux TVs (MStar), written in Rust. Tested only on the TCL L32S4600; the installer checks compatibility before changing anything.*
