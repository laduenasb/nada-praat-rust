// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Sound_to_PowerCepstrogram.cpp (David Weenink 2012-2026).
use super::PowerCepstrogram::PowerCepstrogram_create;
use crate::comun::*;
use crate::dwtools::SoundFrames::*;
use crate::fon::*;
use praat_melder::progreso::{self, Progreso};
use praat_numeros::*;
use praat_objetos::clases::{PowerCepstrogram, Sound};

pub fn Sound_to_PowerCepstrogram(me: &Sound, pitchFloor: f64, dt: f64, maximumFrequency: f64, preEmphasisFrequency: f64) -> R<PowerCepstrogram> {
    (|| {
        let forma = kSound_windowShape::GAUSSIAN_2;
        let effectiveAnalysisWidth = 3.0 / pitchFloor;
        let physicalAnalysisWidth = getPhysicalAnalysisWidth(effectiveAnalysisWidth, forma);
        let physicalSoundDuration = me.dx * me.nx as f64;
        let windowDuration = min(physicalAnalysisWidth, physicalSoundDuration);
        require(physicalSoundDuration >= physicalAnalysisWidth, || format!("Your sound is too short:\nit should be longer than {} s.", d(physicalAnalysisWidth)))?;
        let samplingFrequency = 2.0 * maximumFrequency;
        let input = Sound_resampleAndOrPreemphasize(me, maximumFrequency, 50, preEmphasisFrequency)?;
        let (nFrames, t1) = Sampled_shortTermAnalysis(&input, &messageName(&input), windowDuration, dt)?;
        let soundFrameSize = getSoundFrameSize(physicalAnalysisWidth, input.dx)?;
        let nfft = Melder_iroundUpToPowerOfTwo(soundFrameSize).max(2) as usize;
        let nf = nfft / 2 + 1;
        let qmax = 0.5 * nfft as f64 / samplingFrequency;
        let mut output = PowerCepstrogram_create(me.xmin, me.xmax, nFrames, dt, t1, 0.0, qmax, nf as integer, 1.0 / samplingFrequency, 0.0);
        let cepstrumScaling = 1.0 / (input.dx * nfft as f64);
        let mut c: Vec<VEC> = vec![vec![]; nFrames as usize];
        let tabla = NUMFourierTable_create(nfft as integer);
        por_cuadros(&mut c, 10, || SoundFrames_create(&input, &output, effectiveAnalysisWidth, forma, true, 1), |w, i, sale| {
            let p = w.getOneSidedPowerSpectrum(i)?;
            let mut f = vec![0.0; nfft];
            f[0] = log(p[0] + 1e-300);
            for i in 2..nf { f[2 * i - 3] = log(p[i - 1] + 1e-300) }
            f[nfft - 1] = log(p[nf - 1] + 1e-300);
            NUMfft_backward(&tabla, &mut f);
            *sale = f[..nf].iter().map(|x| { let x = x * cepstrumScaling; x * x }).collect();
            Ok(())
        })?;
        for (i, c) in c.iter().enumerate() { for (r, v) in c.iter().enumerate() { output.z[(r + 1, i + 1)] = *v } }
        Ok(output)
    })().context(|| format!("{}: no PowerCepstrogram created.", messageName(me)))
}
fn complexfftoutput_to_power(fft: &[f64]) -> VEC {
    let tolog = |x: f64| (1.0 / NUMln10) * log(x + 1e-30);
    let n = fft.len();
    let mitad = (n + 2) / 2;
    let mut dbs = vec![0.0; mitad];
    dbs[0] = tolog(fft[0] * fft[0]);
    let nend = if n % 2 == 0 { mitad } else { mitad + 1 };
    for i in 2..nend { let (re, im) = (fft[2 * i - 3], fft[2 * i - 2]); dbs[i - 1] = tolog(fma(re, re, im * im)) }
    if n % 2 == 0 { dbs[mitad - 1] = tolog(fft[n - 1] * fft[n - 1]) }
    dbs
}
pub fn Sound_to_PowerCepstrogram_hillenbrand(me: &Sound, pitchFloor: f64, dt: f64) -> R<PowerCepstrogram> {
    (|| {
        let physicalDuration = me.dx * me.nx as f64;
        let analysisWidth = min(3.0 / pitchFloor, physicalDuration);
        let mut samplingFrequency = 1.0 / me.dx;
        let mut thee = if samplingFrequency > 30000.0 { samplingFrequency /= 2.0; Sound_resample(me, samplingFrequency, 1)? } else { copia(me) };
        { let s = thee.z.row_mut(1); for i in (1..s.len()).rev() { s[i] = fma(-0.9, s[i - 1], s[i]) } }
        let n = ifloor(analysisWidth * samplingFrequency)?;
        require(n >= 8, || "Analysis window too short.".into())?;
        let (numberOfFrames, t1) = Sampled_shortTermAnalysis(&thee, &messageName(&thee), analysisWidth, dt)?;
        let hamming: VEC = (1..=n).map(|i| fma(-0.46, cos(NUM2pi * (i - 1) as f64 / (n - 1) as f64), 0.54)).collect();
        let nfft = Melder_iroundUpToPowerOfTwo(n).max(8) as usize;
        let mitad = nfft / 2;
        let tabla = NUMFourierTable_create(nfft as integer);
        let qmax = 0.5 * nfft as f64 / samplingFrequency;
        let dq = qmax / (mitad + 1) as f64;
        let mut him = PowerCepstrogram_create(me.xmin, me.xmax, numberOfFrames, dt, t1, 0.0, qmax, mitad as integer + 1, dq, 0.0);
        let _progreso = Progreso::nuevo("Sound to PowerCepstrogram...")?;
        for iframe in 1..=numberOfFrames {
            let tbegin = max(thee.xmin, fma((iframe - 1) as f64, dt, t1) - analysisWidth / 2.0);
            let istart = Sampled_xToNearestIndex(&thee, tbegin)?.max(1);
            let iend = (istart + n - 1).min(thee.nx);
            if iend - istart + 1 != n { return throw("El último cuadro sale del sonido: Praat 7.0.04 se detiene aquí.") }
            let mut f = vec![0.0; nfft];
            for ((f, x), h) in f.iter_mut().zip(&thee.z.row(1)[istart as usize - 1..iend as usize]).zip(&hamming) { *f = x * h }
            NUMfft_forward(&tabla, &mut f);
            let mut spectrum = complexfftoutput_to_power(&f);
            centre_VEC_inout(&mut spectrum);
            f.fill(0.0);
            f[0] = spectrum[0];
            for i in 2..mitad + 1 { f[2 * i - 3] = spectrum[i - 1] }
            f[nfft - 1] = spectrum[mitad];
            NUMfft_backward(&tabla, &mut f);
            for i in 0..=mitad { him.z[(i + 1, iframe as usize)] = f[i] * f[i] }
            if iframe % 10 == 1 {
                progreso::avisa(iframe as f64 / numberOfFrames as f64, &format!("Cepstrogram analysis of frame {iframe} out of {numberOfFrames}."))?;
            }
        }
        Ok(him)
    })().context(|| format!("{}: no Cepstrogram created.", messageName(me)))
}
