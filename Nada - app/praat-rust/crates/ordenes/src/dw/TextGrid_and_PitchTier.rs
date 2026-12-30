// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/TextGrid_and_PitchTier.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
const PITCH_VALUE_AS_FREQUENCY: i64 = 1;
const PITCH_VALUE_AS_FRACTION: i64 = 2;
const PITCH_VALUE_AS_PERCENTAGE: i64 = 3;
const PITCH_VALUE_AS_START_AND_SLOPES: i64 = 4;
const PITCH_VALUE_AS_SLOPES_AND_END: i64 = 5;
const PITCH_VALUE_AS_MUSIC_NOTE: i64 = 6;
const PITCH_VALUE_AS_SEMITONES: i64 = 7;
const PITCH_ANCHOR_IS_NOT_USED: i64 = 1;
const PITCH_ANCHOR_IS_CURRENT: i64 = 2;
const PITCH_ANCHOR_IS_START: i64 = 3;
const PITCH_ANCHOR_IS_END: i64 = 4;
const PITCH_ANCHOR_IS_MEAN_OF_CURVE: i64 = 5;
const PITCH_ANCHOR_IS_MEAN_OF_POINTS: i64 = 6;
const PITCH_ANCHOR_IS_MAXIMUM: i64 = 7;
const PITCH_ANCHOR_IS_MINIMUM: i64 = 8;
const TIME_OFFSET_AS_FRACTION_FROM_START: i64 = 1;
const TIME_OFFSET_AS_PERCENTAGE_FROM_START: i64 = 2;
const TIME_OFFSET_AS_SECONDS_FROM_START: i64 = 3;
pub fn RealTier_getMinimumValue_interval(me: &RealTier, tmin: f64, tmax: f64) -> f64 {
    let mut imin = 0;
    let mut imax = 0;
    AnyTier_getWindowPoints(me, tmin, tmax, &mut imin, &mut imax);
    let mut result = undefined;
    for i in imin..=imax {
        let point = &me.points.at[u(i)];
        if isundef(result) || point.value < result {
            result = point.value;
        }
    }
    result
}
pub fn RealTier_getMaximumValue_interval(me: &RealTier, tmin: f64, tmax: f64) -> f64 {
    let mut imin = 0;
    let mut imax = 0;
    AnyTier_getWindowPoints(me, tmin, tmax, &mut imin, &mut imax);
    let mut result = undefined;
    for i in imin..=imax {
        let point = &me.points.at[u(i)];
        if isundef(result) || point.value > result {
            result = point.value;
        }
    }
    result
}
pub fn PitchTier_createFromPoints(xmin: f64, xmax: f64, times: &[f64], pitches: &[f64]) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        let mut me = PitchTier_create(xmin, xmax)?;
        for i in 1..=times.len() as i64 {
            RealTier_addPoint(&mut me, times[u(i)], pitches[u(i)])?;
        }
        Ok(me)
    })().context(|| "No PitchTier created from points.".into())
}
// REVISAR: nombre TIME_OFFSET_AS_FRACTION_FROM_START; nombre TIME_OFFSET_AS_PERCENTAGE_FROM_START; nombre TIME_OFFSET_AS_SECONDS_FROM_START
pub fn getAbsoluteFromRelativeTimes(tmin: f64, tmax: f64, relativeTimes: &[f64], time_offset: i64) -> Vec<f64> {
    let mut absoluteTimes = vec![0.0; (relativeTimes.len() as i64) as usize];
    for i in 1..=relativeTimes.len() as i64 {
        if time_offset == TIME_OFFSET_AS_FRACTION_FROM_START {
            absoluteTimes[u(i)] = fma(relativeTimes[u(i)], (tmax - tmin), tmin);
        } else if time_offset == TIME_OFFSET_AS_PERCENTAGE_FROM_START {
            absoluteTimes[u(i)] = fma(relativeTimes[u(i)] * (tmax - tmin), 0.01, tmin);
        } else if time_offset == TIME_OFFSET_AS_SECONDS_FROM_START {
            absoluteTimes[u(i)] = tmin + relativeTimes[u(i)];
        } else {}
    }
    absoluteTimes
}
pub fn note_to_frequency(token: &str, a4: f64) -> f64 {
    let base = a4 / 8.0;
    let mut letras = token.chars(); let mut sigue = || letras.next().unwrap_or('\0');
    let mut octave = 0;
    let mut index = 0;
    let note = sigue();
    let char2 = sigue();
    if note == 'a' || note == 'A' {
        index = 1;
    } else if note == 'b' || note == 'B' {
        index = 3;
    } else if note == 'c' || note == 'C' {
        index = 4;
    } else if note == 'd' || note == 'D' {
        index = 6;
    } else if note == 'e' || note == 'E' {
        index = 8;
    } else if note == 'f' || note == 'F' {
        index = 9;
    } else if note == 'g' || note == 'G' {
        index = 11;
    } else {
        return undefined;
    }
    let mut char3: char = '\0';
    if char2 == '#' {
        index += 1;
        char3 = sigue();
    } else {
        char3 = char2;
    }
    if char3 >= '0' && char3 <= '9' {
        octave = char3 as i64 - '0' as i64;
    } else {
        return undefined;
    }
    let frequency = base * pow(2.0, octave as f64 - 1.0 + (index as f64 - 1.0) / 12.0);
    frequency
}
// REVISAR: función Interpreter_numericExpression; nombre PITCH_ANCHOR_IS_CURRENT; nombre PITCH_ANCHOR_IS_END; nombre PITCH_ANCHOR_IS_MAXIMUM; nombre PITCH_ANCHOR_IS_MEAN_OF_CURVE; nombre PITCH_ANCHOR_IS_MEAN_OF_POINTS; nombre PITCH_ANCHOR_IS_MINIMUM; nombre PITCH_ANCHOR_IS_NOT_USED; nombre PITCH_ANCHOR_IS_START; nombre PITCH_VALUE_AS_FRACTION; nombre PITCH_VALUE_AS_FREQUENCY; nombre PITCH_VALUE_AS_MUSIC_NOTE; nombre PITCH_VALUE_AS_PERCENTAGE; nombre PITCH_VALUE_AS_SEMITONES; nombre PITCH_VALUE_AS_SLOPES_AND_END; nombre PITCH_VALUE_AS_START_AND_SLOPES
pub fn PitchTier_createAsModifiedPart(me: &PitchTier, mut tmin: f64, mut tmax: f64, relativeTimes: &[f64], time_offset: i64, pitches_string: &str, pitch_unit: i64, pitch_as: i64, pitchAnchor_status: i64) -> R<PitchTier> {
    pitch_unit;
    (|| -> R<PitchTier> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        if (pitch_as == PITCH_VALUE_AS_FRACTION || pitch_as == PITCH_VALUE_AS_PERCENTAGE) && pitchAnchor_status == PITCH_ANCHOR_IS_NOT_USED {
            return throw(format!("You need to specify an anchor value to calculate {}.", (if pitch_as == PITCH_VALUE_AS_FRACTION { "fractions" } else { "percentages" })));
        }
        let mut times = getAbsoluteFromRelativeTimes(tmin, tmax, relativeTimes, time_offset);
        let items = Strings_createAsTokens(pitches_string, " ");
        let numberOfPitches = items.numberOfStrings;
        if !(times.len() as i64 == numberOfPitches) { return throw("The number of items in the times and the pitches string have to be equal."); }
        let mut pitchesraw = vec![0.0; (numberOfPitches) as usize];
        for i in 1..=numberOfPitches {
            let token = s(&items.strings[u(i)]);
            if pitch_as == PITCH_VALUE_AS_MUSIC_NOTE {
                pitchesraw[u(i)] = note_to_frequency(token, 440.0);
            } else {
                pitchesraw[u(i)] = numero(token);
            }
        }
        let mut pitches = pitchesraw.to_vec();
        NUMsortTogether(&mut times, &mut pitches);
        let mut pitchAnchor = 0.0;
        let mut pitch = 0.0;
        for i in 1..=times.len() as i64 {
            let index = if pitch_as != PITCH_VALUE_AS_SLOPES_AND_END { i } else { times.len() as i64 - i + 1 };
            let time = times[u(index)];
            if pitchAnchor_status == PITCH_ANCHOR_IS_NOT_USED {
                pitchAnchor = undefined;
            } else if pitchAnchor_status == PITCH_ANCHOR_IS_CURRENT {
                pitchAnchor = RealTier_getValueAtTime(me, time);
            } else if pitchAnchor_status == PITCH_ANCHOR_IS_START {
                pitchAnchor = if i == 1 { RealTier_getValueAtTime(me, tmin) } else { pitchAnchor };
            } else if pitchAnchor_status == PITCH_ANCHOR_IS_END {
                pitchAnchor = if i == 1 { RealTier_getValueAtTime(me, tmax) } else { pitchAnchor };
            } else if pitchAnchor_status == PITCH_ANCHOR_IS_MEAN_OF_CURVE {
                pitchAnchor = if i == 1 { RealTier_getMean_curve_u(me, tmin, tmax) } else { pitchAnchor };
            } else if pitchAnchor_status == PITCH_ANCHOR_IS_MEAN_OF_POINTS {
                pitchAnchor = if i == 1 { RealTier_getMean_points_u(me, tmin, tmax) } else { pitchAnchor };
            } else if pitchAnchor_status == PITCH_ANCHOR_IS_MAXIMUM {
                pitchAnchor = if i == 1 { RealTier_getMaximumValue_interval(me, tmin, tmax) } else { pitchAnchor };
            } else if pitchAnchor_status == PITCH_ANCHOR_IS_MINIMUM {
                pitchAnchor = if i == 1 { RealTier_getMinimumValue_interval(me, tmin, tmax) } else { pitchAnchor };
            } else {}
            if !(isdefined(pitchAnchor) || pitchAnchor_status == PITCH_ANCHOR_IS_NOT_USED) { return throw("The pitch anchor value is undefined because the PitchTier is empty."); }
            if pitch_as == PITCH_VALUE_AS_FREQUENCY {
                pitch = pitches[u(i)];
            } else if pitch_as == PITCH_VALUE_AS_FRACTION {
                pitch = pitchAnchor * (1.0 + pitches[u(i)]);
            } else if pitch_as == PITCH_VALUE_AS_PERCENTAGE {
                pitch = pitchAnchor * fma(pitches[u(i)], 0.01, 1.0);
            } else if pitch_as == PITCH_VALUE_AS_START_AND_SLOPES {
                if i == 1 {
                    pitch = pitchAnchor;
                } else {
                    pitch = fma((times[u(i)] - times[u(i - 1)]), pitches[u(i)], pitch);
                }
            } else if pitch_as == PITCH_VALUE_AS_SLOPES_AND_END {
                if i == 1 {
                    pitch = pitchAnchor;
                } else {
                    pitch = fma(-(times[u(index + 1)] - times[u(index)]), pitches[u(index)], pitch);
                }
            } else if pitch_as == PITCH_VALUE_AS_MUSIC_NOTE {
                pitch = pitches[u(i)];
            } else if pitch_as == PITCH_VALUE_AS_SEMITONES {
                pitch = NUMsemitonesToHertz(pitches[u(i)]);
            } else {}
            pitches[u(index)] = pitch;
        }
        let thee = PitchTier_createFromPoints(times[u(1)], times[u(times.len() as i64)], &times, &pitches)?;
        Ok(thee)
    })().context(|| format!("{}: no modified PitchTier created.", messageName(me)))
}
pub fn PitchTiers_replacePoints(me: &mut PitchTier, thee: &PitchTier) -> R<()> {
    AnyTier_removePointsBetween(me, thee.xmin, thee.xmax);
    for i in 1..=thee.points.at.len() as i64 {
        let pp = &thee.points.at[u(i)];
        RealTier_addPoint(me, pp.number, pp.value)?;
    }
    Ok(())
}
pub fn PitchTier_modifyInterval(me: &mut PitchTier, tmin: f64, tmax: f64, relativeTimes: &[f64], time_offset: i64, pitches_string: &str, pitch_unit: i64, pitch_as: i64, pitchAnchor_status: i64) -> R<()> {
    (|| -> R<()> {
        let thee = PitchTier_createAsModifiedPart(me, tmin, tmax, relativeTimes, time_offset, pitches_string, pitch_unit, pitch_as, pitchAnchor_status)?;
        PitchTiers_replacePoints(me, &thee)?;
        Ok(())
    })().context(|| format!("{}: interval modification not completed.", messageName(me)))
}
pub fn PitchTier_createAsModifiedPart_toneLevels(me: &PitchTier, mut tmin: f64, mut tmax: f64, fmin: f64, fmax: f64, numberOfToneLevels: i64, relativeTimes: &[f64], time_offset: i64, pitchesAsToneLevels: &[f64]) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        if !(fmin < fmax) { return throw("The lowest frequency should be lower than the highest frequency."); }
        let mut times = getAbsoluteFromRelativeTimes(tmin, tmax, relativeTimes, time_offset);
        if !(times.len() as i64 == pitchesAsToneLevels.len() as i64) { return throw("The number of times and the number of pitches have to be equal."); }
        let mut pitches_hertz = vec![0.0; (pitchesAsToneLevels.len() as i64) as usize];
        let scale = log10(fmax / fmin) / numberOfToneLevels as f64;
        for i in 1..=pitchesAsToneLevels.len() as i64 {
            pitches_hertz[u(i)] = fmin * pow(10.0, scale * pitchesAsToneLevels[u(i)]);
        }
        NUMsortTogether(&mut times, &mut pitches_hertz);
        let thee = PitchTier_createFromPoints(times[u(1)], times[u(times.len() as i64)], &times, &pitches_hertz)?;
        Ok(thee)
    })().context(|| format!("{}: interval modification not succeeded.", messageName(me)))
}
pub fn PitchTier_modifyInterval_toneLevels(me: &mut PitchTier, tmin: f64, tmax: f64, fmin: f64, fmax: f64, numberOfToneLevels: i64, relativeTimes: &[f64], time_offset: i64, pitchesAsToneLevels: &[f64]) -> R<()> {
    (|| -> R<()> {
        let thee = PitchTier_createAsModifiedPart_toneLevels(me, tmin, tmax, fmin, fmax, numberOfToneLevels, relativeTimes, time_offset, pitchesAsToneLevels)?;
        PitchTiers_replacePoints(me, &thee)?;
        Ok(())
    })().context(|| format!("{}: interval modification as tone levels not succeeded.", messageName(me)))
}
