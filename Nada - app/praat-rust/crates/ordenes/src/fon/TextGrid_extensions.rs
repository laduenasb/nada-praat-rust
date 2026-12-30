// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/TextGrid_extensions.cpp (David Weenink), sin los lectores de corpus.
use super::*;
pub fn IntervalTier_setLaterEndTime(me: &mut IntervalTier, xmax: f64, mark: &str) -> R<()> {
    (|| -> R<()> {
        if xmax <= me.xmax {
            return Ok(());
        }
        if true {
            let interval = TextInterval_create(me.intervals.at.last_mut().unwrap().xmax, xmax, mark)?;
            me.intervals.add_to_sorted_set(interval, |t| t.xmin);
        } else {
            me.intervals.at.last_mut().unwrap().xmax = xmax;
        }
        me.xmax = xmax;
        Ok(())
    })().context(|| "Larger end time of IntervalTier not set.".into())
}
pub fn IntervalTier_setEarlierStartTime(me: &mut IntervalTier, xmin: f64, mark: &str) -> R<()> {
    (|| -> R<()> {
        if xmin >= me.xmin {
            return Ok(());
        }
        let ti = &mut me.intervals.at[u(1)];
        if true {
            let interval = TextInterval_create(xmin, ti.xmin, mark)?;
            me.intervals.add_to_sorted_set(interval, |t| t.xmin);
        } else {
            ti.xmin = xmin;
        }
        me.xmin = xmin;
        Ok(())
    })().context(|| "Earlier start time of IntervalTier not set.".into())
}
pub fn TextTier_setLaterEndTime(me: &mut TextTier, xmax: f64, mark: &str) -> R<()> {
    (|| -> R<()> {
        if xmax <= me.xmax {
            return Ok(());
        }
        if true {
            let textpoint = TextPoint_create(me.xmax, mark)?;
            me.points.add_to_sorted_set(textpoint, |t| t.number);
        }
        me.xmax = xmax;
        Ok(())
    })().context(|| "Larger end time of TextTier not set.".into())
}
pub fn TextTier_setEarlierStartTime(me: &mut TextTier, xmin: f64, mark: &str) -> R<()> {
    (|| -> R<()> {
        if xmin >= me.xmin {
            return Ok(());
        }
        if true {
            let textpoint = TextPoint_create(me.xmin, mark)?;
            me.points.add_to_sorted_set(textpoint, |t| t.number);
        }
        me.xmin = xmin;
        Ok(())
    })().context(|| "Earlier start time of TextTier not set.".into())
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_setEarlierStartTime(me: &mut TextGrid, xmin: f64, intervalMark: &str, pointMark: &str) -> R<()> {
    (|| -> R<()> {
        if xmin >= me.xmin {
            return Ok(());
        }
        for tierNumber in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
            let tier = &mut *me.tiers.as_mut().unwrap().items[u(tierNumber)];
            if isa(tier, "IntervalTier") {
                IntervalTier_setEarlierStartTime(tier.as_any_mut().downcast_mut::<IntervalTier>().unwrap(), xmin, intervalMark)?;
            } else {
                TextTier_setEarlierStartTime(tier.as_any_mut().downcast_mut::<TextTier>().unwrap(), xmin, pointMark)?;
            }
        }
        me.xmin = xmin;
        Ok(())
    })().context(|| "Earlier start time of TextGrid not set.".into())
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_setLaterEndTime(me: &mut TextGrid, xmax: f64, intervalMark: &str, pointMark: &str) -> R<()> {
    (|| -> R<()> {
        if xmax <= me.xmax {
            return Ok(());
        }
        for tierNumber in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
            let tier = &mut *me.tiers.as_mut().unwrap().items[u(tierNumber)];
            if isa(tier, "IntervalTier") {
                IntervalTier_setLaterEndTime(tier.as_any_mut().downcast_mut::<IntervalTier>().unwrap(), xmax, intervalMark)?;
            } else {
                TextTier_setLaterEndTime(tier.as_any_mut().downcast_mut::<TextTier>().unwrap(), xmax, pointMark)?;
            }
        }
        me.xmax = xmax;
        Ok(())
    })().context(|| "Larger end time of TextGrid not set.".into())
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_extendTime(me: &mut TextGrid, mut extra_time: f64, position: i64) -> R<()> {
    let mut thee: TextGrid = Default::default();
    (|| -> R<()> {
        let mut xmax = me.xmax;
        let mut xmin = me.xmin;
        let at_end = (position == 0);
        if extra_time == 0.0 {
            return Ok(());
        }
        extra_time = fabs(extra_time);
        thee = copia(me);
        if at_end {
            xmax += extra_time;
        } else {
            xmin -= extra_time;
        }
        for i in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
            let anyTier = &mut *me.tiers.as_mut().unwrap().items[u(i)];
            let mut tmin = funcion(anyTier).xmin;
            let mut tmax = funcion(anyTier).xmax;
            if at_end {
                funcion_mut(anyTier).xmax = xmax;
                tmin = tmax;
                tmax = xmax;
            } else {
                funcion_mut(anyTier).xmin = xmin;
                tmax = tmin;
                tmin = xmin;
            }
            if isa(anyTier, "IntervalTier") {
                let tier = anyTier.as_any_mut().downcast_mut::<IntervalTier>().unwrap();
                let interval = TextInterval_create(tmin, tmax, "")?;
                tier.intervals.add_to_sorted_set(interval, |t| t.xmin);
            }
        }
        me.xmin = xmin;
        me.xmax = xmax;
        Ok(())
    })().context(|| format!("{}: time not extended.", messageName(me)))
}
pub fn TextGrid_setTierName(me: &mut TextGrid, itier: i64, newName: &str) -> R<()> {
    (|| -> R<()> {
        if !(itier >= 1 && itier <= me.tiers.as_ref().unwrap().items.len() as i64) { return throw(format!("The tier number ({}) should not be larger than the number of tiers ({}).", itier, me.tiers.as_ref().unwrap().items.len() as i64)); }
        me.tiers.as_mut().unwrap().items[u(itier)].thing_mut().name = Some(newName.to_string());
        Ok(())
    })().context(|| format!("{}: tier name not set.", messageName(me)))
}
pub fn IntervalTier_cutInterval(me: &mut IntervalTier, index: i64, extend_option: i64) {
    let size_pre = me.intervals.at.len() as i64;
    if size_pre == 1 || index > size_pre || index < 1 {
        return;
    }
    let mut ti = &mut me.intervals.at[u(index)];
    let xmin = ti.xmin;
    let xmax = ti.xmax;
    me.intervals.at.remove(u(index));
    if index == 1 {
        ti = &mut me.intervals.at[u(index)];
        ti.xmin = xmin;
    } else if index == size_pre {
        ti = me.intervals.at.last_mut().unwrap();
        ti.xmax = xmax;
    } else {
        if extend_option == 0 {
            ti = &mut me.intervals.at[u(index - 1)];
            ti.xmax = xmax;
        } else {
            ti = &mut me.intervals.at[u(index)];
            ti.xmin = xmin;
        }
    }
}
pub fn IntervalTier_removeBoundariesBetweenIdenticallyLabeledIntervals(me: &mut IntervalTier, label: &str) -> R<()> {
    (|| -> R<()> {
        for iinterval in (1 + 1..=me.intervals.at.len() as i64).rev() {
            let thisInterval = &me.intervals.at[u(iinterval)];
            if s(&thisInterval.text) == label {
                let previousInterval = &mut me.intervals.at[u(iinterval - 1)];
                if s(&previousInterval.text) == label {
                    previousInterval.text = Default::default();
                    IntervalTier_removeLeftBoundary(me, iinterval)?;
                }
            }
        }
        Ok(())
    })().context(|| format!("{}: boundaries not removed.", messageName(me)))
}
pub fn IntervalTier_cutIntervals_minimumDuration(me: &mut IntervalTier, label: &str, minimumDuration: f64) {
    let mut iinterval = 1;
    while iinterval <= me.intervals.at.len() as i64 {
        let interval = &me.intervals.at[u(iinterval)];
        if (false || (interval.text.is_some() && s(&interval.text) == label)) && interval.xmax - interval.xmin < minimumDuration {
            IntervalTier_cutInterval(me, iinterval, 0);
        } else {
            iinterval += 1;
        }
    }
}
pub fn IntervalTier_combineIntervalsOnLabelMatch(me: &mut IntervalTier, label: &str) {
    let mut iinterval = 1;
    while iinterval < me.intervals.at.len() as i64 {
        let thisInterval = &me.intervals.at[u(iinterval)];
        let nextInterval = &me.intervals.at[u(iinterval + 1)];
        if (false || (thisInterval.text.is_some() && s(&thisInterval.text) == label)) && s(&thisInterval.text) == s(&nextInterval.text) {
            IntervalTier_cutInterval(me, iinterval, 1);
        } else {
            iinterval += 1;
        }
    }
}
// REVISAR: instrucción: esperaba ( y hay: offset ; autovector < conststring32 > labels = newvectorzero < conststring32 > ( nlabels; nombre labels
pub fn IntervalTier_changeLabels(me: &mut IntervalTier, mut from: i64, mut to: i64, search: &str, replace: &str, use_regexp: bool, nmatches: &mut i64, nstringmatches: &mut i64) -> R<()> {
    (|| -> R<()> {
        if from == 0 {
            from = 1;
        }
        if to == 0 {
            to = me.intervals.at.len() as i64;
        }
        if !(to >= from && from >= 1 && to <= me.intervals.at.len() as i64) { return throw("Incorrect specification of where to act."); }
        if (use_regexp && car(search, 0) == '\0') { return throw("The regex search string cannot be empty.\nYou may search for an empty string with the expression \"^$\""); }
        let offset = from - 1;
        let nlabels = to - offset;
        let mut labels: Vec<Option<String>> = vec![None; nlabels as usize];
        for i in from..=to {
            let interval = &mut me.intervals.at[u(i)];
            labels[u(i - offset)] = interval.text.clone();
        }
        let newLabels = cambia_etiquetas(&labels, search, replace, nmatches, nstringmatches, use_regexp)?;
        for i in from..=to {
            let interval = &mut me.intervals.at[u(i)];
            interval.text = newLabels[u(i - offset)].clone();
        }
        Ok(())
    })().context(|| format!("{}: labels not changed.", messageName(me)))
}
// REVISAR: instrucción: esperaba ( y hay: offset ; autovector < conststring32 > marks = newvectorzero < conststring32 > ( nmarks; nombre marks
pub fn TextTier_changeLabels(me: &mut TextTier, mut from: i64, mut to: i64, search: &str, replace: &str, use_regexp: bool, nmatches: &mut i64, nstringmatches: &mut i64) -> R<()> {
    (|| -> R<()> {
        if from == 0 {
            from = 1;
        }
        if to == 0 {
            to = me.points.at.len() as i64;
        }
        if !(to >= from && from >= 1 && to <= me.points.at.len() as i64) { return throw("Incorrect specification of where to act."); }
        if (use_regexp && car(search, 0) == '\0') { return throw("The regex search string cannot be empty.\nTo search for an empty string, use the expression \"^$\" instead."); }
        let offset = from - 1;
        let nmarks = to - offset;
        let mut marks: Vec<Option<String>> = vec![None; nmarks as usize];
        for i in from..=to {
            let point = &mut me.points.at[u(i)];
            marks[u(i - offset)] = point.mark.clone();
        }
        let newMarks = cambia_etiquetas(&marks, search, replace, nmatches, nstringmatches, use_regexp)?;
        for i in from..=to {
            let point = &mut me.points.at[u(i)];
            point.mark = newMarks[u(i - offset)].clone();
        }
        Ok(())
    })().context(|| format!("{}: no labels changed.", messageName(me)))
}
pub fn IntervalTier_addInterval_force(me: &mut IntervalTier, tmin: f64, tmax: f64, newLabel: &str) -> R<()> {
    if !(tmin >= me.xmin && tmax <= me.xmax) { return throw("The interval should not be outside the domain."); }
    if !(tmin < tmax) { return throw("The start time of the interval should be smaller than the end time."); }
    let oldSize = me.intervals.at.len() as i64;
    let mut ileft = IntervalTier_timeToIndex(me, tmin);
    let leftInterval = &mut me.intervals.at[u(ileft)];
    let leftText = s(&leftInterval.text);
    let leftxmin = leftInterval.xmin;
    let leftxmax = leftInterval.xmax;
    if Melder_cmp(leftText, newLabel) as i64 != 0 {
        if tmin > leftxmin {
            let mut newInterval = TextInterval_create(tmin, leftxmax, leftText)?;
            leftInterval.xmax = tmin;
            me.intervals.add_to_sorted_set(newInterval, |t| t.xmin);
            ileft += 1;
        } else if tmax == leftxmax {
            TextInterval_setText(leftInterval, newLabel)?;
            return Ok(());
        }
    }
    let iright = IntervalTier_timeToHighIndex(me, tmax);
    let rightInterval = &mut me.intervals.at[u(iright)];
    let rightText = s(&rightInterval.text);
    let rightxmin = rightInterval.xmin;
    let rightxmax = rightInterval.xmax;
    if Melder_cmp(rightText, newLabel) as i64 != 0 {
        if tmax < rightxmax {
            let newInterval = TextInterval_create(rightxmin, tmax, rightText)?;
            rightInterval.xmin = tmax;
            me.intervals.add_to_sorted_set(newInterval, |t| t.xmin);
        }
    }
    for ipos in ileft..=iright {
        TextInterval_setText(&mut me.intervals.at[u(ipos)], newLabel)?;
    }
    IntervalTier_removeBoundariesBetweenIdenticallyLabeledIntervals(me, newLabel)?;
    Ok(())
}
pub fn TextGrid_addInterval_force(me: &mut TextGrid, tmin: f64, tmax: f64, tierNumber: i64, newLabel: &str) -> R<()> {
    let intervalTier = TextGrid_intervalTier_mut(me, tierNumber)?;
    IntervalTier_addInterval_force(intervalTier, tmin, tmax, newLabel)?;
    Ok(())
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_changeLabels(me: &mut TextGrid, tier: i64, from: i64, to: i64, search: &str, replace: &str, use_regexp: bool, nmatches: &mut i64, nstringmatches: &mut i64) -> R<()> {
    (|| -> R<()> {
        let ntiers = me.tiers.as_ref().unwrap().items.len() as i64;
        if !(tier > 0 && tier <= ntiers) { return throw(format!("The tier number ({}) should not be larger than the number of tiers ({}).", tier, ntiers)); }
        if (use_regexp && car(search, 0) == '\0') { return throw("The regex search string should not be empty.\nTo search for an empty string, use the expression \"^$\""); }
        let anyTier = &mut *me.tiers.as_mut().unwrap().items[u(tier)];
        if isa(anyTier, "IntervalTier") {
            IntervalTier_changeLabels(anyTier.as_any_mut().downcast_mut().unwrap(), from, to, search, replace, use_regexp, nmatches, nstringmatches)?;
        } else {
            TextTier_changeLabels(anyTier.as_any_mut().downcast_mut().unwrap(), from, to, search, replace, use_regexp, nmatches, nstringmatches)?;
        }
        Ok(())
    })().context(|| format!("{}: labels not changed.", messageName(me)))
}
pub fn IntervalTier_checkStartAndEndTime(me: &IntervalTier) -> R<()> {
    let first = &me.intervals.at[u(1)];
    if !(me.xmin == first.xmin) { return throw(": start time of first interval doesn't match start time of the tier."); }
    let last = &me.intervals.at[u(me.intervals.at.len() as i64)];
    if !(me.xmax == last.xmax) { return throw(": end time of last interval doesn't match end time of the tier."); }
    Ok(())
}
pub fn IntervalTiers_append_inplace(me: &mut IntervalTier, thee: &IntervalTier, preserveTimes: bool) -> R<()> {
    (|| -> R<()> {
        IntervalTier_checkStartAndEndTime(me)?;
        IntervalTier_checkStartAndEndTime(thee)?;
        let time_shift = me.xmax - thee.xmin;
        let mut xmax_previous = me.xmax;
        if preserveTimes && me.xmax < thee.xmin {
            let connection = TextInterval_create(me.xmax, thee.xmin, "")?;
            xmax_previous = thee.xmin;
            me.intervals.add_to_sorted_set(connection, |t| t.xmin);
        }
        for iint in 1..=thee.intervals.at.len() as i64 {
            let mut ti = copia(&thee.intervals.at[u(iint)]);
            if preserveTimes {
                me.intervals.add_to_sorted_set(ti, |t| t.xmin);
            } else {
                let xmin = xmax_previous;
                let xmax = ti.xmax + time_shift;
                if xmin < xmax {
                    ti.xmin = xmin;
                    ti.xmax = xmax;
                    me.intervals.add_to_sorted_set(ti, |t| t.xmin);
                    xmax_previous = xmax;
                }
            }
        }
        me.xmax = if preserveTimes { thee.xmax } else { xmax_previous };
        Ok(())
    })().context(|| "IntervalTiers not appended.".into())
}
pub fn TextTiers_append_inplace(me: &mut TextTier, thee: &TextTier, preserveTimes: bool) -> R<()> {
    (|| -> R<()> {
        for iint in 1..=thee.points.at.len() as i64 {
            let mut tp = copia(&thee.points.at[u(iint)]);
            if !preserveTimes {
                tp.number += me.xmax - thee.xmin;
            }
            me.points.add_to_sorted_set(tp, |t| t.number);
        }
        me.xmax = if preserveTimes { thee.xmax } else { me.xmax + (thee.xmax - thee.xmin) };
        Ok(())
    })().context(|| "TextTiers not appended.".into())
}
pub fn TextGrid_checkStartAndEndTimesOfTiers(me: &TextGrid) -> R<()> {
    for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
        let tier = &*me.tiers.as_ref().unwrap().items[u(itier)];
        if !(funcion(tier).xmin == me.xmin) { return throw(format!(": the start time of tier {} does not match the start time of its TextGrid.", itier)); }
        if !(funcion(tier).xmax == me.xmax) { return throw(format!(": the end time of tier {} does not match the end time of its TextGrid.", itier)); }
    }
    Ok(())
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier; nombre classTextTier
pub fn TextGrids_append_inplace(me: &mut TextGrid, thee: &TextGrid, preserveTimes: bool) -> R<()> {
    (|| -> R<()> {
        if !(me.tiers.as_ref().unwrap().items.len() as i64 == thee.tiers.as_ref().unwrap().items.len() as i64) { return throw("The numbers of tiers should be equal."); }
        if (preserveTimes && thee.xmin < me.xmax) { return throw("The start time of the second TextGrid can't be earlier than the end time of the first one if you want to preserve times."); }
        TextGrid_checkStartAndEndTimesOfTiers(me)?;
        TextGrid_checkStartAndEndTimesOfTiers(thee)?;
        let xmax = if preserveTimes { thee.xmax } else { me.xmax + (thee.xmax - thee.xmin) };
        for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
            let myTier = &mut *me.tiers.as_mut().unwrap().items[u(itier)];
            let thyTier = &*thee.tiers.as_ref().unwrap().items[u(itier)];
            if isa(myTier, "IntervalTier") && isa(thyTier, "IntervalTier") {
                let myIntervalTier: &mut IntervalTier = myTier.as_any_mut().downcast_mut().unwrap();
                let thyIntervalTier: &IntervalTier = thyTier.as_any().downcast_ref().unwrap();
                IntervalTiers_append_inplace(myIntervalTier, thyIntervalTier, preserveTimes)?;
                myIntervalTier.xmax = xmax;
                let lastInterval = myIntervalTier.intervals.at.last_mut().unwrap();
                lastInterval.xmax = xmax;
            } else if isa(myTier, "TextTier") && isa(thyTier, "TextTier") {
                let myTextTier: &mut TextTier = myTier.as_any_mut().downcast_mut().unwrap();
                let thyTextTier: &TextTier = thyTier.as_any().downcast_ref().unwrap();
                TextTiers_append_inplace(myTextTier, thyTextTier, preserveTimes)?;
                myTextTier.xmax = xmax;
            } else {
                return throw(format!("Tier {} in the second TextGrid is of a different type than tier {} in the first TextGrid.", itier, itier));
            }
        }
        me.xmax = xmax;
        Ok(())
    })().context(|| "TextGrids not appended.".into())
}
// REVISAR: campo o:OrderedOf.at; campo o:OrderedOf.size; función Function_shiftXBy
pub fn TextGrids_to_TextGrid_appendContinuous(me: &[&TextGrid], preserveTimes: bool) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let mut thee = copia(me[u(1)]);
        for igrid in 2..=me.len() as i64 {
            TextGrids_append_inplace(&mut thee, me[u(igrid)], preserveTimes)?;
        }
        if !preserveTimes {
            { let a = -thee.xmin; Function_shiftXBy(&mut thee, a) };
        }
        Ok(thee)
    })().context(|| "No aligned TextGrid created from Collection.".into())
}
pub fn TextGrid_getTotalDurationOfIntervalsWhere(me: &TextGrid, tierNumber: i64, which: kMelder_string, criterion: &str) -> R<f64> {
    (|| -> R<f64> {
        let mut totalDuration = Largo::from(0.0);
        let tier = &TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        for iinterval in 1..=tier.intervals.at.len() as i64 {
            let interval = &tier.intervals.at[u(iinterval)];
            if Melder_stringMatchesCriterion(s(&interval.text), which, criterion, true)? {
                totalDuration += Largo::from(interval.xmax - interval.xmin);
            }
        }
        Ok(totalDuration.f64())
    })().context(|| format!("{}: interval durations not counted.", messageName(me)))
}

