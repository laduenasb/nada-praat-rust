// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_extensions.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
/// Distinta de la de Intensity_extensions: admite el final de la grada.
fn IntervalTier_addBoundaryUnsorted(me: &mut IntervalTier, mut iinterval: i64, time: f64, leftLabel: &str) -> R<()> {
    if !(time > me.xmin && time <= me.xmax) { return throw("Time is outside interval."); }
    if iinterval <= 0 { iinterval = IntervalTier_timeToLowIndex(me, time) }
    let ti = &mut me.intervals.at[u(iinterval)];
    ti.xmax = time;
    TextInterval_setText(ti, leftLabel)?;
    if time != me.xmax { let nuevo = TextInterval_create(time, me.xmax, "")?; me.intervals.at.push(nuevo) }
    Ok(())
}
pub fn PitchTier_modifyExcursionRange(me: &mut PitchTier, tmin: f64, tmax: f64, multiplier: f64, fref_Hz: f64) {
    if fref_Hz <= 0.0 {
        return;
    }
    let fref_st = 12.0 * log(fref_Hz / 100.0) / NUMln2;
    for i in 1..=me.points.at.len() as i64 {
        let point = &mut me.points.at[u(i)];
        let f = point.value;
        if point.number < tmin || point.number > tmax {
            continue;
        }
        if f > 0.0 {
            let f_st = fma(12.0 * NUMlog2(f / fref_Hz), multiplier, fref_st);
            point.value = 100.0 * exp(f_st * (NUMln2 / 12.0));
        }
    }
}
pub fn Pitch_scaleDuration(me: &mut Pitch, multiplier: f64) {
    if multiplier != 1.0 {
        me.dx *= multiplier;
        me.x1 = fma((me.x1 - me.xmin), multiplier, me.xmin);
        me.xmax = fma((me.xmax - me.xmin), multiplier, me.xmin);
    }
}
pub fn Pitch_scalePitch(me: &mut Pitch, multiplier: f64) {
    for i in 1..=me.nx {
        let mut f = me.frames[u(i)].candidates[u(1)].frequency;
        f *= multiplier;
        if f < me.ceiling {
            me.frames[u(i)].candidates[u(1)].frequency = f;
        }
    }
}
pub fn Sound_derivative(me: &Sound, lowPassFrequency: f64, smoothing: f64, peakAmplitude: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound_to_Spectrum(me, false)?; let ult = thee.nx;
        for ifreq in 1..=thee.nx - 1 {
            let frequency = Sampled_indexToX(&thee, ifreq);
            let im = thee.z[p(2, ifreq)];
            thee.z[p(2, ifreq)] = NUM2pi * frequency * thee.z[p(1, ifreq)];
            thee.z[p(1, ifreq)] = -NUM2pi * frequency * im;
        }
        thee.z[p(1, ult)] = 0.0;
        thee.z[p(2, ult)] = 0.0;
        Spectrum_passHannBand(&mut thee, 0.0, lowPassFrequency, smoothing);
        let mut him = Spectrum_to_Sound(&thee)?;
        if peakAmplitude != 0.0 {
            Vector_scale(&mut him, peakAmplitude)?;
        }
        Ok(him)
    })().context(|| format!("{}: cannot create the derivative of the Sound.", messageName(me)))
}
pub fn Sound_derivative2(me: &Sound, lowPassFrequency: f64, smoothing: f64, peakAmplitude: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound_to_Spectrum(me, false)?; let ult = thee.nx;
        for ifreq in 1..=thee.nx {
            let frequency = Sampled_indexToX(&thee, ifreq);
            let im = thee.z[p(2, ifreq)];
            thee.z[p(2, ifreq)] = NUM2pi * frequency * thee.z[p(1, ifreq)];
            thee.z[p(1, ifreq)] = -NUM2pi * frequency * im;
        }
        let nyquistFrequency = 0.5 / me.dx;
        if lowPassFrequency < nyquistFrequency {
            Spectrum_passHannBand(&mut thee, 0.0, lowPassFrequency, smoothing);
        }
        let mut him = Spectrum_to_Sound(&thee)?;
        if peakAmplitude != 0.0 {
            Vector_scale(&mut him, peakAmplitude)?;
        }
        Ok(him)
    })().context(|| format!("{}: cannot create the derivative of the Sound.", messageName(me)))
}
pub fn Sound_create2(minimumTime: f64, maximumTime: f64, samplingFrequency: f64) -> R<Sound> {
    Ok(Sound_create(1, minimumTime, maximumTime, Melder_iround((maximumTime - minimumTime) * samplingFrequency)?, 1.0 / samplingFrequency, minimumTime + 0.5 / samplingFrequency)?)
}
pub fn Sound_createToneComplex(minimumTime: f64, maximumTime: f64, samplingFrequency: f64, firstFrequency: f64, numberOfComponents: i64, frequencyDistance: f64, mistunedComponent: i64, mistuningFraction: f64, scaleAmplitudes: bool) -> R<Sound> {
    (|| -> R<Sound> {
        let mut me = Sound_create2(minimumTime, maximumTime, samplingFrequency)?;
        for j in 1..=numberOfComponents {
            let fraction = (if j == mistunedComponent { mistuningFraction } else { 0.0 });
            let w = NUM2pi * fma(((j - 1) as f64 + fraction), frequencyDistance, firstFrequency);
            let delta = w * me.dx;
            let alpha = 2.0 * sin(delta / 2.0) * sin(delta / 2.0);
            let beta = sin(delta);
            let mut sint = sin(w * me.x1);
            let mut cost = cos(w * me.x1);
            me.z[p(1, 1)] += sint;
            for i in 2..=me.nx {
                let costd = cost - fma(alpha, cost, beta * sint);
                let sintd = sint - fma(alpha, sint, -(beta * cost));
                me.z[p(1, i)] += sintd;
                cost = costd;
                sint = sintd;
            }
        }
        if scaleAmplitudes {
            Vector_scale(&mut me, 0.99996948)?;
        }
        Ok(me)
    })().context(|| "Sound not created from tone complex.".into())
}
// REVISAR: índice en f64
pub fn NUMgammatoneFilter4(x: &[f64], y: &mut [f64], n: i64, centre_frequency: f64, bandwidth: f64, samplingFrequency: f64) {
    let mut a: Vec<f64> = vec![Default::default(); (5) as usize];
    let mut b: Vec<f64> = vec![Default::default(); (9) as usize];
    let dt = 1.0 / samplingFrequency;
    let wt = NUMpi * centre_frequency * dt;
    let bt = 2.0 * NUMpi * bandwidth * dt;
    let dt2 = dt * dt;
    let dt4 = dt2 * dt2;
    a[u(0)] = dt4;
    a[u(1)] = -4.0 * dt4 * cos(2.0 * wt) * exp(-bt);
    a[u(2)] = 6.0 * dt4 * cos(4.0 * wt) * exp(-2.0 * bt);
    a[u(3)] = -4.0 * dt4 * cos(6.0 * wt) * exp(-3.0 * bt);
    a[u(4)] = dt4 * cos(8.0 * wt) * exp(-4.0 * bt);
    b[u(0)] = 1.0;
    b[u(1)] = -8.0 * cos(2.0 * wt) * exp(-bt);
    b[u(2)] = fma(12.0, cos(4.0 * wt), 16.0) * exp(-2.0 * bt);
    b[u(3)] = fma(-48.0, cos(2.0 * wt), -(8.0 * cos(6.0 * wt))) * exp(-3.0 * bt);
    b[u(4)] = fma(2.0, cos(8.0 * wt), fma(32.0, cos(4.0 * wt), 36.0)) * exp(-4.0 * bt);
    b[u(5)] = fma(-48.0, cos(2.0 * wt), -(8.0 * cos(6.0 * wt))) * exp(-5.0 * bt);
    b[u(6)] = fma(12.0, cos(4.0 * wt), 16.0) * exp(-6.0 * bt);
    b[u(7)] = -8.0 * cos(2.0 * wt) * exp(-7.0 * bt);
    b[u(8)] = exp(-8.0 * bt);
    let zr = cos(2.0 * wt);
    let zi = -sin(2.0 * wt);
    let mut dr = a[u(4)];
    let mut di = 0.0;
    let mut tr = 0.0;
    let mut ti = 0.0;
    let mut nr = 0.0;
    let mut ni = 0.0;
    for j in 1..=4 {
        tr = fma(-zi, di, fma(zr, dr, a[u(4 - j)]));
        ti = fma(zi, dr, zr * di);
        dr = tr;
        di = ti;
    }
    dr = b[u(8)];
    di = 0.0;
    for j in 1..=8 {
        nr = fma(-zi, di, fma(zr, dr, b[u(8 - j)]));
        ni = fma(zi, dr, zr * di);
        dr = nr;
        di = ni;
    }
    let n2 = fma(nr, nr, ni * ni);
    let gr = fma(tr, nr, ti * ni);
    let gi = fma(ti, nr, -(tr * ni));
    let gain = hypot(gr, gi) / n2;
    for j in 0..=4 {
        a[u(j)] /= gain;
    }
    if Melder_debug == -1 {
        for i in 0..=4 {}
        for i in 0..=8 {}
    }
    let n8 = if n < 8 { n } else { 8 };
    for i in 1..=n8 {
        y[u(i)] = a[u(0)] * x[u(i)];
        if i > 1 {
            y[u(i)] += fma(a[u(1)], x[u(i - 1)], -(b[u(1)] * y[u(i - 1)]));
        } else {
            continue;
        }
        if i > 2 {
            y[u(i)] += fma(a[u(2)], x[u(i - 2)], -(b[u(2)] * y[u(i - 2)]));
        } else {
            continue;
        }
        if i > 3 {
            y[u(i)] += fma(a[u(3)], x[u(i - 3)], -(b[u(3)] * y[u(i - 3)]));
        } else {
            continue;
        }
        if i > 4 {
            y[u(i)] += fma(a[u(4)], x[u(i - 4)], -(b[u(4)] * y[u(i - 4)]));
        } else {
            continue;
        }
        if i > 5 {
            y[u(i)] -= b[u(5)] * y[u(i - 5)];
        } else {
            continue;
        }
        if i > 6 {
            y[u(i)] -= b[u(6)] * y[u(i - 6)];
        } else {
            continue;
        }
        if i > 7 {
            y[u(i)] -= b[u(7)] * y[u(i - 7)];
        }
    }
    for i in n8 + 1..=n {
        y[u(i)] = fma(-b[u(8)], y[u(i - 8)], fma(-b[u(7)], y[u(i - 7)], fma(-b[u(6)], y[u(i - 6)], fma(-b[u(5)], y[u(i - 5)], fma(-b[u(4)], y[u(i - 4)], fma(-b[u(3)], y[u(i - 3)], fma(-b[u(2)], y[u(i - 2)], fma(-b[u(1)], y[u(i - 1)], fma(a[u(4)], x[u(i - 4)], fma(a[u(3)], x[u(i - 3)], fma(a[u(2)], x[u(i - 2)], fma(a[u(0)], x[u(i)], a[u(1)] * x[u(i - 1)]))))))))))));
    }
}
// REVISAR: función Meldr_require
pub fn Sound_filterByGammaToneFilter4_bis(me: &Sound, centre_frequency: f64, bandwidth: f64) -> R<Sound> {
    Ok(alg::Sound_filterByGammaToneFilter(me, centre_frequency, bandwidth, 4.0, 0.0)?)
}
// REVISAR: índice en f64
// REVISAR: índice en f64
// REVISAR: nombre MAX_T
pub fn Sound_Pitch_changeSpeaker(me: &Sound, him: &Pitch, formantMultiplier: f64, pitchMultiplier: f64, pitchRangeMultiplier: f64, durationMultiplier: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let samplingFrequency_old = 1.0 / me.dx;
        if !(me.xmin == him.xmin && me.xmax == him.xmax) { return throw("The Pitch and the Sound object should have the same domain."); }
        let mut sound = copia(me);
        Vector_subtractMean(&mut sound);
        if formantMultiplier != 1.0 {
            Sound_overrideSamplingFrequency(&mut sound, samplingFrequency_old * formantMultiplier);
        }
        let mut pitch = copia(him);
        Pitch_scaleDuration(&mut pitch, 1.0 / formantMultiplier);
        Pitch_scalePitch(&mut pitch, formantMultiplier);
        let pulses = Sound_Pitch_to_PointProcess_cc(&sound, &pitch)?;
        let mut pitchTier = Pitch_to_PitchTier(&pitch)?;
        let median = Pitch_getQuantile(&pitch, 0.0, 0.0, 0.5, kPitch_unit::HERTZ)?;
        if isdefined(median) && median != 0.0 {
            PitchTier_multiplyFrequencies(&mut pitchTier, sound.xmin, sound.xmax, pitchMultiplier / formantMultiplier);
            PitchTier_modifyExcursionRange(&mut pitchTier, sound.xmin, sound.xmax, pitchRangeMultiplier, median);
        } else if pitchMultiplier != 1.0 {
            Melder_warning("Pitch has not been changed because the sound was entirely voiceless.");
        }
        let mut duration = DurationTier_create(me.xmin, me.xmax)?;
        RealTier_addPoint(&mut duration, (me.xmin + me.xmax) / 2.0, formantMultiplier * durationMultiplier)?;
        let mut thee = Sound_Point_Pitch_Duration_to_Sound(&sound, &pulses, &pitchTier, &duration, 0.02000000001)?;
        if formantMultiplier != 1.0 {
            thee = Sound_resample(&thee, samplingFrequency_old, 10)?;
        }
        Ok(thee)
    })().context(|| "Sound not created from Pitch & Sound.".into())
}
pub fn Sound_changeSpeaker(me: &Sound, pitchMin: f64, pitchMax: f64, formantMultiplier: f64, pitchMultiplier: f64, pitchRangeMultiplier: f64, durationMultiplier: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let pitch = Sound_to_Pitch(me, 0.8 / pitchMin, pitchMin, pitchMax)?;
        let thee = Sound_Pitch_changeSpeaker(me, &pitch, formantMultiplier, pitchMultiplier, pitchRangeMultiplier, durationMultiplier)?;
        Ok(thee)
    })().context(|| format!("{}: speaker not changed.", messageName(me)))
}
pub fn Spectrogram_to_Intensity_silenceDetection(me: &Spectrogram) -> R<Intensity> {
    (|| -> R<Intensity> {
        let mut thee = Intensity_create(me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        let intensityBins = thee.z.row_mut(1 as usize);
        let fmin = 80.0;
        let fmax = 8000.0;
        let iFreqFrom = max(1, Melder_iroundDown(fmin / me.dy)?);
        let iFreqTo = min(Melder_iroundUp(fmax / me.dy)?, me.ny);
        for ifreq in iFreqFrom..=iFreqTo {
            for (a, b) in intensityBins.iter_mut().zip(me.z.row(ifreq as usize)) { *a += b }
        }
        for v_ in intensityBins.iter_mut() { *v_ /= 4.0e-10; }
        let halfWindow = 3.2 * 0.01;
        let mut him = Intensity_create(me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        for iframe in 1..=me.nx {
            let xmid = Sampled_indexToX(&thee, iframe);
            let intensity = Sampled_getMean(&thee, xmid - halfWindow, xmid + halfWindow, 1, 0, true)?;
            him.z[p(1, iframe)] = (if intensity < 1.0e-30 { -300.0 } else { 10.0 * log10(intensity) });
        }
        Ok(him)
    })().context(|| format!("{}: could not determine Intensity.", messageName(me)))
}
pub fn Sound_to_TextGrid_speechActivity_ltsf(me: &Sound, mut timeStep: f64, longTermWindow: f64, shorttimeWindow: f64, fmin: f64, mut fmax: f64, ltsfThreshold: f64, nonspeechThreshold_dB: f64, minNonspeechDuration: f64, minSpeechDuration: f64, nonspeechLabel: &str, speechLabel: &str) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        if timeStep <= 0.0 {
            timeStep = 0.01;
        }
        if !(fmin < fmax) { return throw("The minimum frequency of the range should be smaller than the maximum frequency."); }
        let nyquistFrequency = 0.5 / me.dx;
        Melder_clipRight(&mut fmax, nyquistFrequency);
        let effectiveAnalysisWidth = max(0.02, 2.0 * timeStep);
        let minimumFreqStep = 20.0;
        let maximumTimeOversampling = 8.0;
        let maximumFreqOversampling = 8.0;
        let mut spectrogram = Sound_to_Spectrogram_e(me, effectiveAnalysisWidth, fmax, timeStep, minimumFreqStep, kSound_to_Spectrogram_windowShape::HANNING, maximumTimeOversampling, maximumFreqOversampling)?;
        let ltsfMatrix = alg::Spectrogram_getLongtermSpectralFlatness(&mut spectrogram, longTermWindow, shorttimeWindow, fmin, fmax)?;
        let mut thee = TextGrid_create(me.xmin, me.xmax, "VAD", "")?;
        let vadTier = tramos(&mut thee, 1);
        TextInterval_setText(&mut vadTier.intervals.at[u(1)], speechLabel)?;
        if minNonspeechDuration > me.xmax - me.xmin {
            return Ok(thee);
        }
        let ltsf = ltsfMatrix.z.row(1 as usize);
        let mut label: &str = "";
        let mut iinterval = 1;
        let mut activityInterval = (ltsf[u(1)] < ltsfThreshold);
        for index in 2..=ltsf.len() as i64 {
            let mut addBoundary = false;
            if ltsf[u(index)] < ltsfThreshold {
                if !activityInterval {
                    addBoundary = true;
                    activityInterval = true;
                    label = nonspeechLabel;
                }
            } else {
                if activityInterval {
                    addBoundary = true;
                    activityInterval = false;
                    label = speechLabel;
                }
            }
            if addBoundary {
                let time = Sampled_indexToX(&ltsfMatrix, index);
                IntervalTier_addBoundaryUnsorted(vadTier, iinterval, time, label)?;
                iinterval += 1;
            }
        }
        label = if activityInterval { speechLabel } else { nonspeechLabel };
        TextInterval_setText(&mut vadTier.intervals.at[u(iinterval)], label)?;
        vadTier.intervals.at.sort_by(|a, b| a.xmin.total_cmp(&b.xmin));
        if minSpeechDuration > 0.0 {
            IntervalTier_cutIntervals_minimumDuration(vadTier, speechLabel, minSpeechDuration);
            IntervalTier_combineIntervalsOnLabelMatch(vadTier, nonspeechLabel);
        }
        if minNonspeechDuration > 0.0 {
            IntervalTier_cutIntervals_minimumDuration(vadTier, nonspeechLabel, minNonspeechDuration);
            IntervalTier_combineIntervalsOnLabelMatch(vadTier, speechLabel);
        }
        if nonspeechThreshold_dB > -50.0 {
            let intensity = Spectrogram_to_Intensity_silenceDetection(&spectrogram)?;
            let silences = Intensity_to_TextGrid_detectSilences(&intensity, nonspeechThreshold_dB, minNonspeechDuration, minSpeechDuration, nonspeechLabel, speechLabel)?;
            let mut unionTextGrid = TextGrid_create(me.xmin, me.xmax, "union", "")?;
            let mut unionIndex = 1;
            let timeMargin = max(0.02, min(0.02, min(minNonspeechDuration, minSpeechDuration)));
            let silenceTier = tramo(&silences, 1);
            let unionTier = tramos(&mut unionTextGrid, 1);
            let silenceNumberOfIntervals = silenceTier.intervals.at.len() as i64;
            let vadNumberOfIntervals = vadTier.intervals.at.len() as i64;
            for silenceIndex in 1..=silenceNumberOfIntervals {
                let silenceTextInterval = &silenceTier.intervals.at[u(silenceIndex)];
                let silenceStartTime = silenceTextInterval.xmin;
                let silenceLabel = s(&silenceTextInterval.text);
                let silenceEndTime = silenceTextInterval.xmax;
                if Melder_stringMatchesCriterion(silenceLabel, kMelder_string::EQUAL_TO, nonspeechLabel, false)? {
                    IntervalTier_addBoundaryUnsorted(unionTier, unionIndex, silenceEndTime, nonspeechLabel)?;
                    unionIndex += 1;
                } else {
                    let mut vadIndex = IntervalTier_timeToIndex(vadTier, silenceStartTime);
                    let mut unionContinues = true;
                    while unionContinues && vadIndex <= vadNumberOfIntervals {
                        let vadTextInterval = &vadTier.intervals.at[u(vadIndex)];
                        let vadLabel = s(&vadTextInterval.text);
                        let vadEndTime = vadTextInterval.xmax;
                        if vadEndTime > silenceEndTime - timeMargin {
                            IntervalTier_addBoundaryUnsorted(unionTier, unionIndex, silenceEndTime, vadLabel)?;
                            unionIndex += 1;
                            unionContinues = false;
                        } else {
                            IntervalTier_addBoundaryUnsorted(unionTier, unionIndex, vadEndTime, vadLabel)?;
                            unionIndex += 1;
                        }
                        vadIndex += 1;
                    }
                }
            }
            unionTier.intervals.at.sort_by(|a, b| a.xmin.total_cmp(&b.xmin));
            IntervalTier_combineIntervalsOnLabelMatch(unionTier, nonspeechLabel);
            TextGrid_addTier_copy(&mut unionTextGrid, silenceTier)?;
            TextGrid_addTier_copy(&mut unionTextGrid, vadTier)?;
            return Ok(unionTextGrid);
        }
        Ok(thee)
    })().context(|| format!("{}: could not detect speech activity.", messageName(me)))
}
pub fn Sound_getStartAndEndTimesOfSounding(me: &Sound, minPitch: f64, timeStep: f64, silenceThreshold: f64, minSilenceDuration: f64, minSoundingDuration: f64, mut out_t1: Option<&mut f64>, mut out_t2: Option<&mut f64>) -> R<()> {
    (|| -> R<()> {
        let silentLabel = "-";
        let soundingLabel = "+";
        let dbs = Sound_to_TextGrid_detectSilences(me, minPitch, timeStep, silenceThreshold, minSilenceDuration, minSoundingDuration, silentLabel, soundingLabel)?;
        let tier = tramo(&dbs, 1);
        let mut interval = &tier.intervals.at[u(1)];
        if let Some(out_t1) = out_t1.as_deref_mut() {
            *out_t1 = me.xmin;
            if s(&interval.text) == silentLabel {
                *out_t1 = interval.xmax;
            }
        }
        if let Some(out_t2) = out_t2.as_deref_mut() {
            *out_t2 = me.xmax;
            interval = &tier.intervals.at[u(tier.intervals.at.len() as i64)];
            if s(&interval.text) == silentLabel {
                *out_t2 = interval.xmin;
            }
        }
        Ok(())
    })().context(|| "Sounding times not found.".into())
}
pub fn Sound_trimSilences(me: &Sound, trimDuration: f64, onlyAtStartAndEnd: bool, minPitch: f64, timeStep: f64, silenceThreshold: f64, minSilenceDuration: f64, minSoundingDuration: f64, mut out_tg: Option<&mut TextGrid>, trimLabel: &str) -> R<Sound> {
    (|| -> R<Sound> {
        if !(me.ny == 1) { return throw("The sound should be a mono sound."); }
        if !(car(trimLabel, 0) != '\0') { return throw("The trim label should not be empty."); }
        let silentLabel = "silent";
        let soundingLabel = "sounding";
        let mut tg = Sound_to_TextGrid_detectSilences(me, minPitch, timeStep, silenceThreshold, minSilenceDuration, minSoundingDuration, silentLabel, soundingLabel)?;
        let mut itg = copia(tramo(&tg, 1));
        let tier = tramo(&tg, 1);
        for iint in 1..=tier.intervals.at.len() as i64 {
            let ti = &tier.intervals.at[u(iint)];
            let duration = ti.xmax - ti.xmin;
            if duration > trimDuration && s(&ti.text) == silentLabel {
                let mut label = trimLabel;
                if tier.intervals.at.len() as i64 == 1 {
                    label = "";
                } else if iint == 1 {
                    let mut trim_t = ti.xmax - trimDuration;
                    IntervalTier_moveRightBoundary(&mut itg, iint, trim_t)?;
                } else if iint == tier.intervals.at.len() as i64 {
                    let mut trim_t = ti.xmin + trimDuration;
                    IntervalTier_moveLeftBoundary(&mut itg, iint, trim_t)?;
                } else {
                    if onlyAtStartAndEnd {
                        label = silentLabel;
                    } else {
                        let mut trim_t = fma(0.5, trimDuration, ti.xmin);
                        IntervalTier_moveLeftBoundary(&mut itg, iint, trim_t)?;
                        trim_t = fma(-0.5, trimDuration, ti.xmax);
                        IntervalTier_moveRightBoundary(&mut itg, iint, trim_t)?;
                    }
                }
                TextInterval_setText(&mut itg.intervals.at[u(iint)], label)?;
            } else {
                TextInterval_setText(&mut itg.intervals.at[u(iint)], "")?;
            }
        }
        let thee = Sound_IntervalTier_cutPartsMatchingLabel(me, &itg, trimLabel)?;
        if let Some(out_tg) = out_tg.as_deref_mut() {
            TextGrid_addTier_copy(&mut tg, &itg)?;
            *out_tg = tg;
        }
        Ok(thee)
    })().context(|| format!("{}: silences not trimmed.", messageName(me)))
}
pub fn Sound_trimSilencesAtStartAndEnd(me: &Sound, trimDuration: f64, minPitch: f64, timeStep: f64, silenceThreshold: f64, minSilenceDuration: f64, minSoundingDuration: f64, mut startTimeOfSounding: Option<&mut f64>, mut endTimeOfSounding: Option<&mut f64>) -> R<Sound> {
    (|| -> R<Sound> {
        let mut tg: TextGrid = Default::default();
        let thee = Sound_trimSilences(me, trimDuration, true, minPitch, timeStep, silenceThreshold, minSilenceDuration, minSoundingDuration, Some(&mut tg), "trimmed")?;
        let trim = tramo(&tg, 2);
        let ti1 = &trim.intervals.at[u(1)];
        if let Some(startTimeOfSounding) = startTimeOfSounding.as_deref_mut() {
            *startTimeOfSounding = me.xmin;
            if s(&ti1.text) == "trimmed" {
                *startTimeOfSounding = ti1.xmax;
            }
        }
        let ti2 = &trim.intervals.at[u(trim.intervals.at.len() as i64)];
        if let Some(endTimeOfSounding) = endTimeOfSounding.as_deref_mut() {
            *endTimeOfSounding = me.xmax;
            if s(&ti2.text) == "trimmed" {
                *endTimeOfSounding = ti2.xmin;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: silences at start and end not trimmed.", messageName(me)))
}
pub fn PitchTier_modifyRange_old(me: &mut PitchTier, tmin: f64, tmax: f64, factor: f64, fmid: f64) -> R<()> {
    for i in 1..=me.points.at.len() as i64 {
        let point = &mut me.points.at[u(i)];
        let f = point.value;
        if point.number < tmin || point.number > tmax {
            continue;
        }
        point.value = fma((f - fmid), factor, fmid);
        if point.value < 0.0 {
            return throw("Change gender: your pitch manipulation would lead to negative pitch values.");
        }
    }
    Ok(())
}
pub fn Pitch_scaleTime_old(me: &Pitch, scaleFactor: f64) -> R<Pitch> {
    (|| -> R<Pitch> {
        let mut dx = me.dx;
        let mut x1 = me.x1;
        let mut xmax = me.xmax;
        if scaleFactor != 1.0 {
            dx = me.dx * scaleFactor;
            x1 = fma(0.5, dx, me.xmin);
            xmax = fma(me.nx as f64, dx, me.xmin);
        }
        let mut thee = Pitch_create(me.xmin, xmax, me.nx, dx, x1, me.ceiling, 2)?;
        for i in 1..=me.nx {
            let mut f = me.frames[u(i)].candidates[u(1)].frequency;
            thee.frames[u(i)].candidates[u(1)].strength = me.frames[u(i)].candidates[u(1)].strength;
            f /= scaleFactor;
            if f < me.ceiling {
                thee.frames[u(i)].candidates[u(1)].frequency = f;
            }
        }
        Ok(thee)
    })().context(|| "Pitch not scaled.".into())
}
pub fn Sound_Pitch_changeGender_old(me: &Sound, him: &Pitch, formantRatio: f64, mut new_pitch: f64, pitchRangeFactor: f64, durationFactor: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let samplingFrequency_old = 1.0 / me.dx;
        if !(me.ny == 1) { return throw("Change Gender works only on mono sounds."); }
        if !(me.xmin == him.xmin && me.xmax == him.xmax) { return throw("The Pitch and the Sound object should have the same domain."); }
        if !(new_pitch >= 0.0) { return throw("The new pitch median should not be negative."); }
        let mut sound = copia(me);
        Vector_subtractMean(&mut sound);
        if formantRatio != 1.0 {
            Sound_overrideSamplingFrequency(&mut sound, samplingFrequency_old * formantRatio);
        }
        let pitch = Pitch_scaleTime_old(him, 1.0 / formantRatio)?;
        let pulses = Sound_Pitch_to_PointProcess_cc(&sound, &pitch)?;
        let mut pitchTier = Pitch_to_PitchTier(&pitch)?;
        let median = Pitch_getQuantile(&pitch, 0.0, 0.0, 0.5, kPitch_unit::HERTZ)?;
        if isdefined(median) && median != 0.0 {
            if new_pitch == 0.0 {
                new_pitch = median / formantRatio;
            }
            let factor = new_pitch / median;
            PitchTier_multiplyFrequencies(&mut pitchTier, sound.xmin, sound.xmax, factor);
            PitchTier_modifyRange_old(&mut pitchTier, sound.xmin, sound.xmax, pitchRangeFactor, new_pitch)?;
        } else {
            Melder_warning("There were no voiced segments found.");
        }
        let mut duration = DurationTier_create(me.xmin, me.xmax)?;
        RealTier_addPoint(&mut duration, (me.xmin + me.xmax) / 2.0, formantRatio * durationFactor)?;
        let mut thee = Sound_Point_Pitch_Duration_to_Sound(&sound, &pulses, &pitchTier, &duration, 1.25 / Pitch_getMinimum(&pitch, 0.0, 0.0, kPitch_unit::HERTZ, false)?)?;
        if formantRatio != 1.0 {
            thee = Sound_resample(&thee, samplingFrequency_old, 10)?;
        }
        Ok(thee)
    })().context(|| "Sound not created from Pitch & Sound.".into())
}
pub fn Sound_changeGender_old(me: &Sound, fmin: f64, fmax: f64, formantRatio: f64, new_pitch: f64, pitchRangeFactor: f64, durationFactor: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let pitch = Sound_to_Pitch(me, 0.8 / fmin, fmin, fmax)?;
        let thee = Sound_Pitch_changeGender_old(me, &pitch, formantRatio, new_pitch, pitchRangeFactor, durationFactor)?;
        Ok(thee)
    })().context(|| "Sound not created for gender change.".into())
}
pub fn Sound_reduceNoiseBySpectralSubtraction_mono(me: &Sound, noise: &Sound, windowLength: f64, noiseReduction_dB: f64) -> R<Sound> {
    (|| -> R<Sound> {
        if !(me.dx == noise.dx) { return throw("The sound and the noise should have the same sampling frequency."); }
        if !(me.ny == 1 && noise.ny == 1) { return throw("The number of channels in the noise and the sound should equal 1."); }
        let samplingFrequency = 1.0 / me.dx;
        let nyquistFrequency = 0.5 / me.dx;
        let mut denoised = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        let mut analysisWindow = Sound_createSimple(1, windowLength, samplingFrequency)?;
        let windowSamples = analysisWindow.nx;
        // La división entera por cuatro que define el paso no puede dar cero.
        if windowSamples < 4 { return throw("The analysis window should contain at least four samples."); }
        let wantedNumberOfFrequencyBins = windowSamples / 2 + 1;
        let mut noise_copy = copia(noise);
        Sound_multiplyByWindow(&mut noise_copy, kSound_windowShape::HANNING);
        let bandwidth = nyquistFrequency * (wantedNumberOfFrequencyBins as f64 - 0.5) / (wantedNumberOfFrequencyBins * (wantedNumberOfFrequencyBins - 1)) as f64;
        let noiseLtas = Sound_to_Ltas(&noise_copy, bandwidth)?;
        let mut noiseAmplitudes = vec![0.0; (noiseLtas.nx) as usize];
        for iband in 1..=noiseLtas.nx {
            let powerDensity = 4e-10 * pow(10.0, noiseLtas.z[p(1, iband)] / 10.0);
            noiseAmplitudes[u(iband)] = sqrt(0.5 * powerDensity);
        }
        let _progreso = praat_melder::progreso::Progreso::nuevo("Remove noise")?;
        let noiseAmplitudeSubtractionScaleFactor = 1.0 - pow(10.0, noiseReduction_dB / 20.0);
        let stepSizeSamples = windowSamples / 4;
        let numberOfSteps = me.nx / stepSizeSamples;
        for istep in 1..=numberOfSteps {
            let istart = (istep - 1) * stepSizeSamples + 1;
            if istart >= me.nx {
                break;
            }
            let nsamples = min(me.nx - istart + 1, windowSamples);
            asigna(part_mut(analysisWindow.z.row_mut(1 as usize), 1, nsamples), part(&me.z.row(1 as usize), istart, istart + nsamples - 1));
            if nsamples < windowSamples {
                llena(part_mut(analysisWindow.z.row_mut(1 as usize), nsamples + 1, windowSamples), 0.0);
            }
            let mut analysisSpectrum = Sound_to_Spectrum(&analysisWindow, false)?;
            let nc = analysisSpectrum.nx;
            let (re, im) = analysisSpectrum.z.cells.split_at_mut(nc as usize);
            for ifreq in 1..=nc {
                let amp = hypot(re[u(ifreq)], im[u(ifreq)]);
                let factor = max(1.0 - noiseAmplitudeSubtractionScaleFactor * noiseAmplitudes[u(ifreq)] / amp, 1e-6);
                re[u(ifreq)] *= factor;
                im[u(ifreq)] *= factor;
            }
            let mut suppressed = Spectrum_to_Sound(&analysisSpectrum)?;
            Sound_multiplyByWindow(&mut suppressed, kSound_windowShape::HANNING);
            for (a, b) in part_mut(denoised.z.row_mut(1), istart, istart + nsamples - 1).iter_mut().zip(part(suppressed.z.row(1), 1, nsamples)) { *a += 0.5 * b }
            if istep % 10 == 1 {
                praat_melder::progreso::avisa(istep as f64 / numberOfSteps as f64,
                    &format!("Remove noise: frame {istep} out of {numberOfSteps}."))?;
            }
        }
        Ok(denoised)
    })().context(|| format!("{}: noise not subtracted.", messageName(me)))
}
pub fn Sound_findNoise(me: &Sound, minimumNoiseDuration: f64, noiseStart: &mut f64, noiseEnd: &mut f64) -> R<()> {
    (|| -> R<()> {
        *noiseStart = undefined;
        *noiseEnd = undefined;
        let intensity = Sound_to_Intensity(me, 20.0, 0.005, true)?;
        let mut tmin = Vector_getXOfMinimum(&intensity, intensity.xmin, intensity.xmax, kVector_peakInterpolation::PARABOLIC) - minimumNoiseDuration / 2.0;
        let mut tmax = tmin + minimumNoiseDuration;
        if tmin < me.xmin {
            tmin = me.xmin;
            tmax = tmin + minimumNoiseDuration;
        }
        if tmax > me.xmax {
            tmax = me.xmax;
            tmin = tmax - minimumNoiseDuration;
        }
        if !(tmin >= me.xmin) { return throw("Sound too short, or window length too long."); }
        *noiseStart = tmin;
        *noiseEnd = tmax;
        Ok(())
    })().context(|| format!("{}: noise not found.", messageName(me)))
}
pub fn Sound_removeNoise(me: &Sound, noiseStart: f64, noiseEnd: f64, windowLength: f64, minBandFilterFrequency: f64, maxBandFilterFrequency: f64, smoothing: f64, method: kSoundNoiseReductionMethod) -> R<Sound> {
    Ok(Sound_reduceNoise(me, noiseStart, noiseEnd, windowLength, minBandFilterFrequency, maxBandFilterFrequency, smoothing, 0.0, method)?)
}
// REVISAR: función Melder_crash
pub fn Sound_reduceNoise(me: &Sound, mut noiseStart: f64, mut noiseEnd: f64, windowLength: f64, minBandFilterFrequency: f64, maxBandFilterFrequency: f64, smoothing: f64, noiseReduction_dB: f64, method: kSoundNoiseReductionMethod) -> R<Sound> {
    (|| -> R<Sound> {
        let filtered = Sound_filter_passHannBand(me, minBandFilterFrequency, maxBandFilterFrequency, smoothing)?;
        let mut denoised = Sound_create(me.ny, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        let findNoise = (noiseEnd <= noiseStart);
        let minimumNoiseDuration = 2.0 * windowLength;
        for ichannel in 1..=me.ny {
            let mut denoisedi: Sound = Default::default();
            let channeli = Sound_extractChannel(&filtered, ichannel)?;
            if findNoise {
                Sound_findNoise(&channeli, minimumNoiseDuration, &mut noiseStart, &mut noiseEnd)?;
            }
            let noise = Sound_extractPart(&channeli, noiseStart, noiseEnd, kSound_windowShape::RECTANGULAR, 1.0, false)?;
            if method == kSoundNoiseReductionMethod::SPECTRAL_SUBTRACTION {
                denoisedi = Sound_reduceNoiseBySpectralSubtraction_mono(&filtered, &noise, windowLength, noiseReduction_dB)?;
            } else {
                Melder_crash("Unknown method in Sound_reduceNoise.");
            }
            asigna(denoised.z.row_mut(ichannel as usize), denoisedi.z.row(1 as usize));
        }
        Ok(denoised)
    })().context(|| format!("{}: not denoised.", messageName(me)))
}

// Los archivos crudos y de Dialogic ADPCM. Cada ayudante de la fuente lee o escribe solo el primer canal.

/// bingetiNN y bingetuNN: `k` bytes como número sin signo.
fn toma(b: &[u8], littleEndian: bool) -> u32 {
    let mut q = [0u8; 4];
    for (j, x) in b.iter().enumerate() { q[if littleEndian { j } else { b.len() - 1 - j }] = *x }
    u32::from_le_bytes(q)
}
fn pon(f: &mut Vec<u8>, x: u32, bytes: usize, littleEndian: bool) {
    if littleEndian { f.extend(&x.to_le_bytes()[..bytes]) } else { f.extend(&x.to_be_bytes()[4 - bytes..]) }
}
fn recorta(mut sample: f64, min: f64, max: f64, nClip: &mut i64) -> f64 {
    if sample > max { sample = max; *nClip += 1 } else if sample < min { sample = min; *nClip += 1 }
    sample
}
fn escribe(me: &Sound, nClip: &mut i64, f: &mut Vec<u8>, bytes: usize, littleEndian: bool, min: f64, max: f64, sin_signo: bool, valor: impl Fn(f64) -> f64) {
    *nClip = 0;
    for i in 1..=me.nx as usize {
        let sample = recorta(valor(me.z[(1, i)]), min, max, nClip);
        pon(f, if sin_signo { sample as u32 } else { sample as i32 as u32 }, bytes, littleEndian);
    }
}
fn lee(me: &mut Sound, d: &[u8], bytes: usize, littleEndian: bool, valor: impl Fn(u32) -> f64) {
    for (i, b) in d.chunks_exact(bytes).take(me.nx as usize).enumerate() { me.z[(1, i + 1)] = valor(toma(b, littleEndian)) }
}
fn i1write(me: &Sound, f: &mut Vec<u8>, nClip: &mut i64) { escribe(me, nClip, f, 1, true, -128.0, 127.0, false, |z| (z * 128.0).round()) }
fn i1read(me: &mut Sound, d: &[u8]) { lee(me, d, 1, true, |x| x as u8 as i8 as f64 / 128.0) }
fn u1write(me: &Sound, f: &mut Vec<u8>, nClip: &mut i64) { escribe(me, nClip, f, 1, true, 0.0, 255.0, true, |z| ((z + 1.0) * 255.0 / 2.0).round()) }
fn u1read(me: &mut Sound, d: &[u8]) { lee(me, d, 1, true, |x| x as f64 / 128.0 - 1.0) }
fn i2write(me: &Sound, f: &mut Vec<u8>, littleEndian: bool, nClip: &mut i64) { escribe(me, nClip, f, 2, littleEndian, -32768.0, 32767.0, false, |z| (z * 32768.0).round()) }
fn i2read(me: &mut Sound, d: &[u8], littleEndian: bool) { lee(me, d, 2, littleEndian, |x| x as u16 as i16 as f64 / 32768.0) }
fn u2write(me: &Sound, f: &mut Vec<u8>, littleEndian: bool, nClip: &mut i64) { escribe(me, nClip, f, 2, littleEndian, 0.0, 65535.0, true, |z| ((z + 1.0) * 65535.0 / 2.0).round()) }
fn u2read(me: &mut Sound, d: &[u8], littleEndian: bool) { lee(me, d, 2, littleEndian, |x| x as f64 / 32768.0 - 1.0) }
fn i4write(me: &Sound, f: &mut Vec<u8>, littleEndian: bool, nClip: &mut i64) { escribe(me, nClip, f, 4, littleEndian, -2147483648.0, 2147483647.0, false, |z| (z * 2147483648.0).round()) }
fn i4read(me: &mut Sound, d: &[u8], littleEndian: bool) { lee(me, d, 4, littleEndian, |x| x as i32 as f64 / 2147483648.0) }
fn u4write(me: &Sound, f: &mut Vec<u8>, littleEndian: bool, nClip: &mut i64) { escribe(me, nClip, f, 4, littleEndian, 0.0, 4294967295.0, true, |z| (z * 4294967295.0 + 0.5).floor()) }
/// Lee el entero con signo, como en la fuente.
fn u4read(me: &mut Sound, d: &[u8], littleEndian: bool) { lee(me, d, 4, littleEndian, |x| x as i32 as f64 / 2147483648.0 - 1.0) }
fn r4write(me: &Sound, f: &mut Vec<u8>) { for i in 1..=me.nx as usize { f.extend((me.z[(1, i)] as f32).to_be_bytes()) } }
fn r4read(me: &mut Sound, d: &[u8]) { lee(me, d, 4, false, |x| f32::from_bits(x) as f64) }

/// El formato TIMIT antiguo. `nombre` es el del archivo, para el mensaje.
pub fn Sound_readFromCmuAudioFile(d: &[u8], nombre: &str) -> R<Sound> {
    (|| {
        let mut p = 0;
        let mut n = |k: usize| -> R<i64> {
            let Some(b) = d.get(p..p + k) else { return throw(if k == 2 { "Reached end of file while trying to read a signed 16-bit integer.\nSigned integer not read from 2 bytes in binary file." } else { "Reached end of file while trying to read a signed 32-bit integer.\nSigned integer not read from 4 bytes in binary file." }) };
            p += k;
            Ok(if k == 2 { toma(b, true) as u16 as i16 as i64 } else { toma(b, true) as i32 as i64 })
        };
        if n(2)? != 6 { return throw("Incorrect header size.") }
        n(2)?;
        if n(2)? != 1 { return throw("Incorrect number of channels.") }
        if n(2)? <= 0 { return throw("Incorrect sampling frequency.") }
        let nSamples = n(4)?;
        if nSamples <= 0 { return throw("Incorrect number of samples.") }
        let mut me = Sound_createSimple(1, nSamples as f64 / 16000.0, 16000.0)?;
        if ((d.len() - p) / 2) < nSamples as usize { return throw("Reached end of file while trying to read a signed 16-bit integer.\nSigned integer not read from 2 bytes in binary file.") }
        i2read(&mut me, &d[p..], true);
        Ok(me)
    })().context(|| format!("Sound not read from CMU audio file “{nombre}”."))
}
/// `format`: "integer" o "float". Con 4 bytes las ramas de enteros van delante y «float» nunca se usa: queda como en la fuente.
pub fn Sound_readFromRawFile(d: &[u8], nombre: &str, format: Option<&str>, mut nBitsCoding: i64, littleEndian: bool, unSigned: bool, mut skipNBytes: i64, samplingFrequency: f64) -> R<Sound> {
    (|| {
        let format = format.unwrap_or("integer");
        if nBitsCoding <= 0 { nBitsCoding = 16 }
        let mut nBytesPerSample = (nBitsCoding + 7) / 8;
        if format == "float" { nBytesPerSample = 4 }
        if nBytesPerSample == 3 { return throw("Number of bytes per sample should be 1, 2 or 4.") }
        if skipNBytes <= 0 { skipNBytes = 0 }
        let nSamples = (d.len() as i64 - skipNBytes) / nBytesPerSample;
        if nSamples <= 0 { return throw("No samples left to read.") }
        let mut me = Sound_createSimple(1, nSamples as f64 / samplingFrequency, samplingFrequency)?;
        let d = d.get(skipNBytes as usize..).unwrap_or(&[]);
        match (nBytesPerSample, unSigned) {
            (1, true) => u1read(&mut me, d),
            (1, false) => i1read(&mut me, d),
            (2, true) => u2read(&mut me, d, littleEndian),
            (2, false) => i2read(&mut me, d, littleEndian),
            (4, true) => u4read(&mut me, d, littleEndian),
            (4, false) => i4read(&mut me, d, littleEndian),
            _ => if nBytesPerSample == 4 && format == "float" { r4read(&mut me, d) },
        }
        Ok(me)
    })().context(|| format!("Sound not read from raw audio file “{nombre}”."))
}
/// Devuelve los bytes del archivo. En la fuente no la llama nadie.
pub fn Sound_writeToRawFile(me: &Sound, format: Option<&str>, littleEndian: bool, mut nBitsCoding: i64, unSigned: bool) -> R<Vec<u8>> {
    (|| {
        let mut nClip = 0;
        let mut f = Vec::new();
        let format = format.unwrap_or("integer");
        if nBitsCoding <= 0 { nBitsCoding = 16 }
        let mut nBytesPerSample = (nBitsCoding + 7) / 8;
        if format == "float" { nBytesPerSample = 4 }
        if nBytesPerSample == 3 { return throw("number of bytes per sample should be 1, 2 or 4.") }
        match (nBytesPerSample, unSigned) {
            (1, true) => u1write(me, &mut f, &mut nClip),
            (1, false) => i1write(me, &mut f, &mut nClip),
            (2, true) => u2write(me, &mut f, littleEndian, &mut nClip),
            (2, false) => i2write(me, &mut f, littleEndian, &mut nClip),
            (4, true) => u4write(me, &mut f, littleEndian, &mut nClip),
            (4, false) => i4write(me, &mut f, littleEndian, &mut nClip),
            _ => if nBytesPerSample == 4 && format == "float" { r4write(me, &mut f) },
        }
        if nClip > 0 { Melder_warning(&format!("{nClip} from {} samples have been clipped.\nAdvice: you could scale the amplitudes or save as a binary file.", me.nx)) }
        Ok(f)
    })().context(|| format!("{}: saving as raw file not performed.", messageName(me)))
}

struct dialogic_adpcm { code: i8, last: i16, index: i16, step_size: [i16; 49], adjust: [i16; 8] }
fn dialogic_adpcm_init() -> dialogic_adpcm {
    dialogic_adpcm { code: 0, last: 0, index: 0,
        step_size: [16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552],
        adjust: [-1, -1, -1, -1, 2, 4, 6, 8] }
}
/// Bob Edgar, «PC Telephony», 272-276: d(n) = ss(n)*B2 + ss(n)/2*B1 + ss(n)/4*B0 + ss(n)/8, con B3 de signo.
fn dialogic_adpcm_decode(adpcm: &mut dialogic_adpcm) -> f32 {
    const scale: f32 = (32767.0 / 32768.0 / 2048.0) as f32;
    let ss = adpcm.step_size[adpcm.index as usize];
    let mut e = ss / 8;
    if adpcm.code & 0x01 != 0 { e += ss / 4 }
    if adpcm.code & 0x02 != 0 { e += ss / 2 }
    if adpcm.code & 0x04 != 0 { e += ss }
    let diff = if adpcm.code & 0x08 != 0 { -e } else { e };
    let s = (adpcm.last + diff).clamp(-2048, 2048);
    adpcm.last = s;
    adpcm.index = (adpcm.index + adpcm.adjust[(adpcm.code & 0x07) as usize]).clamp(0, 48);
    scale * s as f32
}
/// Dos muestras por byte, la alta primero. En la fuente no la llama nadie.
pub fn Sound_readFromDialogicADPCMFile(d: &[u8], nombre: &str, sampleRate: f64) -> R<Sound> {
    (|| {
        if d.is_empty() { return throw("File should not be empty.") }
        let numberOfSamples = 2 * d.len();
        let mut me = Sound_createSimple(1, numberOfSamples as f64 / sampleRate, sampleRate)?;
        let mut adpcm = dialogic_adpcm_init();
        let mut n = 1;
        for sc in d {
            for code in [sc >> 4, sc & 0x0f] {
                adpcm.code = code as i8;
                me.z[(1, n)] = dialogic_adpcm_decode(&mut adpcm) as f64;
                n += 1;
            }
        }
        Ok(me)
    })().context(|| format!("Sound not read from Dialogic ADPCM file “{nombre}”."))
}

#[cfg(test)]
mod pruebas_crudos {
    use super::*;
    fn sonido(x: &[f64]) -> Sound {
        let mut s = Sound_createSimple(1, x.len() as f64 / 8000.0, 8000.0).unwrap();
        for (i, v) in x.iter().enumerate() { s.z[(1, i + 1)] = *v }
        s
    }
    #[test]
    fn dialogic_adpcm_a_mano() {
        // 0x77: 16/8+16/4+16/2+16 = 30; luego ss=34: 30+4+8+17+34 = 93.
        let s = Sound_readFromDialogicADPCMFile(&[0x77], "x", 8000.0).unwrap();
        let escala = (32767.0f64 / 32768.0 / 2048.0) as f32;
        assert_eq!((s.nx, s.z[(1, 1)], s.z[(1, 2)]), (2, (escala * 30.0) as f64, (escala * 93.0) as f64));
        assert!(Sound_readFromDialogicADPCMFile(&[], "x", 8000.0).is_err());
    }
    #[test]
    fn escribe_crudo_y_se_vuelve_a_leer() {
        let s = sonido(&[0.5, -1.0, 0.25]);
        assert_eq!(Sound_writeToRawFile(&s, None, true, 0, false).unwrap(), [0x00, 0x40, 0x00, 0x80, 0x00, 0x20]);
        assert_eq!(Sound_writeToRawFile(&s, None, false, 16, false).unwrap(), [0x40, 0x00, 0x80, 0x00, 0x20, 0x00]);
        assert_eq!(Sound_writeToRawFile(&s, Some("float"), false, 32, false).unwrap().len(), 12);
        assert!(Sound_writeToRawFile(&s, None, true, 24, false).is_err());
        let b = Sound_writeToRawFile(&s, None, true, 8, false).unwrap();
        let t = Sound_readFromRawFile(&b, "x", None, 8, true, false, 0, 8000.0).unwrap();
        assert_eq!((t.nx, t.z[(1, 1)], t.z[(1, 2)], t.z[(1, 3)]), (3, 0.5, -1.0, 0.25));
    }
}
