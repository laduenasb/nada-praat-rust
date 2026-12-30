// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Spectrum_and_AnalyticSound.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn Spectrum_to_AnalyticSound(me: &mut Spectrum) -> R<AnalyticSound> {
    (|| -> R<AnalyticSound> {
        let mut him = Spectrum_to_Sound(me)?;
        let mut thee = AnalyticSound_create(him.xmin, him.xmax, him.nx, him.dx, him.x1)?;
        asigna(thee.z.row_mut(1 as usize), him.z.row(1 as usize));
        alg::Spectrum_shiftPhaseBy90Degrees(me);
        him = Spectrum_to_Sound(me)?;
        asigna(thee.z.row_mut(2 as usize), him.z.row(1 as usize));
        alg::Spectrum_unshiftPhaseBy90Degrees(me);
        Ok(thee)
    })().context(|| format!("{}: could not create AnalyticSound.", messageName(me)))
}
pub fn Spectrum_to_AnalyticSound_demodulateBand(me: &Spectrum, mut startSample: i64, mut endSample: i64, approximateOverSampling: f64, window: &[f64]) -> R<AnalyticSound> {
    (|| -> R<AnalyticSound> {
        Melder_clipLeft(1, &mut startSample);
        Melder_clipRight(&mut endSample, me.nx);
        if !(startSample < endSample) { return throw("The start spectral sample should lie before the end spectral sample."); }
        let extraSpectralSample = (if startSample > 1 { 1 } else { 0 });
        let numberOfSamplesFromSpectrum = endSample - startSample + 1;
        if !(window.len() as i64 <= numberOfSamplesFromSpectrum) { return throw("The window size should not exceed the number of selected spectral values."); }
        let numberOfValuesInBand = extraSpectralSample + (if approximateOverSampling <= 1.0 { numberOfSamplesFromSpectrum } else { Melder_iroundUp(approximateOverSampling * numberOfSamplesFromSpectrum as f64)? });
        let numberOfSamplesFFT = Melder_iroundUpToPowerOfTwo(numberOfValuesInBand);
        let numberOfFrequencies = numberOfSamplesFFT + 1;
        let demod_fmax = me.dx * numberOfSamplesFFT as f64;
        let mut demodSpectrum = Spectrum_create(demod_fmax, numberOfFrequencies)?;
        for r in 1..=2 { for j in 0..numberOfSamplesFromSpectrum { demodSpectrum.z[p(r, 1 + extraSpectralSample + j)] = me.z[p(r, startSample + j)] } }
        if window.len() as i64 > 0 {
            let startWindowing = (if startSample == 1 { numberOfSamplesFromSpectrum - window.len() as i64 + 1 } else { 2 });
            for r in 1..=2 { for (j, w) in window.iter().enumerate() { demodSpectrum.z[p(r, startWindowing + j as i64)] *= w } }
        }
        Ok(Spectrum_to_AnalyticSound(&mut demodSpectrum)?)
    })().context(|| format!("{}: could not create AnalyticSound.", messageName(me)))
}
