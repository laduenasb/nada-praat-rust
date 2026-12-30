// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LineSpectralFrequencies.cpp (David Weenink 2016-2024). Sin los dibujos.
use crate::comun::*;
use crate::fon::*;
use praat_objetos::clases::{LineSpectralFrequencies, LineSpectralFrequencies_Frame, Matrix};

pub fn LineSpectralFrequencies_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, numberOfFrequencies: integer, maximumFrequency: f64) -> LineSpectralFrequencies {
    let mut me = LineSpectralFrequencies { maximumFrequency, maximumNumberOfFrequencies: numberOfFrequencies, d_frames: vec![LineSpectralFrequencies_Frame::default(); nt as usize], ..Default::default() };
    Sampled_init(&mut me, tmin, tmax, nt, dt, t1);
    me
}
pub fn LineSpectralFrequencies_downto_Matrix(me: &LineSpectralFrequencies) -> Matrix {
    let n = me.maximumNumberOfFrequencies;
    let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 0.5, 0.5 + n as f64, n, 1.0, 1.0);
    for (j, f) in me.d_frames.iter().enumerate() { for (i, v) in f.frequencies.iter().enumerate() { thee.z[(i + 1, j + 1)] = *v } }
    thee
}
// ---- LineSpectralFrequencies.h
/// `frameNumber` tiene que ser válido. Praat se detiene si el cuadro no tiene el máximo de frecuencias.
pub fn LineSpectralFrequencies_listFrequenciesInFrame(me: &LineSpectralFrequencies, frameNumber: integer) -> Vec<f64> { me.d_frames[frameNumber as usize - 1].frequencies.clone() }
pub fn LineSpectralFrequencies_listAllFrequencies(me: &LineSpectralFrequencies) -> praat_numeros::MAT {
    let mut m = praat_numeros::MAT::zero(me.maximumNumberOfFrequencies as usize, me.nx as usize);
    for (i, f) in me.d_frames.iter().enumerate() { for (k, a) in f.frequencies[..f.numberOfFrequencies as usize].iter().enumerate() { m[(k + 1, i + 1)] = *a } }
    m
}
