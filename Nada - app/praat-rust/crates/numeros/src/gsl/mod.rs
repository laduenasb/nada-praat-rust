// SPDX-License-Identifier: GPL-3.0-or-later
//! Las partes de external/gsl que usa Praat: specfunc (gamma, beta, erfc, Bessel, sinc), cdf y poly.
//! Autores: Gerard Jungman, Brian Gough, Jason H. Stover, David Morrison y otros (GNU Scientific Library).
//!
//! Cada función devuelve (valor, estado). Los campos `err` no se calculan: ninguna función de Praat los devuelve
//! y solo intervienen en gsl_sf_exp_err_e, a menos de ~1e-12 de los límites del exponente.
mod datos;
use crate::cmath::*;
pub use datos::fact_table;
use datos::*;
use std::f64::consts::{E as M_E, LN_2 as M_LN2, PI as M_PI, SQRT_2 as M_SQRT2};

pub type Sf = (f64, i32);
pub const GSL_SUCCESS: i32 = 0;
pub const GSL_EDOM: i32 = 1;
pub const GSL_ESANITY: i32 = 7;
pub const GSL_EMAXITER: i32 = 11;
pub const GSL_EUNDRFLW: i32 = 15;
pub const GSL_EOVRFLW: i32 = 16;
pub const GSL_ELOSS: i32 = 17;
pub const GSL_EROUND: i32 = 18;
const DOMAIN_ERROR: Sf = (f64::NAN, GSL_EDOM);
const OVERFLOW_ERROR: Sf = (f64::INFINITY, GSL_EOVRFLW);
const UNDERFLOW_ERROR: Sf = (0.0, GSL_EUNDRFLW);

const EPS: f64 = 2.2204460492503131e-16;
const SQRT_EPS: f64 = 1.4901161193847656e-08;
const ROOT3_EPS: f64 = 6.0554544523933429e-06;
const ROOT4_EPS: f64 = 1.2207031250000000e-04;
const ROOT5_EPS: f64 = 7.4009597974140505e-04;
const ROOT6_EPS: f64 = 2.4607833005759251e-03;
const DBL_MIN: f64 = 2.2250738585072014e-308;
const SQRT_DBL_MIN: f64 = 1.4916681462400413e-154;
const LOG_DBL_MIN: f64 = -7.0839641853226408e+02;
const DBL_MAX: f64 = 1.7976931348623157e+308;
const SQRT_DBL_MAX: f64 = 1.3407807929942596e+154;
const LOG_DBL_MAX: f64 = 7.0978271289338397e+02;
const M_LNPI: f64 = 1.14472988584940017414342735135;
const M_SQRTPI: f64 = 1.77245385090551602729816748334;
const M_EULER: f64 = 0.57721566490153286060651209008;
const LogRootTwoPi_: f64 = 0.9189385332046727418;
const FACT_NMAX: u32 = 170;
const GAMMA_XMAX: f64 = 171.0;

fn select(estados: &[i32]) -> i32 { estados.iter().copied().find(|&e| e != 0).unwrap_or(0) }
fn check_underflow(v: f64) -> Sf { (v, if fabs(v) < DBL_MIN { GSL_EUNDRFLW } else { 0 }) }
fn sign(x: f64) -> f64 { if x >= 0.0 { 1.0 } else { -1.0 } }
/// GSL_MIN y GSL_MAX, con su trato de los NaN.
fn min(a: f64, b: f64) -> f64 { if a < b { a } else { b } }
fn max(a: f64, b: f64) -> f64 { if a > b { a } else { b } }
fn odd(n: i32) -> bool { n & 1 != 0 }

fn cheb_eval_e(c: &[f64], x: f64) -> f64 {
    let (mut d, mut dd) = (0.0, 0.0);
    let y = (2.0 * x - -1.0 - 1.0) / (1.0 - -1.0);
    let y2 = 2.0 * y;
    for j in (1..c.len()).rev() {
        let temp = d;
        d = y2.mul_add(d, -dd) + c[j];
        dd = temp;
    }
    0.5f64.mul_add(c[0], y.mul_add(d, -dd))
}

// ---- log.c, exp.c, elementary.c, trig.c
fn log_1plusx(x: f64) -> Sf {
    if x <= -1.0 { return DOMAIN_ERROR }
    if fabs(x) < ROOT6_EPS {
        let t = fma(x, fma(x, fma(x, fma(x, -1.0 / 10.0, 1.0 / 9.0), -1.0 / 8.0), 1.0 / 7.0), -1.0 / 6.0);
        (x * fma(x, fma(x, fma(x, fma(x, fma(x, t, 1.0 / 5.0), -1.0 / 4.0), 1.0 / 3.0), -0.5), 1.0), 0)
    } else if fabs(x) < 0.5 {
        (x * cheb_eval_e(&lopx, 0.5 * fma(8.0, x, 1.0) / (x + 2.0)), 0)
    } else {
        (log(1.0 + x), 0)
    }
}
fn log_1plusx_mx(x: f64) -> Sf {
    if x <= -1.0 { return DOMAIN_ERROR }
    if fabs(x) < ROOT5_EPS {
        let t = fma(x, fma(x, fma(x, fma(x, -1.0 / 10.0, 1.0 / 9.0), -1.0 / 8.0), 1.0 / 7.0), -1.0 / 6.0);
        (x * x * fma(x, fma(x, fma(x, fma(x, t, 1.0 / 5.0), -1.0 / 4.0), 1.0 / 3.0), -0.5), 0)
    } else if fabs(x) < 0.5 {
        (x * x * cheb_eval_e(&lopxmx, 0.5 * fma(8.0, x, 1.0) / (x + 2.0)), 0)
    } else {
        (log(1.0 + x) - x, 0)
    }
}
fn exp_e(x: f64) -> Sf {
    if x > LOG_DBL_MAX { OVERFLOW_ERROR } else if x < LOG_DBL_MIN { UNDERFLOW_ERROR } else { (exp(x), 0) }
}
fn exp_mult_e(x: f64, y: f64) -> Sf {
    let ay = fabs(y);
    if y == 0.0 { return (0.0, 0) }
    if x < 0.5 * LOG_DBL_MAX && x > 0.5 * LOG_DBL_MIN && ay < 0.8 * SQRT_DBL_MAX && ay > 1.2 * SQRT_DBL_MIN { return (y * exp(x), 0) }
    let ly = log(ay);
    let lnr = x + ly;
    if lnr > LOG_DBL_MAX - 0.01 { return OVERFLOW_ERROR }
    if lnr < LOG_DBL_MIN + 0.01 { return UNDERFLOW_ERROR }
    let (M, N) = (floor(x), floor(ly));
    let (a, b) = (x - M, ly - N);
    (sign(y) * exp(M + N) * exp(a + b), 0)
}
fn multiply_e(x: f64, y: f64) -> Sf {
    let (ax, ay) = (fabs(x), fabs(y));
    if x == 0.0 || y == 0.0 { return (0.0, 0) }
    if (ax <= 1.0 && ay >= 1.0) || (ay <= 1.0 && ax >= 1.0) { return (x * y, 0) }
    let f = fma(-2.0, EPS, 1.0);
    let (mi, ma) = (min(ax, ay), max(ax, ay));
    if ma < 0.9 * SQRT_DBL_MAX || mi < f * DBL_MAX / ma { check_underflow(x * y) } else { OVERFLOW_ERROR }
}
fn complex_log_e(zr: f64, zi: f64) -> (f64, f64, i32) {
    if zr == 0.0 && zi == 0.0 { return (f64::NAN, f64::NAN, GSL_EDOM) }
    let (ax, ay) = (fabs(zr), fabs(zi));
    let (mi, ma) = (min(ax, ay), max(ax, ay));
    (fma(0.5, log(fma(mi / ma, mi / ma, 1.0)), log(ma)), atan2(zi, zr), 0)
}
fn angle_restrict_symm(theta: f64) -> Sf {
    let P1 = 4.0 * 7.8539812564849853515625e-01;
    let P2 = 4.0 * 3.7748947079307981766760e-08;
    let P3 = 4.0 * 2.6951514290790594840552e-15;
    let TwoPi = 2.0 * (P1 + P2 + P3);
    let y = sign(theta) * 2.0 * floor(fabs(theta) / TwoPi);
    let mut r = fma(-y, P3, fma(-y, P2, fma(-y, P1, theta)));
    if r > M_PI {
        r = fma(-2.0, P3, fma(-2.0, P2, fma(-2.0, P1, r)));
    } else if r < -M_PI {
        r = fma(2.0, P3, fma(2.0, P2, fma(2.0, P1, r)));
    }
    if fabs(theta) > 0.0625 / EPS { (f64::NAN, GSL_ELOSS) } else { (r, 0) }
}
pub fn sin_e(x: f64) -> f64 {
    const P1: f64 = 7.85398125648498535156e-1;
    const P2: f64 = 3.77489470793079817668e-8;
    const P3: f64 = 2.69515142907905952645e-15;
    let abs_x = fabs(x);
    if abs_x < ROOT4_EPS { return x * (1.0 - x * x / 6.0) }
    let mut sgn_result = sign(x);
    let mut y = floor(abs_x / (0.25 * M_PI));
    let mut octant = fma(-floor(y * 0.125), 8.0, y) as i32;
    if odd(octant) {
        octant = (octant + 1) & 7;
        y += 1.0;
    }
    if octant > 3 {
        octant -= 4;
        sgn_result = -sgn_result;
    }
    let z = fma(-y, P3, fma(-y, P2, fma(-y, P1, abs_x)));
    let t = 8.0 * fabs(z) / M_PI - 1.0;
    let v = if octant == 0 { z * fma(z * z, cheb_eval_e(&sin_, t), 1.0) } else { fma(-0.5 * z * z, fma(-z * z, cheb_eval_e(&cos_, t), 1.0), 1.0) };
    v * sgn_result
}
/// sin (πx) / (πx)
pub fn gsl_sf_sinc_e(x: f64) -> Sf {
    let ax = fabs(x);
    if ax < 0.8 {
        (cheb_eval_e(&sinc, fma(2.0, ax, -1.0)), 0)
    } else if ax < 100.0 {
        (crate::cmath::sin(M_PI * ax) / (M_PI * ax), 0)
    } else {
        let r = M_PI * ax;
        (sin_e(r) / r, 0)
    }
}
fn complex_sin_e(zr: f64, zi: f64) -> (f64, f64, i32) {
    use crate::cmath::{cos, sin};
    if fabs(zi) < 1.0 {
        let y = zi * zi;
        let sh = zi * fma(y, fma(y, fma(y, fma(y, fma(y, fma(y, fma(y, fma(y, 1.0 / 355687428096000.0, 1.0 / 1307674368000.0), 1.0 / 6227020800.0), 1.0 / 39916800.0), 1.0 / 362880.0), 1.0 / 5040.0), 1.0 / 120.0), 1.0 / 6.0), 1.0);
        let ch_m1 = y * fma(y, fma(y, fma(y, fma(y, fma(y, fma(y, fma(y, fma(y, 1.0 / 6402373705728000.0, 1.0 / 20922789888000.0), 1.0 / 87178291200.0), 1.0 / 479001600.0), 1.0 / 3628800.0), 1.0 / 40320.0), 1.0 / 720.0), 1.0 / 24.0), 0.5);
        (sin(zr) * (ch_m1 + 1.0), cos(zr) * sh, 0)
    } else if fabs(zi) < LOG_DBL_MAX {
        let ex = exp(zi);
        (sin(zr) * (0.5 * (ex + 1.0 / ex)), cos(zr) * (0.5 * (ex - 1.0 / ex)), 0)
    } else {
        (f64::INFINITY, f64::INFINITY, GSL_EOVRFLW)
    }
}
fn complex_logsin_e(zr: f64, zi: f64) -> (f64, f64, i32) {
    let (a, b) = if zi > 60.0 {
        (-M_LN2 + zi, fma(0.5, M_PI, -zr))
    } else if zi < -60.0 {
        (-M_LN2 - zi, fma(-0.5, M_PI, zr))
    } else {
        let (sr, si, _) = complex_sin_e(zr, zi);
        let (a, b, st) = complex_log_e(sr, si);
        if st == GSL_EDOM { return (f64::NAN, f64::NAN, GSL_EDOM) }
        (a, b)
    };
    let (b, st) = angle_restrict_symm(b);
    (a, b, st)
}

