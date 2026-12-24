/* Con un tercer argumento (tubo) pasa ademas las teclas a b i d o v al teclado de la caja por la misma conexion.
   Abre una app en la TV Box por su puerto de control (ADB). Sin librerias. Uso: caja IP "orden"
   Sale con 0 si la caja acepto la orden; 2 sin conexion; 3 pide clave; 4 respuesta rara. Limite 10 s para conectar; despues espera a que la orden termine. */
typedef unsigned u;
static long sc(long n,long a,long b,long c){
  register long v0 __asm__("$2")=n; register long a0 __asm__("$4")=a; register long a1 __asm__("$5")=b; register long a2 __asm__("$6")=c; register long a3 __asm__("$7")=0;
  __asm__ volatile("syscall":"+r"(v0),"+r"(a3):"r"(a0),"r"(a1),"r"(a2):"$1","$3","$8","$9","$10","$11","$12","$13","$14","$15","$24","$25","hi","lo","memory");
  return a3?-1:v0; }
#define N 4000
#define OK_ "141\n" /* 97 = OK en el teclado de la caja */
static int s; static unsigned char d[4200]; static u h[6];
static void fin(int r){ sc(N+1,r,0,0); for(;;); }
static int lee(void*p,int n){ char*q=p; while(n>0){ long r=sc(N+3,s,(long)q,n); if(r<=0)return 0; q+=r;n-=r;} return 1; }
static void esc(const void*p,int n){ const char*q=p; while(n>0){ long r=sc(N+4,s,(long)q,n); if(r<=0)fin(2); q+=r;n-=r;} }
static void manda(u c,u a,u b,const char*t,int n){ u k=0; for(int i=0;i<n;i++)k+=(unsigned char)t[i]; u m[6]={c,a,b,(u)n,k,~c}; esc(m,24); if(n)esc(t,n); }
static int recibe(void){ if(!lee(h,24)||h[3]>4096)return 0; return h[3]?lee(d,h[3]):1; }
#define CNXN 0x4e584e43u
#define AUTH 0x48545541u
#define OPEN 0x4e45504fu
#define OKAY 0x59414b4fu
#define CLSE 0x45534c43u
#define WRTE 0x45545257u
void principal(long*sp){
  long c=sp[0]; char**v=(char**)(sp+1); if(c<3)fin(1);
  u ip=0,x=0; for(char*p=v[1];;p++){ if(*p>='0'&&*p<='9')x=x*10+*p-'0'; else { ip=(ip>>8)|(x<<24); x=0; if(!*p)break; } }
  struct{unsigned short f,p;u a;char z[8];}ad={2,0,ip,{0}}; ad.p=(unsigned short)((5555&255)<<8|5555>>8);
  sc(N+27,10,0,0); s=sc(N+183,2,2,0); if(s<0||sc(N+170,s,(long)&ad,16)<0)fin(2); /* en MIPS SOCK_STREAM es 2 */
  manda(CNXN,0x01000000,4096,"host::",7); if(!recibe())fin(4); if(h[0]==AUTH)fin(3); if(h[0]!=CNXN)fin(4);
  static char o[600]="shell:"; int n=6; for(char*p=v[2];*p&&n<598;)o[n++]=*p++; o[n++]=0; manda(OPEN,1,0,o,n);
  int t=-1; u r2=0; int libre=0;
  if(c>3){ sc(N+14,(long)v[3],0010600,0); t=sc(N+5,(long)v[3],2|0x80,0);
    static const char k[]="shell:for i in 0 1 2 3 4 5 6 7; do [ \"`cat /sys/class/input/event$i/device/name`\" = aml_keypad ] && D=/dev/input/event$i; done; Z='\\0000\\0000\\0000\\0000'; k(){ print -n \"$Z$Z\\0001\\0000\\0$1\\0000\\0001\\0000\\0000\\0000$Z$Z$Z$Z$Z$Z\\0001\\0000\\0$1\\0000$Z$Z$Z$Z$Z\" >$D; }; while read x; do k $x; done";
    if(t>=0)manda(OPEN,2,0,k,sizeof k); }
  int bien=0;
  for(;;){
    struct{int f;short e,r;}q[2]={{s,1,0},{t,1,0}}; int hay=(t>=0&&libre)?2:1;
    if(sc(N+188,(long)q,hay,-1)<0)continue;
    if(hay==2&&(q[1].r&1)){ char b[8]; long m=sc(N+3,t,(long)b,1); if(m==1){ const char*z=0; switch(b[0]){case'a':z="147\n";break;case'b':z="154\n";break;case'i':z="151\n";break;case'd':z="152\n";break;case'o':z=OK_;break;case'v':z="236\n";break;} if(z){libre=0;manda(WRTE,2,r2,z,4);} } }
    if(!(q[0].r))continue;
    if(!recibe())fin(4);
    if(h[0]==OKAY){ if(h[2]==2){r2=h[1];libre=1;} else if(!bien){bien=1;sc(N+27,0,0,0);} }
    else if(h[0]==WRTE){ if(h[2]==1)sc(N+4,1,(long)d,h[3]); manda(OKAY,h[2],h[1],0,0); }
    else if(h[0]==CLSE){ if(h[2]==2){libre=0;t=-1;} else { manda(CLSE,1,h[1],0,0); fin(bien?0:4);} }
  } }
__asm__(".globl inicio\n.set noreorder\ninicio: move $4,$29\n addiu $29,$29,-32\n la $25,principal\n jr $25\n nop\n.set reorder\n");
