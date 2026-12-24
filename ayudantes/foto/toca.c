/* toca <ruta>: reproduce un video o una cancion con el decodificador de la TV (GStreamer 0.10 de fabrica).
   Ordenes en /tmp/toca.mando: p pausa/sigue, + adelanta, - atrasa, s termina. Estado en /tmp/toca.est: "segundo total pausa".
   Al acabar escribe /tmp/toca.fin: 0 termino, 1 error, 2 detenido. */
typedef __SIZE_TYPE__ size_t; typedef long long i64;
extern void*dlopen(const char*,int); extern void*dlsym(void*,const char*); extern char*dlerror(void); extern int printf(const char*,...); extern int snprintf(char*,size_t,const char*,...); extern void _exit(int);
extern int open(const char*,int,...); extern int read(int,void*,size_t); extern int write(int,const void*,size_t); extern int close(int); extern int unlink(const char*); extern int rename(const char*,const char*); extern void*signal(int,void*); extern int fflush(void*);
static void pon(const char*n,const char*t){ int l=0; while(t[l])l++; char q[64]; snprintf(q,64,"%s.n",n); int f=open(q,0x301,0644); if(f<0)return; write(f,t,l); close(f); rename(q,n); }
static volatile int para; static void fuera(int s){ (void)s; para=1; }
const int _IO_stdin_used=0x20001;
extern int prctl(int,...); extern void*signal(int,void*); struct lc{unsigned a,b;}; extern int setrlimit(); static void caido(int s){ (void)s; _exit(97); }
int main(int c,char**v){ { struct lc l={0,0}; setrlimit(4,&l); prctl(4,0); int q[]={4,6,8,10,11}; for(int i=0;i<5;i++)signal(q[i],caido); }
  if(c<2)return 2; signal(15,fuera); signal(2,fuera); unlink("/tmp/toca.fin"); unlink("/tmp/toca.est"); unlink("/tmp/toca.mando");
  { static const char*const q[]={"libpthread.so.0","librt.so.1","libstdc++.so.6","liblinux.so","libMMAPInfo.so","libsysteminfo.so","libDBC.so",0}; for(int i=0;q[i];i++)if(!dlopen(q[i],0x5))printf("toca: %s\n",dlerror()); }
  void*g=dlopen("libgstreamer-0.10.so.0",0x5),*o=dlopen("libgobject-2.0.so.0",0x5); if(!g||!o){printf("toca: %s\n",dlerror());pon("/tmp/toca.fin","1");return 1;}
  #define F(h,t,n,a) t(*n)a=dlsym(h,#n); if(!n){printf("toca: falta %s\n",#n);pon("/tmp/toca.fin","1");return 1;}
  F(g,void,gst_init,(int*,char***)) F(g,void*,gst_element_factory_make,(const char*,const char*)) F(g,int,gst_element_set_state,(void*,int)) F(g,void*,gst_element_get_bus,(void*))
  F(g,void*,gst_bus_timed_pop_filtered,(void*,unsigned long long,int)) F(g,int,gst_element_query_position,(void*,int*,i64*)) F(g,int,gst_element_query_duration,(void*,int*,i64*)) F(g,int,gst_element_seek_simple,(void*,int,int,i64))
  F(g,char*,gst_filename_to_uri,(const char*,void*)) F(o,void,g_object_set,(void*,const char*,...)) F(g,void,gst_message_parse_error,(void*,void**,char**))
  gst_init(0,0); void*p=gst_element_factory_make("playbin2","p"); if(!p){printf("toca: sin playbin2\n");pon("/tmp/toca.fin","1");return 1;}
  char*u=0; F(o,void*,g_type_check_instance,(void*)) (void)g_type_check_instance; { void*gl=dlopen("libglib-2.0.so.0",0x5); char*(*k)(const char*,const char*,void*)=gl?dlsym(gl,"g_filename_to_uri"):0; if(k)u=k(v[1],0,0); } if(!u){pon("/tmp/toca.fin","1");return 1;}
  g_object_set(p,"uri",u,(void*)0); void*b=gst_element_get_bus(p); int r=gst_element_set_state(p,4); printf("toca: empieza r=%d %s\n",r,u); fflush(0);
  int pausa=0,fin=-1; i64 dur=0; char t[64];
  while(fin<0){
    void*m=gst_bus_timed_pop_filtered(b,150000000ull,3);
    if(m){ int ty=((int*)m)[6]; if(ty==1)fin=0; else { void*e=0; char*d=0; gst_message_parse_error(m,&e,&d); printf("toca: error %s | %s\n",e?((char**)e)[2]:"?",d?d:""); fin=1; } }
    if(para)fin=2; int fm=3; i64 x=0; if(!gst_element_query_position(p,&fm,&x)||x<0)x=0; fm=3; i64 y=0; if(gst_element_query_duration(p,&fm,&y)&&y>0)dur=y;
    int f=open("/tmp/toca.mando",0); if(f>=0){ int n=read(f,t,8); close(f); unlink("/tmp/toca.mando");
      for(int i=0;i<n;i++){ if(t[i]=='p'){pausa=!pausa;gst_element_set_state(p,pausa?3:4);} else if(t[i]=='s')fin=2; else if(t[i]=='+'||t[i]=='-'){ x+=(t[i]=='+'?15:-15)*1000000000ll; if(x<0)x=0; if(dur&&x>dur-2000000000ll)x=dur-2000000000ll; if(x<0)x=0; gst_element_seek_simple(p,3,5,x); } } }
    snprintf(t,64,"%d %d %d",(int)(x/1000000000ll),(int)(dur/1000000000ll),pausa); pon("/tmp/toca.est",t); }
  gst_element_set_state(p,1); printf("toca: fin %d\n",fin); fflush(0); snprintf(t,8,"%d",fin); pon("/tmp/toca.fin",t); _exit(0); }
