// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/MultiSampledSpectrogram.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
/// v_myFrequencyUnitToHertz y v_hertzToMyFrequencyUnit: `log` si el objeto es un ConstantQLog2FSpectrogram (la clase hija no se ve desde &MultiSampledSpectrogram).
pub fn a_hertz(log: bool, f: f64) -> f64 { if log { f.exp2() } else { f } }
pub fn de_hertz(log: bool, f: f64) -> f64 { if !log { f } else if f > 0.0 { f.log2() } else { undefined } }
pub fn info_MultiSampledSpectrogram(x: &dyn Data) {
    use crate::clases::Clase;
    let log = isa(x, "ConstantQLog2FSpectrogram");
    let me = MultiSampledSpectrogram::de(x).expect("MultiSampledSpectrogram");
    info_Daata(x);
    MelderInfo_writeLine(&format!("Minimum frequency (Hz): {} Hz", d(a_hertz(log, me.xmin))));
    MelderInfo_writeLine(&format!("Maximum frequency (Hz): {} Hz", d(a_hertz(log, me.xmax))));
    MelderInfo_writeLine(&format!("First frequency (Hz): {} Hz", d(a_hertz(log, me.x1))));
    let n = me.frequencyBins.at.len();
    MelderInfo_writeLine(&format!("Number of frequencies: {n}"));
    MelderInfo_writeLine(&format!("Number of frames in frequency bin 1: {}", me.frequencyBins.at[0].nx));
    MelderInfo_writeLine(&format!("Number of frames in frequency bin {n}: {}", me.frequencyBins.at[n - 1].nx));
    MelderInfo_writeLine(&format!("Number of frames in all bins: {}", MultiSampledSpectrogram_getNumberOfFrames(me)));
}
pub fn FrequencyBin_v_getValueAtSample(me: &FrequencyBin, iframe: i64, which: i64, unit: i64) -> f64 {
    if unit == 0 {
        return (if which == 1 { me.z[p(1, iframe)] } else { if which == 2 { me.z[p(2, iframe)] } else { undefined } });
    }
    let power = sqr(me.z[p(1, iframe)]) + sqr(me.z[p(2, iframe)]);
    (if unit == 1 { power } else { if unit == 2 { 10.0 * log10((power + 1e-30) / 4e-10) } else { undefined } })
}
pub fn FrequencyBin_create(tmin: f64, tmax: f64, nx: i64, dx: f64, x1: f64) -> R<FrequencyBin> {
    (|| -> R<FrequencyBin> {
        let mut me = FrequencyBin::default();
        Matrix_init(&mut me, tmin, tmax, nx, dx, x1, 0.5, 2.5, 2, 1.0, 1.0)?;
        Ok(me)
    })().context(|| "FrequencyBin not created.".into())
}
pub fn FrequencyBin_getValueAtX(me: &FrequencyBin, x: f64, valueInterpolationType: kVector_valueInterpolation) -> f64 {
    let leftEdge = fma(-0.5, me.dx, me.x1);
    let rightEdge = fma(me.nx as f64, me.dx, leftEdge);
    if x < leftEdge || x > rightEdge {
        return undefined;
    }
    let interpolationDepth = kVector_valueInterpolation_to_interpolationDepth(valueInterpolationType);
    let index_real = (x - me.x1) / me.dx + 1.0;
    NUM_interpolate_sinc(me.z.row(1 as usize), index_real, interpolationDepth)
}
pub fn FrequencyBin_to_Sound(me: &FrequencyBin) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        asigna(thee.z.row_mut(1 as usize), me.z.row(1 as usize));
        Ok(thee)
    })().context(|| format!("{}: cannot convert to Sound.", messageName(me)))
}
pub fn FrequencyBin_to_AnalyticSound(me: &FrequencyBin) -> R<AnalyticSound> {
    (|| -> R<AnalyticSound> {
        let mut thee = AnalyticSound_create(me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}: cannot convert to AnalyticSound.", messageName(me)))
}
pub fn MultiSampledSpectrogram_init(me: &mut MultiSampledSpectrogram, tmin: f64, tmax: f64, fmin: f64, fmax: f64, numberOfFrequencies: i64, df: f64, f1: f64, frequencyResolutionInBins: f64) {
    me.tmin = tmin;
    me.tmax = tmax;
    me.frequencyResolutionInBins = frequencyResolutionInBins;
    Sampled_init(me, fmin, fmax, numberOfFrequencies, df, f1);
}
pub fn MultiSampledSpectrogram_getFrequencyBand(me: &MultiSampledSpectrogram, log: bool, index: i64, mut out_flow: Option<&mut f64>, mut out_fhigh: Option<&mut f64>) {
    let centreFrequency = Sampled_indexToX(me, index);
    if let Some(out_flow) = out_flow.as_deref_mut() {
        let mut flow = a_hertz(log, fma(-me.frequencyResolutionInBins, me.dx, centreFrequency));
        Melder_clipLeft(0.0, &mut flow);
        *out_flow = flow;
    }
    if let Some(out_fhigh) = out_fhigh.as_deref_mut() {
        let maximumFrequency = a_hertz(log, me.xmax);
        let mut fhigh = a_hertz(log, fma(me.frequencyResolutionInBins, me.dx, centreFrequency));
        Melder_clipRight(&mut fhigh, maximumFrequency);
        *out_fhigh = fhigh;
    }
}
pub fn MultiSampledSpectrogram_getNumberOfFrames(me: &MultiSampledSpectrogram) -> i64 {
    let mut numberOfFrames = 0.0;
    for ifreq in 1..=me.nx {
        let frequencyBin = &me.frequencyBins.at[u(ifreq)];
        numberOfFrames += frequencyBin.nx as f64;
    }
    numberOfFrames as i64
}
