// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/PitchTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn PitchTier_create(tmin: f64, tmax: f64) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        let mut me = PitchTier::default();
        RealTier_init(&mut me, tmin, tmax);
        Ok(me)
    })().context(|| "PitchTier not created.".into())
}
// REVISAR: nombre classPitchTier
pub fn PointProcess_upto_PitchTier(me: &PointProcess, frequency: f64) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        let thee = PointProcess_upto_RealTier::<PitchTier>(me, frequency)?;
        Ok(thee)
    })().context(|| format!("{}: not converted to PitchTier.", messageName(me)))
}
pub fn PitchTier_stylize(me: &mut PitchTier, frequencyResolution: f64, useSemitones: bool) {

    while true {
        let mut imin = 0;
        let mut dfmin = 1e308;
        for i in 2..=me.points.at.len() as i64 - 1 {
            let pm = &me.points.at[u(i)];
            let pl = &me.points.at[u(i - 1)];
            let pr = &me.points.at[u(i + 1)];
            let expectedFrequency = fma((pr.value - pl.value) / (pr.number - pl.number), (pm.number - pl.number), pl.value);
            let df = if useSemitones { 12.0 * fabs(log(pm.value / expectedFrequency)) / NUMln2 } else { fabs(pm.value - expectedFrequency) };
            if df < dfmin {
                imin = i;
                dfmin = df;
            }
        }
        if imin == 0 || dfmin > frequencyResolution {
            break;
        }
        me.points.at.remove(u(imin));
    }
}
pub fn PitchTier_shiftFrequencies(me: &mut PitchTier, tmin: f64, tmax: f64, shift: f64, unit: kPitch_unit) -> R<()> {
    (|| -> R<()> {
        for i in 1..=me.points.at.len() as i64 {
            let point = &mut me.points.at[u(i)];
            let mut frequency = point.value;
            if point.number < tmin || point.number > tmax {
                continue;
            }
            match unit {
                kPitch_unit::HERTZ => {
                    {
                        frequency += shift;
                        if frequency <= 0.0 {
                            return throw("The resulting frequency has to be greater than 0 Hz.");
                        }
                    }
                }
                kPitch_unit::MEL => {
                    {
                        frequency = NUMhertzToMel(frequency) + shift;
                        if frequency <= 0.0 {
                            return throw("The resulting frequency has to be greater than 0 mel.");
                        }
                        frequency = NUMmelToHertz(frequency);
                    }
                }
                kPitch_unit::LOG_HERTZ => {
                    {
                        frequency = pow(10.0, log10(frequency) + shift);
                    }
                }
                kPitch_unit::SEMITONES_1 => {
                    {
                        frequency = NUMsemitonesToHertz(NUMhertzToSemitones(frequency) + shift);
                    }
                }
                kPitch_unit::ERB => {
                    {
                        frequency = NUMhertzToErb(frequency) + shift;
                        if frequency <= 0.0 {
                            return throw("The resulting frequency has to be greater than 0 ERB.");
                        }
                        frequency = NUMerbToHertz(frequency);
                    }
                }
                _ => {}
            }
            point.value = frequency;
        }
        Ok(())
    })().context(|| format!("{}: not all frequencies were shifted.", messageName(me)))
}
pub fn PitchTier_multiplyFrequencies(me: &mut PitchTier, tmin: f64, tmax: f64, factor: f64) {
    for i in 1..=me.points.at.len() as i64 {
        let point = &mut me.points.at[u(i)];
        if point.number < tmin || point.number > tmax {
            continue;
        }
        point.value *= factor;
    }
}
pub fn RealTier_to_PitchTier(me: &RealTier) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        let mut thee = PitchTier::default();
        RealTier::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to PitchTier.", messageName(me)))
}