// ---- psi.c, zeta.c
fn psi_int(n: i32) -> Sf {
    if n <= 0 { return DOMAIN_ERROR }
    if n <= 100 { return (psi_table[n as usize], 0) }
    let n = n as f64;
    let ni2 = (1.0 / n) * (1.0 / n);
    let ser = ni2 * fma(ni2, fma(ni2, fma(ni2, 1.0 / 240.0, -1.0 / 252.0), 1.0 / 120.0), -1.0 / 12.0);
    (log(n) - 0.5 / n + ser, 0)
}
fn psi_1_int(n: i32) -> Sf {
    if n <= 0 { return DOMAIN_ERROR }
    if n <= 100 { return (psi_1_table[n as usize], 0) }
    let seis = (6.0 * n as f64) * n as f64;
    let n = n as f64;
    let ni2 = (1.0 / n) * (1.0 / n);
    let ser = ni2 * ni2 * fma(ni2, fma(-1.0 / 30.0, ni2, 1.0 / 42.0), -1.0 / 30.0);
    ((1.0 + 0.5 / n + 1.0 / seis + ser) / n, 0)
}
fn hzeta(s: f64, q: f64) -> Sf {
    if s <= 1.0 || q <= 0.0 { return DOMAIN_ERROR }
    let max_bits = 54.0;
    let ln_term0 = -s * log(q);
    if ln_term0 < LOG_DBL_MIN + 1.0 { return UNDERFLOW_ERROR }
    if ln_term0 > LOG_DBL_MAX - 1.0 { return OVERFLOW_ERROR }
    if (s > max_bits && q < 1.0) || (s > 0.5 * max_bits && q < 0.25) { return (pow(q, -s), 0) }
    if s > 0.5 * max_bits && q < 1.0 { return (pow(q, -s) * (1.0 + pow(q / (1.0 + q), s) + pow(q / (2.0 + q), s)), 0) }
    let kmax = 10.0;
    let pmax = pow(kmax + q, -s);
    let mut scp = s;
    let mut pcp = pmax / (kmax + q);
    let mut ans = pmax * ((kmax + q) / (s - 1.0) + 0.5);
    for k in 0..10 { ans += pow(k as f64 + q, -s) }
    for j in 0..=12 {
        let delta = hzeta_c[j + 1] * scp * pcp;
        ans += delta;
        if fabs(delta / ans) < 0.5 * EPS { break }
        let j2 = 2.0 * j as f64;
        scp *= (s + j2 + 1.0) * (s + j2 + 2.0);
        pcp /= (kmax + q) * (kmax + q);
    }
    (ans, 0)
}
/// Solo para n >= 2, que es lo que se usa.
fn psi_n(n: i32, x: f64) -> Sf {
    if x <= 0.0 { return DOMAIN_ERROR }
    let (hz, st_hz) = hzeta(n as f64 + 1.0, x);
    let (ln_nf, st_nf) = gsl_sf_lnfact_e(n as u32);
    let (v, st_e) = exp_mult_e(ln_nf, hz);
    (if odd(n) { v } else { -v }, select(&[st_e, st_nf, st_hz]))
}

