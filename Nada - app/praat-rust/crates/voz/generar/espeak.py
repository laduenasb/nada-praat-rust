# SPDX-License-Identifier: GPL-3.0-or-later
"""Escribe ../src/espeak_ng/*.rs a partir de Laboratorio/praat-fuente/external/espeak. Uso: python generar/espeak.py
Las macros son las de Praat 7.0.04 para Windows (espeak__config.h): sin audio propio, sin hilos, sin MBROLA ni SpeechPlayer, con Klatt."""
import pathlib, re, sys
from c_a_rust import *
sys.setrecursionlimit(20000); sys.stdout.reconfigure(encoding='utf8')
aqui = pathlib.Path(__file__).resolve().parent
espeak = aqui.parents[4] / 'Laboratorio/praat-fuente/external/espeak'
sale = aqui.parent / 'src/espeak_ng'
ARCHIVOS = 'case categories common compiledict dictionary encoding error espeak_api intonation klatt langopts mnemonics numbers phoneme phonemelist proplist readclause setlengths soundicon speech ssml synthdata synthesize tr_languages translate translateword voices wavegen'.split()
# A mano en apoyo.rs: usan los textos de 32 bits de Praat.
# espeak_CompileDictionary: Praat no compila diccionarios; de compiledict.cpp sólo hacen falta las dos funciones de traza.
SALTA = {'GetVoices', 'espeak_ng_PrintStatusCodeMessage', 'espeak_CompileDictionary'}
SOLO = {'compiledict.cpp': {'DecodeRule', 'print_dictionary_flags'}}
PREVIO = '''
#define __declspec(x)
#define __attribute__(x)
#define __cdecl
#define M_PI 3.14159265358979323846
#define trace(...)
#define EINVAL 22
#define ENOMEM 12
#define ENOENT 2
#define EISDIR 21
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2
#define INT32_MAX 2147483647
#define INT_MAX 2147483647
#define S_ISDIR(m) (((m) & 0xF000) == 0x4000)
#define stderr ((FILE *) NULL)
#define stdout ((FILE *) NULL)
#define assert(x) Melder_assert (x)
typedef signed char int8_t; typedef unsigned char uint8_t; typedef short int16_t; typedef unsigned short uint16_t;
typedef int int32_t; typedef unsigned int uint32_t; typedef long long int64_t; typedef unsigned long long uint64_t;
typedef unsigned long long size_t; typedef long long intptr_t; typedef long long ptrdiff_t; typedef unsigned short wchar_t; typedef unsigned short wint_t;
typedef long long time_t; typedef struct FILE_ { int nada; } FILE;
struct stat { int st_mode; int st_size; };
typedef struct structFileInMemory { const unsigned char *datos; long long tamano, posicion; int eof; } *FileInMemory;
typedef struct structFileInMemorySet { long long size; } *FileInMemorySet;
FileInMemorySet theEspeakPraatFileInMemorySet (void);
FileInMemory FileInMemorySet_fopen (FileInMemorySet me, const char *name, const char *mode);
int FileInMemorySet_stat (FileInMemorySet me, const char *name, struct stat *buf);
void FileInMemory_fclose (FileInMemory me); int FileInMemory_fgetc (FileInMemory me); int FileInMemory_fseek (FileInMemory me, long long offset, int origin);
size_t FileInMemory_fread (void *ptr, size_t size, size_t count, FileInMemory me); char *FileInMemory_fgets (char *str, int num, FileInMemory me);
extern int errno; void Melder_assert (bool b); void Melder_crash_marcador (int tipo);
void *malloc (size_t n); void *calloc (size_t n, size_t m); void *realloc (void *p, size_t n); void free (void *p);
void *memset (void *p, int c, size_t n); void *memcpy (void *a, const void *b, size_t n); void *memmove (void *a, const void *b, size_t n); int memcmp (const void *a, const void *b, size_t n);
char *strcpy (char *a, const char *b); char *strncpy (char *a, const char *b, size_t n); char *strcat (char *a, const char *b); size_t strlen (const char *a); char *strdup (const char *a);
int strcmp (const char *a, const char *b); int strncmp (const char *a, const char *b, size_t n); char *strchr (const char *a, int c); char *strrchr (const char *a, int c); char *strstr (const char *a, const char *b);
char *strtok (char *a, const char *b); int strcasecmp (const char *a, const char *b); int strncasecmp (const char *a, const char *b, size_t n);
size_t wcslen (const wchar_t *a); wchar_t *wcsncpy (wchar_t *a, const wchar_t *b, size_t n); wchar_t *wcschr (const wchar_t *a, wchar_t c);
int atoi (const char *a); double atof (const char *a); long strtol (const char *a, char **b, int base); int abs (int a);
int isspace (int c); int isdigit (int c); int isalpha (int c); int isalnum (int c); int isxdigit (int c); int isupper (int c); int islower (int c); int tolower (int c); int toupper (int c); int ispunct (int c);
int sprintf (char *b, const char *f, ...); int snprintf (char *b, size_t n, const char *f, ...); int sscanf (const char *b, const char *f, ...); int fprintf (FILE *b, const char *f, ...); int fputs (const char *a, FILE *f); int fputc (int a, FILE *f); int fflush (FILE *f);
void strerror_s (char *b, size_t n, int e); time_t time (time_t *t); FILE *fopen (const char *a, const char *b); int fclose (FILE *f); char *fgets (char *b, int n, FILE *f); size_t fwrite (const void *p, size_t a, size_t b, FILE *f);
void qsort (void *b, size_t n, size_t t, int (*c) (const void *a, const void *b));
int iswalpha_portable (wint_t c); int iswdigit_portable (wint_t c); int iswspace_portable (wint_t c); int iswalnum_portable (wint_t c); int iswupper_portable (wint_t c); int iswlower_portable (wint_t c); int iswpunct_portable (wint_t c);
char *tmpnam (char *b); int remove (const char *n); double wcstod (const wchar_t *a, wchar_t **b); int wcsncmp (const wchar_t *a, const wchar_t *b, size_t n); int printf (const char *f, ...);
double sin (double x); double cos (double x); double exp (double x); double pow (double x, double y); double log (double x); double sqrt (double x); double floor (double x);
'''
m = Mundo(espeak, PREVIO, SALTA)
m.huella = '--huella' in sys.argv   # cada función apunta que ha pasado por ella (para pruebas/huella.py); al acabar, repetir sin él
for a in ARCHIVOS:
    cpp = a + '.cpp'; pp = Prepro(m, cpp)
    pp.mac.update({'_WIN32': (None, lexa('1', 'sistema.h'), 'sistema.h')})
    try:
        ts = pp.archivo('sistema.h') + pp.archivo(cpp)
        # Melder_crash con texto U"...": sólo queda el número.
        i = 0
        while i < len(ts):
            if ts[i].t == 'Melder_crash':
                j = i
                while ts[j].t != ';': j += 1
                ts[i:j] = lexa('Melder_crash_marcador (' + ts[j-2].t + ')', ts[i].f, ts[i].l)
            if ts[i].t == 'extern' and ts[i+1].k == 'str': del ts[i:i+2]
            i += 1
        Parser(m, ts, cpp).unidad()
    except Fallo as e:
        if cpp not in SOLO: print('ANÁLISIS', a, e)
    if cpp in SOLO: m.defs[cpp] = {n: d for n, d in m.defs[cpp].items() if n in SOLO[cpp]}
