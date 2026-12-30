// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/PitchTier_to_Sound.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn PitchTier_to_Sound_pulseTrain(me: &PitchTier, samplingFrequency: f64, adaptFactor: f64, adaptTime: f64, interpolationDepth: i64, hum: bool) -> R<Sound> {
    let formant = vec![0.0, 600.0, 1400.0, 2400.0, 3400.0, 4500.0, 5500.0];
    let bandwidth = vec![0.0, 50.0, 100.0, 200.0, 300.0, 400.0, 500.0];
    (|| -> R<Sound> {
        let point = PitchTier_to_PointProcess(me)?;
        let mut sound = PointProcess_to_Sound_pulseTrain(&point, samplingFrequency, adaptFactor, adaptTime, interpolationDepth)?;
        if hum {
            Sound_filterWithFormants(&mut sound, 0.0, 0.0, 6, &formant[1..], &bandwidth[1..])?;
        }
        Ok(sound)
    })().context(|| format!("{}: not converted to Sound (pulse train).", messageName(me)))
}
pub fn PitchTier_to_Sound_phonation(me: &PitchTier, samplingFrequency: f64, adaptFactor: f64, maximumPeriod: f64, openPhase: f64, collisionPhase: f64, power1: f64, power2: f64, hum: bool) -> R<Sound> {
    let formant = vec![0.0, 600.0, 1400.0, 2400.0, 3400.0, 4500.0, 5500.0];
    let bandwidth = vec![0.0, 50.0, 100.0, 200.0, 300.0, 400.0, 500.0];
    (|| -> R<Sound> {
        let point = PitchTier_to_PointProcess(me)?;
        let mut sound = PointProcess_to_Sound_phonation(&point, samplingFrequency, adaptFactor, maximumPeriod, openPhase, collisionPhase, power1, power2)?;
        if hum {
            Sound_filterWithFormants(&mut sound, 0.0, 0.0, 6, &formant[1..], &bandwidth[1..])?;
        }
        Ok(sound)
    })().context(|| format!("{}: not converted to Sound (phonation).", messageName(me)))
}
pub fn PitchTier_to_Sound_sine(me: &PitchTier, mut tmin: f64, mut tmax: f64, samplingFrequency: f64) -> R<Sound> {
    (|| -> R<Sound> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let numberOfSamples = 1 + Melder_ifloor((me.xmax - me.xmin) * samplingFrequency)?;
        let samplingPeriod = 1.0 / samplingFrequency;
        let tmid = (tmin + tmax) / 2.0;
        let t1 = fma(-(0.5 * (numberOfSamples - 1) as f64), samplingPeriod, tmid);
        let mut thee = Sound_create(1, tmin, tmax, numberOfSamples, samplingPeriod, t1)?;
        let mut phase = 0.0;
        for isamp in 2..=numberOfSamples {
            let tleft = fma((isamp as f64 - 1.5), samplingPeriod, t1);
            let fleft = RealTier_getValueAtTime(me, tleft);
            phase = fma(fleft, thee.dx, phase);
            thee.z[p(1, isamp)] = 0.5 * sin(2.0 * NUMpi * phase);
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Sound (sine).", messageName(me)))
}

