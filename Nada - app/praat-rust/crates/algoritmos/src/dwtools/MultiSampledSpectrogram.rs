// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/MultiSampledSpectrogram.cpp, ConstantQSpectrograms.cpp, Sound_and_MultiSampledSpectrogram.cpp y Spectrum_and_MultiSampledSpectrogram.cpp
//! (David Weenink 2021-2024), sin el dibujo. Las conversiones virtuales de frecuencia están en `EscalaDeFrecuencias`.
use super::AnalyticSound::*;
use super::SoundFrames::windowShape_VEC;
use crate::comun::*;
use crate::fon::*;
use crate::fon2::Sound_extractPart_rectangular;
use praat_interprete::{formula::{Resultado, EXPRESSION_TYPE_NUMERIC}, Obj, Praat};
use praat_numeros::*;
use praat_objetos::clases::{AnalyticSound, ConstantQLog2FSpectrogram, FrequencyBin, GaborSpectrogram, MultiSampledSpectrogram, Sound, Spectrum};
use std::{cell::RefCell, rc::Rc};

pub trait EscalaDeFrecuencias: std::ops::DerefMut<Target = MultiSampledSpectrogram> + praat_objetos::thing::Data {
    fn v_myFrequencyUnitToHertz(&self, f: f64) -> f64 { f }
    fn v_hertzToMyFrequencyUnit(&self, f: f64) -> f64 { f }
}
impl EscalaDeFrecuencias for GaborSpectrogram {}
impl EscalaDeFrecuencias for ConstantQLog2FSpectrogram {
    fn v_myFrequencyUnitToHertz(&self, f: f64) -> f64 { exp2(f) }
    fn v_hertzToMyFrequencyUnit(&self, f: f64) -> f64 { if f > 0.0 { log2(f) } else { undefined } }
}

// ---------- FrequencyBin
pub fn FrequencyBin_create(tmin: f64, tmax: f64, nx: integer, dx: f64, x1: f64) -> FrequencyBin {
    let mut me = FrequencyBin::default();
    Matrix_init(&mut me, tmin, tmax, nx, dx, x1, 0.5, 2.5, 2, 1.0, 1.0);
    me
}
/// La fórmula en las filas y columnas dadas, con los valores ya cambiados a la vista, como en Praat.
fn formula_en(me: &mut FrequencyBin, columnas: (integer, integer), formula: &str, interpreter: &mut Praat) -> R<()> {
    let nombre = messageName(me);
    let ny = me.ny;
    let source: Obj = Rc::new(RefCell::new(Box::new(std::mem::take(me))));
    let scope = interpreter.theInterpreter.clone().or_else(|| interpreter.interpretes.last().cloned());
    let r = (|| -> R<()> {
        interpreter.Formula_compile(scope.as_ref(), Some(source.clone()), formula, EXPRESSION_TYPE_NUMERIC, true)?;
        for row in 1..=ny {
            for col in columnas.0..=columnas.1 {
                let Resultado::Numero(v) = interpreter.Formula_run(row, col)? else { unreachable!() };
                source.borrow_mut().as_any_mut().downcast_mut::<FrequencyBin>().unwrap().z[(row as usize, col as usize)] = v;
            }
        }
        Ok(())
    })();
    *me = std::mem::take(source.borrow_mut().as_any_mut().downcast_mut::<FrequencyBin>().unwrap());
    r.context(|| format!("{nombre}: formula not completed."))
}
pub fn FrequencyBin_formula(me: &mut FrequencyBin, formula: &str, interpreter: &mut Praat) -> R<()> { let n = me.nx; formula_en(me, (1, n), formula, interpreter) }
pub fn FrequencyBin_getValueAtX(me: &FrequencyBin, x: f64, valueInterpolationType: kVector_valueInterpolation) -> f64 {
    let leftEdge = fma(-0.5, me.dx, me.x1);
    if x < leftEdge || x > fma(me.nx as f64, me.dx, leftEdge) { return undefined }
    NUM_interpolate_sinc(me.z.row(1), (x - me.x1) / me.dx + 1.0, kVector_valueInterpolation_to_interpolationDepth(valueInterpolationType))
}
pub fn FrequencyBin_to_Sound(me: &FrequencyBin) -> R<Sound> {
    let mut thee = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1);
    thee.z.row_mut(1).copy_from_slice(me.z.row(1));
    Ok(thee)
}
pub fn FrequencyBin_to_AnalyticSound(me: &FrequencyBin) -> R<AnalyticSound> {
    let mut thee = AnalyticSound_create(me.xmin, me.xmax, me.nx, me.dx, me.x1);
    thee.z = me.z.clone();
    Ok(thee)
}

