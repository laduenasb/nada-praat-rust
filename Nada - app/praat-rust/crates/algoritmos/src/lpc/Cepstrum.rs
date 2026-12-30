// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Cepstrum.cpp (David Weenink 1994-2023). Sin las órdenes de dibujo.
use crate::comun::*;
use crate::fon::Matrix_init;
use praat_numeros::{fabs, log10, undefined};
use praat_objetos::clases::Cepstrum;

pub fn Cepstrum_create(qmax: f64, nq: integer) -> Cepstrum {
    let mut me = Cepstrum::default();
    Matrix_init(&mut me, 0.0, qmax, nq, qmax / (nq - 1) as f64, 0.0, 1.0, 1.0, 1, 1.0, 1.0);
    me
}
pub fn Cepstrum_getValueAtSample(me: &Cepstrum, isamp: integer, which: integer, units: i32) -> f64 {
    if which != 1 { return undefined }
    let z = me.z[(1, isamp as usize)];
    if units == 0 { z } else { 20.0 * log10(fabs(z) + 1e-30) }
}