// ---- gamma.c
fn lngamma_lanczos(x: f64) -> f64 {
    let x = x - 1.0;
    let mut Ag = lanczos_7_c[0];
    for k in 1..=8 { Ag += lanczos_7_c[k] / (x + k as f64) }
    let term1 = (x + 0.5) * log((x + 7.5) / M_E);
    let term2 = LogRootTwoPi_ + log(Ag);
    term1 + (term2 - 7.0)
}
fn lngamma_lanczos_complex(zr: f64, zi: f64) -> (f64, f64) {
    let zr = zr - 1.0;
    let (mut Ag_r, mut Ag_i) = (lanczos_7_c[0], 0.0);
    for k in 1..=8 {
        let R = zr + k as f64;
        let I = zi;
        let a = lanczos_7_c[k] / fma(R, R, I * I);
        Ag_r = fma(a, R, Ag_r);
        Ag_i = fma(-a, I, Ag_i);
    }
    let (l1r, l1i, _) = complex_log_e(zr + 7.5, zi);
    let (lAr, lAi, _) = complex_log_e(Ag_r, Ag_i);
    let yr = fma(zr + 0.5, l1r, -(zi * l1i)) - (zr + 7.5) + LogRootTwoPi_ + lAr;
    let yi = fma(zi, l1r, (zr + 0.5) * l1i) - zi + lAi;
    (yr, angle_restrict_symm(yi).0)
}
fn lngamma_sgn_0(eps: f64) -> (f64, f64) {
    let g6 = fma(eps, fma(eps, fma(eps, fma(eps, -0.00048434392722255893, 0.00097473237804513221), -0.00189430621687107802), 0.00399823955756846603), -0.00685088537872380685);
    let g = eps * fma(eps, fma(eps, fma(eps, fma(eps, fma(eps, g6, 0.01800493109685479790), -0.01827191316559981266), 0.09252092391911371098), -0.01094400467202744461), -0.07721566490153286061);
    let gee = fma(0.5, eps, g + 1.0 / (1.0 + eps));
    (log(gee / fabs(eps)), sign(eps))
}
fn lngamma_sgn_sing(N: i32, eps: f64) -> (f64, i32, f64) {
    if eps == 0.0 { return (0.0, GSL_EDOM, 0.0) }
    if N == 1 {
        let g5 = fma(eps, fma(eps, fma(eps, fma(eps, 0.00016229131039545456, -0.00032205261682710437), 0.00065267976121802783), -0.00124162645565305019), 0.00275661310191541584);
        let g = eps * fma(eps, fma(eps, fma(eps, fma(eps, fma(eps, g5, -0.00409427227680839100), 0.01391065882004640689), -0.00436125434555340577), 0.08815966957356030521), 0.07721566490153286061);
        let gam_e = g - 1.0 - 0.5 * eps * fma(3.0, eps, 1.0) / fma(-eps, eps, 1.0);
        return (log(fabs(gam_e) / fabs(eps)), 0, if eps > 0.0 { -1.0 } else { 1.0 });
    }
    let e2 = eps * eps;
    let sin_ser = fma(e2, fma(e2, fma(e2, fma(e2, fma(e2, -0.0023460810354558236, 0.0261478478176548005), -0.1907518241220842137), 0.8117424252833536436), -1.6449340668482264365), 1.0);
    let aeps = fabs(eps);
    let c0 = gsl_sf_lnfact_e(N as u32).0;
    let x = N as f64 + 1.0;
    let psi = |n: i32, limite: f64| if aeps > limite { psi_n(n, x).0 } else { 0.0 };
    let c1 = psi_int(N + 1).0;
    let c2 = psi_1_int(N + 1).0 / 2.0;
    let c3 = psi(2, 0.00001) / 6.0;
    let c4 = psi(3, 0.0002) / 24.0;
    let c5 = psi(4, 0.001) / 120.0;
    let c6 = psi(5, 0.005) / 720.0;
    let c7 = psi(6, 0.01) / 5040.0;
    let lng_ser = fma(-eps, fma(-eps, fma(-eps, fma(-eps, fma(-eps, fma(-eps, fma(-eps, c7, c6), c5), c4), c3), c2), c1), c0);
    let g = -lng_ser - log(sin_ser);
    (g - log(fabs(eps)), 0, (if odd(N) { -1.0 } else { 1.0 }) * (if eps > 0.0 { 1.0 } else { -1.0 }))
}
fn pade(eps: f64, n1: f64, n2: f64, d1: f64, d2: f64, f: f64, c: [f64; 5]) -> f64 {
    let num = (eps + n1) * (eps + n2);
    let den = (eps + d1) * (eps + d2);
    let pade = f * num / den;
    let eps5 = eps * eps * eps * eps * eps;
    let corr = eps5 * fma(eps, fma(eps, fma(eps, fma(c[4], eps, c[3]), c[2]), c[1]), c[0]);
    eps * (pade + corr)
}
fn lngamma_1_pade(eps: f64) -> f64 {
    pade(eps, -1.0017419282349508699871138440, 1.7364839209922879823280541733, 1.2433006018858751556055436011, 5.0456274100274010152489597514,
        2.0816265188662692474880210318, [0.004785324257581753, -0.01192457083645441, 0.01931961413960498, -0.02594027398725020, 0.03141928755021455])
}
fn lngamma_2_pade(eps: f64) -> f64 {
    pade(eps, 1.000895834786669227164446568, 4.209376735287755081642901277, 2.618851904903217274682578255, 10.85766559900983515322922936,
        2.85337998765781918463568869, [0.0001139406357036744, -0.0001365435269792533, 0.0001067287169183665, -0.0000693271800931282, 0.0000407220927867950])
}
fn gammastar_ser(x: f64) -> f64 {
    let y = 1.0 / (x * x);
    let ser = fma(y, fma(y, fma(y, fma(y, fma(y, fma(y, fma(y, -3617.0 / 122400.0, 1.0 / 156.0), -691.0 / 360360.0), 1.0 / 1188.0), -1.0 / 1680.0), 1.0 / 1260.0), -1.0 / 360.0), 1.0 / 12.0);
    exp(ser / x)
}
fn gamma_xgthalf(x: f64) -> Sf {
    let v = if x == 0.5 {
        1.77245385090551602729817
    } else if x <= FACT_NMAX as f64 + 1.0 && x == floor(x) {
        fact_table[x as usize - 1]
    } else if fabs(x - 1.0) < 0.01 {
        let eps = x - 1.0;
        fma(eps, fma(eps, fma(eps, fma(eps, fma(eps, fma(eps, fma(eps, 0.003998239557568466030, -0.006850885378723806846), 0.018004931096854797895), -0.018271913165599812664), 0.09252092391911371098), -0.01094400467202744461), 0.4227843350984671394), 1.0 / x)
    } else if fabs(x - 2.0) < 0.01 {
        let eps = x - 2.0;
        fma(eps, fma(eps, fma(eps, fma(eps, fma(eps, fma(eps, fma(eps, fma(eps, 0.0021039333406973880085, -0.002852645821155340816), 0.011154045718130991049), -0.00026698206874501476832), 0.07424901075351389832), 0.08157691924708626638), 0.4118403304264396948), 0.4227843350984671394), 1.0)
    } else if x < 5.0 {
        exp(lngamma_lanczos(x))
    } else if x < 10.0 {
        exp(cheb_eval_e(&gamma_5_10, fma(2.0, x, -15.0) / 5.0)) * 5040.0
    } else if x < GAMMA_XMAX {
        let p = pow(x, 0.5 * x);
        let e = exp(-x);
        let q = (p * e) * p;
        M_SQRT2 * M_SQRTPI * q / sqrt(x) * gammastar_ser(x)
    } else {
        return OVERFLOW_ERROR;
    };
    (v, 0)
}
/// gsl_sf_lngamma_sgn_e: (valor, estado, signo). `reflejo` elige el argumento del seno: 1 − x en gsl_sf_lngamma_e, x aquí.
fn lngamma_general(x: f64, reflejo: bool) -> (f64, i32, f64) {
    if fabs(x - 1.0) < 0.01 {
        (lngamma_1_pade(x - 1.0), 0, 1.0)
    } else if fabs(x - 2.0) < 0.01 {
        (lngamma_2_pade(x - 2.0), 0, 1.0)
    } else if x >= 0.5 {
        (lngamma_lanczos(x), 0, 1.0)
    } else if x == 0.0 {
        (f64::NAN, GSL_EDOM, 0.0)
    } else if fabs(x) < 0.02 {
        let (v, s) = lngamma_sgn_0(x);
        (v, 0, s)
    } else if x > -0.5 / (EPS * M_PI) {
        let z = 1.0 - x;
        let s = crate::cmath::sin(M_PI * if reflejo { z } else { x });
        let as_ = fabs(s);
        if s == 0.0 { return (f64::NAN, GSL_EDOM, 0.0) }
        if as_ < M_PI * 0.015 {
            if x < i32::MIN as f64 + 2.0 { return (0.0, GSL_EROUND, 0.0) }
            let N = -((x - 0.5) as i32);
            return lngamma_sgn_sing(N, x + N as f64);
        }
        (M_LNPI - (log(as_) + lngamma_lanczos(z)), 0, if s > 0.0 { 1.0 } else { -1.0 })
    } else {
        // También los NaN acaban aquí.
        (0.0, GSL_EROUND, 0.0)
    }
}
pub fn gsl_sf_lngamma_e(x: f64) -> Sf {
    let (v, st, _) = lngamma_general(x, true);
    (v, st)
}
pub fn gsl_sf_lngamma_sgn_e(x: f64) -> (f64, i32, f64) { lngamma_general(x, false) }
pub fn gsl_sf_gamma_e(x: f64) -> Sf {
    if !(x < 0.5) { return gamma_xgthalf(x) }
    let rint_x = floor(x + 0.5) as i32;
    let f_x = x - rint_x as f64;
    let sgn_gamma = if odd(rint_x) { -1.0 } else { 1.0 };
    let sin_term = sgn_gamma * crate::cmath::sin(M_PI * f_x) / M_PI;
    if sin_term == 0.0 { return DOMAIN_ERROR }
    if x > -169.0 {
        let g = gamma_xgthalf(1.0 - x).0;
        if fabs(sin_term) * g * DBL_MIN < 1.0 { (1.0 / (sin_term * g), 0) } else { UNDERFLOW_ERROR }
    } else {
        let (lng, st, sgn) = gsl_sf_lngamma_sgn_e(x);
        let (v, st_e) = exp_mult_e(lng, sgn);
        (v, select(&[st_e, st]))
    }
}
pub fn gsl_sf_gammastar_e(x: f64) -> Sf {
    if x <= 0.0 {
        DOMAIN_ERROR
    } else if x < 0.5 {
        let (lg, st) = gsl_sf_lngamma_e(x);
        let c = 0.5 * (M_LN2 + M_LNPI);
        let (v, st_e) = exp_e(fma(-(x - 0.5), log(x), lg) + x - c);
        (v, select(&[st, st_e]))
    } else if x < 2.0 {
        (cheb_eval_e(&gstar_a, fma(4.0 / 3.0, x - 0.5, -1.0)), 0)
    } else if x < 10.0 {
        (cheb_eval_e(&gstar_b, fma(0.25, x - 2.0, -1.0)) / (x * x) + 1.0 + 1.0 / (12.0 * x), 0)
    } else if x < 1.0 / ROOT4_EPS {
        (gammastar_ser(x), 0)
    } else if x < 1.0 / EPS {
        let xi = 1.0 / x;
        (fma(xi / 12.0, fma(xi / 24.0, fma(-xi, fma(571.0 / 8640.0, xi, 139.0 / 180.0), 1.0), 1.0), 1.0), 0)
    } else {
        (1.0, 0)
    }
}
/// (ln |Γ|, argumento, estado)
pub fn gsl_sf_lngamma_complex_e(zr: f64, zi: f64) -> (f64, f64, i32) {
    if zr <= 0.5 {
        let (a, b) = lngamma_lanczos_complex(1.0 - zr, -zi);
        let (lsr, lsi, st) = complex_logsin_e(M_PI * zr, M_PI * zi);
        if st != 0 { return (f64::NAN, f64::NAN, GSL_EDOM) }
        let (arg, st) = angle_restrict_symm(-lsi - b);
        (M_LNPI - lsr - a, arg, st)
    } else {
        let (a, b) = lngamma_lanczos_complex(zr, zi);
        (a, b, 0)
    }
}
pub fn gsl_sf_fact_e(n: u32) -> Sf { if n <= FACT_NMAX { (fact_table[n as usize], 0) } else { OVERFLOW_ERROR } }
pub fn gsl_sf_lnfact_e(n: u32) -> Sf {
    if n <= FACT_NMAX { (log(fact_table[n as usize]), 0) } else { (gsl_sf_lngamma_e(n as f64 + 1.0).0, 0) }
}
fn taylorcoeff(n: i32, x: f64) -> Sf {
    if x < 0.0 || n < 0 { return DOMAIN_ERROR }
    if n == 0 { return (1.0, 0) }
    if n == 1 { return (x, 0) }
    if x == 0.0 { return (0.0, 0) }
    let nd = n as f64;
    let log2pi = M_LNPI + M_LN2;
    let ln_test = fma(0.5, log2pi, fma(-(nd + 0.5), log(nd + 1.0), fma(nd, log(x) + 1.0, 1.0)));
    if ln_test < LOG_DBL_MIN + 1.0 { return UNDERFLOW_ERROR }
    if ln_test > LOG_DBL_MAX - 1.0 { return OVERFLOW_ERROR }
    let mut product = 1.0;
    for k in 1..=n { product *= x / k as f64 }
    check_underflow(product)
}

