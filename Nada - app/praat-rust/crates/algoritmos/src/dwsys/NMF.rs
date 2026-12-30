// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/NMF.cpp: factorización en matrices no negativas (David Weenink 2019-2023). El informe de cada vuelta (`info`) se deja fuera.
use crate::comun::*;
use praat_numeros::{num2::*, svd::*, *};
use praat_objetos::{clases::NMF, enums::kNMF_Initialization};
type MAT = praat_numeros::MAT;

pub fn MATgetDivergence_ItakuraSaito(reference: &MAT, x: &MAT) -> f64 {
    let mut divergence = 0.0;
    for (r, x) in reference.cells.iter().zip(&x.cells) {
        if *r == 0.0 { return undefined }
        divergence += x / r - (x / r).ln() - 1.0;
    }
    divergence
}
pub fn NMF_create(numberOfRows: integer, numberOfColumns: integer, numberOfFeatures: integer) -> NMF {
    let (r, c, f) = (numberOfRows as usize, numberOfColumns as usize, numberOfFeatures as usize);
    NMF { numberOfRows, numberOfColumns, numberOfFeatures, features: MAT::zero(r, f), weights: MAT::zero(f, c), ..Default::default() }
}
fn MATmakeElementsNonNegative(m: &mut MAT, strategy: i32) { for x in &mut m.cells { if *x < 0.0 { *x = if strategy == 0 { 0.0 } else { x.abs() } } } }
fn NMF_initializeFactorization_svd(me: &mut NMF, data: &MAT) -> R<()> {
    let mut thee = SVD_createFromGeneralMatrix(data).context(|| format!("{}: cpuld not initialize by svd method.", messageName(me)))?;
    if thee.isTransposed && data.nrow != data.ncol { return throw("NMF: con más columnas que filas no se puede empezar por la SVD (Praat se detiene aquí).") }
    MATmakeElementsNonNegative(&mut thee.u, 1);
    MATmakeElementsNonNegative(&mut thee.v, 1);
    me.features = columnas(&thee.u, 1, me.numberOfFeatures);
    for i in 1..=me.numberOfFeatures as usize { for (w, v) in me.weights.row_mut(i).iter_mut().zip(thee.v.row(i)) { *w = thee.d[i - 1] * v } }
    Ok(())
}
pub fn NMF_initializeFactorization(me: &mut NMF, data: &MAT, initializationMethod: kNMF_Initialization) -> R<()> {
    if initializationMethod != kNMF_Initialization::RANDOM_UNIFORM { return NMF_initializeFactorization_svd(me, data) }
    for x in me.features.cells.iter_mut().chain(&mut me.weights.cells) { *x = numrandom::NUMrandomUniform(0.0, 1.0) }
    Ok(())
}
pub fn NMF_createFromGeneralMatrix(m: &MAT, numberOfFeatures: integer) -> R<NMF> {
    require(NUMisNonNegative_MAT(m), || "No matrix elements should be negative.".into())
        .and_then(|_| require(numberOfFeatures <= m.ncol as integer, || "The number of features should not exceed the number of columns.".into()))
        .context(|| "NMF cannot be created.".into())?;
    Ok(NMF_create(m.nrow as integer, m.ncol as integer, numberOfFeatures))
}
fn dimensiones(me: &NMF, data: &MAT) -> R<()> { require(data.nrow as integer == me.numberOfRows && data.ncol as integer == me.numberOfColumns, || "Dimensions should match.".into()) }
pub fn NMF_getEuclideanDistance(me: &NMF, data: &MAT) -> R<f64> {
    dimensiones(me, data)?;
    let mut s = NMF_synthesize(me);
    for (x, d) in s.cells.iter_mut().zip(&data.cells) { *x -= d }
    Ok(NUMnorm_MAT(&s, 2.0))
}
pub fn NMF_getItakuraSaitoDivergence(me: &NMF, data: &MAT) -> R<f64> { dimensiones(me, data)?; Ok(MATgetDivergence_ItakuraSaito(data, &NMF_synthesize(me))) }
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
struct Parada { traceDtD: f64, sqrteps: f64, dnorm0: f64, celdas: f64, changeTolerance: f64, approximationTolerance: f64 }
impl Parada {
    fn nueva(data: &MAT, changeTolerance: f64, approximationTolerance: f64) -> Self {
        Parada { traceDtD: NUMtrace2(&transpose_MAT(data), data), sqrteps: NUMfpp_eps.sqrt(), dnorm0: 0.0, celdas: (data.nrow * data.ncol) as f64, changeTolerance, approximationTolerance }
    }
    fn convergence(&mut self, me: &NMF, iter: integer, productFtD: &MAT, productFtF: &MAT, productWWt: &MAT, features0: MAT, weights0: MAT) -> R<bool> {
        let traceWtFtD = NUMtrace2(&transpose_MAT(&me.weights), productFtD);
        let traceWtFtFW = NUMtrace2(productFtF, productWWt);
        let distance = max(fma(-2.0, traceWtFtD, self.traceDtD) + traceWtFtFW, 0.0).sqrt();
        let dnorm = distance / self.celdas;
        let df = getMaximumChange(&me.features, features0, self.sqrteps)?;
        let dw = getMaximumChange(&me.weights, weights0, self.sqrteps)?;
        let c = iter > 1 && (max(df, dw) < self.changeTolerance || dnorm < self.dnorm0 * self.approximationTolerance);
        self.dnorm0 = dnorm;
        Ok(c)
    }
}
pub fn NMF_improveFactorization_mu(me: &mut NMF, data: &MAT, maximumNumberOfIterations: integer, changeTolerance: f64, approximationTolerance: f64) -> R<()> {
    let nombre = messageName(me);
    (|| {
        tamaños(me, data)?;
        let mut parada = Parada::nueva(data, changeTolerance, approximationTolerance);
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
    for j in 1..=b.ncol { for (i, v) in SVD_solve(&svd, &crate::comun::columna(b, j as integer))?.into_iter().enumerate() { x[(i + 1, j)] = v } }
    Ok(x)
}
pub fn NMF_improveFactorization_als(me: &mut NMF, data: &MAT, maximumNumberOfIterations: integer, changeTolerance: f64, approximationTolerance: f64) -> R<()> {
    let nombre = messageName(me);
    (|| {
        tamaños(me, data)?;
        let mut parada = Parada::nueva(data, changeTolerance, approximationTolerance);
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
pub fn NMF_improveFactorization_is(me: &mut NMF, data: &MAT, maximumNumberOfIterations: integer, changeTolerance: f64, approximationTolerance: f64) -> R<()> {
    let nombre = messageName(me);
    (|| {
        tamaños(me, data)?;
        require(!NUMhasZeroElement(data), || "The data matrix should not have cells that are zero.".into())?;
        let mut fw = mul_MAT(&me.features, &me.weights);
        let mut divergence = MATgetDivergence_ItakuraSaito(data, &fw);
        let divergence0 = divergence;
        for iter in 1..=maximumNumberOfIterations {
            for kf in 1..=me.numberOfFeatures as usize {
                let ponColumna = |me: &mut NMF, c: &[f64]| for (i, x) in c.iter().enumerate() { me.features[(i + 1, kf)] = *x };
                let col = crate::comun::columna(&me.features, kf as integer);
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
            if iter > 1 && (delta.abs() < changeTolerance || actual < divergence0 * approximationTolerance) { break }
        }
        Ok(())
    })().context(|| format!("{nombre} IS factorization cannot be improved."))
}
pub fn NMF_synthesize(me: &NMF) -> MAT { mul_MAT(&me.features, &me.weights) }
