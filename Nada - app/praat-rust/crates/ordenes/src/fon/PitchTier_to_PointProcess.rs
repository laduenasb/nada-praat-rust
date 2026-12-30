// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/PitchTier_to_PointProcess.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn PitchTier_to_PointProcess(me: &PitchTier) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut thee = PointProcess_create(me.xmin, me.xmax, 1000)?;
        let mut area = 0.5;
        let size = me.points.at.len() as i64;
        if size == 0 {
            return Ok(thee);
        }
        for interval in 0..=size {
            let t1 = (if interval == 0 { me.xmin } else { me.points.at[u(interval)].number });
            if !(isdefined(t1)) { return throw(format!("Time of point {} not defined.", interval)); }
            let t2 = (if interval == size { me.xmax } else { me.points.at[u(interval + 1)].number });
            if !(isdefined(t2)) { return throw(format!("Time of point {} not defined.", interval + 1)); }
            let f1 = me.points.at[u(if interval == 0 { 1 } else { interval })].value;
            if !(isdefined(f1)) { return throw(format!("Pitch of point {} not defined.", if interval == 0 { 1 } else { interval })); }
            let f2 = me.points.at[u(if interval == size { size } else { interval + 1 })].value;
            if !(isdefined(f2)) { return throw(format!("Pitch of point {} not defined.", if interval == size { size } else { interval + 1 })); }
            area = fma((t2 - t1) * 0.5, (f1 + f2), area);
            while area >= 1.0 {
                let slope = (f2 - f1) / (t2 - t1);
                area -= 1.0;
                let discriminant = fma(f2, f2, -(2.0 * area * slope));
                PointProcess_addPoint(&mut thee, t2 - 2.0 * area / (f2 + NUMsqrt_0(discriminant)))?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to PointProcess.", messageName(me)))
}
pub fn PitchTier_Pitch_to_PointProcess(me: &PitchTier, vuv: &Pitch) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let fullPoint = PitchTier_to_PointProcess(me)?;
        let mut thee = PointProcess_create(me.xmin, me.xmax, fullPoint.nt)?;
        for i in 1..=fullPoint.nt {
            let t = fullPoint.t[u(i)];
            if Pitch_isVoiced_t(vuv, t)? {
                PointProcess_addPoint(&mut thee, t)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{} & {}: not converted to PointProcess.", messageName(me), messageName(vuv)))
}
pub fn PointProcess_isVoiced_t(me: &PointProcess, t: f64, maximumPeriod: f64) -> bool {
    let imid = PointProcess_getNearestIndex(me, t);
    if imid == 0 {
        return false;
    }
    let tmid = me.t[u(imid)];
    let leftVoiced = (imid > 1 && tmid - me.t[u(imid - 1)] <= maximumPeriod);
    let rightVoiced = (imid < me.nt && me.t[u(imid + 1)] - tmid <= maximumPeriod);
    if leftVoiced && t <= tmid || rightVoiced && t >= tmid {
        return true;
    }
    if leftVoiced && t < fma(1.5, tmid, -(0.5 * me.t[u(imid - 1)])) {
        return true;
    }
    if rightVoiced && t > fma(1.5, tmid, -(0.5 * me.t[u(imid + 1)])) {
        return true;
    }
    false
}
pub fn PitchTier_Point_to_PointProcess(me: &PitchTier, vuv: &PointProcess, maximumPeriod: f64) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let fullPoint = PitchTier_to_PointProcess(me)?;
        let mut thee = PointProcess_create(me.xmin, me.xmax, fullPoint.nt)?;
        for i in 1..=fullPoint.nt {
            let t = fullPoint.t[u(i)];
            if PointProcess_isVoiced_t(vuv, t, maximumPeriod) {
                PointProcess_addPoint(&mut thee, t)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{} & {}: not converted to PointProcess.", messageName(me), messageName(vuv)))
}
pub fn PointProcess_to_PitchTier(me: &PointProcess, maximumPeriod: f64) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        let mut thee = PitchTier_create(me.xmin, me.xmax)?;
        for i in 1..me.nt {
            let interval = me.t[u(i + 1)] - me.t[u(i)];
            if interval <= maximumPeriod {
                RealTier_addPoint(&mut thee, fma(0.5, interval, me.t[u(i)]), 1.0 / interval)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to PitchTier.", messageName(me)))
}
pub fn Pitch_PointProcess_to_PitchTier(me: &Pitch, pp: &PointProcess) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        let temp = Pitch_to_PitchTier(me)?;
        let thee = PitchTier_PointProcess_to_PitchTier(&temp, pp)?;
        Ok(thee)
    })().context(|| format!("{} & {}: not converted to PitchTier.", messageName(me), messageName(pp)))
}
pub fn PitchTier_PointProcess_to_PitchTier(me: &PitchTier, pp: &PointProcess) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        if !(me.points.at.len() as i64 > 0) { return throw("No pitch points."); }
        let mut thee = PitchTier_create(pp.xmin, pp.xmax)?;
        for i in 1..=pp.nt {
            let time = pp.t[u(i)];
            let value = RealTier_getValueAtTime(me, time);
            RealTier_addPoint(&mut thee, time, value)?;
        }
        Ok(thee)
    })().context(|| format!("{} & {}: not converted to PitchTier.", messageName(me), messageName(pp)))
}
pub fn PitchTier_downto_TableOfReal(me: &PitchTier, useSemitones: bool) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut thee = RealTier_downto_TableOfReal(me, "Time", "F0")?;
        if useSemitones {
            for i in 1..=thee.numberOfRows {
                thee.data[p(i, 2)] = NUMhertzToSemitones(thee.data[p(i, 2)]);
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to TableOfReal.", messageName(me)))
}

