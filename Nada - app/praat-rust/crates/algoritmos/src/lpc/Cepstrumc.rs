// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Cepstrumc.cpp (David Weenink 1994-2020), sin Cepstrumc_to_DTW, que necesita dwtools/DTW.
use crate::comun::*;
use crate::fon::{Matrix_create, Sampled_init};
use praat_objetos::clases::{Cepstrumc, Cepstrumc_Frame, Matrix};

/// `c` va de 1 a n y c0 va aparte, como en el archivo de Praat.
pub fn Cepstrumc_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, nCoefficients: integer, samplingFrequency: f64) -> Cepstrumc {
    let mut me = Cepstrumc::default();
    me.samplingFrequency = samplingFrequency;
    me.maxnCoefficients = nCoefficients as i32;
    Sampled_init(&mut me, tmin, tmax, nt, dt, t1);
    me.frame = vec![Cepstrumc_Frame::default(); nt as usize];
    me
}
/// Praat escribe la fila j con c [j - 1], y c empieza en 1: la fila 1 (c [0]) lee la memoria anterior al vector (basura, casi siempre 0); aquí queda en 0.
pub fn Cepstrumc_to_Matrix(me: &Cepstrumc) -> Matrix {
    let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 0.0, me.maxnCoefficients as f64, me.maxnCoefficients as integer + 1, 1.0, 0.0);
    for (i, f) in me.frame.iter().enumerate() { for j in 2..=f.nCoefficients as usize + 1 { thee.z[(j, i + 1)] = f.c[j - 2] } }
    thee
}
