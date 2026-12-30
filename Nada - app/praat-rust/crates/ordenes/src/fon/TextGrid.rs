// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/TextGrid.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn TextPoint_create(time: f64, mark: &str) -> R<TextPoint> {
    (|| -> R<TextPoint> {
        let mut me = TextPoint::default();
        me.number = time;
        me.mark = Some(mark.to_string());
        Ok(me)
    })().context(|| "Text point not created.".into())
}
pub fn TextPoint_setText(me: &mut TextPoint, text: &str) -> R<()> {
    (|| -> R<()> {
        me.mark = Some(text.to_string());
        Ok(())
    })().context(|| format!("{}: text not set.", messageName(me)))
}
pub fn TextInterval_create(tmin: f64, tmax: f64, text: &str) -> R<TextInterval> {
    (|| -> R<TextInterval> {
        let mut me = TextInterval::default();
        me.xmin = tmin;
        me.xmax = tmax;
        me.text = Some(text.to_string());
        Ok(me)
    })().context(|| "Text interval not created.".into())
}
pub fn TextInterval_setText(me: &mut TextInterval, text: &str) -> R<()> {
    (|| -> R<()> {
        me.text = Some(text.to_string());
        Ok(())
    })().context(|| "Text interval: text not set.".into())
}
pub fn TextTier_create(tmin: f64, tmax: f64) -> R<TextTier> {
    (|| -> R<TextTier> {
        let mut me = TextTier::default();
        me.xmin = tmin;
        me.xmax = tmax;
        Ok(me)
    })().context(|| "Point tier not created.".into())
}
pub fn TextTier_addPoint(me: &mut TextTier, time: f64, mark: &str) -> R<()> {
    (|| -> R<()> {
        let point = TextPoint_create(time, mark)?;
        agrega(&mut me.points, point);
        Ok(())
    })().context(|| "Point tier: point not added.".into())
}
pub fn IntervalTier_create_raw(tmin: f64, tmax: f64) -> R<IntervalTier> {
    (|| -> R<IntervalTier> {
        let mut me = IntervalTier::default();
        me.xmin = tmin;
        me.xmax = tmax;
        Ok(me)
    })().context(|| "Interval tier without intervals not created.".into())
}
pub fn IntervalTier_addInterval_raw(me: &mut IntervalTier, tmin: f64, tmax: f64, text: &str) -> R<()> {
    (|| -> R<()> {
        let interval = TextInterval_create(tmin, tmax, text)?;
        Melder_clipRight(&mut me.xmin, tmin);
        Melder_clipLeft(tmax, &mut me.xmax);
        agrega(&mut me.intervals, interval);
        Ok(())
    })().context(|| "Interval could not be added to tier.".into())
}
pub fn IntervalTier_haveAtLeastOneInterval(me: &mut IntervalTier) -> R<()> {
    (|| -> R<()> {
        if me.intervals.at.len() as i64 == 0 {
            let (a, b) = (me.xmin, me.xmax); IntervalTier_addInterval_raw(me, a, b, "")?;
        }
        Ok(())
    })().context(|| "Text interval not added to tier.".into())
}
pub fn IntervalTier_create(tmin: f64, tmax: f64) -> R<IntervalTier> {
    (|| -> R<IntervalTier> {
        let mut me = IntervalTier_create_raw(tmin, tmax)?;
        IntervalTier_haveAtLeastOneInterval(&mut me)?;
        Ok(me)
    })().context(|| "Interval tier not created.".into())
}
pub fn IntervalTier_timeToLowIndex(me: &IntervalTier, t: f64) -> i64 {
    let mut ileft = 1;
    let mut iright = me.intervals.at.len() as i64;
    if iright < 1 {
        return 0;
    }
    let leftInterval = &me.intervals.at[u(ileft)];
    if t < leftInterval.xmin {
        return 0;
    }
    let rightInterval = &me.intervals.at[u(iright)];
    if t >= rightInterval.xmax {
        return 0;
    }
    while ileft < iright {
        let imid = (ileft + iright) / 2;
        let midInterval = &me.intervals.at[u(imid)];
        if t >= midInterval.xmax {
            ileft = imid + 1;
        } else {
            iright = imid;
        }
    }
    ileft
}
pub fn IntervalTier_timeToIndex(me: &IntervalTier, t: f64) -> i64 {
    let mut ileft = 1;
    let mut iright = me.intervals.at.len() as i64;
    if iright < 1 {
        return 0;
    }
    let leftInterval = &me.intervals.at[u(ileft)];
    if t < leftInterval.xmin {
        return 0;
    }
    let rightInterval = &me.intervals.at[u(iright)];
    if t > rightInterval.xmax {
        return 0;
    }
    while ileft < iright {
        let imid = (ileft + iright) / 2;
        let midInterval = &me.intervals.at[u(imid)];
        if t >= midInterval.xmax {
            ileft = imid + 1;
        } else {
            iright = imid;
        }
    }
    ileft
}
pub fn IntervalTier_timeToHighIndex(me: &IntervalTier, t: f64) -> i64 {
    let mut ileft = 1;
    let mut iright = me.intervals.at.len() as i64;
    if iright < 1 {
        return 0;
    }
    let leftInterval = &me.intervals.at[u(ileft)];
    if t <= leftInterval.xmin {
        return 0;
    }
    let rightInterval = &me.intervals.at[u(iright)];
    if t > rightInterval.xmax {
        return 0;
    }
    while ileft < iright {
        let imid = (ileft + iright) / 2;
        let midInterval = &me.intervals.at[u(imid)];
        if t > midInterval.xmax {
            ileft = imid + 1;
        } else {
            iright = imid;
        }
    }
    ileft
}
pub fn IntervalTier_hasTime(me: &IntervalTier, t: f64) -> i64 {
    let mut ileft = 1;
    let mut iright = me.intervals.at.len() as i64;
    if iright < 1 {
        return 0;
    }
    let mut leftInterval = &me.intervals.at[u(ileft)];
    if t < leftInterval.xmin {
        return 0;
    }
    let rightInterval = &me.intervals.at[u(iright)];
    if t > rightInterval.xmax {
        return 0;
    }
    while ileft < iright {
        let imid = (ileft + iright) / 2;
        let midInterval = &me.intervals.at[u(imid)];
        if t >= midInterval.xmax {
            ileft = imid + 1;
        } else {
            iright = imid;
        }
    }
    leftInterval = &me.intervals.at[u(ileft)];
    if t == leftInterval.xmin || t == leftInterval.xmax {
        return ileft;
    }
    0
}
pub fn IntervalTier_hasBoundary(me: &IntervalTier, t: f64) -> i64 {
    let mut ileft = 2;
    let mut iright = me.intervals.at.len() as i64;
    if iright < 2 {
        return 0;
    }
    let mut leftInterval = &me.intervals.at[u(ileft)];
    if t < leftInterval.xmin {
        return 0;
    }
    let rightInterval = &me.intervals.at[u(iright)];
    if t >= rightInterval.xmax {
        return 0;
    }
    while ileft < iright {
        let imid = (ileft + iright) / 2;
        let midInterval = &me.intervals.at[u(imid)];
        if t >= midInterval.xmax {
            ileft = imid + 1;
        } else {
            iright = imid;
        }
    }
    leftInterval = &me.intervals.at[u(ileft)];
    if t == leftInterval.xmin {
        return ileft;
    }
    0
}
// REVISAR: función FunctionList_create
pub fn TextGrid_createWithoutTiers(tmin: f64, tmax: f64) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let mut me = TextGrid::default();
        me.tiers = Some(Default::default());
        me.xmin = tmin;
        me.xmax = tmax;
        Ok(me)
    })().context(|| "TextGrid not created.".into())
}
pub fn TextGrid_create(tmin: f64, tmax: f64, tierNames_string: &str, pointTiers_string: &str) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let tierNames = splitByWhitespace_STRVEC(tierNames_string);
        let pointTiers = splitByWhitespace_STRVEC(pointTiers_string);
        let mut me = TextGrid_createWithoutTiers(tmin, tmax)?;
        for itoken in 1..=tierNames.len() as i64 {
            let mut tier = IntervalTier_create(tmin, tmax)?;
            tier.name = Some(tierNames[u(itoken)].clone());
            me.tiers.as_mut().unwrap().items.push(Box::new(tier));
        }
        for itoken in 1..=pointTiers.len() as i64 {
            for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
                if pointTiers[u(itoken)] == s(&me.tiers.as_ref().unwrap().items[u(itier)].thing().name) {
                    let mut tier = TextTier_create(tmin, tmax)?;
                    tier.name = Some(pointTiers[u(itoken)].clone());
                    me.tiers.as_mut().unwrap().items[u(itier)] = Box::new(tier);
                }
            }
        }
        if me.tiers.as_ref().unwrap().items.len() as i64 == 0 {
            return throw("Cannot create a TextGrid without tiers. Supply at least one tier name.");
        }
        Ok(me)
    })().context(|| "TextGrid not created.".into())
}
pub fn TextGrid_checkSpecifiedTierNumberWithinRange(me: &TextGrid, tierNumber: i64) -> R<&dyn Data> {
    if tierNumber < 1 {
        return throw(format!("{}: the specified tier number is {}, but should be at least 1.", messageName(me), tierNumber));
    }
    if tierNumber > me.tiers.as_ref().unwrap().items.len() as i64 {
        return throw(format!("{}: the specified tier number ({}) exceeds my number of tiers ({}).", messageName(me), tierNumber, me.tiers.as_ref().unwrap().items.len() as i64));
    }
    Ok(&*me.tiers.as_ref().unwrap().items[u(tierNumber)])
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_checkSpecifiedTierIsIntervalTier(me: &TextGrid, tierNumber: i64) -> R<&IntervalTier> {
    let tier = TextGrid_checkSpecifiedTierNumberWithinRange(me, tierNumber)?;
    if !isa(tier, "IntervalTier") {
        return throw(format!("Tier {} is not an interval tier.", tierNumber));
    }
    Ok(tier.as_any().downcast_ref().unwrap())
}
// REVISAR: campo o:Function.classInfo; nombre classTextTier
pub fn TextGrid_checkSpecifiedTierIsPointTier(me: &TextGrid, tierNumber: i64) -> R<&TextTier> {
    let tier = TextGrid_checkSpecifiedTierNumberWithinRange(me, tierNumber)?;
    if !isa(tier, "TextTier") {
        return throw(format!("Tier {} is not a point tier.", tierNumber));
    }
    Ok(tier.as_any().downcast_ref().unwrap())
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_countLabels(me: &TextGrid, tierNumber: i64, text: &str) -> R<i64> {
    (|| -> R<i64> {
        let anyTier = TextGrid_checkSpecifiedTierNumberWithinRange(me, tierNumber)?;
        let mut count = 0;
        if let Some(tier) = anyTier.as_any().downcast_ref::<IntervalTier>() {
            for i in 1..=tier.intervals.at.len() as i64 {
                let segment = &tier.intervals.at[u(i)];
                if segment.text.is_some() && s(&segment.text) == text {
                    count += 1;
                }
            }
        } else {
            let tier = anyTier.as_any().downcast_ref::<TextTier>().unwrap();
            for i in 1..=tier.points.at.len() as i64 {
                let point = &tier.points.at[u(i)];
                if point.mark.is_some() && s(&point.mark) == text {
                    count += 1;
                }
            }
        }
        Ok(count)
    })().context(|| format!("{}: labels not counted.", messageName(me)))
}
pub fn TextGrid_countIntervalsWhere(me: &TextGrid, tierNumber: i64, which: kMelder_string, criterion: &str) -> R<i64> {
    (|| -> R<i64> {
        let mut count = 0;
        let tier = TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        for iinterval in 1..=tier.intervals.at.len() as i64 {
            let interval = &tier.intervals.at[u(iinterval)];
            if Melder_stringMatchesCriterion(s(&interval.text), which, criterion, true)? {
                count += 1;
            }
        }
        Ok(count)
    })().context(|| format!("{}: intervals not counted.", messageName(me)))
}
pub fn TextGrid_countPointsWhere(me: &TextGrid, tierNumber: i64, which: kMelder_string, criterion: &str) -> R<i64> {
    (|| -> R<i64> {
        let mut count = 0;
        let tier = TextGrid_checkSpecifiedTierIsPointTier(me, tierNumber)?;
        for ipoint in 1..=tier.points.at.len() as i64 {
            let point = &tier.points.at[u(ipoint)];
            if Melder_stringMatchesCriterion(s(&point.mark), which, criterion, true)? {
                count += 1;
            }
        }
        Ok(count)
    })().context(|| format!("{}: points not counted.", messageName(me)))
}
pub fn TextGrid_addTier_copy(me: &mut TextGrid, anyTier: &dyn Data) -> R<()> {
    (|| -> R<()> {
        let tier = anyTier.data_copy(); let (a, b) = (funcion(&*tier).xmin, funcion(&*tier).xmax);
        Melder_clipRight(&mut me.xmin, a);
        Melder_clipLeft(b, &mut me.xmax);
        me.tiers.as_mut().unwrap().items.push(tier);
        Ok(())
    })().context(|| format!("{}: tier not added.", messageName(me)))
}
pub fn TextGrid_addTier_move(me: &mut TextGrid, tier: Box<dyn Data>) -> R<()> {
    (|| -> R<()> {
        let (a, b) = (funcion(&*tier).xmin, funcion(&*tier).xmax);
        Melder_clipRight(&mut me.xmin, a);
        Melder_clipLeft(b, &mut me.xmax);
        me.tiers.as_mut().unwrap().items.push(tier);
        Ok(())
    })().context(|| format!("{}: tier not added.", messageName(me)))
}
// REVISAR: campo o:Function.classInfo; campo o:OrderedOf.at; campo o:OrderedOf.size; nombre classIntervalTier
pub fn TextGrids_merge(me: &[&TextGrid], equalizeDomains: bool) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        if (me.len() as i64) < 1 {
            return throw("Cannot merge zero TextGrid objects.");
        }
        let mut thee = copia(me[u(1)]);
        for igrid in 2..=me.len() as i64 {
            let grid = me[u(igrid)];
            let (xmin, xmax) = (thee.xmin, thee.xmax);
            for itier in 1..=grid.tiers.as_ref().unwrap().items.len() as i64 {
                TextGrid_addTier_copy(&mut thee, &*grid.tiers.as_ref().unwrap().items[u(itier)])?;
            }
        }
        if equalizeDomains {
            let (xmin, xmax) = (thee.xmin, thee.xmax);
            for itier in 1..=thee.tiers.as_ref().unwrap().items.len() as i64 {
                let anyTier = &mut *thee.tiers.as_mut().unwrap().items[u(itier)];
                if let Some(tier) = anyTier.as_any_mut().downcast_mut::<IntervalTier>() {
                    if tier.xmin > xmin {
                        let b = tier.xmin; IntervalTier_addInterval_raw(tier, xmin, b, "")?;
                    }
                    if tier.xmax < xmax {
                        let b = tier.xmax; IntervalTier_addInterval_raw(tier, b, xmax, "")?;
                    }
                }
                funcion_mut(anyTier).xmin = xmin;
                funcion_mut(anyTier).xmax = xmax;
            }
        }
        Ok(thee)
    })().context(|| "TextGrids not merged.".into())
}
// REVISAR: campo o:Function.classInfo; función Function_shiftXTo; nombre classIntervalTier
pub fn TextGrid_extractPart(me: &TextGrid, tmin: f64, tmax: f64, preserveTimes: bool) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let mut thee = copia(me);
        if tmax <= tmin {
            return Ok(thee);
        }
        if tmin >= me.xmax || tmax <= me.xmin {
            return throw(format!("Extraction range (from {} to {} seconds) does not overlap with the time domain of the TextGrid (from {} to {} seconds).", d(tmin), d(tmax), d(me.xmin), d(me.xmax)));
        }
        for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
            let anyTier = &mut *thee.tiers.as_mut().unwrap().items[u(itier)];
            if let Some(tier) = anyTier.as_any_mut().downcast_mut::<IntervalTier>() {
                for iinterval in (1..=tier.intervals.at.len() as i64).rev() {
                    let interval = &mut tier.intervals.at[u(iinterval)];
                    if interval.xmin >= tmax || interval.xmax <= tmin {
                        tier.intervals.at.remove(u(iinterval));
                    } else {
                        Melder_clipLeft(tmin, &mut interval.xmin);
                        Melder_clipRight(&mut interval.xmax, tmax);
                    }
                }
            } else {
                let textTier = anyTier.as_any_mut().downcast_mut::<TextTier>().unwrap();
                for ipoint in (1..=textTier.points.at.len() as i64).rev() {
                    let number = textTier.points.at[u(ipoint)].number;
                    if number < tmin || number > tmax {
                        textTier.points.at.remove(u(ipoint));
                    }
                }
            }
            funcion_mut(anyTier).xmin = tmin;
            funcion_mut(anyTier).xmax = tmax;
        }
        thee.xmin = tmin;
        thee.xmax = tmax;
        if !preserveTimes {
            Function_shiftXTo(&mut thee, tmin, 0.0);
        }
        Ok(thee)
    })().context(|| format!("{}: part not extracted.", messageName(me)))
}
pub fn PointProcess_upto_TextTier(me: &PointProcess, text: &str) -> R<TextTier> {
    (|| -> R<TextTier> {
        let mut thee = TextTier_create(me.xmin, me.xmax)?;
        for i in 1..=me.nt {
            TextTier_addPoint(&mut thee, me.t[u(i)], text)?;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to TextTier.", messageName(me)))
}
pub fn TextTier_getPoints(me: &TextTier, text: &str) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut thee = PointProcess_create(me.xmin, me.xmax, 10)?;
        for i in 1..=me.points.at.len() as i64 {
            let point = &me.points.at[u(i)];
            if true && car(text, 0) != '\0' {
                if point.mark.is_some() && text == s(&point.mark) {
                    PointProcess_addPoint(&mut thee, point.number)?;
                }
            } else {
                if point.mark.is_none() || car(s(&point.mark), 0) == '\0' {
                    PointProcess_addPoint(&mut thee, point.number)?;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: points not converted to PointProcess.", messageName(me)))
}
pub fn IntervalTier_getStartingPoints(me: &IntervalTier, text: &str) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut thee = PointProcess_create(me.xmin, me.xmax, 10)?;
        for i in 1..=me.intervals.at.len() as i64 {
            let interval = &me.intervals.at[u(i)];
            if true && car(text, 0) != '\0' {
                if interval.text.is_some() && text == s(&interval.text) {
                    PointProcess_addPoint(&mut thee, interval.xmin)?;
                }
            } else {
                if interval.text.is_none() || car(s(&interval.text), 0) == '\0' {
                    PointProcess_addPoint(&mut thee, interval.xmin)?;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: starting points not gotten.", messageName(me)))
}
pub fn IntervalTier_getEndPoints(me: &IntervalTier, text: &str) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut thee = PointProcess_create(me.xmin, me.xmax, 10)?;
        for i in 1..=me.intervals.at.len() as i64 {
            let interval = &me.intervals.at[u(i)];
            if true && car(text, 0) != '\0' {
                if interval.text.is_some() && text == s(&interval.text) {
                    PointProcess_addPoint(&mut thee, interval.xmax)?;
                }
            } else {
                if interval.text.is_none() || car(s(&interval.text), 0) == '\0' {
                    PointProcess_addPoint(&mut thee, interval.xmax)?;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: end points not gotten.", messageName(me)))
}
pub fn IntervalTier_getCentrePoints(me: &IntervalTier, text: &str) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut thee = PointProcess_create(me.xmin, me.xmax, 10)?;
        for i in 1..=me.intervals.at.len() as i64 {
            let interval = &me.intervals.at[u(i)];
            if true && car(text, 0) != '\0' {
                if interval.text.is_some() && text == s(&interval.text) {
                    PointProcess_addPoint(&mut thee, 0.5 * (interval.xmin + interval.xmax))?;
                }
            } else {
                if interval.text.is_none() || car(s(&interval.text), 0) == '\0' {
                    PointProcess_addPoint(&mut thee, 0.5 * (interval.xmin + interval.xmax))?;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: centre points not gotten.", messageName(me)))
}
pub fn TextGrid_getStartingPoints(me: &TextGrid, tierNumber: i64, which: kMelder_string, criterion: &str) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let tier = TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        let mut thee = PointProcess_create(me.xmin, me.xmax, 10)?;
        for iinterval in 1..=tier.intervals.at.len() as i64 {
            let interval = &tier.intervals.at[u(iinterval)];
            if Melder_stringMatchesCriterion(s(&interval.text), which, criterion, true)? {
                PointProcess_addPoint(&mut thee, interval.xmin)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: starting points not converted to PointProcess.", messageName(me)))
}
pub fn TextGrid_getEndPoints(me: &TextGrid, tierNumber: i64, which: kMelder_string, criterion: &str) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let tier = TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        let mut thee = PointProcess_create(me.xmin, me.xmax, 10)?;
        for iinterval in 1..=tier.intervals.at.len() as i64 {
            let interval = &tier.intervals.at[u(iinterval)];
            if Melder_stringMatchesCriterion(s(&interval.text), which, criterion, true)? {
                PointProcess_addPoint(&mut thee, interval.xmax)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: end points not converted to PointProcess.", messageName(me)))
}
pub fn TextGrid_getCentrePoints(me: &TextGrid, tierNumber: i64, which: kMelder_string, criterion: &str) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let tier = TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        let mut thee = PointProcess_create(me.xmin, me.xmax, 10)?;
        for iinterval in 1..=tier.intervals.at.len() as i64 {
            let interval = &tier.intervals.at[u(iinterval)];
            if Melder_stringMatchesCriterion(s(&interval.text), which, criterion, true)? {
                PointProcess_addPoint(&mut thee, 0.5 * (interval.xmin + interval.xmax))?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: centre points not converted to PointProcess.", messageName(me)))
}
pub fn TextGrid_getPoints(me: &TextGrid, tierNumber: i64, which: kMelder_string, criterion: &str) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let tier = TextGrid_checkSpecifiedTierIsPointTier(me, tierNumber)?;
        let mut thee = PointProcess_create(me.xmin, me.xmax, 10)?;
        for ipoint in 1..=tier.points.at.len() as i64 {
            let point = &tier.points.at[u(ipoint)];
            if Melder_stringMatchesCriterion(s(&point.mark), which, criterion, true)? {
                PointProcess_addPoint(&mut thee, point.number)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: points not converted to PointProcess.", messageName(me)))
}
pub fn TextGrid_getPoints_preceded(me: &TextGrid, tierNumber: i64, which: kMelder_string, criterion: &str, precededBy: kMelder_string, criterion_precededBy: &str) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let tier = TextGrid_checkSpecifiedTierIsPointTier(me, tierNumber)?;
        let mut thee = PointProcess_create(me.xmin, me.xmax, 10)?;
        for ipoint in 2..=tier.points.at.len() as i64 {
            let point = &tier.points.at[u(ipoint)];
            if Melder_stringMatchesCriterion(s(&point.mark), which, criterion, true)? {
                let preceding = &tier.points.at[u(ipoint - 1)];
                if Melder_stringMatchesCriterion(s(&preceding.mark), precededBy, criterion_precededBy, true)? {
                    PointProcess_addPoint(&mut thee, point.number)?;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: points not converted to PointProcess.", messageName(me)))
}
pub fn TextGrid_getPoints_followed(me: &TextGrid, tierNumber: i64, which: kMelder_string, criterion: &str, followedBy: kMelder_string, criterion_followedBy: &str) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let tier = TextGrid_checkSpecifiedTierIsPointTier(me, tierNumber)?;
        let mut thee = PointProcess_create(me.xmin, me.xmax, 10)?;
        for ipoint in 1..tier.points.at.len() as i64 {
            let point = &tier.points.at[u(ipoint)];
            if Melder_stringMatchesCriterion(s(&point.mark), which, criterion, true)? {
                let following = &tier.points.at[u(ipoint + 1)];
                if Melder_stringMatchesCriterion(s(&following.mark), followedBy, criterion_followedBy, true)? {
                    PointProcess_addPoint(&mut thee, point.number)?;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: points not converted to PointProcess.", messageName(me)))
}
pub fn IntervalTier_PointProcess_startToCentre(tier: &IntervalTier, point: &PointProcess, phase: f64) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut thee = PointProcess_create(tier.xmin, tier.xmax, 10)?;
        for i in 1..=point.nt {
            let t = point.t[u(i)];
            let index = IntervalTier_timeToLowIndex(tier, t);
            if index != 0 {
                let interval = &tier.intervals.at[u(index)];
                if interval.xmin == t {
                    PointProcess_addPoint(&mut thee, fma((1.0 - phase), interval.xmin, phase * interval.xmax))?;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{} & {}: starts of intervals not converted to PointProcess.", messageName(tier), messageName(point)))
}
pub fn IntervalTier_PointProcess_endToCentre(tier: &IntervalTier, point: &PointProcess, phase: f64) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut thee = PointProcess_create(tier.xmin, tier.xmax, 10)?;
        for i in 1..=point.nt {
            let t = point.t[u(i)];
            let index = IntervalTier_timeToHighIndex(tier, t);
            if index != 0 {
                let interval = &tier.intervals.at[u(index)];
                if interval.xmax == t {
                    PointProcess_addPoint(&mut thee, fma((1.0 - phase), interval.xmin, phase * interval.xmax))?;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{} & {}: ends of intervals not converted to PointProcess.", messageName(tier), messageName(point)))
}
pub fn IntervalTier_downto_TableOfReal(me: &IntervalTier, label: Option<&str>) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut n = 0;
        for i in 1..=me.intervals.at.len() as i64 {
            let interval = &me.intervals.at[u(i)];
            if label.is_none_or(|l| s(&interval.text) == l) {
                n += 1;
            }
        }
        let mut thee = TableOfReal_create(n, 3)?;
        TableOfReal_setColumnLabel(&mut thee, 1, "Start")?;
        TableOfReal_setColumnLabel(&mut thee, 2, "End")?;
        TableOfReal_setColumnLabel(&mut thee, 3, "Duration")?;
        n = 0;
        for i in 1..=me.intervals.at.len() as i64 {
            let interval = &me.intervals.at[u(i)];
            if label.is_none_or(|l| s(&interval.text) == l) {
                n += 1;
                TableOfReal_setRowLabel(&mut thee, n, if interval.text.is_some() { s(&interval.text) } else { "" })?;
                thee.data[p(n, 1)] = interval.xmin;
                thee.data[p(n, 2)] = interval.xmax;
                thee.data[p(n, 3)] = interval.xmax - interval.xmin;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to TableOfReal.", messageName(me)))
}
pub fn IntervalTier_downto_TableOfReal_any(me: &IntervalTier) -> R<TableOfReal> {
    Ok(IntervalTier_downto_TableOfReal(me, None)?)
}
pub fn TextTier_downto_TableOfReal(me: &TextTier, label: Option<&str>) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut n = 0;
        for i in 1..=me.points.at.len() as i64 {
            let point = &me.points.at[u(i)];
            if label.is_none_or(|l| s(&point.mark) == l) {
                n += 1;
            }
        }
        let mut thee = TableOfReal_create(n, 1)?;
        TableOfReal_setColumnLabel(&mut thee, 1, "Time")?;
        n = 0;
        for i in 1..=me.points.at.len() as i64 {
            let point = &me.points.at[u(i)];
            if label.is_none_or(|l| s(&point.mark) == l) {
                n += 1;
                TableOfReal_setRowLabel(&mut thee, n, if point.mark.is_some() { s(&point.mark) } else { "" })?;
                thee.data[p(n, 1)] = point.number;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to TableOfReal.", messageName(me)))
}
pub fn TextTier_downto_TableOfReal_any(me: &TextTier) -> R<TableOfReal> {
    Ok(TextTier_downto_TableOfReal(me, None)?)
}
pub fn PointProcess_to_TextGrid_vuv(me: &PointProcess, maxT: f64, meanT: f64) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let mut thee = TextGrid_create(me.xmin, me.xmax, "vuv", "")?;
        let tier = thee.intervalo_mut(1);
        tier.intervals.at.remove(u(1));
        let mut ipointright = 0;
        let mut beginVoiceless = me.xmin;
        let mut endVoiceless = 0.0;
        let halfMeanT = 0.5 * meanT;
        let mut ipointleft = 1;
        while ipointleft <= me.nt {
            endVoiceless = me.t[u(ipointleft)] - halfMeanT;
            if endVoiceless <= beginVoiceless {
                endVoiceless = beginVoiceless;
            } else {
                IntervalTier_addInterval_raw(tier, beginVoiceless, endVoiceless, "U")?;
            }
            ipointright = ipointleft + 1;
            while ipointright <= me.nt {
                if me.t[u(ipointright)] - me.t[u(ipointright - 1)] > maxT {
                    break;
                }
                ipointright += 1;
            }
            ipointright -= 1;
            beginVoiceless = me.t[u(ipointright)] + halfMeanT;
            if beginVoiceless > me.xmax {
                beginVoiceless = me.xmax;
            }
            IntervalTier_addInterval_raw(tier, endVoiceless, beginVoiceless, "V")?;
            ipointleft = ipointright + 1;
        }
        endVoiceless = me.xmax;
        if endVoiceless > beginVoiceless {
            IntervalTier_addInterval_raw(tier, beginVoiceless, endVoiceless, "U")?;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to TextGrid (vuv).", messageName(me)))
}
pub fn TextInterval_labelLength(me: &TextInterval) -> i64 {
    Melder_length(s(&me.text))
}
pub fn TextPoint_labelLength(me: &TextPoint) -> i64 {
    Melder_length(s(&me.mark))
}
pub fn IntervalTier_maximumLabelLength(me: &IntervalTier) -> i64 {
    let mut maximum = 0;
    for iinterval in 1..=me.intervals.at.len() as i64 {
        let length = TextInterval_labelLength(&me.intervals.at[u(iinterval)]);
        if length > maximum {
            maximum = length;
        }
    }
    maximum
}
pub fn TextTier_maximumLabelLength(me: &TextTier) -> i64 {
    let mut maximum = 0;
    for ipoint in 1..=me.points.at.len() as i64 {
        let length = TextPoint_labelLength(&me.points.at[u(ipoint)]);
        if length > maximum {
            maximum = length;
        }
    }
    maximum
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_maximumLabelLength(me: &TextGrid) -> i64 {
    let mut maximum = 0;
    for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
        let anyTier = &*me.tiers.as_ref().unwrap().items[u(itier)];
        let length = if isa(anyTier, "IntervalTier") { IntervalTier_maximumLabelLength(anyTier.as_any().downcast_ref().unwrap()) } else { TextTier_maximumLabelLength(anyTier.as_any().downcast_ref().unwrap()) };
        if length > maximum {
            maximum = length;
        }
    }
    maximum
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_convertToBackslashTrigraphs(me: &mut TextGrid) -> R<()> {
    for anyTier in me.tiers.as_mut().unwrap().items.iter_mut() {
        if let Some(tier) = anyTier.as_any_mut().downcast_mut::<IntervalTier>() { for x in tier.intervals.at.iter_mut() { a_trigrafos(&mut x.text) } }
        else if let Some(tier) = anyTier.as_any_mut().downcast_mut::<TextTier>() { for x in tier.points.at.iter_mut() { a_trigrafos(&mut x.mark) } }
    }
    Ok(())
}
// REVISAR: campo o:Function.classInfo; función str32cpy; nombre classIntervalTier
pub fn TextGrid_convertToUnicode(me: &mut TextGrid) -> R<()> {
    for anyTier in me.tiers.as_mut().unwrap().items.iter_mut() {
        if let Some(tier) = anyTier.as_any_mut().downcast_mut::<IntervalTier>() { for x in tier.intervals.at.iter_mut() { a_unicode(&mut x.text) } }
        else if let Some(tier) = anyTier.as_any_mut().downcast_mut::<TextTier>() { for x in tier.points.at.iter_mut() { a_unicode(&mut x.mark) } }
    }
    Ok(())
}
pub fn TextInterval_removeText(me: &mut TextInterval) {
    me.text = Default::default();
}
pub fn TextPoint_removeText(me: &mut TextPoint) {
    me.mark = Default::default();
}
pub fn IntervalTier_removeText(me: &mut IntervalTier) {
    let numberOfIntervals = me.intervals.at.len() as i64;
    for iinterval in 1..=numberOfIntervals {
        TextInterval_removeText(&mut me.intervals.at[u(iinterval)]);
    }
}
pub fn TextTier_removeText(me: &mut TextTier) {
    let numberOfPoints = me.points.at.len() as i64;
    for ipoint in 1..=numberOfPoints {
        TextPoint_removeText(&mut me.points.at[u(ipoint)]);
    }
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_insertBoundary(me: &mut TextGrid, tierNumber: i64, t: f64) -> R<()> {
    (|| -> R<()> {
        let anyTier = TextGrid_checkSpecifiedTierNumberWithinRange(me, tierNumber)?;
        if !isa(anyTier, "IntervalTier") {
            return throw(format!("Cannot add a boundary on tier {}, because that tier is not an interval tier.", tierNumber));
        }
        let intervalTier = me.intervalo_mut(tierNumber);
        if IntervalTier_hasTime(intervalTier, t) != 0 {
            return throw(format!("Cannot add a boundary at {} seconds, because there is already a boundary there.", ftoa::fixed(t, 6)));
        }
        let intervalNumber = IntervalTier_timeToIndex(intervalTier, t);
        if intervalNumber == 0 {
            return throw(format!("Cannot add a boundary at {} seconds, because this is outside the time domain of the intervals.", ftoa::fixed(t, 6)));
        }
        let interval = &mut intervalTier.intervals.at[u(intervalNumber)];
        let newInterval = TextInterval_create(t, interval.xmax, "")?;
        interval.xmax = t;
        agrega(&mut intervalTier.intervals, newInterval);
        Ok(())
    })().context(|| format!("{}: boundary not inserted.", messageName(me)))
}
pub fn IntervalTier_removeLeftBoundary(me: &mut IntervalTier, intervalNumber: i64) -> R<()> {
    (|| -> R<()> {
        let (a, b) = me.intervals.at.split_at_mut(u(intervalNumber));
        let (left, right) = (&mut a[u(intervalNumber - 1)], &b[0]);
        left.xmax = right.xmax;
        if right.text.is_none() {} else if left.text.is_none() {
            TextInterval_setText(left, s(&right.text))?;
        } else {
            TextInterval_setText(left, &format!("{}{}", s(&left.text), s(&right.text)))?;
        }
        me.intervals.at.remove(u(intervalNumber));
        Ok(())
    })().context(|| format!("{}: left boundary not removed.", messageName(me)))
}
pub fn TextGrid_removeBoundaryAtTime(me: &mut TextGrid, tierNumber: i64, t: f64) -> R<()> {
    (|| -> R<()> {
        let intervalTier = TextGrid_intervalTier_mut(me, tierNumber)?;
        if !(IntervalTier_hasTime(intervalTier, t) != 0) {
            return throw(format!("There is no boundary at {} seconds.", d(t)));
        }
        let intervalNumber = IntervalTier_timeToIndex(intervalTier, t);
        if intervalNumber == 0 {
            return throw(format!("The time of {} seconds is outside the time domain of the intervals.", d(t)));
        }
        if intervalNumber == 1 {
            return throw(format!("The time of {} seconds is at the left edge of the tier.", d(t)));
        }
        IntervalTier_removeLeftBoundary(intervalTier, intervalNumber)?;
        Ok(())
    })().context(|| format!("{}: boundary not removed.", messageName(me)))
}
pub fn IntervalTier_moveLeftBoundary(me: &mut IntervalTier, intervalNumber: i64, newTime: f64) -> R<()> {
    (|| -> R<()> {
        if !(intervalNumber >= 1 && intervalNumber <= me.intervals.at.len() as i64) { return throw(format!("The interval number ({} is out of the valid range (1 ..{}).", intervalNumber, me.intervals.at.len() as i64)); }
        if !(newTime < me.intervals.at[u(intervalNumber)].xmax) { return throw(format!("Cannot move boundary forward from {} to {} seconds, because that would be past the end of the current interval ({} seconds).", d(me.intervals.at[u(intervalNumber)].xmin), d(newTime), d(me.intervals.at[u(intervalNumber)].xmax))); }
        if !(intervalNumber > 1) { return throw(format!("Trying to change the end of the previous interval ({}), but there is no previous interval.", intervalNumber - 1)); }
        if !(newTime > me.intervals.at[u(intervalNumber - 1)].xmin) { return throw(format!("Cannot move boundary back from {} to {} seconds, because that would be past the start of the previous interval ({} seconds).", d(me.intervals.at[u(intervalNumber)].xmin), d(newTime), d(me.intervals.at[u(intervalNumber - 1)].xmin))); }
        me.intervals.at[u(intervalNumber)].xmin = newTime;
        me.intervals.at[u(intervalNumber - 1)].xmax = me.intervals.at[u(intervalNumber)].xmin;
        Ok(())
    })().context(|| format!("{}: left boundary not moved.", messageName(me)))
}
pub fn IntervalTier_moveRightBoundary(me: &mut IntervalTier, intervalNumber: i64, newTime: f64) -> R<()> {
    (|| -> R<()> {
        if !(intervalNumber >= 1 && intervalNumber <= me.intervals.at.len() as i64) { return throw(format!("The interval number ({} is out of the valid range (1 ..{}).", intervalNumber, me.intervals.at.len() as i64)); }
        if !(newTime > me.intervals.at[u(intervalNumber)].xmin) { return throw(format!("Cannot move boundary back from {} to {} seconds, because that would be past the start of the current interval ({} seconds).", d(me.intervals.at[u(intervalNumber)].xmax), d(newTime), d(me.intervals.at[u(intervalNumber)].xmin))); }
        if !(intervalNumber < me.intervals.at.len() as i64) { return throw(format!("Trying to change the start of the next interval ({}), but there is no next interval.", intervalNumber + 1)); }
        if !(newTime < me.intervals.at[u(intervalNumber + 1)].xmax) { return throw(format!("Cannot move boundary forward from {} to {} seconds, because that would be past the end of the next interval ({} seconds).", d(me.intervals.at[u(intervalNumber)].xmax), d(newTime), d(me.intervals.at[u(intervalNumber + 1)].xmax))); }
        me.intervals.at[u(intervalNumber)].xmax = newTime;
        me.intervals.at[u(intervalNumber + 1)].xmin = me.intervals.at[u(intervalNumber)].xmax;
        Ok(())
    })().context(|| format!("{}: right boundary not moved.", messageName(me)))
}
pub fn TextGrid_setIntervalText(me: &mut TextGrid, tierNumber: i64, intervalNumber: i64, text: &str) -> R<()> {
    (|| -> R<()> {
        let intervalTier = TextGrid_intervalTier_mut(me, tierNumber)?;
        if intervalNumber < 1 || intervalNumber > intervalTier.intervals.at.len() as i64 {
            return throw(format!("Interval {} does not exist on tier {}.", intervalNumber, tierNumber));
        }
        let interval = &mut intervalTier.intervals.at[u(intervalNumber)];
        TextInterval_setText(interval, text)?;
        Ok(())
    })().context(|| format!("{}: interval text not set.", messageName(me)))
}
pub fn TextGrid_insertPoint(me: &mut TextGrid, tierNumber: i64, time: f64, mark: &str) -> R<()> {
    (|| -> R<()> {
        let textTier = TextGrid_pointTier_mut(me, tierNumber)?;
        if AnyTier_hasPoint(&*textTier, time) != 0 {
            return throw(format!("There is already a point at {} seconds.", d(time)));
        }
        let newPoint = TextPoint_create(time, mark)?;
        agrega(&mut textTier.points, newPoint);
        Ok(())
    })().context(|| format!("{}: point not inserted.", messageName(me)))
}
pub fn TextTier_removePoint(me: &mut TextTier, ipoint: i64) {
    me.points.at.remove(u(ipoint));
}
pub fn TextTier_removePoints(me: &mut TextTier, which: kMelder_string, criterion: &str) -> R<()> {
    for i in (0 + 1..=me.points.at.len() as i64).rev() {
        if Melder_stringMatchesCriterion(s(&me.points.at[u(i)].mark), which, criterion, true)? {
            me.points.at.remove(u(i));
        }
    }
    Ok(())
}
pub fn TextGrid_removePoints(me: &mut TextGrid, tierNumber: i64, which: kMelder_string, criterion: &str) -> R<()> {
    (|| -> R<()> {
        let tier = TextGrid_pointTier_mut(me, tierNumber)?;
        TextTier_removePoints(tier, which, criterion)?;
        Ok(())
    })().context(|| format!("{}: points not removed.", messageName(me)))
}
pub fn TextGrid_setPointText(me: &mut TextGrid, tierNumber: i64, pointNumber: i64, text: &str) -> R<()> {
    (|| -> R<()> {
        let textTier = TextGrid_pointTier_mut(me, tierNumber)?;
        if pointNumber < 1 || pointNumber > textTier.points.at.len() as i64 {
            return throw(format!("Point {} does not exist on tier {}.", pointNumber, tierNumber));
        }
        let point = &mut textTier.points.at[u(pointNumber)];
        TextPoint_setText(point, text)?;
        Ok(())
    })().context(|| format!("{}: point text not set.", messageName(me)))
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_downto_Table(me: &TextGrid, includeLineNumbers: bool, timeDecimals: i64, includeTierNames: bool, includeEmptyIntervals: bool) -> R<Table> {
    let mut numberOfRows = 0;
    for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
        let anyTier = &*me.tiers.as_ref().unwrap().items[u(itier)];
        if let Some(tier) = anyTier.as_any().downcast_ref::<IntervalTier>() {
            if includeEmptyIntervals {
                numberOfRows += tier.intervals.at.len() as i64;
            } else {
                for iinterval in 1..=tier.intervals.at.len() as i64 {
                    let interval = & tier.intervals.at[u(iinterval)];
                    if interval.text.is_some() && car(s(&interval.text), 0) != '\0' {
                        numberOfRows += 1;
                    }
                }
            }
        } else {
            let tier = anyTier.as_any().downcast_ref::<TextTier>().unwrap();
            numberOfRows += tier.points.at.len() as i64;
        }
    }
    let mut thee = Table_createWithoutColumnNames(numberOfRows, 3 + includeLineNumbers as i64 + includeTierNames as i64)?;
    let mut icol = 0;
    if includeLineNumbers {
        Table_renameColumn_e(&mut thee, { icol += 1; icol }, "line")?;
    }
    Table_renameColumn_e(&mut thee, { icol += 1; icol }, "tmin")?;
    let tmin_columnNumber = icol;
    if includeTierNames {
        Table_renameColumn_e(&mut thee, { icol += 1; icol }, "tier")?;
    }
    Table_renameColumn_e(&mut thee, { icol += 1; icol }, "text")?;
    Table_renameColumn_e(&mut thee, { icol += 1; icol }, "tmax")?;
    let tmax_columnNumber = icol;
    let mut irow = 0;
    for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
        let anyTier = &*me.tiers.as_ref().unwrap().items[u(itier)];
        if let Some(tier) = anyTier.as_any().downcast_ref::<IntervalTier>() {
            for iinterval in 1..=tier.intervals.at.len() as i64 {
                let interval = &tier.intervals.at[u(iinterval)];
                if includeEmptyIntervals || (interval.text.is_some() && car(s(&interval.text), 0) != '\0') {
                    irow += 1;
                    icol = 0;
                    if includeLineNumbers {
                        Table_setNumericValue(&mut thee, irow, { icol += 1; icol }, irow as f64)?;
                    }
                    Table_setStringValue(&mut thee, irow, { icol += 1; icol }, &ftoa::fixed(interval.xmin, timeDecimals))?;
                    if includeTierNames {
                        Table_setStringValue(&mut thee, irow, { icol += 1; icol }, s(&tier.name))?;
                    }
                    Table_setStringValue(&mut thee, irow, { icol += 1; icol }, s(&interval.text))?;
                    Table_setStringValue(&mut thee, irow, { icol += 1; icol }, &ftoa::fixed(interval.xmax, timeDecimals))?;
                }
            }
        } else {
            let tier = anyTier.as_any().downcast_ref::<TextTier>().unwrap();
            for ipoint in 1..=tier.points.at.len() as i64 {
                let point = &tier.points.at[u(ipoint)];
                irow += 1;
                icol = 0;
                if includeLineNumbers {
                    Table_setNumericValue(&mut thee, irow, { icol += 1; icol }, irow as f64)?;
                }
                Table_setStringValue(&mut thee, irow, { icol += 1; icol }, &ftoa::fixed(point.number, timeDecimals))?;
                if includeTierNames {
                    Table_setStringValue(&mut thee, irow, { icol += 1; icol }, s(&tier.name))?;
                }
                Table_setStringValue(&mut thee, irow, { icol += 1; icol }, s(&point.mark))?;
                Table_setStringValue(&mut thee, irow, { icol += 1; icol }, &ftoa::fixed(point.number, timeDecimals))?;
            }
        }
    }
    Table_sortRows_a(&mut thee, &[tmin_columnNumber, tmax_columnNumber]);
    Ok(thee)
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_tabulateOccurrences(me: &TextGrid, searchTiers: &[f64], which: kMelder_string, criterion: &str, caseSensitive: bool) -> R<Table> {
    let timeDecimals = 6;
    let mut numberOfRows = 0;
    for itier in 1..=searchTiers.len() as i64 {
        let mut tierNumber = Melder_iround(searchTiers[u(itier)])?;
        if !(tierNumber > 0 && tierNumber <= me.tiers.as_ref().unwrap().items.len() as i64) { return throw("Tier number out of range."); }
        let anyTier = &*me.tiers.as_ref().unwrap().items[u(tierNumber)];
        if let Some(tier) = anyTier.as_any().downcast_ref::<IntervalTier>() {
            for iinterval in 1..=tier.intervals.at.len() as i64 {
                let interval = & tier.intervals.at[u(iinterval)];
                if Melder_stringMatchesCriterion(s(&interval.text), which, criterion, caseSensitive)? {
                    numberOfRows += 1;
                }
            }
        } else {
            let tier = anyTier.as_any().downcast_ref::<TextTier>().unwrap();
            for ipoint in 1..=tier.points.at.len() as i64 {
                let point = & tier.points.at[u(ipoint)];
                if Melder_stringMatchesCriterion(s(&point.mark), which, criterion, caseSensitive)? {
                    numberOfRows += 1;
                }
            }
        }
    }
    let mut thee = Table_createWithColumnNames(numberOfRows, &["time".to_string(), "tier".to_string(), "text".to_string()])?;
    let time_columnNumber = 1;
    let tier_columnNumber = 2;
    let text_columnNumber = 3;
    let mut rowNumber = 0;
    for itier in 1..=searchTiers.len() as i64 {
        let tierNumber = Melder_iround(searchTiers[u(itier)])?;
        let anyTier = &*me.tiers.as_ref().unwrap().items[u(tierNumber)];
        if let Some(tier) = anyTier.as_any().downcast_ref::<IntervalTier>() {
            for iinterval in 1..=tier.intervals.at.len() as i64 {
                let interval = &tier.intervals.at[u(iinterval)];
                if Melder_stringMatchesCriterion(s(&interval.text), which, criterion, caseSensitive)? {
                    rowNumber += 1;
                    let mut time = 0.5 * (interval.xmin + interval.xmax);
                    Table_setStringValue(&mut thee, rowNumber, time_columnNumber, &ftoa::fixed(time, timeDecimals))?;
                    Table_setStringValue(&mut thee, rowNumber, tier_columnNumber, s(&tier.name))?;
                    Table_setStringValue(&mut thee, rowNumber, text_columnNumber, s(&interval.text))?;
                }
            }
        } else {
            let tier = anyTier.as_any().downcast_ref::<TextTier>().unwrap();
            for ipoint in 1..=tier.points.at.len() as i64 {
                let point = &tier.points.at[u(ipoint)];
                if Melder_stringMatchesCriterion(s(&point.mark), which, criterion, caseSensitive)? {
                    rowNumber += 1;
                    let time = point.number;
                    Table_setStringValue(&mut thee, rowNumber, time_columnNumber, &ftoa::fixed(time, timeDecimals))?;
                    Table_setStringValue(&mut thee, rowNumber, tier_columnNumber, s(&tier.name))?;
                    Table_setStringValue(&mut thee, rowNumber, text_columnNumber, s(&point.mark))?;
                }
            }
        }
    }
    Table_sortRows_a(&mut thee, &[time_columnNumber]);
    Ok(thee)
}
pub fn TextGrid_list(me: &TextGrid, includeLineNumbers: bool, timeDecimals: i64, includeTierNames: bool, includeEmptyIntervals: bool) -> R<()> {
    (|| -> R<()> {
        let table = TextGrid_downto_Table(me, includeLineNumbers, timeDecimals, includeTierNames, includeEmptyIntervals)?;
        Table_list(&table, false);
        Ok(())
    })().context(|| format!("{}: not listed.", messageName(me)))
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_correctRoundingErrors(me: &mut TextGrid) -> R<()> {
    let (me_xmin, me_xmax) = (me.xmin, me.xmax);
    for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
        let anyTier = &mut *me.tiers.as_mut().unwrap().items[u(itier)];
        if let Some(tier) = anyTier.as_any_mut().downcast_mut::<IntervalTier>() {
            tier.intervals.at[u(1)].xmin = me_xmin;
            if !(tier.intervals.at[u(1)].xmin < tier.intervals.at[u(1)].xmax) { return throw(format!("Interval 1 of tier {} has an empty time domain, running from {} to {} seconds.", itier, d(tier.intervals.at[u(1)].xmin), d(tier.intervals.at[u(1)].xmax))); }
            for iinterval in 1..tier.intervals.at.len() as i64 {
                tier.intervals.at[u(iinterval + 1)].xmin = tier.intervals.at[u(iinterval)].xmax;
                if !(tier.intervals.at[u(iinterval + 1)].xmin < tier.intervals.at[u(iinterval + 1)].xmax) { return throw(format!("Interval {} of tier {} has an empty time domain, running from {} to {} seconds.", iinterval + 1, itier, d(tier.intervals.at[u(1)].xmin), d(tier.intervals.at[u(1)].xmax))); }
            }
            tier.intervals.at.last_mut().unwrap().xmax = me_xmax;
        }
        funcion_mut(anyTier).xmin = me_xmin;
        funcion_mut(anyTier).xmax = me_xmax;
    }
    Ok(())
}
// REVISAR: función TextGrids_to_TextGrid_appendContinuous
pub fn TextGrids_concatenate(me: &[&TextGrid]) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let mut thee = TextGrids_to_TextGrid_appendContinuous(me, false)?;
        TextGrid_correctRoundingErrors(&mut thee)?;
        Ok(thee)
    })().context(|| "TextGrids not concatenated.".into())
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_checkInvariants_e(me: &TextGrid, includeWeakInvariants: bool) -> R<()> {
    if !(me.xmax > me.xmin) { return throw(format!("The end time of the TextGrid should be greater than its start time ({} seconds), but is {} seconds instead.", d(me.xmin), d(me.xmax))); }
    for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
        let anyTier = &*me.tiers.as_ref().unwrap().items[u(itier)];
        if !(funcion(anyTier).xmax > funcion(anyTier).xmin) { return throw(format!("The end time of tier {} should be greater than its start time ({} seconds), but is {} seconds instead.", itier, d(funcion(anyTier).xmin), d(funcion(anyTier).xmax))); }
        if includeWeakInvariants {
            if !(funcion(anyTier).xmin == me.xmin) { return throw(format!("The start time of tier {} should equal the start time of the TextGrid ({} seconds), but is {} seconds instead.", itier, d(me.xmin), d(funcion(anyTier).xmin))); }
            if !(funcion(anyTier).xmax == me.xmax) { return throw(format!("The end time of tier {} should equal the end time of the TextGrid ({} seconds), but is {} seconds instead.", itier, d(me.xmax), d(funcion(anyTier).xmax))); }
        }
        if let Some(tier) = anyTier.as_any().downcast_ref::<IntervalTier>() {
            if !(tier.intervals.at.len() as i64 >= 1) { return throw(format!("Tier {} should contain at least 1 interval, but it contains none.", itier)); }
            if includeWeakInvariants {
                let firstInterval = &tier.intervals.at[u(1)];
                if !(firstInterval.xmin == me.xmin) { return throw(format!("The start time of the first interval of tier {} should equal the start time of the TextGrid ({} seconds), but is {} seconds instead.", itier, d(me.xmin), d(firstInterval.xmin))); }
                let lastInterval = &tier.intervals.at[u(tier.intervals.at.len() as i64)];
                if !(lastInterval.xmax == me.xmax) { return throw(format!("The end time of the last interval of tier {} should equal the end time of the TextGrid ({} seconds), but is {} seconds instead.", itier, d(me.xmax), d(lastInterval.xmax))); }
            }
            for iinterval in 1..=tier.intervals.at.len() as i64 {
                let interval = &tier.intervals.at[u(iinterval)];
                if !(interval.xmax > interval.xmin) { return throw(format!("The end time of interval {} of tier {} should be greater than its start time ({} seconds), but is {} seconds instead.", iinterval, itier, d(interval.xmin), d(interval.xmax))); }
            }
            for iinterval in 2..=tier.intervals.at.len() as i64 {
                let previousInterval = &tier.intervals.at[u(iinterval - 1)];
                let currentInterval = &tier.intervals.at[u(iinterval)];
                if !(currentInterval.xmin == previousInterval.xmax) { return throw(format!("The start time of interval {} of tier {} should equal the end time of interval {} ({} seconds), but is {} seconds instead.", iinterval, itier, iinterval - 1, d(previousInterval.xmax), d(currentInterval.xmin))); }
            }
        } else {
            let tier = anyTier.as_any().downcast_ref::<TextTier>().unwrap();
            if includeWeakInvariants {
                for ipoint in 1..=tier.points.at.len() as i64 {
                    let point = &tier.points.at[u(ipoint)];
                    if !(point.number >= me.xmin) { return throw(format!("The time of point {} of tier {} should lie within the time domain of the TextGrid ({} .. {} seconds), but is {} seconds instead.", ipoint, itier, d(me.xmin), d(me.xmax), d(point.number))); }
                }
            }
            for ipoint in 2..=tier.points.at.len() as i64 {
                let previousPoint = &tier.points.at[u(ipoint - 1)];
                let currentPoint = &tier.points.at[u(ipoint)];
                if !(currentPoint.number > previousPoint.number) { return throw(format!("The time of point {} of tier {} should be greater than the time of point {} ({} seconds), but is {} seconds instead.", ipoint, itier, ipoint - 1, d(previousPoint.number), d(currentPoint.number))); }
            }
        }
    }
    Ok(())
}
// REVISAR: campo o:Function.classInfo; nombre classIntervalTier
pub fn TextGrid_scaleTimes_e(me: &mut TextGrid, xminfrom: f64, xmaxfrom: f64, xminto: f64, xmaxto: f64) -> R<()> {
    (|| -> R<()> {
        if !(xminfrom >= me.xmin) { return throw("xminfrom should not be less than the start time of the TextGrid."); }
        if !(xmaxfrom > xminfrom) { return throw("xmaxfrom should be greater than xminfrom."); }
        if !(xmaxfrom <= me.xmax) { return throw("xmaxfrom should not be greater than the end time of the TextGrid."); }
        if !(xminto >= me.xmin) { return throw("xminto should not be less than the start time of the TextGrid."); }
        if !(xmaxto > xminto) { return throw("xmaxto should be greater than xminto."); }
        if !(xmaxto <= me.xmax) { return throw("xmaxto should not be greater than the end time of the TextGrid."); }
        TextGrid_checkInvariants_e(me, true)?;
        if xminto == xminfrom && xmaxto == xmaxfrom {
            return Ok(());
        }
        if xminto < xminfrom {
            for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
                let anyTier = &mut *me.tiers.as_mut().unwrap().items[u(itier)];
                if let Some(tier) = anyTier.as_any_mut().downcast_mut::<IntervalTier>() {
                    for iinterval in 2..=tier.intervals.at.len() as i64 {
                        if tier.intervals.at[u(iinterval)].xmin > xminfrom {
                            let mut xmin = tier.intervals.at[u(iinterval)].xmin;
                            NUMscale(&mut xmin, xminfrom, xmaxfrom, xminto, xmaxto);
                            if xmin > tier.intervals.at[u(iinterval - 1)].xmax {
                                break;
                            }
                            return throw(format!("Cannot move boundary from {} seconds to {} seconds, because a boundary at {} is in the way.", d(tier.intervals.at[u(iinterval)].xmin), d(xmin), d(tier.intervals.at[u(iinterval - 1)].xmax)));
                        }
                    }
                } else {
                    let tier = anyTier.as_any_mut().downcast_mut::<TextTier>().unwrap();
                    for ipoint in 2..=tier.points.at.len() as i64 {
                        if tier.points.at[u(itier)].number > xminfrom {
                            let mut time = tier.points.at[u(itier)].number;
                            NUMscale(&mut time, xminfrom, xmaxfrom, xminto, xmaxto);
                            if time > tier.points.at[u(ipoint - 1)].number {
                                break;
                            }
                            return throw(format!("Cannot move &mut tier.points.at[u(itier)] from {} seconds to {} seconds, because a &mut tier.points.at[u(itier)] at {} is in the way.", d(tier.points.at[u(itier)].number), d(time), d(tier.points.at[u(ipoint - 1)].number)));
                        }
                    }
                }
            }
        }
        if xmaxto > xmaxfrom {
            for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
                let anyTier = &mut *me.tiers.as_mut().unwrap().items[u(itier)];
                if let Some(tier) = anyTier.as_any_mut().downcast_mut::<IntervalTier>() {
                    for iinterval in (1..=tier.intervals.at.len() as i64 - 1).rev() {
                        if tier.intervals.at[u(iinterval)].xmax < xmaxfrom {
                            let mut xmax = tier.intervals.at[u(iinterval)].xmax;
                            NUMscale(&mut xmax, xminfrom, xmaxfrom, xminto, xmaxto);
                            if xmax < tier.intervals.at[u(iinterval + 1)].xmin {
                                break;
                            }
                            return throw(format!("Cannot move boundary from {} seconds to {} seconds, because a boundary at {} is in the way.", d(tier.intervals.at[u(iinterval)].xmax), d(xmax), d(tier.intervals.at[u(iinterval + 1)].xmin)));
                        }
                    }
                } else {
                    let tier = anyTier.as_any_mut().downcast_mut::<TextTier>().unwrap();
                    for ipoint in (1..=tier.points.at.len() as i64 - 1).rev() {
                        if tier.points.at[u(itier)].number < xmaxfrom {
                            let mut time = tier.points.at[u(itier)].number;
                            NUMscale(&mut time, xminfrom, xmaxfrom, xminto, xmaxto);
                            if time < tier.points.at[u(ipoint + 1)].number {
                                break;
                            }
                            return throw(format!("Cannot move &mut tier.points.at[u(itier)] from {} seconds to {} seconds, because a &mut tier.points.at[u(itier)] at {} is in the way.", d(tier.points.at[u(itier)].number), d(time), d(tier.points.at[u(ipoint + 1)].number)));
                        }
                    }
                }
            }
        }
        for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
            let anyTier = &mut *me.tiers.as_mut().unwrap().items[u(itier)];
            if let Some(tier) = anyTier.as_any_mut().downcast_mut::<IntervalTier>() {
                for iinterval in 1..=tier.intervals.at.len() as i64 {
                    NUMscale(&mut tier.intervals.at[u(iinterval)].xmin, xminfrom, xmaxfrom, xminto, xmaxto);
                    NUMscale(&mut tier.intervals.at[u(iinterval)].xmax, xminfrom, xmaxfrom, xminto, xmaxto);
                }
            } else {
                let tier = anyTier.as_any_mut().downcast_mut::<TextTier>().unwrap();
                for ipoint in 1..=tier.points.at.len() as i64 {
                    NUMscale(&mut tier.points.at[u(ipoint)].number, xminfrom, xmaxfrom, xminto, xmaxto);
                }
            }
        }
        TextGrid_checkInvariants_e(me, true)?;
        Ok(())
    })().context(|| format!("{}: times not scaled.", messageName(me)))
}

/// Lo mismo para cambiar el tier.
pub fn TextGrid_intervalTier_mut(me: &mut TextGrid, tierNumber: i64) -> R<&mut IntervalTier> { TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?; Ok(me.intervalo_mut(tierNumber)) }
pub fn TextGrid_pointTier_mut(me: &mut TextGrid, tierNumber: i64) -> R<&mut TextTier> { TextGrid_checkSpecifiedTierIsPointTier(me, tierNumber)?; Ok(me.puntos_mut(tierNumber)) }
fn a_trigrafos(x: &mut Option<String>) { if let Some(s) = x { if s.chars().any(|c| c as u32 > 126) { *s = Longchar_genericize(s) } } }
fn a_unicode(x: &mut Option<String>) { if let Some(s) = x { *s = Longchar_nativize(s, false) } }
