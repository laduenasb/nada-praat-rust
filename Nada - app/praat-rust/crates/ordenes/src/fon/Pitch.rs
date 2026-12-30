// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Pitch.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Pitch_v_isUnitLogarithmic(me: &Pitch, level: i64, unit: i64) -> bool {
    level == Pitch_LEVEL_FREQUENCY && unit == kPitch_unit::HERTZ_LOGARITHMIC.0 as i64
}
pub fn Pitch_isVoiced_i(me: &Pitch, iframe: i64) -> bool {
    isdefined(Sampled_getValueAtSample(me, iframe, Pitch_LEVEL_FREQUENCY, kPitch_unit::HERTZ.0 as i64))
}
pub fn Pitch_isVoiced_t(me: &Pitch, time: f64) -> R<bool> {
    Ok(isdefined(Sampled_getValueAtX(me, time, Pitch_LEVEL_FREQUENCY, kPitch_unit::HERTZ.0 as i64, false)?))
}
pub fn Pitch_getValueAtTime(me: &Pitch, time: f64, unit: kPitch_unit, interpolate: bool) -> R<f64> {
    Ok(Sampled_getValueAtX(me, time, Pitch_LEVEL_FREQUENCY, unit.0 as i64, interpolate)?)
}
pub fn Pitch_getStrengthAtTime(me: &Pitch, time: f64, unit: kPitch_unit, interpolate: bool) -> R<f64> {
    Ok(Sampled_getValueAtX(me, time, Pitch_LEVEL_STRENGTH, unit.0 as i64, interpolate)?)
}
pub fn Pitch_countVoicedFrames(me: &Pitch) -> i64 {
    Sampled_countDefinedSamples(me, 0.0, 0.0, Pitch_LEVEL_FREQUENCY, kPitch_unit::HERTZ.0 as i64)
}
pub fn Pitch_getMean(me: &Pitch, tmin: f64, tmax: f64, unit: kPitch_unit) -> R<f64> {
    Ok(Sampled_getMean(me, tmin, tmax, Pitch_LEVEL_FREQUENCY, unit.0 as i64, true)?)
}
pub fn Pitch_getMeanStrength(me: &Pitch, tmin: f64, tmax: f64, strengthUnit: i64) -> R<f64> {
    Ok(Sampled_getMean(me, tmin, tmax, Pitch_LEVEL_STRENGTH, strengthUnit, true)?)
}
// REVISAR: función doesUnitAllowNegativeValues
pub fn Pitch_getQuantile(me: &Pitch, tmin: f64, tmax: f64, quantile: f64, unit: kPitch_unit) -> R<f64> {
    let mut value = Sampled_getQuantile(me, tmin, tmax, quantile, Pitch_LEVEL_FREQUENCY, unit.0 as i64)?;
    if value <= 0.0 && !doesUnitAllowNegativeValues(unit) {
        value = undefined;
    }
    Ok(value)
}
pub fn Pitch_getStandardDeviation(me: &Pitch, tmin: f64, tmax: f64, unit: kPitch_unit) -> R<f64> {
    Ok(Sampled_getStandardDeviation(me, tmin, tmax, Pitch_LEVEL_FREQUENCY, unit.0 as i64, true)?)
}
// REVISAR: función doesUnitAllowNegativeValues
pub fn Pitch_getMaximumAndTime(me: &Pitch, tmin: f64, tmax: f64, unit: kPitch_unit, interpolate: bool, mut return_maximum: Option<&mut f64>, return_timeOfMaximum: &mut f64) -> R<()> {
    Sampled_getMaximumAndX(me, tmin, tmax, Pitch_LEVEL_FREQUENCY, unit.0 as i64, interpolate, return_maximum.as_deref_mut(), Some(return_timeOfMaximum))?;
    if !doesUnitAllowNegativeValues(unit) && return_maximum.is_some() && *return_maximum.as_deref_mut().unwrap() <= 0.0 {
        *return_maximum.as_deref_mut().unwrap() = undefined;
    }
    Ok(())
}
pub fn Pitch_getMaximum(me: &Pitch, tmin: f64, tmax: f64, unit: kPitch_unit, interpolate: bool) -> R<f64> {
    let mut maximum = 0.0;
    Pitch_getMaximumAndTime(me, tmin, tmax, unit, interpolate, Some(&mut maximum), &mut 0.0)?;
    Ok(maximum)
}
pub fn Pitch_getTimeOfMaximum(me: &Pitch, tmin: f64, tmax: f64, unit: kPitch_unit, interpolate: bool) -> R<f64> {
    let mut time = 0.0;
    Pitch_getMaximumAndTime(me, tmin, tmax, unit, interpolate, None, &mut time)?;
    Ok(time)
}
// REVISAR: función doesUnitAllowNegativeValues
pub fn Pitch_getMinimumAndTime(me: &Pitch, tmin: f64, tmax: f64, unit: kPitch_unit, interpolate: bool, mut return_minimum: Option<&mut f64>, return_timeOfMinimum: &mut f64) -> R<()> {
    Sampled_getMinimumAndX(me, tmin, tmax, Pitch_LEVEL_FREQUENCY, unit.0 as i64, interpolate, return_minimum.as_deref_mut(), Some(return_timeOfMinimum))?;
    if !doesUnitAllowNegativeValues(unit) && return_minimum.is_some() && *return_minimum.as_deref_mut().unwrap() <= 0.0 {
        *return_minimum.as_deref_mut().unwrap() = undefined;
    }
    Ok(())
}
pub fn Pitch_getMinimum(me: &Pitch, tmin: f64, tmax: f64, unit: kPitch_unit, interpolate: bool) -> R<f64> {
    let mut minimum = 0.0;
    Pitch_getMinimumAndTime(me, tmin, tmax, unit, interpolate, Some(&mut minimum), &mut 0.0)?;
    Ok(minimum)
}
pub fn Pitch_getTimeOfMinimum(me: &Pitch, tmin: f64, tmax: f64, unit: kPitch_unit, interpolate: bool) -> R<f64> {
    let mut time = 0.0;
    Pitch_getMinimumAndTime(me, tmin, tmax, unit, interpolate, None, &mut time)?;
    Ok(time)
}
pub fn Pitch_getMeanAbsoluteSlope(me: &Pitch, mut out_hertz: Option<&mut f64>, mut out_mel: Option<&mut f64>, mut out_semitones: Option<&mut f64>, mut out_erb: Option<&mut f64>, mut out_withoutOctaveJumps: Option<&mut f64>) -> i64 {
    let mut firstVoicedFrame = 0;
    let mut lastVoicedFrame = 0;
    let mut numberOfVoicedFrames = 0;
    let mut frequencies = vec![0.0; (me.nx) as usize];
    for i in 1..=me.nx {
        let frequency = me.frames[u(i)].candidates[u(1)].frequency;
        if Pitch_util_frequencyIsVoiced(frequency, me.ceiling) {
            frequencies[u(i)] = frequency;
            numberOfVoicedFrames += 1;
        } else {
            frequencies[u(i)] = 0.0;
        }
    }
    for i in 1..=me.nx {
        if frequencies[u(i)] != 0.0 {
            firstVoicedFrame = i;
            break;
        }
    }
    for i in (1..=me.nx).rev() {
        if frequencies[u(i)] != 0.0 {
            lastVoicedFrame = i;
            break;
        }
    }
    if numberOfVoicedFrames > 1 {
        let mut ilast = firstVoicedFrame;
        let mut flast = frequencies[u(ilast)];
        let span = (lastVoicedFrame - firstVoicedFrame) as f64 * me.dx;
        let mut slopeHz = Largo::from(0.0);
        let mut slopeMel = Largo::from(0.0);
        let mut slopeSemitones = Largo::from(0.0);
        let mut slopeErb = Largo::from(0.0);
        let mut slopeRobust = Largo::from(0.0);
        for i in firstVoicedFrame + 1..=lastVoicedFrame {
            if frequencies[u(i)] != 0.0 {
                let mut localStepSemitones = fabs(NUMhertzToSemitones(frequencies[u(i)]) - NUMhertzToSemitones(flast));
                slopeHz += Largo::from(fabs(frequencies[u(i)] - flast));
                slopeMel += Largo::from(fabs(NUMhertzToMel(frequencies[u(i)]) - NUMhertzToMel(flast)));
                slopeSemitones += Largo::from(localStepSemitones);
                slopeErb += Largo::from(fabs(NUMhertzToErb(frequencies[u(i)]) - NUMhertzToErb(flast)));
                while localStepSemitones >= 12.0 {
                    localStepSemitones -= 12.0;
                }
                if localStepSemitones > 6.0 {
                    localStepSemitones = 12.0 - localStepSemitones;
                }
                slopeRobust += Largo::from(localStepSemitones);
                ilast = i;
                flast = frequencies[u(ilast)];
            }
        }
        if let Some(out_hertz) = out_hertz.as_deref_mut() {
            *out_hertz = (slopeHz / Largo::from(span)).f64();
        }
        if let Some(out_mel) = out_mel.as_deref_mut() {
            *out_mel = (slopeMel / Largo::from(span)).f64();
        }
        if let Some(out_semitones) = out_semitones.as_deref_mut() {
            *out_semitones = (slopeSemitones / Largo::from(span)).f64();
        }
        if let Some(out_erb) = out_erb.as_deref_mut() {
            *out_erb = (slopeErb / Largo::from(span)).f64();
        }
        if let Some(out_withoutOctaveJumps) = out_withoutOctaveJumps.as_deref_mut() {
            *out_withoutOctaveJumps = (slopeRobust / Largo::from(span)).f64();
        }
    } else {
        if let Some(out_hertz) = out_hertz.as_deref_mut() {
            *out_hertz = undefined;
        }
        if let Some(out_mel) = out_mel.as_deref_mut() {
            *out_mel = undefined;
        }
        if let Some(out_semitones) = out_semitones.as_deref_mut() {
            *out_semitones = undefined;
        }
        if let Some(out_erb) = out_erb.as_deref_mut() {
            *out_erb = undefined;
        }
        if let Some(out_withoutOctaveJumps) = out_withoutOctaveJumps.as_deref_mut() {
            *out_withoutOctaveJumps = undefined;
        }
    }
    numberOfVoicedFrames
}
pub fn Pitch_getMeanAbsSlope_hertz(me: &Pitch, slope: &mut f64) -> i64 {
    Pitch_getMeanAbsoluteSlope(me, Some(slope), None, None, None, None)
}
pub fn Pitch_getMeanAbsSlope_mel(me: &Pitch, slope: &mut f64) -> i64 {
    Pitch_getMeanAbsoluteSlope(me, None, Some(slope), None, None, None)
}
pub fn Pitch_getMeanAbsSlope_semitones(me: &Pitch, slope: &mut f64) -> i64 {
    Pitch_getMeanAbsoluteSlope(me, None, None, Some(slope), None, None)
}
pub fn Pitch_getMeanAbsSlope_erb(me: &Pitch, slope: &mut f64) -> i64 {
    Pitch_getMeanAbsoluteSlope(me, None, None, None, Some(slope), None)
}
pub fn Pitch_getMeanAbsSlope_noOctave(me: &Pitch, slope: &mut f64) -> i64 {
    Pitch_getMeanAbsoluteSlope(me, None, None, None, None, Some(slope))
}
pub fn Pitch_getFractionOfLocallyVoicedFrames(me: &Pitch, tmin: f64, tmax: f64, ceiling: f64, silenceThreshold: f64, voicingThreshold: f64) -> MelderFraction {
    let mut result: MelderFraction = Default::default();
    let mut imin = 0;
    let mut imax = 0;
    result.denominator = Sampled_getWindowSamples(me, tmin, tmax, &mut imin, &mut imax) as _;
    for i in imin..=imax {
        let frame = &me.frames[u(i)];
        if frame.intensity >= silenceThreshold {
            for icand in 1..=frame.nCandidates {
                let cand = &frame.candidates[u(icand)];
                if cand.frequency > 0.0 && cand.frequency < ceiling && cand.strength >= voicingThreshold {
                    result.numerator += 1.0;
                    break;
                }
            }
        }
    }
    result
}
pub fn Pitch_getFractionOfLocallyUnvoicedFrames(me: &Pitch, tmin: f64, tmax: f64, ceiling: f64, silenceThreshold: f64, voicingThreshold: f64) -> MelderFraction {
    let mut fraction = Pitch_getFractionOfLocallyVoicedFrames(me, tmin, tmax, ceiling, silenceThreshold, voicingThreshold);
    fraction.numerator = fraction.denominator as f64 - fraction.numerator;
    fraction
}
pub fn Pitch_Frame_init(me: &mut Pitch_Frame, numberOfCandidates: i64) {
    me.candidates = vec![Default::default(); numberOfCandidates as usize];
    me.nCandidates = numberOfCandidates;
}
pub fn Pitch_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64, ceiling: f64, maxnCandidates: i64) -> R<Pitch> {
    (|| -> R<Pitch> {
        let mut me = Pitch::default();
        Sampled_init(&mut me, tmin, tmax, nt, dt, t1);
        me.ceiling = ceiling;
        me.maxnCandidates = maxnCandidates as i16;
        me.frames = vec![Default::default(); nt as usize];
        for it in 1..=nt {
            Pitch_Frame_init(&mut me.frames[u(it)], 1);
        }
        Ok(me)
    })().context(|| "Pitch not created.".into())
}
pub fn Pitch_setCeiling(me: &mut Pitch, ceiling: f64) {
    me.ceiling = ceiling;
}
pub fn Pitch_getMaxnCandidates(me: &Pitch) -> i64 {
    let mut result = 0;
    for i in 1..=me.nx {
        let numberOfCandidates = me.frames[u(i)].nCandidates;
        if numberOfCandidates > result {
            result = numberOfCandidates;
        }
    }
    result
}
pub fn Pitch_Frame_getAllCandidates(me: &Pitch_Frame) -> MAT {
    let numberOfCandidates = me.nCandidates;
    let mut candidates = MAT::zero((2) as usize, (numberOfCandidates) as usize);
    for icand in 1..=numberOfCandidates {
        candidates[p(1, icand)] = me.candidates[u(icand)].frequency;
        candidates[p(2, icand)] = me.candidates[u(icand)].strength;
    }
    candidates
}
pub fn Pitch_getAllCandidatesInFrame(me: &Pitch, frameNumber: i64) -> R<MAT> {
    (|| -> R<MAT> {
        Sampled_checkIndex(me, frameNumber, "frame number", "the number of frames")?;
        let frame = &me.frames[u(frameNumber)];
        Ok(Pitch_Frame_getAllCandidates(frame))
    })().context(|| "Pitch candidate matrix not created.".into())
}
// REVISAR: nombre Melder_debug
pub fn Pitch_pathFinder(me: &mut Pitch, silenceThreshold: f64, voicingThreshold: f64, octaveCost: f64, mut octaveJumpCost: f64, mut voicedUnvoicedCost: f64, ceiling: f64, pullFormants: i64) -> R<()> {
    if Melder_debug == 33 {}
    (|| -> R<()> {
        let maxnCandidates = Pitch_getMaxnCandidates(me);
        let mut place = 0;
        let mut maximum = 0.0;
        let mut value = 0.0;
        let ceiling2 = (if pullFormants != 0 { 2.0 * ceiling } else { ceiling });
        let timeStepCorrection = 0.01 / me.dx;
        octaveJumpCost *= timeStepCorrection;
        voicedUnvoicedCost *= timeStepCorrection;
        me.ceiling = ceiling;
        let mut delta = MAT::zero((me.nx) as usize, (maxnCandidates) as usize);
        let mut psi = Mat::<i64>::zero((me.nx) as usize, (maxnCandidates) as usize);
        for iframe in 1..=me.nx {
            let frame = &mut me.frames[u(iframe)];
            let mut unvoicedStrength = (if silenceThreshold <= 0.0 { 0.0 } else { 2.0 - frame.intensity / (silenceThreshold / (1.0 + voicingThreshold)) });
            unvoicedStrength = voicingThreshold + max(0.0, unvoicedStrength);
            for icand in 1..=frame.nCandidates {
                let candidate = &frame.candidates[u(icand)];
                let voiceless = !Pitch_util_frequencyIsVoiced(candidate.frequency, ceiling2);
                delta[p(iframe, icand)] = (if voiceless { unvoicedStrength } else { fma(-octaveCost, NUMlog2(ceiling / candidate.frequency), candidate.strength) });
            }
        }
        for iframe in 2..=me.nx {
            let prevFrame = &me.frames[u(iframe - 1)];
            let curFrame = &me.frames[u(iframe)];
            for icand2 in 1..=curFrame.nCandidates {
                let f2 = curFrame.candidates[u(icand2)].frequency;
                maximum = -1e30;
                place = 0;
                for icand1 in 1..=prevFrame.nCandidates {
                    let mut f1 = prevFrame.candidates[u(icand1)].frequency;
                    let mut transitionCost = 0.0;
                    let previousVoiceless = !Pitch_util_frequencyIsVoiced(f1, ceiling2);
                    let currentVoiceless = !Pitch_util_frequencyIsVoiced(f2, ceiling2);
                    if currentVoiceless {
                        if previousVoiceless {
                            transitionCost = 0.0;
                        } else {
                            transitionCost = voicedUnvoicedCost;
                        }
                    } else {
                        if previousVoiceless {
                            transitionCost = voicedUnvoicedCost;
                            if Melder_debug == 30 {
                                let mut place1 = icand1;
                                for jframe in (1..=iframe - 2).rev() {
                                    place1 = psi[p(jframe + 1, place1)];
                                    f1 = me.frames[u(jframe)].candidates[u(place1)].frequency;
                                    if Pitch_util_frequencyIsVoiced(f1, ceiling) {
                                        transitionCost += octaveJumpCost * fabs(NUMlog2(f1 / f2)) / (iframe - jframe) as f64;
                                        break;
                                    }
                                }
                            }
                        } else {
                            transitionCost = octaveJumpCost * fabs(NUMlog2(f1 / f2));
                        }
                    }
                    value = delta[p(iframe - 1, icand1)] - transitionCost + delta[p(iframe, icand2)];
                    if value > maximum {
                        maximum = value;
                        place = icand1;
                    } else if value == maximum {
                        if Melder_debug == 33 {}
                    }
                }
                delta[p(iframe, icand2)] = maximum;
                psi[p(iframe, icand2)] = place;
            }
        }
        place = 1;
        maximum = delta[p(me.nx, place)];
        for icand in 2..=me.frames[u(me.nx)].nCandidates {
            if delta[p(me.nx, icand)] > maximum {
                place = icand;
                maximum = delta[p(me.nx, place)];
            }
        }
        for iframe in (1..=me.nx).rev() {
            if Melder_debug == 33 {}
            let frame = &mut me.frames[u(iframe)];
            frame.candidates.swap(u(1), u(place));
            place = psi[p(iframe, place)];
        }
        if ceiling2 > ceiling {
            if Melder_debug == 33 {}
            for iframe in (1..=me.nx).rev() {
                let frame = &mut me.frames[u(iframe)];
                let f = frame.candidates[u(1)].frequency;
                if f > ceiling && f < ceiling2 {
                    for icand in 2..=frame.nCandidates {
                        if frame.candidates[u(icand)].frequency == 0.0 {
                            frame.candidates.swap(0, u(icand));
                            break;
                        }
                    }
                }
            }
        }
        Ok(())
    })().context(|| format!("{}: path not found.", messageName(me)))
}
// REVISAR: función Melder_flushError
pub fn Pitch_difference(me: &Pitch, thee: &Pitch) {
    let mut nuvtov = 0;
    let mut nvtouv = 0;
    let mut ndfdown = 0;
    let mut ndfup = 0;
    if me.nx != thee.nx || me.dx != thee.dx || me.x1 != thee.x1 {
        Melder_flushError("Pitch_difference: these Pitches are not aligned.");
        return;
    }
    for i in 1..=me.nx {
        let myf = me.frames[u(i)].candidates[u(1)].frequency;
        let thyf = thee.frames[u(i)].candidates[u(1)].frequency;
        let myUnvoiced = !Pitch_util_frequencyIsVoiced(myf, me.ceiling);
        let thyUnvoiced = !Pitch_util_frequencyIsVoiced(thyf, thee.ceiling);
        let t = Sampled_indexToX(me, i);
        if myUnvoiced && !thyUnvoiced {
            Melder_casual(&format!("Frame {i} time {}: unvoiced to voiced.", d(t)));
            nuvtov += 1;
        } else if !myUnvoiced && thyUnvoiced {
            Melder_casual(&format!("Frame {i} time {}: voiced to unvoiced.", d(t)));
            nvtouv += 1;
        } else if !myUnvoiced && !thyUnvoiced {
            if myf > thyf {
                ndfdown += 1;
            } else if myf < thyf {
                ndfup += 1;
            }
        }
    }
    MelderInfo_open();
    MelderInfo_writeLine(&"Difference between two Pitches:");
    MelderInfo_writeLine(&format!("Unvoiced to voiced: {} frames.", nuvtov));
    MelderInfo_writeLine(&format!("Voiced to unvoiced: {} frames.", nvtouv));
    MelderInfo_writeLine(&format!("Downward frequency jump: {} frames.", ndfdown));
    MelderInfo_writeLine(&format!("Upward frequency jump: {} frames.", ndfup));
    MelderInfo_close();
}
pub fn Pitch_killOctaveJumps(me: &Pitch) -> R<Pitch> {
    (|| -> R<Pitch> {
        let mut thee = Pitch_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ceiling, 2)?;
        let mut nVoiced = 0;
        let mut nUp = 0;
        let mut lastFrequency = 0.0;
        for i in 1..=me.nx {
            let mut f = me.frames[u(i)].candidates[u(1)].frequency;
            thee.frames[u(i)].candidates[u(1)].strength = me.frames[u(i)].candidates[u(1)].strength;
            if Pitch_util_frequencyIsVoiced(f, me.ceiling) {
                nVoiced += 1;
                if lastFrequency != 0.0 {
                    let fmin = lastFrequency * 0.7071;
                    let fmax = 2.0 * fmin;
                    while f < fmin {
                        f *= 2.0;
                        nUp += 1;
                    }
                    while f > fmax {
                        f *= 0.5;
                        nUp -= 1;
                    }
                }
                thee.frames[u(i)].candidates[u(1)].frequency = f;
                lastFrequency = thee.frames[u(i)].candidates[u(1)].frequency;
            }
        }
        thee.ceiling *= 2.0;
        while nUp > nVoiced / 2 {
            for i in 1..=thee.nx {
                thee.frames[u(i)].candidates[u(1)].frequency *= 0.5;
            }
            nUp -= nVoiced;
        }
        while nUp < -nVoiced / 2 {
            for i in 1..=thee.nx {
                thee.frames[u(i)].candidates[u(1)].frequency *= 2.0;
            }
            nUp += nVoiced;
        }
        Ok(thee)
    })().context(|| format!("{}: octave jumps not killed.", messageName(me)))
}
pub fn Pitch_interpolate(me: &Pitch) -> R<Pitch> {
    (|| -> R<Pitch> {
        let mut thee = Pitch_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ceiling, 2)?;
        for i in 1..=me.nx {
            let f = me.frames[u(i)].candidates[u(1)].frequency;
            thee.frames[u(i)].candidates[u(1)].strength = 0.9;
            if Pitch_util_frequencyIsVoiced(f, me.ceiling) {
                thee.frames[u(i)].candidates[u(1)].frequency = f;
            } else {
                let mut left = 0;
                let mut right = 0;
                let mut fleft = 0.0;
                let mut fright = 0.0;
                left = i - 1;
                while left >= 1 && fleft == 0.0 {
                    fleft = me.frames[u(left)].candidates[u(1)].frequency;
                    if fleft >= me.ceiling {
                        fleft = 0.0;
                    }
                    left -= 1;
                }
                right = i + 1;
                while right <= me.nx && fright == 0.0 {
                    fright = me.frames[u(right)].candidates[u(1)].frequency;
                    if fright >= me.ceiling {
                        fright = 0.0;
                    }
                    right += 1;
                }
                if fleft != 0.0 && fright != 0.0 {
                    thee.frames[u(i)].candidates[u(1)].frequency = fma((i - left) as f64, fright, (right - i) as f64 * fleft) / (right - left) as f64;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not interpolated.", messageName(me)))
}
pub fn Pitch_subtractLinearFit(me: &Pitch, unit: kPitch_unit) -> R<Pitch> {
    (|| -> R<Pitch> {
        let mut thee = Pitch_interpolate(me)?;
        let mut imin = thee.nx + 1;
        let mut imax = 0;
        for i in 1..=me.nx {
            if Pitch_isVoiced_i(&thee, i) {
                imin = i;
                break;
            }
        }
        for i in imin + 1..=me.nx {
            if !Pitch_isVoiced_i(&thee, i) {
                imax = i - 1;
                break;
            }
        }
        let n = imax - imin + 1;
        if n <= 1 {
            return Ok(thee);
        }
        let mut sum = Largo::from(0.0);
        for i in imin..=imax {
            sum += Largo::from(Sampled_getValueAtSample(&thee, i, Pitch_LEVEL_FREQUENCY, unit.0 as i64));
        }
        let fmean = sum.f64() / n as f64;
        let tmean = fma(fma(0.5, (imin + imax) as f64, -1.0), thee.dx, thee.x1);
        let mut numerator = 0.0;
        let mut denominator = 0.0;
        for i in imin..=imax {
            let mut t = fma((i - 1) as f64, thee.dx, thee.x1) - tmean;
            let mut f = Sampled_getValueAtSample(&thee, i, Pitch_LEVEL_FREQUENCY, unit.0 as i64) - fmean;
            numerator = fma(f, t, numerator);
            denominator = fma(t, t, denominator);
        }
        let slope = numerator / denominator;
        for i in imin..=imax {
            let myFrame = &me.frames[u(i)];
            let myCandidate = &myFrame.candidates[u(1)];
            let t = fma((i - 1) as f64, thee.dx, thee.x1) - tmean;
            let myFreq = myCandidate.frequency;
            let f = fma(-slope, t, Sampled_getValueAtSample(&thee, i, Pitch_LEVEL_FREQUENCY, unit.0 as i64));
            if Pitch_util_frequencyIsVoiced(myFreq, me.ceiling) {
                thee.frames[u(i)].candidates[u(1)].frequency = Function_convertSpecialToStandardUnit(me, f, Pitch_LEVEL_FREQUENCY, unit.0 as i64);
            } else {
                thee.frames[u(i)].candidates[u(1)].frequency = 0.0;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: linear fit not subtracted.", messageName(me)))
}
pub fn Pitch_smooth(me: &Pitch, bandWidth: f64) -> R<Pitch> {
    (|| -> R<Pitch> {
        let interp = Pitch_interpolate(me)?;
        let matrix1 = Pitch_to_Matrix(&interp)?;
        let logicalDuration = matrix1.xmax - matrix1.xmin;
        let physicalDuration = matrix1.nx as f64 * matrix1.dx;
        let mut sound1 = Sound_create(1, matrix1.xmin - logicalDuration, matrix1.xmax + logicalDuration, 3 * matrix1.nx, matrix1.dx, matrix1.x1 - physicalDuration)?;
        let mut firstVoiced = 0;
        let mut lastVoiced = 0;
        for i in 1..=matrix1.nx {
            let mut f = matrix1.z[p(1, i)];
            if f != 0.0 {
                if !(firstVoiced != 0) {
                    firstVoiced = i;
                }
                lastVoiced = i;
                sound1.z[p(1, i + matrix1.nx)] = f;
            }
        }
        let mut fextrap = matrix1.z[p(1, firstVoiced)];
        firstVoiced += matrix1.nx;
        for i in 1..firstVoiced {
            sound1.z[p(1, i)] = fextrap;
        }
        fextrap = matrix1.z[p(1, lastVoiced)];
        lastVoiced += matrix1.nx;
        for i in lastVoiced + 1..=sound1.nx {
            sound1.z[p(1, i)] = fextrap;
        }
        let mut spectrum = Sound_to_Spectrum(&sound1, true)?;
        for i in 1..=spectrum.nx {
            let f = (i - 1) as f64 * spectrum.dx;
            let fT = f / bandWidth;
            let factor = exp(-fT * fT);
            spectrum.z[p(1, i)] *= factor;
            spectrum.z[p(2, i)] *= factor;
        }
        let sound2 = Spectrum_to_Sound(&spectrum)?;
        let mut matrix2 = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, 1.0, 1, 1.0, 1.0)?;
        for i in 1..=me.nx {
            let originalF0 = me.frames[u(i)].candidates[u(1)].frequency;
            matrix2.z[p(1, i)] = (if Pitch_util_frequencyIsVoiced(originalF0, me.ceiling) { sound2.z[p(1, i + matrix2.nx)] } else { 0.0 });
        }
        let mut thee = Matrix_to_Pitch(&matrix2)?;
        thee.ceiling = me.ceiling;
        Ok(thee)
    })().context(|| format!("{}: not smoothed.", messageName(me)))
}
pub fn Pitch_step(me: &mut Pitch, step: f64, precision: f64, tmin: f64, tmax: f64) {
    let mut imin = 0;
    let mut imax = 0;
    if !(Sampled_getWindowSamples(me, tmin, tmax, &mut imin, &mut imax) != 0) {
        return;
    }
    for i in imin..=imax {
        let frame = &mut me.frames[u(i)];
        let currentFrequency = frame.candidates[u(1)].frequency;
        if Pitch_util_frequencyIsVoiced(currentFrequency, me.ceiling) {
            let targetFrequency = currentFrequency * step;
            let fmin = (1.0 - precision) * targetFrequency;
            let fmax = min((1.0 + precision) * targetFrequency, me.ceiling);
            let mut nearestCandidate = 0;
            let mut nearestDistance = me.ceiling;
            for icand in 2..=frame.nCandidates {
                let f = frame.candidates[u(icand)].frequency;
                if f > fmin && f < fmax {
                    let localDistance = fabs(f - targetFrequency);
                    if localDistance < nearestDistance {
                        nearestCandidate = icand;
                        nearestDistance = localDistance;
                    }
                }
            }
            if nearestCandidate != 0 {
                frame.candidates.swap(u(nearestCandidate), u(1));
            }
        }
    }
}
// REVISAR: función ARRAY_TO_STRVEC
pub fn Pitch_Frame_tabulateCandidates(me: &Pitch_Frame) -> R<Table> {
    let columnNames = vec!["frequency".to_string(), "strength".to_string()];
    let mut you = Table_createWithColumnNames(me.nCandidates, &columnNames)?;
    for icand in 1..=me.nCandidates {
        let candidate = &me.candidates[u(icand)];
        Table_setNumericValue(&mut you, icand, 1, candidate.frequency)?;
        Table_setNumericValue(&mut you, icand, 2, candidate.strength)?;
    }
    Ok(you)
}
pub fn Pitch_tabulateCandidatesInFrame(me: &Pitch, frameNumber: i64) -> R<Table> {
    Sampled_checkIndex(me, frameNumber, "frame number", "the number of frames")?;
    let frame = &me.frames[u(frameNumber)];
    Ok(Pitch_Frame_tabulateCandidates(frame)?)
}
// REVISAR: función ARRAY_TO_STRVEC
pub fn Pitch_tabulateCandidates(me: &Pitch) -> R<Table> {
    let mut totalNumberOfCandidates = 0;
    for iframe in 1..=me.nx {
        let frame = &me.frames[u(iframe)];
        totalNumberOfCandidates += frame.nCandidates;
    }
    let columnNames = vec!["frame".to_string(), "frequency".to_string(), "strength".to_string()];
    let mut result = Table_createWithColumnNames(totalNumberOfCandidates, &columnNames)?;
    let mut rowNumber = 0;
    for iframe in 1..=me.nx {
        let frame = &me.frames[u(iframe)];
        for icand in 1..=frame.nCandidates {
            let candidate = &frame.candidates[u(icand)];
            Table_setNumericValue(&mut result, { rowNumber += 1; rowNumber }, 1, iframe as f64)?;
            Table_setNumericValue(&mut result, rowNumber, 2, candidate.frequency)?;
            Table_setNumericValue(&mut result, rowNumber, 3, candidate.strength)?;
        }
    }
    Ok(result)
}

