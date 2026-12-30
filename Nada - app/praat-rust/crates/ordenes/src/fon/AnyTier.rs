// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/AnyTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: campo .at; campo .number; campo .size; campo o:AnyTier.points
pub fn AnyTier_timeToLowIndex(me: &dyn PorTiempo, time: f64) -> i64 {
    if me.n() == 0 {
        return 0;
    }
    let mut ileft = 1;
    let mut iright = me.n();
    let mut tleft = me.num(ileft);
    if time < tleft {
        return 0;
    }
    let mut tright = me.num(iright);
    if time >= tright {
        return iright;
    }
    while iright > ileft + 1 {
        let imid = (ileft + iright) / 2;
        let tmid = me.num(imid);
        if time < tmid {
            iright = imid;
            tright = tmid;
        } else {
            ileft = imid;
            tleft = tmid;
        }
    }
    ileft
}
// REVISAR: campo .at; campo .number; campo .size; campo o:AnyTier.points
pub fn AnyTier_timeToHighIndex(me: &dyn PorTiempo, time: f64) -> i64 {
    if me.n() == 0 {
        return 0;
    }
    let mut ileft = 1;
    let mut iright = me.n();
    let mut tleft = me.num(ileft);
    if time <= tleft {
        return 1;
    }
    let mut tright = me.num(iright);
    if time > tright {
        return iright + 1;
    }
    while iright > ileft + 1 {
        let imid = (ileft + iright) / 2;
        let tmid = me.num(imid);
        if time <= tmid {
            iright = imid;
            tright = tmid;
        } else {
            ileft = imid;
            tleft = tmid;
        }
    }
    iright
}
// REVISAR: campo .size; campo o:AnyTier.points
pub fn AnyTier_getWindowPoints(me: &dyn PorTiempo, tmin: f64, tmax: f64, imin: &mut i64, imax: &mut i64) -> i64 {
    if me.n() == 0 {
        return 0;
    }
    *imin = AnyTier_timeToHighIndex(me, tmin);
    *imax = AnyTier_timeToLowIndex(me, tmax);
    if *imax < *imin {
        return 0;
    }
    *imax - *imin + 1
}
// REVISAR: campo .at; campo .number; campo o:AnyTier.points
pub fn AnyTier_timeToNearestIndexInIndexWindow(me: &dyn PorTiempo, time: f64, imin: i64, imax: i64) -> i64 {
    if imax < imin {
        return 0;
    }
    let mut ileft = imin;
    let mut iright = imax;
    let mut tleft = me.num(ileft);
    if time <= tleft {
        return ileft;
    }
    let mut tright = me.num(iright);
    if time >= tright {
        return iright;
    }
    while iright > ileft + 1 {
        let imid = (ileft + iright) / 2;
        let tmid = me.num(imid);
        if time < tmid {
            iright = imid;
            tright = tmid;
        } else {
            ileft = imid;
            tleft = tmid;
        }
    }
    if time - tleft <= tright - time { ileft } else { iright }
}
// REVISAR: campo .size; campo o:AnyTier.points
pub fn AnyTier_timeToNearestIndex(me: &dyn PorTiempo, time: f64) -> i64 {
    AnyTier_timeToNearestIndexInIndexWindow(me, time, 1, me.n())
}
pub fn AnyTier_timeToNearestIndexInTimeWindow(me: &dyn PorTiempo, time: f64, tmin: f64, tmax: f64) -> i64 {
    let mut imin = 0;
    let mut imax = 0;
    let n = AnyTier_getWindowPoints(me, tmin, tmax, &mut imin, &mut imax);
    if n == 0 { 0 } else { AnyTier_timeToNearestIndexInIndexWindow(me, time, imin, imax) }
}
// REVISAR: campo .at; campo .number; campo .size; campo o:AnyTier.points
pub fn AnyTier_hasPoint(me: &dyn PorTiempo, t: f64) -> i64 {
    if me.n() == 0 {
        return 0;
    }
    let mut ileft = 1;
    let mut iright = me.n();
    let mut tleft = me.num(ileft);
    if t < tleft {
        return 0;
    }
    let mut tright = me.num(iright);
    if t > tright {
        return 0;
    }
    if t == tleft {
        return 1;
    }
    if t == tright {
        return iright;
    }
    while iright > ileft + 1 {
        let imid = (ileft + iright) / 2;
        let tmid = me.num(imid);
        if t < tmid {
            iright = imid;
            tright = tmid;
        } else if t == tmid {
            return imid;
        } else {
            ileft = imid;
            tleft = tmid;
        }
    }
    0
}
// REVISAR: campo o:AnyTier.points
// REVISAR: campo .size; campo o:AnyTier.points
pub fn AnyTier_removePoint(me: &mut dyn PorTiempo, i: i64) {
    if i >= 1 && i <= me.n() {
        me.quita(i);
    }
}
// REVISAR: campo o:AnyTier.points
pub fn AnyTier_removePointNear(me: &mut dyn PorTiempo, time: f64) {
    let ipoint = AnyTier_timeToNearestIndex(me, time);
    if ipoint > 0 {
        me.quita(ipoint);
    }
}
// REVISAR: campo .size; campo o:AnyTier.points
pub fn AnyTier_removePointsBetween(me: &mut dyn PorTiempo, tmin: f64, tmax: f64) {
    if me.n() == 0 {
        return;
    }
    let ileft = AnyTier_timeToHighIndex(me, tmin);
    let iright = AnyTier_timeToLowIndex(me, tmax);
    for i in (ileft..=iright).rev() {
        me.quita(i);
    }
}
// REVISAR: campo .at; campo .number; campo .size; campo o:AnyTier.points
pub fn AnyTier_downto_PointProcess(me: &dyn PorTiempo) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let numberOfPoints = me.n();
        let mut thee = PointProcess_create(me.f().xmin, me.f().xmax, numberOfPoints)?;
        for i in 1..=numberOfPoints {
            PointProcess_addPoint(&mut thee, me.num(i))?;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to PointProcess.", messageName(me)))
}

