// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LPC_and_Polynomial.cpp (David Weenink 1994-2024).
use crate::comun::*;
use crate::dwsys::Polynomial::Polynomial_create;
use crate::fon::Sampled_xToNearestIndex;
use praat_objetos::clases::{LPC_Frame, Polynomial, LPC};

pub fn LPC_Frame_to_Polynomial(me: &LPC_Frame) -> Polynomial {
    let n = me.nCoefficients as usize;
    let mut thee = Polynomial_create(-1.0, 1.0, n as integer);
    for i in 0..n { thee.coefficients[i] = me.a[n - 1 - i] }
    thee.coefficients[n] = 1.0;
    thee
}
pub fn LPC_to_Polynomial_slice(me: &LPC, time: f64) -> R<Polynomial> {
    let iFrame = clip(1, Sampled_xToNearestIndex(me, time).context(|| format!("{}: no Polynomial created.", messageName(me)))?, me.nx);
    Ok(LPC_Frame_to_Polynomial(&me.d_frames[iFrame as usize - 1]))
}
