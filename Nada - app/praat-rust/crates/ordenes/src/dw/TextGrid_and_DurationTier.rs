// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/TextGrid_and_DurationTier.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn IntervalTier_DurationTier_scaleTimes(me: &mut IntervalTier, thee: &DurationTier) -> R<()> {
    if !(me.xmin == thee.xmin && me.xmax == thee.xmax) { return throw("The domains of the IntervalTier and the DurationTier should be equal."); }
    let xmax_new = me.xmin + RealTier_getArea(thee, me.xmin, me.xmax);
    let t0 = me.xmin;
    for i in 1..=me.intervals.at.len() as i64 {
        let segment = &mut me.intervals.at[u(i)];
        let xmin = RealTier_getArea(thee, t0, segment.xmin);
        let xmax = RealTier_getArea(thee, t0, segment.xmax);
        segment.xmin = t0 + xmin;
        segment.xmax = t0 + xmax;
    }
    me.xmax = xmax_new;
    Ok(())
}
pub fn TextTier_DurationTier_scaleTimes(me: &mut TextTier, thee: &DurationTier) -> R<()> {
    if !(me.xmin == thee.xmin && me.xmax == thee.xmax) { return throw("The domains of the TextTier and the DurationTier should be equal."); }
    let xmax_new = me.xmin + RealTier_getArea(thee, me.xmin, me.xmax);
    let t0 = me.xmin;
    for ipoint in 1..=me.points.at.len() as i64 {
        let point = &mut me.points.at[u(ipoint)];
        let time = RealTier_getArea(thee, t0, point.number);
        point.number = time;
    }
    me.xmax = xmax_new;
    Ok(())
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_DurationTier_scaleTimes(me: &TextGrid, thee: &DurationTier) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        if !(me.xmin == thee.xmin && me.xmax == thee.xmax) { return throw("The domains of the TextGrid and the DurationTier should be equal."); }
        let xmax_new = me.xmin + RealTier_getArea(thee, me.xmin, me.xmax);
        let mut him = copia(me);
        let numberOfTiers = me.tiers.as_ref().unwrap().items.len() as i64;
        for itier in 1..=numberOfTiers {
            let x = &mut *him.tiers.as_mut().unwrap().items[u(itier)];
            if isa(x, "IntervalTier") { IntervalTier_DurationTier_scaleTimes(x.as_any_mut().downcast_mut().unwrap(), thee)?; }
            else { TextTier_DurationTier_scaleTimes(x.as_any_mut().downcast_mut().unwrap(), thee)?; }
        }
        him.xmax = xmax_new;
        Ok(him)
    })().context(|| format!("{}: no time-scaled TextGrid created.", messageName(me)))
}
pub fn TextGrid_to_DurationTier(me: &TextGrid, tierNumber: i64, timeScalefactor: f64, leftTransitionDuration: f64, rightTransitionDuration: f64, which: kMelder_string, criterion: &str) -> R<DurationTier> {
    (|| -> R<DurationTier> {
        let mut him = DurationTier_create(me.xmin, me.xmax)?;
        let tier = &TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        for i in 1..=tier.intervals.at.len() as i64 {
            let segment = &tier.intervals.at[u(i)];
            if Melder_stringMatchesCriterion(s(&segment.text), which, criterion, true)? {
                let xmin = segment.xmin;
                let xmax = segment.xmax;
                RealTier_addPoint(&mut him, xmin, 1.0)?;
                RealTier_addPoint(&mut him, xmin + leftTransitionDuration, timeScalefactor)?;
                RealTier_addPoint(&mut him, xmax - rightTransitionDuration, timeScalefactor)?;
                RealTier_addPoint(&mut him, xmax, 1.0)?;
            }
        }
        let index = tier.intervals.at.len() as i64;
        if index == 0 {
            RealTier_addPoint(&mut him, me.xmin, 1.0)?;
        }
        Ok(him)
    })().context(|| format!("{}:cannot create DurationTier.", messageName(me)))
}
