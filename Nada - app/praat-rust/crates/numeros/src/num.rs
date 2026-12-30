// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/NUM.cpp y NUM.h: sumas, medias, extremos, normas, correlación (Paul Boersma, David Weenink).
//! Las versiones para matrices llevan `_MAT`, las de enteros `_INTVEC`.
use crate::cmath::*;
use crate::largo::{pairwise, Largo};
use crate::str32::*;
use praat_melder::{ftoa, tensor::Mat, throw, R};

pub type VEC = Vec<f64>;
pub type MAT = Mat<f64>;
pub type STRVEC = Vec<String>;
pub type INTVEC = Vec<i64>;

/// `constVECVU`: vector con paso; se lee desde 1.
#[derive(Clone, Copy)]
pub struct Vista<'a> { celdas: &'a [f64], paso: usize, pub size: usize }
impl<'a> Vista<'a> {
    #[inline]
    pub fn en(&self, i: usize) -> f64 { self.celdas[(i - 1) * self.paso] }
    pub fn iter(self) -> impl DoubleEndedIterator<Item = f64> + 'a { (1..=self.size).map(move |i| self.en(i)) }
    pub fn vec(self) -> VEC { self.iter().collect() }
}
impl<'a> From<&'a [f64]> for Vista<'a> { fn from(v: &'a [f64]) -> Self { Vista { celdas: v, paso: 1, size: v.len() } } }
impl<'a> From<&'a Vec<f64>> for Vista<'a> { fn from(v: &'a Vec<f64>) -> Self { (&v[..]).into() } }
pub fn columna(m: &MAT, icol: usize) -> Vista<'_> {
    Vista { celdas: m.cells.get(icol - 1..).unwrap_or(&[]), paso: m.ncol, size: m.nrow }
}
pub fn fila(m: &MAT, irow: usize) -> Vista<'_> { m.row(irow).into() }
/// Por filas si no hay más filas que columnas; si no, por columnas.
fn por_partes(m: &MAT, f: impl Fn(Vista) -> Largo) -> Largo {
    if m.nrow <= m.ncol { pairwise(m.nrow, |i| f(fila(m, i))) } else { pairwise(m.ncol, |i| f(columna(m, i))) }
}
/// La primera celda indefinida, por filas (fila, columna).
fn celda(m: &MAT, i: usize) -> (usize, usize) { (i / m.ncol + 1, i % m.ncol + 1) }

pub(crate) fn sum_longdouble(v: Vista) -> Largo { pairwise(v.size, |i| Largo::from(v.en(i))) }
fn cuadrado(d: f64) -> Largo { Largo::producto(d, d) }
fn sumOfSquaredDifferences_longdouble(v: Vista, mean: f64) -> Largo { pairwise(v.size, |i| cuadrado(v.en(i) - mean)) }
fn sum2_longdouble(v: Vista) -> Largo { pairwise(v.size, |i| cuadrado(v.en(i))) }
fn sumAbs_longdouble(v: Vista) -> Largo { pairwise(v.size, |i| Largo::from(fabs(v.en(i)))) }
fn sumPower_longdouble(v: Vista, power: f64) -> Largo { pairwise(v.size, |i| Largo::from(fabs(v.en(i))).powl(Largo::from(power))) }

fn meanSumsq(v: Vista) -> (Largo, Largo) {
    let mean = sum_longdouble(v) / Largo::entero(v.size as i64);
    (mean, sumOfSquaredDifferences_longdouble(v, mean.f64()))
}
fn meanSumsq_MAT(m: &MAT) -> (Largo, Largo) {
    let mean = por_partes(m, sum_longdouble) / Largo::entero((m.nrow * m.ncol) as i64);
    (mean, por_partes(m, |v| sumOfSquaredDifferences_longdouble(v, mean.f64())))
}

