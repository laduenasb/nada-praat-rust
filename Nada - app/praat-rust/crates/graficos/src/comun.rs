// SPDX-License-Identifier: GPL-3.0-or-later
//! Piezas comunes de las traducciones (de ../ordenes/src/comun.rs y fon/mod.rs, sin su estado): índices desde 1, textos opcionales, redondeos de melder,
//! y lo que Praat tiene en Function.h, Sampled.h, SampledXY.h, Matrix.h y AnyTier.h (Paul Boersma, David Weenink).
pub use crate::{alg, base::*, draw::*, Font, Graphics, Rect, Res, matrix::*, photo::*, sound::*, tiers::*, vector::*, datos::*, polygon::*, fon::*, stat::*, dwtools::*, dwsys::*, lpc::*, gram::*, artsynth::*, eeg::*, ffnet::*, sensors::*};
pub use praat_interprete::Praat;
thread_local! {
    /// La clase verdadera de un objeto visto como su clase madre. Quien tenga objetos sin su clase (../ordenes) pone aquí su función.
    pub static CLASE_REAL: std::cell::Cell<fn(&dyn Data) -> &'static str> = const { std::cell::Cell::new(|o| o.class_info().name) };
}
pub fn clase_real(o: &dyn Data) -> &'static str { CLASE_REAL.get()(o) }
/// Thing_messageName, con la clase de verdad aunque la función reciba la madre.
pub fn messageName(o: &dyn Data) -> String { let c = clase_real(o); match &o.thing().name { Some(n) => format!("{c} “{n}”"), None => c.into() } }
/// Las filas de una matriz, para Graphics_cellArray, image, altitude y surface.
pub fn filas(m: &MAT) -> Vec<&[f64]> { (1..=m.nrow).map(|i| m.row(i)).collect() }
pub use praat_melder::{ftoa, tensor::Mat, throw, Context, MelderError, R};
pub use praat_numeros::{largo::Largo, num::columna, *};
pub use praat_objetos::{clases::*, enums::*, thing::{Collection, CollectionOf, Data}};

