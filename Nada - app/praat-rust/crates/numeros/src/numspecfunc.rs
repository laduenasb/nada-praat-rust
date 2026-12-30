// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/NUMspecfunc.cpp (Paul Boersma, David Weenink) y las distribuciones de dwsys/NUM2.cpp (David Weenink).
use crate::cmath::*;
use crate::gsl::*;
use crate::largo::Largo;
use crate::nummath::{NUMpi, NUMsqrt1_2};
use praat_melder::{throw, R};

/// `NUMfpp -> eps`: dlamch ("Epsilon").
pub const NUMfpp_eps: f64 = 1.1102230246251565e-16;

fn bien((v, estado): Sf) -> f64 { if estado == GSL_SUCCESS { v } else { undefined } }
fn entero32(n: i64) -> i32 { n as i32 }

pub fn NUMlnGamma(x: f64) -> f64 { bien(gsl_sf_lngamma_e(x)) }
pub fn NUMbeta(z: f64, w: f64) -> f64 {
    if z <= 0.0 || w <= 0.0 { return undefined }
    exp(NUMlnGamma(z) + NUMlnGamma(w) - NUMlnGamma(z + w))
}
pub fn NUMbeta2(z: f64, w: f64) -> f64 { bien(gsl_sf_beta_e(z, w)) }
pub fn NUMlnBeta(a: f64, b: f64) -> f64 { bien(gsl_sf_lnbeta_e(a, b)) }
/// Donde Praat se cierra (Melder_crash), aquí hay un error con el mismo texto.
pub fn NUMincompleteBeta(a: f64, b: f64, x: f64) -> R<f64> {
    match gsl_sf_beta_inc_e(a, b, x) {
        Some((v, GSL_SUCCESS | GSL_EUNDRFLW | GSL_EMAXITER)) => Ok(v),
        Some((_, estado)) => throw(format!("NUMincompleteBeta status {estado}")),
        None => throw("Pendiente de traducir: gsl_sf_hyperg_2F1_e (beta incompleta con a o b no positivos)"),
    }
}
pub fn NUMbinomialP(p: f64, k: f64, n: f64) -> R<f64> {
    if p < 0.0 || p > 1.0 || n <= 0.0 || k < 0.0 || k > n { return Ok(undefined) }
    if k == n { return Ok(1.0) }
    let binomialQ = NUMincompleteBeta(k + 1.0, n - k, p)?;
    Ok(if isundef(binomialQ) { undefined } else { 1.0 - binomialQ })
}
pub fn NUMbinomialQ(p: f64, k: f64, n: f64) -> R<f64> {
    if p < 0.0 || p > 1.0 || n <= 0.0 || k < 0.0 || k > n { return Ok(undefined) }
    if k == 0.0 { return Ok(1.0) }
    NUMincompleteBeta(k, n - k + 1.0, p)
}
pub fn NUMinvBinomialP(p: f64, k: f64, n: f64) -> R<f64> {
    if p < 0.0 || p > 1.0 || n <= 0.0 || k < 0.0 || k > n { return Ok(undefined) }
    if k == n { return Ok(1.0) }
    NUMridders(|x| Ok(NUMbinomialP(x, k, n)? - p), 0.0, 1.0)
}
pub fn NUMinvBinomialQ(p: f64, k: f64, n: f64) -> R<f64> {
    if p < 0.0 || p > 1.0 || n <= 0.0 || k < 0.0 || k > n { return Ok(undefined) }
    if k == 0.0 { return Ok(0.0) }
    NUMridders(|x| Ok(NUMbinomialQ(x, k, n)? - p), 0.0, 1.0)
}