pub fn NUMcenterOfGravity(x: &[f64]) -> f64 {
    let (mut weightedSumOfIndexes, mut sumOfWeights) = (Largo::from(0.0), Largo::from(0.0));
    for (i, &w) in x.iter().enumerate() {
        weightedSumOfIndexes += Largo::from((i + 1) as f64 * w);
        sumOfWeights += Largo::from(w);
    }
    (weightedSumOfIndexes / sumOfWeights).f64()
}
pub fn inner(x: Vista, y: Vista) -> f64 { pairwise(x.size, |i| Largo::producto(x.en(i), y.en(i))).f64() }
pub fn NUMinner(x: &[f64], y: &[f64]) -> f64 { inner(x.into(), y.into()) }
pub fn NUMmean(vec: &[f64]) -> f64 { mean(vec.into()) }
pub fn mean(v: Vista) -> f64 {
    if v.size == 0 { return undefined }
    (sum_longdouble(v) / Largo::entero(v.size as i64)).f64()
}
pub fn NUMmean_MAT(mat: &MAT) -> f64 {
    if mat.cells.is_empty() { return undefined }
    (por_partes(mat, sum_longdouble) / Largo::entero((mat.nrow * mat.ncol) as i64)).f64()
}
/// MelderGaussianStats
#[derive(Clone, Copy, Debug)]
pub struct MelderGaussianStats { pub mean: f64, pub stdev: f64 }
pub fn NUMmeanStdev(vec: &[f64]) -> MelderGaussianStats {
    let (mean, sumsq) = meanSumsq(vec.into());
    let df = vec.len() as i64 - 1;
    MelderGaussianStats { mean: mean.f64(), stdev: if df <= 0 { undefined } else { sqrt(sumsq.f64() / df as f64) } }
}
pub fn NUMmeanStdev_MAT(mat: &MAT) -> MelderGaussianStats {
    let (mean, sumsq) = meanSumsq_MAT(mat);
    let df = (mat.nrow * mat.ncol) as i64 - 1;
    MelderGaussianStats { mean: mean.f64(), stdev: if df <= 0 { undefined } else { sqrt((sumsq / Largo::entero(df)).f64()) } }
}