// ---- gamma_inc.c
fn gamma_inc_D(a: f64, x: f64) -> f64 {
    if a < 10.0 {
        let lg = gsl_sf_lngamma_e(a + 1.0).0;
        exp(fma(a, log(x), -x) - lg)
    } else {
        let ln_term = if x < 0.5 * a {
            let u = x / a;
            log(u) - u + 1.0
        } else {
            log_1plusx_mx((x - a) / a).0
        };
        let gstar = gsl_sf_gammastar_e(a).0;
        exp(a * ln_term) / sqrt(2.0 * M_PI * a) / gstar
    }
}
fn gamma_inc_P_series(a: f64, x: f64) -> Sf {
    let D = gamma_inc_D(a, x);
    let (mut sum, mut term) = (1.0, 1.0);
    let mut n = 1;
    while n < 5000 {
        term *= x / (a + n as f64);
        sum += term;
        if fabs(term / sum) < EPS { break }
        n += 1;
    }
    (D * sum, if n == 5000 { GSL_EMAXITER } else { 0 })
}
fn gamma_inc_Q_large_x(a: f64, x: f64) -> Sf {
    let D = gamma_inc_D(a, x);
    let (mut sum, mut term, mut last) = (1.0, 1.0, 1.0);
    let mut n = 1;
    while n < 5000 {
        term *= (a - n as f64) / x;
        if fabs(term / last) > 1.0 || fabs(term / sum) < EPS { break }
        sum += term;
        last = term;
        n += 1;
    }
    (D * (a / x) * sum, if n == 5000 { GSL_EMAXITER } else { 0 })
}
fn gamma_inc_Q_asymp_unif(a: f64, x: f64) -> Sf {
    let rta = sqrt(a);
    let eps = (x - a) / a;
    let (ln_term, st) = log_1plusx_mx(eps);
    let eta = sign(eps) * sqrt(-2.0 * ln_term);
    let erfc = gsl_sf_erfc_e(eta * rta / M_SQRT2);
    let (c0, c1);
    if fabs(eps) < ROOT5_EPS {
        c0 = fma(eps, fma(-eps, fma(-eps, 353.0 / 12960.0 - eps * 589.0 / 30240.0, 23.0 / 540.0), 1.0 / 12.0), -1.0 / 3.0);
        c1 = -1.0 / 540.0 - eps / 288.0;
    } else {
        let rt_term = sqrt(-2.0 * ln_term / (eps * eps));
        let lam = x / a;
        c0 = (1.0 - 1.0 / rt_term) / eps;
        c1 = -fma(eta * eta * eta, fma(lam, lam, 10.0 * lam) + 1.0, -(12.0 * eps * eps * eps)) / (12.0 * eta * eta * eta * eps * eps * eps);
    }
    let R = exp(-0.5 * a * eta * eta) / (M_SQRT2 * M_SQRTPI * rta) * (c0 + c1 / a);
    (fma(0.5, erfc, R), st)
}
fn gamma_inc_F_CF(a: f64, x: f64) -> Sf {
    let small = EPS * EPS * EPS;
    let (mut hn, mut Cn, mut Dn) = (1.0, 1.0 / small, 1.0);
    let mut n = 2;
    while n < 5000 {
        let nd = n as f64;
        let an = if odd(n) { 0.5 * (nd - 1.0) / x } else { fma(0.5, nd, -a) / x };
        Dn = fma(an, Dn, 1.0);
        if fabs(Dn) < small { Dn = small }
        Cn = 1.0 + an / Cn;
        if fabs(Cn) < small { Cn = small }
        Dn = 1.0 / Dn;
        let delta = Cn * Dn;
        hn *= delta;
        if fabs(delta - 1.0) < EPS { break }
        n += 1;
    }
    (hn, if n == 5000 { GSL_EMAXITER } else { 0 })
}
fn gamma_inc_Q_CF(a: f64, x: f64) -> Sf {
    let D = gamma_inc_D(a, x);
    let (F, st) = gamma_inc_F_CF(a, x);
    (D * (a / x) * F, st)
}
fn gamma_inc_Q_series(a: f64, x: f64) -> Sf {
    let pg21 = -2.404113806319188570799476;
    let lnx = log(x);
    let el = M_EULER + lnx;
    let c1 = -el;
    let c2 = fma(-0.5 * el, el, M_PI * M_PI / 12.0);
    let c3 = fma(el, M_PI * M_PI / 12.0 - el * el / 6.0, pg21 / 6.0);
    let prod = |f: f64, r: &[f64]| r.iter().fold(f, |p, r| p * (r + lnx));
    let c4 = prod(-0.04166666666666666667, &[-1.758243446661483480, -0.764428657272716373, 0.723980571623507657, 4.107554191916823640]);
    let c5 = prod(-0.0083333333333333333, &[-2.06563396085715900, -1.28459889470864700, -0.27583535756454143, 1.33677371336239618, 5.17537282427561550]);
    let c6 = prod(-0.0013888888888888889, &[-2.30814336454783200, -1.65846557706987300, -0.88768082560020400, 0.17043847751371778, 1.92135970115863890, 6.22578557795474900]);
    let c7 = prod(-0.00019841269841269841, &[-2.5078657901291800, -1.9478900888958200, -1.3194837322612730, -0.5281322700249279, 0.5913834939078759, 2.4876819633378140, 7.2648160783762400]);
    let c8 = prod(-0.00002480158730158730, &[-2.677341544966400, -2.182810448271700, -1.649350342277400, -1.014099048290790, -0.191366955370652, 0.995403817918724, 3.041323283529310, 8.295966556941250]);
    let c9 = prod(-2.75573192239859e-6, &[-2.8243487670469080, -2.3798494322701120, -1.9143674728689960, -1.3814529102920370, -0.7294312810261694, 0.1299079285269565, 1.3873333251885240, 3.5857258865210760, 9.3214237073814600]);
    let c10 = prod(-2.75573192239859e-7, &[-2.9540329644556910, -2.5491366926991850, -2.1348279229279880, -1.6741881076349450, -1.1325949616098420, -0.4590034650618494, 0.4399352987435699, 1.7702236517651670, 4.1231539047474080, 10.342627908148680]);
    let term1 = a * fma(a, fma(a, fma(a, fma(a, fma(a, fma(a, fma(a, fma(a, fma(a, c10, c9), c8), c7), c6), c5), c4), c3), c2), c1);
    let (mut t, mut sum) = (1.0, 1.0);
    let mut n = 1;
    while n < 5000 {
        let nd = n as f64;
        t *= -x / (nd + 1.0);
        sum = fma((a + 1.0) / (a + nd + 1.0), t, sum);
        if fabs(t / sum) < EPS { break }
        n += 1;
    }
    let term2 = (1.0 - term1) * a / (a + 1.0) * x * sum;
    (term1 + term2, if n == 5000 { GSL_EMAXITER } else { 0 })
}
fn uno_menos((v, st): Sf) -> Sf { (1.0 - v, st) }
pub fn gsl_sf_gamma_inc_Q_e(a: f64, x: f64) -> Sf {
    if a < 0.0 || x < 0.0 {
        DOMAIN_ERROR
    } else if x == 0.0 {
        (1.0, 0)
    } else if a == 0.0 {
        (0.0, 0)
    } else if x <= 0.5 * a {
        uno_menos(gamma_inc_P_series(a, x))
    } else if a >= 1.0e+06 && (x - a) * (x - a) < a {
        gamma_inc_Q_asymp_unif(a, x)
    } else if a < 0.2 && x < 5.0 {
        gamma_inc_Q_series(a, x)
    } else if a <= x {
        if x <= 1.0e+06 { gamma_inc_Q_CF(a, x) } else { gamma_inc_Q_large_x(a, x) }
    } else if x > a - sqrt(a) {
        gamma_inc_Q_CF(a, x)
    } else {
        uno_menos(gamma_inc_P_series(a, x))
    }
}
pub fn gsl_sf_gamma_inc_P_e(a: f64, x: f64) -> Sf {
    if a <= 0.0 || x < 0.0 {
        DOMAIN_ERROR
    } else if x == 0.0 {
        (0.0, 0)
    } else if x < 20.0 || x < 0.5 * a {
        gamma_inc_P_series(a, x)
    } else if a > 1.0e+06 && (x - a) * (x - a) < a {
        uno_menos(gamma_inc_Q_asymp_unif(a, x))
    } else if a <= x {
        uno_menos(if a > 0.2 * x { gamma_inc_Q_CF(a, x) } else { gamma_inc_Q_large_x(a, x) })
    } else if (x - a) * (x - a) < a {
        uno_menos(gamma_inc_Q_CF(a, x))
    } else {
        gamma_inc_P_series(a, x)
    }
}

