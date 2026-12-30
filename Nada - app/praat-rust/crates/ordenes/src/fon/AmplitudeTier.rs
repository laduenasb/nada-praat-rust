// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/AmplitudeTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn AmplitudeTier_create(tmin: f64, tmax: f64) -> R<AmplitudeTier> {
    (|| -> R<AmplitudeTier> {
        let mut me = AmplitudeTier::default();
        RealTier_init(&mut me, tmin, tmax);
        Ok(me)
    })().context(|| "AmplitudeTier not created.".into())
}
// REVISAR: nombre classAmplitudeTier
pub fn PointProcess_upto_AmplitudeTier(me: &PointProcess, soundPressure: f64) -> R<AmplitudeTier> {
    (|| -> R<AmplitudeTier> {
        let thee = PointProcess_upto_RealTier::<AmplitudeTier>(me, soundPressure)?;
        Ok(thee)
    })().context(|| format!("{}: not converted to AmplitudeTier.", messageName(me)))
}
pub fn RealTier_to_AmplitudeTier(me: &RealTier) -> R<AmplitudeTier> {
    (|| -> R<AmplitudeTier> {
        let mut thee = AmplitudeTier::default();
        RealTier::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to AmplitudeTier.", messageName(me)))
}
pub fn IntensityTier_to_AmplitudeTier(me: &IntensityTier) -> R<AmplitudeTier> {
    (|| -> R<AmplitudeTier> {
        let mut thee = AmplitudeTier::default();
        RealTier::v1_copy(me, &mut thee);
        for i in 1..=thee.points.at.len() as i64 {
            let point = &mut thee.points.at[u(i)];
            point.value = pow(10.0, point.value / 20.0) * 2.0e-5;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to AmplitudeTier.", messageName(me)))
}
pub fn AmplitudeTier_to_IntensityTier(me: &AmplitudeTier, threshold_dB: f64) -> R<IntensityTier> {
    (|| -> R<IntensityTier> {
        let threshold_Pa = pow(10.0, threshold_dB / 20.0) * 2.0e-5;
        let mut thee = IntensityTier::default();
        RealTier::v1_copy(me, &mut thee);
        for i in 1..=thee.points.at.len() as i64 {
            let point = &mut thee.points.at[u(i)];
            let absoluteValue = fabs(point.value);
            point.value = (if absoluteValue <= threshold_Pa { threshold_dB } else { 20.0 * log10(absoluteValue / 2.0e-5) });
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to IntensityTier.", messageName(me)))
}
pub fn AmplitudeTier_downto_TableOfReal(me: &AmplitudeTier) -> R<TableOfReal> {
    Ok(RealTier_downto_TableOfReal(me, "Time (s)", "Sound pressure (Pa)")?)
}
pub fn Sound_AmplitudeTier_multiply_inplace(me: &mut Sound, amplitude: &AmplitudeTier) {
    if amplitude.points.at.len() as i64 == 0 {
        return;
    }
    for isamp in 1..=me.nx {
        let t = fma((isamp - 1) as f64, me.dx, me.x1);
        let factor = RealTier_getValueAtTime(amplitude, t);
        for channel in 1..=me.ny {
            me.z[p(channel, isamp)] *= factor;
        }
    }
}
pub fn Sound_AmplitudeTier_multiply(me: &Sound, amplitude: &AmplitudeTier) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        Sound_AmplitudeTier_multiply_inplace(&mut thee, amplitude);
        Vector_scale(&mut thee, 0.9)?;
        Ok(thee)
    })().context(|| format!("{}: not multiplied by {}.", messageName(me), messageName(amplitude)))
}
pub fn PointProcess_Sound_to_AmplitudeTier_point(me: &PointProcess, you: &Sound) -> R<AmplitudeTier> {
    (|| -> R<AmplitudeTier> {
        let peaks = &PointProcess_getWindowPoints(me, me.xmin, me.xmax);
        if peaks.size() < 3 {
            return nulo();
        }
        let mut him = AmplitudeTier_create(me.xmin, me.xmax)?;
        for i in peaks.first..=peaks.last {
            let value = Vector_getValueAtX(you, me.t[u(i)], Vector_CHANNEL_AVERAGE, kVector_valueInterpolation::SINC700);
            if isdefined(value) {
                RealTier_addPoint(&mut him, me.t[u(i)], value)?;
            }
        }
        Ok(him)
    })().context(|| format!("{} & {}: not converted to AmplitudeTier.", messageName(me), messageName(you)))
}
pub fn Sound_getHannWindowedRms(me: &Sound, tmid: f64, widthLeft: f64, widthRight: f64) -> f64 {
    let mut imin = 0;
    let mut imax = 0;
    if Sampled_getWindowSamples(me, tmid - widthLeft, tmid + widthRight, &mut imin, &mut imax) < 3 {
        return undefined;
    }
    let mut sumOfSquares = Largo::from(0.0);
    let mut windowSumOfSquares = Largo::from(0.0);
    for i in imin..=imax {
        let t = fma((i - 1) as f64, me.dx, me.x1);
        let width = if t < tmid { widthLeft } else { widthRight };
        let windowPhase = (t - tmid) / width;
        let window = fma(0.5, cos(NUMpi * windowPhase), 0.5);
        let windowedValue = (if me.ny == 1 { me.z[p(1, i)] } else { 0.5 * (me.z[p(1, i)] + me.z[p(2, i)]) }) * window;
        sumOfSquares += Largo::from(sqr(windowedValue));
        windowSumOfSquares += Largo::from(sqr(window));
    }
    sqrt((sumOfSquares / windowSumOfSquares).f64())
}
pub fn PointProcess_Sound_to_AmplitudeTier_period(me: &PointProcess, you: &Sound, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64) -> R<AmplitudeTier> {
    (|| -> R<AmplitudeTier> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let peaks = &PointProcess_getWindowPoints(me, tmin, tmax);
        if peaks.size() < 3 {
            return throw(format!("Too few pulses between {} and {} seconds.", d(tmin), d(tmax)));
        }
        let mut him = AmplitudeTier_create(tmin, tmax)?;
        for i in peaks.first + 1..peaks.last {
            let p1 = me.t[u(i)] - me.t[u(i - 1)];
            let p2 = me.t[u(i + 1)] - me.t[u(i)];
            let intervalFactor = (if p1 > p2 { p1 / p2 } else { p2 / p1 });
            if pmin == pmax || (p1 >= pmin && p1 <= pmax && p2 >= pmin && p2 <= pmax && intervalFactor <= maximumPeriodFactor) {
                let peak = Sound_getHannWindowedRms(you, me.t[u(i)], 0.2 * p1, 0.2 * p2);
                if isdefined(peak) && peak > 0.0 {
                    RealTier_addPoint(&mut him, me.t[u(i)], peak)?;
                }
            }
        }
        Ok(him)
    })().context(|| format!("{} & {}: not converted to AmplitudeTier.", messageName(me), messageName(you)))
}
// REVISAR: campo .number; campo .value; índice en o:RealPoint
pub fn AmplitudeTier_getShimmer_local_u(me: &AmplitudeTier, pmin: f64, pmax: f64, maximumAmplitudeFactor: f64) -> f64 {
    let mut numberOfPeaks = 0;
    let mut numerator = Largo::from(0.0);
    let mut denominator = Largo::from(0.0);
    let points = &me.points.at;
    for i in 2..=me.points.at.len() as i64 {
        let p = points[u(i)].number - points[u(i - 1)].number;
        if pmin == pmax || (p >= pmin && p <= pmax) {
            let a1 = points[u(i - 1)].value;
            let a2 = points[u(i)].value;
            let amplitudeFactor = (if a1 > a2 { a1 / a2 } else { a2 / a1 });
            if amplitudeFactor <= maximumAmplitudeFactor {
                numerator += Largo::from(fabs(a1 - a2));
                numberOfPeaks += 1;
            }
        }
    }
    if numberOfPeaks < 1 {
        return undefined;
    }
    numerator /= Largo::entero(numberOfPeaks);
    numberOfPeaks = 0;
    for i in 1..me.points.at.len() as i64 {
        denominator += Largo::from(points[u(i)].value);
        numberOfPeaks += 1;
    }
    denominator /= Largo::entero(numberOfPeaks);
    if denominator == 0.0 {
        return undefined;
    }
    (numerator / denominator).f64()
}
// REVISAR: campo .number; campo .value; índice en o:RealPoint
pub fn AmplitudeTier_getShimmer_local_dB_u(me: &AmplitudeTier, pmin: f64, pmax: f64, maximumAmplitudeFactor: f64) -> f64 {
    let mut numberOfPeaks = 0;
    let mut result = Largo::from(0.0);
    let points = &me.points.at;
    for i in 2..=me.points.at.len() as i64 {
        let p = points[u(i)].number - points[u(i - 1)].number;
        if pmin == pmax || (p >= pmin && p <= pmax) {
            let a1 = points[u(i - 1)].value;
            let a2 = points[u(i)].value;
            let amplitudeFactor = (if a1 > a2 { a1 / a2 } else { a2 / a1 });
            if amplitudeFactor <= maximumAmplitudeFactor {
                result += Largo::from(fabs(log10(a1 / a2)));
                numberOfPeaks += 1;
            }
        }
    }
    if numberOfPeaks < 1 {
        return undefined;
    }
    result /= Largo::entero(numberOfPeaks);
    (Largo::from(20.0) * result).f64()
}
// REVISAR: campo .number; campo .value; índice en o:RealPoint
pub fn AmplitudeTier_getShimmer_apq3_u(me: &AmplitudeTier, pmin: f64, pmax: f64, maximumAmplitudeFactor: f64) -> f64 {
    let mut numberOfPeaks = 0;
    let mut numerator = Largo::from(0.0);
    let mut denominator = Largo::from(0.0);
    let points = &me.points.at;
    for i in 2..=me.points.at.len() as i64 - 1 {
        let p1 = points[u(i)].number - points[u(i - 1)].number;
        let p2 = points[u(i + 1)].number - points[u(i)].number;
        if pmin == pmax || (p1 >= pmin && p1 <= pmax && p2 >= pmin && p2 <= pmax) {
            let a1 = points[u(i - 1)].value;
            let a2 = points[u(i)].value;
            let a3 = points[u(i + 1)].value;
            let f1 = (if a1 > a2 { a1 / a2 } else { a2 / a1 });
            let f2 = (if a2 > a3 { a2 / a3 } else { a3 / a2 });
            if f1 <= maximumAmplitudeFactor && f2 <= maximumAmplitudeFactor {
                let threePointAverage = (a1 + a2 + a3) / 3.0;
                numerator += Largo::from(fabs(a2 - threePointAverage));
                numberOfPeaks += 1;
            }
        }
    }
    if numberOfPeaks < 1 {
        return undefined;
    }
    numerator /= Largo::entero(numberOfPeaks);
    numberOfPeaks = 0;
    for i in 1..me.points.at.len() as i64 {
        denominator += Largo::from(points[u(i)].value);
        numberOfPeaks += 1;
    }
    denominator /= Largo::entero(numberOfPeaks);
    if denominator == 0.0 {
        return undefined;
    }
    (numerator / denominator).f64()
}
// REVISAR: campo .number; campo .value; índice en o:RealPoint
pub fn AmplitudeTier_getShimmer_apq5_u(me: &AmplitudeTier, pmin: f64, pmax: f64, maximumAmplitudeFactor: f64) -> f64 {
    let mut numberOfPeaks = 0;
    let mut numerator = Largo::from(0.0);
    let mut denominator = Largo::from(0.0);
    let points = &me.points.at;
    for i in 3..=me.points.at.len() as i64 - 2 {
        let p1 = points[u(i - 1)].number - points[u(i - 2)].number;
        let p2 = points[u(i)].number - points[u(i - 1)].number;
        let p3 = points[u(i + 1)].number - points[u(i)].number;
        let p4 = points[u(i + 2)].number - points[u(i + 1)].number;
        if pmin == pmax || (p1 >= pmin && p1 <= pmax && p2 >= pmin && p2 <= pmax && p3 >= pmin && p3 <= pmax && p4 >= pmin && p4 <= pmax) {
            let a1 = points[u(i - 2)].value;
            let a2 = points[u(i - 1)].value;
            let a3 = points[u(i)].value;
            let a4 = points[u(i + 1)].value;
            let a5 = points[u(i + 2)].value;
            let f1 = (if a1 > a2 { a1 / a2 } else { a2 / a1 });
            let f2 = (if a2 > a3 { a2 / a3 } else { a3 / a2 });
            let f3 = (if a3 > a4 { a3 / a4 } else { a4 / a3 });
            let f4 = (if a4 > a5 { a4 / a5 } else { a5 / a4 });
            if f1 <= maximumAmplitudeFactor && f2 <= maximumAmplitudeFactor && f3 <= maximumAmplitudeFactor && f4 <= maximumAmplitudeFactor {
                let fivePointAverage = ((a1 + a2 + a3) + (a4 + a5)) / 5.0;
                numerator += Largo::from(fabs(a3 - fivePointAverage));
                numberOfPeaks += 1;
            }
        }
    }
    if numberOfPeaks < 1 {
        return undefined;
    }
    numerator /= Largo::entero(numberOfPeaks);
    numberOfPeaks = 0;
    for i in 1..me.points.at.len() as i64 {
        denominator += Largo::from(points[u(i)].value);
        numberOfPeaks += 1;
    }
    denominator /= Largo::entero(numberOfPeaks);
    if denominator == 0.0 {
        return undefined;
    }
    (numerator / denominator).f64()
}
// REVISAR: campo .number; campo .value; índice en o:RealPoint
pub fn AmplitudeTier_getShimmer_apq11_u(me: &AmplitudeTier, pmin: f64, pmax: f64, maximumAmplitudeFactor: f64) -> f64 {
    let mut numberOfPeaks = 0;
    let mut numerator = Largo::from(0.0);
    let mut denominator = Largo::from(0.0);
    let points = &me.points.at;
    for i in 6..=me.points.at.len() as i64 - 5 {
        let p1 = points[u(i - 4)].number - points[u(i - 5)].number;
        let p2 = points[u(i - 3)].number - points[u(i - 4)].number;
        let p3 = points[u(i - 2)].number - points[u(i - 3)].number;
        let p4 = points[u(i - 1)].number - points[u(i - 2)].number;
        let p5 = points[u(i)].number - points[u(i - 1)].number;
        let p6 = points[u(i + 1)].number - points[u(i)].number;
        let p7 = points[u(i + 2)].number - points[u(i + 1)].number;
        let p8 = points[u(i + 3)].number - points[u(i + 2)].number;
        let p9 = points[u(i + 4)].number - points[u(i + 3)].number;
        let p10 = points[u(i + 5)].number - points[u(i + 4)].number;
        if pmin == pmax || (p1 >= pmin && p1 <= pmax && p2 >= pmin && p2 <= pmax && p3 >= pmin && p3 <= pmax && p4 >= pmin && p4 <= pmax && p5 >= pmin && p5 <= pmax && p6 >= pmin && p6 <= pmax && p7 >= pmin && p7 <= pmax && p8 >= pmin && p8 <= pmax && p9 >= pmin && p9 <= pmax && p10 >= pmin && p10 <= pmax) {
            let a1 = points[u(i - 5)].value;
            let a2 = points[u(i - 4)].value;
            let a3 = points[u(i - 3)].value;
            let a4 = points[u(i - 2)].value;
            let a5 = points[u(i - 1)].value;
            let a6 = points[u(i)].value;
            let a7 = points[u(i + 1)].value;
            let a8 = points[u(i + 2)].value;
            let a9 = points[u(i + 3)].value;
            let a10 = points[u(i + 4)].value;
            let a11 = points[u(i + 5)].value;
            let f1 = (if a1 > a2 { a1 / a2 } else { a2 / a1 });
            let f2 = (if a2 > a3 { a2 / a3 } else { a3 / a2 });
            let f3 = (if a3 > a4 { a3 / a4 } else { a4 / a3 });
            let f4 = (if a4 > a5 { a4 / a5 } else { a5 / a4 });
            let f5 = (if a5 > a6 { a5 / a6 } else { a6 / a5 });
            let f6 = (if a6 > a7 { a6 / a7 } else { a7 / a6 });
            let f7 = (if a7 > a8 { a7 / a8 } else { a8 / a7 });
            let f8 = (if a8 > a9 { a8 / a9 } else { a9 / a8 });
            let f9 = (if a9 > a10 { a9 / a10 } else { a10 / a9 });
            let f10 = (if a10 > a11 { a10 / a11 } else { a11 / a10 });
            if f1 <= maximumAmplitudeFactor && f2 <= maximumAmplitudeFactor && f3 <= maximumAmplitudeFactor && f4 <= maximumAmplitudeFactor && f5 <= maximumAmplitudeFactor && f6 <= maximumAmplitudeFactor && f7 <= maximumAmplitudeFactor && f8 <= maximumAmplitudeFactor && f9 <= maximumAmplitudeFactor && f10 <= maximumAmplitudeFactor {
                let elevenPointAverage = (((a1 + a2 + a3) + (a4 + a5 + a6)) + ((a7 + a8 + a9) + (a10 + a11))) / 11.0;
                numerator += Largo::from(fabs(a6 - elevenPointAverage));
                numberOfPeaks += 1;
            }
        }
    }
    if numberOfPeaks < 1 {
        return undefined;
    }
    numerator /= Largo::entero(numberOfPeaks);
    numberOfPeaks = 0;
    for i in 1..me.points.at.len() as i64 {
        denominator += Largo::from(points[u(i)].value);
        numberOfPeaks += 1;
    }
    denominator /= Largo::entero(numberOfPeaks);
    if denominator == 0.0 {
        return undefined;
    }
    (numerator / denominator).f64()
}
pub fn AmplitudeTier_getShimmer_dda_u(me: &AmplitudeTier, pmin: f64, pmax: f64, maximumAmplitudeFactor: f64) -> f64 {
    let apq3 = AmplitudeTier_getShimmer_apq3_u(me, pmin, pmax, maximumAmplitudeFactor);
    (if isdefined(apq3) { 3.0 * apq3 } else { undefined })
}
pub fn AmplitudeTier_to_Sound(me: &AmplitudeTier, samplingFrequency: f64, interpolationDepth: i64) -> R<Sound> {
    (|| -> R<Sound> {
        let sound_nt = 1 + Melder_ifloor((me.xmax - me.xmin) * samplingFrequency)?;
        let dt = 1.0 / samplingFrequency;
        let tmid = (me.xmin + me.xmax) / 2.0;
        let t1 = fma(-(0.5 * (sound_nt - 1) as f64), dt, tmid);
        let mut you = Sound_create(1, me.xmin, me.xmax, sound_nt, dt, t1)?;
        
        for it in 1..=me.points.at.len() as i64 {
            let point = &me.points.at[u(it)];
            let t = point.number;
            let amplitude = point.value;
            let mid = Sampled_xToNearestIndex(&you, t)?;
            let begin = Melder_clippedLeft(1, mid - interpolationDepth);
            let end = Melder_clippedRight(mid + interpolationDepth, you.nx);
            let mut angle = NUMpi * (Sampled_indexToX(&you, begin) - t) / you.dx;
            let mut halfampsinangle = 0.5 * amplitude * sin(angle);
            for j in begin..=end {
                if fabs(angle) < 1e-6 {
                    you.z[p(1, j)] += amplitude;
                } else if angle < 0.0 {
                    you.z[p(1, j)] += halfampsinangle * (1.0 + cos(angle / (mid - begin + 1) as f64)) / angle;
                } else {
                    you.z[p(1, j)] += halfampsinangle * (1.0 + cos(angle / (end - mid + 1) as f64)) / angle;
                }
                angle += NUMpi;
                halfampsinangle = -halfampsinangle;
            }
        }
        Ok(you)
    })().context(|| format!("{}: not converted to Sound.", messageName(me)))
}