/// Mínimo o máximo; `Err (Some (i))` si el elemento `i` (desde 0) es indefinido, `Err (None)` si no hay ninguno.
fn extremo(x: &[f64], maximo: bool) -> Result<f64, Option<usize>> {
    if x.is_empty() { return Err(None) }
    let mut r = if maximo { f64::NEG_INFINITY } else { f64::INFINITY };
    for (i, &v) in x.iter().enumerate() {
        if isundef(v) { return Err(Some(i)) }
        if if maximo { v > r } else { v < r } { r = v }
    }
    Ok(r)
}
fn extremo_definido(x: &[f64], maximo: bool) -> f64 {
    let r = x.iter().fold(if maximo { f64::NEG_INFINITY } else { f64::INFINITY }, |r, &v| if if maximo { v > r } else { v < r } { v } else { r });
    if isundef(r) { undefined } else { r }
}
fn extremo_e(x: &[f64], maximo: bool) -> R<f64> {
    let (f, n) = if maximo { ("max_e", "maximum") } else { ("min_e", "minimum") };
    match extremo(x, maximo) {
        Ok(v) => Ok(v),
        Err(None) => throw(format!("{f}: cannot determine the {n} of an empty vector.")),
        Err(Some(i)) => throw(format!("{f}: cannot determine the {n} of a vector: element {} is undefined.", i + 1)),
    }
}
fn extremo_e_MAT(m: &MAT, maximo: bool) -> R<f64> {
    let (f, n) = if maximo { ("max_e", "maximum") } else { ("min_e", "minimum") };
    match extremo(&m.cells, maximo) {
        Ok(v) => Ok(v),
        Err(None) => throw(format!("{f}: cannot determine the {n} of an empty matrix.")),
        Err(Some(i)) => {
            let (r, c) = celda(m, i);
            throw(format!("{f}: cannot determine the {n} of a matrix: element [{r}, {c}] is undefined."))
        }
    }
}
fn sin_indefinidos_e(x: &[f64], maximo: bool, f: &str, forma: &str, partes: &str) -> R<f64> {
    let r = extremo_definido(x, maximo);
    let n = if maximo { "maximum" } else { "minimum" };
    if isdefined(r) { return Ok(r) }
    if x.is_empty() { return throw(format!("{f}: cannot determine the {n} of an empty {forma}.")) }
    throw(format!("{f}: cannot determine the {n} of a {forma} with only undefined {partes}."))
}
pub fn NUMmin_e(x: &[f64]) -> R<f64> { extremo_e(x, false) }
pub fn NUMmin_u(x: &[f64]) -> f64 { extremo(x, false).unwrap_or(undefined) }
/// El mensaje dice `min_e`, tal cual en Praat.
pub fn NUMmin_removeUndefined_e(x: &[f64]) -> R<f64> { sin_indefinidos_e(x, false, "min_e", "vector", "elements") }
pub fn NUMmin_removeUndefined_u(x: &[f64]) -> f64 { extremo_definido(x, false) }
pub fn NUMmin_e_MAT(m: &MAT) -> R<f64> { extremo_e_MAT(m, false) }
pub fn NUMmin_u_MAT(m: &MAT) -> f64 { NUMmin_u(&m.cells) }
pub fn NUMmin_removeUndefined_e_MAT(m: &MAT) -> R<f64> { sin_indefinidos_e(&m.cells, false, "min_removeUndefined_e", "matrix", "cells") }
pub fn NUMmin_removeUndefined_u_MAT(m: &MAT) -> f64 { extremo_definido(&m.cells, false) }
pub fn NUMmax_e(x: &[f64]) -> R<f64> { extremo_e(x, true) }
pub fn NUMmax_u(x: &[f64]) -> f64 { extremo(x, true).unwrap_or(undefined) }
pub fn NUMmax_removeUndefined_e(x: &[f64]) -> R<f64> { sin_indefinidos_e(x, true, "max_removeUndefined_e", "vector", "elements") }
pub fn NUMmax_removeUndefined_u(x: &[f64]) -> f64 { extremo_definido(x, true) }
pub fn NUMmax_e_MAT(m: &MAT) -> R<f64> { extremo_e_MAT(m, true) }
pub fn NUMmax_u_MAT(m: &MAT) -> f64 { NUMmax_u(&m.cells) }
pub fn NUMmax_removeUndefined_e_MAT(m: &MAT) -> R<f64> { sin_indefinidos_e(&m.cells, true, "max_removeUndefined_e", "matrix", "cells") }
pub fn NUMmax_removeUndefined_u_MAT(m: &MAT) -> f64 { extremo_definido(&m.cells, true) }
pub fn NUMmin_e_INTVEC(x: &[i64]) -> R<i64> {
    x.iter().copied().min().map_or_else(|| throw("min_e: cannot determine the minimum of an empty integer vector."), Ok)
}
pub fn NUMmin_u_INTVEC(x: &[i64]) -> i64 { x.iter().copied().min().unwrap_or(i64::MAX) }
pub fn NUMmax_e_INTVEC(x: &[i64]) -> R<i64> {
    x.iter().copied().max().map_or_else(|| throw("max_e: cannot determine the maximum of an empty integer vector."), Ok)
}
pub fn NUMmax_u_INTVEC(x: &[i64]) -> i64 { x.iter().copied().max().unwrap_or(i64::MIN) }

