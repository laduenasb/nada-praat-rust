// SPDX-License-Identifier: GPL-3.0-or-later
//! external/gsl: cdf/fdistinv.c y betainv.c (Brian Gough), beta.c y beta_inc.c (Gerard Jungman), randist/beta.c (James Theiler, Brian Gough).
//! Praat solo llega aquí con «Debug: "no", 29». Lo que en GSL es un error queda como indefinido.
use praat_numeros::{gsl::{gsl_sf_lnbeta_e, gsl_sf_lngamma_e}, *};
use std::cell::Cell;
thread_local! {
    /// Melder_debug (melder/melder_debug.cpp), que se pone con la orden Debug.
    pub static MELDER_DEBUG: Cell<i64> = const { Cell::new(0) };
}
const NADA: f64 = f64::NAN;
fn lngamma(x: f64) -> f64 { gsl_sf_lngamma_e(x).0 }
fn beta_cont_frac(a: f64, b: f64, x: f64, epsabs: f64) -> f64 {
    let corta = |x: f64| if fabs(x) < 2.0 * f64::MIN_POSITIVE { NADA } else { x };
    let mut num_term = 1.0;
    let mut den_term = 1.0 / corta(1.0 - (a + b) * x / (a + 1.0));
    let mut cf = den_term;
    for k in 1..=512 {
        let k = k as f64;
        let mut paso = |coeff: f64| {
            den_term = 1.0 / corta(fma(coeff, den_term, 1.0));
            num_term = corta(1.0 + coeff / num_term);
            let delta_frac = den_term * num_term;
            cf *= delta_frac;
            delta_frac
        };
        paso(k * (b - k) * x / (fma(2.0, k, a - 1.0) * fma(2.0, k, a)));
        let delta_frac = paso(-(a + k) * (a + b + k) * x / (fma(2.0, k, a) * (fma(2.0, k, a) + 1.0)));
        if fabs(delta_frac - 1.0) < 2.0 * f64::EPSILON || cf * fabs(delta_frac - 1.0) < epsabs { return cf }
    }
    NADA
}
/// beta_inc_AXPY (1, 0, a, b, x).
fn gsl_cdf_beta_P(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 { return 0.0 }
    if x >= 1.0 { return 1.0 }
    let prefactor = exp(fma(b, log1p(-x), fma(a, log(x), -gsl_sf_lnbeta_e(a, b).0)));
    if x < (a + 1.0) / (a + b + 2.0) { return prefactor * beta_cont_frac(a, b, x, 0.0) / a }
    let epsabs = fabs(1.0 / (prefactor / b)) * f64::EPSILON;
    1.0 - prefactor * beta_cont_frac(b, a, 1.0 - x, epsabs) / b
}
fn gsl_ran_beta_pdf(x: f64, a: f64, b: f64) -> f64 {
    if !(0.0..=1.0).contains(&x) { return 0.0 }
    let (gab, ga, gb) = (lngamma(a + b), lngamma(a), lngamma(b));
    if x == 0.0 || x == 1.0 { return exp(gab - ga - gb) * pow(x, a - 1.0) * pow(1.0 - x, b - 1.0) }
    exp(fma(log1p(-x), b - 1.0, fma(log(x), a - 1.0, gab - ga - gb)))
}
fn bisect(mut x: f64, P: f64, a: f64, b: f64, xtol: f64, Ptol: f64) -> f64 {
    let (mut x0, mut x1) = (0.0, 1.0);
    while fabs(x1 - x0) > xtol {
        let Px = gsl_cdf_beta_P(x, a, b);
        if fabs(Px - P) < Ptol { return x }
        if Px < P { x0 = x } else if Px > P { x1 = x }
        x = 0.5 * (x0 + x1);
    }
    x
}
fn gsl_cdf_beta_Pinv(P: f64, a: f64, b: f64) -> f64 {
    if !(0.0..=1.0).contains(&P) || a < 0.0 || b < 0.0 { return NADA }
    if P == 0.0 || P == 1.0 { return P }
    if P > 0.5 { return gsl_cdf_beta_Qinv(1.0 - P, a, b) }
    let mean = a / (a + b);
    let mut x = mean;
    if P < 0.1 {
        let lx = (log(a) + lngamma(a) + lngamma(b) - lngamma(a + b) + log(P)) / a;
        if lx <= 0.0 { x = exp(lx); x *= pow(1.0 - x, -(b - 1.0) / a); }
        if x > mean { x = mean }
    }
    x = bisect(x, P, a, b, 0.01, 0.01);
    let mut n = 0;
    let dP = loop {
        let dP = P - gsl_cdf_beta_P(x, a, b);
        let phi = gsl_ran_beta_pdf(x, a, b);
        n += (dP != 0.0) as i32;
        if dP == 0.0 || n > 65 { break dP }
        let y = 2.0 * fabs(dP / x);
        let lambda = dP / if y > phi { y } else { phi };
        let step0 = lambda;
        let step1 = -((a - 1.0) / x - (b - 1.0) / (1.0 - x)) * lambda * lambda / 2.0;
        let mut step = step0;
        if fabs(step1) < fabs(step0) { step += step1 } else { step *= 2.0 * fabs(step0 / step1) }
        if x + step > 0.0 && x + step < 1.0 { x += step } else { x = sqrt(x) * sqrt(mean) }
        if fabs(step0) <= 1e-10 * x || step0.is_nan() || x.is_nan() { break dP }
    };
    if fabs(dP) > 1.4901161193847656e-08 * P { return NADA }
    x
}
fn gsl_cdf_beta_Qinv(Q: f64, a: f64, b: f64) -> f64 {
    if !(0.0..=1.0).contains(&Q) || a < 0.0 || b < 0.0 { return NADA }
    if Q == 0.0 || Q == 1.0 { return 1.0 - Q }
    if Q > 0.5 { gsl_cdf_beta_Pinv(1.0 - Q, a, b) } else { 1.0 - gsl_cdf_beta_Pinv(Q, b, a) }
}
pub fn gsl_cdf_fdist_Qinv(Q: f64, nu1: f64, nu2: f64) -> f64 {
    if !(0.0..=1.0).contains(&Q) || nu1 < 1.0 || nu2 < 1.0 { return NADA }
    if Q > 0.5 { let y = gsl_cdf_beta_Qinv(Q, nu1 / 2.0, nu2 / 2.0); nu2 * y / (nu1 * (1.0 - y)) }
    else { let y = gsl_cdf_beta_Pinv(Q, nu2 / 2.0, nu1 / 2.0); nu2 * (1.0 - y) / (nu1 * y) }
}
