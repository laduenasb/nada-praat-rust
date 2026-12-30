// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/PointProcess_and_Sound.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn PointProcess_to_Sound_pulseTrain(me: &PointProcess, samplingFrequency: f64, adaptFactor: f64, adaptTime: f64, interpolationDepth: i64) -> R<Sound> {
    (|| -> R<Sound> {
        let sound_nt = 1 + Melder_ifloor((me.xmax - me.xmin) * samplingFrequency)?;
        let dt = 1.0 / samplingFrequency;
        let tmid = 0.5 * (me.xmin + me.xmax);
        let t1 = fma(-(0.5 * (sound_nt - 1) as f64), dt, tmid);
        let mut thee = Sound_create(1, me.xmin, me.xmax, sound_nt, dt, t1)?;
        for it in 1..=me.nt {
            let t = me.t[u(it)];
            let mut amplitude = 0.9;
            let mid = Sampled_xToNearestIndex(&thee, t)?;
            if it <= 2 || me.t[u(it - 2)] < me.t[u(it)] - adaptTime {
                amplitude *= adaptFactor;
                if it == 1 || me.t[u(it - 1)] < me.t[u(it)] - adaptTime {
                    amplitude *= adaptFactor;
                }
            }
            let mut begin = mid - interpolationDepth;
            let mut end = mid + interpolationDepth;
            if begin < 1 {
                begin = 1;
            }
            if end > thee.nx {
                end = thee.nx;
            }
            let mut angle = NUMpi * (Sampled_indexToX(&thee, begin) - t) / thee.dx;
            let mut halfampsinangle = 0.5 * amplitude * sin(angle);
            for j in begin..=end {
                if fabs(angle) < 1e-6 {
                    thee.z.row_mut(1 as usize)[u(j)] += amplitude;
                } else if angle < 0.0 {
                    thee.z.row_mut(1 as usize)[u(j)] += halfampsinangle * (1.0 + cos(angle / (mid - begin + 1) as f64)) / angle;
                } else {
                    thee.z.row_mut(1 as usize)[u(j)] += halfampsinangle * (1.0 + cos(angle / (end - mid + 1) as f64)) / angle;
                }
                angle += NUMpi;
                halfampsinangle = -halfampsinangle;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: pulse train not synthesized.", messageName(me)))
}
pub fn PointProcess_to_Sound_phonation(me: &PointProcess, samplingFrequency: f64, adaptFactor: f64, maximumPeriod: f64, openPhase: f64, collisionPhase: f64, power1: f64, power2: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let sound_nt = 1 + Melder_ifloor((me.xmax - me.xmin) * samplingFrequency)?;
        let dt = 1.0 / samplingFrequency;
        let tmid = 0.5 * (me.xmin + me.xmax);
        let t1 = fma(-(0.5 * (sound_nt - 1) as f64), dt, tmid);
        let a = (power1 + power2 + 1.0) / (power2 - power1);
        let mut thee = Sound_create(1, me.xmin, me.xmax, sound_nt, dt, t1)?;
        let mut re = openPhase - collisionPhase;
        if collisionPhase <= 0.0 {
            re = openPhase;
        } else {
            let xmaxFlow = pow(power1 / power2, 1.0 / (power2 - power1));
            let mut xleft = xmaxFlow;
            let mut xright = 1.0;
            for i in 1..=50 {
                let xmid = 0.5 * (xleft + xright);
                let gmid = pow(xmid, power1) - pow(xmid, power2);
                let gderivmid = fma(power1, pow(xmid, power1 - 1.0), -(power2 * pow(xmid, power2 - 1.0)));
                let fmid = -gmid / gderivmid;
                if fmid > collisionPhase / openPhase {
                    xleft = xmid;
                } else {
                    xright = xmid;
                }
                re = xmid * openPhase;
            }
        }
        for it in 1..=me.nt {
            let t = me.t[u(it)];
            let midSample = Sampled_xToNearestIndex(&thee, t)?;
            let mut period = undefined;
            if it >= 2 {
                period = me.t[u(it)] - me.t[u(it - 1)];
                if period > maximumPeriod {
                    period = undefined;
                }
            }
            if isundef(period) {
                if it < me.nt {
                    period = me.t[u(it + 1)] - me.t[u(it)];
                    if period > maximumPeriod {
                        period = undefined;
                    }
                }
                if isundef(period) {
                    period = 0.5 * maximumPeriod;
                }
            }
            let te = re * period;
            let unadaptedAmplitude = a / (period * openPhase);
            let amplitude = unadaptedAmplitude * (if it == 1 || me.t[u(it - 1)] < me.t[u(it)] - maximumPeriod { adaptFactor * adaptFactor } else { if it == 2 || me.t[u(it - 2)] < me.t[u(it - 1)] - maximumPeriod { adaptFactor } else { 1.0 } });
            {
                let mut beginSample = Melder_clippedLeft(1, midSample - Melder_ifloor(te / thee.dx)?);
                let mut endSample = Melder_clippedRight(midSample, thee.nx);
                for isamp in beginSample..=endSample {
                    let tsamp = fma((isamp - 1) as f64, thee.dx, thee.x1);
                    let mut phase = (tsamp - (t - te)) / (period * openPhase);
                    if phase > 0.0 {
                        thee.z.row_mut(1 as usize)[u(isamp)] = fma(amplitude, fma(power1, pow(phase, power1 - 1.0), -(power2 * pow(phase, power2 - 1.0))), thee.z.row_mut(1 as usize)[u(isamp)]);
                    }
                }
            }
            let phase = te / (period * openPhase);
            let flow = amplitude * (period * openPhase) * (pow(phase, power1) - pow(phase, power2));
            if flow > 0.0 {
                let flowDerivative = amplitude * fma(power1, pow(phase, power1 - 1.0), -(power2 * pow(phase, power2 - 1.0)));
                let ta = -flow / flowDerivative;
                let factorPerSample = exp(-thee.dx / ta);
                let beginSample = Melder_clippedLeft(1, midSample + 1);
                let endSample = Melder_clippedRight(midSample + Melder_ifloor(20.0 * ta / thee.dx)?, thee.nx);
                let mut value = flowDerivative * factorPerSample;
                for isamp in beginSample..=endSample {
                    thee.z.row_mut(1 as usize)[u(isamp)] += value;
                    value *= factorPerSample;
                }
            }
        }
        Vector_scale(&mut thee, 0.9)?;
        Ok(thee)
    })().context(|| format!("{}: not converted to Sound (phonation).", messageName(me)))
}

pub fn PointProcess_to_Sound_hum(me: &PointProcess) -> R<Sound> {
    let formant = [600.0, 1400.0, 2400.0, 3400.0, 4500.0, 5500.0];
    let bandwidth = [50.0, 100.0, 200.0, 300.0, 400.0, 500.0];
    (|| -> R<Sound> {
        let mut sound = PointProcess_to_Sound_pulseTrain(me, 44100.0, 0.7, 0.05, 30)?;
        Sound_filterWithFormants(&mut sound, me.xmin, me.xmax, 6, &formant, &bandwidth)?;
        Ok(sound)
    })().context(|| format!("{}: not converted to Sound (hum).", messageName(me)))
}