/// MelderRealRange
#[derive(Clone, Copy, Debug)]
pub struct MelderRealRange { pub min: f64, pub max: f64 }
impl MelderRealRange { pub fn undef(&self) -> bool { isundef(self.min) || isundef(self.max) } }
const RANGO_INDEFINIDO: MelderRealRange = MelderRealRange { min: undefined, max: undefined };
fn rango(x: &[f64]) -> Result<MelderRealRange, Option<usize>> { Ok(MelderRealRange { min: extremo(x, false)?, max: extremo(x, true)? }) }
pub fn NUMextrema_e(x: &[f64]) -> R<MelderRealRange> {
    match rango(x) {
        Ok(r) => Ok(r),
        Err(None) => throw("extrema_e: cannot compute the extrema of an empty vector."),
        Err(Some(i)) => throw(format!("extrema_e: cannot compute the extrema of a vector: element {} is undefined.", i + 1)),
    }
}
pub fn NUMextrema_u(x: &[f64]) -> MelderRealRange { rango(x).unwrap_or(RANGO_INDEFINIDO) }
pub fn NUMextrema_e_MAT(m: &MAT) -> R<MelderRealRange> {
    match rango(&m.cells) {
        Ok(r) => Ok(r),
        Err(None) => throw("extrema_e: cannot compute the extrema of an empty matrix."),
        Err(Some(i)) => {
            let (r, c) = celda(m, i);
            throw(format!("extrema_e: cannot the compute extrema of a matrix: element [{r}, {c}] is undefined."))
        }
    }
}
pub fn NUMextrema_u_MAT(m: &MAT) -> MelderRealRange { NUMextrema_u(&m.cells) }
pub fn NUMextrema_e_INTVEC(x: &[i64]) -> R<(i64, i64)> {
    if x.is_empty() { return throw("extrema_e: cannot compute the extrema of an empty integer vector.") }
    Ok((NUMmin_u_INTVEC(x), NUMmax_u_INTVEC(x)))
}
/// Vacío: { INTEGER_MIN, INTEGER_MAX }, tal cual.
pub fn NUMextrema_u_INTVEC(x: &[i64]) -> (i64, i64) { NUMextrema_e_INTVEC(x).unwrap_or((i64::MIN, i64::MAX)) }
pub fn NUMextremum_e(x: &[f64]) -> R<f64> {
    if x.is_empty() { return throw("Cannot determine the extremum of an empty vector.") }
    if let Some(i) = x.iter().position(|&v| isundef(v)) { return throw(format!("Cannot determine the extremum of a vector: element {} is undefined.", i + 1)) }
    Ok(NUMextremum_u(x))
}
pub fn NUMextremum_u(x: &[f64]) -> f64 {
    if x.is_empty() || !NUMdefined(x) { return undefined }
    x.iter().fold(0.0, |m, v| if fabs(*v) > m { fabs(*v) } else { m })
}
pub fn NUMextremum_e_MAT(m: &MAT) -> R<f64> { let r = NUMextrema_e_MAT(m)?; Ok(fabs(r.min).max(fabs(r.max))) }
pub fn NUMextremum_u_MAT(m: &MAT) -> f64 { let r = NUMextrema_u_MAT(m); if r.undef() { undefined } else { fabs(r.min).max(fabs(r.max)) } }

pub fn NUMlength(s: &str) -> f64 { Melder_length(s) as f64 }
pub fn NUMminimumLength(x: &[String]) -> f64 { x.iter().map(|s| NUMlength(s)).reduce(f64::min).unwrap_or(undefined) }
pub fn NUMmaximumLength(x: &[String]) -> f64 { x.iter().map(|s| NUMlength(s)).reduce(f64::max).unwrap_or(undefined) }
pub fn NUMtotalLength(x: &[String]) -> f64 { x.iter().map(|s| NUMlength(s)).sum::<f64>() + 0.0 }

