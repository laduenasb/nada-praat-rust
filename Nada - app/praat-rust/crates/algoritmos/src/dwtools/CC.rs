// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/CC.cpp (David Weenink 1993-2024). CC_init y CC_Frame_init están en lpc/LPC_and_LFCC.
use crate::comun::*;
use crate::fon::*;
pub use crate::lpc::LPC_and_LFCC::{CC_Frame_init, CC_init, LFCC_create};
use praat_numeros::undefined;
use praat_objetos::clases::{Matrix, CC};

pub fn CC_getMaximumNumberOfCoefficientsUsed(me: &CC) -> integer { me.frame.iter().map(|f| f.numberOfCoefficients).max().unwrap_or(0) }
pub fn CC_to_Matrix(me: &CC) -> Matrix {
    let n = CC_getMaximumNumberOfCoefficientsUsed(me);
    let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, n as f64, n, 1.0, 1.0);
    for (i, f) in me.frame.iter().enumerate() { for (j, c) in f.c[..f.numberOfCoefficients as usize].iter().enumerate() { thee.z[(j + 1, i + 1)] = *c } }
    thee
}
/// (mínimo, máximo) de los cuadros de `startFrame` a `endFrame`; 0 y 0: todos.
pub fn CC_getNumberOfCoefficients_extrema(me: &CC, mut startFrame: integer, mut endFrame: integer) -> (integer, integer) {
    if startFrame == 0 && endFrame == 0 { startFrame = 1; endFrame = me.nx }
    let (a, b) = (startFrame.max(1), endFrame.min(me.nx));
    let mut r = (me.maximumNumberOfCoefficients, 0);
    for i in a..=b { let n = me.frame[i as usize - 1].numberOfCoefficients; r = (r.0.min(n), r.1.max(n)) }
    r
}
pub fn CC_getMinimumNumberOfCoefficients(me: &CC, a: integer, b: integer) -> integer { CC_getNumberOfCoefficients_extrema(me, a, b).0 }
pub fn CC_getMaximumNumberOfCoefficients(me: &CC, a: integer, b: integer) -> integer { CC_getNumberOfCoefficients_extrema(me, a, b).1 }
pub fn CC_getNumberOfCoefficients(me: &CC, frameNumber: integer) -> integer { if frameNumber < 1 || frameNumber > me.nx { 0 } else { me.frame[frameNumber as usize - 1].numberOfCoefficients } }
pub fn CC_getValueInFrame(me: &CC, frameNumber: integer, coeffNumber: integer) -> f64 {
    if frameNumber < 1 || frameNumber > me.nx { return undefined }
    let f = &me.frame[frameNumber as usize - 1];
    if coeffNumber > f.numberOfCoefficients { undefined } else { f.c[coeffNumber as usize - 1] }
}
pub fn CC_getValue(me: &CC, t: f64, coeffNumber: integer) -> R<f64> { Ok(CC_getValueInFrame(me, Sampled_xToNearestIndex(me, t)?, coeffNumber)) }
pub fn CC_getC0ValueInFrame(me: &CC, frameNumber: integer) -> f64 { if frameNumber < 1 || frameNumber > me.nx { undefined } else { me.frame[frameNumber as usize - 1].c0 } }