pub fn NUMbessel_i0_f(x: f64) -> f64 {
    if x < 0.0 { return NUMbessel_i0_f(-x) }
    if x < 3.75 {
        let t = x / 3.75;
        let t = t * t;
        return fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, 0.0045813, 0.0360768), 0.2659732), 1.2067492), 3.0899424), 3.5156229), 1.0);
    }
    let t = 3.75 / x;
    exp(x) / sqrt(x) * fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, 0.00392377, -0.01647633), 0.02635537), -0.02057706), 0.00916281), -0.00157565), 0.00225319), 0.01328592), 0.39894228)
}
pub fn NUMbessel_i1_f(x: f64) -> f64 {
    if x < 0.0 { return -NUMbessel_i1_f(-x) }
    if x < 3.75 {
        let t = x / 3.75;
        let t = t * t;
        return x * fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, 0.00032411, 0.00301532), 0.02658733), 0.15084934), 0.51498869), 0.87890594), 0.5);
    }
    let t = 3.75 / x;
    exp(x) / sqrt(x) * fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, -0.00420059, 0.01787654), -0.02895312), 0.02282967), -0.01031555), 0.00163801), -0.00362018), -0.03988024), 0.39894228)
}
pub fn NUMbesselI(n: i64, x: f64) -> f64 { bien(gsl_sf_bessel_In_e(entero32(n), x)) }
pub fn NUMbessel_k0_f(x: f64) -> f64 {
    if x <= 0.0 { return undefined }
    if x <= 2.0 {
        let x2 = 0.5 * x;
        let t = x2 * x2;
        return fma(-log(x2), NUMbessel_i0_f(x), fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, 0.00000740, 0.00010750), 0.00262698), 0.03488590), 0.23069756), 0.42278420), -0.57721566));
    }
    let t = 2.0 / x;
    exp(-x) / sqrt(x) * fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, 0.00053208, -0.00251540), 0.00587872), -0.01062446), 0.02189568), -0.07832358), 1.25331414)
}
pub fn NUMbessel_k1_f(x: f64) -> f64 {
    if x <= 0.0 { return undefined }
    if x <= 2.0 {
        let x2 = 0.5 * x;
        let t = x2 * x2;
        return fma(log(x2), NUMbessel_i1_f(x), (1.0 / x) * fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, -0.00004686, -0.00110404), -0.01919402), -0.18156897), -0.67278579), 0.15443144), 1.0));
    }
    let t = 2.0 / x;
    exp(-x) / sqrt(x) * fma(t, fma(t, fma(t, fma(t, fma(t, fma(t, -0.00068245, 0.00325614), -0.00780353), 0.01504268), -0.03655620), 0.23498619), 1.25331414)
}
pub fn NUMbesselK_f(n: i64, x: f64) -> f64 {
    let mut besselK_min2 = NUMbessel_k0_f(x);
    if n == 0 { return besselK_min2 }
    let mut besselK_min1 = NUMbessel_k1_f(x);
    let twoByX = 2.0 / x;
    for i in 1..n {
        let besselK = fma(twoByX * i as f64, besselK_min1, besselK_min2);
        besselK_min2 = besselK_min1;
        besselK_min1 = besselK;
    }
    besselK_min1
}
pub fn NUMbesselK(n: i64, x: f64) -> f64 { bien(gsl_sf_bessel_Kn_e(entero32(n), x)) }
pub fn NUMsigmoid(x: f64) -> f64 { if x > 0.0 { 1.0 / (1.0 + exp(-x)) } else { 1.0 - 1.0 / (1.0 + exp(x)) } }
pub fn NUMinvSigmoid(x: f64) -> f64 { if x <= 0.0 || x >= 1.0 { undefined } else { log(x / (1.0 - x)) } }
pub fn NUMerfcc(x: f64) -> f64 { gsl_sf_erfc_e(x) }
pub fn NUMgaussP(z: f64) -> f64 { fma(-0.5, NUMerfcc(NUMsqrt1_2 * z), 1.0) }
pub fn NUMgaussQ(z: f64) -> f64 { 0.5 * NUMerfcc(NUMsqrt1_2 * z) }
pub fn NUMincompleteGammaP(a: f64, x: f64) -> f64 { bien(gsl_sf_gamma_inc_P_e(a, x)) }
pub fn NUMincompleteGammaQ(a: f64, x: f64) -> f64 { bien(gsl_sf_gamma_inc_Q_e(a, x)) }
pub fn NUMchiSquareP(chiSquare: f64, degreesOfFreedom: f64) -> f64 {
    if chiSquare < 0.0 || degreesOfFreedom <= 0.0 { undefined } else { NUMincompleteGammaP(0.5 * degreesOfFreedom, 0.5 * chiSquare) }
}
pub fn NUMchiSquareQ(chiSquare: f64, degreesOfFreedom: f64) -> f64 {
    if chiSquare < 0.0 || degreesOfFreedom <= 0.0 { undefined } else { NUMincompleteGammaQ(0.5 * degreesOfFreedom, 0.5 * chiSquare) }
}
pub fn NUMcombinations(n: i64, k: i64) -> f64 {
    let mut result = Largo::from(1.0);
    let k = if k > n / 2 { n - k } else { k };
    for i in 1..=k { result *= Largo::entero(n - i + 1) }
    for i in 2..=k { result /= Largo::entero(i) }
    result.f64()
}
pub fn NUMsinc(x: f64) -> f64 { bien(gsl_sf_sinc_e(x / NUMpi)) }
pub fn NUMsincpi(x: f64) -> f64 { bien(gsl_sf_sinc_e(x)) }

