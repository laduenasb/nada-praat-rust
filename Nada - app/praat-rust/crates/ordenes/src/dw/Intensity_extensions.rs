// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Intensity_extensions.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn IntervalTier_addBoundaryUnsorted(me: &mut IntervalTier, mut iinterval: i64, time: f64, leftLabel: &str) -> R<()> {
    if !(time > me.xmin && time < me.xmax) { return throw("Time is outside interval."); }
    if iinterval <= 0 {
        iinterval = IntervalTier_timeToLowIndex(me, time);
    }
    let ti = &mut me.intervals.at[u(iinterval)];
    ti.xmax = time;
    TextInterval_setText(ti, leftLabel)?;
    let ti_new = TextInterval_create(time, me.xmax, "")?;
    me.intervals.at.push(ti_new);
    Ok(())
}
pub fn Intensity_to_TextGrid_detectSilences(me: &Intensity, silenceThreshold_dB: f64, minSilenceDuration: f64, minSoundingDuration: f64, silenceLabel: &str, soundingLabel: &str) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let duration = me.xmax - me.xmin;
        if !(silenceThreshold_dB < 0.0) { return throw("The silence threshold w.r.t. the maximum intensity should be a negative number."); }
        let mut thee = TextGrid_create(me.xmin, me.xmax, "silences", "")?;
        let it = tramos(&mut thee, 1);
        TextInterval_setText(&mut it.intervals.at[u(1)], soundingLabel)?;
        if minSilenceDuration > duration {
            return Ok(thee);
        }
        let mut intensity_max_db = 0.0;
        let mut intensity_min_db = 0.0;
        let mut xOfMaximum = 0.0;
        let mut xOfMinimum = 0.0;
        Vector_getMaximumAndX(me, 0.0, 0.0, 1, kVector_peakInterpolation::PARABOLIC, Some(&mut intensity_max_db), Some(&mut xOfMaximum));
        Vector_getMinimumAndX(me, 0.0, 0.0, 1, kVector_peakInterpolation::PARABOLIC, Some(&mut intensity_min_db), Some(&mut xOfMinimum));
        let intensity_dbRange = intensity_max_db - intensity_min_db;
        if intensity_dbRange < 10.0 {
            Melder_warning(&format!("The loudest and softest part in your sound differ by only {} dB.", d(intensity_dbRange)));
        }
        let intensityThreshold = intensity_max_db - fabs(silenceThreshold_dB);
        if minSilenceDuration > duration || intensityThreshold < intensity_min_db {
            return Ok(thee);
        }
        let mut inSilenceInterval = me.z[p(1, 1)] < intensityThreshold;
        let mut iinterval = 1;
        let mut label: &str = "";
        for i in 2..=me.nx {
            let mut addBoundary = false;
            if me.z[p(1, i)] < intensityThreshold {
                if !inSilenceInterval {
                    addBoundary = true;
                    inSilenceInterval = true;
                    label = soundingLabel;
                }
            } else {
                if inSilenceInterval {
                    addBoundary = true;
                    inSilenceInterval = false;
                    label = silenceLabel;
                }
            }
            if addBoundary {
                let time = fma((i - 1) as f64, me.dx, me.x1);
                IntervalTier_addBoundaryUnsorted(it, iinterval, time, label)?;
                iinterval += 1;
            }
        }
        label = if inSilenceInterval { silenceLabel } else { soundingLabel };
        TextInterval_setText(&mut it.intervals.at[u(iinterval)], label)?;
        it.intervals.at.sort_by(|a, b| a.xmin.total_cmp(&b.xmin));
        if minSoundingDuration > 0.0 {
            IntervalTier_cutIntervals_minimumDuration(it, soundingLabel, minSoundingDuration);
            IntervalTier_combineIntervalsOnLabelMatch(it, silenceLabel);
        }
        if minSilenceDuration > 0.0 {
            IntervalTier_cutIntervals_minimumDuration(it, silenceLabel, minSilenceDuration);
            IntervalTier_combineIntervalsOnLabelMatch(it, soundingLabel);
        }
        Ok(thee)
    })().context(|| format!("{}: TextGrid not created.", messageName(me)))
}
pub fn IntensityTier_to_Intensity(me: &IntensityTier, dt: f64) -> R<Intensity> {
    (|| -> R<Intensity> {
        let nt = Melder_ifloor((me.xmax - me.xmin) / dt)?;
        let t1 = 0.5 * dt;
        let mut thee = Intensity_create(me.xmin, me.xmax, nt, dt, t1)?;
        for i in 1..=nt {
            let time = fma((i - 1) as f64, dt, t1);
            thee.z[p(1, i)] = RealTier_getValueAtTime(me, time);
        }
        Ok(thee)
    })().context(|| format!("{}: Intensity not created.", messageName(me)))
}
pub fn IntensityTier_to_TextGrid_detectSilences(me: &IntensityTier, dt: f64, silenceThreshold_dB: f64, minSilenceDuration: f64, minSoundingDuration: f64, silenceLabel: &str, soundingLabel: &str) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let intensity = IntensityTier_to_Intensity(me, dt)?;
        let thee = Intensity_to_TextGrid_detectSilences(&intensity, silenceThreshold_dB, minSilenceDuration, minSoundingDuration, silenceLabel, soundingLabel)?;
        Ok(thee)
    })().context(|| format!("{}: TextGrid not created.", messageName(me)))
}
