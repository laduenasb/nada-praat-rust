// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LPC_to_Spectrogram.cpp (David Weenink 1994-2024), con Spectrogram_create de fon/Spectrogram.cpp.
use super::LPC_to_Spectrum::LPC_to_Spectrum;
use crate::comun::*;
use crate::fon::*;
use praat_objetos::clases::{Spectrogram, LPC};

pub fn Spectrogram_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, fmin: f64, fmax: f64, nf: integer, df: f64, f1: f64) -> Spectrogram {
    let mut me = Spectrogram::default();
    Matrix_init(&mut me, tmin, tmax, nt, dt, t1, fmin, fmax, nf, df, f1);
    me
}
pub fn LPC_to_Spectrogram(me: &LPC, mut dfMin: f64, bandwidthReduction: f64, deEmphasisFrequency: f64) -> R<Spectrogram> {
    let samplingFrequency = 1.0 / me.samplingPeriod;
    let mut nfft = 2;
    if dfMin <= 0.0 { nfft = 512; dfMin = samplingFrequency / 512.0; }
    while samplingFrequency / nfft as f64 > dfMin || nfft <= me.maxnCoefficients as integer { nfft *= 2 }
    let mut thee = Spectrogram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 0.0, samplingFrequency / 2.0, nfft / 2 + 1, samplingFrequency / nfft as f64, 0.0);
    for iframe in 1..=me.nx {
        let spec = LPC_to_Spectrum(me, Sampled_indexToX(me, iframe), dfMin, bandwidthReduction, deEmphasisFrequency).context(|| format!("{}: no Spectrogram created.", messageName(me)))?;
        for j in 1..=spec.nx as usize { let (re, im) = (spec.z[(1, j)], spec.z[(2, j)]); thee.z[(j, iframe as usize)] = fma(re, re, im * im); }
    }
    Ok(thee)
}
