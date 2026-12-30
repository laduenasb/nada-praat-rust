// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Pitch_to_PointProcess.cpp (Paul Boersma), sin los dibujos.
use super::*;
use praat_melder::progreso::{self, Progreso};
pub fn Pitch_to_PointProcess(pitch: &Pitch) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let pitchTier = Pitch_to_PitchTier(pitch)?;
        let point = PitchTier_Pitch_to_PointProcess(&pitchTier, pitch)?;
        Ok(point)
    })().context(|| format!("{}: not converted to PointProcess.", messageName(pitch)))
}
pub fn Pitch_getVoicedIntervalAfter(me: &Pitch, after: f64, tleft: &mut f64, tright: &mut f64) -> R<i64> {
    let mut ileft = Sampled_xToHighIndex(me, after)?;
    let mut iright = 0;
    if ileft > me.nx {
        return Ok(0);
    }
    if ileft < 1 {
        ileft = 1;
    }

    while ileft <= me.nx {
        if Pitch_isVoiced_i(me, ileft) {
            break;
        }
        ileft += 1;
    }
    if ileft > me.nx {
        return Ok(0);
    }
    iright = ileft;
    while iright <= me.nx {
        if !Pitch_isVoiced_i(me, iright) {
            break;
        }
        iright += 1;
    }
    iright -= 1;
    *tleft = fma(-0.5, me.dx, Sampled_indexToX(me, ileft));
    *tright = fma(0.5, me.dx, Sampled_indexToX(me, iright));
    if *tleft >= fma(-0.5, me.dx, me.xmax) {
        return Ok(0);
    }
    Melder_clipLeft(me.xmin, tleft);
    Melder_clipRight(tright, me.xmax);
    if *tright <= after {
        return Ok(0);
    }
    Ok(1)
}
pub fn findExtremum_3(channel1_base: &[f64], channel2_base: Option<&[f64]>, d: i64, n: i64, includeMaxima: bool, includeMinima: bool) -> f64 {
    // Al buscar el pulso siguiente el intervalo puede quedar por completo
    // después del sonido. Praat devuelve cero sin leer ninguna muestra.
    if n <= 0 { return 0.0 }
    let channel1 = &channel1_base[d as usize..];
    let hay = channel2_base.is_some(); let channel2 = channel2_base.map_or(&[][..], |x| &x[d as usize..]);
    let includeAll = (includeMaxima == includeMinima);
    let mut imin = 1;
    let mut imax = 1;
    let mut i = 0;
    let mut minimum = 0.0;
    let mut maximum = 0.0;
    if n < 3 {
        if n == 1 {
            return 1.0;
        } else {
            let x1 = (if hay { 0.5 * (channel1[u(1)] + channel2[u(1)]) } else { channel1[u(1)] });
            let x2 = (if hay { 0.5 * (channel1[u(2)] + channel2[u(2)]) } else { channel1[u(2)] });
            let xleft = (if includeAll { fabs(x1) } else { if includeMaxima { x1 } else { -x1 } });
            let xright = (if includeAll { fabs(x2) } else { if includeMaxima { x2 } else { -x2 } });
            if xleft > xright {
                return 1.0;
            } else if xleft < xright {
                return 2.0;
            } else {
                return 1.5;
            }
        }
    }
    maximum = (if hay { 0.5 * (channel1[u(1)] + channel2[u(1)]) } else { channel1[u(1)] });
    minimum = maximum;
    i = 2;
    while i <= n {
        let value = (if hay { 0.5 * (channel1[u(i)] + channel2[u(i)]) } else { channel1[u(i)] });
        if value < minimum {
            minimum = value;
            imin = i;
        }
        if value > maximum {
            maximum = value;
            imax = i;
        }
        i += 1;
    }
    if minimum == maximum {
        return 0.5 * (n as f64 + 1.0);
    }
    let iextr = if includeAll { (if fabs(minimum) > fabs(maximum) { imin } else { imax }) } else { if includeMaxima { imax } else { imin } };
    if iextr == 1 {
        return 1.0;
    }
    if iextr == n {
        return n as f64;
    }
    let valueMid = (if hay { 0.5 * (channel1[u(iextr)] + channel2[u(iextr)]) } else { channel1[u(iextr)] });
    let valueLeft = (if hay { 0.5 * (channel1[u(iextr - 1)] + channel2[u(iextr - 1)]) } else { channel1[u(iextr - 1)] });
    let valueRight = (if hay { 0.5 * (channel1[u(iextr + 1)] + channel2[u(iextr + 1)]) } else { channel1[u(iextr + 1)] });
    iextr as f64 + 0.5 * (valueRight - valueLeft) / (fma(2.0, valueMid, -valueLeft) - valueRight)
}
pub fn Sound_findExtremum(me: &Sound, tmin: f64, tmax: f64, includeMaxima: bool, includeMinima: bool) -> R<f64> {
    let imin = Melder_clippedLeft(1, Sampled_xToLowIndex(me, tmin)?);
    let imax = Melder_clippedRight(Sampled_xToHighIndex(me, tmax)?, me.nx);
    let iextremum = findExtremum_3(me.z.row(1), if me.ny > 1 { Some(me.z.row(2)) } else { None }, imin - 1, imax - imin + 1, includeMaxima, includeMinima);
    if iextremum != 0.0 {
        return Ok(fma(((imin - 1) as f64 + iextremum - 1.0), me.dx, me.x1));
    } else {
        return Ok(0.5 * (tmin + tmax));
    }
}
// REVISAR: continue en un for con avance propio; función NUMsqrt_a; nombre Melder_debug
pub fn Sound_findMaximumCorrelation(me: &Sound, t1: f64, windowLength: f64, tmin2: f64, tmax2: f64, tout: &mut f64, peak: &mut f64) -> R<f64> {
    let mut maximumCorrelation = -1.0;
    let mut r1_best = undefined;
    let mut r3_best = undefined;
    let mut ir = undefined;
    let mut r1 = 0.0;
    let mut r2 = 0.0;
    let mut r3 = 0.0;
    let halfWindowLength = 0.5 * windowLength;
    let ileft1 = Sampled_xToNearestIndex(me, t1 - halfWindowLength)?;
    let iright1 = Sampled_xToNearestIndex(me, t1 + halfWindowLength)?;
    let ileft2min = Sampled_xToLowIndex(me, tmin2 - halfWindowLength)?;
    let ileft2max = Sampled_xToHighIndex(me, tmax2 - halfWindowLength)?;
    *peak = 0.0;
    for ileft2 in ileft2min..=ileft2max {
        let mut norm1 = Largo::from(0.0);
        let mut norm2 = Largo::from(0.0);
        let mut product = Largo::from(0.0);
        let mut localPeak = 0.0;
        for ichan in 1..=me.ny {
            let mut i1 = ileft1;
            let mut i2 = ileft2;
            while i1 <= iright1 {
                if i1 < 1 || i1 > me.nx || i2 < 1 || i2 > me.nx {
                    i1 += 1; i2 += 1; continue;
                }
                let amp1 = me.z[p(ichan, i1)];
                let amp2 = me.z[p(ichan, i2)];
                norm1 += Largo::from(amp1 * amp1);
                norm2 += Largo::from(amp2 * amp2);
                product += Largo::from(amp1 * amp2);
                if fabs(amp2) > localPeak {
                    localPeak = fabs(amp2);
                }
                i1 += 1; i2 += 1;
            }
        }
        r1 = r2;
        r2 = r3;
        if norm1 == 0.0 || norm2 == 0.0 {
            r3 = 0.0;
        } else {
            r3 = product.f64() / sqrt((norm1 * norm2).f64());
        }
        if r2 > maximumCorrelation && r2 >= r1 && r2 >= r3 {
            r1_best = r1;
            maximumCorrelation = r2;
            r3_best = r3;
            ir = (ileft2 - 1) as f64;
            *peak = localPeak;
        }
    }
    if maximumCorrelation > -1.0 {
        let mut interpolatedPeakHeight = undefined;
        let d2r = (maximumCorrelation - r1_best) + (maximumCorrelation - r3_best);
        if d2r != 0.0 && !(Melder_debug == 57) {
            let dr = 0.5 * (r3_best - r1_best);
            interpolatedPeakHeight = maximumCorrelation + 0.5 * dr * dr / d2r;
            ir += dr / d2r;
        }
        let peakTime = fma((ir - ileft1 as f64), me.dx, t1);
        if peakTime >= tmin2 && peakTime <= tmax2 {
            *tout = peakTime;
            if isdefined(interpolatedPeakHeight) {
                maximumCorrelation = interpolatedPeakHeight;
            }
        } else {
            let middleDistanceToT1 = NUMsqrt_a((tmin2 - t1) * (tmax2 - t1));
            let middleTime = (if tmin2 < t1 { t1 - middleDistanceToT1 } else { t1 + middleDistanceToT1 });
            *tout = middleTime;
            if r3 > maximumCorrelation {
                maximumCorrelation = r3;
            }
        }
    }
    Ok(maximumCorrelation)
}
// REVISAR: función Melder_crash; nombre Pitch_LINEAR
pub fn Sound_Pitch_to_PointProcess_cc(sound: &Sound, pitch: &Pitch) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut point = PointProcess_create(sound.xmin, sound.xmax, 10)?;
        let mut t = pitch.xmin;
        let mut addedRight = -1e308;
        let globalPeak = Vector_getAbsoluteExtremum(sound, sound.xmin, sound.xmax, kVector_peakInterpolation::NONE);
        let _progreso = Progreso::nuevo("Sound & Pitch: To PointProcess (cc)...")?;

        while true {
            let mut tleft = 0.0;
            let mut tright = 0.0;
            if !(Pitch_getVoicedIntervalAfter(pitch, t, &mut tleft, &mut tright)? != 0) {
                break;
            }
            let tmiddle = 0.5 * (tleft + tright);
            progreso::avisa(
                (tmiddle - sound.xmin) / (sound.xmax - sound.xmin),
                "Sound & Pitch to PointProcess",
            )?;
            let f0middle = Pitch_getValueAtTime(pitch, tmiddle, kPitch_unit::HERTZ, Pitch_LINEAR != 0)?;
            if isundef(f0middle) {
                Melder_crash("Sound_Pitch_to_PointProcess_cc");
            }
            let mut tmax = Sound_findExtremum(sound, tmiddle - 0.5 / f0middle, tmiddle + 0.5 / f0middle, true, true)?;
            PointProcess_addPoint(&mut point, tmax)?;
            let tsave = tmax;

            while true {
                let mut f0 = Pitch_getValueAtTime(pitch, tmax, kPitch_unit::HERTZ, Pitch_LINEAR != 0)?;
                if isundef(f0) {
                    break;
                }
                let mut peak = 0.0;
                let mut correlation = Sound_findMaximumCorrelation(sound, tmax, 1.0 / f0, tmax - 1.25 / f0, tmax - 0.8 / f0, &mut tmax, &mut peak)?;
                if correlation == -1.0 {
                    tmax -= 1.0 / f0;
                }
                if tmax < tleft {
                    if correlation > 0.7 && peak > 0.023333 * globalPeak && tmax - addedRight > 0.8 / f0 {
                        PointProcess_addPoint(&mut point, tmax)?;
                    }
                    break;
                }
                if correlation > 0.3 && (peak == 0.0 || peak > 0.01 * globalPeak) {
                    if tmax - addedRight > 0.8 / f0 {
                        PointProcess_addPoint(&mut point, tmax)?;
                    }
                }
            }
            tmax = tsave;

            while true {
                let f0 = Pitch_getValueAtTime(pitch, tmax, kPitch_unit::HERTZ, Pitch_LINEAR != 0)?;
                if isundef(f0) {
                    break;
                }
                let mut peak = 0.0;
                let correlation = Sound_findMaximumCorrelation(sound, tmax, 1.0 / f0, tmax + 0.8 / f0, tmax + 1.25 / f0, &mut tmax, &mut peak)?;
                if correlation == -1.0 {
                    tmax += 1.0 / f0;
                }
                if tmax > tright {
                    if correlation > 0.7 && peak > 0.023333 * globalPeak {
                        PointProcess_addPoint(&mut point, tmax)?;
                        addedRight = tmax;
                    }
                    break;
                }
                if correlation > 0.3 && (peak == 0.0 || peak > 0.01 * globalPeak) {
                    PointProcess_addPoint(&mut point, tmax)?;
                    addedRight = tmax;
                }
            }
            t = tright;
        }
        Ok(point)
    })().context(|| format!("{} & {}: not converted to PointProcess (cc).", messageName(sound), messageName(pitch)))
}
// REVISAR: nombre Pitch_LINEAR
pub fn Sound_Pitch_to_PointProcess_peaks(sound: &Sound, pitch: &Pitch, includeMaxima: i64, includeMinima: i64) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut point = PointProcess_create(sound.xmin, sound.xmax, 10)?;
        let mut t = pitch.xmin;
        let mut addedRight = -1e308;
        let _progreso = Progreso::nuevo("Sound & Pitch: To PointProcess (peaks)...")?;

        while true {
            let mut tleft = 0.0;
            let mut tright = 0.0;
            if !(Pitch_getVoicedIntervalAfter(pitch, t, &mut tleft, &mut tright)? != 0) {
                break;
            }
            let tmiddle = 0.5 * (tleft + tright);
            progreso::avisa(
                (tmiddle - sound.xmin) / (sound.xmax - sound.xmin),
                "Sound & Pitch: To PointProcess",
            )?;
            let f0middle = Pitch_getValueAtTime(pitch, tmiddle, kPitch_unit::HERTZ, Pitch_LINEAR != 0)?;
            let mut tmax = Sound_findExtremum(sound, tmiddle - 0.5 / f0middle, tmiddle + 0.5 / f0middle, includeMaxima != 0, includeMinima != 0)?;
            PointProcess_addPoint(&mut point, tmax)?;
            let tsave = tmax;

            while true {
                let mut f0 = Pitch_getValueAtTime(pitch, tmax, kPitch_unit::HERTZ, Pitch_LINEAR != 0)?;
                if isundef(f0) {
                    break;
                }
                tmax = Sound_findExtremum(sound, tmax - 1.25 / f0, tmax - 0.8 / f0, includeMaxima != 0, includeMinima != 0)?;
                if tmax < tleft {
                    if tmax - addedRight > 0.8 / f0 {
                        PointProcess_addPoint(&mut point, tmax)?;
                    }
                    break;
                }
                if tmax - addedRight > 0.8 / f0 {
                    PointProcess_addPoint(&mut point, tmax)?;
                }
            }
            tmax = tsave;

            while true {
                let f0 = Pitch_getValueAtTime(pitch, tmax, kPitch_unit::HERTZ, Pitch_LINEAR != 0)?;
                if isundef(f0) {
                    break;
                }
                tmax = Sound_findExtremum(sound, tmax + 0.8 / f0, tmax + 1.25 / f0, includeMaxima != 0, includeMinima != 0)?;
                if tmax > tright {
                    PointProcess_addPoint(&mut point, tmax)?;
                    addedRight = tmax;
                    break;
                }
                PointProcess_addPoint(&mut point, tmax)?;
                addedRight = tmax;
            }
            t = tright;
        }
        Ok(point)
    })().context(|| format!("{} & {}: not converted to PointProcess (peaks).", messageName(sound), messageName(pitch)))
}