// ---- beta.c, beta_inc.c
fn isnegint(x: f64) -> bool { x < 0.0 && x == floor(x) }
fn lnbeta_sgn(x: f64, y: f64) -> (f64, i32, f64) {
    if x == 0.0 || y == 0.0 || isnegint(x) || isnegint(y) { return (f64::NAN, GSL_EDOM, 0.0) }
    if x > 0.0 && y > 0.0 {
        let (ma, mi) = (max(x, y), min(x, y));
        let rat = mi / ma;
        if rat < 0.2 {
            let (gsx, gsy, gsxy) = (gsl_sf_gammastar_e(x).0, gsl_sf_gammastar_e(y).0, gsl_sf_gammastar_e(x + y).0);
            let lnopr = log_1plusx(rat).0;
            let lnpre = log(gsx * gsy / gsxy * M_SQRT2 * M_SQRTPI);
            let t1 = mi * log(rat);
            let t2 = 0.5 * log(mi);
            let t3 = (x + y - 0.5) * lnopr;
            return (lnpre + (t1 - t2 - t3), 0, 1.0);
        }
    }
    let (lgx, sx, gx) = gsl_sf_lngamma_sgn_e(x);
    let (lgy, sy, gy) = gsl_sf_lngamma_sgn_e(y);
    let (lgxy, sxy, gxy) = gsl_sf_lngamma_sgn_e(x + y);
    (lgx + lgy - lgxy, select(&[sx, sy, sxy]), gx * gy * gxy)
}
pub fn gsl_sf_lnbeta_e(x: f64, y: f64) -> Sf {
    let (v, st, sgn) = lnbeta_sgn(x, y);
    if sgn == -1.0 { DOMAIN_ERROR } else { (v, st) }
}
pub fn gsl_sf_beta_e(x: f64, y: f64) -> Sf {
    if x > 0.0 && y > 0.0 && x < 50.0 && y < 50.0 {
        let (gx, gy, gxy) = (gsl_sf_gamma_e(x).0, gsl_sf_gamma_e(y).0, gsl_sf_gamma_e(x + y).0);
        (gx * gy / gxy, 0)
    } else if isnegint(x) || isnegint(y) {
        DOMAIN_ERROR
    } else if isnegint(x + y) {
        (0.0, 0)
    } else {
        let (lb, st, sgn) = lnbeta_sgn(x, y);
        if st != 0 { return (0.0, st) }
        let (v, st) = exp_e(lb);
        (v * sgn, st)
    }
}
/// La misma fracción continua en specfunc y en cdf; en cdf los denominadores nulos dan NaN y hay un corte absoluto.
fn beta_cont_frac(a: f64, b: f64, x: f64, epsabs: Option<f64>) -> Sf {
    let cutoff = 2.0 * DBL_MIN;
    let nulo = if epsabs.is_some() { f64::NAN } else { cutoff };
    let corta = |v: f64| if fabs(v) < cutoff { nulo } else { v };
    let mut num_term = 1.0;
    let mut den_term = 1.0 / corta(1.0 - (a + b) * x / (a + 1.0));
    let mut cf = den_term;
    let mut iter_count = 0;
    while iter_count < 512 {
        let k = (iter_count + 1) as f64;
        let coeff = k * (b - k) * x / (fma(2.0, k, a - 1.0) * fma(2.0, k, a));
        den_term = corta(fma(coeff, den_term, 1.0));
        num_term = corta(1.0 + coeff / num_term);
        den_term = 1.0 / den_term;
        cf *= den_term * num_term;
        let coeff = -(a + k) * (a + b + k) * x / (fma(2.0, k, a) * (fma(2.0, k, a) + 1.0));
        den_term = corta(fma(coeff, den_term, 1.0));
        num_term = corta(1.0 + coeff / num_term);
        den_term = 1.0 / den_term;
        let delta_frac = den_term * num_term;
        cf *= delta_frac;
        if fabs(delta_frac - 1.0) < 2.0 * EPS { break }
        if let Some(e) = epsabs { if cf * fabs(delta_frac - 1.0) < e { break } }
        iter_count += 1;
    }
    match (iter_count >= 512, epsabs.is_some()) {
        (true, true) => (f64::NAN, 0),
        (true, false) => (cf, GSL_EMAXITER),
        _ => (cf, 0),
    }
}
/// `None` si hace falta gsl_sf_hyperg_2F1_e (a <= 0 o b <= 0), pendiente de traducir.
pub fn gsl_sf_beta_inc_e(a: f64, b: f64, x: f64) -> Option<Sf> {
    Some(if x < 0.0 || x > 1.0 || isnegint(a) || isnegint(b) || isnegint(a + b) {
        DOMAIN_ERROR
    } else if x == 0.0 {
        (0.0, 0)
    } else if x == 1.0 {
        (1.0, 0)
    } else if a <= 0.0 || b <= 0.0 {
        return None;
    } else {
        let (ln_beta, st1) = gsl_sf_lnbeta_e(a, b);
        let (ln_1mx, st2) = log_1plusx(-x);
        let (ln_x, st3) = if x <= 0.0 { DOMAIN_ERROR } else { (log(x), 0) };
        let (prefactor, st_exp) = exp_e(fma(b, ln_1mx, fma(a, ln_x, -ln_beta)));
        if select(&[st1, st2, st3]) != 0 { return Some((0.0, GSL_ESANITY)) }
        let (v, st_cf) = if x < (a + 1.0) / (a + b + 2.0) {
            let (cf, st) = beta_cont_frac(a, b, x, None);
            (prefactor * cf / a, st)
        } else {
            let (cf, st) = beta_cont_frac(b, a, 1.0 - x, None);
            (1.0 - prefactor * cf / b, st)
        };
        match select(&[st_exp, st_cf]) {
            0 => check_underflow(v),
            st => (v, st),
        }
    })
}

