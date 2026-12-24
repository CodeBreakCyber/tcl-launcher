#!/bin/sh
# Corre en la TV. Uso: instalar.sh mira | pon | quita     (R=carpeta sirve para ensayar sin tocar la TV)
# Solo escribe en /OAD/indice, /OAD/GO_UI y dos archivos de /Customer, de los que guarda copia. No toca el firmware.
N=`dirname $0`; I=$R/OAD/indice; G=$R/OAD/GO_UI; C=$R/Customer; O=$I/original
FAB=549c0a0cf4e99f31d12f376938205d17; MIO=8131f71ee1486d0f722fe9fa1d2dbe34
m(){ md5sum <"$1" 2>/dev/null | cut -c1-32; }
no(){ echo "NO: $1"; exit 1; }
mira(){
 [ "`m /applications/bin/autorun`" = dba02187b3d6f00cb939662fa0e78e16 ] || no "el programa de esta TV es de otra version (`m /applications/bin/autorun`)"
 [ "`m /vendor/lib/libAPM.so`" = 668ca81605a778594c195ca72a6e742e ] || no "la pieza libAPM es de otra version"
 [ "`m /vendor/lib/libSNApi.so`" = 77f8364c4fb4d7d1a6ea9b182306e696 ] || no "la pieza libSNApi es de otra version"
 case "`m $C/app.cfg`" in $FAB|$MIO) ;; *) no "el arranque de esta TV ya fue modificado (`m $C/app.cfg`)";; esac
 [ `df -k /OAD | tail -1 | awk '{print $(NF-2)}'` -gt 60000 ] || no "falta espacio: hacen falta 60 MB libres"
}
case "$1" in
mira) mira; [ -x $I/indice ] && echo "COMPATIBLE YA_INSTALADO" || echo "COMPATIBLE";;
pon) mira
 cd $N || no "no encuentro los archivos"; md5sum -c SUMAS >/dev/null 2>&1 || no "la copia llego incompleta; vuelve a intentarlo"
 mkdir -p $O $I/fondos $G
 # copia de lo original, una sola vez
 if [ ! -s $O/app.cfg ]; then if [ "`m $C/app.cfg`" = $FAB ]; then cp $C/app.cfg $O/app.cfg; elif [ "`m $C/app.cfg.bak`" = $FAB ]; then cp $C/app.cfg.bak $O/app.cfg; else no "no encuentro el arranque original para guardarlo"; fi; fi
 [ "`m $O/app.cfg`" = $FAB ] || no "la copia del arranque original no coincide"
 [ -s $O/setup.sh ] || sed '/^# launcher nuevo/,$d' $C/setup.sh >$O/setup.sh; [ -s $O/setup.sh ] || no "no pude guardar setup.sh"
 # arranque nuevo, a partir del original; solo vale si sale exactamente el probado
 sed -f app.sed $O/app.cfg >$C/app.cfg.n; [ "`m $C/app.cfg.n`" = $MIO ] || { rm -f $C/app.cfg.n; no "el arranque nuevo no salio como el probado; no cambie nada"; }
 for f in indice caja facil foto toca vigia yt.sh sincirculo.sh; do cp $f $I/$f.n && chmod 755 $I/$f.n && mv $I/$f.n $I/$f || no "no pude copiar $f"; done
 for f in fondos/*.565; do mv $f $I/$f || no "no pude copiar $f"; done
 for f in ciudad caja.ip canales; do [ -s $f ] && cp $f $I/$f; done
 [ -e $I/conf ] || { if [ -s $I/caja.ip ]; then echo "v1 0 3 0 0"; else printf 'v1 0 3 0 0\napps 6 3 4 5\n'; fi >$I/conf; }
 rm -f $I/intento; cp GO_UI $G/GO_UI.n && chmod 755 $G/GO_UI.n && mv $G/GO_UI.n $G/GO_UI || no "no pude poner la entrada"
 # seguro: si 3 encendidos seguidos no llegan sanos, vuelve solo el arranque original
 if ! grep -q "^# launcher nuevo" $C/setup.sh; then { cat $O/setup.sh; cat seguro.sh; } >$C/setup.n && chmod 755 $C/setup.n && mv $C/setup.n $C/setup.sh || no "no pude poner el seguro"; fi
 sync; chmod 755 $C/app.cfg.n; mv $C/app.cfg.n $C/app.cfg; sync
 [ "`m $C/app.cfg`" = $MIO ] && echo "LISTO" || no "el arranque no quedo bien";;
quita) [ "`m $O/app.cfg`" = $FAB ] && [ -s $O/setup.sh ] || no "no encuentro la copia original en la TV"
 cp $O/app.cfg $C/app.cfg.n && chmod 755 $C/app.cfg.n && mv $C/app.cfg.n $C/app.cfg && cp $O/setup.sh $C/setup.n && chmod 755 $C/setup.n && mv $C/setup.n $C/setup.sh || no "no pude devolver los originales"
 rm -f $G/GO_UI $C/arranque.n; sync; [ "`m $C/app.cfg`" = $FAB ] || no "revisa: el arranque no quedo original"
 rm -rf $I; sync; echo "LISTO";;
*) no "uso: mira, pon o quita";;
esac
