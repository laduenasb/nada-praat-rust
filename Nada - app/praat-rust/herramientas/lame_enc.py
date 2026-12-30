import re,sys,os
S=os.path.dirname(os.path.abspath(__file__)); L='../../../Laboratorio/praat-fuente/external/lame/'
n,mods=sys.argv[1],sys.argv[2:]
t=open('audio/src/lame/tipos.rs',encoding='utf8').read()
t=re.sub(r'/\*.*?\*/','',t,flags=re.S)
t=re.sub(r'^impl .*?^}\n','',t,flags=re.S|re.M); t=re.sub(r'\n\s*\n+','\n',t)
tb='\n'.join(re.findall(r'^pub (?:static|const) [^=]+',open('audio/src/lame/tables.rs',encoding='utf8').read(),re.M))
fi='\n'.join(x+'.rs: '+' '.join(g.split()) for x in ('fft','newmdct','takehiro','reservoir','quantize_pvt','util','quantize','vbrquantize','bitstream','encoder','psymodel','VbrTag') if x not in mods for g in re.findall(r'^pub (?:fn|static|const)[^{=;]+(?:;[^{=;]+)*',open(f'audio/src/lame/{x}.rs',encoding='utf8').read(),re.M))
p=open(S+'/comun-f.md',encoding='utf8').read()+f'''
TU PARTE: crate audio, biblioteca LAME (LGPL: conserva la cabecera de licencia y autores de cada archivo). Traduce ENTEROS: {', '.join(m+'.c' for m in mods)} -> src/lame/<mismo nombre>.rs. Otras sesiones traducen a la vez los demás .c: no toques sus archivos. src/lame/mod.rs ya declara tus módulos; no lo edites. Si compilar da errores en archivos que no son tuyos, ignóralos; filtra por los tuyos.
Convenios comunes para que las piezas encajen (obligatorios):
- Mismos nombres de función y mismo orden de parámetros que en C, `pub fn`. `use super::tipos::*; use super::tables;`. Funciones de otros .c: `super::<archivo>::<función>`; si ese módulo aún no existe, escribe la llamada igual y dilo al final: el error de «no existe» en ese caso es correcto.
- lame_internal_flags *: `gfc: &mut lame_internal_flags`, o `&lame_internal_flags` si tanto en C como en lo que llama es const. gr_info *: `&mut gr_info` (o `&` si const) SEPARADO de gfc: quien lo saca de gfc.l3_side.tt lo toma con std::mem::replace o clone y lo devuelve después. Punteros a tablas: rebanadas `&[T]`/`&mut [T]`; si C usa índices negativos, pasa la base y un índice. Parámetros de salida: `&mut T`.
- Sin unsafe. FLOAT=f32, FLOAT8=f64, sample_t=f32: respeta en qué precisión opera cada expresión de C (float*float es f32, con literal sin f es f64), el orden de las operaciones y no uses mul_add. sin/cos/pow/log10/exp en f64 como en C, por las mismas funciones que use el resto del crate si ya hay (praat_melder o numeros), si no las de std, y dilo.
- Praat compila sin HAVE_NASM, sin HAVE_MPGLIB, sin análisis (plotting) y sin DECODE_ON_THE_FLY; lame__config.h SÍ define TAKEHIRO_IEEE754_HACK (usa quantize_pvt::adj43asm, takehiro::MAGIC_FLOAT y MAGIC_INT) y USE_FAST_LOG (las funciones FAST_LOG* de tipos.rs ya lo hacen): traduce esas ramas, no las otras. NDEBUG no está definido: los assert van como debug_assert!. No añadas las ramas excluidas, dilo.

// ===== tipos.rs (ya escrito; solo definiciones)
```rust
{t}
```
// ===== firmas que otros módulos ya usan: si traduces una de estas, que sea exactamente así
psymodel::L3psycho_anal_vbr(gfc: &mut lame_internal_flags, buffer: [&[sample_t]; 2], gr_out: i32, masking_ratio: &mut [[III_psy_ratio; 2]; 2], masking_MS_ratio: &mut [[III_psy_ratio; 2]; 2], percep_entropy: &mut [FLOAT; 2], percep_MS_entropy: &mut [FLOAT; 2], energy: &mut [FLOAT; 4], blocktype_d: &mut [i32; 2]) -> i32
quantize::{{CBR,ABR,VBR_old,VBR_new}}_iteration_loop(gfc: &mut lame_internal_flags, pe: &[[FLOAT; 2]; 2], ms_ener_ratio: &[FLOAT; 2], ratio: &[[III_psy_ratio; 2]; 2]) -> Result<(), lame_errorcodes_t>
quantize::init_xrpow_core_init(gfc: &mut lame_internal_flags); vbrquantize::VBR_encode_frame devuelve i32 como en C y toma xr34orig: &[[[FLOAT; 576]; 2]; 2], l3_xmin: &[[[FLOAT; SFBMAX]; 2]; 2], max_bits: &[[i32; 2]; 2]
VbrTag::UpdateMusicCRC(crc: &mut u16, buffer: &[u8], size: i32); VbrTag::AddVbrFrame(gfc: &mut lame_internal_flags)
encoder::lame_encode_mp3_frame(gfc, inbuf_l: &[sample_t], inbuf_r: &[sample_t], mp3buf: &mut [u8], mp3buf_size: i32) -> Result<i32, lame_errorcodes_t>
// ===== tables.rs (solo nombres)
{tb}
'''
p+='\n// ===== firmas ya escritas en otros módulos (úsalas exactamente así)\n'+fi+'\n'
hs={'machine.h'}
for m in mods: p+=f'\n// ===== {m}.c\n```c\n'+open(L+m+'.c',encoding='latin1').read()+'\n```\n'; hs|={h for h in [m+'.h'] if os.path.exists(L+h)}
for h in sorted(hs): p+=f'\n// ===== {h}\n```c\n'+open(L+h,encoding='latin1').read()+'\n```\n'
open(S+f'/r{n}.md','w',encoding='utf8').write(p); print(n,mods,len(p))
