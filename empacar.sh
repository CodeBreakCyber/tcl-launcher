#!/bin/sh
# Crea los tres paquetes de descarga en salida/
cd "$(dirname "$0")" || exit 1; ln -sfn launcher/assets/fondos fondos; rm -rf salida; mkdir -p salida
python3 -B -c "import instalar as i;open('salida/paquete.tar','wb').write(i.empaca({}))" || exit 1
for s in windows mac linux; do d=salida/$s/tcl-launcher; mkdir -p $d; cp LICENSE TERCEROS.md $d/; cp launcher/assets/OFL.txt $d/LICENCIA-LETRAS.txt; cp fotos/CREDITOS.txt $d/CREDITOS-FOTOS.txt; done
mkdir salida/windows/tcl-launcher/tv; cp tv/instalar.sh salida/windows/tcl-launcher/tv/; cp INSTALAR.bat QUITAR.bat instalar.ps1 salida/paquete.tar salida/windows/tcl-launcher/
for s in mac linux; do d=salida/$s/tcl-launcher; cp instalar.py $d/; cp -r tv $d/; cp -rL fondos $d/fondos; done
cp INSTALAR.sh QUITAR.sh salida/linux/tcl-launcher/; for x in INSTALAR QUITAR; do cp $x.sh salida/mac/tcl-launcher/$x.command; done
python3 - <<'P'
import os,zipfile
for s in ('windows','mac'):
    with zipfile.ZipFile(f'salida/tcl-launcher-{s}.zip','w',zipfile.ZIP_DEFLATED) as z:
        for r,_,fs in os.walk(f'salida/{s}'):
            for f in sorted(fs): p=os.path.join(r,f); z.write(p,os.path.relpath(p,f'salida/{s}'))
P
tar czf salida/tcl-launcher-linux.tar.gz --owner=0 --group=0 -C salida/linux tcl-launcher
rm -rf salida/windows salida/mac salida/linux salida/paquete.tar; (cd salida && sha256sum tcl-* >SUMAS.txt); ls -l salida
