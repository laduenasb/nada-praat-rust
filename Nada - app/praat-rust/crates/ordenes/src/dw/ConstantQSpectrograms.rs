// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/ConstantQSpectrograms.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn ConstantQLog2FSpectrogram_create(tmin: f64, tmax: f64, f1: f64, fmax: f64, numberOfBinsPerOctave: i64, frequencyResolutionInBins: f64) -> R<ConstantQLog2FSpectrogram> {
    (|| -> R<ConstantQLog2FSpectrogram> {
        let mut me = ConstantQLog2FSpectrogram::default();
        let log2_dy = 1.0 / numberOfBinsPerOctave as f64;
        let numberOfBins = Melder_iroundDown(log2(fmax / f1) * numberOfBinsPerOctave as f64)?;
        if !(numberOfBins > 1) { return throw("The number of bins should be larger than 1."); }
        let log2_ymin = log2(f1);
        let log2_f1 = fma(0.5, log2_dy, log2_ymin);
        let log2_ymax = log2(fmax);
        MultiSampledSpectrogram_init(&mut me, tmin, tmax, log2_ymin, log2_ymax, numberOfBins, log2_dy, log2_f1, frequencyResolutionInBins);
        Ok(me)
    })().context(|| "Could not create ConstantQLog2FSpectrogram.".into())
}
// REVISAR: función exp2
pub fn ConstantQLog2FSpectrogram_getQualityFactor(me: &ConstantQLog2FSpectrogram) -> f64 {
    let a = exp2(me.frequencyResolutionInBins * me.dx);
    1.0 / (a - 1.0 / a)
}
pub fn ConstantQLog2FSpectrogram_translateSpectrum(me: &ConstantQLog2FSpectrogram, fromTime: f64, toTime: f64, mut fromFrequency: f64, shiftNumberOfBins: f64) -> R<ConstantQLog2FSpectrogram> {
    (|| -> R<ConstantQLog2FSpectrogram> {
        let mut thee = copia(me);
        if shiftNumberOfBins == 0.0 {
            return Ok(thee);
        }
        if !(fabs(shiftNumberOfBins) < me.nx as f64) { return throw(format!("The shift should not be larger than the number of frequency bins ({}).", me.nx)); }
        fromFrequency = (if fromFrequency <= 0.0 { (if shiftNumberOfBins > 0.0 { me.x1 } else { me.xmax }) } else { de_hertz(true, fromFrequency) });
        if shiftNumberOfBins > 0.0 {
            let ifreqFrom = Sampled_xToHighIndex(me, fromFrequency)?;
            let int_shiftNumberofBins = shiftNumberOfBins as i64;
            let lowestBin = max(1, ifreqFrom - int_shiftNumberofBins);
            for ifreq in (lowestBin..=me.nx).rev() {
                let to_bin = &mut thee.frequencyBins.at[u(ifreq)];
                let from_index = ifreq - int_shiftNumberofBins;
                let mut itmin = 0;
                let mut itmax = 0;
                if Sampled_getWindowSamples(to_bin, fromTime, toTime, &mut itmin, &mut itmax) > 0 && from_index > 0 {
                    let from_bin = &me.frequencyBins.at[u(from_index)];
                    for index in itmin..=itmax {
                        let time = Sampled_indexToX(to_bin, index);
                        let newValue = FrequencyBin_getValueAtX(from_bin, time, kVector_valueInterpolation::SINC70);
                        if isdefined(newValue) {
                            to_bin.z[p(1, index)] = newValue;
                        }
                    }
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: shift not completed.", messageName(me)))
}
pub fn GaborSpectrogram_create(tmin: f64, tmax: f64, fmax: f64, filterBandwidth: f64, df: f64) -> R<GaborSpectrogram> {
    (|| -> R<GaborSpectrogram> {
        let mut me = GaborSpectrogram::default();
        if !(filterBandwidth <= fmax) { return throw(format!("The filter bandwidth should not exceed {}.", d(fmax))); }
        let numberOfFrequencyBins = Melder_ifloor((fmax - filterBandwidth) / df)? + 1;
        let f1 = 0.5 * fma(-((numberOfFrequencyBins - 1) as f64), df, fmax);
        let frequencyResolutionBins = 0.5 * filterBandwidth / df;
        MultiSampledSpectrogram_init(&mut me, tmin, tmax, 0.0, fmax, numberOfFrequencyBins, df, f1, frequencyResolutionBins);
        Ok(me)
    })().context(|| "Could not create GaborSpectrogram.".into())
}
