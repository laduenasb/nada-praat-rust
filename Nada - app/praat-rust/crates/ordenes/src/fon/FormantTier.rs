// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/FormantTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn FormantPoint_create(time: f64, numberOfFormants: i64) -> R<FormantPoint> {
    (|| -> R<FormantPoint> {
        let mut me = FormantPoint::default();
        me.number = time;
        me.numberOfFormants = numberOfFormants;
        me.formant = vec![0.0; (numberOfFormants) as usize];
        me.bandwidth = vec![0.0; (numberOfFormants) as usize];
        Ok(me)
    })().context(|| "Formant point not created.".into())
}
pub fn FormantTier_create(tmin: f64, tmax: f64) -> R<FormantTier> {
    (|| -> R<FormantTier> {
        let mut me = FormantTier::default();
        me.xmin = tmin;
        me.xmax = tmax;
        Ok(me)
    })().context(|| "FormantTier not created.".into())
}
pub fn FormantTier_getValueAtTime(me: &FormantTier, iformant: i64, t: f64) -> f64 {
    let n = me.points.at.len() as i64;
    if n == 0 || iformant < 1 {
        return undefined;
    }
    let mut pointRight = &me.points.at[u(1)];
    if t <= pointRight.number {
        if iformant > pointRight.numberOfFormants {
            return undefined;
        }
        return pointRight.formant[u(iformant)];
    }
    let mut pointLeft = &me.points.at[u(n)];
    if t >= pointLeft.number {
        if iformant > pointLeft.numberOfFormants {
            return undefined;
        }
        return pointLeft.formant[u(iformant)];
    }
    let ileft = AnyTier_timeToLowIndex(&*me, t);
    let iright = ileft + 1;
    pointLeft = &me.points.at[u(ileft)];
    pointRight = &me.points.at[u(iright)];
    let tleft = pointLeft.number;
    let fleft = (if iformant > pointLeft.numberOfFormants { undefined } else { pointLeft.formant[u(iformant)] });
    let tright = pointRight.number;
    let fright = (if iformant > pointRight.numberOfFormants { undefined } else { pointRight.formant[u(iformant)] });
    if isundef(fleft) { (if isundef(fright) { undefined } else { fright }) } else { if isundef(fright) { fleft } else { if t == tright { fright } else { if tleft == tright { 0.5 * (fleft + fright) } else { fleft + (t - tleft) * (fright - fleft) / (tright - tleft) } } } }
}
pub fn FormantTier_getBandwidthAtTime(me: &FormantTier, iformant: i64, t: f64) -> f64 {
    let n = me.points.at.len() as i64;
    if n == 0 || iformant < 1 {
        return undefined;
    }
    let mut pointRight = &me.points.at[u(1)];
    if t <= pointRight.number {
        if iformant > pointRight.numberOfFormants {
            return undefined;
        }
        return pointRight.bandwidth[u(iformant)];
    }
    let mut pointLeft = &me.points.at[u(n)];
    if t >= pointLeft.number {
        if iformant > pointLeft.numberOfFormants {
            return undefined;
        }
        return pointLeft.bandwidth[u(iformant)];
    }
    let ileft = AnyTier_timeToLowIndex(&*me, t);
    let iright = ileft + 1;
    pointLeft = &me.points.at[u(ileft)];
    pointRight = &me.points.at[u(iright)];
    let tleft = pointLeft.number;
    let fleft = if iformant > pointLeft.numberOfFormants { undefined } else { pointLeft.bandwidth[u(iformant)] };
    let tright = pointRight.number;
    let fright = if iformant > pointRight.numberOfFormants { undefined } else { pointRight.bandwidth[u(iformant)] };
    if isundef(fleft) { (if isundef(fright) { undefined } else { fright }) } else { if isundef(fright) { fleft } else { if t == tright { fright } else { if tleft == tright { 0.5 * (fleft + fright) } else { fleft + (t - tleft) * (fright - fleft) / (tright - tleft) } } } }
}
pub fn Formant_downto_FormantTier(me: &Formant) -> R<FormantTier> {
    (|| -> R<FormantTier> {
        let mut thee = FormantTier_create(me.xmin, me.xmax)?;
        for i in 1..=me.nx {
            let frame = &me.frames[u(i)];
            let mut point = FormantPoint_create(Sampled_indexToX(me, i), frame.numberOfFormants)?;
            for j in 1..=frame.numberOfFormants {
                let pair = &frame.formant[u(j)];
                point.formant[u(j)] = pair.frequency;
                point.bandwidth[u(j)] = pair.bandwidth;
            }
            agrega(&mut thee.points, point);
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to FormantTier.", messageName(me)))
}
pub fn Formant_PointProcess_to_FormantTier(me: &Formant, pp: &PointProcess) -> R<FormantTier> {
    (|| -> R<FormantTier> {
        let maximumNumberOfFormants = Formant_getMaxNumFormants(me);
        let temp = Formant_downto_FormantTier(me)?;
        let mut thee = FormantTier_create(pp.xmin, pp.xmax)?;
        for ipoint in 1..=pp.nt {
            let time = pp.t[u(ipoint)];
            let mut point = FormantPoint_create(time, maximumNumberOfFormants)?;
            let mut iformant = 1;

            while iformant <= maximumNumberOfFormants {
                let frequency = FormantTier_getValueAtTime(&temp, iformant, time);
                if isundef(frequency) {
                    break;
                }
                point.formant[u(iformant)] = frequency;
                let bandwidth = FormantTier_getBandwidthAtTime(&temp, iformant, time);
                point.bandwidth[u(iformant)] = bandwidth;
                iformant += 1;
            }
            point.numberOfFormants = iformant - 1;
            point.formant.resize(point.numberOfFormants as usize, 0.0);
            point.bandwidth.resize(point.numberOfFormants as usize, 0.0);
            agrega(&mut thee.points, point);
        }
        Ok(thee)
    })().context(|| format!("{} & {}: not converted to FormantTier.", messageName(me), messageName(pp)))
}
// REVISAR: nombre INTEGER_MAX
pub fn FormantTier_getMinNumFormants(me: &FormantTier) -> i64 {
    let mut minNumFormants = INTEGER_MAX;
    for ipoint in 1..=me.points.at.len() as i64 {
        let point = &me.points.at[u(ipoint)];
        if point.numberOfFormants < minNumFormants {
            minNumFormants = point.numberOfFormants;
        }
    }
    minNumFormants
}
pub fn FormantTier_getMaxNumFormants(me: &FormantTier) -> i64 {
    let mut maxNumFormants = 0;
    for ipoint in 1..=me.points.at.len() as i64 {
        let point = &me.points.at[u(ipoint)];
        if point.numberOfFormants > maxNumFormants {
            maxNumFormants = point.numberOfFormants;
        }
    }
    maxNumFormants
}
// REVISAR: función Melder_sprint
pub fn FormantTier_downto_TableOfReal(me: &FormantTier, includeFormants: bool, includeBandwidths: bool) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let maximumNumberOfFormants = FormantTier_getMaxNumFormants(me);
        let mut thee = TableOfReal_create(me.points.at.len() as i64, 1 + (if includeFormants { maximumNumberOfFormants } else { 0 }) + (if includeBandwidths { maximumNumberOfFormants } else { 0 }))?;
        TableOfReal_setColumnLabel(&mut thee, 1, "Time")?;
        let mut icol = 1;
        let mut iformant = 1;
        while iformant <= maximumNumberOfFormants {
            if includeFormants {
                let label: String = format!("F{}", iformant).chars().take(3).collect();
                TableOfReal_setColumnLabel(&mut thee, { icol += 1; icol }, &label)?;
            }
            if includeBandwidths {
                let label: String = format!("B{}", iformant).chars().take(3).collect();
                TableOfReal_setColumnLabel(&mut thee, { icol += 1; icol }, &label)?;
            }
            iformant += 1;
        }
        for ipoint in 1..=me.points.at.len() as i64 {
            let point = &me.points.at[u(ipoint)];
            thee.data[p(ipoint, 1)] = point.number;
            let mut icol = 1;
            let mut iformant = 1;
            while iformant <= maximumNumberOfFormants {
                if includeFormants {
                    thee.data[p(ipoint, { icol += 1; icol })] = point.formant.get(u(iformant)).copied().unwrap_or(0.0);
                }
                if includeBandwidths {
                    thee.data[p(ipoint, { icol += 1; icol })] = point.bandwidth.get(u(iformant)).copied().unwrap_or(0.0);
                }
                iformant += 1;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to TableOfReal.", messageName(me)))
}
pub fn Sound_FormantTier_filter_inplace(me: &mut Sound, formantTier: &FormantTier) {
    let dt = me.dx;
    let maximumNumberOfFormants = FormantTier_getMaxNumFormants(formantTier);
    if formantTier.points.at.len() as i64 != 0 {
        for iformant in 1..=maximumNumberOfFormants {
            for isamp in 1..=me.nx {
                let t = fma((isamp - 1) as f64, me.dx, me.x1);
                let formant = FormantTier_getValueAtTime(formantTier, iformant, t);
                let bandwidth = FormantTier_getBandwidthAtTime(formantTier, iformant, t);
                if isdefined(formant) && isdefined(bandwidth) {
                    let cosomdt = cos(2.0 * NUMpi * formant * dt);
                    let r = exp(-NUMpi * bandwidth * dt);
                    if fabs(cosomdt) > 0.999999 {
                        for channel in 1..=me.ny {
                            if isamp > 1 {
                                me.z[p(channel, isamp)] = fma(r, me.z[p(channel, isamp - 1)], me.z[p(channel, isamp)]);
                            }
                        }
                    } else {
                        let mp = 2.0 * r * cosomdt;
                        let q = r * r;
                        for channel in 1..=me.ny {
                            if isamp > 1 {
                                me.z[p(channel, isamp)] = fma(mp, me.z[p(channel, isamp - 1)], me.z[p(channel, isamp)]);
                            }
                            if isamp > 2 {
                                me.z[p(channel, isamp)] = fma(-q, me.z[p(channel, isamp - 2)], me.z[p(channel, isamp)]);
                            }
                        }
                    }
                }
            }
        }
    }
}
pub fn Sound_FormantTier_filter(me: &Sound, formantTier: &FormantTier) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        Sound_FormantTier_filter_inplace(&mut thee, formantTier);
        Vector_scale(&mut thee, 0.99)?;
        Ok(thee)
    })().context(|| format!("{}: not filtered with {}.", messageName(me), messageName(formantTier)))
}
pub fn Sound_FormantTier_filter_noscale(me: &Sound, formantTier: &FormantTier) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        Sound_FormantTier_filter_inplace(&mut thee, formantTier);
        Ok(thee)
    })().context(|| format!("{}: not filtered with {}.", messageName(me), messageName(formantTier)))
}

