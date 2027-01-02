// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/NMF.cpp: factorización en matrices no negativas (David Weenink 2019-2023). Copia de praat-algoritmos que además da el informe de cada vuelta (`info`).
use praat_algoritmos::comun::*;
use crate::comun::{d, MelderInfo_writeLine};
use super::alg::{NMF_createFromGeneralMatrix, NMF_initializeFactorization, NMF_synthesize, MATgetDivergence_ItakuraSaito};
use praat_numeros::{num2::*, svd::*, *};
use praat_objetos::{clases::{NMF, Matrix}, enums::kNMF_Initialization};
type MAT = praat_numeros::MAT;

fn MATmakeElementsNonNegative(m: &mut MAT, strategy: i32) { for x in &mut m.cells { if *x < 0.0 { *x = if strategy == 0 { 0.0 } else { x.abs() } } } }
fn getMaximumChange(m: &MAT, mut m0: MAT, sqrteps: f64) -> R<f64> {
    let extremo = |m: &MAT| -> R<f64> { Ok(max(NUMmin_e_MAT(m)?.abs(), NUMmax_e_MAT(m)?.abs())) };
    let extremum1 = extremo(&m0)?;
    for (a, b) in m0.cells.iter_mut().zip(&m.cells) { *a -= b }
    Ok(extremo(&m0)? / (sqrteps + extremum1))
}
fn update(m0: &MAT, numer: &MAT, denom: &MAT, zeroThreshold: f64, maximum: f64) -> MAT {
    let divByZeroAvoidance = 1e-09 * if maximum < 1.0 { maximum } else { 1.0 };
    let mut m = m0.clone();
    for (i, x) in m.cells.iter_mut().enumerate() {
        *x = if *x == 0.0 || numer.cells[i] == 0.0 { 0.0 } else { let u = *x * (numer.cells[i] / (denom.cells[i] + divByZeroAvoidance)); if u < zeroThreshold { 0.0 } else { u } }
    }
    m
}
fn tamaños(me: &NMF, data: &MAT) -> R<()> {
    require(me.numberOfColumns == data.ncol as integer, || "The number of columns should be equal.".into())?;
    require(me.numberOfRows == data.nrow as integer, || "The number of rows should be equal.".into())
}
/// Decide si se para, con la distancia calculada a partir de las trazas.
struct Parada { traceDtD: f64, sqrteps: f64, dnorm0: f64, celdas: f64, changeTolerance: f64, approximationTolerance: f64, info: bool }
impl Parada {
    fn nueva(data: &MAT, changeTolerance: f64, approximationTolerance: f64, info: bool) -> Self {
        Parada { traceDtD: NUMtrace2(&transpose_MAT(data), data), sqrteps: NUMfpp_eps.sqrt(), dnorm0: 0.0, celdas: (data.nrow * data.ncol) as f64, changeTolerance, approximationTolerance, info }
    }
    fn convergence(&mut self, me: &NMF, iter: integer, productFtD: &MAT, productFtF: &MAT, productWWt: &MAT, features0: MAT, weights0: MAT) -> R<bool> {
        let traceWtFtD = NUMtrace2(&transpose_MAT(&me.weights), productFtD);
        let traceWtFtFW = NUMtrace2(productFtF, productWWt);
        let distance = max(fma(-2.0, traceWtFtD, self.traceDtD) + traceWtFtFW, 0.0).sqrt();
        let dnorm = distance / self.celdas;
        let df = getMaximumChange(&me.features, features0, self.sqrteps)?;
        let dw = getMaximumChange(&me.weights, weights0, self.sqrteps)?;
        let c = iter > 1 && (max(df, dw) < self.changeTolerance || dnorm < self.dnorm0 * self.approximationTolerance);
        if self.info { MelderInfo_writeLine(&format!("Iteration: {iter}, dnorm: {}, delta: {}", d(dnorm), d(max(df, dw)))) }
        self.dnorm0 = dnorm;
        Ok(c)
    }
}
pub fn NMF_improveFactorization_mu(me: &mut NMF, data: &MAT, maximumNumberOfIterations: integer, changeTolerance: f64, approximationTolerance: f64, info: bool) -> R<()> {
    let nombre = messageName(me);
    (|| {
        tamaños(me, data)?;
        let mut parada = Parada::nueva(data, changeTolerance, approximationTolerance, info);
        let maximum = NUMmax_e_MAT(data)?;
        for iter in 1..=maximumNumberOfIterations {
            let (features0, weights0) = (me.features.clone(), me.weights.clone());
            let ft = transpose_MAT(&features0);
            let productFtD = mul_MAT(&ft, data);
            let productFtF = mul_MAT(&ft, &features0);
            me.weights = update(&weights0, &productFtD, &mul_MAT(&productFtF, &weights0), NUMfpp_eps, maximum);
            let wt = transpose_MAT(&me.weights);
            let productWWt = mul_MAT(&me.weights, &wt);
            me.features = update(&features0, &mul_MAT(data, &wt), &mul_MAT(&features0, &productWWt), NUMfpp_eps, maximum);
            if parada.convergence(me, iter, &productFtD, &productFtF, &productWWt, features0, weights0)? { break }
        }
        Ok(())
    })().context(|| format!("{nombre} factorization cannot be improved."))
}
/// Resuelve m·x = b por mínimos cuadrados, columna a columna.
fn resuelve(m: MAT, b: &MAT) -> R<MAT> {
    let n = m.nrow;
    let mut svd = SVD { tolerance: 0.0, isTransposed: false, numberOfRows: n, numberOfColumns: n, u: m, v: MAT::zero(n, n), d: vec![0.0; n] };
    SVD_compute(&mut svd)?;
    let mut x = MAT::zero(n, b.ncol);
    for j in 1..=b.ncol { for (i, v) in SVD_solve(&svd, &praat_algoritmos::comun::columna(b, j as integer))?.into_iter().enumerate() { x[(i + 1, j)] = v } }
    Ok(x)
}
pub fn NMF_improveFactorization_als(me: &mut NMF, data: &MAT, maximumNumberOfIterations: integer, changeTolerance: f64, approximationTolerance: f64, info: bool) -> R<()> {
    let nombre = messageName(me);
    (|| {
        tamaños(me, data)?;
        let mut parada = Parada::nueva(data, changeTolerance, approximationTolerance, info);
        for iter in 1..=maximumNumberOfIterations {
            let (features0, weights0) = (me.features.clone(), me.weights.clone());
            let ft = transpose_MAT(&features0);
            let (productFtD, productFtF) = (mul_MAT(&ft, data), mul_MAT(&ft, &features0));
            me.weights = resuelve(productFtF.clone(), &productFtD)?;
            MATmakeElementsNonNegative(&mut me.weights, 0);
            let productWDt = mul_MAT(&me.weights, &transpose_MAT(data));
            let productWWt = mul_MAT(&me.weights, &transpose_MAT(&me.weights));
            me.features = transpose_MAT(&resuelve(productWWt.clone(), &productWDt)?);
            if parada.convergence(me, iter, &productFtD, &productFtF, &productWWt, features0, weights0)? { break }
        }
        Ok(())
    })().context(|| format!("{nombre} ALS factorization cannot be improved."))
}
pub fn NMF_improveFactorization_is(me: &mut NMF, data: &MAT, maximumNumberOfIterations: integer, changeTolerance: f64, approximationTolerance: f64, info: bool) -> R<()> {
    let nombre = messageName(me);
    (|| {
        tamaños(me, data)?;
        require(!NUMhasZeroElement(data), || "The data matrix should not have cells that are zero.".into())?;
        let mut fw = mul_MAT(&me.features, &me.weights);
        let mut divergence = MATgetDivergence_ItakuraSaito(data, &fw);
        let divergence0 = divergence;
        if info { MelderInfo_writeLine(&format!("Iteration: 0 divergence: {} delta: {}", d(divergence), d(divergence))) }
        for iter in 1..=maximumNumberOfIterations {
            for kf in 1..=me.numberOfFeatures as usize {
                let ponColumna = |me: &mut NMF, c: &[f64]| for (i, x) in c.iter().enumerate() { me.features[(i + 1, kf)] = *x };
                let col = praat_algoritmos::comun::columna(&me.features, kf as integer);
                let mut fcol_x_wrow = outer_MAT(&col, me.weights.row(kf));
                let mut vk = MAT::zero(data.nrow, data.ncol);
                for (i, v) in vk.cells.iter_mut().enumerate() {
                    let f = fcol_x_wrow.cells[i];
                    let gk = f / fw.cells[i];
                    *v = fma(gk * gk, data.cells[i], (1.0 - gk) * f);
                }
                let inverso = |v: &[f64], n: integer| -> VEC { let s = 1.0 / n as f64; v.iter().map(|x| s / x).collect() };
                let w = mul_VEC_vm(&inverso(&col, me.numberOfRows), &vk);
                me.weights.row_mut(kf).copy_from_slice(&w);
                let mut col = mul_VEC_mv(&vk, &inverso(&w, me.numberOfColumns));
                let norma = NUMnorm(&col, 2.0);
                col.iter_mut().for_each(|x| *x /= norma);
                ponColumna(me, &col);
                me.weights.row_mut(kf).iter_mut().for_each(|x| *x *= norma);
                for (a, b) in fw.cells.iter_mut().zip(&fcol_x_wrow.cells) { *a -= b }
                fcol_x_wrow = outer_MAT(&col, me.weights.row(kf));
                for (a, b) in fw.cells.iter_mut().zip(&fcol_x_wrow.cells) { *a += b }
            }
            let actual = MATgetDivergence_ItakuraSaito(data, &fw);
            let delta = divergence - actual;
            divergence = actual;
            if info { MelderInfo_writeLine(&format!("Iteration: {iter} divergence: {} delta: {}", d(actual), d(delta))) }
            if iter > 1 && (delta.abs() < changeTolerance || actual < divergence0 * approximationTolerance) { break }
        }
        Ok(())
    })().context(|| format!("{nombre} IS factorization cannot be improved."))
}
// dwtools/Matrix_and_NMF.cpp
pub type Mejora = fn(&mut NMF, &MAT, integer, f64, f64, bool) -> R<()>;
fn mismo_tamaño(me: &NMF, thee: &Matrix) -> R<()> {
    require(me.numberOfRows == thee.ny && me.numberOfColumns == thee.nx, || "The dimensions of the NMF and the Matrix must match.".into())
}
/// dwtools/Matrix_and_NMF.cpp. No la llama nadie: la orden de Praat va directa a `NMF_improveFactorization_mu`.
pub fn NMF_Matrix_improveFactorization_mu(me: &mut NMF, thee: &Matrix, vueltas: integer, tolx: f64, told: f64, info: bool) -> R<()> {
    mismo_tamaño(me, thee)?;
    NMF_improveFactorization_mu(me, &thee.z, vueltas, tolx, told, info)
}
/// dwtools/Matrix_and_NMF.cpp. No la llama nadie.
pub fn NMF_Matrix_improveFactorization_als(me: &mut NMF, thee: &Matrix, vueltas: integer, tolx: f64, told: f64, info: bool) -> R<()> {
    mismo_tamaño(me, thee)?;
    NMF_improveFactorization_als(me, &thee.z, vueltas, tolx, told, info)
}
/// dwtools/Matrix_and_NMF.cpp. No la llama nadie.
pub fn NMF_Matrix_improveFactorization_is(me: &mut NMF, thee: &Matrix, vueltas: integer, tolx: f64, told: f64, info: bool) -> R<()> {
    mismo_tamaño(me, thee)?;
    NMF_improveFactorization_is(me, &thee.z, vueltas, tolx, told, info)
}
fn crea(me: &Matrix, n: integer, vueltas: integer, tolx: f64, told: f64, m: kNMF_Initialization, info: bool, mejora: Mejora) -> R<NMF> {
    (|| { let mut thee = NMF_createFromGeneralMatrix(&me.z, n)?; NMF_initializeFactorization(&mut thee, &me.z, m)?; mejora(&mut thee, &me.z, vueltas, tolx, told, info)?; Ok(thee) })().context(|| format!("{}: NMF cannot be created.", messageName(me)))
}
pub fn Matrix_to_NMF_mu(me: &Matrix, n: i64, vueltas: i64, tolx: f64, told: f64, m: kNMF_Initialization, info: bool) -> R<NMF> { crea(me, n, vueltas, tolx, told, m, info, NMF_improveFactorization_mu) }
pub fn Matrix_to_NMF_als(me: &Matrix, n: i64, vueltas: i64, tolx: f64, told: f64, m: kNMF_Initialization, info: bool) -> R<NMF> { crea(me, n, vueltas, tolx, told, m, info, NMF_improveFactorization_als) }
pub fn Matrix_to_NMF_is(me: &Matrix, n: i64, vueltas: i64, tolx: f64, told: f64, m: kNMF_Initialization, info: bool) -> R<NMF> { crea(me, n, vueltas, tolx, told, m, info, NMF_improveFactorization_is) }
