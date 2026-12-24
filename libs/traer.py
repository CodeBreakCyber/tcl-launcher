#!/usr/bin/env python3
"""Copia de TU TV las dos bibliotecas que hacen falta para compilar (no se incluyen aquí porque no son mías).
Uso: python3 libs/traer.py DIRECCION_DE_LA_TV"""
import os, socket, sys, threading, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from instalar import TV, PUERTO

def trae(tv, origen, destino):
    t = threading.Thread(target=tv.orden, args=(f'nc -l -p {PUERTO} <{origen}', 40), daemon=True); t.start()
    for _ in range(20):
        time.sleep(.5)
        try: c = socket.create_connection((tv.ip, PUERTO), 3); break
        except OSError: pass
    else: sys.exit('la TV no abrió la entrada')
    c.settimeout(6); d = b''
    try:
        while True:
            x = c.recv(65536)
            if not x: break
            d += x
    except socket.timeout: pass
    c.close()
    if d[:4] != b'\x7fELF': sys.exit(f'no llegó bien {origen}')
    open(os.path.join(os.path.dirname(os.path.abspath(__file__)), destino), 'wb').write(d); print(destino, len(d))

if len(sys.argv) != 2: sys.exit(__doc__)
for n in ('libc.so.6', 'libgcc_s.so.1'): trae(TV(sys.argv[1]), '/lib/' + n, n)