// ---------- MultiSampledSpectrogram
fn MultiSampledSpectrogram_init(me: &mut MultiSampledSpectrogram, tmin: f64, tmax: f64, fmin: f64, fmax: f64, numberOfFrequencies: integer, df: f64, f1: f64, frequencyResolutionInBins: f64) {
    me.tmin = tmin;
    me.tmax = tmax;
    me.frequencyResolutionInBins = frequencyResolutionInBins;
    Sampled_init(me, fmin, fmax, numberOfFrequencies, df, f1);
}
pub fn MultiSampledSpectrogram_getFrequencyBand<T: EscalaDeFrecuencias>(me: &T, index: integer) -> (f64, f64) {
    let centre = Sampled_indexToX(me, index);
    let (r, dx) = (me.frequencyResolutionInBins, me.dx);
    (max(0.0, me.v_myFrequencyUnitToHertz(fma(-r, dx, centre))), min(me.v_myFrequencyUnitToHertz(fma(r, dx, centre)), me.v_myFrequencyUnitToHertz(me.xmax)))
}
pub fn MultiSampledSpectrogram_formula<T: EscalaDeFrecuencias>(me: &mut T, formula: &str, interpreter: &mut Praat) -> R<()> {
    let mut r = Ok(());
    for b in &mut me.frequencyBins.at { r = FrequencyBin_formula(b, formula, interpreter); if r.is_err() { break } }
    r.context(|| format!("{}: formula not completed.", messageName(me)))
}
pub fn MultiSampledSpectrogram_formula_part<T: EscalaDeFrecuencias>(me: &mut T, fromTime: f64, toTime: f64, mut fromFrequency: f64, mut toFrequency: f64, formula: &str, interpreter: &mut Praat) -> R<()> {
    let r = (|| {
        let (fx1, fnyquist) = (me.v_myFrequencyUnitToHertz(me.x1), me.v_myFrequencyUnitToHertz(me.xmax));
        if fromFrequency == toFrequency && fromFrequency == 0.0 { fromFrequency = fx1; toFrequency = fnyquist }
        require(toFrequency >= fx1 && fromFrequency <= toFrequency && fromFrequency < fnyquist, || format!("At least one of the frequencies needs to be in the interval from {} to {} Hz.", d(fx1), d(fnyquist)))?;
        let (flow, fhigh) = (me.v_hertzToMyFrequencyUnit(clip(fx1, fromFrequency, fnyquist)), me.v_hertzToMyFrequencyUnit(clip(fx1, toFrequency, fnyquist)));
        let (n, iflow, ifhigh) = Sampled_getWindowSamples(me, flow, fhigh);
        if n > 0 {
            for b in &mut me.frequencyBins.at[iflow as usize - 1..ifhigh as usize] {
                let (mut a, mut z) = (fromTime, toTime);
                Function_unidirectionalAutowindow(b, &mut a, &mut z);
                let (_, i1, i2) = Matrix_getWindowSamplesX(b, a, z)?;
                formula_en(b, (i1, i2), formula, interpreter)?;
            }
        }
        Ok(())
    })();
    r.context(|| format!("{}: formula not completed on part.", messageName(me)))
}
pub fn MultiSampledSpectrogram_getNumberOfFrames(me: &MultiSampledSpectrogram) -> integer { me.frequencyBins.at.iter().map(|b| b.nx).sum() }

