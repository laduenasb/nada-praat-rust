// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Formant.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Formant_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64, maximumNumberOfFormants: i64) -> R<Formant> {
    (|| -> R<Formant> {
        let mut me = Formant::default();
        Sampled_init(&mut me, tmin, tmax, nt, dt, t1);
        me.frames = vec![Default::default(); nt as usize];
        me.maxnFormants = maximumNumberOfFormants as i16;
        Ok(me)
    })().context(|| "Formant object not created.".into())
}
pub fn Formant_getMinNumFormants(me: &Formant) -> i64 {
    let mut minNumFormants = 100000000;
    for iframe in 1..=me.nx {
        if me.frames[u(iframe)].numberOfFormants < minNumFormants {
            minNumFormants = me.frames[u(iframe)].numberOfFormants;
        }
    }
    minNumFormants
}
pub fn Formant_getMaxNumFormants(me: &Formant) -> i64 {
    let mut maxNumFormants = 0;
    for iframe in 1..=me.nx {
        if me.frames[u(iframe)].numberOfFormants > maxNumFormants {
            maxNumFormants = me.frames[u(iframe)].numberOfFormants;
        }
    }
    maxNumFormants
}
pub fn Formant_getExtrema(me: &Formant, iformant: i64, mut tmin: f64, mut tmax: f64, mut fmin: Option<&mut f64>, mut fmax: Option<&mut f64>) {
    if let Some(fmin) = fmin.as_deref_mut() {
        *fmin = 0.0;
    }
    if let Some(fmax) = fmax.as_deref_mut() {
        *fmax = 0.0;
    }
    if iformant < 1 {
        return;
    }
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    if !(Sampled_getWindowSamples(me, tmin, tmax, &mut itmin, &mut itmax) != 0) {
        return;
    }
    for iframe in itmin..=itmax {
        let frame = &me.frames[u(iframe)];
        if iformant > frame.numberOfFormants {
            continue;
        }
        let f = frame.formant[u(iformant)].frequency;
        if f == 0.0 {
            continue;
        }
        if fmin.is_some() && (f < *fmin.as_deref_mut().unwrap() || *fmin.as_deref_mut().unwrap() == 0.0) {
            *fmin.as_deref_mut().unwrap() = f;
        }
        if fmax.is_some() && f > *fmax.as_deref_mut().unwrap() {
            *fmax.as_deref_mut().unwrap() = f;
        }
    }
}
pub fn Formant_getMinimumAndTime(me: &Formant, iformant: i64, tmin: f64, tmax: f64, unit: kFormant_unit, interpolate: i64, mut return_minimum: Option<&mut f64>, return_timeOfMinimum: &mut f64) -> R<()> {
    Sampled_getMinimumAndX(me, tmin, tmax, iformant << 1, unit.0 as i64, interpolate != 0, return_minimum.as_deref_mut(), Some(return_timeOfMinimum))?;
    if return_minimum.is_some() && *return_minimum.as_deref_mut().unwrap() <= 0.0 {
        *return_minimum.as_deref_mut().unwrap() = undefined;
    }
    Ok(())
}
pub fn Formant_getMinimum(me: &Formant, iformant: i64, tmin: f64, tmax: f64, unit: kFormant_unit, interpolate: i64) -> R<f64> {
    let mut minimum = 0.0;
    Formant_getMinimumAndTime(me, iformant, tmin, tmax, unit, interpolate, Some(&mut minimum), &mut 0.0)?;
    Ok(minimum)
}
pub fn Formant_getTimeOfMinimum(me: &Formant, iformant: i64, tmin: f64, tmax: f64, unit: kFormant_unit, interpolate: i64) -> R<f64> {
    let mut time = 0.0;
    Formant_getMinimumAndTime(me, iformant, tmin, tmax, unit, interpolate, None, &mut time)?;
    Ok(time)
}
pub fn Formant_getMaximumAndTime(me: &Formant, iformant: i64, tmin: f64, tmax: f64, unit: kFormant_unit, interpolate: i64, mut return_maximum: Option<&mut f64>, return_timeOfMaximum: &mut f64) -> R<()> {
    Sampled_getMaximumAndX(me, tmin, tmax, iformant << 1, unit.0 as i64, interpolate != 0, return_maximum.as_deref_mut(), Some(return_timeOfMaximum))?;
    if return_maximum.is_some() && *return_maximum.as_deref_mut().unwrap() <= 0.0 {
        *return_maximum.as_deref_mut().unwrap() = undefined;
    }
    Ok(())
}
pub fn Formant_getMaximum(me: &Formant, iformant: i64, tmin: f64, tmax: f64, unit: kFormant_unit, interpolate: i64) -> R<f64> {
    let mut maximum = 0.0;
    Formant_getMaximumAndTime(me, iformant, tmin, tmax, unit, interpolate, Some(&mut maximum), &mut 0.0)?;
    Ok(maximum)
}
pub fn Formant_getTimeOfMaximum(me: &Formant, iformant: i64, tmin: f64, tmax: f64, unit: kFormant_unit, interpolate: i64) -> R<f64> {
    let mut time = 0.0;
    Formant_getMaximumAndTime(me, iformant, tmin, tmax, unit, interpolate, None, &mut time)?;
    Ok(time)
}
pub fn Formant_getQuantile(me: &Formant, iformant: i64, quantile: f64, tmin: f64, tmax: f64, unit: kFormant_unit) -> R<f64> {
    Ok(Sampled_getQuantile(me, tmin, tmax, quantile, iformant << 1, unit.0 as i64)?)
}
pub fn Formant_getMean(me: &Formant, iformant: i64, tmin: f64, tmax: f64, unit: kFormant_unit) -> R<f64> {
    Ok(Sampled_getMean(me, tmin, tmax, iformant << 1, unit.0 as i64, true)?)
}
pub fn Formant_getStandardDeviation(me: &Formant, iformant: i64, mut tmin: f64, mut tmax: f64, unit: kFormant_unit) -> R<f64> {
    if iformant < 1 || isundef(tmin) || isundef(tmax) {
        return Ok(undefined);
    }
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    if !(Sampled_getWindowSamples(me, tmin, tmax, &mut itmin, &mut itmax) != 0) {
        return Ok(undefined);
    }
    let mean = Formant_getMean(me, iformant, tmin, tmax, unit)?;
    let mut sum = Largo::from(0.0);
    let mut n = 0;
    for iframe in itmin..=itmax {
        let frame = &me.frames[u(iframe)];
        if iformant > frame.numberOfFormants {
            continue;
        }
        let mut f = frame.formant[u(iformant)].frequency;
        if f == 0.0 {
            continue;
        }
        if unit == kFormant_unit::BARK {
            f = NUMhertzToBark(f);
        }
        n += 1;
        sum += Largo::from((f - mean) * (f - mean));
    }
    if n > 1 {
        return Ok(sqrt(sum.f64() / (n - 1) as f64));
    }
    Ok(undefined)
}
pub fn Formant_getValueAtTime(me: &Formant, iformant: i64, time: f64, unit: kFormant_unit) -> R<f64> {
    Ok(Sampled_getValueAtX(me, time, iformant << 1, unit.0 as i64, true)?)
}
pub fn Formant_getBandwidthAtTime(me: &Formant, iformant: i64, time: f64, unit: kFormant_unit) -> R<f64> {
    Ok(Sampled_getValueAtX(me, time, (iformant << 1) + 1, unit.0 as i64, true)?)
}
pub fn Formant_getQuantileOfBandwidth(me: &Formant, iformant: i64, quantile: f64, tmin: f64, tmax: f64, unit: kFormant_unit) -> R<f64> {
    Ok(Sampled_getQuantile(me, tmin, tmax, quantile, (iformant << 1) + 1, unit.0 as i64)?)
}
pub fn Formant_to_Matrix(me: &Formant, iformant: i64) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, 1.0, 1, 1.0, 1.0)?;
        for iframe in 1..=me.nx {
            let frame = &me.frames[u(iframe)];
            thee.z[p(1, iframe)] = (if iformant <= frame.numberOfFormants { frame.formant.get(u(iformant)).map_or(undefined, |x| x.frequency) } else { 0.0 });
        }
        Ok(thee)
    })().context(|| format!("{}: frequencies of formant {} not converted to Matrix.", messageName(me), iformant))
}
pub fn Formant_to_Matrix_bandwidths(me: &Formant, iformant: i64) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, 1.0, 1, 1.0, 1.0)?;
        for iframe in 1..=me.nx {
            let frame = &me.frames[u(iframe)];
            thee.z[p(1, iframe)] = (if iformant <= frame.numberOfFormants { frame.formant.get(u(iformant)).map_or(undefined, |x| x.bandwidth) } else { 0.0 });
        }
        Ok(thee)
    })().context(|| format!("{}: bandwidths of formant {} not converted to Matrix.", messageName(me), iformant))
}
// REVISAR: campo .bfCost; campo .dfCost; campo .formant; campo .my; campo .numberOfFormants; campo .refF; instrucción: esperaba ; y hay: Formant_Frame frame = & my my frames [ iframe ] ; if ( icand; instrucción: esperaba ; y hay: { struct fparm * me = ( struct fparm *; nombre frame; nombre struct
// REVISAR: campo .formant; campo .frequency; campo .my; campo .numberOfFormants; campo .octaveJumpCost; instrucción: esperaba ; y hay: Formant_Frame prevFrame = & my my frames [ iframe - 1 ] , curFrame; instrucción: esperaba ; y hay: { struct fparm * me = ( struct fparm *; nombre curFrame; nombre prevFrame; nombre struct
// REVISAR: campo .thy; instrucción: esperaba ; y hay: . numberOfFormants ) ; my thy frames [ iframe ] . formant [ itrack; instrucción: esperaba ; y hay: { struct fparm * me = ( struct fparm *; nombre struct
// REVISAR: campo .bfCost; campo .dfCost; campo .me; campo .octaveJumpCost; campo .refF; campo .thee; instrucción: esperaba ; y hay: Formant_getMinNumFormants ( me ) ; struct fparm parm ; Melder_require ( ntrack <= nformmin; nombre getLocalCost; nombre getTransitionCost; nombre parm; nombre putResult; nombre struct
pub fn Formant_tracker(me: &Formant, ntrack: i64, refF1: f64, refF2: f64, refF3: f64, refF4: f64, refF5: f64, dfCost: f64, bfCost: f64, octaveJumpCost: f64) -> R<Formant> {
    (|| -> R<Formant> {
        let nformmin = Formant_getMinNumFormants(me);
        if ntrack > nformmin { return throw(format!("Number of tracks ({ntrack}) should not exceed minimum number of formants ({nformmin}).")) }
        let mut thee = Formant_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, ntrack)?;
        let refF = [0.0, refF1, refF2, refF3, refF4, refF5];
        let dfCost = dfCost / 1000.0;   // por Hz
        let pistas = NUM_viterbi_multi(me.nx as usize, me.maxnFormants as usize, ntrack as usize,
            |iframe, icand, itrack| {
                let frame = &me.frames[iframe - 1];
                if icand as i64 > frame.numberOfFormants as i64 { return 1e30 }
                let candidate = &frame.formant[icand - 1];
                fma(dfCost, fabs(candidate.frequency - refF[itrack]), bfCost * candidate.bandwidth / candidate.frequency)
            },
            |iframe, icand1, icand2, _| {
                let (prev, cur) = (&me.frames[iframe - 2], &me.frames[iframe - 1]);
                if icand1 as i64 > prev.numberOfFormants as i64 || icand2 as i64 > cur.numberOfFormants as i64 { return 1e30 }
                octaveJumpCost * fabs(NUMlog2(prev.formant[icand1 - 1].frequency / cur.formant[icand2 - 1].frequency))
            })?;
        for (iframe, lugares) in pistas.iter().enumerate() {
            let frame = &mut thee.frames[iframe];
            frame.formant = lugares.iter().map(|l| me.frames[iframe].formant[l - 1].clone()).collect();
            frame.numberOfFormants = ntrack as _;
            frame.intensity = me.frames[iframe].intensity;
        }
        Ok(thee)
    })().context(|| format!("{}: not tracked.", messageName(me)))
}
pub fn Formant_downto_Table(me: &Formant, includeFrameNumbers: bool, includeTimes: bool, timeDecimals: i64, includeIntensity: bool, intensityDecimals: i64, includeNumberOfFormants: bool, frequencyDecimals: i64, includeBandwidths: bool) -> R<Table> {
    (|| -> R<Table> {
        let mut thee = Table_createWithoutColumnNames(me.nx, includeFrameNumbers as i64 + includeTimes as i64 + includeIntensity as i64 + includeNumberOfFormants as i64 + me.maxnFormants as i64 * (1 + includeBandwidths as i64))?;
        let mut icol = 0;
        if includeFrameNumbers {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "frame")?;
        }
        if includeTimes {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "time(s)")?;
        }
        if includeIntensity {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "intensity")?;
        }
        if includeNumberOfFormants {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "nformants")?;
        }
        for iformant in 1..=me.maxnFormants as i64 {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, &format!("F{}(Hz)", iformant))?;
            if includeBandwidths {
                Table_renameColumn_e(&mut thee, { icol += 1; icol }, &format!("B{}(Hz)", iformant))?;
            }
        }
        for iframe in 1..=me.nx {
            icol = 0;
            if includeFrameNumbers {
                Table_setNumericValue(&mut thee, iframe, { icol += 1; icol }, iframe as f64)?;
            }
            if includeTimes {
                Table_setStringValue(&mut thee, iframe, { icol += 1; icol }, &ftoa::fixed(fma((iframe - 1) as f64, me.dx, me.x1), timeDecimals))?;
            }
            let frame = &me.frames[u(iframe)];
            if includeIntensity {
                Table_setStringValue(&mut thee, iframe, { icol += 1; icol }, &ftoa::fixed(frame.intensity, intensityDecimals))?;
            }
            if includeNumberOfFormants {
                Table_setNumericValue(&mut thee, iframe, { icol += 1; icol }, frame.numberOfFormants as f64)?;
            }
            for iformant in 1..=frame.numberOfFormants {
                let formant = &frame.formant[u(iformant)];
                Table_setStringValue(&mut thee, iframe, { icol += 1; icol }, &ftoa::fixed(formant.frequency, frequencyDecimals))?;
                if includeBandwidths {
                    Table_setStringValue(&mut thee, iframe, { icol += 1; icol }, &ftoa::fixed(formant.bandwidth, frequencyDecimals))?;
                }
            }
            for iformant in frame.numberOfFormants + 1..=me.maxnFormants as i64 {
                Table_setNumericValue(&mut thee, iframe, { icol += 1; icol }, undefined)?;
                if includeBandwidths {
                    Table_setNumericValue(&mut thee, iframe, { icol += 1; icol }, undefined)?;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Table.", messageName(me)))
}
pub fn Formant_list(me: &Formant, includeFrameNumbers: bool, includeTimes: bool, timeDecimals: i64, includeIntensity: bool, intensityDecimals: i64, includeNumberOfFormants: bool, frequencyDecimals: i64, includeBandwidths: bool) -> R<()> {
    (|| -> R<()> {
        let table = Formant_downto_Table(me, includeFrameNumbers, includeTimes, timeDecimals, includeIntensity, intensityDecimals, includeNumberOfFormants, frequencyDecimals, includeBandwidths)?;
        Table_list(&table, false);
        Ok(())
    })().context(|| format!("{}: not listed.", messageName(me)))
}