// ---- erfc.c
fn erfc8(x: f64) -> f64 {
    const P: [f64; 6] = [2.97886562639399288862, 7.409740605964741794425, 6.1602098531096305440906, 5.019049726784267463450058, 1.275366644729965952479585264, 0.5641895835477550741253201704];
    const Q: [f64; 7] = [3.3690752069827527677, 9.608965327192787870698, 17.08144074746600431571095, 12.0489519278551290360340491, 9.396034016235054150430579648, 2.260528520767326969591866945, 1.0];
    let num = P[..5].iter().rev().fold(P[5], |n, &p| fma(x, n, p));
    let den = Q[..6].iter().rev().fold(Q[6], |n, &q| fma(x, n, q));
    num / den * exp(-x * x)
}
/// Siempre con estado GSL_SUCCESS.
pub fn gsl_sf_erfc_e(x: f64) -> f64 {
    let ax = fabs(x);
    let e = if ax <= 1.0 {
        cheb_eval_e(&erfc_xlt1, fma(2.0, ax, -1.0))
    } else if ax <= 5.0 {
        exp(-x * x) * cheb_eval_e(&erfc_x15, 0.5 * (ax - 3.0))
    } else if ax < 10.0 {
        exp(-x * x) / ax * cheb_eval_e(&erfc_x510, fma(2.0, ax, -15.0) / 5.0)
    } else {
        erfc8(ax)
    };
    if x < 0.0 { 2.0 - e } else { e }
}

// ---- bessel.c, bessel_I0.c, bessel_I1.c, bessel_In.c
fn bessel_I0_scaled(x: f64) -> f64 {
    let y = fabs(x);
    if y < 2.0 * SQRT_EPS {
        1.0 - y
    } else if y <= 3.0 {
        exp(-y) * (2.75 + cheb_eval_e(&bi0, y * y / 4.5 - 1.0))
    } else if y <= 8.0 {
        (0.375 + cheb_eval_e(&ai0, (48.0 / y - 11.0) / 5.0)) / sqrt(y)
    } else {
        (0.375 + cheb_eval_e(&ai02, 16.0 / y - 1.0)) / sqrt(y)
    }
}
fn bessel_I0(x: f64) -> Sf {
    let y = fabs(x);
    if y < 2.0 * SQRT_EPS {
        (1.0, 0)
    } else if y <= 3.0 {
        (2.75 + cheb_eval_e(&bi0, y * y / 4.5 - 1.0), 0)
    } else if y < LOG_DBL_MAX - 1.0 {
        (exp(y) * bessel_I0_scaled(x), 0)
    } else {
        OVERFLOW_ERROR
    }
}
fn bessel_I1_scaled(x: f64) -> Sf {
    let y = fabs(x);
    let s = if x > 0.0 { 1.0 } else { -1.0 };
    if y == 0.0 {
        (0.0, 0)
    } else if y < 2.0 * DBL_MIN {
        UNDERFLOW_ERROR
    } else if y < 2.0 * M_SQRT2 * SQRT_EPS {
        (0.5 * x, 0)
    } else if y <= 3.0 {
        (x * exp(-y) * (0.875 + cheb_eval_e(&bi1, y * y / 4.5 - 1.0)), 0)
    } else if y <= 8.0 {
        (s * ((0.375 + cheb_eval_e(&ai1, (48.0 / y - 11.0) / 5.0)) / sqrt(y)), 0)
    } else {
        (s * ((0.375 + cheb_eval_e(&ai12, 16.0 / y - 1.0)) / sqrt(y)), 0)
    }
}
fn bessel_I1(x: f64) -> Sf {
    let y = fabs(x);
    if y == 0.0 {
        (0.0, 0)
    } else if y < 2.0 * DBL_MIN {
        UNDERFLOW_ERROR
    } else if y < 2.0 * M_SQRT2 * SQRT_EPS {
        (0.5 * x, 0)
    } else if y <= 3.0 {
        (x * (0.875 + cheb_eval_e(&bi1, y * y / 4.5 - 1.0)), 0)
    } else if y < LOG_DBL_MAX {
        (exp(y) * bessel_I1_scaled(x).0, 0)
    } else {
        OVERFLOW_ERROR
    }
}
fn debye(tpow: &[f64; 16]) -> [f64; 5] {
    let t = tpow;
    [
        fma(3.0, t[1], -(5.0 * t[3])) / 24.0,
        fma(385.0, t[6], fma(81.0, t[2], -(462.0 * t[4]))) / 1152.0,
        fma(-425425.0, t[9], fma(765765.0, t[7], fma(30375.0, t[3], -(369603.0 * t[5])))) / 414720.0,
        fma(185910725.0, t[12], fma(-446185740.0, t[10], fma(349922430.0, t[8], fma(4465125.0, t[4], -(94121676.0 * t[6]))))) / 39813120.0,
        fma(-188699385875.0, t[15], fma(566098157625.0, t[13], fma(-614135872350.0, t[11], fma(284499769554.0, t[9], fma(1519035525.0, t[5], -(49286948607.0 * t[7])))))) / 6688604160.0,
    ]
}
/// Solo para nu entero (gsl_sf_poch_e (nu + 1, 0) = 1) y signo +, como en gsl_sf_bessel_In_scaled_e.
fn bessel_I_taylor(nu: i32, x: f64, kmax: i32, threshold: f64) -> Sf {
    if nu < 0 || x < 0.0 { return DOMAIN_ERROR }
    let n = nu as f64;
    let (pre, st_pre) = if nu < i32::MAX - 1 {
        let (tc, st) = taylorcoeff(nu, 0.5 * x);
        (tc * pow(0.5 * x, 0.0) / 1.0, st)
    } else {
        let (lg, st) = gsl_sf_lngamma_e(n + 1.0);
        let (v, st_ex) = exp_e(fma(n, log(0.5 * x), -lg));
        (v, select(&[st_ex, st]))
    };
    let y = 0.25 * x * x;
    let (mut sumk, mut term) = (1.0, 1.0);
    let mut k = 1;
    while k <= kmax {
        term *= y / ((n + k as f64) * k as f64);
        sumk += term;
        if fabs(term / sumk) < threshold { break }
        k += 1;
    }
    let st_sum = if k >= kmax { GSL_EMAXITER } else { 0 };
    let (v, st_mul) = multiply_e(pre, sumk);
    (v, select(&[st_mul, st_pre, st_sum]))
}
fn bessel_I_CF1_ser(nu: f64, x: f64) -> Sf {
    let (mut tk, mut sum, mut rhok) = (1.0, 1.0, 0.0);
    let mut k = 1;
    while k < 20000 {
        let kd = k as f64;
        let ak = 0.25 * (x / (nu + kd)) * x / (nu + kd + 1.0);
        rhok = -ak * (1.0 + rhok) / fma(ak, 1.0 + rhok, 1.0);
        tk *= rhok;
        sum += tk;
        if fabs(tk / sum) < EPS { break }
        k += 1;
    }
    (x / (2.0 * (nu + 1.0)) * sum, if k == 20000 { GSL_EMAXITER } else { 0 })
}
fn asymp_unif(nu: f64, x: f64, K: bool) -> Sf {
    let z = x / nu;
    let root_term = hypot(1.0, z);
    let eta = root_term + log(z / (1.0 + root_term));
    let (pre, ex_arg);
    if K {
        pre = sqrt(M_PI / (2.0 * nu * root_term));
        ex_arg = if z < 1.0 / ROOT3_EPS { nu * (z - eta) } else { 0.5 * nu / z * (1.0 + 1.0 / (12.0 * z * z)) };
    } else {
        pre = 1.0 / sqrt(2.0 * M_PI * nu * root_term);
        ex_arg = if z < 1.0 / ROOT3_EPS { nu * (-z + eta) } else { -0.5 * nu / z * (1.0 - 1.0 / (12.0 * z * z)) };
    }
    let (ex, st) = exp_e(ex_arg);
    if st != 0 { return (0.0, st) }
    let t = 1.0 / root_term;
    let mut tpow = [1.0; 16];
    for i in 1..16 { tpow[i] = t * tpow[i - 1] }
    let [u1, u2, u3, u4, u5] = debye(&tpow);
    let sum = if K {
        1.0 - u1 / nu + u2 / (nu * nu) - u3 / (nu * nu * nu) + u4 / (nu * nu * nu * nu) - u5 / (nu * nu * nu * nu * nu)
    } else {
        1.0 + u1 / nu + u2 / (nu * nu) + u3 / (nu * nu * nu) + u4 / (nu * nu * nu * nu) + u5 / (nu * nu * nu * nu * nu)
    };
    (pre * ex * sum, 0)
}
/// n*n se calcula en C con enteros de 32 bits: a partir de 46341 se desborda (en la práctica, da la vuelta).
fn nn(n: i32) -> f64 { n.wrapping_mul(n) as f64 }
fn bessel_In_scaled(n: i32, x: f64) -> Sf {
    let ax = fabs(x);
    let n = n.wrapping_abs();
    let nd = n as f64;
    let (v, st) = if n == 0 {
        return (bessel_I0_scaled(x), 0);
    } else if n == 1 {
        return bessel_I1_scaled(x);
    } else if x == 0.0 {
        return (0.0, 0);
    } else if x * x < 10.0 * (nd + 1.0) / M_E {
        let ex = exp(-ax);
        let (t, st) = bessel_I_taylor(n, ax, 50, EPS);
        (t * ex, st)
    } else if n < 150 && ax < 1e7 {
        let I0_scaled = bessel_I0_scaled(ax);
        let (rat, st) = bessel_I_CF1_ser(nd, ax);
        let (mut Ikp1, mut Ik) = (rat * SQRT_DBL_MIN, SQRT_DBL_MIN);
        for k in (1..=n).rev() {
            let Ikm1 = fma(2.0 * k as f64 / ax, Ik, Ikp1);
            Ikp1 = Ik;
            Ik = Ikm1;
        }
        (I0_scaled * (SQRT_DBL_MIN / Ik), st)
    } else if min(0.29 / nn(n), 0.5 / fma(x, x, nn(n))) < 0.5 * ROOT3_EPS {
        asymp_unif(nd, ax, false)
    } else {
        let nhi = 2 + (1.2 / ROOT6_EPS) as i32;
        let (mut Ikp1, st1) = asymp_unif(nhi as f64 + 1.0, ax, false);
        let (mut Ik, st2) = asymp_unif(nhi as f64, ax, false);
        for k in (n + 1..=nhi).rev() {
            let Ikm1 = fma(2.0 * k as f64 / ax, Ik, Ikp1);
            Ikp1 = Ik;
            Ik = Ikm1;
        }
        (Ik, select(&[st1, st2]))
    };
    (if x < 0.0 && odd(n) { -v } else { v }, st)
}
pub fn gsl_sf_bessel_In_e(n: i32, x: f64) -> Sf {
    let ax = fabs(x);
    let (v, st) = bessel_In_scaled(n, ax);
    if ax > LOG_DBL_MAX - 1.0 { return OVERFLOW_ERROR }
    let v = exp(ax) * v;
    (if x < 0.0 && odd(n) { -v } else { v }, st)
}

