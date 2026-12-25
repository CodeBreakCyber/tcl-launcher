#!/bin/sh
# Apps de la TV Box: yt.sh abre youtube|internet|netflix (youtube = SmartTube, sin anuncios), yt.sh fuera. La caja solo atiende a un aparato a la vez.
# La app se abre siempre desde cero y se cierra al salir: si queda viva, YouTube se cierra solo al volver (24-12).
# TRABADA = la caja acepta la conexion pero no contesta en 10 s (142 = se acabo el tiempo).
# LISTO = ya se puede pasar al HDMI; FALLO = la app se cierra sola al abrirla; SALIO = se cerro la app y hay que volver al menu.
D=/OAD/indice; IP=`cat $D/caja.ip 2>/dev/null`; [ -n "$IP" ] || { echo 2 >/tmp/caja.fin; exit 2; } # caja.ip: la direccion de la TV Box; sin ella no hay nada que abrir
ST=org.smarttube.stable; S=$ST/com.liskovsoft.smartyoutubetv2.tv.ui.main.SplashActivity
case "$2" in
netflix) P=com.netflix.mediaclient; A="-a android.intent.action.MAIN -c android.intent.category.LAUNCHER -n com.netflix.mediaclient/.ui.launch.UIWebViewActivity";;
internet) P=com.android.chrome; A="-n com.android.chrome/com.google.android.apps.chrome.Main";;
*/*) P=${2%%/*}; A="-a android.intent.action.MAIN -c android.intent.category.LAUNCHER -n $2";;
*) P=$ST; A="-a android.intent.action.MAIN -c android.intent.category.LAUNCHER -n $S";;
esac
# opcional: con el archivo chrome.dormido, Chrome queda desactivado en la caja mientras no se usa
[ $P = com.android.chrome ] && [ -e $D/chrome.dormido ] && { E="pm enable $P;"; F="pm disable $P;"; }
# la tienda de Google, igual: se activa al abrirla y reposo.sh la vuelve a dormir un rato despues, para que acabe lo que descarga
[ $P = com.android.vending ] && E="echo >/data/local/tmp/tienda; pm enable $P;"
# opcional, en la caja: reposo.sh la duerme cuando la TV se apaga y la despierta cuando vuelve (ver tvbox/)
# recien encendida, la TV tarda en tener Wi-Fi: sin direccion propia no se puede abrir nada
n=0; while Y=`ifconfig wlan0 | sed -n 's/.*inet addr:\([0-9.]*\).*/\1/p'`; [ -z "$Y" ] && [ $n -lt 40 ]; do n=$((n+1)); sleep 1; done; U="nohup sh /data/local/tmp/reposo.sh $Y >/dev/null 2>&1 & "
[ "$1" = vigila ] && { pidof caja >/dev/null || $D/caja $IP "$U echo VIGILA" >/tmp/caja.vig 2>&1; exit; }
# apps: pregunta a la caja que tiene instalado (tvbox/apps); apps.fin = 1 si cambio
[ "$1" = apps ] && { n=0; while pidof caja >/dev/null; do n=$((n+1)); [ $n -gt 15 ] && exit; sleep 1; done
 $D/caja $IP /data/local/tmp/apps 2>/dev/null | tr -d '\r' >/tmp/apps.n; R=0
 [ "`tail -n 1 /tmp/apps.n`" = FIN ] && ! cmp -s /tmp/apps.n $D/apps.caja && cp /tmp/apps.n $D/apps.caja.n && mv $D/apps.caja.n $D/apps.caja && R=1
 rm -f /tmp/apps.n; echo $R >/tmp/apps.fin; exit; }
# un intento nuevo corta al anterior: solo el vigente avisa que termino, o el menu creeria que se corto el nuevo
fin(){ [ "`cat /tmp/caja.yo 2>/dev/null`" = $$ ] && echo $1 >/tmp/caja.fin; }
case "$1" in abre|mando) echo $$ >/tmp/caja.yo;; esac
killall caja 2>/dev/null
[ "$1" = abre ] && echo $P >/tmp/caja.app
case "$1" in
abre) i=0; T=0; N=4; M=2; [ `cut -d. -f1 /proc/uptime` -lt 90 ] && { N=25; M=6; }; # TV y caja recien encendidas: la caja tarda mas en contestar
 while [ $i -lt $N ]; do i=$((i+1))
 $D/caja $IP "$U P=$P; v(){ dumpsys window | grep mCurrentFocus | grep -q \$P; }; a(){ { ps; ps -A; } 2>/dev/null | grep -q \$P; }; input keyevent 224; $E for k in 1 2; do v || { am force-stop \$P; am start $A; }; n=0; until v; do n=\$((n+1)); [ \$n -gt 20 ] && break; [ \$n -gt 5 ] && ! a && break; sleep 0.4; done; sleep 1; v && break; done; v || a || { am force-stop \$P; echo FALLO; exit; }; echo LISTO; sleep 3; while v; do sleep 2; done; sleep 1; v && while v; do sleep 2; done; am force-stop \$P; $F echo SALIO" /tmp/caja.tec >/tmp/caja.sal 2>&1; R=$?
 grep -q -e LISTO -e FALLO /tmp/caja.sal && break; [ $R = 142 ] && { T=$((T+1)); [ $T -ge $M ] && { echo TRABADA >/tmp/caja.sal; break; }; }; sleep 1; done; fin $R;;
mando) $D/caja $IP "$U"'echo LISTO; input keyevent 224; while :; do sleep 600; done' /tmp/caja.tec >/tmp/caja.sal 2>&1; R=$?; [ $R = 142 ] && ! grep -q LISTO /tmp/caja.sal && [ "`cat /tmp/caja.yo`" = $$ ] && echo TRABADA >/tmp/caja.sal; fin $R;;
suelta) ;;
fuera) X='input keyevent 3; sleep 1; for p in com.google.android.youtube.tv org.smarttube.stable com.netflix.mediaclient '`cat /tmp/caja.app 2>/dev/null`'; do am force-stop $p; done'; [ -e $D/chrome.dormido ] && X="$X; pm disable com.android.chrome"
 $D/caja $IP "$X" >/dev/null 2>&1;;
esac
