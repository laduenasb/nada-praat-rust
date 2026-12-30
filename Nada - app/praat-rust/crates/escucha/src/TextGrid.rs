// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo que esta parte necesita de fon/TextGrid.cpp, fon/TextGrid_Sound.cpp y fon/Sound.cpp (Paul Boersma).
//! Es copia del crate `ordenes`, que depende de este y no al revés; con cambios en uno, hay que mirar el otro.
use praat_algoritmos::comun::messageName;
use praat_melder::{ftoa, throw, Context, R};
use praat_numeros::{fma, Melder_iceiling, Melder_ifloor};
use praat_objetos::{clases::*, thing::Data};
#[inline] pub(crate) fn u(i: i64) -> usize { (i - 1) as usize }
pub(crate) fn s(x: &Option<String>) -> &str { x.as_deref().unwrap_or("") }
fn d(x: f64) -> String { ftoa::double(x) }
fn isa(x: &dyn Data, clase: &str) -> bool { let mut c = Some(x.class_info()); while let Some(k) = c { if k.name == clase { return true; } c = k.parent; } false }
pub(crate) fn Melder_casual(x: &str) { eprintln!("{x}") }
/// SortedSetOfDouble::addItem_move: en orden de xmin; si ya hay uno con el mismo, el nuevo se pierde.
pub(crate) fn agrega(me: &mut IntervalTier, x: TextInterval) {
    let at = &mut me.intervals.at;
    let i = at.partition_point(|y| y.xmin < x.xmin);
    if at.get(i).is_none_or(|y| y.xmin != x.xmin) { at.insert(i, x) }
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
        if me.xmin > tmin { me.xmin = tmin }
        if me.xmax < tmax { me.xmax = tmax }
        agrega(me, interval);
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
pub fn TextGrid_checkSpecifiedTierNumberWithinRange(me: &TextGrid, tierNumber: i64) -> R<&dyn Data> {
    if tierNumber < 1 {
        return throw(format!("{}: the specified tier number is {}, but should be at least 1.", messageName(me), tierNumber));
    }
    if tierNumber > me.tiers.as_ref().unwrap().items.len() as i64 {
        return throw(format!("{}: the specified tier number ({}) exceeds my number of tiers ({}).", messageName(me), tierNumber, me.tiers.as_ref().unwrap().items.len() as i64));
    }
    Ok(&*me.tiers.as_ref().unwrap().items[u(tierNumber)])
}
pub fn TextGrid_checkSpecifiedTierIsIntervalTier(me: &TextGrid, tierNumber: i64) -> R<&IntervalTier> {
    let tier = TextGrid_checkSpecifiedTierNumberWithinRange(me, tierNumber)?;
    if !isa(tier, "IntervalTier") {
        return throw(format!("Tier {} is not an interval tier.", tierNumber));
    }
    Ok(tier.as_any().downcast_ref().unwrap())
}
pub fn IntervalTier_check(me: &IntervalTier) -> bool {
    for iinterval in 1..=me.intervals.at.len() as i64 {
        let interval = &me.intervals.at[u(iinterval)];
        if interval.xmin >= interval.xmax {
            Melder_casual(&format!("Interval {iinterval} starts at {} but ends at {} seconds.", d(interval.xmin), d(interval.xmax)));
            return false;
        }
    }
    if (me.intervals.at.len() as i64) < 2 {
        return true;
    }
    for iinterval in 1..me.intervals.at.len() as i64 {
        let thisInterval = &me.intervals.at[u(iinterval)];
        let nextInterval = &me.intervals.at[u(iinterval + 1)];
        if thisInterval.xmax != nextInterval.xmin {
            Melder_casual(&format!("Interval {iinterval} ends at {} but the next interval starts at {} seconds.", d(thisInterval.xmax), d(nextInterval.xmin)));
            return false;
        }
    }
    true
}
pub fn IntervalTier_insertIntervalDestructively(me: &mut IntervalTier, tmin: f64, tmax: f64) -> R<()> {
    if !(IntervalTier_hasTime(me, tmin) != 0) {
        let intervalNumber = IntervalTier_timeToIndex(me, tmin);
        if !(intervalNumber > 0) { return throw(format!("Cannot add a boundary at {} seconds, because this is outside the time domain of the intervals.", ftoa::fixed(tmin, 6))); }
        let leftPart = &mut me.intervals.at[u(intervalNumber)];
        let rightPart = TextInterval_create(tmin, leftPart.xmax, "")?;
        leftPart.xmax = tmin;
        agrega(me, rightPart);
    }
    if !(IntervalTier_hasTime(me, tmax) != 0) {
        let intervalNumber = IntervalTier_timeToIndex(me, tmax);
        if !(intervalNumber > 0) { return throw(format!("Cannot add a boundary at {} seconds, because this is outside the time domain of the intervals.", ftoa::fixed(tmax, 6))); }
        let rightPart = &mut me.intervals.at[u(intervalNumber)];
        let leftPart = TextInterval_create(rightPart.xmin, tmax, "")?;
        rightPart.xmin = tmax;
        agrega(me, leftPart);
    }
    let firstIntervalNumber = IntervalTier_timeToIndex(me, tmin);
    let lastIntervalNumber = IntervalTier_hasTime(me, tmax);
    for iinterval in (firstIntervalNumber + 1..=lastIntervalNumber).rev() {
        let interval = &me.intervals.at[u(iinterval)];
        if interval.xmin < tmax {
            me.intervals.at.remove(u(iinterval));
        }
    }
    let newEmptyInterval = &mut me.intervals.at[u(firstIntervalNumber)];
    newEmptyInterval.xmax = tmax;
    TextInterval_setText(newEmptyInterval, "")?;
    Ok(())
}
/// La parte de un TextGrid: el tier número `i`, que ya se sabe de intervalos.
pub(crate) fn tier_mut(me: &mut TextGrid, i: i64) -> &mut IntervalTier { me.tiers.as_mut().unwrap().items[u(i)].as_any_mut().downcast_mut().unwrap() }
/// Sound_extractPart con ventana rectangular, ancho 1 y los tiempos desde 0.
pub(crate) fn Sound_extractPart(me: &Sound, mut tmin: f64, mut tmax: f64) -> R<Sound> {
    (|| -> R<Sound> {
        praat_algoritmos::fon::Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let itmin = 1 + Melder_iceiling((tmin - me.x1) / me.dx)?;
        let itmax = 1 + Melder_ifloor((tmax - me.x1) / me.dx)?;
        if !(itmax >= itmin) { return throw("Extracted Sound would contain no samples."); }
        let mut thee = praat_algoritmos::fon::Sound_create(me.ny, tmin, tmax, itmax - itmin + 1, me.dx, fma((itmin - 1) as f64, me.dx, me.x1));
        thee.xmin = 0.0;
        thee.xmax -= tmin;
        thee.x1 -= tmin;
        for ichan in 1..=me.ny as usize {
            let (a, b) = (itmin.max(1), itmax.min(me.nx));
            if a <= b { thee.z.row_mut(ichan)[(a - itmin) as usize..=(b - itmin) as usize].copy_from_slice(&me.z.row(ichan)[(a - 1) as usize..b as usize]) }
        }
        Ok(thee)
    })().context(|| format!("{}: part not extracted.", messageName(me)))
}
