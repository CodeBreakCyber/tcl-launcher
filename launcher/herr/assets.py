# Genera assets/fuente.bin y assets/iconos.bin (máscaras alfa ya rasterizadas)
import struct,subprocess,os,tempfile
from PIL import Image,ImageFont,ImageDraw
A=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','assets')
CH=[chr(c) for c in range(32,127)]+[chr(c) for c in range(0xa1,0x100) if c!=0xad]+list('–—‘’“”•…‹›')
DG=list('0123456789:');Q='/usr/share/fonts/truetype/quicksand/Quicksand-Light.ttf'
T=[(26,600,CH),(30,600,CH),(40,700,CH),(64,700,CH),(170,700,DG),(128,700,DG),(96,700,DG),(170,0,DG),(128,0,DG),(64,0,DG),(170,1,DG),(128,1,DG),(64,1,DG),(96,0,DG),(96,1,DG)] # 0 = Quicksand fina, 1 = solo el contorno
out=bytearray();tab=bytearray();cab=bytearray();base=8+len(T)*16
for px,w,cs in T:
    f=ImageFont.truetype(A+'/fg.ttf' if w else Q,px);bo=max(3,px//32) if w==1 else 0
    if w:f.set_variation_by_axes([w if w>1 else 700])
    cab+=struct.pack('<IIII',px,len(cs),base+len(tab),0)
    for c in sorted(cs):
        x0,y0,x1,y1=f.getbbox(c,anchor='ls');adv=round(f.getlength(c));w_,h_=max(0,x1-x0),max(0,y1-y0)
        if w_ and h_:
            im=Image.new('L',(w_,h_),0);ImageDraw.Draw(im).text((-x0,-y0),c,font=f,fill=255,anchor='ls');
            if bo:
                from PIL import ImageFilter,ImageChops
                g=Image.new('L',(w_*4+80,h_*4+80),0);F4=ImageFont.truetype(A+'/fg.ttf',px*4);F4.set_variation_by_axes([700]);ImageDraw.Draw(g).text((40-x0*4,40-y0*4),c,font=F4,fill=255,anchor='ls')
                k=g
                for _ in range(bo*2):k=k.filter(ImageFilter.MinFilter(5))
                im=ImageChops.subtract(g,k).resize((w_+20,h_+20),Image.LANCZOS).crop((10,10,10+w_,10+h_))
            b=im.tobytes()
        else:b=b'';w_=h_=0
        tab+=struct.pack('<IIhhHHHH',ord(c),len(out),x0,y0,w_,h_,adv,0);out+=b
open(A+'/fuente.bin','wb').write(struct.pack('<II',len(T),base+len(tab))+cab+tab+out)
# iconos: trazo único, 24x24, mismas reglas (trazo 1.6, puntas redondas)
P=dict(
hdmi='<path d="M3 8h18v5l-2.500 4h-13L3 13z"/><path d="M7 11.500h10"/>',
antena='<path d="M12 11v10M8.500 21h7"/><circle cx="12" cy="9" r="1.800"/><path d="M8 5a5.700 5.700 0 0 0 0 8M16 5a5.700 5.700 0 0 1 0 8M5 2.500a9.300 9.300 0 0 0 0 13M19 2.500a9.300 9.300 0 0 1 0 13"/>',
cable='<circle cx="12" cy="12" r="8.500"/><circle cx="12" cy="12" r="4.500"/><circle cx="12" cy="12" r=".9" fill="#000"/>',
av='<circle cx="5.500" cy="12" r="3"/><circle cx="12" cy="12" r="3"/><circle cx="18.500" cy="12" r="3"/><path d="M5.500 15v5M12 15v5M18.500 15v5"/>',
usb='<path d="M7 3h10v7H7zM5.500 10h13v7.500a3 3 0 0 1-3 3h-7a3 3 0 0 1-3-3z"/><path d="M10 6v1M14 6v1"/>',
web='<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3.500 3.500 3.500 14.500 0 18M12 3c-3.500 3.500-3.500 14.500 0 18"/>',
video='<rect x="2.500" y="5" width="19" height="14" rx="3"/><path d="M10 9l5 3-5 3z" fill="#000"/>',
cine='<path d="M3 9h18v11H3zM3 9l1-4.500 17-1L21 9M8 4.300L7 9M13.500 4L12.500 9M19 3.600L18 9"/>',
compartir='<path d="M3 6.500h6l2 2.500h10v10.500H3z"/><path d="M9 14.500a4.300 4.300 0 0 1 6 0"/><path d="M12 17v.1"/>',
espejo='<path d="M7 18H3V5h18v13h-4"/><path d="M12 14l4.500 6h-9z" fill="#000"/>',
tienda='<path d="M4 9h16l-1 11.500H5zM8.500 9V7.500a3.500 3.500 0 0 1 7 0V9"/>',
gente='<circle cx="12" cy="8" r="4"/><path d="M4 21c.5-5 4-7 8-7s7.500 2 8 7"/>',
sol='<circle cx="12" cy="12" r="4.500"/><path d="M12 2v2.500M12 19.500V22M2 12h2.500M19.500 12H22M5 5l1.700 1.700M17.300 17.300L19 19M19 5l-1.700 1.700M6.700 17.300L5 19"/>',
luna='<path d="M20 14.500A8.500 8.500 0 1 1 9.500 4a7 7 0 0 0 10.500 10.500z"/>',
sonido='<path d="M3.500 9.500H7L12 5v14l-5-4.500H3.500z"/><path d="M15.500 9a4.500 4.500 0 0 1 0 6M18.300 6.200a8.300 8.300 0 0 1 0 11.600"/>',
mudo='<path d="M3.500 9.500H7L12 5v14l-5-4.500H3.500zM16 9.500l5 5M21 9.500l-5 5"/>',
reloj='<circle cx="12" cy="12" r="9"/><path d="M12 6.500V12l4 2.500"/>',
wifi4='<path d="M2.500 9.500a13.500 13.500 0 0 1 19 0M5.700 13a9 9 0 0 1 12.600 0M8.900 16.300a4.400 4.400 0 0 1 6.200 0"/><circle cx="12" cy="19.500" r=".8" fill="#000"/>',
wifi3='<path d="M5.700 13a9 9 0 0 1 12.600 0M8.900 16.300a4.400 4.400 0 0 1 6.200 0"/><circle cx="12" cy="19.500" r=".8" fill="#000"/>',
wifi2='<path d="M8.900 16.300a4.400 4.400 0 0 1 6.200 0"/><circle cx="12" cy="19.500" r=".8" fill="#000"/>',
wifi0='<path d="M2.500 9.500a13.500 13.500 0 0 1 19 0M5.700 13a9 9 0 0 1 12.600 0M8.900 16.300a4.400 4.400 0 0 1 6.200 0M4 3l16 18"/>',
energia='<path d="M12 3v8.500"/><path d="M6.800 6.200a8 8 0 1 0 10.400 0"/>',
candado='<rect x="4.500" y="10.500" width="15" height="10.500" rx="2"/><path d="M8 10.500V7.500a4 4 0 0 1 8 0v3M12 14.500v2.500"/>',
disco='<ellipse cx="12" cy="5.500" rx="8" ry="2.800"/><path d="M4 5.500v13c0 1.500 3.600 2.800 8 2.800s8-1.300 8-2.800v-13M4 12c0 1.500 3.600 2.800 8 2.800s8-1.300 8-2.800"/>',
info='<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7.500v.1"/>',
tv='<rect x="2.500" y="4" width="19" height="13" rx="1.500"/><path d="M8 21h8M12 17v4"/>',
volver='<path d="M9 5L4 10l5 5M4 10h10.500a5.500 5.500 0 0 1 0 11H8"/>',
buscar='<circle cx="10.500" cy="10.500" r="7"/><path d="M15.700 15.700L21.500 21.500"/>',
estrella='<path d="M12 3l2.700 5.900 6.300.8-4.700 4.400 1.300 6.400L12 17.300l-5.600 3.200 1.300-6.400L3 9.700l6.300-.8z"/>',
nube='<path d="M7 19a4.500 4.500 0 0 1-.4-9 6 6 0 0 1 11.500 1.300A3.900 3.900 0 0 1 17.600 19z"/>',
nubesol='<path d="M8 20a4 4 0 0 1-.3-8 5.300 5.300 0 0 1 10.200 1.100A3.500 3.500 0 0 1 17.500 20z"/><path d="M10.500 5.500a4 4 0 0 1 7.500 3.500M13.500 1.500v1.200M19.500 3.500l-.9.900M21.700 9.200h-1.200"/>',
lluvia='<path d="M7 14.500a4 4 0 0 1-.4-8 5.600 5.600 0 0 1 10.900 1.200 3.500 3.500 0 0 1 .1 6.800z"/><path d="M8 18l-1 3M12.500 18l-1 3M17 18l-1 3"/>',
tormenta='<path d="M7 14a4 4 0 0 1-.4-8 5.600 5.600 0 0 1 10.900 1.200 3.500 3.500 0 0 1 .1 6.800"/><path d="M13 11l-3 5h4l-3 5.500"/>',
nieve='<path d="M12 2.500v19M3.800 7.200l16.400 9.600M20.200 7.200L3.800 16.800M9.500 4.500L12 7l2.500-2.500M9.500 19.500L12 17l2.500 2.500"/>',
niebla='<path d="M4 7h13M7 11h13M3 15h14M8 19h11"/>',
der='<path d="M4 12h15M13 5.500l6.500 6.500-6.500 6.500"/>',
casa='<path d="M3 11.500L12 4l9 7.500M5.500 9.700V20h13V9.700M10 20v-5.500h4V20"/>',
ajustes='<path d="M4 7h9M18.500 7H20M4 17h1.500M11 17h9"/><circle cx="15.700" cy="7" r="2.700"/><circle cx="8.300" cy="17" r="2.700"/>',
foto='<rect x="3" y="4.500" width="18" height="15" rx="2"/><circle cx="8.500" cy="9.500" r="1.600"/><path d="M4 17.500l5.500-5 3.500 3 3-2.500 4.500 4"/>',
ok='<path d="M4 12.500l5.500 5.500L20.500 7"/>',
borrar='<path d="M9 5h12v14H9l-6.500-7zM12.500 9.500l5 5M17.500 9.500l-5 5"/>',
)
N=list(P);S=[40,60,84,112]
html='<body style="margin:0;background:#fff">'
pos={};y=0
for s in S:
    x=0
    for n in N:
        if x+s>1400:x=0;y+=s
        pos[n,s]=(x,y);html+=f'<svg style="position:absolute;left:{x}px;top:{y}px" width="{s}" height="{s}" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="{1.9 if s==40 else 1.7 if s==60 else 1.6}" stroke-linecap="round" stroke-linejoin="round">{P[n]}</svg>';x+=s
    y+=s
t=tempfile.mkdtemp();open(t+'/i.html','w').write(html)
subprocess.run(['chromium','--headless','--no-sandbox','--disable-gpu','--hide-scrollbars',f'--window-size=1400,{y+100}',f'--screenshot={t}/i.png','file://'+t+'/i.html'],check=True,stderr=subprocess.DEVNULL,timeout=60)
im=Image.open(t+'/i.png').convert('L');im.save(A+'/iconos.png');o=bytearray()
for s in S[:3]:
    for n in N:
        x,yy=pos[n,s];o+=bytes(255-v for v in im.crop((x,yy,x+s,yy+s)).tobytes())
open(A+'/iconos.bin','wb').write(o);m=bytearray()
for n in N:
    x,yy=pos[n,112];m+=bytes(255-v for v in im.crop((x,yy,x+112,yy+112)).tobytes())
open(A+'/marcas.bin','wb').write(m)
open(A+'/iconos.rs','w').write('// generado por herr/assets.py\n#![allow(dead_code)]\n'+''.join(f'pub const {n.upper()}:u8={i};\n' for i,n in enumerate(N))+f'pub const N:usize={len(N)};\n')
print(len(N),'iconos',len(o),'fuente',os.path.getsize(A+'/fuente.bin'))
