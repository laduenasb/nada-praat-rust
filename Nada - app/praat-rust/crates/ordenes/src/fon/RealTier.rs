// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/RealTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn RealPoint_create(time: f64, value: f64) -> RealPoint {
    let mut me = RealPoint::default();
    me.number = time;
    me.value = value;
    me
}
pub fn RealTier_init(me: &mut RealTier, tmin: f64, tmax: f64) {
    me.xmin = tmin;
    me.xmax = tmax;
}
pub fn RealTier_create(tmin: f64, tmax: f64) -> R<RealTier> {
    (|| -> R<RealTier> {
        let mut me = RealTier::default();
        RealTier_init(&mut me, tmin, tmax);
        Ok(me)
    })().context(|| "RealTier not created.".into())
}
// REVISAR: campo o:ClassInfo.className
pub fn RealTier_createWithClass<T: TierReal>(tmin: f64, tmax: f64) -> R<T> {
    (|| -> R<T> {
        let mut me = T::default();
        RealTier_init(me.real_mut(), tmin, tmax);
        Ok(me)
    })().context(|| format!("{} not created.", T::nombre()))
}
pub fn RealTier_addPoint(me: &mut RealTier, t: f64, value: f64) -> R<()> {
    (|| -> R<()> {
        let point = RealPoint_create(t, value);
        agrega(&mut me.points, point);
        Ok(())
    })().context(|| format!("{}: point not added.", messageName(me)))
}
pub fn RealTier_getValueAtIndex(me: &RealTier, i: i64) -> f64 {
    if i < 1 || i > me.points.at.len() as i64 {
        return undefined;
    }
    me.points.at[u(i)].value
}
pub fn RealTier_getValueAtTime(me: &RealTier, t: f64) -> f64 {
    let n = me.points.at.len() as i64;
    if n == 0 {
        return undefined;
    }
    let firstPoint = &me.points.at[u(1)];
    if t <= firstPoint.number {
        return firstPoint.value;
    }
    let lastPoint = &me.points.at[u(n)];
    if t >= lastPoint.number {
        return lastPoint.value;
    }
    let ileft = AnyTier_timeToLowIndex(&*me, t);
    let iright = ileft + 1;
    let pointLeft = &me.points.at[u(ileft)];
    let pointRight = &me.points.at[u(iright)];
    let tleft = pointLeft.number;
    let fleft = pointLeft.value;
    let tright = pointRight.number;
    let fright = pointRight.value;
    if t == tright { fright } else { if tleft == tright { 0.5 * (fleft + fright) } else { fleft + (t - tleft) * (fright - fleft) / (tright - tleft) } }
}
pub fn RealTier_getMaximumValue(me: &RealTier) -> f64 {
    let mut result = undefined;
    let n = me.points.at.len() as i64;
    for i in 1..=n {
        let point = &me.points.at[u(i)];
        if isundef(result) || point.value > result {
            result = point.value;
        }
    }
    result
}
pub fn RealTier_getMinimumValue(me: &RealTier) -> f64 {
    let mut result = undefined;
    let n = me.points.at.len() as i64;
    for i in 1..=n {
        let point = &me.points.at[u(i)];
        if isundef(result) || point.value < result {
            result = point.value;
        }
    }
    result
}
pub fn RealTier_getArea(me: &RealTier, tmin: f64, tmax: f64) -> f64 {
    let n = me.points.at.len() as i64;
    if n == 0 {
        return undefined;
    }
    if n == 1 {
        return (tmax - tmin) * me.points.at[u(1)].value;
    }
    let imin = AnyTier_timeToLowIndex(&*me, tmin);
    if imin == n {
        return (tmax - tmin) * me.points.at[u(n)].value;
    }
    let imax = AnyTier_timeToHighIndex(&*me, tmax);
    if imax == 1 {
        return (tmax - tmin) * me.points.at[u(1)].value;
    }
    let mut area = Largo::from(0.0);
    for i in imin..imax {
        let mut tleft = 0.0;
        let mut fleft = 0.0;
        let mut tright = 0.0;
        let mut fright = 0.0;
        if i == imin {
            tleft = tmin;
            fleft = RealTier_getValueAtTime(me, tmin);
        } else {
            tleft = me.points.at[u(i)].number;
            fleft = me.points.at[u(i)].value;
        }
        if i + 1 == imax {
            tright = tmax;
            fright = RealTier_getValueAtTime(me, tmax);
        } else {
            tright = me.points.at[u(i + 1)].number;
            fright = me.points.at[u(i + 1)].value;
        }
        area += Largo::from(0.5 * (fleft + fright) * (tright - tleft));
    }
    area.f64()
}
pub fn RealTier_getMean_curve_u(me: &RealTier, mut tmin: f64, mut tmax: f64) -> f64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let area = RealTier_getArea(me, tmin, tmax);
    if isundef(area) {
        return undefined;
    }
    area / (tmax - tmin)
}
pub fn RealTier_getStandardDeviation_curve_u(me: &RealTier, mut tmin: f64, mut tmax: f64) -> f64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let n = me.points.at.len() as i64;
    if n == 0 {
        return undefined;
    }
    if n == 1 {
        return 0.0;
    }
    let imin = AnyTier_timeToLowIndex(&*me, tmin);
    if imin == n {
        return 0.0;
    }
    let imax = AnyTier_timeToHighIndex(&*me, tmax);
    if imax == 1 {
        return 0.0;
    }
    let mean = RealTier_getMean_curve_u(me, tmin, tmax);
    let mut integral = Largo::from(0.0);
    for i in imin..imax {
        let mut tleft = 0.0;
        let mut fleft = 0.0;
        let mut tright = 0.0;
        let mut fright = 0.0;
        if i == imin {
            tleft = tmin;
            fleft = RealTier_getValueAtTime(me, tmin);
        } else {
            tleft = me.points.at[u(i)].number;
            fleft = me.points.at[u(i)].value - mean;
        }
        if i + 1 == imax {
            tright = tmax;
            fright = RealTier_getValueAtTime(me, tmax);
        } else {
            tright = me.points.at[u(i + 1)].number;
            fright = me.points.at[u(i + 1)].value - mean;
        }
        let sum = fleft + fright;
        let diff = fleft - fright;
        integral += Largo::from(fma(sum, sum, (1.0 / 3.0) * diff * diff) * (tright - tleft));
    }
    sqrt(0.25 * integral.f64() / (tmax - tmin))
}
pub fn RealTier_getMean_points_u(me: &RealTier, mut tmin: f64, mut tmax: f64) -> f64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut imin = 0;
    let mut imax = 0;
    let n = AnyTier_getWindowPoints(&*me, tmin, tmax, &mut imin, &mut imax);
    if n == 0 {
        return undefined;
    }
    let mut sum = Largo::from(0.0);
    for i in imin..=imax {
        sum += Largo::from(me.points.at[u(i)].value);
    }
    sum.f64() / n as f64
}
pub fn RealTier_getStandardDeviation_points_u(me: &RealTier, mut tmin: f64, mut tmax: f64) -> f64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut imin = 0;
    let mut imax = 0;
    let n = AnyTier_getWindowPoints(&*me, tmin, tmax, &mut imin, &mut imax);
    if n < 2 {
        return undefined;
    }
    let mean = RealTier_getMean_points_u(me, tmin, tmax);
    let mut sum = Largo::from(0.0);
    for i in imin..=imax {
        let diff = me.points.at[u(i)].value - mean;
        sum += Largo::from(diff * diff);
    }
    sqrt(sum.f64() / (n - 1) as f64)
}
pub fn RealTier_multiplyPart(me: &mut RealTier, tmin: f64, tmax: f64, factor: f64) {
    for ipoint in 1..=me.points.at.len() as i64 {
        let point = &mut me.points.at[u(ipoint)];
        let t = point.number;
        if t >= tmin && t <= tmax {
            point.value *= factor;
        }
    }
}
pub fn RealTier_downto_TableOfReal(me: &RealTier, timeLabel: &str, valueLabel: &str) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut thee = TableOfReal_create(me.points.at.len() as i64, 2)?;
        TableOfReal_setColumnLabel(&mut thee, 1, timeLabel)?;
        TableOfReal_setColumnLabel(&mut thee, 2, valueLabel)?;
        for i in 1..=me.points.at.len() as i64 {
            let point = &me.points.at[u(i)];
            thee.data[p(i, 1)] = point.number;
            thee.data[p(i, 2)] = point.value;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to TableOfReal.", messageName(me)))
}
// REVISAR: función Thing_swap
pub fn RealTier_interpolateQuadratically(me: &mut RealTier, numberOfPointsPerParabola: i64, logarithmically: bool) -> R<()> {
    (|| -> R<()> {
        let mut thee = copia(me);
        for ipoint in 1..me.points.at.len() as i64 {
            let point1 = &me.points.at[u(ipoint)];
            let point2 = &me.points.at[u(ipoint + 1)];
            let time1 = point1.number;
            let time2 = point2.number;
            let tmid = 0.5 * (time1 + time2);
            let mut value1 = point1.value;
            let mut value2 = point2.value;
            let mut valuemid = 0.0;
            let timeStep = (tmid - time1) / (numberOfPointsPerParabola + 1) as f64;
            if logarithmically {
                value1 = log(value1);
                value2 = log(value2);
            }
            valuemid = 0.5 * (value1 + value2);
            for inewpoint in 1..=numberOfPointsPerParabola {
                let mut newTime = fma(inewpoint as f64, timeStep, time1);
                let mut phase = (newTime - time1) / (tmid - time1);
                let mut newValue = fma((valuemid - value1) * phase, phase, value1);
                if logarithmically {
                    newValue = exp(newValue);
                }
                RealTier_addPoint(&mut thee, newTime, newValue)?;
            }
            RealTier_addPoint(&mut thee, tmid, if logarithmically { exp(valuemid) } else { valuemid })?;
            for inewpoint in 1..=numberOfPointsPerParabola {
                let newTime = fma(inewpoint as f64, timeStep, tmid);
                let phase = (time2 - newTime) / (time2 - tmid);
                let mut newValue = fma((valuemid - value2) * phase, phase, value2);
                if logarithmically {
                    newValue = exp(newValue);
                }
                RealTier_addPoint(&mut thee, newTime, newValue)?;
            }
        }
        std::mem::swap(me, &mut thee); std::mem::swap(&mut me.name, &mut thee.name);   // Thing_swap no cambia los nombres
        Ok(())
    })().context(|| format!("{}: not interpolated quadratically.", messageName(&*me)))
}
pub fn RealTier_downto_Table(me: &RealTier, indexText: Option<&str>, timeText: Option<&str>, valueText: Option<&str>) -> R<Table> {
    (|| -> R<Table> {
        let mut thee = Table_createWithoutColumnNames(me.points.at.len() as i64, indexText.is_some() as i64 + timeText.is_some() as i64 + valueText.is_some() as i64)?;
        let mut icol = 0;
        if let Some(x) = indexText { Table_renameColumn_e(&mut thee, { icol += 1; icol }, x)?; }
        if let Some(x) = timeText { Table_renameColumn_e(&mut thee, { icol += 1; icol }, x)?; }
        if let Some(x) = valueText { Table_renameColumn_e(&mut thee, { icol += 1; icol }, x)?; }
        for ipoint in 1..=me.points.at.len() as i64 {
            let point = &me.points.at[u(ipoint)];
            icol = 0;
            if indexText.is_some() {
                Table_setNumericValue(&mut thee, ipoint, { icol += 1; icol }, ipoint as f64)?;
            }
            if timeText.is_some() {
                Table_setNumericValue(&mut thee, ipoint, { icol += 1; icol }, point.number)?;
            }
            if valueText.is_some() {
                Table_setNumericValue(&mut thee, ipoint, { icol += 1; icol }, point.value)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Table.", messageName(me)))
}
// REVISAR: campo o:ClassInfo.className
pub fn Vector_to_RealTier<T: TierReal>(me: &Vector, channel: i64) -> R<T> {
    (|| -> R<T> {
        let mut thee = RealTier_createWithClass::<T>(me.xmin, me.xmax)?;
        for i in 1..=me.nx {
            RealTier_addPoint(thee.real_mut(), Sampled_indexToX(me, i), me.z[p(channel, i)])?;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to {}.", messageName(me), T::nombre()))
}
// REVISAR: campo o:ClassInfo.className
pub fn Vector_to_RealTier_peaks<T: TierReal>(me: &Vector, channel: i64) -> R<T> {
    (|| -> R<T> {
        let mut thee = RealTier_createWithClass::<T>(me.xmin, me.xmax)?;
        for i in 2..me.nx {
            let left = me.z[p(channel, i - 1)];
            let centre = me.z[p(channel, i)];
            let right = me.z[p(channel, i + 1)];
            if left <= centre && right < centre {
                let mut x = 0.0;
                let mut maximum = 0.0;
                Vector_getMaximumAndX(me, fma((i as f64 - 2.5), me.dx, me.x1), fma((i as f64 + 0.5), me.dx, me.x1), channel, kVector_peakInterpolation::PARABOLIC, Some(&mut maximum), Some(&mut x));
                RealTier_addPoint(thee.real_mut(), x, maximum)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to {} (peaks).", messageName(me), T::nombre()))
}
// REVISAR: campo o:ClassInfo.className
pub fn Vector_to_RealTier_valleys<T: TierReal>(me: &Vector, channel: i64) -> R<T> {
    (|| -> R<T> {
        let mut thee = RealTier_createWithClass::<T>(me.xmin, me.xmax)?;
        for i in 2..me.nx {
            let left = me.z[p(channel, i - 1)];
            let centre = me.z[p(channel, i)];
            let right = me.z[p(channel, i + 1)];
            if left >= centre && right > centre {
                let mut x = 0.0;
                let mut minimum = 0.0;
                Vector_getMinimumAndX(me, fma((i as f64 - 2.5), me.dx, me.x1), fma((i as f64 + 0.5), me.dx, me.x1), channel, kVector_peakInterpolation::PARABOLIC, Some(&mut minimum), Some(&mut x));
                RealTier_addPoint(thee.real_mut(), x, minimum)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to {} (valleys).", messageName(me), T::nombre()))
}
pub fn PointProcess_upto_RealTier<T: TierReal>(me: &PointProcess, value: f64) -> R<T> {
    (|| -> R<T> {
        let mut thee = RealTier_createWithClass::<T>(me.xmin, me.xmax)?;
        for i in 1..=me.nt {
            RealTier_addPoint(thee.real_mut(), me.t[u(i)], value)?;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to RealTier.", messageName(me)))
}
pub fn RealTier_removePointsBelow(me: &mut RealTier, level: f64) {
    for ipoint in (0 + 1..=me.points.at.len() as i64).rev() {
        let point = &me.points.at[u(ipoint)];
        if point.value < level {
            AnyTier_removePoint(me, ipoint);
        }
    }
}
pub fn RealTier_PointProcess_into_RealTier(me: &RealTier, pp: &PointProcess, thee: &mut RealTier) -> R<()> {
    for i in 1..=pp.nt {
        let time = pp.t[u(i)];
        let value = RealTier_getValueAtTime(me, time);
        RealTier_addPoint(thee, time, value)?;
    }
    Ok(())
}
pub fn RealTier_PointProcess_to_RealTier(me: &RealTier, pp: &PointProcess) -> R<RealTier> {
    (|| -> R<RealTier> {
        if me.points.at.len() as i64 == 0 {
            return throw("No points.");
        }
        let mut thee = RealTier_create(pp.xmin, pp.xmax)?;
        RealTier_PointProcess_into_RealTier(me, pp, &mut thee)?;
        Ok(thee)
    })().context(|| format!("{} & {}: not converted to RealTier.", messageName(me), messageName(pp)))
}
pub fn AnyRealTier_downto_RealTier(me: &RealTier) -> R<RealTier> {
    (|| -> R<RealTier> {
        let mut thee = RealTier::default();
        RealTier::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to RealTier.", messageName(me)))
}
pub fn RealTier_checkThatNoPointFallsOutsideDefinedTimeDomain(me: &RealTier) -> R<()> {
    if me.points.at.len() as i64 == 0 {} else if me.points.at.len() as i64 == 1 {
        let onlyTime = me.points.at[u(1)].number;
        if isdefined(me.xmin) {
            if !(me.xmin <= onlyTime) { return throw(format!("The only point (at time {} seconds) falls outside the time domain, i.e. before {} seconds.", d(onlyTime), d(me.xmin))); }
        }
        if isdefined(me.xmax) {
            if !(me.xmax >= onlyTime) { return throw(format!("The only point (at time {} seconds) falls outside the time domain, i.e. after {} seconds.", d(onlyTime), d(me.xmax))); }
        }
    } else {
        let firstTime = me.points.at[u(1)].number;
        let lastTime = me.points.at[u(me.points.at.len() as i64)].number;
        if isdefined(me.xmin) {
            if !(me.xmin <= firstTime) { return throw(format!("The first point (at time {} seconds) falls outside the time domain, i.e. before {} seconds.", d(firstTime), d(me.xmin))); }
        }
        if isdefined(me.xmax) {
            if !(me.xmax >= lastTime) { return throw(format!("The last point (at time {} seconds) falls outside the time domain, i.e. after {} seconds.", d(lastTime), d(me.xmax))); }
        }
    }
    Ok(())
}
pub fn RealTier_fitUndefinedTimeDomainToData(me: &mut RealTier) {
    if me.points.at.len() as i64 == 0 {
        if isundef(me.xmin) && isundef(me.xmax) {
            me.xmin = 0.0;
            me.xmax = 1.0;
        } else if isundef(me.xmin) {
            me.xmin = me.xmax - 1.0;
        } else if isundef(me.xmax) {
            me.xmax = me.xmin + 1.0;
        }
    } else if me.points.at.len() as i64 == 1 {
        let onlyTime = me.points.at[u(1)].number;
        if isundef(me.xmin) && isundef(me.xmax) {
            me.xmin = onlyTime - 1.0;
            me.xmax = onlyTime + 1.0;
        } else if isundef(me.xmin) {
            me.xmin = fma(-1.0, (me.xmax == onlyTime) as i64 as f64, onlyTime);
        } else if isundef(me.xmax) {
            me.xmax = fma(1.0, (me.xmin == onlyTime) as i64 as f64, onlyTime);
        }
    } else {
        let firstTime = me.points.at[u(1)].number;
        let lastTime = me.points.at[u(me.points.at.len() as i64)].number;
        if isundef(me.xmin) {
            me.xmin = firstTime;
        }
        if isundef(me.xmax) {
            me.xmax = lastTime;
        }
    }
}
pub fn Table_to_RealTier(me: &mut Table, timeColumn: i64, valueColumn: i64, tmin: f64, tmax: f64) -> R<RealTier> {
    (|| -> R<RealTier> {
        if !(timeColumn >= 1 && timeColumn <= me.numberOfColumns) { return throw(format!("The column number (for the times) should be between 1 and {}", me.numberOfColumns)); }
        if !(valueColumn >= 1 && valueColumn <= me.numberOfColumns) { return throw(format!("The column number (for the values) should be between 1 and {}", me.numberOfColumns)); }
        if !(!(tmax <= tmin)) { return throw(format!("The end of the time domain ({}) should be greater than the start of the time domain ({}).", d(tmax), d(tmin))); }
        let mut thee = RealTier_create(tmin, tmax)?;
        Table_numericize_a(me, timeColumn);
        Table_numericize_a(me, valueColumn);
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            RealTier_addPoint(&mut thee, row.cells[u(timeColumn)].number, row.cells[u(valueColumn)].number)?;
        }
        RealTier_checkThatNoPointFallsOutsideDefinedTimeDomain(&thee)?;
        RealTier_fitUndefinedTimeDomainToData(&mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to RealTier.", messageName(me)))
}
pub fn Matrix_to_RealTier(me: &Matrix, timeColumn: i64, valueColumn: i64, tmin: f64, tmax: f64) -> R<RealTier> {
    (|| -> R<RealTier> {
        if !(timeColumn >= 1 && timeColumn <= me.nx) { return throw(format!("The column number (for the times) should be between 1 and {}", me.nx)); }
        if !(valueColumn >= 1 && valueColumn <= me.nx) { return throw(format!("The column number (for the values) should be between 1 and {}", me.nx)); }
        if !(!(tmax <= tmin)) { return throw(format!("The end of the time domain ({}) should be greater than the start of the time domain ({}).", d(tmax), d(tmin))); }
        let mut thee = RealTier_create(tmin, tmax)?;
        for irow in 1..=me.ny {
            RealTier_addPoint(&mut thee, me.z[p(irow, timeColumn)], me.z[p(irow, valueColumn)])?;
        }
        RealTier_checkThatNoPointFallsOutsideDefinedTimeDomain(&thee)?;
        RealTier_fitUndefinedTimeDomainToData(&mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to RealTier.", messageName(me)))
}


/// dwtools/OptimalCeilingTier.cpp. No la llama ninguna orden de Praat.
pub fn OptimalCeilingTier_downto_TableOfReal(me: &praat_objetos::clases::OptimalCeilingTier) -> R<TableOfReal> {
    RealTier_downto_TableOfReal(me, "Time (s)", "Frequency (Hz)")
}
