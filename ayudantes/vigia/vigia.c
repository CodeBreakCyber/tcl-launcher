/* Vigilante de memoria: sin librerías, unas pocas páginas fijas en RAM.
   Si libre+caché < 48 MB durante 3 s, cierra la app web antes de que la TV se apague. */
typedef unsigned u;
static long sc(long n,long a,long b,long c,long d){
  register long v0 __asm__("$2")=n; register long a0 __asm__("$4")=a; register long a1 __asm__("$5")=b; register long a2 __asm__("$6")=c; register long a3 __asm__("$7")=d;
  __asm__ volatile("syscall":"+r"(v0),"+r"(a3):"r"(a0),"r"(a1),"r"(a2):"$1","$3","$8","$9","$10","$11","$12","$13","$14","$15","$24","$25","hi","lo","memory");
  return a3?-1:v0; }
#define N 4000
#ifndef LIM
#define LIM 48
#endif
static char b[2048];
static int val(const char*k,int n){ for(int i=0;i<n;i++){ if(i&&b[i-1]!='\n')continue; int j=0; while(k[j]&&i+j<n&&b[i+j]==k[j])j++; if(k[j])continue; i+=j; while(i<n&&b[i]==' ')i++; int v=0; while(i<n&&b[i]>='0'&&b[i]<='9')v=v*10+b[i++]-'0'; return v/1024;} return -1; }
static const char cmd[]=": >/tmp/indice.aviso; echo \"[`cut -d. -f1 /proc/uptime`] vigilante: poca memoria, cierro la web\" >>/tmp/indice.log; for p in `ps | grep -E '/MstarLauncher|opera-tv-browser|gogiopera' | grep -v grep | awk '{print $1}'`; do kill -9 $p; done";
void inicio(void){
  static char*const av[]={"sh","-c",(char*)cmd,0}; static char*const ev[]={"PATH=/bin:/usr/bin:/sbin:/usr/sbin",0};
  struct{long s,n;}t; int poca=0; sc(N+156,3,0,0,0); /* mlockall */
  for(;;){ t.s=1;t.n=0; sc(N+166,(long)&t,0,0,0);
    long f=sc(N+5,(long)"/proc/meminfo",0,0,0); if(f<0)continue; long n=sc(N+3,f,(long)b,sizeof b-1,0); sc(N+6,f,0,0,0); if(n<=0)continue;
    int l=val("MemFree:",n),c=val("Cached:",n); if(l<0||c<0)continue; poca=l+c<LIM?poca+1:0;
    if(poca>=3){ poca=0; long p=sc(N+2,0,0,0,0); if(p==0){ sc(N+11,(long)"/bin/sh",(long)av,(long)ev,0); sc(N+1,1,0,0,0);} sc(N+7,p,0,0,0); t.s=5; sc(N+166,(long)&t,0,0,0);} } }
