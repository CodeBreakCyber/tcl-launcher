# reposo.sh <ip de la TV>: la caja duerme cuando la TV se apaga y despierta cuando vuelve. Lo inicia el menu de la TV.
# Duerme sin perder la red (wake_lock). Solo despierta lo que durmio este guion. Para quitarlo: borrar este archivo y reiniciar la caja.
D=/data/local/tmp; T=$1; F=$D/reposo.pid; o=`cat $F 2>/dev/null`; [ -n "$T" ] || exit 1
[ -n "$o" ] && grep -q reposo.sh /proc/$o/cmdline 2>/dev/null && exit 0
echo $$ >$F; echo >$D/reposo.log; s(){ cut -d. -f1 /proc/uptime; }; u=`s`; n=0; vista=0; dormi=0; g=0
# luz del frente (GPIOAO_2, aparte de la energia del Wi-Fi): 1 = azul normal, 0 = sin luz al dormir
luz(){ echo $1 >/sys/devices/platform/wifi_power/pwr_led_enable; }
# si otro guion la dejo dormida, este la despierta
if grep -q menu_tv /sys/power/wake_lock; then dormi=1; luz 0; fi
l(){ echo "`cut -d. -f1 /proc/uptime` $1" >>$D/reposo.log; }
# la TV no contesta pings, pero si a la pregunta de red (ARP) que el ping provoca: 0x2 = esta, 0x0 o nada = apagada
ve(){ ping -c 1 -W 1 $T >/dev/null 2>&1; grep -q "^$T  *0x1  *0x2 " /proc/net/arp; }
# opcional: con el archivo filtro (una direccion de DNS dentro), toda la caja pregunta los nombres a ese DNS, que no da paginas para adultos.
# Va por debajo de las apps: vale igual para pestanas normales y privadas. Se repone solo si se pierde.
filtro(){ [ -e $D/filtro ] || return; q=`cat $D/filtro`
 for p in udp tcp; do iptables -t nat -C OUTPUT -p $p --dport 53 -j DNAT --to-destination $q:53 2>/dev/null || { iptables -t nat -I OUTPUT -p $p --dport 53 -j DNAT --to-destination $q:53; l filtro; }
  ip6tables -C OUTPUT -p $p --dport 53 -j REJECT 2>/dev/null || ip6tables -I OUTPUT -p $p --dport 53 -j REJECT; done; }
f=0; filtro
while :; do f=$((f+1)); [ $((f%12)) = 0 ] && filtro
 if ve; then u=`s`; vista=1
  if [ $dormi = 1 ]; then dormi=0; dumpsys power | grep -q mWakefulness=Awake || input keyevent 224; echo menu_tv >/sys/power/wake_unlock; luz 1; l despierta; fi
 fi; n=$((`s`-u))
 # 60 s de reloj sin ver la TV: ni antes (cortes cortos de Wi-Fi) ni mucho despues
 if [ $n -ge 60 ] && [ $vista = 1 ]; then vista=0; if dumpsys power | grep -q mWakefulness=Awake; then echo menu_tv >/sys/power/wake_lock
   input keyevent 3; for p in com.google.android.youtube.tv org.smarttube.stable com.netflix.mediaclient; do am force-stop $p; done; input keyevent 223; dormi=1; l duerme; fi; fi
 sleep 4
 # la tienda de Google solo esta activa si se abre desde el menu: unos 10 minutos despues de dejarla vuelve a dormir
 if [ -e $D/tienda ]; then g=$((g+1)); if [ $((g%15)) = 0 ] && dumpsys window | grep mCurrentFocus | grep -q com.android.vending; then g=0; fi
  if [ $g -ge 135 ]; then g=0; rm $D/tienda; pm disable com.android.vending >/dev/null 2>&1; l tienda; fi; fi
 # la caja vuelve a prender la luz al dormirse: se insiste en cada vuelta
 [ $dormi = 1 ] && luz 0
done
