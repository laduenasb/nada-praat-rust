// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/VEC.cpp y VEC.h (Paul Boersma).
use crate::cmath::*;
use crate::kar::*;
use crate::largo::Largo;
use crate::num::*;
use crate::numrandom::*;
use crate::str32::*;
use praat_melder::{ftoa, throw, R};

/// Tamaño de un vector o matriz nuevos; uno negativo sería un fallo interno en Praat.
fn genera(n: i64, f: impl FnMut(i64) -> f64) -> VEC { (1..=n).map(f).collect() }

pub fn to_VEC(to: f64) -> R<VEC> { Ok(genera(Melder_ifloor(to)?, |i| i as f64)) }
pub fn from_to_VEC(from: f64, to: f64) -> R<VEC> { Ok(genera(Melder_ifloor(to - from + 1.0)?, |i| from + (i - 1) as f64)) }
pub fn from_to_by_VEC(from: f64, to: f64, by: f64) -> R<VEC> {
    if by == 0.0 { return throw("from_to_by#: cannot have a step (“by”) of zero.") }
    Ok(genera(Melder_ifloor((to - from) / by + 1.0)?, |i| fma((i - 1) as f64, by, from)))
}
pub fn from_to_count_VEC(from: f64, to: f64, count: i64) -> R<VEC> {
    if count < 2 { return throw("from_to_count#: cannot have fewer than two elements.") }
    let by = (to - from) / (count - 1) as f64;
    Ok(genera(count, |i| if i == count { to } else { fma((i - 1) as f64, by, from) }))
}
pub fn between_by_VEC(from: f64, to: f64, by: f64) -> R<VEC> {
    if by == 0.0 { return throw("between_by#: cannot have a step (“by”) of zero.") }
    let n = Melder_ifloor((to - from) / by + 1.0)?;
    let spaceNeeded = (n - 1) as f64 * by;
    let spaceOnEdges = (to - from) - spaceNeeded;
    let first = fma(0.5, spaceOnEdges, from);
    Ok(genera(n, |i| fma((i - 1) as f64, by, first)))
}
pub fn between_count_VEC(from: f64, to: f64, count: i64) -> R<VEC> {
    if count < 0 { return throw("between_count#: cannot have fewer than zero elements.") }
    let by = (to - from) / count as f64;
    Ok(genera(count, |i| fma(i as f64 - 0.5, by, from)))
}
pub fn to_INTVEC(to: i64) -> INTVEC { (1..=to).collect() }
pub fn from_to_INTVEC(from: i64, to: i64) -> INTVEC { (from..=to).collect() }
pub fn from_to_by_INTVEC(from: i64, to: i64, by: i64) -> R<INTVEC> {
    if by == 0 { return throw("from_to_by#: cannot have a step (“by”) of zero.") }
    Ok((0..=(to - from) / by).map(|i| from + i * by).collect())
}
pub fn from_to_count_INTVEC(from: i64, to: i64, count: i64) -> R<INTVEC> {
    if count < 2 { return throw("from_to_count#: cannot have fewer than two elements.") }
    let by = (to - from) / (count - 1);
    Ok((1..=count).map(|i| if i == count { to } else { from + (i - 1) * by }).collect())
}

