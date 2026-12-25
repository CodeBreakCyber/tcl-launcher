# TV Box (opcional)

En la caja Android: instala [SmartTube](https://github.com/yuliskov/SmartTube), activa *Opciones de desarrollador → Depuración por red* y conéctala en HDMI 2. Al instalar el launcher, escribe la dirección de la caja. Para cambiarla después, vuelve a abrir el instalador.

## `reposo.sh`: que la caja duerma con la TV

**Experimental.** Solo se probó en una caja Amlogic m201 con Android 5.1 y ADB como root. Sin root, la caja puede perder el Wi-Fi al dormir y habría que despertarla con su propio control.

```sh
adb connect DIRECCION_DE_LA_CAJA
adb push tvbox/reposo.sh /data/local/tmp/reposo.sh
```

El launcher lo inicia solo. Para quitarlo, borra el archivo y reinicia la caja.

## `apps`: las apps de la caja en el menú de la TV

Lee las apps instaladas en la caja y le da a la TV su nombre, su icono y su color, para que cada una tenga una tarjeta como las demás. Se ponen y se quitan desde *Organizar*.

```sh
adb push tvbox/apps/apps /data/local/tmp/apps
adb shell chmod 755 /data/local/tmp/apps
```

El launcher pregunta al encender, al volver de la caja y al entrar en *Organizar*. Para compilarlo: `cd tvbox/apps && cargo +nightly build --release`.

## Más ligera y con menos rastreo

- **Google Play dormida:** desactívala con `pm disable com.android.vending`. Sale igual en *Organizar*; al abrirla desde la TV se activa y, unos 10 minutos después de dejarla, `reposo.sh` la vuelve a dormir.
- **Rastreadores:** `rastreadores.txt` trae las direcciones de publicidad y medición más comunes. Añádelas a `/system/etc/hosts` de la caja como `0.0.0.0 dirección`. No afecta a los videos.
- **Páginas para adultos:** `echo 1.1.1.3 >/data/local/tmp/filtro`. Con `reposo.sh` en marcha, toda la caja usa ese DNS, también en pestañas privadas. No limita YouTube; Google busca en modo seguro. Una app que resuelva las direcciones por su cuenta puede saltárselo.
