// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Pitch_Intensity.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Pitch_getExtrema(me: &Pitch, minimum: &mut f64, maximum: &mut f64) {
    let mut extrema: MelderExtremaWithInit = Default::default();
    for i in 1..=me.nx {
        let frequency = me.frames[u(i)].candidates[u(1)].frequency;
        if frequency == 0.0 {
            continue;
        }
        extrema.update(frequency);
    }
    if extrema.isValid() {
        *minimum = extrema.min;
        *maximum = extrema.max;
    } else {
        *maximum = 0.0;
        *minimum = *maximum;
    }
}
pub fn Pitch_Intensity_getMean(thee: &Pitch, me: &Intensity) -> R<f64> {
    let mut numberOfValidLocalMeasurements = 0;
    let mut sumOfLocalValues = Largo::from(0.0);
    for iframe in 1..=me.nx {
        let time = Sampled_indexToX(me, iframe);
        let localMeasurentIsValid = Pitch_isVoiced_t(thee, time)?;
        if localMeasurentIsValid {
            let localValue = me.z[p(1, iframe)];
            sumOfLocalValues += Largo::from(localValue);
            numberOfValidLocalMeasurements += 1;
        }
    }
    Ok(if numberOfValidLocalMeasurements > 0 { sumOfLocalValues.f64() / numberOfValidLocalMeasurements as f64 } else { undefined })
}
pub fn Pitch_Intensity_getMeanAbsoluteSlope(thee: &Pitch, me: &Intensity) -> R<f64> {
    let mut numberOfValidLocalMeasurements = 0;
    let mut sumOfLocalAbsoluteSlopes = Largo::from(0.0);
    for iframe in 1..me.nx {
        let t1 = Sampled_indexToX(me, iframe);
        let t2 = t1 + me.dx;
        let localMeasurentIsValid = (Pitch_isVoiced_t(thee, t1)? && Pitch_isVoiced_t(thee, t2)?);
        if localMeasurentIsValid {
            let absoluteLocalSlope = fabs(me.z[p(1, iframe + 1)] - me.z[p(1, iframe)]);
            sumOfLocalAbsoluteSlopes += Largo::from(absoluteLocalSlope);
            numberOfValidLocalMeasurements += 1;
        }
    }
    sumOfLocalAbsoluteSlopes /= Largo::from(me.dx);
    Ok(if numberOfValidLocalMeasurements > 0 { sumOfLocalAbsoluteSlopes.f64() / numberOfValidLocalMeasurements as f64 } else { undefined })
}

