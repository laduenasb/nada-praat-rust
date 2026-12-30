// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/ComplexSpectrogram.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn ComplexSpectrogram_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64, fmin: f64, fmax: f64, nf: i64, df: f64, f1: f64) -> R<ComplexSpectrogram> {
    (|| -> R<ComplexSpectrogram> {
        let mut me = ComplexSpectrogram::default();
        Matrix_init(&mut me, tmin, tmax, nt, dt, t1, fmin, fmax, nf, df, f1)?;
        me.phase = MAT::zero((me.ny) as usize, (me.nx) as usize);
        Ok(me)
    })().context(|| "ComplexSpectrogram not created.".into())
}
pub fn newVEChanning(size: i64) -> Vec<f64> {
    let mut window = vec![0.0; (size) as usize];
    for i in 1..=size {
        window[u(i)] = 0.5 * (1.0 - cos(NUM2pi * (i as f64 - 0.5) / size as f64));
    }
    window
}
pub fn Sound_to_ComplexSpectrogram(me: &Sound, windowLength: f64, mut maximumFrequency: f64) -> R<ComplexSpectrogram> {
    (|| -> R<ComplexSpectrogram> {
        if !(me.ny == 1) { return throw("The sound should have onely one channel."); }
        let samplingFrequency = 1.0 / me.dx;
        let nyquistFrequency = 0.5 / me.dx;
        let myDuration = me.xmax - me.xmin;
        if !(windowLength <= myDuration) { return throw("The sound is too short: it should be at least as long as one window length."); }
        if maximumFrequency == 0.0 {
            maximumFrequency = nyquistFrequency;
        }
        if !(maximumFrequency <= nyquistFrequency) { return throw(format!("The maximum frequency should not exceed {} Hz.", d(nyquistFrequency))); }
        let mut nsamp_window = Melder_ifloor(windowLength / me.dx)?;
        let window = newVEChanning(nsamp_window);
        let halfnsamp_window = nsamp_window / 2 - 1;
        nsamp_window = halfnsamp_window * 2;
        if !(nsamp_window > 1) { return throw("There should be at least two samples in the window."); }
        let mut numberOfFrames = 0;
        let timeStep = 0.5 * windowLength;
        let mut t1 = 0.0;
        Sampled_shortTermAnalysis(me, windowLength, timeStep, &mut numberOfFrames, &mut t1)?;
        let numberOfFrequencies = halfnsamp_window + 1;
        let df = samplingFrequency / (numberOfFrequencies - 1) as f64;
        let mut thee = ComplexSpectrogram_create(me.xmin, me.xmax, numberOfFrames, timeStep, t1, 0.0, maximumFrequency, numberOfFrequencies, df, 0.0)?;
        let mut analysisWindow = Sound_create(1, 0.0, nsamp_window as f64 * me.dx, nsamp_window, me.dx, 0.5 * me.dx)?;
        for iframe in 1..=numberOfFrames {
            let tmid = Sampled_indexToX(&thee, iframe);
            let leftSample = Sampled_xToLowIndex(me, tmid)?;
            let rightSample = (leftSample + 1) as f64;
            let startSample = (rightSample - halfnsamp_window as f64) as i64;
            let endSample = startSample + nsamp_window - 1;
            asigna(analysisWindow.z.row_mut(1 as usize), part(&me.z.row(1 as usize), startSample, endSample));
            for (a, b) in analysisWindow.z.row_mut(1).iter_mut().zip(part(&window, 1, nsamp_window)) { *a *= b }
            let spec = Sound_to_Spectrum(&analysisWindow, false)?;
            thee.z[p(1, iframe)] = spec.z[p(1, 1)] * spec.z[p(1, 1)];
            thee.phase[p(1, iframe)] = 0.0;
            for ifreq in 2..=numberOfFrequencies - 1 {
                let x = spec.z[p(1, ifreq)];
                let y = spec.z[p(2, ifreq)];
                thee.z[p(ifreq, iframe)] = fma(x, x, y * y);
                thee.phase[p(ifreq, iframe)] = atan2(y, x);
            }
            thee.z[p(numberOfFrequencies, iframe)] = spec.z[p(1, numberOfFrequencies)] * spec.z[p(1, numberOfFrequencies)];
            thee.phase[p(numberOfFrequencies, iframe)] = 0.0;
        }
        Ok(thee)
    })().context(|| format!("{}: no ComplexSpectrogram created.", messageName(me)))
}
pub fn ComplexSpectrogram_to_Sound(me: &ComplexSpectrogram, stretchFactor: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let samplingFrequency = 2.0 * me.ymax;
        let lastFrequency = fma((me.ny - 1) as f64, me.dy, me.y1);
        let lastPhase = me.phase[p(me.ny, 1)];
        let originalNumberOfSamplesProbablyOdd = (lastPhase != 0.0 && lastPhase != NUMpi && lastPhase != -NUMpi || me.ymax - lastFrequency > 0.25 * me.dx);
        if !(me.y1 == 0.0) { return throw(format!("A Fourier-transformable ComplexSpectrogram should have a first frequency of 0 Hz, not {} Hz.", d(me.y1))); }
        let nsamp_window = 2 * me.ny - (if originalNumberOfSamplesProbablyOdd { 1 } else { 2 });
        let halfnsamp_window = nsamp_window / 2;
        let synthesisWindowDuration = nsamp_window as f64 / samplingFrequency;
        let mut spectrum = Spectrum_create(me.ymax, me.ny)?;
        let synthesisWindow = Sound_createSimple(1, synthesisWindowDuration, samplingFrequency)?;
        let newDuration = (me.xmax - me.xmin) * stretchFactor;
        let mut thee = Sound_createSimple(1, newDuration, samplingFrequency)?;
        for iframe in 1..=me.nx {
            let tmid = Sampled_indexToX(me, iframe);
            let leftSample = Sampled_xToLowIndex(&thee, tmid)?;
            let rightSample = leftSample + 1;
            let startSample = rightSample - halfnsamp_window;
            let endSample = min(startSample + nsamp_window - 1, thee.nx);
            spectrum.z[p(1, 1)] = sqrt(me.z[p(1, iframe)]);
            for ifreq in 2..=me.ny {
                let a = sqrt(me.z[p(ifreq, iframe)]);
                let phi = me.phase[p(ifreq, iframe)];
                spectrum.z[p(1, ifreq)] = a * cos(phi);
                spectrum.z[p(2, ifreq)] = a * sin(phi);
            }
            let synthesis = Spectrum_to_Sound(&spectrum)?;
            for (a, b) in part_mut(thee.z.row_mut(1), startSample, endSample).iter_mut().zip(part(synthesis.z.row(1), 1, nsamp_window)) { *a += 0.5 * b }
        }
        Ok(thee)
    })().context(|| format!("{}: no Sound created.", messageName(me)))
}
pub fn ComplexSpectrogram_to_Sound2(me: &ComplexSpectrogram, stretchFactor: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let pi = atan2(0.0, -0.5);
        let samplingFrequency = 2.0 * me.ymax;
        let lastFrequency = fma((me.ny - 1) as f64, me.dy, me.y1);
        let originalNumberOfSamplesProbablyOdd = ((me.phase[p(me.ny, 1)] != 0.0 && me.phase[p(me.ny, 1)] != pi) || me.ymax - lastFrequency > 0.25 * me.dx) as i64;
        if me.y1 != 0.0 {
            return throw(format!("A Fourier-transformable Spectrum must have a first frequency of 0 Hz, not {} Hz.", d(me.y1)));
        }
        let numberOfSamples = 2 * me.ny - (if originalNumberOfSamplesProbablyOdd != 0 { 1 } else { 2 });
        let synthesisWindowDuration = numberOfSamples as f64 / samplingFrequency;
        let mut spectrum = Spectrum_create(me.ymax, me.ny)?;
        let synthesisWindow = Sound_createSimple(1, synthesisWindowDuration, samplingFrequency)?;
        let stepSizeSamples = (me.dx * samplingFrequency * stretchFactor) as i64;
        let newDuration = fma((me.xmax - me.xmin), stretchFactor, 0.05);
        let mut thee = Sound_createSimple(1, newDuration, samplingFrequency)?;
        let mut istart = 1;
        let mut iend = istart + stepSizeSamples - 1;
        for iframe in 1..=me.nx {
            spectrum.z[p(1, 1)] = sqrt(me.z[p(1, iframe)]);
            for ifreq in 2..=me.ny {
                let f = fma((ifreq - 1) as f64, me.dy, me.y1);
                let a = sqrt(me.z[p(ifreq, iframe)]);
                let extraPhase = 2.0 * pi * (stretchFactor - 1.0) * me.dx * f;
                let phi = me.phase[p(ifreq, iframe)] + extraPhase;
                spectrum.z[p(1, ifreq)] = a * cos(phi);
                spectrum.z[p(2, ifreq)] = a * sin(phi);
            }
            let synthesis = Spectrum_to_Sound(&spectrum)?;
            for j in istart..=iend {
                thee.z[p(1, j)] = synthesis.z[p(1, j - istart + 1)];
            }
            istart = iend + 1;
            iend = istart + stepSizeSamples - 1;
        }
        Ok(thee)
    })().context(|| format!("{}: no Sound created.", messageName(me)))
}
pub fn ComplexSpectrogram_to_Spectrogram(me: &ComplexSpectrogram) -> R<Spectrogram> {
    (|| -> R<Spectrogram> {
        let mut thee = Spectrogram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to Spectrogram.", messageName(me)))
}
pub fn ComplexSpectrogram_Spectrogram_replaceAmplitudes(me: &mut ComplexSpectrogram, thee: &Spectrogram) -> R<()> {
    if !(me.nx == thee.nx && me.ny == thee.ny) { return throw("The numbers of cells in the ComplexSpectrogram and Spectrogram should be equal."); }
    me.z = thee.z.clone();
    Ok(())
}
pub fn ComplexSpectrogram_to_Spectrum(me: &ComplexSpectrogram, time: f64) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        let mut iframe = Sampled_xToLowIndex(me, time)?;
        if iframe < 1 {
            iframe = 1;
        }
        if iframe > me.nx {
            iframe = me.nx;
        }
        let mut thee = Spectrum_create(me.ymax, me.ny)?;
        for ifreq in 1..=me.ny {
            let a = sqrt(me.z[p(ifreq, iframe)]);
            let phi = me.phase[p(ifreq, iframe)];
            thee.z[p(1, ifreq)] = a * cos(phi);
            thee.z[p(2, ifreq)] = a * sin(phi);
        }
        Ok(thee)
    })().context(|| format!("{}: no Spectrum created.", messageName(me)))
}