// ---- dwsys/NUM2.cpp
/// Raíz por el método de Ridders.
pub fn NUMridders(mut f: impl FnMut(f64) -> R<f64>, mut x1: f64, mut x2: f64) -> R<f64> {
    let mut root = undefined;
    let mut f1 = f(x1)?;
    if f1 == 0.0 { return Ok(x1) }
    if isundef(f1) { return Ok(undefined) }
    let mut f2 = f(x2)?;
    if f2 == 0.0 { return Ok(x2) }
    if isundef(f2) || (f1 < 0.0 && f2 < 0.0) || (f1 > 0.0 && f2 > 0.0) { return Ok(undefined) }
    for iter in 1..=100 {
        let x3 = 0.5 * (x1 + x2);
        let f3 = f(x3)?;
        if f3 == 0.0 { return Ok(x3) }
        if isundef(f3) { return Ok(undefined) }
        let mut d = fma(f3, f3, -(f1 * f2));
        if d < 0.0 { crate::aviso::Melder_warning(&format!("d < 0 in ridders (iter = {iter}).")); return Ok(undefined) }
        if d > 0.0 { d = sqrt(d) }
        let tol;
        if d == 0.0 || d.is_nan() {
            // f1, f2 y f3 pueden ser muy pequeños: bisección.
            tol = NUMfpp_eps * if x3 == 0.0 { 1.0 } else { fabs(x3) };
            if iter > 1 && fabs(x3 - root) < tol { return Ok(root) }
            root = x3;
            if (f1 > 0.0) == (f3 > 0.0) { x1 = x3; f1 = f3 } else { x2 = x3; f2 = f3 }
        } else {
            d = (x3 - x1) * f3 / d;
            let x4 = if f1 - f2 < 0.0 { x3 - d } else { x3 + d };
            tol = NUMfpp_eps * if x4 == 0.0 { 1.0 } else { fabs(x4) };
            if iter > 1 && fabs(x4 - root) < tol { return Ok(root) }
            root = x4;
            let f4 = f(x4)?;
            if f4 == 0.0 { return Ok(root) }
            if isundef(f4) { return Ok(undefined) }
            let cambia = (if f4 >= 0.0 { fabs(f3) } else { -fabs(f3) }) != f3;
            if (f1 > f2) == (d > 0.0) {
                if cambia { x1 = x3; f1 = f3; x2 = x4; f2 = f4 } else { x1 = x4; f1 = f4 }
            } else if cambia {
                x1 = x4; f1 = f4; x2 = x3; f2 = f3
            } else {
                x2 = x4; f2 = f4
            }
        }
        if fabs(x1 - x2) < tol { return Ok(root) }
    }
    crate::aviso::Melder_warning("NUMridders: maximum number of iterations (100) exceeded.");
    Ok(root)
}
pub fn NUMlogNormalP(x: f64, zeta: f64, sigma: f64) -> f64 { gsl_cdf_lognormal_P(x, zeta, sigma) }
pub fn NUMlogNormalQ(x: f64, zeta: f64, sigma: f64) -> f64 { gsl_cdf_lognormal_Q(x, zeta, sigma) }
pub fn NUMstudentP(t: f64, df: f64) -> R<f64> {
    if df < 1.0 { return Ok(undefined) }
    let ib = NUMincompleteBeta(0.5 * df, 0.5, df / fma(t, t, df))?;
    Ok(if isundef(ib) { undefined } else if t < 0.0 { 0.5 * ib } else { fma(-0.5, ib, 1.0) })
}
pub fn NUMstudentQ(t: f64, df: f64) -> R<f64> {
    if df < 1.0 { return Ok(undefined) }
    let ib = NUMincompleteBeta(0.5 * df, 0.5, df / fma(t, t, df))?;
    Ok(if isundef(ib) { undefined } else if t > 0.0 { 0.5 * ib } else { fma(-0.5, ib, 1.0) })
}
pub fn NUMfisherP(f: f64, df1: f64, df2: f64) -> R<f64> {
    if f < 0.0 || df1 < 1.0 || df2 < 1.0 { return Ok(undefined) }
    let ib = NUMincompleteBeta(0.5 * df2, 0.5 * df1, df2 / fma(f, df1, df2))?;
    Ok(if isundef(ib) { undefined } else { 1.0 - ib })
}
pub fn NUMfisherQ(f: f64, df1: f64, df2: f64) -> f64 {
    if f < 0.0 || df1 < 1.0 || df2 < 1.0 { return undefined }
    gsl_cdf_fdist_Q(f, df1, df2)
}
pub fn NUMinvGaussQ(p: f64) -> f64 { gsl_cdf_ugaussian_Qinv(p) }
/// Busca duplicando el primer punto donde la cola baja de `p`; `None` si es indefinida.
fn intervalo(p: f64, mut q: impl FnMut(f64) -> R<f64>) -> R<Option<(f64, f64)>> {
    let mut xmax = 1.0;
    loop {
        let q = q(xmax)?;
        if isundef(q) { return Ok(None) }
        if q < p { break }
        xmax *= 2.0;
        // Con p = 0 Praat no acaba nunca.
        if xmax == f64::INFINITY { return Ok(None) }
    }
    Ok(Some((if xmax > 1.0 { xmax / 2.0 } else { 0.0 }, xmax)))
}
pub fn NUMinvStudentQ(p: f64, df: f64) -> R<f64> {
    if !(p >= 0.0 && p < 1.0) { return Ok(undefined) }
    let pc = if p > 0.5 { 1.0 - p } else { p };
    let Some((xmin, xmax)) = intervalo(pc, |x| NUMstudentQ(x, df))? else { return Ok(undefined) };
    let x = NUMridders(|x| Ok(NUMstudentQ(x, df)? - pc), xmin, xmax)?;
    Ok(if isundef(x) { undefined } else if p > 0.5 { -x } else { x })
}
pub fn NUMinvChiSquareQ(p: f64, df: f64) -> R<f64> {
    if !(p >= 0.0 && p < 1.0) { return Ok(undefined) }
    let Some((xmin, xmax)) = intervalo(p, |x| Ok(NUMchiSquareQ(x, df)))? else { return Ok(undefined) };
    NUMridders(|x| Ok(NUMchiSquareQ(x, df) - p), xmin, xmax)
}
pub fn NUMinvFisherQ(p: f64, df1: f64, df2: f64) -> R<f64> {
    if !(p > 0.0 && p <= 1.0) || df1 < 1.0 || df2 < 1.0 { return Ok(undefined) }
    if p == 1.0 { return Ok(0.0) }
    let mut top = 1000.0;
    loop {
        let q = NUMfisherQ(top, df1, df2);
        if isundef(q) { return Ok(undefined) }
        if q < p { break }
        if top > 0.9e300 { return Ok(undefined) }
        top *= 1e9;
    }
    NUMridders(|x| Ok(NUMfisherQ(x, df1, df2) - p), 0.0, if p > 0.5 { 2.2 } else { top })
}
/// (ln |Γ|, argumento). Praat prueba el estado al revés: si GSL tiene éxito (0), los dos quedan indefinidos; tal cual.
pub fn NUMlngamma_complex(zr: f64, zi: f64) -> (f64, f64) {
    let (a, b, estado) = gsl_sf_lngamma_complex_e(zr, zi);
    if estado != 0 { (a, b) } else { (undefined, undefined) }
}
