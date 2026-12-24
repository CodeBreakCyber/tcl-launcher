/* foto <archivo> <salida.565>: abre una foto JPG o PNG, la endereza y la ajusta a 1280x720 (RGB565).
   Proceso aparte: si la foto esta danada o es enorme, solo termina este programa. */
typedef __SIZE_TYPE__ size_t; typedef struct F FILE;
extern FILE*fopen(const char*,const char*); extern size_t fread(void*,size_t,size_t,FILE*); extern size_t fwrite(const void*,size_t,size_t,FILE*); extern int fclose(FILE*); extern int fseek(FILE*,long,int);
extern void*malloc(size_t); extern void*calloc(size_t,size_t); extern void*realloc(void*,size_t); extern void free(void*); extern void*memset(void*,int,size_t); extern void*memcpy(void*,const void*,size_t); extern int memcmp(const void*,const void*,size_t); extern int abs(int);
extern void _exit(int); extern int printf(const char*,...); extern int rename(const char*,const char*); extern unsigned alarm(unsigned); extern void*dlopen(const char*,int); extern void*dlsym(void*,const char*); extern int snprintf(char*,size_t,const char*,...); extern int nice(int);
struct lim{unsigned a,b;}; 
#define JPEG_INTERNAL_OPTIONS_NO
#include "jpeglib.h"
#define STB_IMAGE_IMPLEMENTATION
#define STBI_ONLY_PNG
#define STBI_ONLY_BMP
#define STBI_ONLY_GIF
#define STBI_NO_STDIO
#define STBI_NO_HDR
#define STBI_NO_LINEAR
#define STBI_NO_THREAD_LOCALS
#define STBI_NO_SIMD
#define STBI_ASSERT(x)
#include "stb_image.h"
#define W 1280
#define H 720
static unsigned short*sal; static int ow,oh,giro=1;
static void falla(int n){ printf("foto: error %d\n",n); _exit(n); }
static void err(j_common_ptr c){ printf("foto: jpeg codigo %d\n",c->err->msg_code); _exit(5); }
static void calla(j_common_ptr c){ (void)c; } static void calla2(j_common_ptr c,int n){ (void)c;(void)n; }
/* pinta el pixel de origen (x,y de la imagen decodificada w*h) recorriendo el destino */
static void ajusta(const unsigned char*p,int w,int h,int c){
  int gw=giro>4?h:w, gh=giro>4?w:h; ow=W; oh=(int)((long long)gh*W/gw); if(oh>H){oh=H; ow=(int)((long long)gw*H/gh);} if(ow<1)ow=1; if(oh<1)oh=1;
  if(ow>gw*3){ow=gw*3; oh=gh*3;} int x0=(W-ow)/2,y0=(H-oh)/2;
  for(int y=0;y<oh;y++)for(int x=0;x<ow;x++){
    unsigned fx=(unsigned)(((unsigned long long)x*2+1)*gw*128/ow), fy=(unsigned)(((unsigned long long)y*2+1)*gh*128/oh); fx=fx>128?fx-128:0; fy=fy>128?fy-128:0;
    int s[3]={0,0,0};
    for(int k=0;k<4;k++){ int ix=(int)(fx>>8)+(k&1), iy=(int)(fy>>8)+(k>>1); if(ix>=gw)ix=gw-1; if(iy>=gh)iy=gh-1; int q=((k&1)?(fx&255):256-(fx&255))*((k>>1)?(fy&255):256-(fy&255)); int a,b;
      switch(giro){case 2:a=w-1-ix;b=iy;break;case 3:a=w-1-ix;b=h-1-iy;break;case 4:a=ix;b=h-1-iy;break;case 5:a=iy;b=ix;break;case 6:a=iy;b=h-1-ix;break;case 7:a=w-1-iy;b=h-1-ix;break;case 8:a=w-1-iy;b=ix;break;default:a=ix;b=iy;}
      const unsigned char*o=p+((size_t)b*w+a)*c; for(int j=0;j<3;j++)s[j]+=o[c==1?0:j]*q; }
    int r=s[0]>>16,g=s[1]>>16,z=s[2]>>16; sal[(y0+y)*W+x0+x]=(unsigned short)((r>>3)<<11|(g>>2)<<5|z>>3); } }
