// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Spectrum_and_MultiSampledSpectrogram.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
fn suma(x: &mut [f64], desde: i64, w: &[f64]) { for (j, w) in w.iter().enumerate() { x[u(desde + j as i64)] += w } }
fn rellena(thee: &mut Spectrum, fbin: &FrequencyBin, flow: f64, fhigh: f64, iflow: &mut i64, ifhigh: &mut i64) -> R<()> {
    let sound = FrequencyBin_to_Sound(fbin)?;
    let filter = Sound_to_Spectrum(&sound, false)?;
    Sampled_getWindowSamples(thee, flow, fhigh, iflow, ifhigh);
    let extraSample = if *iflow > 1 { 1 } else { 0 };
    for r in 1..=2 { for j in 0..=*ifhigh - *iflow { thee.z[p(r, *iflow + j)] += filter.z[p(r, 1 + extraSample + j)] } }
    Ok(())
}
// REVISAR: función Spectrum_to_AnalyticSound_demodulateBand
pub fn Spectrum_into_MultiSampledSpectrogram(me: &Spectrum, thee: &mut MultiSampledSpectrogram, log: bool, approximateTimeOverSampling: f64, filterShape: kSound_windowShape) -> R<()> {
    (|| -> R<()> {
        let maximumFilterSize = me.nx;
        let mut window = vec![0.0; (maximumFilterSize) as usize];
        thee.numberOfSpectralValues = me.nx;
        thee.frequencyAmplifications = vec![0.0; (thee.numberOfSpectralValues) as usize];
        for ifreq in 1..=thee.nx {
            let mut spectrum_fmin = 0.0;
            let mut spectrum_fmax = 0.0;
            MultiSampledSpectrogram_getFrequencyBand(thee, log, ifreq, Some(&mut spectrum_fmin), Some(&mut spectrum_fmax));
            let mut spectrum_imin = 0;
            let mut spectrum_imax = 0;
            let mut numberOfSpectralValues = Sampled_getWindowSamples(me, spectrum_fmin, spectrum_fmax, &mut spectrum_imin, &mut spectrum_imax);
            if !(numberOfSpectralValues > 0) { return throw(format!("The number of spectral values for bin number {} should be larger than zero.", ifreq)); }
            window.resize(numberOfSpectralValues as usize, 0.0);
            alg::windowShape_into_VEC(praat_algoritmos::fon::kSound_windowShape(filterShape.0), &mut window);
            let mut him = Spectrum_to_AnalyticSound_demodulateBand(me, spectrum_imin, spectrum_imax, approximateTimeOverSampling, &window)?;
            suma(&mut thee.frequencyAmplifications, spectrum_imin, &window);
            let mut bin = FrequencyBin_create(thee.tmin, thee.tmax, him.nx, him.dx, him.x1)?;
            bin.z = him.z.clone();
            thee.frequencyBins.at.push(bin);
            if ifreq == 1 {
                let mut numberOfRestSamples = Sampled_getWindowSamples(me, me.xmin, 0.5 * (spectrum_fmin + spectrum_fmax), &mut spectrum_imin, &mut spectrum_imax);
                let mut newWindowSize = min(numberOfRestSamples, window.len() as i64 / 2);
                let partialWindow = part(&window, window.len() as i64 - newWindowSize + 1, window.len() as i64);
                him = Spectrum_to_AnalyticSound_demodulateBand(me, spectrum_imin, spectrum_imax, approximateTimeOverSampling, partialWindow)?;
                suma(&mut thee.frequencyAmplifications, spectrum_imax - newWindowSize + 1, partialWindow);
                if numberOfRestSamples > newWindowSize {
                    for v_ in part_mut(&mut thee.frequencyAmplifications, 1, spectrum_imax - newWindowSize).iter_mut() { *v_ += 1.0; }
                }
                thee.zeroBin = Some(Box::new(FrequencyBin_create(thee.tmin, thee.tmax, him.nx, him.dx, him.x1)?));
                thee.zeroBin.as_mut().unwrap().z = him.z.clone();
            }
            if ifreq == thee.nx {
                let numberOfRestSamples = Sampled_getWindowSamples(me, 0.5 * (spectrum_fmin + spectrum_fmax), me.xmax, &mut spectrum_imin, &mut spectrum_imax);
                let newWindowSize = min(numberOfRestSamples, window.len() as i64 / 2);
                let partialWindow = part(&window, 1, newWindowSize);
                him = Spectrum_to_AnalyticSound_demodulateBand(me, spectrum_imin, spectrum_imax, approximateTimeOverSampling, partialWindow)?;
                suma(&mut thee.frequencyAmplifications, spectrum_imin, partialWindow);
                if numberOfRestSamples > newWindowSize {
                    for v_ in part_mut(&mut thee.frequencyAmplifications, spectrum_imin + newWindowSize, spectrum_imax).iter_mut() { *v_ += 1.0; }
                }
                thee.nyquistBin = Some(Box::new(FrequencyBin_create(thee.tmin, thee.tmax, him.nx, him.dx, him.x1)?));
                thee.nyquistBin.as_mut().unwrap().z = him.z.clone();
            }
        }
        Ok(())
    })().context(|| format!("{}: cannot calculate MultiSampledSpectrogram.", messageName(me)))
}
// REVISAR: función ]; función fillSpectrumPart; instrucción: esperaba ; y hay: & ] ( FrequencyBin fbin ) { autoSound sound = FrequencyBin_to_Sound ( fbin ); nombre FrequencyBin; nombre [; nombre fbin
pub fn MultiSampledSpectrogram_to_Spectrum(me: &MultiSampledSpectrogram, log: bool) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        let duration = me.tmax - me.tmin;
        let nyquistFrequency = a_hertz(log, me.xmax);
        let samplingFrequency = 2.0 * nyquistFrequency;
        let numberOfSamples = Melder_iround(duration * samplingFrequency)?;
        let numberOfFFTSamples = Melder_clippedLeft(2, Melder_iroundUpToPowerOfTwo(numberOfSamples));
        let numberOfSpectralValues = numberOfFFTSamples / 2 + 1;
        let mut thee = Spectrum_create(nyquistFrequency, numberOfSpectralValues)?;
        for ifreq in 1..=me.nx {
            let mut iflow = 0;
            let mut ifhigh = 0;
            let frequencyBin = &me.frequencyBins.at[u(ifreq)];
            let mut flow = 0.0;
            let mut fhigh = 0.0;
            MultiSampledSpectrogram_getFrequencyBand(me, log, ifreq, Some(&mut flow), Some(&mut fhigh));
            rellena(&mut thee, frequencyBin, flow, fhigh, &mut iflow, &mut ifhigh)?;
            if ifreq == 1 {
                fhigh = 0.5 * (flow + fhigh);
                flow = 0.0;
                rellena(&mut thee, me.zeroBin.as_ref().unwrap(), flow, fhigh, &mut iflow, &mut ifhigh)?;
            }
            if ifreq == me.nx {
                flow = 0.5 * (flow + fhigh);
                fhigh = a_hertz(log, me.xmax);
                rellena(&mut thee, me.nyquistBin.as_ref().unwrap(), flow, fhigh, &mut iflow, &mut ifhigh)?;
            }
        }
        thee.z[p(2, numberOfSpectralValues)] = 0.0;
        for ifreq in 1..=me.frequencyAmplifications.len() as i64 {
            if me.frequencyAmplifications[u(ifreq)] > 0.0 {
                thee.z[p(1, ifreq)] /= me.frequencyAmplifications[u(ifreq)];
                thee.z[p(2, ifreq)] /= me.frequencyAmplifications[u(ifreq)];
            }
        }
        Ok(thee)
    })().context(|| format!("{}: cannot convert to Spectrum.", messageName(me)))
}
pub fn Sound_and_MultiSampledSpectrogram_to_Spectrum(me: &Sound, thee: &MultiSampledSpectrogram, log: bool) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        let mut him: Spectrum = Default::default();
        let nyquistFrequency = 0.5 / me.dx;
        let maximumFrequency = a_hertz(log, thee.xmax);
        if maximumFrequency < nyquistFrequency {
            let resampled = Sound_resample(me, 2.0 * maximumFrequency, 50)?;
            him = Sound_to_Spectrum(&resampled, true)?;
        } else {
            him = Sound_to_Spectrum(me, true)?;
        }
        Ok(him)
    })().context(|| format!("{} and{} cannot create a Spectrum.", messageName(me), messageName(thee)))
}
pub fn MultiSampledSpectrogram_to_Sound_frequencyBin(me: &MultiSampledSpectrogram, log: bool, frequencyBinNumber: i64) -> R<Sound> {
    (|| -> R<Sound> {
        if !(frequencyBinNumber > 0 && frequencyBinNumber <= me.nx) { return throw(format!("The frequency bin number should be in the interval from 1 to {}.", me.nx)); }
        let frequencyBin = &me.frequencyBins.at[u(frequencyBinNumber)];
        Ok(FrequencyBin_to_Sound(frequencyBin)?)
    })().context(|| format!("{}: could not create Sound from frequency bin {}.", messageName(me), frequencyBinNumber))
}
pub fn MultiSampledSpectrogram_to_AnalyticSound_frequencyBin(me: &MultiSampledSpectrogram, log: bool, frequencyBinNumber: i64) -> R<AnalyticSound> {
    (|| -> R<AnalyticSound> {
        if !(frequencyBinNumber > 0 && frequencyBinNumber <= me.nx) { return throw(format!("The frequency bin number should be in the interval from 1 to {}.", me.nx)); }
        let frequencyBin = &me.frequencyBins.at[u(frequencyBinNumber)];
        Ok(FrequencyBin_to_AnalyticSound(frequencyBin)?)
    })().context(|| format!("{}: could not create Sound from frequency bin {}.", messageName(me), frequencyBinNumber))
}
