# TV Box (opcional)

En la caja Android: instala [SmartTube](https://github.com/yuliskov/SmartTube), activa *Opciones de desarrollador → Depuración por red* y conéctala en HDMI 2. Al instalar el launcher, escribe la dirección de la caja. Para cambiarla después, vuelve a abrir el instalador.

## `reposo.sh`: que la caja duerma con la TV

**Experimental.** Solo se probó en una caja Amlogic m201 con Android 5.1 y ADB como root. Sin root, la caja puede perder el Wi-Fi al dormir y habría que despertarla con su propio control.

```sh
adb connect DIRECCION_DE_LA_CAJA
adb push tvbox/reposo.sh /data/local/tmp/reposo.sh
```

El launcher lo inicia solo. Para quitarlo, borra el archivo y reinicia la caja.
