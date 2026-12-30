// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_and_Spectrogram_extensions.cpp (David Weenink 1993-2024).
use crate::comun::*;
use crate::dwtools::Spectrogram_extensions::*;
use crate::fon::*;
use crate::fon3::*;
use crate::lpc::LPC_to_Spectrogram::Spectrogram_create;
use praat_melder::progreso;
use praat_numeros::*;
use praat_objetos::clases::{BandFilterSpectrogram, BarkSpectrogram, Matrix, MelSpectrogram, Pitch, Sound, Spectrogram, Spectrum};
use praat_objetos::enums::{kSounds_convolve_scaling, kSounds_convolve_signalOutsideTimeDomain};

fn _Spectrogram_windowCorrection(me: &mut Matrix, numberOfSamples_window: integer) {
    if numberOfSamples_window <= 1 { return for x in &mut me.z.cells { *x /= 1.0 } }
    let (n1, n2) = ((numberOfSamples_window - 1) as f64, (numberOfSamples_window + 1) as f64);
    let e12 = exp(-12.0);
    let denum = (e12 - 1.0) * (e12 - 1.0) * 24.0 * n1;
    let arg1 = 2.0 * NUMsqrt3 * n1 / n2;
    let arg2 = arg1 * NUMsqrt2;
    let p2 = NUMsqrtpi * NUMsqrt3 * NUMsqrt2 * (1.0 - NUMerfcc(arg2)) * n2;
    let p1 = 4.0 * NUMsqrtpi * NUMsqrt3 * e12 * (1.0 - NUMerfcc(arg1)) * n2;
    let windowFactor = fma(24.0 * n1 * e12, e12, p2 - p1) / denum;
    for x in &mut me.z.cells { *x /= windowFactor }
}
fn Sound_to_Spectrum_power(me: &Sound) -> R<Spectrum> {
    let mut thee = Sound_to_Spectrum(me, true).context(|| format!("{}: no Spectrum with spectral power created.", messageName(me)))?;
    let scale = 2.0 * thee.dx / (me.xmax - me.xmin);
    let nx = thee.nx as usize;
    for i in 1..=nx {
        let (a, b) = (thee.z[(1, i)], thee.z[(2, i)]);
        thee.z[(1, i)] = scale * fma(a, a, b * b);
        thee.z[(2, i)] = 0.0;
    }
    thee.z[(1, 1)] *= 0.5;
    thee.z[(1, nx)] *= 0.5;
    Ok(thee)
}
/// Recorre los marcos con ventana gaussiana y llama a `f(espectro, marco)`.
fn marcos(
    me: &Sound, thee: &mut Matrix, windowDuration: f64, titulo: &str,
    texto: impl Fn(integer, integer) -> String,
    mut f: impl FnMut(&Spectrum, &mut Matrix, integer) -> R<()>,
) -> R<()> {
    let samplingFrequency = 1.0 / me.dx;
    let mut sframe = Sound_createSimple(1, windowDuration, samplingFrequency)?;
    let window = Sound_createGaussian(windowDuration, samplingFrequency)?;
    let _progreso = progreso::Progreso::nuevo(titulo)?;
    let numberOfFrames = thee.nx;
    for iframe in 1..=numberOfFrames {
        let t = Sampled_indexToX(thee, iframe);
        Sound_into_Sound(me, &mut sframe, t - windowDuration / 2.0)?;
        Sounds_multiply(&mut sframe, &window);
        f(&Sound_to_Spectrum_power(&sframe)?, thee, iframe)?;
        if iframe % 10 == 1 {
            progreso::avisa(iframe as f64 / numberOfFrames as f64, &texto(iframe, numberOfFrames))?;
        }
    }
    _Spectrogram_windowCorrection(thee, window.nx);
    Ok(())
}
pub fn Sound_to_BarkSpectrogram(me: &Sound, analysisWidth: f64, dt: f64, mut f1_bark: f64, mut fmax_bark: f64, mut df_bark: f64) -> R<BarkSpectrogram> {
    (|| {
        let nyquist = 0.5 * (1.0 / me.dx);
        let windowDuration = 2.0 * analysisWidth;
        let zmax = NUMhertzToBark(nyquist);
        if f1_bark <= 0.0 { f1_bark = 1.0 }
        if fmax_bark <= 0.0 { fmax_bark = zmax }
        if df_bark <= 0.0 { df_bark = 1.0 }
        fmax_bark = min(fmax_bark, zmax);
        let numberOfFilters = iround((fmax_bark - f1_bark) / df_bark)?;
        require(numberOfFilters > 0, || "The combination of filter parameters is not valid.".into())?;
        let (numberOfFrames, t1) = Sampled_shortTermAnalysis(me, &messageName(me), windowDuration, dt)?;
        let mut thee = BarkSpectrogram_create(me.xmin, me.xmax, numberOfFrames, dt, t1, 0.0, fmax_bark, numberOfFilters, df_bark, f1_bark);
        let mut a: Vec<Vec<f64>> = vec![];   // las amplitudes de los filtros son las mismas en todos los marcos
        marcos(me, &mut thee, windowDuration, "Sound to BarkSpectrogram...",
            |frame, n| format!("BarkSpectrogram analysis: frame {frame} from {n}."), |him, thee, frame| {
            if a.is_empty() {
                let z: Vec<f64> = (0..him.nx).map(|i| NUMhertzToBark(fma(i as f64, him.dx, him.x1))).collect();
                a = (0..thee.ny).map(|i| { let z0 = fma(i as f64, thee.dy, thee.y1); z.iter().map(|z| NUMsekeyhansonfilter_amplitude(z0, *z)).collect() }).collect();
            }
            for (i, a) in a.iter().enumerate() {
                let mut p = Largo::from(0.0);
                for (a, w) in a.iter().zip(him.z.row(1)) { p += Largo::from(a * w) }
                thee.z[(i + 1, frame as usize)] = p.f64();
            }
            Ok(())
        })?;
        Ok(thee)
    })().context(|| format!("{}: no BarkSpectrogram created.", messageName(me)))
}
/// Praat limita la frecuencia superior de cada filtro, que está en mel, con el máximo del espectro, que está en Hz; se conserva.
pub fn Sound_to_MelSpectrogram(me: &Sound, analysisWidth: f64, dt: f64, mut f1_mel: f64, mut fmax_mel: f64, mut df_mel: f64) -> R<MelSpectrogram> {
    (|| {
        let nyquist = 0.5 * (1.0 / me.dx);
        let windowDuration = 2.0 * analysisWidth;
        let (fbottom, fceiling) = (NUMhertzToMel2(100.0), NUMhertzToMel2(nyquist));
        if fmax_mel <= 0.0 || fmax_mel > fceiling { fmax_mel = fceiling }
        if fmax_mel <= f1_mel { f1_mel = fbottom; fmax_mel = fceiling }
        if f1_mel <= 0.0 { f1_mel = fbottom }
        if df_mel <= 0.0 { df_mel = 100.0 }
        let numberOfFilters = iround((fmax_mel - f1_mel) / df_mel)?;
        let (numberOfFrames, t1) = Sampled_shortTermAnalysis(me, &messageName(me), windowDuration, dt)?;
        let mut thee = MelSpectrogram_create(me.xmin, me.xmax, numberOfFrames, dt, t1, 0.0, fmax_mel, numberOfFilters, df_mel, f1_mel);
        marcos(me, &mut thee, windowDuration, "Sound to MelSpectrogram...",
            |frame, n| format!("Frame {frame} out of {n}."), |him, thee, frame| {
            for i in 1..=thee.ny {
                let fc_mel = fma((i - 1) as f64, thee.dy, thee.y1);
                let fc = NUMmelToHertz2(fc_mel);
                let fl = NUMmelToHertz2(max(fc_mel - thee.dy, 0.0));
                let fh = NUMmelToHertz2(min(fc_mel + thee.dy, him.xmax));
                let (_, a, b) = Sampled_getWindowSamples(him, fl, fh);
                let mut p = Largo::from(0.0);
                for k in a..=b { p += Largo::from(NUMtriangularfilter_amplitude(fl, fc, fh, fma((k - 1) as f64, him.dx, him.x1)) * him.z[(1, k as usize)]) }
                thee.z[(i as usize, frame as usize)] = p.f64();
            }
            Ok(())
        })?;
        Ok(thee)
    })().context(|| format!("{}: No MelSpectrogram created.", messageName(me)))
}
pub fn Sound_Pitch_to_Spectrogram(me: &Sound, thee: &Pitch, analysisWidth: f64, dt: f64, mut f1_hz: f64, mut fmax_hz: f64, mut df_hz: f64, mut relative_bw: f64) -> R<Spectrogram> {
    (|| {
        let windowDuration = 2.0 * analysisWidth;
        let nyquist = 0.5 / me.dx;
        require(me.xmin >= thee.xmin && me.xmax <= thee.xmax, || "The domain of the Sound should be included in the domain of the Pitch.".into())?;
        let mut f0_median = Pitch_getQuantile_Hz(thee, thee.xmin, thee.xmax, 0.5)?;
        if isundef(f0_median) || f0_median == 0.0 { f0_median = 100.0 }
        if f1_hz <= 0.0 { f1_hz = 100.0 }
        if fmax_hz <= 0.0 { fmax_hz = nyquist }
        if df_hz <= 0.0 { df_hz = f0_median / 2.0 }
        if relative_bw <= 0.0 { relative_bw = 1.1 }
        fmax_hz = min(fmax_hz, nyquist);
        let numberOfFilters = iround((fmax_hz - f1_hz) / df_hz)?;
        let (numberOfFrames, t1) = Sampled_shortTermAnalysis(me, &messageName(me), windowDuration, dt)?;
        let mut him = Spectrogram_create(me.xmin, me.xmax, numberOfFrames, dt, t1, 0.0, fmax_hz, numberOfFilters, df_hz, f1_hz);
        marcos(me, &mut him, windowDuration, "Sound & Pitch: To Spectrogram...",
            |frame, n| format!("Frame {frame} out of {n}."), |s, him, frame| {
            let t = Sampled_indexToX(him, frame);
            let mut f0 = Sampled_getValueAtX(thee, t, &|i| Pitch_getValueInFrame(thee, i), false)?;
            if isundef(f0) || f0 == 0.0 { f0 = f0_median }
            let bw = relative_bw * f0;
            for i in 1..=him.ny {
                let fc = fma((i - 1) as f64, him.dy, him.y1);
                let mut p = 0.0;
                for (k, w) in s.z.row(1).iter().enumerate() { p = fma(NUMformantfilter_amplitude(fc, bw, fma(k as f64, s.dx, s.x1)), *w, p) }
                him.z[(i as usize, frame as usize)] = p;
            }
            Ok(())
        })?;
        Ok(him)
    })().context(|| "FormantFilter not created from Pitch & FormantFilter.".into())
}
pub fn BandFilterSpectrogram_as_Sound(me: &BandFilterSpectrogram, unit: integer) -> Sound {
    let mut thee = Sound_create(me.ny, me.xmin, me.xmax, me.nx, me.dx, me.x1);
    for i in 1..=me.ny { for j in 1..=me.nx { thee.z[(i as usize, j as usize)] = BandFilterSpectrogram_getValueAtSample(me, j, i, unit) } }
    thee
}
pub fn BandFilterSpectrograms_crossCorrelate(me: &BandFilterSpectrogram, thee: &BandFilterSpectrogram, scaling: kSounds_convolve_scaling, fuera: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    Sounds_crossCorrelate(&BandFilterSpectrogram_as_Sound(me, 1), &BandFilterSpectrogram_as_Sound(thee, 1), scaling, fuera).context(|| format!("{} and {} not cross-correlated.", messageName(me), messageName(thee)))
}
pub fn BandFilterSpectrograms_convolve(me: &BandFilterSpectrogram, thee: &BandFilterSpectrogram, scaling: kSounds_convolve_scaling, fuera: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    Sounds_convolve(&BandFilterSpectrogram_as_Sound(me, 1), &BandFilterSpectrogram_as_Sound(thee, 1), scaling, fuera).context(|| format!("{} and {} not convolved.", messageName(me), messageName(thee)))
}
