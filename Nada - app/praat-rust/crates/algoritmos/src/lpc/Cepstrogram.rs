// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Cepstrogram.cpp (David Weenink 2013-2017).
use crate::comun::*;
use crate::fon::Matrix_init;
use praat_objetos::clases::Cepstrogram;

pub fn Cepstrogram_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, qmin: f64, qmax: f64, nq: integer, dq: f64, q1: f64) -> Cepstrogram {
    let mut me = Cepstrogram::default();
    Matrix_init(&mut me, tmin, tmax, nt, dt, t1, qmin, qmax, nq, dq, q1);
    me
}