/// Índice desde 1 en un vector de Rust.
#[inline] pub fn u(i: i64) -> usize { (i - 1) as usize }
/// Fila y columna desde 1.
#[inline] pub fn p(r: i64, c: i64) -> (usize, usize) { (r as usize, c as usize) }
/// `v.part (a, b)`: vacío si b < a.
pub fn part<T>(v: &[T], a: i64, b: i64) -> &[T] { if b < a { &[] } else { &v[u(a)..b as usize] } }
pub fn part_mut<T>(v: &mut [T], a: i64, b: i64) -> &mut [T] { if b < a { &mut [] } else { &mut v[u(a)..b as usize] } }
/// Un texto que puede faltar.
pub fn s(x: &Option<String>) -> &str { x.as_deref().unwrap_or("") }
pub fn d(x: f64) -> String { ftoa::double(x) }
pub fn asigna<T: Clone>(a: &mut [T], b: &[T]) { a.clone_from_slice(b) }
pub fn llena<T: Clone>(a: &mut [T], b: T) { a.fill(b) }
/// `v.insert (posición, valor)`
pub fn inserta<T>(v: &mut Vec<T>, i: i64, x: T) { v.insert(u(i), x) }
/// Copia sin nombre, como Data_copy.
pub fn copia<T: Clone + Data>(me: &T) -> T { me.clone() }
/// std::max y std::min de C++ (con NaN gana el primero).
#[inline] pub fn max<T: PartialOrd>(a: T, b: T) -> T { if a < b { b } else { a } }
#[inline] pub fn min<T: PartialOrd>(a: T, b: T) -> T { if b < a { b } else { a } }
pub fn Melder_clip<T: PartialOrd>(a: T, x: &mut T, b: T) { if *x < a { *x = a } else if *x > b { *x = b } }
pub fn Melder_clipLeft<T: PartialOrd>(a: T, x: &mut T) { if *x < a { *x = a } }
pub fn Melder_clipRight<T: PartialOrd>(x: &mut T, b: T) { if *x > b { *x = b } }
pub fn Melder_clipped<T: PartialOrd>(a: T, x: T, b: T) -> T { if x < a { a } else if x > b { b } else { x } }
pub fn Melder_clippedLeft<T: PartialOrd>(a: T, x: T) -> T { if x < a { a } else { x } }
pub fn Melder_clippedRight<T: PartialOrd>(x: T, b: T) -> T { if x > b { b } else { x } }
pub fn Melder_sort<T: PartialOrd + Copy>(a: &mut T, b: &mut T) { if *a > *b { std::mem::swap(a, b) } }
pub fn isa(x: &dyn Data, clase: &str) -> bool { let mut c = Some(x.class_info()); while let Some(k) = c { if k.name == clase { return true; } c = k.parent; } false }
pub fn sort_e_VEC_inout(x: &mut [f64]) { sort_VEC_inout(x) }
pub fn Melder_roundUp(x: f64) -> f64 { x.ceil() }
pub fn Melder_roundDown(x: f64) -> f64 { floor(x) }
/// Con la firma de C++ (el argumento de salida al final).
pub fn NUMimproveMinimum(y: &[f64], ixmid: i64, depth: i64, x: &mut f64) -> f64 { let r = numinterpol::NUMimproveMinimum(y, ixmid, depth); *x = r.1; r.0 }
pub fn NUMimproveMaximum(y: &[f64], ixmid: i64, depth: i64, x: &mut f64) -> f64 { let r = numinterpol::NUMimproveMaximum(y, ixmid, depth); *x = r.1; r.0 }
pub struct MelderExtremaWithInit { pub min: f64, pub max: f64 }
impl Default for MelderExtremaWithInit { fn default() -> Self { Self { min: f64::MAX, max: f64::MIN } } }
impl MelderExtremaWithInit { pub fn update(&mut self, val: f64) { if val < self.min { self.min = val } if val > self.max { self.max = val } } pub fn isValid(&self) -> bool { self.min <= self.max } }
/// Carácter de un texto de C, desde 0; '\0' al final.
pub fn car(x: &str, i: i64) -> char { x.chars().nth(i as usize).unwrap_or('\0') }
/// Vacío si last < first.
#[derive(Clone, Copy, Default, Debug)]
pub struct MelderIntegerRange { pub first: i64, pub last: i64 }
impl MelderIntegerRange { pub fn isEmpty(&self) -> bool { self.last < self.first } pub fn size(&self) -> i64 { if self.isEmpty() { 0 } else { self.last - self.first + 1 } } }
/// La parte Function de un objeto cualquiera (los tiers de un TextGrid, por ejemplo).
macro_rules! funciones { ($($c:ident)*) => {
    pub fn funcion(x: &dyn Data) -> &Function { let a = x.as_any(); $(if let Some(y) = a.downcast_ref::<$c>() { return y })* panic!("no es una Function: {}", x.class_info().name) }
    pub fn funcion_mut(x: &mut dyn Data) -> &mut Function { let a = x.as_any_mut(); $(if a.is::<$c>() { return a.downcast_mut::<$c>().unwrap() })* panic!("no es una Function") }
} }
funciones!(IntervalTier TextTier TextGrid Sound RealTier PitchTier IntensityTier DurationTier AmplitudeTier PointProcess FormantTier SpectrumTier Matrix Pitch Formant Spectrum Spectrogram Intensity Harmonicity Ltas Excitation Cochleagram FormantGrid TextInterval AnyTier Function Sampled SampledXY Vector Manipulation VocalTract);
/// static_cast_move: el objeto, ya de su clase.
pub fn baja<T: Data + Default>(mut x: Box<dyn Data>) -> T { std::mem::take(x.as_any_mut().downcast_mut::<T>().expect("clase equivocada")) }
pub use praat_objetos::enums::kMelder_string;
pub fn Melder_fixedExponent(x: f64, e: i64, p: i64) -> String { ftoa::fixed_exponent(x, e, p) }
/// Los TextGrid.
pub fn intervalTier_cast(me: &TextGrid, i: i64) -> Option<&IntervalTier> { me.tiers.as_ref()?.items[u(i)].as_any().downcast_ref() }
pub fn textTier_cast(me: &TextGrid, i: i64) -> Option<&TextTier> { me.tiers.as_ref()?.items[u(i)].as_any().downcast_ref() }
pub trait Moldes { fn intervalTier_cast(&self, i: i64) -> Option<&IntervalTier>; fn textTier_cast(&self, i: i64) -> Option<&TextTier>; fn intervalo_mut(&mut self, i: i64) -> &mut IntervalTier; fn puntos_mut(&mut self, i: i64) -> &mut TextTier; }
impl Moldes for TextGrid {
    fn intervalTier_cast(&self, i: i64) -> Option<&IntervalTier> { intervalTier_cast(self, i) }
    fn textTier_cast(&self, i: i64) -> Option<&TextTier> { textTier_cast(self, i) }
    fn intervalo_mut(&mut self, i: i64) -> &mut IntervalTier { self.tiers.as_mut().unwrap().items[u(i)].as_any_mut().downcast_mut().unwrap() }
    fn puntos_mut(&mut self, i: i64) -> &mut TextTier { self.tiers.as_mut().unwrap().items[u(i)].as_any_mut().downcast_mut().unwrap() }
}
pub const Melder_debug: i64 = 0;
pub const INT32_MAX: i64 = i32::MAX as i64;
pub const Function_UNIT_TEXT_SHORT: i64 = 1;
pub const Function_UNIT_TEXT_GRAPHICAL: i64 = 2;
/// Los criterios de numeros con las enumeraciones de objetos.
pub use praat_objetos::enums::kMelder_number;
pub fn Melder_stringMatchesCriterion(value: &str, which: kMelder_string, criterion: &str, caseSensitive: bool) -> R<bool> {
    // SAFETY: las dos enumeraciones tienen los mismos valores, 1..=21.
    assert!((1..=21).contains(&which.0));
    praat_numeros::search::Melder_stringMatchesCriterion(value, unsafe { std::mem::transmute::<u8, praat_numeros::search::kMelder_string>(which.0 as u8) }, criterion, caseSensitive)
}
pub fn Melder_numberMatchesCriterion(value: f64, which: kMelder_number, criterion: f64) -> bool {
    use kMelder_number as k;
    match which { k::EQUAL_TO => value == criterion, k::NOT_EQUAL_TO => value != criterion, k::LESS_THAN => value < criterion, k::LESS_THAN_OR_EQUAL_TO => value <= criterion, k::GREATER_THAN => value > criterion, k::GREATER_THAN_OR_EQUAL_TO => value >= criterion, _ => false }
}
pub fn Melder_iroundUpToPowerOfTwo(n: i64) -> i64 { if n <= 0 { 1 } else if n > i64::MAX / 2 + 1 { 0 } else { (n as u64).next_power_of_two() as i64 } }
pub fn Melder_iroundDown(x: f64) -> R<i64> { Melder_ifloor(x) }
pub fn Melder_iroundUp(x: f64) -> R<i64> { Melder_iceiling(x) }
pub fn round(x: f64) -> f64 { x.round() }
/// En Praat, un fallo interno cierra el programa; aquí, un error que el script ve.
#[track_caller] pub fn Melder_crash(m: impl std::fmt::Display) -> ! { panic!("{m}") }
#[track_caller] pub fn Melder_pre(x: bool) { assert!(x, "precondición de Praat no cumplida") }
pub const INTEGER_MAX: i64 = i64::MAX;
pub fn ARRAY_TO_STRVEC(x: &[String]) -> Vec<String> { x.to_vec() }
pub fn Melder_iround_tieDown(x: f64) -> R<i64> { Melder_iceiling(x - 0.5) }
pub fn NUMsqrt_a(x: f64) -> f64 { sqrt(x) }
pub fn columnMeans_VEC_out(a: &mut [f64], x: &MAT) { a.copy_from_slice(&columnMeans_VEC(x)) }
#[derive(Clone, Copy, Debug)] pub struct MelderPoint { pub x: f64, pub y: f64 }
impl Default for MelderPoint { fn default() -> Self { Self { x: undefined, y: undefined } } }
#[derive(Clone, Copy, Debug, Default)] pub struct MelderFraction { pub numerator: f64, pub denominator: f64 }
impl MelderFraction { pub fn get(&self) -> f64 { if self.denominator == 0.0 { undefined } else { self.numerator / self.denominator } } pub fn isValid(&self) -> bool { self.denominator != 0.0 } }
pub fn Strings_randomize(me: &mut Strings) { let n = me.strings.len() as i64; for i in 1..n { let other = NUMrandomInteger(i, n); me.strings.swap(u(other), u(i)); } }

