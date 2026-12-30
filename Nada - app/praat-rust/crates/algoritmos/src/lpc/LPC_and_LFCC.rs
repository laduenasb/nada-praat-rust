// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LPC_and_LFCC.cpp (David Weenink 1994-2024), con LFCC_create y CC_Frame_init de dwtools/CC.cpp y LFCC.cpp.
use super::LPC::{resize, LPC_Frame_init, LPC_create};
use crate::comun::*;
use crate::fon::Sampled_init;
use praat_numeros::{exp, log};
use praat_objetos::clases::{CC_Frame, LPC_Frame, CC, LFCC, LPC};

pub fn CC_init(me: &mut CC, tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, numberOfCoefficients: integer, fmin: f64, fmax: f64) {
    me.fmin = fmin;
    me.fmax = fmax;
    me.maximumNumberOfCoefficients = numberOfCoefficients;
    Sampled_init(me, tmin, tmax, nt, dt, t1);
    me.frame = vec![CC_Frame::default(); nt as usize];
}
pub fn CC_Frame_init(me: &mut CC_Frame, numberOfCoefficients: integer) { me.numberOfCoefficients = numberOfCoefficients; me.c = vec![0.0; numberOfCoefficients as usize]; }
pub fn LFCC_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, numberOfCoefficients: integer, fmin: f64, fmax: f64) -> LFCC {
    let mut me = LFCC::default();
    CC_init(&mut me, tmin, tmax, nt, dt, t1, numberOfCoefficients, fmin, fmax);
    me
}
pub fn LPC_Frame_into_CC_Frame(me: &LPC_Frame, thee: &mut CC_Frame) {
    let nc = me.nCoefficients as integer;
    thee.c.resize(nc as usize, 0.0);
    thee.numberOfCoefficients = nc;
    thee.c0 = 0.5 * log(me.gain);
    if nc < 1 { return }
    let (a, mut c) = (S1(&me.a), M1(&mut thee.c));
    c[1] = -a[1];
    for n in 2..=nc {
        let mut s = Largo::from(0.0);
        for k in 1..n { s += Largo::from(a[k] * c[n - k] * (n - k) as f64) }
        c[n] = (Largo::from(-a[n]) - s / Largo::from(n as f64)).into();
    }
}
pub fn CC_Frame_into_LPC_Frame(me: &CC_Frame, thee: &mut LPC_Frame) {
    let n = me.numberOfCoefficients;
    resize(thee, n);
    if n < 1 { return }
    thee.gain = exp(2.0 * me.c0);
    let (c, mut a) = (S1(&me.c), M1(&mut thee.a));
    a[1] = -c[1];
    for i in 2..=n {
        let mut ai = Largo::from(c[i] * i as f64);
        for j in 1..i { ai += Largo::from(a[j] * c[i - j] * (i - j) as f64) }
        a[i] = -f64::from(ai / Largo::from(i as f64));
    }
}
pub fn LPC_to_LFCC(me: &LPC, mut numberOfCoefficients: integer) -> R<LFCC> {
    if numberOfCoefficients < 1 { numberOfCoefficients = me.maxnCoefficients as integer }
    let mut thee = LFCC_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, numberOfCoefficients, 0.0, 0.5 / me.samplingPeriod);
    for (l, c) in me.d_frames.iter().zip(&mut thee.frame) { CC_Frame_init(c, numberOfCoefficients); LPC_Frame_into_CC_Frame(l, c); }
    Ok(thee)
}
pub fn LFCC_to_LPC(me: &CC, mut numberOfCoefficients: integer) -> R<LPC> {
    if numberOfCoefficients < 1 { numberOfCoefficients = me.maximumNumberOfCoefficients }
    numberOfCoefficients = numberOfCoefficients.min(me.maximumNumberOfCoefficients);
    let mut thee = LPC_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, numberOfCoefficients, 0.5 / me.fmax);
    for (c, l) in me.frame.iter().zip(&mut thee.d_frames) { LPC_Frame_init(l, numberOfCoefficients); CC_Frame_into_LPC_Frame(c, l); }
    Ok(thee)
}
