// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_and_TextGrid_extensions.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn Sound_to_IntervalTier_highMidLowIntervals(me: &Sound, min: f64, max: f64) -> R<IntervalTier> {
    (|| -> R<IntervalTier> {
        let mut thee = IntervalTier_create(me.xmin, me.xmax)?;
        let mut startTime = me.xmin;
        let mut endTime = me.xmax;
        let mut firstInterval = true;
        let z = me.z.row(1);
        let mut level = (if z[u(1)] > max { 1 } else { if z[u(1)] < min { -1 } else { 0 } });
        for isamp in 2..=z.len() as i64 {
            let leveli = (if z[u(isamp)] > max { 1 } else { if z[u(isamp)] < min { -1 } else { 0 } });
            if leveli == level {
                continue;
            }
            endTime = fma(((isamp - 1) as f64 - 0.5), me.dx, me.x1);
            let label = (if level == 1 { "High" } else { if level == -1 { "Low" } else { "Mid" } });
            if firstInterval {
                let interval = &mut thee.intervals.at[u(1)];
                interval.xmax = endTime;
                let firstLabel = Some(label.to_string());
                interval.text = firstLabel.clone();
                firstInterval = false;
            } else {
                let mut interval = TextInterval_create(startTime, endTime, label)?;
                inserta_tramo(&mut thee, interval);
            }
            startTime = endTime;
            level = leveli;
        }
        let last_label = (if level == 1 { "High" } else { if level == -1 { "Low" } else { "Mid" } });
        let interval = TextInterval_create(startTime, me.xmax, last_label)?;
        inserta_tramo(&mut thee, interval);
        Ok(thee)
    })().context(|| format!("{}: no IntervalTier with High/Mid/Low intervals created.", messageName(me)))
}
pub fn Sound_to_TextGrid_highMidLowIntervals(me: &Sound, min: f64, max: f64) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let mut thee = TextGrid_createWithoutTiers(me.xmin, me.xmax)?;
        let intervals = Sound_to_IntervalTier_highMidLowIntervals(me, min, max)?;
        thee.tiers.as_mut().unwrap().items.push(Box::new(intervals));
        Ok(thee)
    })().context(|| format!("{}: no TextGrid with High/Mid/Low intervals created.", messageName(me)))
}
pub fn Sound_IntervalTier_cutPartsMatchingLabel(me: &Sound, thee: &IntervalTier, match_: &str) -> R<Sound> {
    (|| -> R<Sound> {
        let mut ixmin = 0;
        let mut ixmax = 0;
        let mut numberOfSamples = 0;
        let mut previous_ixmax = 0;
        let mut xmin = me.xmin;
        for iint in 1..=thee.intervals.at.len() as i64 {
            let interval = &thee.intervals.at[u(iint)];
            if !(s(&interval.text) == match_) {
                numberOfSamples += Sampled_getWindowSamples(me, interval.xmin, interval.xmax, &mut ixmin, &mut ixmax);
                if ixmin == previous_ixmax {
                    numberOfSamples -= 1;
                }
                previous_ixmax = ixmax;
            } else {
                if iint == 1 {
                    xmin = interval.xmax;
                }
            }
        }
        let mut him = Sound_create(me.ny, xmin, fma(numberOfSamples as f64, me.dx, xmin), numberOfSamples, me.dx, fma(0.5, me.dx, xmin))?;
        numberOfSamples = 0;
        previous_ixmax = 0;
        for iint in 1..=thee.intervals.at.len() as i64 {
            let interval = &thee.intervals.at[u(iint)];
            if !(s(&interval.text) == match_) {
                Sampled_getWindowSamples(me, interval.xmin, interval.xmax, &mut ixmin, &mut ixmax);
                if ixmin == previous_ixmax {
                    ixmin += 1;
                }
                previous_ixmax = ixmax;
                let numberOfSamplesToCopy = ixmax - ixmin + 1;
                for i in 1..=me.ny { for j in 0..numberOfSamplesToCopy { him.z[p(i, numberOfSamples + 1 + j)] = me.z[p(i, ixmin + j)] } }
                numberOfSamples += numberOfSamplesToCopy;
            }
        }
        Ok(him)
    })().context(|| format!("{}: intervals not trimmed.", messageName(me)))
}
pub fn Sound_to_TextGrid_detectSilences(me: &Sound, minPitch: f64, timeStep: f64, silenceThreshold: f64, minSilenceDuration: f64, minSoundingDuration: f64, silentLabel: &str, soundingLabel: &str) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let subtractMeanPressure = true;
        let filtered = Sound_filter_passHannBand(me, 80.0, 8000.0, 80.0)?;
        let thee = Sound_to_Intensity(&filtered, minPitch, timeStep, subtractMeanPressure)?;
        let him = Intensity_to_TextGrid_detectSilences(&thee, silenceThreshold, minSilenceDuration, minSoundingDuration, silentLabel, soundingLabel)?;
        Ok(him)
    })().context(|| format!("{}: no TextGrid with silences created.", messageName(me)))
}
