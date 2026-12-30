// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LPC.cpp (David Weenink 1994-2024). Sin los dibujos.
use crate::comun::*;
use crate::fon::*;
use praat_numeros::{VECarea_from_rc, VECrc_from_lpc};
use praat_objetos::clases::{LPC_Frame, Matrix, LPC};

/// `resize` de LPC_def.h
pub fn resize(me: &mut LPC_Frame, n: integer) { me.a.resize(n as usize, 0.0); me.nCoefficients = n as i32; }
pub fn LPC_Frame_init(me: &mut LPC_Frame, nCoefficients: integer) {
    if nCoefficients != 0 { me.a = vec![0.0; nCoefficients as usize] }
    me.nCoefficients = me.a.len() as i32;
}
pub fn LPC_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, predictionOrder: integer, samplingPeriod: f64) -> LPC {
    let mut me = LPC { samplingPeriod, maxnCoefficients: predictionOrder as i32, d_frames: vec![LPC_Frame::default(); nt as usize], ..Default::default() };
    Sampled_init(&mut me, tmin, tmax, nt, dt, t1);
    me
}
pub fn LPC_createCompletelyInitialized(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, predictionOrder: integer, samplingPeriod: f64) -> LPC {
    let mut me = LPC_create(tmin, tmax, nt, dt, t1, predictionOrder, samplingPeriod);
    for f in &mut me.d_frames { LPC_Frame_init(f, predictionOrder) }
    me
}
fn a_matriz(me: &LPC, f: impl Fn(&[f64]) -> R<VEC>) -> R<Matrix> {
    let n = me.maxnCoefficients as integer;
    let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 0.5, 0.5 + n as f64, n, 1.0, 1.0);
    for (j, frame) in me.d_frames.iter().enumerate() { for (i, v) in f(&frame.a)?.iter().enumerate() { thee.z[(i + 1, j + 1)] = *v } }
    Ok(thee)
}
pub fn LPC_downto_Matrix_lpc(me: &LPC) -> R<Matrix> { a_matriz(me, |a| Ok(a.to_vec())) }
pub fn LPC_downto_Matrix_rc(me: &LPC) -> R<Matrix> { a_matriz(me, VECrc_from_lpc).context(|| format!("{}: no Matrix with relection coefficients created.", messageName(me))) }
pub fn LPC_downto_Matrix_area(me: &LPC) -> R<Matrix> { a_matriz(me, |a| Ok(VECarea_from_rc(&VECrc_from_lpc(a)?))).context(|| format!("{}: no Matrix with areas created.", messageName(me))) }
// ---- LPC.h
pub fn LPC_listAllGains(me: &LPC) -> Vec<f64> { me.d_frames.iter().map(|f| f.gain).collect() }
/// `frameNumber` tiene que ser válido.
pub fn LPC_listCoefficientsInFrame(me: &LPC, frameNumber: integer) -> Vec<f64> { me.d_frames[frameNumber as usize - 1].a.clone() }
pub fn LPC_listAllCoefficients(me: &LPC) -> praat_numeros::MAT {
    let mut m = praat_numeros::MAT::zero(me.maxnCoefficients as usize, me.nx as usize);
    for (i, f) in me.d_frames.iter().enumerate() { for (k, a) in f.a[..f.nCoefficients as usize].iter().enumerate() { m[(k + 1, i + 1)] = *a } }
    m
}
