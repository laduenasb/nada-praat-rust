// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LPC_and_Cepstrumc.cpp y LPC/Cepstrumc.cpp (creación) (David Weenink 1994-2024).
use super::LPC::{resize, LPC_Frame_init, LPC_create};
use crate::comun::*;
use crate::fon::Sampled_init;
use praat_numeros::{exp, log};
use praat_objetos::clases::{Cepstrumc, Cepstrumc_Frame, LPC_Frame, LPC};

pub fn Cepstrumc_Frame_init(me: &mut Cepstrumc_Frame, nCoefficients: integer) { me.nCoefficients = nCoefficients as i32; me.c = vec![0.0; nCoefficients as usize]; }
pub fn Cepstrumc_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, nCoefficients: integer, samplingFrequency: f64) -> Cepstrumc {
    let mut me = Cepstrumc { samplingFrequency, maxnCoefficients: nCoefficients as i32, frame: vec![Cepstrumc_Frame::default(); nt as usize], ..Default::default() };
    Sampled_init(&mut me, tmin, tmax, nt, dt, t1);
    me
}
pub fn LPC_Frame_into_Cepstrumc_Frame(me: &LPC_Frame, thee: &mut Cepstrumc_Frame) {
    let n = me.nCoefficients as integer;
    thee.c.resize(n as usize, 0.0);
    thee.nCoefficients = n as i32;
    thee.c0 = 0.5 * log(me.gain);
    if n == 0 { return }
    let (a, mut c) = (S1(&me.a), M1(&mut thee.c));
    c[1] = -a[1];
    for i in 2..=n {
        c[i] = 0.0;
        for k in 1..i { c[i] = fma(a[i - k] * c[k], k as f64, c[i]) }
        c[i] = -a[i] - c[i] / i as f64;
    }
}
/// Como en Praat, los coeficientes de `me` se multiplican y se vuelven a dividir: pueden cambiar en el último bit.
pub fn Cepstrumc_Frame_into_LPC_Frame(me: &mut Cepstrumc_Frame, thee: &mut LPC_Frame) {
    let n = me.nCoefficients as integer;
    resize(thee, n);
    thee.gain = exp(2.0 * me.c0);
    if n == 0 { return }
    let (mut c, mut a) = (M1(&mut me.c), M1(&mut thee.a));
    a[1] = -c[1];
    for i in 2..=n { c[i] *= i as f64 }
    for i in 2..=n {
        a[i] = c[i];
        for j in 1..i { a[i] = fma(a[j], c[i - j], a[i]) }
        a[i] /= -i as f64;
    }
    for i in 2..=n { c[i] /= i as f64 }
}
pub fn LPC_to_Cepstrumc(me: &LPC) -> R<Cepstrumc> {
    let mut thee = Cepstrumc_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.maxnCoefficients as integer, 1.0 / me.samplingPeriod);
    for (l, c) in me.d_frames.iter().zip(&mut thee.frame) { Cepstrumc_Frame_init(c, l.nCoefficients as integer); LPC_Frame_into_Cepstrumc_Frame(l, c); }
    Ok(thee)
}
pub fn Cepstrumc_to_LPC(me: &mut Cepstrumc) -> R<LPC> {
    let mut thee = LPC_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.maxnCoefficients as integer, 1.0 / me.samplingFrequency);
    for (c, l) in me.frame.iter_mut().zip(&mut thee.d_frames) { LPC_Frame_init(l, c.nCoefficients as integer); Cepstrumc_Frame_into_LPC_Frame(c, l); }
    Ok(thee)
}