// ---- bessel_K0.c, bessel_K1.c, bessel_Kn.c
fn bessel_K0_scaled(x: f64) -> Sf {
    if x <= 0.0 {
        DOMAIN_ERROR
    } else if x <= 2.0 {
        let (lx, ex) = (log(x), exp(x));
        let c = cheb_eval_e(&bk0, fma(0.5 * x, x, -1.0));
        let (I0, st) = bessel_I0(x);
        (ex * (fma(-lx + M_LN2, I0, -0.25) + c), st)
    } else if x <= 8.0 {
        ((1.25 + cheb_eval_e(&ak0, (16.0 / x - 5.0) / 3.0)) / sqrt(x), 0)
    } else {
        ((1.25 + cheb_eval_e(&ak02, 16.0 / x - 1.0)) / sqrt(x), 0)
    }
}
fn bessel_K1_scaled(x: f64) -> Sf {
    if x <= 0.0 {
        DOMAIN_ERROR
    } else if x < 2.0 * DBL_MIN {
        OVERFLOW_ERROR
    } else if x <= 2.0 {
        let (lx, ex) = (log(x), exp(x));
        let c = cheb_eval_e(&bk1, fma(0.5 * x, x, -1.0));
        let (I1, st) = bessel_I1(x);
        (ex * fma(lx - M_LN2, I1, (0.75 + c) / x), st)
    } else if x <= 8.0 {
        ((1.25 + cheb_eval_e(&ak1, (16.0 / x - 5.0) / 3.0)) / sqrt(x), 0)
    } else {
        ((1.25 + cheb_eval_e(&ak12, 16.0 / x - 1.0)) / sqrt(x), 0)
    }
}
fn bessel_Kn_scaled_small_x(n: i32, x: f64) -> Sf {
    let nd = n as f64;
    let y = 0.25 * x * x;
    let ln_x_2 = log(0.5 * x);
    let ex = exp(x);
    let ln_pre1 = fma(-nd, ln_x_2, gsl_sf_lnfact_e((n - 1) as u32).0);
    // Praat deja aquí `result` sin inicializar; el estado de error basta para que el resultado sea indefinido.
    if ln_pre1 > LOG_DBL_MAX - 3.0 { return (f64::NAN, GSL_EOVRFLW) }
    let (mut sum1, mut k_term) = (1.0, 1.0);
    for k in 1..n {
        k_term *= -y / (k.wrapping_mul(n - k)) as f64;
        sum1 += k_term;
    }
    let term1 = 0.5 * exp(ln_pre1) * sum1;
    let pre2 = 0.5 * exp(nd * ln_x_2);
    let term2 = if pre2 > 0.0 {
        let (mut yk, mut k_fact) = (1.0, 1.0);
        let mut psi_kp1 = -M_EULER;
        let mut npk_fact = gsl_sf_fact_e(n as u32).0;
        let mut psi_npkp1 = psi_int(n).0 + 1.0 / nd;
        let mut sum2 = fma(-2.0, ln_x_2, psi_kp1 + psi_npkp1) / npk_fact;
        for k in 1..20 {
            let kd = k as f64;
            psi_kp1 += 1.0 / kd;
            psi_npkp1 += 1.0 / (nd + kd);
            k_fact *= kd;
            npk_fact *= nd + kd;
            yk *= y;
            sum2 += yk * fma(-2.0, ln_x_2, psi_kp1 + psi_npkp1) / (k_fact * npk_fact);
        }
        (if odd(n) { -1.0 } else { 1.0 }) * pre2 * sum2
    } else {
        0.0
    };
    (ex * (term1 + term2), 0)
}
fn bessel_Kn_scaled(n: i32, x: f64) -> Sf {
    let n = n.wrapping_abs();
    if x <= 0.0 { return DOMAIN_ERROR }
    if n == 0 { return bessel_K0_scaled(x) }
    if n == 1 { return bessel_K1_scaled(x) }
    if x <= 5.0 { return bessel_Kn_scaled_small_x(n, x) }
    if ROOT3_EPS * x > 0.25 * (nn(n) + 1.0) {
        let nu = n as f64;
        let mu = 4.0 * nu * nu;
        let (mum1, mum9) = (mu - 1.0, mu - 9.0);
        let pre = sqrt(M_PI / (2.0 * x));
        return (pre * (1.0 + mum1 / (8.0 * x) + mum1 * mum9 / (128.0 * x * x)), 0);
    }
    if min(0.29 / nn(n), 0.5 / fma(x, x, nn(n))) < ROOT3_EPS { return asymp_unif(n as f64, x, true) }
    let two_over_x = 2.0 / x;
    let (mut b_jm1, st0) = bessel_K0_scaled(x);
    let (mut b_j, st1) = bessel_K1_scaled(x);
    for j in 1..n {
        let b_jp1 = fma(j as f64 * two_over_x, b_j, b_jm1);
        b_jm1 = b_j;
        b_j = b_jp1;
    }
    (b_j, select(&[st0, st1]))
}
pub fn gsl_sf_bessel_Kn_e(n: i32, x: f64) -> Sf {
    let (v, st) = bessel_Kn_scaled(n, x);
    (v * exp(-x), st)
}