/// Vector por matriz: sumas corrientes de f64, por columnas.
pub fn mul_VEC_vm(vec: &[f64], mat: &MAT) -> VEC {
    let mut r = vec![0.0; mat.ncol];
    for (irow, v) in vec.iter().enumerate() {
        for (t, m) in r.iter_mut().zip(mat.row(irow + 1)) { *t = fma(*v, *m, *t) }
    }
    r
}
/// Matriz por vector: con NUMinner.
pub fn mul_VEC_mv(mat: &MAT, vec: &[f64]) -> VEC { (1..=mat.nrow).map(|i| NUMinner(mat.row(i), vec)).collect() }
pub fn power_VEC(vec: &[f64], power: f64) -> R<VEC> {
    if power == 2.0 { return Ok(vec.iter().map(|x| x * x).collect()) }
    if power < 0.0 && vec.contains(&0.0) { return throw("Cannot raise zero to a negative power.") }
    Ok(vec.iter().map(|&x| if power == -1.0 { 1.0 / x } else if power == -2.0 { 1.0 / (x * x) } else { pow(x, power) }).collect())
}
/// do_softmax_VEC de sys/Formula.cpp.
pub fn softmax_VEC(x: &[f64]) -> VEC {
    let maximum = x.iter().fold(-1e308, |m, &v| if v > m { v } else { m });
    let mut r: VEC = x.iter().map(|v| exp(v - maximum)).collect();
    let mut sum = Largo::from(0.0);
    for v in &r { sum += Largo::from(*v) }
    for v in &mut r { *v /= sum.f64() }
    r
}
pub fn splitByWhitespace_VEC(string: &str) -> VEC {
    let t = a32(string);
    trozos(&t).iter().map(|&(a, b)| ftoa::atof(&de32(&t[a..b]))).collect()
}
pub fn splitByWhitespaceWithRanges_INTVEC(ranges: &str) -> R<INTVEC> {
    let t = a32(ranges);
    let mut elements = Vec::new();
    let mut previousElement = 0;
    let mut p = 0;
    let numero = |p: usize| Melder_isAsciiDecimalNumber(t[p]) || t[p] == '-' as u32 && Melder_isAsciiDecimalNumber(t[p + 1]);
    let lee = |p: &mut usize| {
        let a = *p;
        *p += 1;
        while Melder_isAsciiDecimalNumber(t[*p]) { *p += 1 }
        ftoa::atoi(&de32(&t[a..*p]))
    };
    loop {
        Melder_skipHorizontalSpace(&t, &mut p);
        if t[p] == 0 { return Ok(elements) }
        if numero(p) {
            previousElement = lee(&mut p);
            elements.push(previousElement);
        } else if t[p] == ':' as u32 {
            if previousElement == 0 { return throw("The range should not start with a colon.") }
            p += 1;
            Melder_skipHorizontalSpace(&t, &mut p);
            if t[p] == 0 { return throw("The range should not end with a colon.") }
            if !numero(p) { return throw("End of range should be a whole number.") }
            let currentElement = lee(&mut p);
            if currentElement > previousElement {
                elements.extend(previousElement + 1..=currentElement);
            } else {
                elements.extend((currentElement..previousElement).rev());
            }
            previousElement = currentElement;
        } else {
            return throw("Start of range should be a whole number.");
        }
    }
}
pub fn cast_VEC(intvec: &[i64]) -> VEC { intvec.iter().map(|&i| i as f64).collect() }
pub fn ifloor_INTVEC(vec: &[f64]) -> R<INTVEC> { vec.iter().map(|&x| Melder_ifloor(x)).collect() }
pub fn iround_INTVEC(vec: &[f64]) -> R<INTVEC> { vec.iter().map(|&x| Melder_iround(x)).collect() }
pub fn iceiling_INTVEC(vec: &[f64]) -> R<INTVEC> { vec.iter().map(|&x| Melder_iceiling(x)).collect() }

pub fn abs_VEC(vec: &[f64]) -> VEC { vec.iter().map(|x| fabs(*x)).collect() }
pub fn neg_VEC(vec: &[f64]) -> VEC { vec.iter().map(|x| -x).collect() }
pub fn sin_VEC(vec: &[f64]) -> VEC { vec.iter().map(|x| sin(*x)).collect() }
pub fn centre_VEC_inout(x: &mut [f64]) -> f64 {
    let xmean = NUMmean(x);
    for v in x { *v -= xmean }
    xmean
}
pub fn column_VEC(source: &MAT, columnNumber: i64) -> VEC { columna(source, columnNumber as usize).vec() }
pub fn columnMeans_VEC(x: &MAT) -> VEC { (1..=x.ncol).map(|i| mean(columna(x, i))).collect() }
pub fn columnSums_VEC(x: &MAT) -> VEC { (1..=x.ncol).map(|i| sum_longdouble(columna(x, i)).f64()).collect() }
pub fn rowSums_VEC(x: &MAT) -> VEC { (1..=x.nrow).map(|i| NUMsum(x.row(i))).collect() }
pub fn rowInners_VEC(x: &MAT, y: &MAT) -> VEC { (1..=x.nrow).map(|i| NUMinner(x.row(i), y.row(i))).collect() }
pub fn randomGauss_VEC(size: i64, mu: f64, sigma: f64) -> VEC { genera(size, |_| NUMrandomGauss(mu, sigma)) }
pub fn randomUniform_VEC(size: i64, lowest: f64, highest: f64) -> VEC { genera(size, |_| NUMrandomUniform(lowest, highest)) }
fn a_pares(x: &[f64], y: &[f64], f: impl Fn(f64, f64) -> f64) -> VEC { assert_eq!(x.len(), y.len()); x.iter().zip(y).map(|(x, y)| f(*x, *y)).collect() }
pub fn add_VEC(x: &[f64], y: &[f64]) -> VEC { a_pares(x, y, |x, y| x + y) }
pub fn subtract_VEC(x: &[f64], y: &[f64]) -> VEC { a_pares(x, y, |x, y| x - y) }
pub fn multiply_VEC(x: &[f64], y: &[f64]) -> VEC { a_pares(x, y, |x, y| x * y) }
