// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/, dwsys/ y dwtools/ de Praat (David Weenink): las funciones de praat-algoritmos con los argumentos y la forma de devolver del original,
//! para que las órdenes generadas las llamen igual que en C++. Los cálculos están en praat-algoritmos.
#![allow(unused_variables, unused_mut, unused_imports, clippy::all)]
use crate::comun::*;
use crate::fon::*;
use praat_objetos::clases::*;
use praat_objetos::{clases::SVD, enums::*};
pub mod info;
pub mod nmf;
pub use nmf::*;
pub mod cemm;
pub use cemm::*;
pub mod puentes;
pub use puentes::*;
#[path = "Intensity_extensions.rs"] pub mod m_Intensity_extensions;
pub use m_Intensity_extensions::*;
#[path = "Vector_extensions.rs"] pub mod m_Vector_extensions;
pub use m_Vector_extensions::*;
#[path = "TextGrid_and_DurationTier.rs"] pub mod m_TextGrid_and_DurationTier;
pub use m_TextGrid_and_DurationTier::*;
#[path = "TextGrid_and_PitchTier.rs"] pub mod m_TextGrid_and_PitchTier;
pub use m_TextGrid_and_PitchTier::*;
#[path = "Sound_and_TextGrid_extensions.rs"] pub mod m_Sound_and_TextGrid_extensions;
pub use m_Sound_and_TextGrid_extensions::*;
#[path = "Pitch_extensions.rs"] pub mod m_Pitch_extensions;
pub use m_Pitch_extensions::*;
#[path = "Sound_and_PCA.rs"] pub mod m_Sound_and_PCA;
pub use m_Sound_and_PCA::*;
#[path = "Excitations.rs"] pub mod m_Excitations;
pub use m_Excitations::*;
#[path = "EditDistanceTable.rs"] pub mod m_EditDistanceTable;
pub use m_EditDistanceTable::*;
#[path = "ComplexSpectrogram.rs"] pub mod m_ComplexSpectrogram;
pub use m_ComplexSpectrogram::*;
#[path = "SPINET.rs"] pub mod m_SPINET;
pub use m_SPINET::*;
#[path = "SPINET_to_Pitch.rs"] pub mod m_SPINET_to_Pitch;
pub use m_SPINET_to_Pitch::*;
#[path = "Sound_to_SPINET.rs"] pub mod m_Sound_to_SPINET;
pub use m_Sound_to_SPINET::*;
#[path = "Sound_to_Pitch2.rs"] pub mod m_Sound_to_Pitch2;
pub use m_Sound_to_Pitch2::*;
#[path = "FilterBank.rs"] pub mod m_FilterBank;
pub use m_FilterBank::*;
#[path = "ICA.rs"] pub mod m_ICA;
pub use m_ICA::*;
#[path = "Sound_and_MixingMatrix.rs"] pub mod m_Sound_and_MixingMatrix;
pub use m_Sound_and_MixingMatrix::*;
#[path = "NavigationContext.rs"] pub mod m_NavigationContext;
pub use m_NavigationContext::*;
#[path = "TextGridNavigator.rs"] pub mod m_TextGridNavigator;
pub use m_TextGridNavigator::*;
#[path = "TextGridTierNavigator.rs"] pub mod m_TextGridTierNavigator;
pub use m_TextGridTierNavigator::*;
#[path = "Sound_extensions.rs"] pub mod m_Sound_extensions;
pub use m_Sound_extensions::*;
#[path = "EEG_extensions.rs"] pub mod m_EEG_extensions;
pub use m_EEG_extensions::*;
#[path = "EEG.rs"] pub mod m_EEG;
pub use m_EEG::*;
#[path = "ERP.rs"] pub mod m_ERP;
pub use m_ERP::*;
#[path = "ERPTier.rs"] pub mod m_ERPTier;
pub use m_ERPTier::*;
use crate::clases::Clase;
fn ajuste(a: f64, b: f64, t: kCepstrum_trendType, m: kCepstrum_trendFit) -> alg::Ajuste { (a, b, alg::kCepstrum_trendType(t.0), alg::kCepstrum_trendFit(m.0)) }
fn pico(t: kVector_peakInterpolation) -> praat_algoritmos::fon::kVector_peakInterpolation { praat_algoritmos::fon::kVector_peakInterpolation(t.0) }
// LPC/FormantPath.cpp
fn pesos(q: f64, frequencyChange: f64, stress: f64, ceilingChange: f64) -> alg::Pesos { alg::Pesos { q, frequencyChange, stress, ceilingChange } }
pub fn FormantPath_downTo_Table_optimalInterval(me: &FormantPath, tmin: f64, tmax: f64, parameters: &[i64], powerf: f64, includeFrameNumber: bool, includeTime: bool, numberOfTimeDecimals: i64, includeIntensity: bool, numberOfIntensityDecimals: i64, includeNumberOfFormants: bool, numberOfFrequencyDecimals: i64, includeBandwidths: bool, includeOptimalCeiling: bool, includeMinimumStress: bool) -> R<Table> {
    alg::FormantPath_downTo_Table_optimalInterval(me, tmin, tmax, parameters, powerf, alg::Columnas { frame: includeFrameNumber, time: includeTime.then_some(numberOfTimeDecimals), intensity: includeIntensity.then_some(numberOfIntensityDecimals), numberOfFormants: includeNumberOfFormants, frequencyDecimals: numberOfFrequencyDecimals, bandwidths: includeBandwidths }, includeOptimalCeiling, includeMinimumStress)
}
pub fn FormantPath_downTo_Table_stresses(me: &FormantPath, tmin: f64, tmax: f64, parameters: &[i64], powerf: f64, numberOfStressDecimals: i64, includeIntervalTimes: bool, numberOfTimeDecimals: i64) -> R<Table> { alg::FormantPath_downTo_Table_stresses(me, tmin, tmax, parameters, powerf, numberOfStressDecimals, includeIntervalTimes.then_some(numberOfTimeDecimals)) }
pub fn FormantPath_getOptimumPath(me: &FormantPath, qWeight: f64, frequencyChangeWeight: f64, stressWeight: f64, ceilingChangeWeight: f64, intensityModulationStepSize: f64, windowLength: f64, parameters: &[i64], powerf: f64, out_delta: &mut Matrix) -> R<Vec<i64>> {
    let (v, m) = alg::FormantPath_getOptimumPath(me, pesos(qWeight, frequencyChangeWeight, stressWeight, ceilingChangeWeight), intensityModulationStepSize, windowLength, parameters, powerf)?; *out_delta = m; Ok(v)
}
pub fn FormantPath_pathFinder(me: &mut FormantPath, qWeight: f64, frequencyChangeWeight: f64, stressWeight: f64, ceilingChangeWeight: f64, intensityModulationStepSize: f64, windowLength: f64, parameters: &[i64], powerf: f64) -> R<()> {
    alg::FormantPath_pathFinder(me, pesos(qWeight, frequencyChangeWeight, stressWeight, ceilingChangeWeight), intensityModulationStepSize, windowLength, parameters, powerf)
}
pub fn Sound_to_FormantPath_any(me: &Sound, lpcType: kLPC_Analysis, timeStep: f64, maximumNumberOfFormants: f64, formantCeiling: f64, analysisWidth: f64, preemphasisFrequency: f64, ceilingExtensionFraction: f64, numberOfStepsUpDown: i64, marple_tol1: f64, marple_tol2: f64, huber_numberOfStdDev: f64, huber_tol: f64, huber_maximumNumberOfIterations: i64, out_sourcesMultiChannel: Option<&mut Sound>) -> R<FormantPath> {
    let (p, s) = alg::Sound_to_FormantPath_any(me, alg::kLPC_Analysis(lpcType.0), timeStep, maximumNumberOfFormants, formantCeiling, analysisWidth, preemphasisFrequency, ceilingExtensionFraction, numberOfStepsUpDown, alg::Ajustes { marple_tol1, marple_tol2, huber_numberOfStdDev, huber_tol, huber_maximumNumberOfIterations }, out_sourcesMultiChannel.is_some())?;
    if let (Some(o), Some(s)) = (out_sourcesMultiChannel, s) { *o = s }
    Ok(p)
}
pub fn Sound_to_FormantPath_burg(me: &Sound, timeStep: f64, maximumNumberOfFormants: f64, formantCeiling: f64, analysisWidth: f64, preemphasisFrequency: f64, ceilingExtensionFraction: f64, numberOfStepsUpDown: i64) -> R<FormantPath> { Sound_to_FormantPath_any(me, kLPC_Analysis::BURG, timeStep, maximumNumberOfFormants, formantCeiling, analysisWidth, preemphasisFrequency, ceilingExtensionFraction, numberOfStepsUpDown, 1e-6, 1e-6, 1.5, 1e-6, 5, None) }
pub fn Sound_to_FormantPath_robust(me: &Sound, timeStep: f64, maximumNumberOfFormants: f64, formantCeiling: f64, analysisWidth: f64, preemphasisFrequency: f64, numberOfStandardDeviations: f64, maximumNumberOfIterations: i64, tolerance: f64, ceilingExtensionFraction: f64, numberOfStepsUpDown: i64) -> R<FormantPath> { Sound_to_FormantPath_any(me, kLPC_Analysis::ROBUST, timeStep, maximumNumberOfFormants, formantCeiling, analysisWidth, preemphasisFrequency, ceilingExtensionFraction, numberOfStepsUpDown, 1e-6, 1e-6, numberOfStandardDeviations, tolerance, maximumNumberOfIterations, None) }
// LPC/PowerCepstrum.cpp
pub fn PowerCepstrum_getMaximumAndQuefrency_pitch(me: &PowerCepstrum, pitchFloor: f64, pitchCeiling: f64, t: kVector_peakInterpolation, maximum: &mut f64, quefrency: &mut f64) -> R<()> { (*maximum, *quefrency) = alg::PowerCepstrum_getMaximumAndQuefrency_pitch(me, pitchFloor, pitchCeiling, pico(t))?; Ok(()) }
pub fn PowerCepstrum_getMaximumAndQuefrency_q(me: &PowerCepstrum, a: f64, b: f64, t: kCepstrum_peakInterpolation, maximum: &mut f64, quefrency: &mut f64) -> R<()> { (*maximum, *quefrency) = alg::PowerCepstrum_getMaximumAndQuefrency_q(me, a, b, alg::kCepstrum_peakInterpolation(t.0))?; Ok(()) }
pub fn PowerCepstrum_getPeakProminence_hillenbrand(me: &PowerCepstrum, pitchFloor: f64, pitchCeiling: f64, qpeak: &mut f64) -> R<f64> { let (r, q) = alg::PowerCepstrum_getPeakProminence_hillenbrand(me, pitchFloor, pitchCeiling)?; *qpeak = q; Ok(r) }
pub fn PowerCepstrum_fitTrendLine(me: &PowerCepstrum, qmin: f64, qmax: f64, out_slope: Option<&mut f64>, out_intercept: Option<&mut f64>, lineType: kCepstrum_trendType, method: kCepstrum_trendFit) -> R<()> {
    let (_, _, t, m) = ajuste(0.0, 0.0, lineType, method); let (a, b) = alg::PowerCepstrum_fitTrendLine(me, qmin, qmax, t, m)?;
    if let Some(o) = out_slope { *o = a } if let Some(o) = out_intercept { *o = b } Ok(())
}
pub fn PowerCepstrum_getTrendLineValue(me: &PowerCepstrum, quefrency: f64, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<f64> { let (a, b, t, m) = ajuste(qstartFit, qendFit, lineType, fitMethod); alg::PowerCepstrum_getTrendLineValue(me, quefrency, a, b, t, m) }
pub fn PowerCepstrum_getPeakProminence(me: &PowerCepstrum, pitchFloor: f64, pitchCeiling: f64, t: kVector_peakInterpolation, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit, qpeak: &mut f64) -> R<f64> { let (a, b, l, m) = ajuste(qstartFit, qendFit, lineType, fitMethod); let (r, q) = alg::PowerCepstrum_getPeakProminence(me, pitchFloor, pitchCeiling, pico(t), a, b, l, m)?; *qpeak = q; Ok(r) }
pub fn PowerCepstrum_subtractTrend_inplace(me: &mut PowerCepstrum, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<()> { let (a, b, l, m) = ajuste(qstartFit, qendFit, lineType, fitMethod); alg::PowerCepstrum_subtractTrend_inplace(me, a, b, l, m) }
pub fn PowerCepstrum_subtractTrend(me: &PowerCepstrum, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<PowerCepstrum> { let (a, b, l, m) = ajuste(qstartFit, qendFit, lineType, fitMethod); alg::PowerCepstrum_subtractTrend(me, a, b, l, m) }
// LPC/PowerCepstrogram.cpp
pub fn PowerCepstrogram_subtractTrend(me: &PowerCepstrogram, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<PowerCepstrogram> { alg::PowerCepstrogram_subtractTrend(me, ajuste(qstartFit, qendFit, lineType, fitMethod)) }
pub fn PowerCepstrogram_subtractTrend_inplace(me: &mut PowerCepstrogram, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<()> { alg::PowerCepstrogram_subtractTrend_inplace(me, ajuste(qstartFit, qendFit, lineType, fitMethod)) }
pub fn PowerCepstrogram_getCPPS(me: &PowerCepstrogram, subtractTrendBeforeSmoothing: bool, timeAveragingWindow: f64, quefrencyAveragingWindow: f64, pitchFloor: f64, pitchCeiling: f64, deltaF0: f64, t: kVector_peakInterpolation, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<f64> { alg::PowerCepstrogram_getCPPS(me, subtractTrendBeforeSmoothing, timeAveragingWindow, quefrencyAveragingWindow, pitchFloor, pitchCeiling, deltaF0, pico(t), ajuste(qstartFit, qendFit, lineType, fitMethod)) }
pub fn PowerCepstrogram_to_CPP(me: &PowerCepstrogram, pitchFloor: f64, pitchCeiling: f64, t: kVector_peakInterpolation, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<CPP> { alg::PowerCepstrogram_to_CPP(me, pitchFloor, pitchCeiling, pico(t), ajuste(qstartFit, qendFit, lineType, fitMethod)) }
pub fn PowerCepstrogram_to_Table_CPP(me: &PowerCepstrogram, includeFrameNumber: bool, includeTime: bool, numberOfTimeDecimals: i64, numberOfCPPdecimals: i64, includeQuefrency: bool, numberOfQuefrencyDecimals: i64, pitchFloor: f64, pitchCeiling: f64, deltaF0: f64, t: kVector_peakInterpolation, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<Table> { alg::PowerCepstrogram_to_Table_CPP(me, includeFrameNumber, includeTime, includeQuefrency, (numberOfTimeDecimals, numberOfCPPdecimals, numberOfQuefrencyDecimals), pitchFloor, pitchCeiling, deltaF0, pico(t), ajuste(qstartFit, qendFit, lineType, fitMethod)) }
pub fn PowerCepstrogram_listCPP(me: &PowerCepstrogram, includeFrameNumber: bool, includeTime: bool, numberOfTimeDecimals: i64, numberOfCPPdecimals: i64, includeQuefrency: bool, numberOfQuefrencyDecimals: i64, pitchFloor: f64, pitchCeiling: f64, deltaF0: f64, t: kVector_peakInterpolation, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<()> { crate::stat::Table_list(&PowerCepstrogram_to_Table_CPP(me, includeFrameNumber, includeTime, numberOfTimeDecimals, numberOfCPPdecimals, includeQuefrency, numberOfQuefrencyDecimals, pitchFloor, pitchCeiling, deltaF0, t, qstartFit, qendFit, lineType, fitMethod)?, false); Ok(()) }
pub fn PowerCepstrogram_to_Table_CPPvalues(me: &PowerCepstrogram, pitchFloor: f64, pitchCeiling: f64, deltaF0: f64, t: kVector_peakInterpolation, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<Table> { alg::PowerCepstrogram_to_Table_CPPvalues(me, pitchFloor, pitchCeiling, deltaF0, pico(t), ajuste(qstartFit, qendFit, lineType, fitMethod)) }
pub fn PowerCepstrogram_to_Table_peakProminence(me: &PowerCepstrogram, pitchFloor: f64, pitchCeiling: f64, deltaF0: f64, t: kVector_peakInterpolation, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<Table> { alg::PowerCepstrogram_to_Table_peakProminence(me, pitchFloor, pitchCeiling, deltaF0, pico(t), ajuste(qstartFit, qendFit, lineType, fitMethod)) }
pub fn Sound_to_CPP(me: &Sound, pitchFloor: f64, pitchCeiling: f64, dt: f64, maximumFrequency: f64, preEmphasisFrequency: f64, subtractTrendBeforeSmoothing: bool, timeAveragingWindow: f64, quefrencyAveragingWindow: f64, t: kVector_peakInterpolation, qstartFit: f64, qendFit: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<CPP> { alg::Sound_to_CPP(me, pitchFloor, pitchCeiling, dt, maximumFrequency, preEmphasisFrequency, subtractTrendBeforeSmoothing, timeAveragingWindow, quefrencyAveragingWindow, pico(t), ajuste(qstartFit, qendFit, lineType, fitMethod)) }
pub fn Sound_to_Formant_robust(me: &Sound, dt_in: f64, numberOfFormants: f64, maximumFrequency: f64, effectiveAnalysisWidth: f64, preEmphasisFrequency: f64, safetyMargin: f64, numberOfStandardDeviations: f64, maximumNumberOfIterations: i64, tolerance: f64, location: f64, wantlocation: bool) -> R<Formant> { alg::Sound_to_Formant_robust(me, dt_in, numberOfFormants, maximumFrequency, effectiveAnalysisWidth, preEmphasisFrequency, safetyMargin, numberOfStandardDeviations, maximumNumberOfIterations, tolerance, wantlocation) }
pub fn Formant_listFormantSlope(me: &Formant, iformant: i64, tmin: f64, tmax: f64, curveType: kSlopeCurve) -> R<Vec<f64>> { alg::Formant_listFormantSlope(me, iformant, tmin, tmax, alg::kSlopeCurve(curveType.0)) }
// LPC/FormantModeler.cpp y dwtools/DataModeler.cpp
fn limites(useConstraints: bool, l: (f64, f64, f64, f64, f64)) -> Option<alg::Limites> { useConstraints.then_some(l) }
pub fn Formants_getSmoothestInInterval(me: &[&Formant], tmin: f64, tmax: f64, numberOfFormantTracks: i64, numberOfParametersPerTrack: i64, weighFormants: kFormantModelerWeights, useConstraints: bool, numberOfSigmas: f64, power: f64, minF1: f64, maxF1: f64, minF2: f64, maxF2: f64, minF3: f64) -> R<i64> { alg::Formants_getSmoothestInInterval(me, tmin, tmax, numberOfFormantTracks, numberOfParametersPerTrack, numberOfSigmas, power, limites(useConstraints, (minF1, maxF1, minF2, maxF2, minF3))) }
pub fn Sound_getOptimalFormantCeiling(me: &Sound, startTime: f64, endTime: f64, windowLength: f64, timeStep: f64, minFreq: f64, maxFreq: f64, numberOfFrequencySteps: i64, preemphasisFrequency: f64, numberOfFormantTracks: i64, numberOfParametersPerTrack: i64, weighFormants: kFormantModelerWeights, numberOfSigmas: f64, power: f64) -> R<f64> { alg::Sound_getOptimalFormantCeiling(me, startTime, endTime, windowLength, timeStep, minFreq, maxFreq, numberOfFrequencySteps, preemphasisFrequency, numberOfFormantTracks, numberOfParametersPerTrack, numberOfSigmas, power) }
fn intervalo(me: &Sound, robust: bool, t: (f64, f64), w: f64, dt: f64, f: (f64, f64), n: i64, pre: f64, tracks: i64, par: i64, sigmas: f64, power: f64, l: Option<alg::Limites>, out: Option<&mut f64>) -> R<Formant> { let (r, o) = alg::Sound_to_Formant_interval(me, t.0, t.1, w, dt, f.0, f.1, n, pre, tracks, par, sigmas, power, l, robust)?; if let Some(x) = out { *x = o } Ok(r) }
pub fn Sound_to_Formant_interval(me: &Sound, startTime: f64, endTime: f64, windowLength: f64, timeStep: f64, minFreq: f64, maxFreq: f64, numberOfFrequencySteps: i64, preemphasisFrequency: f64, numberOfFormantTracks: i64, numberOfParametersPerTrack: i64, weighFormants: kFormantModelerWeights, numberOfSigmas: f64, power: f64, useConstraints: bool, minF1: f64, maxF1: f64, minF2: f64, maxF2: f64, minF3: f64, out_optimalCeiling: Option<&mut f64>) -> R<Formant> { intervalo(me, false, (startTime, endTime), windowLength, timeStep, (minFreq, maxFreq), numberOfFrequencySteps, preemphasisFrequency, numberOfFormantTracks, numberOfParametersPerTrack, numberOfSigmas, power, limites(useConstraints, (minF1, maxF1, minF2, maxF2, minF3)), out_optimalCeiling) }
pub fn Sound_to_Formant_interval_robust(me: &Sound, startTime: f64, endTime: f64, windowLength: f64, timeStep: f64, minFreq: f64, maxFreq: f64, numberOfFrequencySteps: i64, preemphasisFrequency: f64, numberOfFormantTracks: i64, numberOfParametersPerTrack: i64, weighFormants: kFormantModelerWeights, numberOfSigmas: f64, power: f64, useConstraints: bool, minF1: f64, maxF1: f64, minF2: f64, maxF2: f64, minF3: f64, out_optimalCeiling: Option<&mut f64>) -> R<Formant> { intervalo(me, true, (startTime, endTime), windowLength, timeStep, (minFreq, maxFreq), numberOfFrequencySteps, preemphasisFrequency, numberOfFormantTracks, numberOfParametersPerTrack, numberOfSigmas, power, limites(useConstraints, (minF1, maxF1, minF2, maxF2, minF3)), out_optimalCeiling) }
pub fn Sound_to_OptimalCeilingTier(me: &Sound, windowLength: f64, timeStep: f64, minCeiling: f64, maxCeiling: f64, numberOfFrequencySteps: i64, preemphasisFrequency: f64, smoothingWindow: f64, numberOfFormantTracks: i64, numberOfParametersPerTrack: i64, weighFormants: kFormantModelerWeights, numberOfSigmas: f64, power: f64) -> R<OptimalCeilingTier> { alg::Sound_to_OptimalCeilingTier(me, windowLength, timeStep, minCeiling, maxCeiling, numberOfFrequencySteps, preemphasisFrequency, smoothingWindow, numberOfFormantTracks, numberOfParametersPerTrack, numberOfSigmas, power) }
pub fn Formant_to_FormantModeler(me: &Formant, tmin: f64, tmax: f64, numberOfTracks: i64, numberOfParametersPerTrack: i64) -> R<FormantModeler> { alg::Formant_to_FormantModeler(me, tmin, tmax, &vec![numberOfParametersPerTrack; numberOfTracks.max(0) as usize]) }
pub fn FormantModeler_getVarianceOfParameters(me: &FormantModeler, fromTrack: i64, toTrack: i64, fromIndex: i64, toIndex: i64, nofp: Option<&mut i64>) -> R<f64> { let (r, n) = alg::FormantModeler_getVarianceOfParameters(me, fromTrack, toTrack, fromIndex, toIndex)?; if let Some(x) = nofp { *x = n } Ok(r) }
pub fn FormantModeler_getResidualSumOfSquares(me: &FormantModeler, itrack: i64, n: Option<&mut i64>) -> f64 { alg::FormantModeler_getResidualSumOfSquares(me, itrack) }
pub fn DataModeler_getVarianceOfParameters(me: &DataModeler, fromIndex: i64, toIndex: i64, nofp: Option<&mut i64>) -> R<f64> { let (r, n) = alg::DataModeler_getVarianceOfParameters(me, fromIndex, toIndex)?; if let Some(x) = nofp { *x = n } Ok(r) }
pub fn DataModeler_getResidualSumOfSquares(me: &DataModeler, out_n: Option<&mut i64>) -> f64 { let (r, n) = alg::DataModeler_getResidualSumOfSquares(me); if let Some(x) = out_n { *x = n } r }
pub fn DataModeler_getCoefficientOfDetermination(me: &DataModeler, ssreg: Option<&mut f64>, sstot: Option<&mut f64>) -> R<f64> { let (r, a, b) = alg::DataModeler_getCoefficientOfDetermination(me)?; if let Some(x) = ssreg { *x = a } if let Some(x) = sstot { *x = b } Ok(r) }
// dwsys
pub fn Polynomials_divide(me: &Polynomial, thee: &Polynomial, q: Option<&mut Polynomial>, r: Option<&mut Polynomial>) { let (a, b) = alg::Polynomials_divide(me, thee); if let Some(x) = q { *x = a } if let Some(x) = r { *x = b } }
pub fn Polynomial_divide_firstOrderFactor(me: &mut Polynomial, factor: f64, remainder: Option<&mut f64>) { let r = alg::Polynomial_divide_firstOrderFactor(me, factor); if let Some(x) = remainder { *x = r } }
pub fn Strings_to_StringsIndex(me: &Strings, sorting: kStrings_sorting) -> R<StringsIndex> { alg::Strings_to_StringsIndex(me, alg::kStrings_sorting(sorting.0 + 1)) }
// Los cálculos de SVD están en praat-numeros, sobre su propia estructura.
use praat_numeros::svd as nsvd;
pub fn SVD_getRank(me: &SVD) -> i64 { nsvd::SVD_getRank(&alg::numerica(me)) as i64 }
pub fn SVD_getConditionNumber(me: &SVD) -> f64 { nsvd::SVD_getConditionNumber(&alg::numerica(me)) }
pub fn SVD_getSumOfSingularValues(me: &SVD, from: i64, to: i64) -> R<f64> { nsvd::SVD_getSumOfSingularValues(&alg::numerica(me), from, to) }
pub fn SVD_getSumOfSingularValuesAsFractionOfTotal(me: &SVD, from: i64, to: i64) -> R<f64> { nsvd::SVD_getSumOfSingularValuesAsFractionOfTotal(&alg::numerica(me), from, to) }
pub fn SVD_getMinimumNumberOfSingularValues(me: &SVD, fractionOfSumOfSingularValues: f64) -> R<i64> { nsvd::SVD_getMinimumNumberOfSingularValues(&alg::numerica(me), fractionOfSumOfSingularValues).map(|x| x as i64) }
pub fn SVD_getShrinkageParameter(me: &SVD, effectiveDegreesOfFreedom: f64) -> f64 { nsvd::SVD_getShrinkageParameter(&alg::numerica(me), effectiveDegreesOfFreedom) }
pub fn SVD_getEffectiveDegreesOfFreedom(me: &SVD, shrinkageParameter: f64) -> f64 { nsvd::SVD_getEffectiveDegreesOfFreedom(&alg::numerica(me), shrinkageParameter) }
// Las que en C++ devuelven por punteros.
pub fn CCA_getZeroCorrelationProbability(me: &CCA, index: i64, p1: &mut f64, p2: &mut f64, p3: &mut f64) { (*p1, *p2, *p3) = alg::CCA_getZeroCorrelationProbability(me, index); }
pub fn Correlation_testDiagonality_bartlett(me: &Correlation, n: i64, p1: &mut f64, p2: &mut f64, p3: &mut f64) -> R<()> { (*p1, *p2, *p3) = alg::Correlation_testDiagonality_bartlett(me, n)?; Ok(()) }
pub fn SSCP_getDiagonality_bartlett(me: &SSCP, n: i64, p1: &mut f64, p2: &mut f64, p3: &mut f64) -> R<()> { (*p1, *p2, *p3) = alg::SSCP_getDiagonality_bartlett(me, n)?; Ok(()) }
pub fn Covariance_getSignificanceOfOneMean(me: &Covariance, index: i64, valor: f64, p1: &mut f64, p2: &mut f64, p3: &mut f64) -> R<()> { (*p1, *p2, *p3) = alg::Covariance_getSignificanceOfOneMean(me, index, valor)?; Ok(()) }
pub fn Covariance_getSignificanceOfMeansDifference(me: &Covariance, index1: i64, index2: i64, valor: f64, paired: bool, equalVariances: bool, p1: &mut f64, p2: &mut f64, p3: &mut f64) -> R<()> { (*p1, *p2, *p3) = alg::Covariance_getSignificanceOfMeansDifference(me, index1, index2, valor, paired, equalVariances)?; Ok(()) }
pub fn Covariance_getSignificanceOfOneVariance(me: &Covariance, index: i64, sigmasq: f64, p1: &mut f64, p2: &mut f64, p3: &mut f64) -> R<()> { (*p1, *p2, *p3) = alg::Covariance_getSignificanceOfOneVariance(me, index, sigmasq)?; Ok(()) }
pub fn Covariance_getSignificanceOfVariancesRatio(me: &Covariance, index1: i64, index2: i64, ratio: f64, p1: &mut f64, p2: &mut f64, p3: &mut f64) -> R<()> { (*p1, *p2, *p3) = alg::Covariance_getSignificanceOfVariancesRatio(me, index1, index2, ratio)?; Ok(()) }
pub fn Discriminant_getPartialDiscriminationProbability(me: &Discriminant, n: i64, p1: &mut f64, p2: &mut f64, p3: &mut f64) { (*p1, *p2, *p3) = alg::Discriminant_getPartialDiscriminationProbability(me, n); }
pub fn PCA_getEqualityOfEigenvalues(me: &PCA, from: i64, to: i64, conservative: bool, p1: &mut f64, p2: &mut f64, p3: &mut f64) { (*p1, *p2, *p3) = alg::PCA_getEqualityOfEigenvalues(me, from, to, conservative); }
pub fn Confusion_getFractionCorrect(me: &Confusion, f: &mut f64, n: Option<&mut i64>) -> R<()> { let (a, b) = alg::Confusion_getFractionCorrect(me)?; *f = a; if let Some(x) = n { *x = b } Ok(()) }
pub fn SVD_createFromGeneralMatrix(m: &MAT) -> R<SVD> { praat_algoritmos::dwsys::SVD::SVD_createFromGeneralMatrix(m) }
pub fn Spline_scaleX_(me: &Spline, xmin: f64, xmax: f64) -> Spline { let mut r = copia(me); alg::Spline_scaleX(&mut r, xmin, xmax); r }
pub fn Table_to_StringsIndex_column(me: &mut Table, column: i64, sorting: kStrings_sorting) -> R<StringsIndex> { alg::Table_to_StringsIndex_column(me, column, alg::kStrings_sorting(sorting.0 + 1)) }
pub fn Matrix_Categories_to_TableOfReal(me: &Matrix, thee: &Categories) -> R<TableOfReal> { alg::Matrix_Categories_to_TableOfReal(&me.z, thee) }
pub fn LineSpectralFrequencies_listFrequenciesInFrame(me: &LineSpectralFrequencies, frameNumber: i64) -> R<Vec<f64>> { me.checkIndex(frameNumber)?; Ok(alg::LineSpectralFrequencies_listFrequenciesInFrame(me, frameNumber)) }
pub fn LPC_listCoefficientsInFrame(me: &LPC, frameNumber: i64) -> R<Vec<f64>> { me.checkIndex(frameNumber)?; Ok(alg::LPC_listCoefficientsInFrame(me, frameNumber)) }
// Los avisos que praat-algoritmos no da (SSCP.cpp, Correlation.cpp, TableOfReal_and_Discriminant.cpp).
fn avisa_sscp(me: &TableOfReal, [mut a, mut b, mut c, mut e]: [i64; 4], filas: &str, columnas: &str) {
    let todo = |a: &mut i64, b: &mut i64, n: i64| { if *a == 0 { *a = 1 } if *b == 0 { *b = n } *a >= 1 && *b <= n && *a <= *b };
    if !NUMdefined(&me.data.cells) || !todo(&mut a, &mut b, me.numberOfRows) || !todo(&mut c, &mut e, me.numberOfColumns) { return }
    let (f, g) = (b - a + 1, e - c + 1);
    if f < g { Melder_warning(&format!("The selected number of {filas} ({f}) is less than the selected number of {columnas} ({g}).\nThe SSCP will not have full dimensionality. This may be a problem in later analysis steps.")) }
}
fn avisa_tabla(me: &TableOfReal) { avisa_sscp(me, [0; 4], "rows", "columns") }
/// TableOfReal_to_SSCPList_byLabel: grupos con menos filas que columnas.
fn avisa_grupos(me: &TableOfReal) {
    if me.numberOfRows < 2 { return }
    let mut l: Vec<&str> = me.rowLabels.iter().map(|x| x.as_deref().unwrap_or("")).collect(); l.sort();
    let (mut grupos, mut singulares, mut solos) = (0, 0, 0); let mut i = 0;
    while i < l.len() { let n = l[i..].iter().take_while(|x| **x == l[i]).count(); grupos += 1; if n == 1 { solos += 1 } else if (n as i64) < me.numberOfColumns { singulares += 1 } i += n }
    if singulares > 0 || solos > 0 { Melder_warning(&format!("{grupos} different groups detected: {} group(s) with less rows than columns (of which {solos} with only one row).", singulares + solos)) }
}
fn avisa_discriminante(me: &TableOfReal) { if NUMdefined(&me.data.cells) && me.rowLabels.iter().all(|x| x.as_ref().is_some_and(|x| !x.is_empty())) { avisa_grupos(me); avisa_tabla(me) } }
pub fn TableOfReal_to_SSCP(me: &TableOfReal, a: i64, b: i64, c: i64, e: i64) -> R<SSCP> { avisa_sscp(me, [a, b, c, e], "rows", "columns"); alg::TableOfReal_to_SSCP(me, a, b, c, e) }
pub fn TableOfReal_to_SSCP_rowWeights(me: &TableOfReal, a: i64, b: i64, c: i64, e: i64, w: i64) -> R<SSCP> { let r = alg::TableOfReal_to_SSCP_rowWeights(me, a, b, c, e, w)?; avisa_sscp(me, [a, b, c, e], "data points", "variables"); Ok(r) }
pub fn TableOfReal_to_Correlation(me: &TableOfReal) -> R<Correlation> { avisa_tabla(me); alg::TableOfReal_to_Correlation(me) }
pub fn TableOfReal_to_Correlation_rank(me: &TableOfReal) -> R<Correlation> { avisa_tabla(me); alg::TableOfReal_to_Correlation_rank(me) }
pub fn TableOfReal_to_Covariance(me: &TableOfReal) -> R<Covariance> { avisa_tabla(me); alg::TableOfReal_to_Covariance(me) }
pub fn TableOfReal_to_Discriminant(me: &TableOfReal) -> R<Discriminant> { avisa_discriminante(me); alg::TableOfReal_to_Discriminant(me) }
pub fn PatternList_Categories_to_Discriminant(me: &PatternList, thee: &Categories) -> R<Discriminant> { if let Ok(t) = alg::Matrix_Categories_to_TableOfReal(&me.z, thee) { avisa_discriminante(&t) } alg::PatternList_Categories_to_Discriminant(me, thee) }
/// Los grupos con la covarianza singular usan la conjunta.
fn avisa_conjunta(me: &Discriminant, thee: &TableOfReal, pool: bool) {
    if pool || thee.numberOfColumns != me.eigen_dimension() { return }
    let n = me.groups.iter().flat_map(|g| g.items.iter()).filter(|g| { let g: &SSCP = SSCP::de(&***g).unwrap(); let k = g.numberOfObservations.floor() - 1.0; let mut m = g.data.clone(); m.cells.iter_mut().for_each(|x| *x *= 1.0 / k); praat_numeros::MATlowerCholeskyInverse_inplace(&mut m).is_err() }).count();
    if n > 0 { Melder_warning(&format!("{n} groups use pooled covariance matrix.")) }
}
trait Dimension { fn eigen_dimension(&self) -> i64; }
impl Dimension for Discriminant { fn eigen_dimension(&self) -> i64 { self.eigen.as_ref().map_or(0, |e| e.dimension) } }
pub fn Discriminant_TableOfReal_to_ClassificationTable(me: &mut Discriminant, thee: &TableOfReal, pool: bool, apriori: bool) -> R<ClassificationTable> { let r = alg::Discriminant_TableOfReal_to_ClassificationTable(me, thee, pool, apriori)?; avisa_conjunta(me, thee, pool); Ok(r) }
pub fn Correlation_confidenceIntervals(me: &Correlation, nivel: f64, n: i64, metodo: i64) -> R<TableOfReal> {
    let m = me.numberOfRows * (me.numberOfRows - 1) / 2;
    if nivel > 0.0 && nivel <= 1.0 && me.numberOfObservations > 4.0 && n > m { Melder_warning(&format!("The number of tests that you asked for ({n}) should not exceed the number of elements in the Correlation object ({m}).")) }
    alg::Correlation_confidenceIntervals(me, nivel, n, metodo)
}
fn sintesis<T>(me: &SVD, r: R<T>) -> R<T> { r.map_err(|e| MelderError(e.0.replacen("SVD: no synthesis.", &format!("{}: no synthesis.", messageName(me)), 1).replace(": no Matrix created.", ": no Matrix synthesized."))) }
pub fn SVD_to_Matrix(me: &SVD, a: i64, b: i64) -> R<Matrix> { sintesis(me, alg::SVD_to_Matrix(me, a, b)) }
pub fn SVD_to_TableOfReal(me: &SVD, a: i64, b: i64) -> R<TableOfReal> { sintesis(me, alg::SVD_to_TableOfReal(me, a, b)) }
/// Data_copy conserva el nombre.
pub fn Permutation_permutePartByOther(me: &Permutation, a: i64, other: &Permutation) -> R<Permutation> { let mut r = alg::Permutation_permutePartByOther(me, a, other)?; r.name = me.name.clone(); Ok(r) }
/// El mensaje interior nombra la copia, que en Praat conserva su nombre.
pub fn Permutation_permuteRandomly(me: &Permutation, a: i64, b: i64) -> R<Permutation> { alg::Permutation_permuteRandomly(me, a, b).map_err(|e| MelderError(e.0.replacen("Permutation: not permuted randomly.", &format!("{}: not permuted randomly.", messageName(me)), 1))) }
/// Praat no comprueba el desplazamiento negativo hasta haber mirado los bloques.
pub fn Permutation_interleave(me: &Permutation, a: i64, b: i64, bloque: i64, salto: i64) -> R<Permutation> { if salto < 0 && bloque > 0 { alg::Permutation_interleave(me, a, b, bloque, 0)?; } alg::Permutation_interleave(me, a, b, bloque, salto) }
pub fn SSCP_setValue(me: &mut SSCP, f: i64, c: i64, x: f64) -> R<()> { SSCP_mira(c, me.numberOfColumns, "column")?; SSCP_mira(f, me.numberOfRows, "row")?; alg::SSCP_setValue(me, f, c, x) }
fn SSCP_mira(k: i64, n: i64, que: &str) -> R<()> { if k < 1 { throw(format!("The {que} number should be at least 1, not {k}.")) } else if k > n { throw(format!("The {que} number should be at most {n}, not{k}.")) } else { Ok(()) } }
/// dwtools/Sound_extensions.cpp: los avisos; el cálculo es el de praat-algoritmos.
pub fn Sound_fade(me: &mut Sound, channel: i64, t: f64, fadeTime: f64, fadeOut: bool, fadeGlobal: bool) -> R<()> {
    let que = if fadeOut { "out" } else { "in" };
    if channel >= 0 && channel <= me.ny {
        let tt = if t > me.xmax { me.xmax } else if t < me.xmin { me.xmin } else { t };
        // Praat calcula t1 y t2 con el tiempo ya recortado.
        let (t1, t2) = if fadeTime < 0.0 { (tt + fadeTime, tt) } else { (tt, tt + fadeTime) };
        if t > me.xmax && !fadeOut { Melder_warning("The start time of the fade-in is after the end time of the sound. The fade-in will not happen.") }
        else if t < me.xmin && fadeOut { Melder_warning("The start time of the fade-out is before the start time of the sound. The fade-out will not happen.") }
        else if fadeTime == 0.0 { Melder_warning(&format!("You have given a \"Fade time\" of zero seconds. The fade-{que} will not happen.")) }
        else {
            let (istart, iend) = (Sampled_xToNearestIndex(me, t1)?.max(1), Sampled_xToNearestIndex(me, t2)?);
            if istart >= me.nx { Melder_warning(&format!("The part to fade {que} lies after the end time of the sound. The fade-{que} will not happen.")) }
            else if iend <= 1 { Melder_warning(&format!("The part to fade {que} lies before the start time of the sound. Fade-{que} will be incomplete.")) }
            else if iend.min(me.nx) - istart + 1 < Melder_ifloor(fadeTime.abs() / me.dx)? { Melder_warning(&format!("The fade time is larger than the part of the sound to fade {que}. Fade-{que} will be incomplete.")) }
        }
    }
    alg::Sound_fade(me, channel, t, fadeTime, fadeOut, fadeGlobal)
}
pub fn Discriminant_PatternList_to_Categories(me: &mut Discriminant, thee: &PatternList, pool: bool, apriori: bool) -> R<Categories> { let r = alg::Discriminant_PatternList_to_Categories(me, thee, pool, apriori)?; let mut t = TableOfReal::default(); t.numberOfColumns = thee.nx; avisa_conjunta(me, &t, pool); Ok(r) }
#[path = "AnalyticSound.rs"] pub mod m_AnalyticSound;
pub use m_AnalyticSound::*;
#[path = "ConstantQSpectrograms.rs"] pub mod m_ConstantQSpectrograms;
pub use m_ConstantQSpectrograms::*;
#[path = "Ltas_extensions.rs"] pub mod m_Ltas_extensions;
pub use m_Ltas_extensions::*;
#[path = "MultiSampledSpectrogram.rs"] pub mod m_MultiSampledSpectrogram;
pub use m_MultiSampledSpectrogram::*;
#[path = "Sound_and_MultiSampledSpectrogram.rs"] pub mod m_Sound_and_MultiSampledSpectrogram;
pub use m_Sound_and_MultiSampledSpectrogram::*;
#[path = "Sound_and_Spectrogram_extensions.rs"] pub mod m_Sound_and_Spectrogram_extensions;
pub use m_Sound_and_Spectrogram_extensions::*;
#[path = "Spectrum_and_MultiSampledSpectrogram.rs"] pub mod m_Spectrum_and_MultiSampledSpectrogram;
pub use m_Spectrum_and_MultiSampledSpectrogram::*;
#[path = "SpeechSynthesizer.rs"] pub mod m_SpeechSynthesizer;
pub use m_SpeechSynthesizer::*;
#[path = "SpeechSynthesizer_and_TextGrid.rs"] pub mod m_SpeechSynthesizer_and_TextGrid;
pub use m_SpeechSynthesizer_and_TextGrid::*;
#[path = "FileInMemory.rs"] pub mod m_FileInMemory;
pub use m_FileInMemory::*;
#[path = "SoundSet.rs"] pub mod m_SoundSet;
pub use m_SoundSet::*;
#[path = "Cepstrumc.rs"] pub mod m_Cepstrumc;
pub use m_Cepstrumc::*;
#[path = "Electroglottogram.rs"] pub mod m_Electroglottogram;
pub use m_Electroglottogram::*;
#[path = "Spectrum_and_AnalyticSound.rs"] pub mod m_Spectrum_and_AnalyticSound;
pub use m_Spectrum_and_AnalyticSound::*;