// ---- cdf: beta_inc.c, fdist.c, gaussinv.c
fn beta_inc_AXPY(A: f64, Y: f64, a: f64, b: f64, x: f64) -> f64 {
    if x == 0.0 { return fma(A, 0.0, Y) }
    if x == 1.0 { return fma(A, 1.0, Y) }
    let ln_beta = gsl_sf_lnbeta_e(a, b).0;
    let ln_pre = fma(b, log1p(-x), fma(a, log(x), -ln_beta));
    let prefactor = exp(ln_pre);
    if x < (a + 1.0) / (a + b + 2.0) {
        let epsabs = fabs(Y / (A * prefactor / a)) * EPS;
        let cf = beta_cont_frac(a, b, x, Some(epsabs)).0;
        fma(A, prefactor * cf / a, Y)
    } else {
        let epsabs = fabs((A + Y) / (A * prefactor / b)) * EPS;
        let cf = beta_cont_frac(b, a, 1.0 - x, Some(epsabs)).0;
        let term = prefactor * cf / b;
        if A == -Y { -A * term } else { fma(A, 1.0 - term, Y) }
    }
}
pub fn gsl_cdf_fdist_Q(x: f64, nu1: f64, nu2: f64) -> f64 {
    let r = nu2 / nu1;
    if x < r {
        beta_inc_AXPY(-1.0, 1.0, nu1 / 2.0, nu2 / 2.0, x / (r + x))
    } else {
        beta_inc_AXPY(1.0, 0.0, nu2 / 2.0, nu1 / 2.0, r / (r + x))
    }
}
fn rat_eval(a: &[f64; 8], b: &[f64; 8], x: f64) -> f64 {
    let u = a[..7].iter().rev().fold(a[7], |u, &c| fma(x, u, c));
    let v = b[..7].iter().rev().fold(b[7], |v, &c| fma(x, v, c));
    u / v
}
pub fn gsl_cdf_ugaussian_Qinv(Q: f64) -> f64 {
    let dQ = Q - 0.5;
    if Q == 1.0 { return f64::NEG_INFINITY }
    if Q == 0.0 { return f64::INFINITY }
    if fabs(dQ) <= 0.425 {
        let r = fma(-dQ, dQ, 0.180625);
        return -(dQ * rat_eval(
            &[3.387132872796366608, 133.14166789178437745, 1971.5909503065514427, 13731.693765509461125, 45921.953931549871457, 67265.770927008700853, 33430.575583588128105, 2509.0809287301226727],
            &[1.0, 42.313330701600911252, 687.1870074920579083, 5394.1960214247511077, 21213.794301586595867, 39307.89580009271061, 28729.085735721942674, 5226.495278852854561], r));
    }
    let pp = if Q < 0.5 { Q } else { 1.0 - Q };
    let r = sqrt(-log(pp));
    let x = if r <= 5.0 {
        rat_eval(
            &[1.42343711074968357734, 4.6303378461565452959, 5.7694972214606914055, 3.64784832476320460504, 1.27045825245236838258, 0.24178072517745061177, 0.0227238449892691845833, 7.7454501427834140764e-4],
            &[1.0, 2.05319162663775882187, 1.6763848301838038494, 0.68976733498510000455, 0.14810397642748007459, 0.0151986665636164571966, 5.475938084995344946e-4, 1.05075007164441684324e-9], r - 1.6)
    } else {
        rat_eval(
            &[6.6579046435011037772, 5.4637849111641143699, 1.7848265399172913358, 0.29656057182850489123, 0.026532189526576123093, 0.0012426609473880784386, 2.71155556874348757815e-5, 2.01033439929228813265e-7],
            &[1.0, 0.59983220655588793769, 0.13692988092273580531, 0.0148753612908506148525, 7.868691311456132591e-4, 1.8463183175100546818e-5, 1.4215117583164458887e-7, 2.04426310338993978564e-15], r - 5.0)
    };
    if Q < 0.5 { x } else { -x }
}
/// Raíces reales, en orden creciente.
pub fn gsl_poly_solve_quadratic(a: f64, b: f64, c: f64) -> Vec<f64> {
    if a == 0.0 { return if b == 0.0 { vec![] } else { vec![-c / b] } }
    let disc = fma(b, b, -(4.0 * a * c));
    if disc > 0.0 {
        if b == 0.0 {
            let r = fabs(0.5 * sqrt(disc) / a);
            return vec![-r, r];
        }
        let sgnb = if b > 0.0 { 1.0 } else { -1.0 };
        let temp = -0.5 * fma(sgnb, sqrt(disc), b);
        let (r1, r2) = (temp / a, c / temp);
        if r1 < r2 { vec![r1, r2] } else { vec![r2, r1] }
    } else if disc == 0.0 {
        vec![-0.5 * b / a; 2]
    } else {
        vec![]
    }
}

// ---- cdf: gauss.c (W. J. Cody), lognormal.c
fn get_del(x: f64, rational: f64) -> f64 {
    let xsq = floor(x * 16.0) / 16.0;
    let del = (x - xsq) * (x + xsq) * 0.5;
    exp(-0.5 * xsq * xsq) * exp(-1.0 * del) * rational
}
fn gauss_small(x: f64) -> f64 {
    const A: [f64; 5] = [2.2352520354606839287, 161.02823106855587881, 1067.6894854603709582, 18154.981253343561249, 0.065682337918207449113];
    const B: [f64; 4] = [47.20258190468824187, 976.09855173777669322, 10260.932208618978205, 45507.789335026729956];
    let xsq = x * x;
    let (mut xnum, mut xden) = (A[4] * xsq, xsq);
    for i in 0..3 {
        xnum = (xnum + A[i]) * xsq;
        xden = (xden + B[i]) * xsq;
    }
    x * (xnum + A[3]) / (xden + B[3])
}
fn gauss_medium(x: f64) -> f64 {
    const C: [f64; 9] = [0.39894151208813466764, 8.8831497943883759412, 93.506656132177855979, 597.27027639480026226, 2494.5375852903726711, 6848.1904505362823326, 11602.651437647350124, 9842.7148383839780218, 1.0765576773720192317e-8];
    const D: [f64; 8] = [22.266688044328115691, 235.38790178262499861, 1519.377599407554805, 6485.558298266760755, 18615.571640885098091, 34900.952721145977266, 38912.003286093271411, 19685.429676859990727];
    let absx = fabs(x);
    let (mut xnum, mut xden) = (C[8] * absx, absx);
    for i in 0..7 {
        xnum = (xnum + C[i]) * absx;
        xden = (xden + D[i]) * absx;
    }
    get_del(x, (xnum + C[7]) / (xden + D[7]))
}
fn gauss_large(x: f64) -> f64 {
    const P: [f64; 6] = [0.21589853405795699, 0.1274011611602473639, 0.022235277870649807, 0.001421619193227893466, 2.9112874951168792e-5, 0.02307344176494017303];
    const Q: [f64; 5] = [1.28426009614491121, 0.468238212480865118, 0.0659881378689285515, 0.00378239633202758244, 7.29751555083966205e-5];
    let xsq = 1.0 / (x * x);
    let (mut xnum, mut xden) = (P[5] * xsq, xsq);
    for i in 0..4 {
        xnum = (xnum + P[i]) * xsq;
        xden = (xden + Q[i]) * xsq;
    }
    let temp = xsq * (xnum + P[4]) / (xden + Q[4]);
    let M_1_SQRT2PI = std::f64::consts::FRAC_2_SQRT_PI * std::f64::consts::FRAC_1_SQRT_2 / 2.0;
    get_del(x, (M_1_SQRT2PI - temp) / fabs(x))
}
pub fn gsl_cdf_ugaussian_P(x: f64) -> f64 {
    let absx = fabs(x);
    if absx < EPS / 2.0 {
        0.5
    } else if absx < 0.66291 {
        0.5 + gauss_small(x)
    } else if absx < 4.0 * M_SQRT2 {
        let r = gauss_medium(x);
        if x > 0.0 { 1.0 - r } else { r }
    } else if x > 8.572 {
        1.0
    } else if x < -37.519 {
        0.0
    } else {
        let r = gauss_large(x);
        if x > 0.0 { 1.0 - r } else { r }
    }
}
pub fn gsl_cdf_ugaussian_Q(x: f64) -> f64 {
    let absx = fabs(x);
    if absx < EPS / 2.0 {
        0.5
    } else if absx < 0.66291 {
        let r = gauss_small(x);
        if x < 0.0 { fabs(r) + 0.5 } else { 0.5 - r }
    } else if absx < 4.0 * M_SQRT2 {
        let r = gauss_medium(x);
        if x < 0.0 { 1.0 - r } else { r }
    } else if x > 37.519 {
        0.0
    } else if x < -8.572 {
        1.0
    } else {
        let r = gauss_large(x);
        if x < 0.0 { 1.0 - r } else { r }
    }
}
pub fn gsl_cdf_lognormal_P(x: f64, zeta: f64, sigma: f64) -> f64 { gsl_cdf_ugaussian_P((log(x) - zeta) / sigma) }
pub fn gsl_cdf_lognormal_Q(x: f64, zeta: f64, sigma: f64) -> f64 { gsl_cdf_ugaussian_Q((log(x) - zeta) / sigma) }