/// std::sort de libstdc++ (introsort): el orden de los elementos iguales sale de este algoritmo.
pub fn std_sort<T>(a: &mut [T], menor: impl Fn(&T, &T) -> bool) {
    fn hunde<T>(a: &mut [T], mut hole: usize, len: usize, menor: &impl Fn(&T, &T) -> bool) {   // __adjust_heap y __push_heap
        let top = hole; let mut hijo = hole;
        while hijo < (len.max(1) - 1) / 2 { hijo = 2 * (hijo + 1); if menor(&a[hijo], &a[hijo - 1]) { hijo -= 1 } a.swap(hole, hijo); hole = hijo; }
        if len & 1 == 0 && len >= 2 && hijo == (len - 2) / 2 { hijo = 2 * (hijo + 1); a.swap(hole, hijo - 1); hole = hijo - 1; }
        while hole > top { let padre = (hole - 1) / 2; if !menor(&a[padre], &a[hole]) { break } a.swap(padre, hole); hole = padre; }
    }
    fn vueltas<T>(a: &mut [T], mut hondo: usize, menor: &impl Fn(&T, &T) -> bool) {
        let mut n = a.len();
        while n > 16 {
            if hondo == 0 {
                for p in (0..=(n - 2) / 2).rev() { hunde(&mut a[..n], p, n, menor) }
                for f in (1..n).rev() { a.swap(0, f); hunde(&mut a[..f], 0, f, menor) }
                return;
            }
            hondo -= 1;
            let (x, y, z) = (1, n / 2, n - 1);   // __move_median_to_first
            let m = if menor(&a[x], &a[y]) { if menor(&a[y], &a[z]) { y } else if menor(&a[x], &a[z]) { z } else { x } } else if menor(&a[x], &a[z]) { x } else if menor(&a[y], &a[z]) { z } else { y };
            a.swap(0, m);
            let (mut i, mut j) = (1, n);
            loop {
                while menor(&a[i], &a[0]) { i += 1 }
                j -= 1; while menor(&a[0], &a[j]) { j -= 1 }
                if i >= j { break } a.swap(i, j); i += 1;
            }
            vueltas(&mut a[i..n], hondo, menor); n = i;
        }
    }
    let n = a.len(); if n < 2 { return }
    vueltas(a, 2 * n.ilog2() as usize, &menor);
    for i in 1..n { let mut j = i; while j > 0 && menor(&a[j], &a[j - 1]) { a.swap(j, j - 1); j -= 1 } }   // inserción: conserva el orden de los iguales
}
pub fn Melder_atof(x: &str) -> f64 { ftoa::atof(x) }
pub fn Melder_isStringNumeric(x: &str) -> bool {
    // findEndOfNumericString y, detrás, solo blancos: como ftoa::atof, que no dice dónde acaba el número
    let b = x.trim_end_matches(|c: char| Melder_isHorizontalOrVerticalSpace(c as u32)).as_bytes();
    let at = |i: usize| b.get(i).copied().unwrap_or(0); let digit = |i: usize| at(i).is_ascii_digit(); let mut p = 0;
    while matches!(at(p), b' ' | 9..=13) { p += 1 }
    if matches!(at(p), b'+' | b'-') { p += 1 }
    if !digit(p) { return false }
    if at(p) == b'0' && matches!(at(p + 1), b'x' | b'X') { return ftoa::atof(x).is_finite() && b[p + 2..].iter().all(|c| c.is_ascii_hexdigit() || b".pP+-".contains(c)) }
    while digit(p) { p += 1 }
    if at(p) == b'.' { p += 1; while digit(p) { p += 1 } }
    if matches!(at(p), b'e' | b'E') { p += 1; if matches!(at(p), b'+' | b'-') { p += 1 } if !digit(p) { return false } while digit(p) { p += 1 } }
    if at(p) == b'%' { p += 1 }
    p == b.len()
}
pub fn Melder_flushError(x: &str) { eprintln!("Error: {x}\n"); }
pub fn doesUnitAllowNegativeValues(unit: kPitch_unit) -> bool {
    matches!(unit, kPitch_unit::HERTZ_LOGARITHMIC | kPitch_unit::LOG_HERTZ | kPitch_unit::SEMITONES_1 | kPitch_unit::SEMITONES_100 | kPitch_unit::SEMITONES_200 | kPitch_unit::SEMITONES_440)
}
// melder/complex.h: los de la biblioteca de Praat, con las fusiones que hace GCC al ponerlos en línea.
pub use praat_numeros::numcomplex::dcomplex;
pub fn dcomplex_add(a: dcomplex, b: dcomplex) -> dcomplex { dcomplex(a.re + b.re, a.im + b.im) }
pub fn dcomplex_sub(a: dcomplex, b: dcomplex) -> dcomplex { dcomplex(a.re - b.re, a.im - b.im) }
pub fn dcomplex_mul(a: dcomplex, b: dcomplex) -> dcomplex { dcomplex(fma(a.re, b.re, -(a.im * b.im)), fma(a.im, b.re, a.re * b.im)) }
pub fn dcomplex_div(a: dcomplex, b: dcomplex) -> dcomplex {
    if fabs(b.re) >= fabs(b.im) { let r = b.im / b.re; let den = fma(r, b.im, b.re); dcomplex(fma(r, a.im, a.re) / den, fma(-r, a.re, a.im) / den) }
    else { let r = b.re / b.im; let den = fma(r, b.re, b.im); dcomplex(fma(a.re, r, a.im) / den, fma(a.im, r, -a.re) / den) }
}
pub fn dcomplex_rmul(x: f64, a: dcomplex) -> dcomplex { dcomplex(x * a.re, x * a.im) }
pub fn dcomplex_exp(z: dcomplex) -> dcomplex { let size = exp(z.re); dcomplex(size * cos(z.im), size * sin(z.im)) }
pub fn dcomplex_sqrt(z: dcomplex) -> dcomplex {
    if z.re == 0.0 && z.im == 0.0 { return dcomplex(0.0, 0.0) }
    let (x, y) = (fabs(z.re), fabs(z.im));
    let w = if x >= y { let r = y / x; sqrt(x) * sqrt(0.5 * (1.0 + sqrt(fma(r, r, 1.0)))) } else { let r = x / y; sqrt(y) * sqrt(0.5 * (r + sqrt(fma(r, r, 1.0)))) };
    if z.re >= 0.0 { dcomplex(w, z.im / (2.0 * w)) } else { let i = if z.im >= 0.0 { w } else { -w }; dcomplex(z.im / (2.0 * i), i) }
}
/// Dos filas de una matriz a la vez.
pub fn dos_filas<T>(m: &mut Mat<T>, a: i64, b: i64) -> (&mut [T], &mut [T]) {
    let n = m.ncol; let (a, b) = (u(a) * n, u(b) * n);
    if a < b { let (x, y) = m.cells.split_at_mut(b); (&mut x[a..a + n], &mut y[..n]) } else { let (x, y) = m.cells.split_at_mut(a); (&mut y[..n], &mut x[b..b + n]) }
}
/// structSampled::checkIndex
pub fn Sampled_checkIndex(me: &Sampled, index: i64, que: &str, tope: &str) -> R<()> {
    if index < 1 { return throw(format!("The {que} should be at least 1, but is {index} instead.")) }
    if index > me.nx { return throw(format!("The {que} should be at most {tope} ({}), but is {index} instead.", me.nx)) }
    Ok(())
}
pub fn VECburg(a: &mut [f64], x: &[f64]) -> f64 { let (b, g) = newVECburg(x, a.len() as i64); a.copy_from_slice(&b); g }
/// string32vector_searchAndReplace sobre etiquetas (una que falta vale por vacía).
pub fn cambia_etiquetas(me: &[Option<String>], search: &str, replace: &str, nmatches: &mut i64, nstringmatches: &mut i64, use_regexp: bool) -> R<Vec<Option<String>>> {
    let v: Vec<String> = me.iter().map(|x| s(x).to_string()).collect();
    let (r, a, b) = string32vector_searchAndReplace(&v, search, replace, 0, use_regexp)?;
    *nmatches = a; *nstringmatches = b;
    Ok(r.into_iter().map(Some).collect())
}
pub const UNITEXT_ALMOST_EQUAL_TO: &str = "≈";
pub const UNITEXT_GREEK_SMALL_LETTER_ALPHA: &str = "α";
/// Melder_assert cuando no se cumple: Praat da este texto y se cierra; aquí queda como un error.
pub fn choca<T>(archivo: &str, linea: i32, que: &str) -> R<T> {
    throw(format!("Crashing bug: Praat will crash. Please notify the authors (paul.boersma@uva.nl) with all of the following information (and please mention in your email precisely what you were doing when this crash occurred):\n\nAssertion failed in Praat 7.0.04 in file \"{archivo}\" at line {linea}:\n   {que}\n"))
}