// ---------- ConstantQLog2FSpectrogram y GaborSpectrogram
pub fn ConstantQLog2FSpectrogram_create(tmin: f64, tmax: f64, f1: f64, fmax: f64, numberOfBinsPerOctave: integer, frequencyResolutionInBins: f64) -> R<ConstantQLog2FSpectrogram> {
    (|| {
        let mut me = ConstantQLog2FSpectrogram::default();
        let log2_dy = 1.0 / numberOfBinsPerOctave as f64;
        let numberOfBins = ifloor(log2(fmax / f1) * numberOfBinsPerOctave as f64)?;
        require(numberOfBins > 1, || "The number of bins should be larger than 1.".into())?;
        let log2_ymin = log2(f1);
        MultiSampledSpectrogram_init(&mut me, tmin, tmax, log2_ymin, log2(fmax), numberOfBins, log2_dy, fma(0.5, log2_dy, log2_ymin), frequencyResolutionInBins);
        Ok(me)
    })().context(|| "Could not create ConstantQLog2FSpectrogram.".into())
}
pub fn ConstantQLog2FSpectrogram_getQualityFactor(me: &ConstantQLog2FSpectrogram) -> f64 { let a = exp2(me.frequencyResolutionInBins * me.dx); 1.0 / (a - 1.0 / a) }
/// Un desplazamiento negativo devuelve en Praat una copia sin cambios.
pub fn ConstantQLog2FSpectrogram_translateSpectrum(me: &ConstantQLog2FSpectrogram, fromTime: f64, toTime: f64, fromFrequency: f64, shiftNumberOfBins: f64) -> R<ConstantQLog2FSpectrogram> {
    (|| {
        let mut thee = me.clone();
        if shiftNumberOfBins == 0.0 { return Ok(thee) }
        require(shiftNumberOfBins.abs() < me.nx as f64, || format!("The shift should not be larger than the number of frequency bins ({}).", me.nx))?;
        if shiftNumberOfBins > 0.0 {
            let from = if fromFrequency <= 0.0 { me.x1 } else { me.v_hertzToMyFrequencyUnit(fromFrequency) };
            let desplazamiento = shiftNumberOfBins as integer;
            let lowestBin = (Sampled_xToHighIndex(me, from)? - desplazamiento).max(1);
            for ifreq in (lowestBin..=me.nx).rev() {
                let to_bin = &mut thee.frequencyBins.at[ifreq as usize - 1];
                let (n, itmin, itmax) = Sampled_getWindowSamples(to_bin, fromTime, toTime);
                if n > 0 && ifreq > desplazamiento {
                    let from_bin = &me.frequencyBins.at[(ifreq - desplazamiento) as usize - 1];
                    for index in itmin..=itmax {
                        let v = FrequencyBin_getValueAtX(from_bin, Sampled_indexToX(to_bin, index), kVector_valueInterpolation::SINC70);
                        if !v.is_nan() { to_bin.z[(1, index as usize)] = v }
                    }
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: shift not completed.", messageName(me)))
}
pub fn GaborSpectrogram_create(tmin: f64, tmax: f64, fmax: f64, filterBandwidth: f64, df: f64) -> R<GaborSpectrogram> {
    (|| {
        let mut me = GaborSpectrogram::default();
        require(filterBandwidth <= fmax, || format!("The filter bandwidth should not exceed {}.", d(fmax)))?;
        let n = ifloor((fmax - filterBandwidth) / df)? + 1;
        let f1 = 0.5 * fma(-(n - 1) as f64, df, fmax);
        MultiSampledSpectrogram_init(&mut me, tmin, tmax, 0.0, fmax, n, df, f1, 0.5 * filterBandwidth / df);
        Ok(me)
    })().context(|| "Could not create GaborSpectrogram.".into())
}

// ---------- con Spectrum y Sound
pub fn Spectrum_into_MultiSampledSpectrogram<T: EscalaDeFrecuencias>(me: &Spectrum, thee: &mut T, approximateTimeOverSampling: f64, filterShape: kSound_windowShape) -> R<()> {
    (|| {
        thee.numberOfSpectralValues = me.nx;
        thee.frequencyAmplifications = vec![0.0; me.nx as usize];
        let (tmin, tmax) = (thee.tmin, thee.tmax);
        let bin = |him: AnalyticSound| { let mut b = FrequencyBin_create(tmin, tmax, him.nx, him.dx, him.x1); b.z = him.z.clone(); b };
        fn suma(a: &mut [f64], w: &[f64]) { for (x, w) in a.iter_mut().zip(w) { *x += w } }
        for ifreq in 1..=thee.nx {
            let (fmin, fmax) = MultiSampledSpectrogram_getFrequencyBand(thee, ifreq);
            let (n, imin, imax) = Sampled_getWindowSamples(me, fmin, fmax);
            require(n > 0, || format!("The number of spectral values for bin number {ifreq} should be larger than zero."))?;
            let window = windowShape_VEC(filterShape, n);
            let him = Spectrum_to_AnalyticSound_demodulateBand(me, imin, imax, approximateTimeOverSampling, &window)?;
            suma(&mut thee.frequencyAmplifications[imin as usize - 1..imax as usize], &window);
            thee.frequencyBins.at.push(bin(him));
            if ifreq == 1 {
                let (resto, imin, imax) = Sampled_getWindowSamples(me, me.xmin, 0.5 * (fmin + fmax));
                let nueva = resto.min(n / 2) as usize;
                let parte = &window[window.len() - nueva..];
                let him = Spectrum_to_AnalyticSound_demodulateBand(me, imin, imax, approximateTimeOverSampling, parte)?;
                suma(&mut thee.frequencyAmplifications[imax as usize - nueva..imax as usize], parte);
                if resto as usize > nueva { for x in &mut thee.frequencyAmplifications[..imax as usize - nueva] { *x += 1.0 } }
                thee.zeroBin = Some(Box::new(bin(him)));
            }
            if ifreq == thee.nx {
                let (resto, imin, imax) = Sampled_getWindowSamples(me, 0.5 * (fmin + fmax), me.xmax);
                let nueva = resto.min(n / 2) as usize;
                let parte = &window[..nueva];
                let him = Spectrum_to_AnalyticSound_demodulateBand(me, imin, imax, approximateTimeOverSampling, parte)?;
                suma(&mut thee.frequencyAmplifications[imin as usize - 1..imin as usize - 1 + nueva], parte);
                if resto as usize > nueva { for x in &mut thee.frequencyAmplifications[imin as usize - 1 + nueva..imax as usize] { *x += 1.0 } }
                thee.nyquistBin = Some(Box::new(bin(him)));
            }
        }
        Ok(())
    })().context(|| format!("{}: cannot calculate MultiSampledSpectrogram.", messageName(me)))
}
pub fn MultiSampledSpectrogram_to_Spectrum<T: EscalaDeFrecuencias>(me: &T) -> R<Spectrum> {
    (|| {
        let nyquistFrequency = me.v_myFrequencyUnitToHertz(me.xmax);
        let numberOfSamples = iround((me.tmax - me.tmin) * (2.0 * nyquistFrequency))?;
        let n = Melder_iroundUpToPowerOfTwo(numberOfSamples).max(2) / 2 + 1;
        // Praat se detiene en una comprobación interna.
        require(n == me.numberOfSpectralValues, || "The number of spectral values does not match.".into())?;
        let mut thee = Spectrum_create(nyquistFrequency, n);
        let rellena = |thee: &mut Spectrum, fbin: &FrequencyBin, flow: f64, fhigh: f64| -> R<()> {
            let filter = Sound_to_Spectrum(&*FrequencyBin_to_Sound(fbin)?, false)?;
            let (_, a, b) = Sampled_getWindowSamples(thee, flow, fhigh);
            let extra = if a > 1 { 1 } else { 0 };
            require(b - a + 1 + extra <= filter.nx, || "The frequency bin has too few samples.".into())?;
            for f in 1..=2 { for i in a..=b { thee.z[(f, i as usize)] += filter.z[(f, (i - a + 1 + extra) as usize)] } }
            Ok(())
        };
        for ifreq in 1..=me.nx {
            let (mut flow, mut fhigh) = MultiSampledSpectrogram_getFrequencyBand(me, ifreq);
            rellena(&mut thee, &me.frequencyBins.at[ifreq as usize - 1], flow, fhigh)?;
            if ifreq == 1 {
                fhigh = 0.5 * (flow + fhigh);
                flow = 0.0;
                if let Some(b) = &me.zeroBin { rellena(&mut thee, b, flow, fhigh)? }
            }
            if ifreq == me.nx {
                flow = 0.5 * (flow + fhigh);
                fhigh = nyquistFrequency;
                if let Some(b) = &me.nyquistBin { rellena(&mut thee, b, flow, fhigh)? }
            }
        }
        thee.z[(2, n as usize)] = 0.0;
        for (i, &a) in me.frequencyAmplifications.iter().enumerate() { if a > 0.0 { thee.z[(1, i + 1)] /= a; thee.z[(2, i + 1)] /= a } }
        Ok(thee)
    })().context(|| format!("{}: cannot convert to Spectrum.", messageName(me)))
}
fn bin<T: EscalaDeFrecuencias>(me: &T, n: integer) -> R<&FrequencyBin> {
    require(n > 0 && n <= me.nx, || format!("The frequency bin number should be in the interval from 1 to {}.", me.nx)).context(|| format!("{}: could not create Sound from frequency bin {n}.", messageName(me)))?;
    Ok(&me.frequencyBins.at[n as usize - 1])
}
pub fn MultiSampledSpectrogram_to_Sound_frequencyBin<T: EscalaDeFrecuencias>(me: &T, frequencyBinNumber: integer) -> R<Sound> { FrequencyBin_to_Sound(bin(me, frequencyBinNumber)?) }
pub fn MultiSampledSpectrogram_to_AnalyticSound_frequencyBin<T: EscalaDeFrecuencias>(me: &T, frequencyBinNumber: integer) -> R<AnalyticSound> { FrequencyBin_to_AnalyticSound(bin(me, frequencyBinNumber)?) }
pub fn MultiSampledSpectrogram_to_Sound<T: EscalaDeFrecuencias>(me: &T) -> R<Sound> {
    (|| {
        let mut thee = Spectrum_to_Sound(&MultiSampledSpectrogram_to_Spectrum(me)?)?;
        let (hay, quiero) = (thee.xmax - thee.xmin, me.tmax - me.tmin);
        require(hay >= quiero, || "The synthesized number of samples is too low!".into())?;
        if hay > quiero { thee = Sound_extractPart_rectangular(&thee, 0.0, quiero)? }
        thee.xmin = me.tmin;
        thee.xmax = me.tmax;
        Ok(thee)
    })().context(|| format!("{}: could not create Sound.", messageName(me)))
}
pub fn Sound_to_ConstantQLog2FSpectrogram(me: &Sound, lowestFrequency: f64, mut fmax: f64, numberOfBinsPerOctave: integer, frequencyResolutionInBins: f64, timeOversamplingFactor: f64, filterShape: kSound_windowShape) -> R<ConstantQLog2FSpectrogram> {
    (|| {
        let nyquistFrequency = 0.5 / me.dx;
        if fmax <= 0.0 || fmax > nyquistFrequency { fmax = nyquistFrequency }
        require(lowestFrequency < fmax, || format!("The lowest frequency should be smaller than the maximum frequency ({} Hz).", d(fmax)))?;
        require(frequencyResolutionInBins > 0.0, || "The frequency resolution should be larger than zero.".into())?;
        let mut thee = ConstantQLog2FSpectrogram_create(me.xmin, me.xmax, lowestFrequency, fmax, numberOfBinsPerOctave, frequencyResolutionInBins)?;
        let him = Sound_and_MultiSampledSpectrogram_to_Spectrum(me, &thee)?;
        Spectrum_into_MultiSampledSpectrogram(&him, &mut thee, max(1.0, timeOversamplingFactor), filterShape)?;
        Ok(thee)
    })().context(|| format!("{}: cannot create ConstantQLog2FSpectrogram.", messageName(me)))
}
pub fn Sound_and_MultiSampledSpectrogram_to_Spectrum<T: EscalaDeFrecuencias>(me: &Sound, thee: &T) -> R<Spectrum> {
    let maximumFrequency = thee.v_myFrequencyUnitToHertz(thee.xmax);
    if maximumFrequency < 0.5 / me.dx { Sound_to_Spectrum(&*Sound_resample(me, 2.0 * maximumFrequency, 50)?, true) } else { Sound_to_Spectrum(me, true) }
}
pub fn Sound_to_GaborSpectrogram(me: &Sound, mut fmax: f64, filterBandwidth: f64, frequencyStep: f64, timeOversamplingFactor: f64, filterShape: kSound_windowShape) -> R<GaborSpectrogram> {
    (|| {
        let nyquistFrequency = 0.5 / me.dx;
        let remuestrea = !(fmax <= 0.0 || fmax >= nyquistFrequency);
        if !remuestrea { fmax = nyquistFrequency }
        let mut thee = GaborSpectrogram_create(me.xmin, me.xmax, fmax, filterBandwidth, frequencyStep)?;
        let him = if remuestrea { Sound_to_Spectrum(&*Sound_resample(me, 2.0 * fmax, 50)?, true)? } else { Sound_to_Spectrum(me, true)? };
        Spectrum_into_MultiSampledSpectrogram(&him, &mut thee, timeOversamplingFactor, filterShape)?;
        Ok(thee)
    })().context(|| format!("{}: cannot create GaborSpectrogram.", messageName(me)))
}
