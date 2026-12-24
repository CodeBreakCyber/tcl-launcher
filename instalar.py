#!/usr/bin/env python3
"""Instala el launcher en una TV TCL compatible, desde una computadora en la misma red Wi-Fi.
  python3 instalar.py            busca la TV, comprueba que sea compatible e instala
  python3 instalar.py --mira     solo comprueba, no cambia nada
  python3 instalar.py --quita    deja la TV como venia
  Opcional: --tv DIRECCION  --ciudad NOMBRE  --caja DIRECCION (TV Box)  --si (no preguntar)
Solo usa Python; no instala nada en la computadora."""
import socket,time,sys,os,io,tarfile,hashlib,json,urllib.request,urllib.parse
from concurrent.futures import ThreadPoolExecutor
AQUI=os.path.dirname(os.path.abspath(__file__)); PUERTO=9377
PRUEBA="[ -x /applications/bin/autorun ] && echo ES''_TCL"
def fuera(t): print('\n  ✗ '+t); sys.exit(1)
class TV:
    def __init__(s,ip): s.ip=ip
    def orden(s,cmd,t=20):
        """Manda una orden por telnet y devuelve lo que contesta. Nunca prueba claves: si la TV pide una, se rinde."""
        assert len(cmd.encode())<850
        c=socket.create_connection((s.ip,23),4); c.settimeout(.5); b=b''
        def lee(fin,t):
            nonlocal b; e=time.time()+t
            while time.time()<e and fin not in b:
                try: d=c.recv(8192)
                except socket.timeout: continue
                if not d: break
                i=0
                while i<len(d):
                    if d[i]==255 and i+2<len(d) and 251<=d[i+1]<=254:
                        c.sendall(bytes([255,{251:254,252:254,253:252,254:252}[d[i+1]],d[i+2]])); i+=3
                    else: b+=d[i:i+1]; i+=1
            return fin in b
        try:
            if not lee(b'# ',4): return None
            b=b''; c.sendall(("echo EMPI''EZA; "+cmd+"; echo TER''MINA\n").encode())
            if not lee(b'TERMINA\r\n',t): return None
            return b.decode(errors='replace').replace('\r','').split('EMPIEZA\n',1)[-1].split('TERMINA\n')[0].strip()
        finally: c.close()
def es_tv(ip):
    try: socket.create_connection((ip,23),.6).close()
    except OSError: return None
    try: return ip if 'ES_TCL' in (TV(ip).orden(PRUEBA,6) or '') else None
    except OSError: return None
def busca():
    s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM)
    try: s.connect(('192.0.2.1',9)); yo=s.getsockname()[0]
    except OSError: fuera('esta computadora no tiene red.')
    finally: s.close()
    print(f'  Buscando la TV en tu red ({yo.rsplit(".",1)[0]}.x)…')
    with ThreadPoolExecutor(64) as e: return [x for x in e.map(es_tv,[f'{yo.rsplit(".",1)[0]}.{i}' for i in range(1,255)]) if x]
def ciudad(n):
    u='https://geocoding-api.open-meteo.com/v1/search?'+urllib.parse.urlencode({'name':n,'count':5,'language':'es'})
    try: r=json.load(urllib.request.urlopen(u,timeout=10)).get('results') or []
    except Exception: print('  No pude buscar la ciudad ahora; el clima quedará vacío.'); return None
    return r
def empaca(extra):
    f=io.BytesIO(); suma=[]
    with tarfile.open(fileobj=f,mode='w',format=tarfile.USTAR_FORMAT) as t:
        def pon(n,d):
            i=tarfile.TarInfo('tcl-nuevo/'+n); i.size=len(d); i.mode=0o755; t.addfile(i,io.BytesIO(d)); suma.append(hashlib.md5(d).hexdigest()+'  '+n+'\n')
        d=tarfile.TarInfo('tcl-nuevo/fondos'); d.type=tarfile.DIRTYPE; d.mode=0o755; t.addfile(d)
        for r in ('tv','fondos'):
            b=os.path.join(AQUI,r)
            if not os.path.isdir(b): fuera(f'falta la carpeta «{r}». Descarga el .zip de la página de descargas, no el código fuente.')
            for n in sorted(os.listdir(b)): pon(n if r=='tv' else 'fondos/'+n,open(os.path.join(b,n),'rb').read())
        for n,d in extra.items(): pon(n,d)
        d=''.join(suma).encode(); i=tarfile.TarInfo('tcl-nuevo/SUMAS'); i.size=len(d); i.mode=0o644; t.addfile(i,io.BytesIO(d))
    return f.getvalue()
