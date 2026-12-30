// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_and_MultiSampledSpectrogram.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn MultiSampledSpectrogram_to_Sound(me: &MultiSampledSpectrogram, log: bool) -> R<Sound> {
    (|| -> R<Sound> {
        let spectrum = MultiSampledSpectrogram_to_Spectrum(me, log)?;
        let mut thee = Spectrum_to_Sound(&spectrum)?;
        let synthesizedDuration = thee.xmax - thee.xmin;
        let wantedDuration = me.tmax - me.tmin;
        if synthesizedDuration > wantedDuration {
            let mut part = Sound_extractPart(&thee, 0.0, wantedDuration, kSound_windowShape::RECTANGULAR, 1.0, false)?;
            part.xmin = me.tmin;
            part.xmax = me.tmax;
            thee = part;
        } else if synthesizedDuration == wantedDuration {
            thee.xmin = me.tmin;
            thee.xmax = me.tmax;
        } else {
            return throw("The synthesized number of samples is too low!");
        }
        Ok(thee)
    })().context(|| format!("{}: could not create Sound.", messageName(me)))
}
pub fn Sound_to_ConstantQLog2FSpectrogram(me: &Sound, lowestFrequency: f64, mut fmax: f64, numberOfBinsPerOctave: i64, frequencyResolutionInBins: f64, mut timeOversamplingFactor: f64, filterShape: kSound_windowShape) -> R<ConstantQLog2FSpectrogram> {
    (|| -> R<ConstantQLog2FSpectrogram> {
        let nyquistFrequency = 0.5 / me.dx;
        if fmax <= 0.0 || fmax > nyquistFrequency {
            fmax = nyquistFrequency;
        }
        if !(lowestFrequency < fmax) { return throw(format!("The lowest frequency should be smaller than the maximum frequency ({} Hz).", d(fmax))); }
        if !(frequencyResolutionInBins > 0.0) { return throw("The frequency resolution should be larger than zero."); }
        Melder_clipLeft(1.0, &mut timeOversamplingFactor);
        let mut thee = ConstantQLog2FSpectrogram_create(me.xmin, me.xmax, lowestFrequency, fmax, numberOfBinsPerOctave, frequencyResolutionInBins)?;
        let him = Sound_and_MultiSampledSpectrogram_to_Spectrum(me, &thee, true)?;
        Spectrum_into_MultiSampledSpectrogram(&him, &mut thee, true, timeOversamplingFactor, filterShape)?;
        Ok(thee)
    })().context(|| format!("{}: cannot create ConstantQLog2FSpectrogram.", messageName(me)))
}
pub fn Sound_to_GaborSpectrogram(me: &Sound, mut fmax: f64, filterBandwidth: f64, frequencyStep: f64, timeOversamplingFactor: f64, filterShape: kSound_windowShape) -> R<GaborSpectrogram> {
    (|| -> R<GaborSpectrogram> {
        let nyquistFrequency = 0.5 / me.dx;
        let mut resample = true;
        if fmax <= 0.0 || fmax >= nyquistFrequency {
            fmax = nyquistFrequency;
            resample = false;
        }
        let mut thee = GaborSpectrogram_create(me.xmin, me.xmax, fmax, filterBandwidth, frequencyStep)?;
        let mut resampled: Sound = Default::default();
        if resample {
            resampled = Sound_resample(me, 2.0 * fmax, 50)?;
        }
        let him = Sound_to_Spectrum(if resample { &resampled } else { me }, true)?;
        Spectrum_into_MultiSampledSpectrogram(&him, &mut thee, false, timeOversamplingFactor, filterShape)?;
        Ok(thee)
    })().context(|| format!("{}: cannot create GaborSpectrogram.", messageName(me)))
}