SPDX = '// SPDX-License-Identifier: GPL-3.0-or-later\n'
def cabeza(a):
    s = (espeak / a).read_text(encoding='utf8'); r = re.findall(r'Copyright[^\n]*|^ \* (?:email|Author)[^\n]*', s[:1500], re.M)
    return SPDX + f'//! external/espeak/{a} de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.\n' + ''.join('//! ' + x.strip(' */') + '\n' for x in r)
publicos = {rn(k[0]) for k in m.consts if k[1] == 'h'} | {rn(k) for k in m.globales if isinstance(k, str)}
def constantes(q): return [f'{"pub " if q == "h" else ""}const {rn(k[0])}: {ty(m.consts[k][0])} = {Emisor(m, q, set()).num(m.consts[k][0], m.consts[k][1], m.consts[k][2])};' for k in m.constorden if k[1] == q and k[0][0] != '=']
fallos = 0
def escribe(n, s): (sale / n).write_text(s, encoding='utf8', newline='\n')
USA = 'use super::apoyo::*;\nuse super::tipos::*;\n'
def funciones(e, f):
    global fallos; r = []
    for n, (q, c, est, l) in m.defs.get(f, {}).items():
        try: r.append(e.funcion(n, q, c, est, l, f))
        except Fallo as x: fallos += 1; print('FALLO', x)
    return r