static int orienta(const unsigned char*d,int n){ /* EXIF 0x0112 */
  if(n<20||d[0]!='E'||d[1]!='x')return 1; const unsigned char*t=d+6; n-=6; int le=t[0]=='I';
  #define U2(o) (le?t[o]|t[(o)+1]<<8:t[o]<<8|t[(o)+1])
  unsigned o=le?t[4]|t[5]<<8|t[6]<<16|(unsigned)t[7]<<24:(unsigned)t[4]<<24|t[5]<<16|t[6]<<8|t[7]; if(o>(unsigned)n-2)return 1; int q=U2(o); o+=2;
  for(;q>0&&o+12<=(unsigned)n;q--,o+=12)if(U2(o)==0x112){int v=U2(o+8);return v>=1&&v<=8?v:1;} return 1; }
const int _IO_stdin_used=0x20001;
extern int prctl(int,...); extern void*signal(int,void*); struct lc{unsigned a,b;}; extern int setrlimit(); static void caido(int s){ (void)s; _exit(97); }
int main(int c,char**v){ { struct lc l={0,0}; setrlimit(4,&l); prctl(4,0); int q[]={4,6,8,10,11}; for(int i=0;i<5;i++)signal(q[i],caido); }
  if(c<3)return 2; alarm(25); nice(5); struct lim l={90u<<20,90u<<20}; setrlimit(6,&l);
  FILE*f=fopen(v[1],"rb"); if(!f)falla(3); unsigned char m[4]; if(fread(m,1,4,f)!=4)falla(4); fseek(f,0,0);
  sal=calloc(W*H,2); if(!sal)falla(6);
  if(m[0]==0xff&&m[1]==0xd8){
    void*h=dlopen("libjpeg.so.62",2); if(!h)falla(7);
    #define J(n) __typeof__(&n) p_##n=dlsym(h,#n); if(!p_##n)falla(8)
    J(jpeg_std_error);J(jpeg_CreateDecompress);J(jpeg_stdio_src);J(jpeg_save_markers);J(jpeg_read_header);J(jpeg_start_decompress);J(jpeg_read_scanlines);
    static struct jpeg_decompress_struct z; static struct jpeg_error_mgr e; z.err=p_jpeg_std_error(&e); e.error_exit=err; e.output_message=calla; e.emit_message=calla2;
    p_jpeg_CreateDecompress(&z,62,sizeof z); p_jpeg_stdio_src(&z,(void*)f); p_jpeg_save_markers(&z,JPEG_APP0+1,0xffff); p_jpeg_read_header(&z,1);
    for(jpeg_saved_marker_ptr k=z.marker_list;k;k=k->next)if(k->marker==JPEG_APP0+1){int q=orienta(k->data,(int)k->data_length);if(q>1)giro=q;}
    int gw=giro>4?z.image_height:z.image_width, gh=giro>4?z.image_width:z.image_height; z.scale_num=1; z.scale_denom=1; while(z.scale_denom<8&&gw/(int)(z.scale_denom*2)>=1100&&gh/(int)(z.scale_denom*2)>=620)z.scale_denom*=2;
    while(z.scale_denom<8&&(unsigned long long)z.image_width*z.image_height/(z.scale_denom*z.scale_denom)>6000000)z.scale_denom*=2;
    if(z.jpeg_color_space==JCS_CMYK||z.jpeg_color_space==JCS_YCCK)falla(9); z.out_color_space=JCS_RGB; z.dct_method=JDCT_IFAST;
    p_jpeg_start_decompress(&z); int w=z.output_width,hh=z.output_height; unsigned char*p=malloc((size_t)w*hh*3); if(!p)falla(6);
    while(z.output_scanline<z.output_height){JSAMPROW r=p+(size_t)z.output_scanline*w*3; if(p_jpeg_read_scanlines(&z,&r,1)<1)break;}
    ajusta(p,w,hh,3);
  } else {
    fseek(f,0,2); extern long ftell(FILE*); long n=ftell(f); fseek(f,0,0); if(n<=0||n>30<<20)falla(10); unsigned char*b=malloc(n); if(!b||fread(b,1,n,f)!=(size_t)n)falla(6);
    int w,h,q; if(!stbi_info_from_memory(b,(int)n,&w,&h,&q)||(long long)w*h>9000000)falla(11); unsigned char*p=stbi_load_from_memory(b,(int)n,&w,&h,&q,3); if(!p)falla(12); ajusta(p,w,h,3); }
  char t[300]; snprintf(t,300,"%s.n",v[2]); FILE*g=fopen(t,"wb"); if(!g||fwrite(sal,2,W*H,g)!=W*H)falla(13); fclose(g); if(rename(t,v[2]))falla(14); printf("foto: bien %dx%d giro %d\n",ow,oh,giro); return 0; }
