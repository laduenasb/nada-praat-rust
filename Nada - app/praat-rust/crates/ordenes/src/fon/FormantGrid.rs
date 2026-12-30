// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/FormantGrid.cpp (Paul Boersma & David Weenink), sin los dibujos.
use super::*;
pub fn FormantGrid_init(me: &mut FormantGrid, tmin: f64, tmax: f64, numberOfFormants: i64) -> R<()> {
    for iformant in 1..=numberOfFormants {
        let formant = RealTier_create(tmin, tmax)?;
        me.formants.at.push(formant);
        let bandwidth = RealTier_create(tmin, tmax)?;
        me.bandwidths.at.push(bandwidth);
    }
    me.xmin = tmin;
    me.xmax = tmax;
    Ok(())
}
pub fn FormantGrid_createEmpty(tmin: f64, tmax: f64, numberOfFormants: i64) -> R<FormantGrid> {
    (|| -> R<FormantGrid> {
        let mut me = FormantGrid::default();
        FormantGrid_init(&mut me, tmin, tmax, numberOfFormants)?;
        Ok(me)
    })().context(|| "Empty FormantGrid not created.".into())
}
pub fn FormantGrid_create(tmin: f64, tmax: f64, numberOfFormants: i64, initialFirstFormant: f64, initialFormantSpacing: f64, initialFirstBandwidth: f64, initialBandwidthSpacing: f64) -> R<FormantGrid> {
    (|| -> R<FormantGrid> {
        let mut me = FormantGrid_createEmpty(tmin, tmax, numberOfFormants)?;
        for iformant in 1..=numberOfFormants {
            FormantGrid_addFormantPoint(&mut me, iformant, 0.5 * (tmin + tmax), fma((iformant - 1) as f64, initialFormantSpacing, initialFirstFormant))?;
            FormantGrid_addBandwidthPoint(&mut me, iformant, 0.5 * (tmin + tmax), fma((iformant - 1) as f64, initialBandwidthSpacing, initialFirstBandwidth))?;
        }
        Ok(me)
    })().context(|| "FormantGrid not created.".into())
}
pub fn FormantGrid_addFormantPoint(me: &mut FormantGrid, iformant: i64, time: f64, value: f64) -> R<()> {
    (|| -> R<()> {
        if iformant < 1 || iformant > me.formants.at.len() as i64 {
            return throw("No such formant number.");
        }
        let formantTier = &mut me.formants.at[u(iformant)];
        RealTier_addPoint(formantTier, time, value)?;
        Ok(())
    })().context(|| format!("{}: formant point not added.", messageName(me)))
}
pub fn FormantGrid_addBandwidthPoint(me: &mut FormantGrid, iformant: i64, time: f64, value: f64) -> R<()> {
    (|| -> R<()> {
        if iformant < 1 || iformant > me.formants.at.len() as i64 {
            return throw("No such formant number.");
        }
        let bandwidthTier = &mut me.bandwidths.at[u(iformant)];
        RealTier_addPoint(bandwidthTier, time, value)?;
        Ok(())
    })().context(|| format!("{}: bandwidth point not added.", messageName(me)))
}
pub fn FormantGrid_getFormantAtTime(me: &FormantGrid, iformant: i64, time: f64) -> f64 {
    if iformant < 1 || iformant > me.formants.at.len() as i64 {
        return undefined;
    }
    RealTier_getValueAtTime(&me.formants.at[u(iformant)], time)
}
pub fn FormantGrid_getBandwidthAtTime(me: &FormantGrid, iformant: i64, time: f64) -> f64 {
    if iformant < 1 || iformant > me.bandwidths.at.len() as i64 {
        return undefined;
    }
    RealTier_getValueAtTime(&me.bandwidths.at[u(iformant)], time)
}
pub fn FormantGrid_removeFormantPointsBetween(me: &mut FormantGrid, iformant: i64, tmin: f64, tmax: f64) {
    if iformant < 1 || iformant > me.formants.at.len() as i64 {
        return;
    }
    AnyTier_removePointsBetween(&mut me.formants.at[u(iformant)], tmin, tmax);
}
pub fn FormantGrid_removeBandwidthPointsBetween(me: &mut FormantGrid, iformant: i64, tmin: f64, tmax: f64) {
    if iformant < 1 || iformant > me.bandwidths.at.len() as i64 {
        return;
    }
    AnyTier_removePointsBetween(&mut me.bandwidths.at[u(iformant)], tmin, tmax);
}
pub fn Sound_FormantGrid_filter_inplace(me: &mut Sound, formantGrid: &FormantGrid) {
    let dt = me.dx;
    if formantGrid.formants.at.len() as i64 > 0 && formantGrid.bandwidths.at.len() as i64 > 0 {
        for iformant in 1..=formantGrid.formants.at.len() as i64 {
            let formantTier = &formantGrid.formants.at[u(iformant)];
            let bandwidthTier = &formantGrid.bandwidths.at[u(iformant)];
            for isamp in 1..=me.nx {
                let t = fma((isamp - 1) as f64, me.dx, me.x1);
                let formant = RealTier_getValueAtTime(formantTier, t);
                let bandwidth = RealTier_getValueAtTime(bandwidthTier, t);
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
pub fn Sound_FormantGrid_filter(me: &Sound, formantGrid: &FormantGrid) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        Sound_FormantGrid_filter_inplace(&mut thee, formantGrid);
        Vector_scale(&mut thee, 0.99)?;
        Ok(thee)
    })().context(|| format!("{}: not filtered with {}.", messageName(me), messageName(formantGrid)))
}
pub fn Sound_FormantGrid_filter_noscale(me: &Sound, formantGrid: &FormantGrid) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        Sound_FormantGrid_filter_inplace(&mut thee, formantGrid);
        Ok(thee)
    })().context(|| format!("{}: not filtered with {}.", messageName(me), messageName(formantGrid)))
}
pub fn FormantGrid_to_Sound(me: &FormantGrid, samplingFrequency: f64, tStart: f64, f0Start: f64, tMid: f64, f0Mid: f64, tEnd: f64, f0End: f64, adaptFactor: f64, maximumPeriod: f64, openPhase: f64, collisionPhase: f64, power1: f64, power2: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut pitch = PitchTier_create(me.xmin, me.xmax)?;
        RealTier_addPoint(&mut pitch, fma(tStart, (me.xmax - me.xmin), me.xmin), f0Start)?;
        RealTier_addPoint(&mut pitch, fma(tMid, (me.xmax - me.xmin), me.xmin), f0Mid)?;
        RealTier_addPoint(&mut pitch, fma(-(1.0 - tEnd), (me.xmax - me.xmin), me.xmax), f0End)?;
        let mut thee = PitchTier_to_Sound_phonation(&pitch, samplingFrequency, adaptFactor, maximumPeriod, openPhase, collisionPhase, power1, power2, false)?;
        Sound_FormantGrid_filter_inplace(&mut thee, me);
        Ok(thee)
    })().context(|| format!("{}: not converted to Sound.", messageName(me)))
}
pub fn Formant_downto_FormantGrid(me: &Formant) -> R<FormantGrid> {
    (|| -> R<FormantGrid> {
        let mut thee = FormantGrid_createEmpty(me.xmin, me.xmax, me.maxnFormants as i64)?;
        for iframe in 1..=me.nx {
            let frame = &me.frames[u(iframe)];
            let t = Sampled_indexToX(me, iframe);
            for iformant in 1..=frame.numberOfFormants {
                let pair = &frame.formant[u(iformant)];
                FormantGrid_addFormantPoint(&mut thee, iformant, t, pair.frequency)?;
                FormantGrid_addBandwidthPoint(&mut thee, iformant, t, pair.bandwidth)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to FormantGrid.", messageName(me)))
}
pub fn FormantGrid_to_Formant(me: &FormantGrid, dt: f64, intensity: f64) -> R<Formant> {
    (|| -> R<Formant> {
        let nt = Melder_ifloor((me.xmax - me.xmin) / dt)? + 1;
        let t1 = 0.5 * fma(-((nt - 1) as f64), dt, me.xmin + me.xmax);
        let mut thee = Formant_create(me.xmin, me.xmax, nt, dt, t1, me.formants.at.len() as i64)?;
        for iframe in 1..=nt {
            let frame = &mut thee.frames[u(iframe)];
            frame.intensity = intensity;
            frame.numberOfFormants = me.formants.at.len() as i64;
            frame.formant = vec![Default::default(); (me.formants.at.len() as i64) as usize];
            let time = fma((iframe - 1) as f64, dt, t1);
            for iformant in 1..=me.formants.at.len() as i64 {
                let formant = &mut frame.formant[u(iformant)];
                formant.frequency = RealTier_getValueAtTime(&me.formants.at[u(iformant)], time);
                formant.bandwidth = RealTier_getValueAtTime(&me.bandwidths.at[u(iformant)], time);
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Formant.", messageName(me)))
}
pub fn Sound_Formant_filter(me: &Sound, formant: &Formant) -> R<Sound> {
    (|| -> R<Sound> {
        let grid = Formant_downto_FormantGrid(formant)?;
        let thee = Sound_FormantGrid_filter(me, &grid)?;
        Ok(thee)
    })().context(|| format!("{}: not filtered with {}.", messageName(me), messageName(formant)))
}
pub fn Sound_Formant_filter_noscale(me: &Sound, formant: &Formant) -> R<Sound> {
    (|| -> R<Sound> {
        let grid = Formant_downto_FormantGrid(formant)?;
        let thee = Sound_FormantGrid_filter_noscale(me, &grid)?;
        Ok(thee)
    })().context(|| format!("{}: not filtered with {}.", messageName(me), messageName(formant)))
}

