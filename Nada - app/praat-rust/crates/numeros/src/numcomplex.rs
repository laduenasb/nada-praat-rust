// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/NUMcomplex.cpp (David Weenink, 2017-2020, 2026), con los `std::complex` de libc++ que necesita.
use crate::cmath::*;
use crate::nummath::*;
use crate::numspecfunc::NUMlnGamma;
use praat_melder::{throw, R};
use std::ops::*;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct dcomplex { pub re: f64, pub im: f64 }
pub fn dcomplex(re: f64, im: f64) -> dcomplex { dcomplex { re, im } }
impl From<f64> for dcomplex { fn from(x: f64) -> Self { dcomplex(x, 0.0) } }
impl Neg for dcomplex { type Output = Self; fn neg(self) -> Self { dcomplex(-self.re, -self.im) } }
impl Add for dcomplex { type Output = Self; fn add(self, b: Self) -> Self { dcomplex(self.re + b.re, self.im + b.im) } }
impl Sub for dcomplex { type Output = Self; fn sub(self, b: Self) -> Self { dcomplex(self.re - b.re, self.im - b.im) } }
impl Add<f64> for dcomplex { type Output = Self; fn add(self, b: f64) -> Self { dcomplex(self.re + b, self.im) } }
impl Sub<f64> for dcomplex { type Output = Self; fn sub(self, b: f64) -> Self { dcomplex(self.re - b, self.im) } }
impl Mul<f64> for dcomplex { type Output = Self; fn mul(self, b: f64) -> Self { dcomplex(self.re * b, self.im * b) } }
impl Div<f64> for dcomplex { type Output = Self; fn div(self, b: f64) -> Self { dcomplex(self.re / b, self.im / b) } }
/// Sin fma: los cuatro productos son variables aparte.
impl Mul for dcomplex {
    type Output = Self;
    fn mul(self, w: Self) -> Self {
        let (ac, bd, ad, bc) = (self.re * w.re, self.im * w.im, self.re * w.im, self.im * w.re);
        dcomplex(ac - bd, ad + bc)
    }
}
fn scalbn(x: f64, n: i32) -> f64 {
    let dos = |k: i32| f64::from_bits(((k + 1023) as u64) << 52);
    if n > 1000 { x * dos(1000) * dos((n - 1000).min(1000)) } else if n < -1000 { x * dos(-1000) * dos((n + 1000).max(-1000)) } else { x * dos(n) }
}
fn ilogb(x: f64) -> i32 {
    let e = (x.to_bits() >> 52 & 0x7ff) as i32;
    if e == 0 { ilogb(x * 18014398509481984.0) - 54 } else { e - 1023 }
}
/// La división de compiler-rt, compilada sin fma.
impl Div for dcomplex {
    type Output = Self;
    fn div(self, w: Self) -> Self {
        let (a, b, mut c, mut d) = (self.re, self.im, w.re, w.im);
        let mayor = fabs(c).max(fabs(d));
        let k = if mayor.is_finite() && mayor != 0.0 { -ilogb(mayor) } else { 0 };
        c = scalbn(c, k);
        d = scalbn(d, k);
        let denom = c * c + d * d;
        let (x, y) = (scalbn((a * c + b * d) / denom, k), scalbn((b * c - a * d) / denom, k));
        if x.is_nan() && y.is_nan() && denom == 0.0 && (!a.is_nan() || !b.is_nan()) {
            let inf = f64::INFINITY.copysign(c);
            return dcomplex(inf * a, inf * b);
        }
        dcomplex(x, y)
    }
}
impl dcomplex {
    pub fn exp(self) -> Self {
        let mut i = self.im;
        if i == 0.0 { return dcomplex(exp(self.re), i.copysign(self.im)) }
        if self.re.is_infinite() {
            if self.re < 0.0 { if !i.is_finite() { i = 1.0 } } else if !i.is_finite() { return dcomplex(self.re, f64::NAN) }
        }
        let e = exp(self.re);
        dcomplex(e * cos(i), e * sin(i))
    }
    pub fn log(self) -> Self { dcomplex(log(hypot(self.re, self.im)), atan2(self.im, self.re)) }
    pub fn pow(self, y: Self) -> Self { (y * self.log()).exp() }
    pub fn conj(self) -> Self { dcomplex(self.re, -self.im) }
}
/// Parte real e imaginaria como las escribe Melder_dcomplex.
pub fn dcomplex_texto(z: dcomplex) -> String {
    if isundef(z.re) || isundef(z.im) { return "--undefined--".into() }
    use praat_melder::ftoa::double;
    if z.im < 0.0 { format!("{}-{}i", double(z.re), double(-z.im)) } else { format!("{}+{}i", double(z.re), double(z.im)) }
}
/// (mín. real, máx. real, mín. imaginario, máx. imaginario). Mira siempre el elemento 11, como en Praat (será una errata por i1).
pub fn NUMextrema_COMPVEC(v: &[dcomplex]) -> R<[f64; 4]> {
    if v.len() < 11 { return throw("NUMextrema: the vector should have at least 11 elements.") }
    let start = if v.len() & 1 == 1 { 2 } else { 1 };
    let extremos = |f: fn(&dcomplex) -> f64| {
        let (mut max, mut min) = (f(&v[0]), f(&v[0]));
        for i in start..=v.len() / 2 {
            let (x1, x2) = (f(&v[2 * i - 2]), f(&v[2 * i - 1]));
            if f(&v[10]) >= x2 && x1 > max { max = x1 }
            if f(&v[10]) <= x2 && x1 < min { min = x1 }
        }
        (min, max)
    };
    let (re, im) = (extremos(|z| z.re), extremos(|z| z.im));
    Ok([re.0, re.1, im.0, im.1])
}
fn norm1(x: dcomplex) -> f64 { fabs(x.re) + fabs(x.im) }
fn uno() -> dcomplex { dcomplex(1.0, 0.0) }
fn xShiftTerm(alpha: dcomplex, x: dcomplex, i: i64, p: &mut dcomplex, q: &mut dcomplex) {
    let di = i as f64;
    if i == 0 { *q = uno() }
    let alphai = alpha + di;
    if x == dcomplex::default() {
        *p = uno() / alphai;
        if i != 0 { *q = *q / -di }
        return;
    }
    let cdlx = x.log();
    if (alphai * cdlx).re > 39.0 && i != 0 {
        *p = *p * ((alphai - 1.0) / alphai);
        *q = *q * (-x / di);
        return;
    }
    *p = if norm1(alphai) > 3e-7 { (-x.pow(alphai) + 1.0) / alphai } else { -cdlx * (cdlx * alphai * 0.5 + 1.0) };
    if i == 0 { *q = *q / -di }
}
fn continuedFractionExpansion(alpha: dcomplex, x: dcomplex) -> dcomplex {
    let cero = dcomplex::default();
    let (mut q0, mut q1, mut p0) = (uno(), uno(), x);
    let mut p1 = x + 1.0 - alpha;
    let (mut r0, mut result) = (cero, cero);
    for i in 1..=100000 {
        let di = i as f64;
        if p0 == cero || q0 == cero || q1 == cero { break }
        r0 = p0 / q0;
        result = p1 / q1;
        if norm1(r0 - result) < norm1(result) * 1e-18 { return result }
        if norm1(p0) > 1e10 || norm1(p0) < 1e-10 || norm1(q0) > 1e10 || norm1(q0) < 1e-10 {
            let factor = p0 * q0;
            p0 = p0 / factor;
            q0 = q0 / factor;
            p1 = p1 / factor;
            q1 = q1 / factor;
        }
        p0 = x * p1 + p0 * di;
        q0 = x * q1 + q0 * di;
        let k = -alpha + (di + 1.0);
        p1 = p0 + k * p1;
        q1 = q0 + k * q1;
    }
    (r0 + result) * 0.5
}
fn shiftAlphaByOne(alpha: dcomplex, x: dcomplex) -> dcomplex {
    let n = (alpha.re - x.re) as i64;
    if n <= 0 { return continuedFractionExpansion(alpha, x) }
    let mut term = uno() / x;
    let mut sum = term;
    let alpha1 = alpha - dcomplex((n + 1) as f64, 0.0);
    for i in 1..=n {
        term = term * ((alpha1 + dcomplex((n - i + 1) as f64, 0.0)) / x);
        sum = sum + term;
    }
    let r = continuedFractionExpansion(alpha1, x);
    uno() / (sum + term * alpha1 / r)
}
/// Γ (alpha, x) = ∫ de x a ∞ de t^(alpha−1)·e^(−t), con parte real de alpha positiva.
pub fn NUMincompleteGammaFunction(alpha: dcomplex, x: dcomplex) -> dcomplex {
    let re = dcomplex(0.36787944117144232, 0.0);
    if !(norm1(x) < 1.0 || (x.re < 0.0 && fabs(x.im) < 1.0)) {
        return (-x + alpha * x.log()).exp() / shiftAlphaByOne(alpha, x);
    }
    let mut result = re / shiftAlphaByOne(alpha, uno());
    let (mut p, mut q) = (dcomplex::default(), dcomplex::default());
    for i in 0..=34 - (x / re).re as i64 {
        xShiftTerm(alpha, x, i, &mut p, &mut q);
        result = result + p * q;
    }
    result
}
/// Respuesta, en su frecuencia central, de un filtro gammatone cortado en `truncationTime`.
pub fn gammaToneFilterResponseAtCentreFrequency(centre_frequency: f64, bandwidth: f64, gamma: f64, initialPhase: f64, truncationTime: f64) -> dcomplex {
    let (b, w0, theta) = (NUM2pi * bandwidth, NUM2pi * centre_frequency, atan(2.0 * centre_frequency / bandwidth));
    let (gamma_n, bpow) = (exp(NUMlnGamma(gamma)), pow(b, -gamma));
    let expiphi = dcomplex(cos(initialPhase), sin(initialPhase));
    let expmiphi = expiphi.conj();
    let expnitheta = dcomplex(cos(gamma * theta), -sin(gamma * theta));
    let expiw0T = dcomplex(cos(w0 * truncationTime), sin(w0 * truncationTime));
    let peak = expnitheta * pow(fma(4.0 * (w0 / b), w0 / b, 1.0), -0.5 * gamma);
    let r1 = NUMincompleteGammaFunction(dcomplex(gamma, 0.0), dcomplex(b * truncationTime, 0.0));
    let r2 = NUMincompleteGammaFunction(dcomplex(gamma, 0.0), dcomplex(b * truncationTime, 2.0 * w0 * truncationTime));
    ((expiphi + expmiphi * peak) * gamma_n - expiw0T * (expiphi * r1 + expmiphi * peak * r2)) * (0.5 * bpow)
}
