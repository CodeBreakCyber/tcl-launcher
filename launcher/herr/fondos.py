import numpy as np,os
from PIL import Image
B=os.path.dirname(os.path.abspath(__file__));O=B+'/../assets/fondos';os.makedirs(O,exist_ok=True)
D=np.array([[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]])/16-.5
for k,i in enumerate([857,477,724,327,788,296,1022,10,974,1041,184,391,871,831,888,881,684]):
    a=np.asarray(Image.open(f'{B}/../../fotos/{i}.jpg').convert('RGB').resize((1280,720)),float)*.86
    # las fotos claras se oscurecen por la izquierda, donde van reloj y saludo
    lum=a[:360,120:760].mean();v=min(.5,max(0,(lum-85)/170));a=a*(1-v*np.clip(1.15-np.arange(1280)/1000,0,1))[None,:,None]
    d=np.tile(D,(180,320))[:,:,None]*np.array([8,4,8]);a=np.clip(a+d,0,255).astype(np.uint16)
    ((a[...,0]>>3)<<11|(a[...,1]>>2)<<5|a[...,2]>>3).astype('<u2').tofile(f'{O}/{k}.565')