fn norma(power: f64, suma: impl Fn(u8) -> Largo) -> f64 {
    if power < 0.0 {
        undefined
    } else if power == 2.0 {
        sqrt(suma(2).f64())
    } else if power == 1.0 {
        suma(1).f64()
    } else {
        suma(0).powl(Largo::from(1.0) / Largo::from(power)).f64()
    }
}
fn sumandos(v: Vista, power: f64, cual: u8) -> Largo {
    match cual { 2 => sum2_longdouble(v), 1 => sumAbs_longdouble(v), _ => sumPower_longdouble(v, power) }
}
pub fn NUMnorm(x: &[f64], power: f64) -> f64 { norma(power, |c| sumandos(x.into(), power, c)) }
pub fn NUMnorm_MAT(x: &MAT, power: f64) -> f64 { norma(power, |c| por_partes(x, |v| sumandos(v, power, c))) }
pub fn NUMnumberOfTokens(string: &str) -> i64 { trozos(&a32(string)).len() as i64 }
/// Principio y fin de cada trozo con tinta: separa el espacio en blanco, y corta también detrás de lo que pasa de la lista.
pub(crate) fn trozos(t: &[u32]) -> Vec<(usize, usize)> {
    use crate::kar::*;
    let (mut p, mut r) = (0, Vec::new());
    loop {
        Melder_skipHorizontalOrVerticalSpace(t, &mut p);
        if t[p] == 0 { return r }
        let principio = p;
        p = Melder_findEndOfInk(t, p + 1);
        r.push((principio, p));
    }
}
pub fn NUMstdev(vec: &[f64]) -> f64 {
    let df = vec.len() as i64 - 1;
    if df <= 0 { return undefined }
    sqrt((meanSumsq(vec.into()).1 / Largo::entero(df)).f64())
}
pub fn NUMstdev_MAT(mat: &MAT) -> f64 {
    let df = (mat.nrow * mat.ncol) as i64 - 1;
    if df <= 0 { return undefined }
    sqrt((meanSumsq_MAT(mat).1 / Largo::entero(df)).f64())
}
pub fn NUMsum(vec: &[f64]) -> f64 { sum_longdouble(vec.into()).f64() }
pub fn NUMsum_MAT(mat: &MAT) -> f64 { por_partes(mat, sum_longdouble).f64() }
pub fn NUMsum2(vec: &[f64]) -> f64 { sum2_longdouble(vec.into()).f64() }
pub fn NUMsum2_MAT(mat: &MAT) -> f64 { por_partes(mat, sum2_longdouble).f64() }
pub fn NUMsumOfSquaredDifferences(vec: &[f64], mean: f64) -> f64 { sumOfSquaredDifferences_longdouble(vec.into(), mean).f64() }
pub fn NUMcorrelation(x: &[f64], y: &[f64]) -> f64 {
    if x.len() != y.len() || x.len() < 2 { return undefined }
    let (mean1, sumsq1) = meanSumsq(x.into());
    let (mean2, sumsq2) = meanSumsq(y.into());
    let inner = pairwise(x.len(), |i| (Largo::from(x[i - 1]) - mean1) * (Largo::from(y[i - 1]) - mean2));
    inner.f64() / sqrt((sumsq1 * sumsq2).f64())
}
pub fn NUMvariance(vec: &[f64]) -> f64 { (meanSumsq(vec.into()).1 / Largo::entero(vec.len() as i64 - 1)).f64() }
pub fn NUMvariance_MAT(mat: &MAT) -> f64 { (meanSumsq_MAT(mat).1 / Largo::entero((mat.nrow * mat.ncol) as i64 - 1)).f64() }

pub fn NUMcountDefined(x: &[f64]) -> i64 { x.iter().filter(|v| isdefined(**v)).count() as i64 }
pub fn NUMdefined(x: &[f64]) -> bool { x.iter().all(|v| isdefined(*v)) }
pub fn NUMdefined_MAT(m: &MAT) -> bool { NUMdefined(&m.cells) }
pub fn NUMequal(x: f64, y: f64) -> bool { x == y || (isundef(x) && isundef(y)) }
pub fn NUMequal_VEC(x: &[f64], y: &[f64]) -> bool { x.len() == y.len() && x.iter().zip(y).all(|(a, b)| NUMequal(*a, *b)) }
pub fn NUMequal_MAT(x: &MAT, y: &MAT) -> bool { x.nrow == y.nrow && x.ncol == y.ncol && NUMequal_VEC(&x.cells, &y.cells) }
pub fn NUMequal_STRVEC(x: &[String], y: &[String]) -> bool { x == y }

