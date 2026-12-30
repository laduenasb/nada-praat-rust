// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo que espeak toma de fuera: biblioteca de C (Windows, configuración regional "C"), kar/wctype_portable.cpp y dwsys/FileInMemory.cpp
//! de Praat 7.0.04 (Copyright 2012-2026 David Weenink, Paul Boersma) sobre los datos de crate::archivos.
//! Aquí van también a mano GetVoices (voices.cpp:1203) y espeak_ng_PrintStatusCodeMessage (error.cpp), que usan textos de 32 bits de Praat.
use super::tipos::*;
use crate::archivos::FICHEROS;
pub use core::{mem::size_of, ptr::null_mut};
pub use praat_numeros::cmath::{cos, exp, pow, sin};
pub const fn zeroed<T>() -> T { unsafe { core::mem::zeroed() } }
use praat_numeros::kar::*;
use std::alloc::{alloc_zeroed, dealloc, Layout};

pub enum V { I(i64), D(f64), P(*mut u8, usize) }
pub fn arg_<T>(p: *mut T) -> V { V::P(p as *mut u8, size_of::<T>()) }
macro_rules! c { ($s:literal) => { concat!($s, "\0").as_ptr() as *mut i8 } }
pub(crate) use c;
#[inline(always)]
pub const fn a0<T, const N: usize>(p: *mut [T; N]) -> *mut T { p as *mut T }
#[inline(always)]
pub unsafe fn dif<T>(a: *mut T, b: *mut T) -> i64 { (a as isize - b as isize) as i64 / size_of::<T>() as i64 }
/// cvttsd2si: fuera de alcance, el entero más negativo.
#[inline(always)]
pub fn d2i32(x: f64) -> i32 { if x > -2147483649.0 && x < 2147483648.0 { x as i32 } else { i32::MIN } }
#[inline(always)]
pub fn d2i64(x: f64) -> i64 { if x >= -9223372036854775808.0 && x < 9223372036854775808.0 { x as i64 } else { i64::MIN } }
pub trait Paso: Copy { unsafe fn mueve(self, n: i32) -> Self; }
macro_rules! paso { ($($t:ty)*) => { $(impl Paso for $t { #[inline(always)] unsafe fn mueve(self, n: i32) -> Self { self.wrapping_add(n as $t) } })* } }
paso! { i8 u8 i16 u16 i32 u32 i64 u64 }
impl<T> Paso for *mut T { #[inline(always)] unsafe fn mueve(self, n: i32) -> Self { self.wrapping_offset(n as isize) } }
#[inline(always)]
pub unsafe fn pre<T: Paso>(p: *mut T, n: i32) -> T { *p = (*p).mueve(n); *p }
#[inline(always)]
pub unsafe fn post<T: Paso>(p: *mut T, n: i32) -> T { let v = *p; *p = v.mueve(n); v }

/// Error de Praat (Melder_throw) lanzado desde dentro; lo recoge crate::sintesis.
pub struct Lanzado(pub String);
pub fn Melder_throw(s: String) -> ! { std::panic::resume_unwind(Box::new(Lanzado(s))) }
pub unsafe fn Melder_assert(b: bool) { assert!(b) }
pub unsafe fn Melder_crash_marcador(tipo: i32) { Melder_throw(format!("Crashing bug: Praat will crash. Please notify the authors (paul.boersma@uva.nl) with all of the following information (and please mention in your email precisely what you were doing when this crash occurred):\n\n(WavegenFill2:) Uninterpretable marker type {tipo}")) }
const ENOENT: i32 = 2;
pub static mut errno: i32 = 0;
/// Lo que devuelve time (NULL): la semilla del ruido de espeak. None, el reloj de verdad.
pub static mut RELOJ: Option<i64> = None;
pub unsafe fn time(t: *mut i64) -> i64 {
    let s = RELOJ.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64));
    if !t.is_null() { *t = s }
    s
}

// Memoria, con el tamaño delante.
pub unsafe fn malloc(n: u64) -> *mut u8 {
    let p = alloc_zeroed(Layout::from_size_align_unchecked(n as usize + 16, 16));
    if p.is_null() { return p }
    *(p as *mut u64) = n; p.add(16)
}
pub unsafe fn calloc(n: u64, m: u64) -> *mut u8 { malloc(n * m) }
pub unsafe fn free(p: *mut u8) { if !p.is_null() { let q = p.sub(16); dealloc(q, Layout::from_size_align_unchecked(*(q as *mut u64) as usize + 16, 16)) } }
pub unsafe fn realloc(p: *mut u8, n: u64) -> *mut u8 {
    let q = malloc(n);
    if !p.is_null() && !q.is_null() { p.copy_to_nonoverlapping(q, (*(p.sub(16) as *mut u64)).min(n) as usize); free(p) }
    q
}
pub unsafe fn memset(p: *mut u8, v: i32, n: u64) -> *mut u8 { p.write_bytes(v as u8, n as usize); p }
pub unsafe fn memcpy(a: *mut u8, b: *mut u8, n: u64) -> *mut u8 { a.copy_from(b, n as usize); a }
pub unsafe fn memmove(a: *mut u8, b: *mut u8, n: u64) -> *mut u8 { a.copy_from(b, n as usize); a }
pub unsafe fn memcmp(a: *mut u8, b: *mut u8, n: u64) -> i32 {
    for i in 0..n as usize { let (x, y) = (*a.add(i), *b.add(i)); if x != y { return if x < y { -1 } else { 1 } } }
    0
}
// Cadenas.
pub unsafe fn strlen(a: *mut i8) -> u64 { let mut n = 0; while *a.add(n) != 0 { n += 1 } n as u64 }
pub unsafe fn bytes<'a>(a: *mut i8) -> &'a [u8] { std::slice::from_raw_parts(a as *const u8, strlen(a) as usize) }
pub unsafe fn texto(a: *mut i8) -> String { String::from_utf8_lossy(bytes(a)).into_owned() }
pub unsafe fn strcpy(a: *mut i8, b: *mut i8) -> *mut i8 { a.copy_from(b, strlen(b) as usize + 1); a }
pub unsafe fn strncpy(a: *mut i8, b: *mut i8, n: u64) -> *mut i8 {
    let mut fin = false;
    for i in 0..n as usize { let c = if fin { 0 } else { *b.add(i) }; fin |= c == 0; *a.add(i) = c }
    a
}
pub unsafe fn strcat(a: *mut i8, b: *mut i8) -> *mut i8 { strcpy(a.add(strlen(a) as usize), b); a }
pub unsafe fn strdup(a: *mut i8) -> *mut i8 { strcpy(malloc(strlen(a) + 1) as *mut i8, a) }
unsafe fn compara(a: *mut i8, b: *mut i8, n: u64, f: fn(u8) -> u8) -> i32 {
    for i in 0..n as usize {
        let (x, y) = (f(*a.add(i) as u8), f(*b.add(i) as u8));
        if x != y { return if x < y { -1 } else { 1 } }
        if x == 0 { break }
    }
    0
}
pub unsafe fn strcmp(a: *mut i8, b: *mut i8) -> i32 { compara(a, b, u64::MAX, |c| c) }
pub unsafe fn strncmp(a: *mut i8, b: *mut i8, n: u64) -> i32 { compara(a, b, n, |c| c) }
pub unsafe fn strcasecmp(a: *mut i8, b: *mut i8) -> i32 { compara(a, b, u64::MAX, |c| c.to_ascii_lowercase()) }
pub unsafe fn strncasecmp(a: *mut i8, b: *mut i8, n: u64) -> i32 { compara(a, b, n, |c| c.to_ascii_lowercase()) }
pub unsafe fn strchr(a: *mut i8, c: i32) -> *mut i8 { let mut p = a; loop { if *p == c as i8 { return p } if *p == 0 { return null_mut() } p = p.add(1) } }
pub unsafe fn strrchr(a: *mut i8, c: i32) -> *mut i8 { let mut p = a.add(strlen(a) as usize); loop { if *p == c as i8 { return p } if p == a { return null_mut() } p = p.sub(1) } }
pub unsafe fn strstr(a: *mut i8, b: *mut i8) -> *mut i8 {
    let (n, mut p) = (strlen(b), a);
    loop { if strncmp(p, b, n) == 0 { return p } if *p == 0 { return null_mut() } p = p.add(1) }
}
pub unsafe fn strtok(a: *mut i8, b: *mut i8) -> *mut i8 {
    static mut SIGUE: *mut i8 = null_mut();
    let sep = bytes(b); let mut p = if a.is_null() { SIGUE } else { a };
    if p.is_null() { return p }
    while *p != 0 && sep.contains(&(*p as u8)) { p = p.add(1) }
    if *p == 0 { SIGUE = p; return null_mut() }
    let q = p;
    while *p != 0 && !sep.contains(&(*p as u8)) { p = p.add(1) }
    if *p != 0 { *p = 0; p = p.add(1) }
    SIGUE = p; q
}
pub unsafe fn wcslen(a: *mut u16) -> u64 { let mut n = 0; while *a.add(n) != 0 { n += 1 } n as u64 }
pub unsafe fn wcsncpy(a: *mut u16, b: *mut u16, n: u64) -> *mut u16 {
    let mut fin = false;
    for i in 0..n as usize { let c = if fin { 0 } else { *b.add(i) }; fin |= c == 0; *a.add(i) = c }
    a
}
pub unsafe fn wcschr(a: *mut u16, c: u16) -> *mut u16 { let mut p = a; loop { if *p == c { return p } if *p == 0 { return null_mut() } p = p.add(1) } }
pub unsafe fn wcsncmp(a: *mut u16, b: *mut u16, n: u64) -> i32 {
    for i in 0..n as usize { let (x, y) = (*a.add(i), *b.add(i)); if x != y { return if x < y { -1 } else { 1 } } if x == 0 { break } }
    0
}
// Caracteres.
pub unsafe fn isspace(c: i32) -> i32 { (c == 32 || (9..=13).contains(&c)) as i32 }
pub unsafe fn isdigit(c: i32) -> i32 { (48..58).contains(&c) as i32 }
pub unsafe fn isupper(c: i32) -> i32 { (65..91).contains(&c) as i32 }
pub unsafe fn islower(c: i32) -> i32 { (97..123).contains(&c) as i32 }
pub unsafe fn isalpha(c: i32) -> i32 { isupper(c) | islower(c) }
pub unsafe fn isalnum(c: i32) -> i32 { isalpha(c) | isdigit(c) }
pub unsafe fn isxdigit(c: i32) -> i32 { (isdigit(c) != 0 || (65..71).contains(&c) || (97..103).contains(&c)) as i32 }
pub unsafe fn ispunct(c: i32) -> i32 { ((33..127).contains(&c) && isalnum(c) == 0) as i32 }
pub unsafe fn tolower(c: i32) -> i32 { if isupper(c) != 0 { c + 32 } else { c } }
pub unsafe fn toupper(c: i32) -> i32 { if islower(c) != 0 { c - 32 } else { c } }
pub unsafe fn abs(a: i32) -> i32 { a.wrapping_abs() }
pub unsafe fn iswalpha_portable(c: u16) -> i32 { Melder_isLetter(c as u32) as i32 }
pub unsafe fn iswalnum_portable(c: u16) -> i32 { Melder_isAlphanumeric(c as u32) as i32 }
pub unsafe fn iswpunct_portable(c: u16) -> i32 { Melder_isPunctuationOrSymbol(c as u32) as i32 }
pub unsafe fn iswdigit_portable(c: u16) -> i32 { Melder_isDecimalNumber(c as u32) as i32 }
pub unsafe fn iswspace_portable(c: u16) -> i32 { Melder_isHorizontalOrVerticalSpace(c as u32) as i32 }
pub unsafe fn iswlower_portable(c: u16) -> i32 { Melder_isLowerCaseLetter(c as u32) as i32 }
pub unsafe fn iswupper_portable(c: u16) -> i32 { Melder_isUpperCaseLetter(c as u32) as i32 }
// Números.
fn cifra(c: u8, base: i64) -> Option<i64> { (c as char).to_digit(36).map(|d| d as i64).filter(|&d| d < base) }
/// Entero al principio de s: (valor sin acotar a 32 bits, bytes leídos). 0 bytes si no hay.
fn entero(s: &[u8], base: i32, ancho: usize) -> (i64, usize) {
    let mut i = 0; let at = |i: usize| if i < ancho { s.get(i).copied().unwrap_or(0) } else { 0 };
    let neg = at(i) == b'-'; if neg || at(i) == b'+' { i += 1 }
    let mut base = base as i64;
    if (base == 0 || base == 16) && at(i) == b'0' && at(i + 1) | 32 == b'x' && cifra(at(i + 2), 16).is_some() { i += 2; base = 16 } else if base == 0 { base = if at(i) == b'0' { 8 } else { 10 } }
    let (ini, mut v) = (i, 0i64);
    while let Some(d) = cifra(at(i), base) { v = v.saturating_mul(base).saturating_add(d); i += 1 }
    if i == ini { (0, 0) } else { (if neg { -v } else { v }, i) }
}
pub unsafe fn strtol(a: *mut i8, b: *mut *mut i8, base: i32) -> i32 {
    let mut p = a; while isspace(*p as i32) != 0 { p = p.add(1) }
    let (v, n) = entero(bytes(p), base, usize::MAX);
    if !b.is_null() { *b = if n == 0 { a } else { p.add(n) } }
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}
pub unsafe fn atoi(a: *mut i8) -> i32 { strtol(a, null_mut(), 10) }
/// Longitud del mayor número decimal con el que empieza s.
fn real(s: &[u8]) -> usize {
    let mut i = 0; if matches!(s.first(), Some(b'+' | b'-')) { i += 1 }
    let dig = |mut i: usize| { let j = i; while s.get(i).is_some_and(u8::is_ascii_digit) { i += 1 } (i, i - j) };
    let (j, a) = dig(i); i = j; let mut b = 0;
    if s.get(i) == Some(&b'.') { let (j, n) = dig(i + 1); b = n; if a + b > 0 { i = j } }
    if a + b == 0 { return 0 }
    if matches!(s.get(i), Some(b'e' | b'E')) { let k = i + 1 + matches!(s.get(i + 1), Some(b'+' | b'-')) as usize; let (j, n) = dig(k); if n > 0 { i = j } }
    i
}
pub unsafe fn atof(a: *mut i8) -> f64 { let mut p = a; while isspace(*p as i32) != 0 { p = p.add(1) } let s = bytes(p); std::str::from_utf8(&s[..real(s)]).unwrap().parse().unwrap_or(0.0) }
pub unsafe fn wcstod(a: *mut u16, b: *mut *mut u16) -> f64 {
    let mut p = a; while *p < 128 && isspace(*p as i32) != 0 { p = p.add(1) }
    let s: Vec<u8> = (0..wcslen(p) as usize).map(|i| *p.add(i)).take_while(|&c| c < 128).map(|c| c as u8).collect();
    let n = real(&s); if !b.is_null() { *b = if n == 0 { a } else { p.add(n) } }
    std::str::from_utf8(&s[..n]).unwrap().parse().unwrap_or(0.0)
}
// Formatos: los que usa espeak (%d %ld %x %c %s con ancho y precisión).
unsafe fn formato(f: *mut i8, a: &[V]) -> Vec<u8> {
    let (f, mut r, mut i, mut k) = (bytes(f), vec![], 0, 0);
    while i < f.len() {
        if f[i] != b'%' { r.push(f[i]); i += 1; continue }
        i += 1; if f[i] == b'%' { r.push(b'%'); i += 1; continue }
        let (mut izq, mut ceros) = (false, false);
        loop { match f[i] { b'-' => izq = true, b'0' => ceros = true, _ => break } i += 1 }
        let mut num = |i: &mut usize| { let mut n = 0; while f[*i].is_ascii_digit() { n = n * 10 + (f[*i] - 48) as usize; *i += 1 } n };
        let ancho = num(&mut i); let prec = if f[i] == b'.' { i += 1; Some(num(&mut i)) } else { None };
        while f[i] == b'l' || f[i] == b'h' { i += 1 }
        let s: Vec<u8> = match (f[i], &a[k]) {
            (b'd' | b'i', V::I(v)) => (*v as i32).to_string().into(), (b'u', V::I(v)) => (*v as u32).to_string().into(),
            (b'x', V::I(v)) => format!("{:x}", *v as u32).into(), (b'X', V::I(v)) => format!("{:X}", *v as u32).into(), (b'c', V::I(v)) => vec![*v as u8],
            (b's', V::P(p, _)) => { let s = if p.is_null() { b"(null)" } else { bytes(*p as *mut i8) }; s[..prec.unwrap_or(s.len()).min(s.len())].into() }
            _ => panic!("espeak: formato %{}", f[i] as char),
        };
        k += 1; i += 1;
        let hueco = vec![if ceros && !izq { b'0' } else { b' ' }; ancho.saturating_sub(s.len())];
        if izq { r.extend(s); r.extend(hueco) } else { r.extend(hueco); r.extend(s) }
    }
    r
}
pub unsafe fn sprintf(b: *mut i8, f: *mut i8, a: &[V]) -> i32 { let r = formato(f, a); b.copy_from(r.as_ptr() as *const i8, r.len()); *b.add(r.len()) = 0; r.len() as i32 }
pub unsafe fn snprintf(b: *mut i8, n: u64, f: *mut i8, a: &[V]) -> i32 {
    let r = formato(f, a); if n > 0 { let m = r.len().min(n as usize - 1); b.copy_from(r.as_ptr() as *const i8, m); *b.add(m) = 0 } r.len() as i32
}
pub unsafe fn sscanf(b: *mut i8, f: *mut i8, a: &[V]) -> i32 {
    let (b, f) = (bytes(b), bytes(f)); let (mut j, mut i, mut k, mut n) = (0, 0, 0, 0);
    let blanco = |j: &mut usize| while b.get(*j).is_some_and(|&c| c == 32 || (9..=13).contains(&c)) { *j += 1 };
    while i < f.len() {
        if f[i] == 32 || (9..=13).contains(&f[i]) { blanco(&mut j); i += 1; continue }
        if f[i] != b'%' { if j >= b.len() { return if n == 0 { -1 } else { n } } if b[j] != f[i] { return n } i += 1; j += 1; continue }
        i += 1; let calla = f[i] == b'*'; if calla { i += 1 }
        let mut ancho = 0; while f[i].is_ascii_digit() { ancho = ancho * 10 + (f[i] - 48) as usize; i += 1 }
        while f[i] == b'l' || f[i] == b'h' { i += 1 }
        let q = f[i]; i += 1; if q != b'c' { blanco(&mut j) }
        if j >= b.len() { return if n == 0 { -1 } else { n } }
        let sitio = if calla { (null_mut(), 0) } else { let V::P(p, t) = a[k] else { panic!("espeak: sscanf") }; k += 1; (p, t) };
        match q {
            b'c' => { if !calla { *sitio.0 = b[j] } j += 1 }
            b's' => { let ini = j; while j < b.len() && !(b[j] == 32 || (9..=13).contains(&b[j])) && (ancho == 0 || j - ini < ancho) { j += 1 }
                if !calla { sitio.0.copy_from(b[ini..].as_ptr(), j - ini); *sitio.0.add(j - ini) = 0 } }
            b'd' | b'x' | b'i' | b'u' => { let (v, m) = entero(&b[j..], match q { b'x' => 16, b'i' => 0, _ => 10 }, if ancho == 0 { usize::MAX } else { ancho });
                if m == 0 { return n } j += m;
                if !calla { let v = v.clamp(i32::MIN as i64, u32::MAX as i64); match sitio.1 { 1 => *sitio.0 = v as u8, 2 => *(sitio.0 as *mut i16) = v as i16, _ => *(sitio.0 as *mut i32) = v as i32 } } }
            _ => panic!("espeak: sscanf %{}", q as char),
        }
        if !calla { n += 1 }
    }
    n
}
mod crt { extern "C" { pub fn qsort(b: *mut u8, n: usize, t: usize, c: unsafe extern "C" fn(*mut u8, *mut u8) -> i32); } }
/// El qsort del sistema, como Praat: no es estable y así los empates quedan en el mismo orden.
pub unsafe fn qsort(b: *mut u8, n: u64, t: u64, f: Option<unsafe fn(*mut u8, *mut u8) -> i32>) {
    static mut F: Option<unsafe fn(*mut u8, *mut u8) -> i32> = None;
    unsafe extern "C" fn paso(a: *mut u8, b: *mut u8) -> i32 { F.unwrap()(a, b) }
    F = f; crt::qsort(b, n as usize, t as usize, paso)
}
// Archivos de verdad: espeak sólo los pide para <audio src="...">. Aquí no se abre ninguno.
pub unsafe fn fopen(_: *mut i8, _: *mut i8) -> *mut FILE_ { errno = ENOENT; null_mut() }
pub unsafe fn fclose(_: *mut FILE_) -> i32 { 0 }
pub unsafe fn fgets(_: *mut i8, _: i32, _: *mut FILE_) -> *mut i8 { null_mut() }
pub unsafe fn fwrite(_: *mut u8, _: u64, _: u64, _: *mut FILE_) -> u64 { 0 }
pub unsafe fn fprintf(_: *mut FILE_, _: *mut i8, _: &[V]) -> i32 { 0 }
pub unsafe fn printf(_: *mut i8, _: &[V]) -> i32 { 0 }
pub unsafe fn fputs(_: *mut i8, _: *mut FILE_) -> i32 { 0 }
pub unsafe fn fputc(_: i32, _: *mut FILE_) -> i32 { 0 }
pub unsafe fn fflush(_: *mut FILE_) -> i32 { 0 }
pub unsafe fn remove(_: *mut i8) -> i32 { -1 }
pub unsafe fn tmpnam(_: *mut i8) -> *mut i8 { null_mut() }
pub unsafe fn strerror_s(b: *mut i8, n: u64, e: i32) {
    let s = match e { ENOENT => c!("No such file or directory"), ENOMEM => c!("Not enough space"), EISDIR => c!("Is a directory"), EINVAL => c!("Invalid argument"), 0 => c!("No error"), _ => c!("Unknown error") };
    snprintf(b, n, c!("%s"), &[arg_(s)]);
}
// dwsys/FileInMemory.cpp
pub unsafe fn theEspeakPraatFileInMemorySet() -> *mut structFileInMemorySet { static mut S: structFileInMemorySet = structFileInMemorySet { size: 0 }; S.size = FICHEROS.len() as i64; &raw mut S }
unsafe fn abre(i: usize) -> *mut structFileInMemory {
    let p = malloc(size_of::<structFileInMemory>() as u64) as *mut structFileInMemory; let d = FICHEROS[i].datos;
    *p = structFileInMemory { datos: d.as_ptr() as *mut u8, tamano: d.len() as i64, posicion: 0, eof: 0 }; p
}
unsafe fn busca(n: *mut i8) -> Option<usize> { let n = std::str::from_utf8(bytes(n)).ok()?; FICHEROS.binary_search_by(|f| f.ruta.cmp(n)).ok() }
pub unsafe fn FileInMemorySet_fopen(_: *mut structFileInMemorySet, n: *mut i8, _: *mut i8) -> *mut structFileInMemory { match busca(n) { Some(i) => abre(i), None => { errno = ENOENT; null_mut() } } }
pub unsafe fn FileInMemorySet_stat(_: *mut structFileInMemorySet, n: *mut i8, b: *mut stat) -> i32 {
    if let Some(i) = busca(n) { (*b).st_mode = 0x8000; (*b).st_size = FICHEROS[i].datos.len() as i32; return 0 }
    let s = format!("/{}/", texto(n)); if FICHEROS.iter().any(|f| f.ruta.contains(&s)) { (*b).st_mode = 0x4000; (*b).st_size = 0 }
    errno = ENOENT; 1
}
pub unsafe fn FileInMemory_fclose(f: *mut structFileInMemory) { free(f as *mut u8) }
pub unsafe fn FileInMemory_fread(p: *mut u8, t: u64, n: u64, f: *mut structFileInMemory) -> u64 {
    let f = &mut *f; let pide = t as i64 * n as i64; if pide == 0 { return 0 }
    let queda = f.tamano - f.posicion; if queda <= 0 { f.eof = 1; return 0 }
    let da = (n as i64).min(queda / t as i64); if da < n as i64 { f.eof = 1 }
    let b = pide.min(queda); p.copy_from(f.datos.offset(f.posicion as isize), b as usize); f.posicion += b; da as u64
}
pub unsafe fn FileInMemory_fgetc(f: *mut structFileInMemory) -> i32 { let mut c = 0u8; FileInMemory_fread(&raw mut c, 1, 1, f); if (*f).eof != 0 { -1 } else { c as i32 } }
pub unsafe fn FileInMemory_fseek(f: *mut structFileInMemory, d: i64, o: i32) -> i32 {
    let f = &mut *f; let p = d + match o { SEEK_SET => 0, SEEK_CUR => f.posicion, _ => f.tamano }; if p < 0 { return -1 } f.posicion = p; f.eof = 0; 0
}
pub unsafe fn FileInMemory_fgets(b: *mut i8, n: i32, f: *mut structFileInMemory) -> *mut i8 {
    if n <= 0 { return null_mut() } if n == 1 { *b = 0; return b }
    let f = &mut *f; if f.eof != 0 { return null_mut() } if f.posicion >= f.tamano { f.eof = 1; return null_mut() }
    let (m, mut k) = ((n as i64 - 1).min(f.tamano - f.posicion), 0);
    while k < m { *b.offset(k as isize) = *f.datos.offset((f.posicion + k) as isize) as i8; k += 1; if *b.offset(k as isize - 1) == 10 { break } }
    *b.offset(k as isize) = 0; if *b.offset(k as isize - 1) != 10 { f.eof = 1 } f.posicion += k; b
}
/// voices.cpp:1203
pub unsafe fn GetVoices(path: *mut i8, len_path_voices: i32, is_language_file: i32) {
    use super::voices::*;
    let criterio = texto(path) + "/"; assert_eq!(criterio.chars().count() as i32, len_path_voices);
    for i in 0..FICHEROS.len() {
        if !FICHEROS[i].ruta.starts_with(&criterio) { continue }
        let f = abre(i); let mut nombre: Vec<i8> = FICHEROS[i].ruta.bytes().map(|b| b as i8).collect(); nombre.push(0);
        let v = ReadVoiceFile(f, nombre.as_mut_ptr().offset(len_path_voices as isize), is_language_file); FileInMemory_fclose(f);
        if !v.is_null() { voices_list[n_voices_list as usize] = v; n_voices_list += 1 }
    }
}
/// error.cpp
pub unsafe fn espeak_ng_PrintStatusCodeMessage(status: i32, _: *mut FILE_, context: *mut espeak_ng_ERROR_CONTEXT_) {
    let mut e = [0i8; 512]; super::error::espeak_ng_GetStatusCodeMessage(status, a0(&raw mut e), 512); let e = texto(a0(&raw mut e));
    if context.is_null() { Melder_throw(format!("eSpeak error: {e}")) }
    let c = &*context;
    if c.type_ == ERROR_CONTEXT_FILE { Melder_throw(format!("Error processing file\"{}\":{e}", texto(c.name))) }
    if c.type_ == ERROR_CONTEXT_VERSION { Melder_throw(format!("eSpeak error: {e} at \"{}\" (expected {}, got {}", texto(c.name), c.expected_version, c.version)) }
}
/// Funciones por las que se ha pasado, si el código se escribió con `generar/espeak.py --huella`.
pub static HUELLA: std::sync::Mutex<std::collections::BTreeSet<&str>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
pub fn pasa(f: &'static str) { HUELLA.lock().unwrap().insert(f); }
