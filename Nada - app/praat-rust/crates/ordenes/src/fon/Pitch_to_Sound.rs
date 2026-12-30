// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Pitch_to_Sound.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Pitch_to_Sound(me: &Pitch, tmin: f64, tmax: f64, hum: bool) -> R<Sound> {
    let formant = vec![0.0, 600.0, 1400.0, 2400.0, 3400.0, 4500.0, 5500.0];
    let bandwidth = vec![0.0, 50.0, 100.0, 200.0, 300.0, 400.0, 500.0];
    (|| -> R<Sound> {
        let point = Pitch_to_PointProcess(me)?;
        let mut sound = PointProcess_to_Sound_pulseTrain(&point, 44100.0, 0.7, 0.05, 30)?;
        if hum {
            Sound_filterWithFormants(&mut sound, tmin, tmax, 6, &formant[1..], &bandwidth[1..])?;
        }
        Ok(sound)
    })().context(|| format!("{}: not converted to Sound.", messageName(me)))
}
pub fn Pitch_to_Sound_sine(me: &Pitch, tmin: f64, tmax: f64, samplingFrequency: f64, roundToNearestZeroCrossings: bool) -> R<Sound> {
    (|| -> R<Sound> {
        let tier = Pitch_to_PitchTier(me)?;
        let mut sound = PitchTier_to_Sound_sine(&tier, tmin, tmax, samplingFrequency)?;
        let mut iframe = 1;
        let mut unvoicedMin = me.xmin;
        let mut unvoicedMax = fma((iframe as f64 - 1.5), me.dx, me.x1);

        while true {
            while !Pitch_isVoiced_i(me, iframe) {
                unvoicedMax = fma((iframe as f64 - 0.5), me.dx, me.x1);
                if { iframe += 1; iframe } > me.nx {
                    break;
                }
            }
            if unvoicedMax > unvoicedMin {
                Sound_setZero(&mut sound, unvoicedMin, unvoicedMax, roundToNearestZeroCrossings)?;
            }
            if iframe > me.nx {
                break;
            }
            while Pitch_isVoiced_i(me, iframe) {
                unvoicedMin = fma((iframe as f64 - 0.5), me.dx, me.x1);
                if { iframe += 1; iframe } > me.nx {
                    break;
                }
            }
            if iframe > me.nx {
                break;
            }
        }
        unvoicedMax = me.xmax;
        if unvoicedMax > unvoicedMin {
            Sound_setZero(&mut sound, unvoicedMin, unvoicedMax, roundToNearestZeroCrossings)?;
        }
        Ok(sound)
    })().context(|| format!("{}: not converted to Sound (sine).", messageName(me)))
}