fn desde1(p: Option<usize>) -> i64 { p.map_or(0, |i| i as i64 + 1) }
pub fn NUMfindFirst(strvec: &[String], string: &str) -> i64 { desde1(strvec.iter().position(|s| s == string)) }
pub fn NUMfindFirst_caseInsensitive(strvec: &[String], string: &str) -> i64 { desde1(strvec.iter().position(|s| Melder_equ_caseInsensitive(s, string))) }
pub fn NUMfindLast(strvec: &[String], string: &str) -> i64 { desde1(strvec.iter().rposition(|s| s == string)) }
/// En Praat compara con Melder_equ, es decir, distingue mayúsculas; tal cual.
pub fn NUMfindLast_caseInsensitive(strvec: &[String], string: &str) -> i64 { NUMfindLast(strvec, string) }
pub fn NUMfindInSorted(strvec: &[String], string: &str) -> i64 {
    let n = strvec.len();
    if n == 0 { return 0 }
    let atEnd = str32cmp(string, &strvec[n - 1]);
    if atEnd >= 0 { return if atEnd > 0 { 0 } else { n as i64 } }
    let atStart = str32cmp(string, &strvec[0]);
    if atStart <= 0 { return if atStart < 0 { 0 } else { 1 } }
    let (mut left, mut right) = (1, n);
    while left < right - 1 {
        let mid = (left + right) / 2;
        match str32cmp(string, &strvec[mid - 1]) {
            0 => return mid as i64,
            1 => left = mid,
            _ => right = mid,
        }
    }
    0
}
pub fn NUMisSquare(x: &MAT) -> bool { x.nrow == x.ncol }
/// No mira la última columna (`icol < n`), tal cual.
pub fn NUMisSymmetric(x: &MAT) -> bool {
    let n = x.nrow;
    n == x.ncol && (1..=n).all(|r| (r + 1..n).all(|c| x[(r, c)] == x[(c, r)]))
}
pub fn NUMlog2(x: f64) -> f64 { log(x) * crate::nummath::NUMlog2e }
pub fn NUMpow(base: f64, exponent: f64) -> f64 { if base <= 0.0 { 0.0 } else { pow(base, exponent) } }
pub fn NUMsqrt_u(x: f64) -> f64 { if x >= 0.0 { sqrt(x) } else { undefined } }
pub fn NUMsqrt_0(x: f64) -> f64 { if x >= 0.0 { sqrt(x) } else { 0.0 } }
pub fn NUMsqrt_e(x: f64) -> R<f64> {
    if x >= 0.0 { Ok(sqrt(x)) } else { throw(format!("You cannot take the square root of a negative number ({}).", ftoa::double(x))) }
}

/// Melder_ifloor, Melder_iround, Melder_iceiling (melder_real.h), con sus errores de margen.
fn a_entero(x: f64, v: f64, como: &str) -> R<i64> {
    if v >= -9223372036854775808.0 && v < 9223372036854775808.0 { return Ok(v as i64) }
    throw(format!("When rounding{como} the real value {}, the result cannot be represented in an integer.", ftoa::double(x)))
}
pub fn Melder_ifloor(x: f64) -> R<i64> { a_entero(x, floor(x), " down") }
pub fn Melder_iceiling(x: f64) -> R<i64> { a_entero(x, x.ceil(), " up") }
pub fn Melder_iround(x: f64) -> R<i64> { a_entero(x, floor(x + 0.5), "") }