def manda(tv,d,destino):
    """La TV escucha y la computadora se conecta a ella: así ningún cortafuegos estorba."""
    with ThreadPoolExecutor(1) as e:
        r=e.submit(tv.orden,f'rm -rf {destino}; nc -l -p {PUERTO} </dev/null >{destino}; md5sum <{destino}',120)
        for _ in range(20):
            time.sleep(.5)
            try: c=socket.create_connection((tv.ip,PUERTO),3); break
            except OSError: pass
        else: fuera('la TV no abrió la entrada para recibir los archivos.')
        c.settimeout(60); c.sendall(d); c.shutdown(socket.SHUT_WR)
        try: c.recv(1)
        except OSError: pass
        c.close(); return hashlib.md5(d).hexdigest() in (r.result() or '')
def main():
    a=sys.argv[1:]; op=lambda n:a[a.index(n)+1] if n in a and a.index(n)+1<len(a) else None; si='--si' in a
    if '-h' in a or '--help' in a: print(__doc__); return
    pide=lambda t,d='':d if si else input('  '+t).strip()
    print('\n  Launcher para TV TCL\n')
    ip=op('--tv')
    if not ip:
        l=busca()
        if not l: fuera('no encontré una TV con el acceso abierto.\n    Revisa que esté encendida y en el mismo Wi-Fi. Si aun así no sale, tu modelo no deja entrar\n    y este launcher no se puede instalar en él.')
        ip=l[0]
        if len(l)>1: ip=pide('Hay varias: '+', '.join(l)+'. ¿Cuál? ',l[0])
    tv=TV(ip); print(f'  TV en {ip}')
    B='/OAD/tcl-nuevo'; TAR='/OAD/tcl-nuevo.tar'
    try:
        if 'ES_TCL' not in (tv.orden(PRUEBA,8) or ''): fuera('ese aparato no es una TV compatible.')
    except OSError: fuera('la TV no contesta. Enciéndela, espera un minuto y vuelve a intentar.')
    if '--quita' in a:
        if pide('¿Quitar el launcher y volver al menú original? (s/n) ','s').lower()!='s': return
        s=open(os.path.join(AQUI,'tv','instalar.sh'),'rb').read()
        if not manda(tv,s,'/tmp/tcl-quita.sh'): fuera('la copia falló; no cambié nada.')
        r=tv.orden('sh /tmp/tcl-quita.sh quita',40) or 'sin respuesta'
        if 'LISTO' not in r: fuera(r)
        print('\n  ✓ Quitado. Apaga la TV, espera 10 segundos y enciéndela.\n'); return
    s=open(os.path.join(AQUI,'tv','instalar.sh'),'rb').read()
    if not manda(tv,s,'/tmp/tcl-mira.sh'): fuera('la TV no recibió bien la prueba; no cambié nada.')
    r=tv.orden('sh /tmp/tcl-mira.sh mira; rm -f /tmp/tcl-mira.sh',30) or 'sin respuesta'
    if 'COMPATIBLE' not in r: fuera('tu TV no es compatible y no cambié nada.\n    '+r)
    print('  ✓ Es compatible'+(' (ya lo tiene: se actualizará y conservará tus ajustes)' if 'YA_INSTALADO' in r else ''))
    if '--mira' in a: return
    extra={}
    n=op('--ciudad') or (pide('¿Tu ciudad, para el clima? (Enter para dejarlo así) ') if not si else '')
    if n:
        l=ciudad(n) or []
        if l:
            k=0
            if len(l)>1 and not si:
                for i,c in enumerate(l): print(f'    {i+1}. {c["name"]}, {c.get("admin1","")} ({c.get("country","")})')
                q=pide('¿Cuál? [1] '); k=int(q)-1 if q.isdigit() and 0<int(q)<=len(l) else 0
            c=l[k]; extra['ciudad']=f'{c["name"]}|{c["latitude"]:.5f}|{c["longitude"]:.5f}'.encode(); print(f'  Clima de {c["name"]}')
        elif l==[]: print('  No encontré esa ciudad; el clima quedará como estaba.')
    k=op('--caja') or (pide('¿Dirección de tu TV Box Android en HDMI 2? (Enter si no tienes o no cambió) ') if not si else '')
    if k:
        try: socket.inet_aton(k); assert k.count('.')==3; extra['caja.ip']=k.encode()
        except (OSError,AssertionError): fuera('esa dirección no es válida; debe ser como 192.168.1.50')
    if pide('¿Instalar ahora? (s/n) ','s').lower()!='s': print('  No cambié nada.'); return
    d=empaca(extra); print(f'  Copiando {len(d)//1048576} MB…')
    if not manda(tv,d,TAR): tv.orden(f'rm -f {TAR}'); fuera('la copia llegó incompleta; no cambié nada. Vuelve a intentar.')
    r=tv.orden(f'cd /OAD; tar xf {TAR}; rm -f {TAR}; sh {B}/instalar.sh pon; rm -rf {B}',120) or 'sin respuesta'
    if 'LISTO' not in r: fuera(r)
    print('\n  ✓ Instalado. Apaga la TV con el control, espera 10 segundos y enciéndela.\n    Para volver al menú original: ejecuta esto mismo con --quita\n')
if __name__=='__main__':
    try: main()
    except (KeyboardInterrupt,EOFError): print('\n  Cancelado.')
