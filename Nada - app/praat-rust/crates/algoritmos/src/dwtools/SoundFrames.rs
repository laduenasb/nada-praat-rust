// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/SoundFrames.cpp (David Weenink 2025-2026).
use crate::comun::*;
use crate::fon::*;
use praat_numeros::*;
use crate::dwsys::Eigen::{Eigen_create, Eigen_initFromSymmetricTridiagonal};
use praat_objetos::clases::{Eigen, Sampled, Sound};

pub fn getPhysicalAnalysisWidth(effectiveAnalysisWidth: f64, w: kSound_windowShape) -> f64 {
    use kSound_windowShape as K;
    if [K::RECTANGULAR, K::TRIANGULAR, K::HAMMING, K::HANNING].contains(&w) { effectiveAnalysisWidth } else { 2.0 * effectiveAnalysisWidth }
}
pub fn getSoundFrameSize_odd(approximatePhysicalAnalysisWidth: f64, samplingPeriod: f64) -> R<integer> { Ok(2 * ifloor(0.5 * approximatePhysicalAnalysisWidth / samplingPeriod)? + 1) }
pub fn getSoundFrameSize(physicalAnalysisWidth: f64, samplingPeriod: f64) -> R<integer> { iround(physicalAnalysisWidth / samplingPeriod) }
pub struct SoundFrames<'a> {
    inputSound: &'a Sound, output: (f64, f64), physicalAnalysisWidth: f64, pub soundFrameSize: integer,
    pub frameAsSound: Sound, windowFunction: VEC, soundFrame: VEC, subtractChannelMean: bool,
    pub numberOfFourierSamples: integer, fourierTable: Option<NUMFourierTable>, pub onesidedPowerSpectrum: VEC,
}
pub fn SoundFrames_create<'a>(input: &'a Sound, output: &Sampled, effectiveAnalysisWidth: f64, windowShape: kSound_windowShape,
    subtractChannelMean: bool, interpolationFactor: integer) -> R<SoundFrames<'a>> {
    crea(input, output, effectiveAnalysisWidth, windowShape, subtractChannelMean, interpolationFactor).context(|| "SoundFrames (with Sampled) could not be created.".into())
}
fn crea<'a>(input: &'a Sound, output: &Sampled, effectiveAnalysisWidth: f64, windowShape: kSound_windowShape, subtractChannelMean: bool, interpolationFactor: integer) -> R<SoundFrames<'a>> {
    let physicalAnalysisWidth = getPhysicalAnalysisWidth(effectiveAnalysisWidth, windowShape);
    let soundFrameSize = getSoundFrameSize(physicalAnalysisWidth, input.dx)?;
    let mut me = SoundFrames {
        inputSound: input, output: (output.x1, output.dx), physicalAnalysisWidth, soundFrameSize, subtractChannelMean,
        frameAsSound: Sound_create(input.ny, 0.0, soundFrameSize as f64 * input.dx, soundFrameSize, input.dx, 0.5 * input.dx),
        windowFunction: windowShape_VEC(windowShape, soundFrameSize), soundFrame: vec![0.0; soundFrameSize as usize],
        numberOfFourierSamples: 0, fourierTable: None, onesidedPowerSpectrum: vec![],
    };
    if interpolationFactor < 0 { return Ok(me) }
    require([0, 1, 2, 4].contains(&interpolationFactor), || "Interpolation factor should be one of 0, 1, 2, 4.".into())?;
    me.numberOfFourierSamples = if interpolationFactor > 0 { Melder_iroundUpToPowerOfTwo(soundFrameSize) * interpolationFactor } else { soundFrameSize };
    me.onesidedPowerSpectrum = vec![0.0; (me.numberOfFourierSamples / 2 + 1) as usize];
    me.fourierTable = Some(NUMFourierTable_create(me.numberOfFourierSamples));
    Ok(me)
}
impl SoundFrames<'_> {
    pub fn getSoundFrame(&mut self, iframe: integer) -> R<&Sound> {
        let midTime = fma((iframe - 1) as f64, self.output.1, self.output.0);
        let start = Sampled_xToNearestIndex(self.inputSound, fma(-0.5, self.physicalAnalysisWidth, midTime))?;
        for ichan in 1..=self.inputSound.ny as usize {
            let (de, a) = (self.inputSound.z.row(ichan), self.frameAsSound.z.row_mut(ichan));
            for (i, v) in a.iter_mut().enumerate() {
                let k = start + i as integer;
                *v = if k > 0 && k <= self.inputSound.nx { de[k as usize - 1] } else { 0.0 };
            }
            if self.subtractChannelMean { centre_VEC_inout(a); }
            for (v, w) in a.iter_mut().zip(&self.windowFunction) { *v *= w }
        }
        Ok(&self.frameAsSound)
    }
    pub fn getMonoSoundFrame(&mut self, iframe: integer) -> R<&[f64]> {
        self.getSoundFrame(iframe)?;
        for i in 1..=self.soundFrameSize { self.soundFrame[i as usize - 1] = Vector_media(&self.frameAsSound, i) }
        Ok(&self.soundFrame)
    }
    pub fn getOneSidedPowerSpectrum(&mut self, iframe: integer) -> R<&[f64]> {
        self.getSoundFrame(iframe)?;
        let (n, table) = (self.numberOfFourierSamples as usize, self.fourierTable.as_ref().expect("sin tabla de Fourier"));
        let p = &mut self.onesidedPowerSpectrum;
        p.fill(0.0);
        let numberOfFrequencies = p.len();
        for ichan in 1..=self.frameAsSound.ny as usize {
            let mut f = self.frameAsSound.z.row(ichan).to_vec();
            f.resize(n, 0.0);
            NUMfft_forward(table, &mut f);
            p[0] = fma(f[0], f[0], p[0]);
            for i in 2..numberOfFrequencies { let (re, im) = (f[2 * i - 3], f[2 * i - 2]); p[i - 1] += fma(re, re, im * im); }
            p[numberOfFrequencies - 1] += f[n - 1] * f[n - 1];
            if n % 2 == 1 && n > 1 { p[numberOfFrequencies - 1] += f[n - 2] * f[n - 2] }
        }
        let escala = 2.0 * self.inputSound.dx * self.inputSound.dx / self.frameAsSound.ny as f64;
        p.iter_mut().for_each(|v| *v *= escala);
        Ok(p)
    }
}
pub fn windowShape_VEC(windowShape: kSound_windowShape, size: integer) -> VEC { let mut w = vec![1.0; size as usize]; windowShape_into_VEC(windowShape, &mut w); w }
pub fn windowShape_into_VEC(windowShape: kSound_windowShape, window: &mut [f64]) {
    let size = window.len() as f64;
    let imid = 0.5 * (size + 1.0);
    let mut pon = |f: &dyn Fn(f64) -> f64| for (i, w) in window.iter_mut().enumerate() { *w = f((i + 1) as f64) };
    match windowShape.0 {
        1 => pon(&|i| 1.0 - fabs(fma(2.0, (i - 0.5) / size, -1.0))),
        2 => pon(&|i| { let p = fma(2.0, (i - 0.5) / size, -1.0); fma(-p, p, 1.0) }),
        3 => pon(&|i| 0.5 * (1.0 - cos(NUM2pi * ((i - 0.5) / size)))),
        4 => pon(&|i| fma(-0.46, cos(NUM2pi * ((i - 0.5) / size)), 0.54)),
        k @ 5..=9 => {
            let (e, a) = [(-3.0, -12.0), (-12.0, -48.0), (-27.0, -108.0), (-48.0, -192.0), (-75.0, -300.0)][k as usize - 5];
            let edge = exp(e);
            let onebyedge = 1.0 / (1.0 - edge);
            pon(&|i| { let phase = (i - imid) / size; (exp(a * phase * phase) - edge) * onebyedge })
        }
        k @ 10..=11 => {
            let c = if k == 10 { NUM2pi } else { fma(NUM2pi, NUMpi, 0.5) };
            let factor = 1.0 / NUMbessel_i0_f(c);
            pon(&|i| { let phase = 2.0 * (i - imid) / size; let root = fma(-phase, phase, 1.0); if root <= 0.0 { 0.0 } else { factor * NUMbessel_i0_f(c * sqrt(root)) } })
        }
        _ => pon(&|_| 1.0),
    }
}
/// La primera sucesión de Slepian, con máximo 1.
pub fn VEC_firstSlepianWindow(numberOfSamples: integer, samplingFrequency: f64, halfBandwidth: f64) -> R<VEC> {
    // Praat se detiene en una comprobación interna.
    require(numberOfSamples > 0 && halfBandwidth > 0.0 && halfBandwidth < 0.5 * samplingFrequency, || "The half bandwidth should be between zero and half the sampling frequency.".into())?;
    if numberOfSamples == 1 { return Ok(vec![1.0]) }
    let n = numberOfSamples as usize;
    let cos2piw = cos(2.0 * NUMpi * (halfBandwidth / samplingFrequency));
    let impar = n % 2 == 1;
    let m = (n + 1) / 2;
    let mut d: VEC = (1..=m).map(|i| { let x = 0.5 * (n as f64 + 1.0 - 2.0 * i as f64); x * x * cos2piw }).collect();
    let mut e = vec![0.0; m];
    for i in 1..m { e[i - 1] = 0.5 * i as f64 * (n - i) as f64 }
    if impar { e[m - 2] *= NUMsqrt2 } else { d[m - 1] = fma(0.5 * m as f64, (n - m) as f64, d[m - 1]) }
    let (hallados, _, mut z, info) = lapack::dstevr_v('I', m as i64, &mut d, &mut e, m as i64, m as i64, 2.0 * f64::MIN_POSITIVE);
    require(info == 0 && hallados == 1, || format!("VEC_firstSlepianWindow: dstevr failed (info = {info})."))?;
    z.truncate(m);
    if impar { z[m - 1] *= NUMsqrt2 }
    let mut peak = 0.0;
    for x in &z { if fabs(*x) > fabs(peak) { peak = *x } }
    require(peak != 0.0, || "VEC_firstSlepianWindow: degenerate eigenvector.".into())?;
    let mut w = vec![0.0; n];
    for i in 0..m { w[i] = z[i] / peak; w[n - 1 - i] = w[i] }
    Ok(w)
}
/// Las primeras `numberOfDPSS` sucesiones de Slepian, una por fila, de energía 1.
pub fn getDiscreteProlateSpheroidalSequences(numberOfSamples: integer, normalizedSpectralWidth: f64, numberOfDPSS: integer) -> R<Eigen> {
    require(numberOfSamples >= 1, || "The number of data points should be at least 1.".into())?;
    require(normalizedSpectralWidth > 0.0 && normalizedSpectralWidth < 0.5, || "The normalized spectral width should be in the interval (0, 0.5).".into())?;
    require(numberOfDPSS >= 1 && numberOfDPSS <= numberOfSamples, || format!("The number of sequences should be between 1 and the number of data points ({numberOfSamples})."))?;
    let n = numberOfSamples as usize;
    let cos2piw = cos(2.0 * NUMpi * normalizedSpectralWidth);
    let impar = n % 2 == 1;
    let diagonal = |i: usize| { let x = 0.5 * (n as f64 + 1.0 - 2.0 * i as f64); x * x * cos2piw };
    let fuera = |i: usize| 0.5 * i as f64 * (n - i) as f64;
    let mut dpss = Eigen_create(numberOfDPSS, numberOfSamples);
    for impares in [false, true] {
        let cuantas = if impares { numberOfDPSS / 2 } else { (numberOfDPSS + 1) / 2 };
        if cuantas == 0 { continue }
        let m = if impares { n / 2 } else { (n + 1) / 2 };
        let mut d: VEC = (1..=m).map(diagonal).collect();
        let mut e: VEC = (1..=m).map(|i| if i < m { fuera(i) } else { 0.0 }).collect();
        if impares { if !impar { d[m - 1] -= fuera(m) } }
        else if impar { if m > 1 { e[m - 2] *= NUMsqrt2 } }
        else { d[m - 1] += fuera(m) }
        let mut z = Eigen_create(cuantas, m as integer);
        Eigen_initFromSymmetricTridiagonal(&mut z, &d, &e, false)?;
        for j in 1..=cuantas as usize {
            let k = 2 * j - if impares { 0 } else { 1 };
            let h = dpss.eigenvectors.row_mut(k);
            for i in 1..=m { let x = z.eigenvectors[(j, i)]; h[i - 1] = x; h[n - i] = if impares { -x } else { x } }
            if !impares && impar { h[m - 1] *= NUMsqrt2 }
            dpss.eigenvalues[k - 1] = z.eigenvalues[j - 1];
        }
    }
    let threshold = max(1e-7, 1.0 / n as f64);
    for k in 1..=numberOfDPSS as usize {
        let h = dpss.eigenvectors.row_mut(k);
        let norma = NUMnorm(h, 2.0);
        for x in h.iter_mut() { *x /= norma }
        let suma = NUMsum(h);
        let gira = if k % 2 == 1 && fabs(suma) > 1e-10 * (n as f64).sqrt() { suma < 0.0 } else { h.iter().find(|x| **x * **x > threshold).is_some_and(|x| *x < 0.0) };
        if gira { for x in h.iter_mut() { *x *= -1.0 } }
    }
    Ok(dpss)
}
