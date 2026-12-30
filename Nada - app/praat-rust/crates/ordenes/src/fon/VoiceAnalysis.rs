// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/VoiceAnalysis.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn PointProcess_getJitter_local(me: &PointProcess, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64) -> f64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let pointNumbers = &PointProcess_getWindowPoints(me, tmin, tmax);
    let mut numberOfPeriods = pointNumbers.size() - 1;
    if numberOfPeriods < 2 {
        return undefined;
    }
    let mut sum = Largo::from(0.0);
    for i in pointNumbers.first + 1..pointNumbers.last {
        let p1 = me.t[u(i)] - me.t[u(i - 1)];
        let p2 = me.t[u(i + 1)] - me.t[u(i)];
        let intervalFactor = (if p1 > p2 { p1 / p2 } else { p2 / p1 });
        if pmin == pmax || (p1 >= pmin && p1 <= pmax && p2 >= pmin && p2 <= pmax && intervalFactor <= maximumPeriodFactor) {
            sum += Largo::from(fabs(p1 - p2));
        } else {
            numberOfPeriods -= 1;
        }
    }
    if numberOfPeriods < 2 {
        return undefined;
    }
    (sum / Largo::entero((numberOfPeriods - 1))).f64() / PointProcess_getMeanPeriod(me, tmin, tmax, pmin, pmax, maximumPeriodFactor)
}
pub fn PointProcess_getJitter_local_absolute(me: &PointProcess, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64) -> f64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let pointNumbers = &PointProcess_getWindowPoints(me, tmin, tmax);
    let mut numberOfPeriods = pointNumbers.size() - 1;
    if numberOfPeriods < 2 {
        return undefined;
    }
    let mut sum = Largo::from(0.0);
    for i in pointNumbers.first + 1..pointNumbers.last {
        let p1 = me.t[u(i)] - me.t[u(i - 1)];
        let p2 = me.t[u(i + 1)] - me.t[u(i)];
        let intervalFactor = (if p1 > p2 { p1 / p2 } else { p2 / p1 });
        if pmin == pmax || (p1 >= pmin && p1 <= pmax && p2 >= pmin && p2 <= pmax && intervalFactor <= maximumPeriodFactor) {
            sum += Largo::from(fabs(p1 - p2));
        } else {
            numberOfPeriods -= 1;
        }
    }
    if numberOfPeriods < 2 {
        return undefined;
    }
    (sum / Largo::entero((numberOfPeriods - 1))).f64()
}
pub fn PointProcess_getJitter_rap(me: &PointProcess, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64) -> f64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let pointNumbers = &PointProcess_getWindowPoints(me, tmin, tmax);
    let mut numberOfPeriods = pointNumbers.size() - 1;
    if numberOfPeriods < 3 {
        return undefined;
    }
    let mut sum = Largo::from(0.0);
    for i in pointNumbers.first + 2..pointNumbers.last {
        let p1 = me.t[u(i - 1)] - me.t[u(i - 2)];
        let p2 = me.t[u(i)] - me.t[u(i - 1)];
        let p3 = me.t[u(i + 1)] - me.t[u(i)];
        let intervalFactor1 = (if p1 > p2 { p1 / p2 } else { p2 / p1 });
        let intervalFactor2 = (if p2 > p3 { p2 / p3 } else { p3 / p2 });
        if pmin == pmax || (p1 >= pmin && p1 <= pmax && p2 >= pmin && p2 <= pmax && p3 >= pmin && p3 <= pmax && intervalFactor1 <= maximumPeriodFactor && intervalFactor2 <= maximumPeriodFactor) {
            sum += Largo::from(fabs(p2 - (p1 + p2 + p3) / 3.0));
        } else {
            numberOfPeriods -= 1;
        }
    }
    if numberOfPeriods < 3 {
        return undefined;
    }
    (sum / Largo::entero((numberOfPeriods - 2))).f64() / PointProcess_getMeanPeriod(me, tmin, tmax, pmin, pmax, maximumPeriodFactor)
}
pub fn PointProcess_getJitter_ppq5(me: &PointProcess, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64) -> f64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let pointNumbers = &PointProcess_getWindowPoints(me, tmin, tmax);
    let mut numberOfPeriods = pointNumbers.size() - 1;
    if numberOfPeriods < 5 {
        return undefined;
    }
    let mut sum = Largo::from(0.0);
    for i in pointNumbers.first + 5..=pointNumbers.last {
        let p1 = me.t[u(i - 4)] - me.t[u(i - 5)];
        let p2 = me.t[u(i - 3)] - me.t[u(i - 4)];
        let p3 = me.t[u(i - 2)] - me.t[u(i - 3)];
        let p4 = me.t[u(i - 1)] - me.t[u(i - 2)];
        let p5 = me.t[u(i)] - me.t[u(i - 1)];
        let f1 = (if p1 > p2 { p1 / p2 } else { p2 / p1 });
        let f2 = (if p2 > p3 { p2 / p3 } else { p3 / p2 });
        let f3 = (if p3 > p4 { p3 / p4 } else { p4 / p3 });
        let f4 = (if p4 > p5 { p4 / p5 } else { p5 / p4 });
        if pmin == pmax || (p1 >= pmin && p1 <= pmax && p2 >= pmin && p2 <= pmax && p3 >= pmin && p3 <= pmax && p4 >= pmin && p4 <= pmax && p5 >= pmin && p5 <= pmax && f1 <= maximumPeriodFactor && f2 <= maximumPeriodFactor && f3 <= maximumPeriodFactor && f4 <= maximumPeriodFactor) {
            sum += Largo::from(fabs(p3 - (p1 + p2 + p3 + p4 + p5) / 5.0));
        } else {
            numberOfPeriods -= 1;
        }
    }
    if numberOfPeriods < 5 {
        return undefined;
    }
    (sum / Largo::entero((numberOfPeriods - 4))).f64() / PointProcess_getMeanPeriod(me, tmin, tmax, pmin, pmax, maximumPeriodFactor)
}
pub fn PointProcess_getJitter_ddp(me: &PointProcess, tmin: f64, tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64) -> f64 {
    let rap = PointProcess_getJitter_rap(me, tmin, tmax, pmin, pmax, maximumPeriodFactor);
    (if isdefined(rap) { 3.0 * rap } else { undefined })
}
// REVISAR: función Melder_clearError; función Melder_hasError
pub fn PointProcess_Sound_getShimmer_local(me: &PointProcess, thee: &Sound, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64, maximumAmplitudeFactor: f64) -> R<f64> {
    (|| -> R<f64> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let peaks = PointProcess_Sound_to_AmplitudeTier_period(me, thee, tmin, tmax, pmin, pmax, maximumPeriodFactor)?;
        return Ok(AmplitudeTier_getShimmer_local_u(&peaks, pmin, pmax, maximumAmplitudeFactor));
    })().or_else(|e| if e.0.contains("Too few pulses between ") { Ok(undefined) } else { Err(e).context(|| format!("{} & {}: shimmer (local) not computed.", messageName(me), messageName(thee))) })
}
// REVISAR: función Melder_clearError; función Melder_hasError
pub fn PointProcess_Sound_getShimmer_local_dB(me: &PointProcess, thee: &Sound, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64, maximumAmplitudeFactor: f64) -> R<f64> {
    (|| -> R<f64> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let peaks = PointProcess_Sound_to_AmplitudeTier_period(me, thee, tmin, tmax, pmin, pmax, maximumPeriodFactor)?;
        return Ok(AmplitudeTier_getShimmer_local_dB_u(&peaks, pmin, pmax, maximumAmplitudeFactor));
    })().or_else(|e| if e.0.contains("Too few pulses between ") { Ok(undefined) } else { Err(e).context(|| format!("{} & {}: shimmer (local, dB) not computed.", messageName(me), messageName(thee))) })
}
// REVISAR: función Melder_clearError; función Melder_hasError
pub fn PointProcess_Sound_getShimmer_apq3(me: &PointProcess, thee: &Sound, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64, maximumAmplitudeFactor: f64) -> R<f64> {
    (|| -> R<f64> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let peaks = PointProcess_Sound_to_AmplitudeTier_period(me, thee, tmin, tmax, pmin, pmax, maximumPeriodFactor)?;
        return Ok(AmplitudeTier_getShimmer_apq3_u(&peaks, pmin, pmax, maximumAmplitudeFactor));
    })().or_else(|e| if e.0.contains("Too few pulses between ") { Ok(undefined) } else { Err(e).context(|| format!("{} & {}: shimmer (apq3) not computed.", messageName(me), messageName(thee))) })
}
// REVISAR: función Melder_clearError; función Melder_hasError
pub fn PointProcess_Sound_getShimmer_apq5(me: &PointProcess, thee: &Sound, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64, maximumAmplitudeFactor: f64) -> R<f64> {
    (|| -> R<f64> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let peaks = PointProcess_Sound_to_AmplitudeTier_period(me, thee, tmin, tmax, pmin, pmax, maximumPeriodFactor)?;
        return Ok(AmplitudeTier_getShimmer_apq5_u(&peaks, pmin, pmax, maximumAmplitudeFactor));
    })().or_else(|e| if e.0.contains("Too few pulses between ") { Ok(undefined) } else { Err(e).context(|| format!("{} & {}: shimmer (apq5) not computed.", messageName(me), messageName(thee))) })
}
// REVISAR: función Melder_clearError; función Melder_hasError
pub fn PointProcess_Sound_getShimmer_apq11(me: &PointProcess, thee: &Sound, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64, maximumAmplitudeFactor: f64) -> R<f64> {
    (|| -> R<f64> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let peaks = PointProcess_Sound_to_AmplitudeTier_period(me, thee, tmin, tmax, pmin, pmax, maximumPeriodFactor)?;
        return Ok(AmplitudeTier_getShimmer_apq11_u(&peaks, pmin, pmax, maximumAmplitudeFactor));
    })().or_else(|e| if e.0.contains("Too few pulses between ") { Ok(undefined) } else { Err(e).context(|| format!("{} & {}: shimmer (apq11) not computed.", messageName(me), messageName(thee))) })
}
// REVISAR: función Melder_clearError; función Melder_hasError
pub fn PointProcess_Sound_getShimmer_dda(me: &PointProcess, thee: &Sound, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64, maximumAmplitudeFactor: f64) -> R<f64> {
    (|| -> R<f64> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let peaks = PointProcess_Sound_to_AmplitudeTier_period(me, thee, tmin, tmax, pmin, pmax, maximumPeriodFactor)?;
        let apq3 = AmplitudeTier_getShimmer_apq3_u(&peaks, pmin, pmax, maximumAmplitudeFactor);
        return Ok((if isdefined(apq3) { 3.0 * apq3 } else { undefined }));
    })().or_else(|e| if e.0.contains("Too few pulses between ") { Ok(undefined) } else { Err(e).context(|| format!("{} & {}: shimmer (dda) not computed.", messageName(me), messageName(thee))) })
}
// REVISAR: función Melder_clearError; función Melder_hasError
pub fn PointProcess_Sound_getShimmer_multi(me: &PointProcess, thee: &Sound, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64, maximumAmplitudeFactor: f64, mut local: Option<&mut f64>, mut local_dB: Option<&mut f64>, mut apq3: Option<&mut f64>, mut apq5: Option<&mut f64>, mut apq11: Option<&mut f64>, mut dda: Option<&mut f64>) -> R<()> {
    let r = (|| -> R<()> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let peaks = PointProcess_Sound_to_AmplitudeTier_period(me, thee, tmin, tmax, pmin, pmax, maximumPeriodFactor)?;
        if let Some(local) = local.as_deref_mut() {
            *local = AmplitudeTier_getShimmer_local_u(&peaks, pmin, pmax, maximumAmplitudeFactor);
        }
        if let Some(local_dB) = local_dB.as_deref_mut() {
            *local_dB = AmplitudeTier_getShimmer_local_dB_u(&peaks, pmin, pmax, maximumAmplitudeFactor);
        }
        if let Some(apq3) = apq3.as_deref_mut() {
            *apq3 = AmplitudeTier_getShimmer_apq3_u(&peaks, pmin, pmax, maximumAmplitudeFactor);
        }
        if let Some(apq5) = apq5.as_deref_mut() {
            *apq5 = AmplitudeTier_getShimmer_apq5_u(&peaks, pmin, pmax, maximumAmplitudeFactor);
        }
        if let Some(apq11) = apq11.as_deref_mut() {
            *apq11 = AmplitudeTier_getShimmer_apq11_u(&peaks, pmin, pmax, maximumAmplitudeFactor);
        }
        if let Some(dda) = dda.as_deref_mut() {
            *dda = 3.0 * AmplitudeTier_getShimmer_apq3_u(&peaks, pmin, pmax, maximumAmplitudeFactor);
        }
        Ok(())
    })();
    if let Err(e) = r {
        if e.0.contains("Too few pulses between ") {
            if let Some(local) = local.as_deref_mut() {
                *local = undefined;
            }
            if let Some(local_dB) = local_dB.as_deref_mut() {
                *local_dB = undefined;
            }
            if let Some(apq3) = apq3.as_deref_mut() {
                *apq3 = undefined;
            }
            if let Some(apq5) = apq5.as_deref_mut() {
                *apq5 = undefined;
            }
            if let Some(apq11) = apq11.as_deref_mut() {
                *apq11 = undefined;
            }
            if let Some(dda) = dda.as_deref_mut() {
                *dda = undefined;
            }
        } else {
            return throw(format!("{} & {}: shimmer measures not computed.", messageName(me), messageName(thee)));
        }
    }
    Ok(())
}
// REVISAR: campo o:MelderCountAndFraction.count
pub fn Sound_Pitch_PointProcess_voiceReport(sound: &Sound, pitch: &Pitch, pulses: &PointProcess, mut tmin: f64, mut tmax: f64, floor: f64, ceiling: f64, maximumPeriodFactor: f64, maximumAmplitudeFactor: f64, silenceThreshold: f64, voicingThreshold: f64) -> R<()> {
    (|| -> R<()> {
        Function_unidirectionalAutowindow(sound, &mut tmin, &mut tmax);
        MelderInfo_writeLine(&format!("   From {} to {} seconds (duration: {} seconds)", ftoa::fixed(tmin, 6), ftoa::fixed(tmax, 6), ftoa::fixed(tmax - tmin, 6)));
        let medianPitch = Pitch_getQuantile(pitch, tmin, tmax, 0.50, kPitch_unit::HERTZ)?;
        let meanPitch = Pitch_getMean(pitch, tmin, tmax, kPitch_unit::HERTZ)?;
        let stdevPitch = Pitch_getStandardDeviation(pitch, tmin, tmax, kPitch_unit::HERTZ)?;
        let minimumPitch = Pitch_getMinimum(pitch, tmin, tmax, kPitch_unit::HERTZ, 1 != 0)?;
        let maximumPitch = Pitch_getMaximum(pitch, tmin, tmax, kPitch_unit::HERTZ, 1 != 0)?;
        MelderInfo_writeLine(&"Pitch:");
        MelderInfo_writeLine(&format!("   Median pitch: {} Hz", ftoa::fixed(medianPitch, 3)));
        MelderInfo_writeLine(&format!("   Mean pitch: {} Hz", ftoa::fixed(meanPitch, 3)));
        MelderInfo_writeLine(&format!("   Standard deviation: {} Hz", ftoa::fixed(stdevPitch, 3)));
        MelderInfo_writeLine(&format!("   Minimum pitch: {} Hz", ftoa::fixed(minimumPitch, 3)));
        MelderInfo_writeLine(&format!("   Maximum pitch: {} Hz", ftoa::fixed(maximumPitch, 3)));
        let pmin = 0.8 / ceiling;
        let pmax = 1.25 / floor;
        let pulseNumbers = &PointProcess_getWindowPoints(pulses, tmin, tmax);
        let numberOfPeriods = PointProcess_getNumberOfPeriods(pulses, tmin, tmax, pmin, pmax, maximumPeriodFactor);
        let meanPeriod = PointProcess_getMeanPeriod(pulses, tmin, tmax, pmin, pmax, maximumPeriodFactor);
        let stdevPeriod = PointProcess_getStdevPeriod(pulses, tmin, tmax, pmin, pmax, maximumPeriodFactor);
        MelderInfo_writeLine(&"Pulses:");
        MelderInfo_writeLine(&format!("   Number of pulses: {}", pulseNumbers.size()));
        MelderInfo_writeLine(&format!("   Number of periods: {}", numberOfPeriods));
        MelderInfo_writeLine(&format!("   Mean period: {} seconds", Melder_fixedExponent(meanPeriod, -3, 6)));
        MelderInfo_writeLine(&format!("   Standard deviation of period: {} seconds", Melder_fixedExponent(stdevPeriod, -3, 6)));
        let unvoicedFraction = &Pitch_getFractionOfLocallyUnvoicedFrames(pitch, tmin, tmax, ceiling, silenceThreshold, voicingThreshold);
        let breaks = &PointProcess_getCountAndFractionOfVoiceBreaks(pulses, tmin, tmax, pmax);
        MelderInfo_writeLine(&"Voicing:");
        MelderInfo_writeLine(&format!("   Fraction of locally unvoiced frames: {}   ({} / {})", ftoa::percent(unvoicedFraction.get(), 3), d(unvoicedFraction.numerator), unvoicedFraction.denominator));
        MelderInfo_writeLine(&format!("   Number of voice breaks: {}", breaks.count));
        MelderInfo_writeLine(&format!("   Degree of voice breaks: {}   ({} seconds / {} seconds)", ftoa::percent(breaks.get(), 3), ftoa::fixed(breaks.numerator, 6), ftoa::fixed(breaks.denominator as f64, 6)));
        let jitterLocal = PointProcess_getJitter_local(pulses, tmin, tmax, pmin, pmax, maximumPeriodFactor);
        let jitterLocal_s = PointProcess_getJitter_local_absolute(pulses, tmin, tmax, pmin, pmax, maximumPeriodFactor);
        let rap = PointProcess_getJitter_rap(pulses, tmin, tmax, pmin, pmax, maximumPeriodFactor);
        let ppq5 = PointProcess_getJitter_ppq5(pulses, tmin, tmax, pmin, pmax, maximumPeriodFactor);
        let ddp = PointProcess_getJitter_ddp(pulses, tmin, tmax, pmin, pmax, maximumPeriodFactor);
        MelderInfo_writeLine(&"Jitter:");
        MelderInfo_writeLine(&format!("   Jitter (local): {}", ftoa::percent(jitterLocal, 3)));
        MelderInfo_writeLine(&format!("   Jitter (local, absolute): {} seconds", Melder_fixedExponent(jitterLocal_s, -6, 3)));
        MelderInfo_writeLine(&format!("   Jitter (rap): {}", ftoa::percent(rap, 3)));
        MelderInfo_writeLine(&format!("   Jitter (ppq5): {}", ftoa::percent(ppq5, 3)));
        MelderInfo_writeLine(&format!("   Jitter (ddp): {}", ftoa::percent(ddp, 3)));
        let mut shimmerLocal = 0.0;
        let mut shimmerLocal_dB = 0.0;
        let mut apq3 = 0.0;
        let mut apq5 = 0.0;
        let mut apq11 = 0.0;
        let mut dda = 0.0;
        PointProcess_Sound_getShimmer_multi(pulses, sound, tmin, tmax, pmin, pmax, maximumPeriodFactor, maximumAmplitudeFactor, Some(&mut shimmerLocal), Some(&mut shimmerLocal_dB), Some(&mut apq3), Some(&mut apq5), Some(&mut apq11), Some(&mut dda))?;
        MelderInfo_writeLine(&"Shimmer:");
        MelderInfo_writeLine(&format!("   Shimmer (local): {}", ftoa::percent(shimmerLocal, 3)));
        MelderInfo_writeLine(&format!("   Shimmer (local, dB): {} dB", ftoa::fixed(shimmerLocal_dB, 3)));
        MelderInfo_writeLine(&format!("   Shimmer (apq3): {}", ftoa::percent(apq3, 3)));
        MelderInfo_writeLine(&format!("   Shimmer (apq5): {}", ftoa::percent(apq5, 3)));
        MelderInfo_writeLine(&format!("   Shimmer (apq11): {}", ftoa::percent(apq11, 3)));
        MelderInfo_writeLine(&format!("   Shimmer (dda): {}", ftoa::percent(dda, 3)));
        let meanAutocorrelation = Pitch_getMeanStrength(pitch, tmin, tmax, Pitch_STRENGTH_UNIT_AUTOCORRELATION)?;
        let meanNHR = Pitch_getMeanStrength(pitch, tmin, tmax, Pitch_STRENGTH_UNIT_NOISE_HARMONICS_RATIO)?;
        let meanHNR_dB = Pitch_getMeanStrength(pitch, tmin, tmax, Pitch_STRENGTH_UNIT_HARMONICS_NOISE_DB)?;
        MelderInfo_writeLine(&"Harmonicity of the voiced parts only:");
        MelderInfo_writeLine(&format!("   Mean autocorrelation: {}", ftoa::fixed(meanAutocorrelation, 6)));
        MelderInfo_writeLine(&format!("   Mean noise-to-harmonics ratio: {}", ftoa::fixed(meanNHR, 6)));
        MelderInfo_writeLine(&format!("   Mean harmonics-to-noise ratio: {} dB", ftoa::fixed(meanHNR_dB, 3)));
        let h1minusH2 = PointProcess_Sound_to_H1minusH2Tier_u(pulses, sound, tmin, tmax, pmin, pmax, maximumPeriodFactor)?;
        let meanOfThePoints = RealTier_getMean_points_u(&h1minusH2, tmin, tmax);
        let meanOfTheCurve = RealTier_getMean_curve_u(&h1minusH2, tmin, tmax);
        MelderInfo_writeLine(&"H1-minus-H2:");
        MelderInfo_writeLine(&format!("   Mean of the points: {} dB", ftoa::fixed(meanOfThePoints, 3)));
        MelderInfo_writeLine(&format!("   Mean of the curve: {} dB", ftoa::fixed(meanOfTheCurve, 3)));
        Ok(())
    })().context(|| format!("{} & {} & {}: voice report not computed.", messageName(sound), messageName(pitch), messageName(pulses)))
}

