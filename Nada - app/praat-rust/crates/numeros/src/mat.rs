// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/MAT.cpp y MAT.h (Paul Boersma, David Weenink). En Windows no hay Metal ni OpenCL: esas variantes son mul_MAT.
use crate::cmath::*;
use crate::kar::*;
use crate::num::*;
use crate::sort::NUMsortTogether;
use crate::str32::*;
use crate::vec::*;
use praat_melder::{ftoa, throw, R};

fn hace(nrow: usize, ncol: usize, mut f: impl FnMut(usize, usize) -> f64) -> MAT {
    let mut m = MAT::zero(nrow, ncol);
    for r in 1..=nrow { for c in 1..=ncol { m[(r, c)] = f(r, c) } }
    m
}
pub fn transpose_MAT(x: &MAT) -> MAT { hace(x.ncol, x.nrow, |r, c| x[(c, r)]) }
pub fn identity_MAT(n: i64) -> MAT { hace(n as usize, n as usize, |r, c| (r == c) as u8 as f64) }
pub fn centreEachColumn_MAT_inout(x: &mut MAT) {
    let medias = columnMeans_VEC(x);
    for r in 1..=x.nrow { for (v, m) in x.row_mut(r).iter_mut().zip(&medias) { *v -= m } }
}
pub fn centreEachRow_MAT_inout(x: &mut MAT) { for r in 1..=x.nrow { centre_VEC_inout(x.row_mut(r)); } }
pub fn doubleCentre_MAT_inout(x: &mut MAT) {
    centreEachRow_MAT_inout(x);
    centreEachColumn_MAT_inout(x);
}
/// xᵀ·x con sumas corrientes de f64.
pub fn mtm_MAT(x: &MAT) -> MAT {
    let n = x.ncol;
    let mut t = MAT::zero(n, n);
    for k in 1..=x.nrow {
        let fila = x.row(k);
        for r in 0..n {
            for (d, v) in t.row_mut(r + 1)[r..].iter_mut().zip(&fila[r..]) { *d = fma(fila[r], *v, *d) }
        }
    }
    for r in 2..=n { for c in 1..r { t[(r, c)] = t[(c, r)] } }
    t
}
/// Suma por parejas en 80 bits. Todas las variantes de Praat dan lo mismo.
pub fn mul_MAT(x: &MAT, y: &MAT) -> MAT { hace(x.nrow, y.ncol, |r, c| inner(fila(x, r), columna(y, c))) }
pub fn _mul_allowAllocation_MAT_out(x: &MAT, y: &MAT) -> MAT { mul_MAT(x, y) }
pub fn mul_allowAllocation_MAT(x: &MAT, y: &MAT) -> MAT { mul_MAT(x, y) }
pub fn mul_forceAllocation_MAT(x: &MAT, y: &MAT) -> MAT { mul_MAT(x, y) }
pub fn MATmul_forceMetal_(x: &MAT, y: &MAT) -> MAT { mul_MAT(x, y) }
pub fn MATmul_forceOpenCL_(x: &MAT, y: &MAT) -> MAT { mul_MAT(x, y) }
/// Sumas corrientes de f64, por filas.
pub fn mul_fast_MAT(x: &MAT, y: &MAT) -> MAT {
    let mut t = MAT::zero(x.nrow, y.ncol);
    for r in 1..=x.nrow {
        for i in 1..=x.ncol {
            let xcell = x[(r, i)];
            for (d, v) in t.row_mut(r).iter_mut().zip(y.row(i)) { *d = fma(xcell, *v, *d) }
        }
    }
    t
}
pub fn outer_MAT(x: &[f64], y: &[f64]) -> MAT { hace(x.len(), y.len(), |r, c| x[r - 1] * y[c - 1]) }
/// Fila 1: posiciones de los máximos; fila 2: alturas.
pub fn peaks_MAT(x: &[f64], includeEdges: bool, interpolate: i64, sortByHeight: bool) -> MAT {
    let n = x.len();
    let includeEdges = includeEdges && n >= 2;
    let (mut sitios, mut alturas) = (Vec::new(), Vec::new());
    let mut pon = |a, b| { sitios.push(a); alturas.push(b) };
    if includeEdges && x[0] > x[1] { pon(1.0, x[0]) }
    for i in 1..n.saturating_sub(1) {
        let (a, b, c) = (x[i - 1], x[i], x[i + 1]);
        if b > a && b >= c {
            if interpolate != 0 {
                let dy = 0.5 * (c - a);
                let d2y = (b - a) + (b - c);
                pon((i + 1) as f64 + dy / d2y, fma(0.5 * dy, dy / d2y, b));
            } else {
                pon((i + 1) as f64, b);
            }
        }
    }
    if includeEdges && x[n - 1] > x[n - 2] { pon(n as f64, x[n - 1]) }
    if sortByHeight {
        for v in &mut alturas { *v *= -1.0 }
        NUMsortTogether(&mut alturas, &mut sitios);
        for v in &mut alturas { *v *= -1.0 }
    }
    let mut m = MAT::zero(2, sitios.len());
    m.row_mut(1).copy_from_slice(&sitios);
    m.row_mut(2).copy_from_slice(&alturas);
    m
}
pub fn power_MAT(mat: &MAT, power: f64) -> R<MAT> {
    let mut m = MAT::zero(mat.nrow, mat.ncol);
    m.cells = power_VEC(&mat.cells, power)?;
    Ok(m)
}
/// El número de columnas es el de trozos de la primera línea.
pub fn splitByLinesAndWhitespace_MAT(string: &str) -> R<MAT> {
    let t = a32(string);
    let mut ncol = 0;
    let mut p = 0;
    let mut dentro = false;
    while t[p] != 0 && !Melder_isVerticalSpace(t[p]) {
        let tinta = !Melder_isHorizontalSpace(t[p]);
        if tinta && !dentro { ncol += 1 }
        dentro = tinta;
        p += 1;
    }
    if ncol == 0 { return Ok(MAT::zero(0, 0)) }
    let celdas = trozos(&t);
    if celdas.is_empty() || celdas.len() % ncol != 0 {
        return throw(format!("The number of cells ({}) is not a multiple of the number of columns ({ncol}).", celdas.len()));
    }
    let mut m = MAT::zero(celdas.len() / ncol, ncol);
    for (d, &(a, b)) in m.cells.iter_mut().zip(&celdas) { *d = ftoa::atof(&de32(&t[a..b])) }
    Ok(m)
}
/// Valores absolutos de una matriz.
pub fn abs_MAT(x: &MAT) -> MAT { hace(x.nrow, x.ncol, |r, c| fabs(x[(r, c)])) }
pub fn neg_MAT(x: &MAT) -> MAT { hace(x.nrow, x.ncol, |r, c| -x[(r, c)]) }
pub fn sin_MAT_inout(x: &mut MAT) { x.cells.iter_mut().for_each(|v| *v = sin(*v)) }
/// number − x
pub fn subtractReversed_MAT_inout(x: &mut MAT, number: f64) { x.cells.iter_mut().for_each(|v| *v = number - *v) }
pub fn randomGauss_MAT(nrow: usize, ncol: usize, mu: f64, sigma: f64) -> MAT { hace(nrow, ncol, |_, _| crate::numrandom::NUMrandomGauss(mu, sigma)) }
pub fn randomUniform_MAT(nrow: usize, ncol: usize, lowest: f64, highest: f64) -> MAT { hace(nrow, ncol, |_, _| crate::numrandom::NUMrandomUniform(lowest, highest)) }
