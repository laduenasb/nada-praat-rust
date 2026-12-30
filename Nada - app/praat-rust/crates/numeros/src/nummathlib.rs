// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/NUMmathlib.cpp: distribución del rango estudentizado de Tukey. Procede de la nmath de R
//! (Copyright © 1998 Ross Ihaka, 2000-2007 The R Development Core Team), adaptada por David Weenink; GPL.
use crate::aviso::Melder_warning;
use crate::cmath::*;
use crate::largo::Largo;
use crate::nummath::*;
use crate::numspecfunc::*;
use praat_melder::{throw, R};

/// Probabilidad de que el rango de `cc` normales no pase de `w`, elevada a `rr`.
fn wprob(w: f64, rr: f64, cc: f64) -> f64 {
    const C1: f64 = -30.0;
    const C2: f64 = -50.0;
    const C3: f64 = 60.0;
    const BB: f64 = 8.0;
    const XLEG: [f64; 6] = [0.981560634246719250690549090149, 0.904117256370474856678465866119, 0.769902674194304687036893833213,
        0.587317954286617447296702418941, 0.367831498998180193752691536644, 0.125233408511468915472441369464];
    const ALEG: [f64; 6] = [0.047175336386511827194615961485, 0.106939325995318430960254718194, 0.160078328543346226334652529543,
        0.203167426723065921749064455810, 0.233492536538354808760849898925, 0.249147045813402785000562436043];
    let l = Largo::from;
    let qsqz = w * 0.5;
    if qsqz >= BB { return 1.0 }
    let mut pr_w = fma(2.0, NUMgaussP(qsqz), -1.0);
    pr_w = if pr_w >= exp(C2 / cc) { pow(pr_w, cc) } else { 0.0 };
    let wincr = if w > 3.0 { 2.0 } else { 3.0 };
    let mut blb = l(qsqz);
    let binc = (BB - qsqz) / wincr;
    let mut bub = blb + l(binc);
    let mut einsum = l(0.0);
    let cc1 = cc - 1.0;
    let mut wi = 1.0;
    while wi <= wincr {
        let mut elsum = l(0.0);
        let a = (l(0.5) * (bub + blb)).f64();
        let b = (l(0.5) * (bub - blb)).f64();
        for jj in 1..=12usize {
            let (j, xx) = if 6 < jj { (12 - jj, XLEG[12 - jj]) } else { (jj - 1, -XLEG[jj - 1]) };
            // `c` y `ac` son variables aparte: sin fma.
            let c = b * xx;
            let ac = a + c;
            let qexpo = ac * ac;
            if qexpo > C3 { break }
            let pplus = 2.0 * NUMgaussP(ac);
            let pminus = 2.0 * NUMgaussP(ac - w);
            let rinsum = fma(pplus, 0.5, -(pminus * 0.5));
            if rinsum >= exp(C1 / cc1) { elsum += l(ALEG[j] * exp(-(0.5 * qexpo)) * pow(rinsum, cc1)) }
        }
        elsum *= l(2.0 * b * cc * NUM1_sqrt2pi);
        einsum += elsum;
        blb = bub;
        bub += l(binc);
        wi += 1.0;
    }
    pr_w += einsum.f64();
    if pr_w <= exp(C1 / rr) { return 0.0 }
    pr_w = pow(pr_w, rr);
    if pr_w >= 1.0 { 1.0 } else { pr_w }
}
fn ptukey(q: f64, rr: f64, cc: f64, df: f64, lower_tail: bool) -> R<f64> {
    const XLEGQ: [f64; 8] = [0.989400934991649932596154173450, 0.944575023073232576077988415535, 0.865631202387831743880467897712,
        0.755404408355003033895101194847, 0.617876244402643748446671764049, 0.458016777657227386342419442984, 0.281603550779258913230460501460, 0.950125098376374401853193354250e-1];
    const ALEGQ: [f64; 8] = [0.271524594117540948517805724560e-1, 0.622535239386478928628438369944e-1, 0.951585116824927848099251076022e-1,
        0.124628971255533872052476282192, 0.149595988816576732081501730547, 0.169156519395002538189312079030, 0.182603415044923588866763667969, 0.189450610455068496285396723208];
    let val = |x: f64| if lower_tail { x } else { 0.5 - x + 0.5 };
    if isundef(q) || isundef(rr) || isundef(cc) || isundef(df) { return Ok(undefined) }
    if q <= 0.0 { return Ok(if lower_tail { 0.0 } else { 1.0 }) }
    if df < 2.0 || rr < 1.0 || cc < 2.0 { return Ok(undefined) }
    if df > 25000.0 { return Ok(val(wprob(q, rr, cc))) }
    let f2 = df * 0.5;
    let mut f2lf = fma(f2, log(df), -(df * NUMln2)) - NUMlnGamma(f2);
    let f21 = f2 - 1.0;
    let ff4 = df * 0.25;
    let ulen = if df <= 100.0 { 1.0 } else if df <= 800.0 { 0.5 } else if df <= 5000.0 { 0.25 } else { 0.125 };
    f2lf += log(ulen);
    let (mut otsum, mut ans) = (0.0, 0.0);
    for i in 1..=50 {
        otsum = 0.0;
        let twa1 = (2 * i - 1) as f64 * ulen;
        for jj in 1..=16usize {
            let (j, xj, t1);
            if 8 < jj {
                j = jj - 9;
                xj = XLEGQ[j];
                t1 = fma(-fma(xj, ulen, twa1), ff4, fma(f21, log(fma(xj, ulen, twa1)), f2lf));
            } else {
                j = jj - 1;
                xj = -XLEGQ[j];
                t1 = fma(fma(-xj, ulen, -twa1), ff4, fma(f21, log(fma(xj, ulen, twa1)), f2lf));
            }
            if t1 >= -30.0 {
                let qsqz = q * sqrt(fma(xj, ulen, twa1) * 0.5);
                let rotsum = wprob(qsqz, rr, cc) * ALEGQ[j] * exp(t1);
                otsum += rotsum;
            }
        }
        if i as f64 * ulen >= 1.0 && otsum <= 1.0e-14 { break }
        ans += otsum;
    }
    if otsum > 1.0e-14 { return throw("Not converged") }
    Ok(val(if ans > 1.0 { 1.0 } else { ans }))
}
fn qinv(p: f64, c: f64, v: f64) -> f64 {
    let ps = fma(-0.5, p, 0.5);
    let yi = sqrt(log(1.0 / (ps * ps)));
    let pol = |k: [f64; 5]| k[1..].iter().fold(k[0], |s, c| fma(s, yi, *c));
    let mut t = yi + pol([-0.453642210148e-04, -0.204231210125, -0.342242088547, -1.0, 0.322232421088])
        / pol([0.38560700634e-02, 0.103537752850, 0.531103462366, 0.588581570495, 0.993484626060e-01]);
    if v < 120.0 { t += fma(t * t, t, t) / v / 4.0 }
    let mut q = fma(-0.2368, t, 0.8832);
    if v < 120.0 { q += -1.214 / v + 1.208 * t / v }
    t * fma(q, log(c - 1.0), 1.4142)
}
/// `p` es la probabilidad de la cola superior.
pub fn NUMinvTukeyQ(p: f64, cc: f64, df: f64, rr: f64) -> R<f64> {
    if isundef(p) || isundef(rr) || isundef(cc) || isundef(df) || df < 2.0 || rr < 1.0 || cc < 2.0 { return Ok(undefined) }
    if p < 0.0 || p > 1.0 || p == 0.0 { return Ok(undefined) }
    if p == 1.0 { return Ok(0.0) }
    let p = 0.5 - p + 0.5;
    let mut x0 = qinv(p, cc, df);
    let mut valx0 = ptukey(x0, rr, cc, df, true)? - p;
    let mut x1 = if valx0 > 0.0 { if x0 > 1.0 { x0 - 1.0 } else { 0.0 } } else { x0 + 1.0 };
    let mut valx1 = ptukey(x1, rr, cc, df, true)? - p;
    let mut ans = 0.0;
    for _ in 1..50 {
        ans = x1 - ((valx1 * (x1 - x0)) / (valx1 - valx0));
        valx0 = valx1;
        x0 = x1;
        if ans < 0.0 { ans = 0.0 }
        valx1 = ptukey(ans, rr, cc, df, true)? - p;
        x1 = ans;
        if fabs(x1 - x0) < 0.0001 { return Ok(ans) }
    }
    Melder_warning("Maximum number of iterations exceeded.");
    Ok(ans)
}
pub fn NUMtukeyQ(q: f64, cc: f64, df: f64, rr: f64) -> R<f64> { ptukey(q, rr, cc, df, false) }