def datos(e, f):
    global fallos
    try: return e.datos(f)
    except Fallo as x: fallos += 1; print('FALLO datos', f, x); return []
usados = {}
for a in ARCHIVOS:
    cpp = a + '.cpp'
    e = Emisor(m, cpp, publicos | {rn(k[0]) for k in m.consts if k[1] == cpp} | {rn(k[0]) for k in m.globales if isinstance(k, tuple) and k[1] == cpp}); e.usadas, e.llamadas = set(), set()
    d = datos(e, cpp); f = funciones(e, cpp)
    escribe(a + '.rs', cabeza(cpp) + USA + ''.join(f'#[allow(unused_imports)] use super::{b}::*;\n' for b in ARCHIVOS if b != a) + '\n' + '\n'.join(constantes(cpp)) + '\n' + '\n'.join(d) + '\n\n' + '\n'.join(f))
    usados[a] = e.llamadas
e = Emisor(m, 'h', publicos); e.usadas, e.llamadas = set(), set()
t = [SPDX + '//! Tipos, constantes y tablas de las cabeceras de external/espeak de Praat 7.0.04, con generar/espeak.py. No editar a mano.\nuse super::apoyo::*;\n']
for r in m.regs:
    if r.n and r.c is not None: t.append(f'#[repr(C)]\n#[derive(Clone, Copy)]\npub {"union" if r.u else "struct"} {rn(r.n)} {{ ' + ', '.join(f'pub {rn(n)}: {ty(q)}' for n, q in r.c) + ' }')
hechos = {r.n for r in m.regs}
for n, q in m.tags.items():
    if q[0] == 's' and q[1].c is None: t.append(f'#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {q[1].n} {{ pub nada: i32 }}')
t += constantes('h')
for f in sorted(set(m.datos) | set(m.defs)):
    if not f.endswith('.cpp'): t += [f'// {f}'] + datos(e, f) + funciones(e, f)
escribe('tipos.rs', '\n'.join(t) + '\n')
escribe('mod.rs', SPDX + '''//! eSpeak NG tal como lo lleva Praat 7.0.04 (Jonathan Duddington, Reece H. Dunn, Valdis Vitolins y otros), un módulo por archivo de C.
//! Lo escribe generar/espeak.py: mismas funciones, mismas operaciones y mismo estado global que en C, por eso `static mut` y punteros.
//! Sólo se entra por crate::sintesis, que pasa de uno en uno (con un cerrojo).
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, static_mut_refs, unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels, unused_unsafe, dead_code, unreachable_code, unused_imports, arithmetic_overflow, overflowing_literals, unpredictable_function_pointer_comparisons, unreachable_patterns, clippy::all)]
pub mod apoyo;
pub mod tipos;
''' + ''.join(f'pub mod {a};\n' for a in ARCHIVOS))
SALTA.discard('espeak_CompileDictionary')
defin = {n for f in m.defs.values() for n in f} | SALTA
prev = set(re.findall(r'(\w+) \(', PREVIO))
for a, u in usados.items():
    q = {x for x in u if x not in defin and x not in prev}
    if q: print('sin cuerpo:', a, sorted(q))
if m.faltan: print('sin declarar:', m.faltan)
print('de sistema:', sorted({x for u in usados.values() for x in u} & prev - defin))
if '--lista' in sys.argv: print(*(f'{f}:{n}\t{d[3]}' for f, v in m.defs.items() for n, d in v.items()), sep='\n')
print(sum(len(f) for f in m.defs.values()), 'funciones;', fallos, 'fallos')