/// Los métodos check… de Sampled_def.h y OTGrammar_def.h.
pub trait Comprueba { fn checkIndex(&self, index: i64) -> R<()>; }
macro_rules! comprueba { ($($c:ident $que:literal $n:literal)*) => { $(impl Comprueba for praat_objetos::clases::$c { fn checkIndex(&self, index: i64) -> R<()> {
    if index < 1 { return throw(format!("The {} should be at least 1, but is {index} instead.", $que)) }
    if index > self.nx { return throw(format!("The {} should be at most {} ({}), but is {index} instead.", $que, $n, self.nx)) }
    Ok(())
} })* } }
comprueba!(LPC "frame number" "the number of frames" LineSpectralFrequencies "frame number" "the number of frames" FormantPath "frame number" "the number of frames");
pub trait CompruebaOT { fn checkConstraintNumber(&self, n: i64) -> R<()>; fn checkTableauNumber(&self, n: i64) -> R<()>; fn checkTableauAndCandidateNumber(&self, t: i64, n: i64) -> R<()>; }
impl CompruebaOT for praat_objetos::clases::OTGrammar {
    fn checkConstraintNumber(&self, n: i64) -> R<()> {
        if n < 1 { return throw(format!("The specified constraint number ({n}) should not be less than 1.")) }
        if n > self.numberOfConstraints { return throw(format!("The specified constraint number ({n}) should not exceed the number of constraints ({}).", self.numberOfConstraints)) }
        Ok(())
    }
    fn checkTableauNumber(&self, n: i64) -> R<()> {
        if n < 1 { return throw(format!("The specified tableau number ({n}) should not be less than 1.")) }
        if n > self.numberOfTableaus { return throw(format!("The specified tableau number ({n}) should not exceed the number of tableaus ({}).", self.numberOfTableaus)) }
        Ok(())
    }
    fn checkTableauAndCandidateNumber(&self, t: i64, n: i64) -> R<()> {
        self.checkTableauNumber(t)?;
        if n < 1 { return throw(format!("The specified candidate number ({n}) should not be less than 1.")) }
        let k = self.tableaus[u(t)].numberOfCandidates;
        if n > k { return throw(format!("The specified candidate number ({n}) should not exceed the number of candidates in tableau {t} ({k}).")) }
        Ok(())
    }
}

/// Con la firma de C++ (los argumentos de salida al final).
/// melder/melder_str32.cpp: lo primero que no es blanco.
pub fn Melder_findInk(x: &str) -> Option<&str> { let y = x.trim_start(); if y.is_empty() { None } else { Some(y) } }
pub fn NUMextrema_u_out(x: &[f64], out_minimum: &mut f64, out_maximum: &mut f64) { let r = praat_numeros::NUMextrema_u(x); *out_minimum = r.min; *out_maximum = r.max; }
pub fn NUMrationalize(x: f64) -> (i64, i64) {
    for d in 1..=100000 { let y = x * d as f64; let r = y.round(); if fabs(r - y) < 1e-6 { return (r as i64, d); } }
    (1, 0)
}
/// stat/Table.cpp: una columna que no es numérica se numera por orden alfabético.
pub fn Table_getNumericValue_a(me: &mut Table, rowNumber: i64, columnNumber: i64) -> f64 {
    alg::Table_numericize_a(me, columnNumber);
    me.rows.at[u(rowNumber)].cells[u(columnNumber)].number
}
