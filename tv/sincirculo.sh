#!/bin/sh
# Oculta el circulo de carga del programa de la TV, en memoria (se repite en cada encendido).
P=`pidof autorun`; i=0
(sleep 60; for k in 1 2 3; do sh /OAD/indice/yt.sh vigila; grep -q VIGILA /tmp/caja.vig && break; sleep 20; done) >/dev/null 2>&1 &
# medicion de un solo encendido: se pide creando /OAD/indice/mide
if [ -e /OAD/indice/mide ]; then rm -f /OAD/indice/mide; sync; (sleep 3; k=0; while [ $k -lt 30 ]; do k=$((k+1)); echo "`cut -d' ' -f1 /proc/uptime` `dmesg | grep -c 11Key` `/OAD/indice/facil $P p`"; sync; sleep 1; done >/OAD/indice/pila.log 2>&1; sync) & fi
while [ $i -lt 20 ]; do for t in /proc/$P/task/*; do [ "`cat $t/comm`" = PlayLogo ] && { /OAD/indice/facil ${t##*/} c; exit; }; done; i=$((i+1)); sleep 1; done; echo sin hilo
