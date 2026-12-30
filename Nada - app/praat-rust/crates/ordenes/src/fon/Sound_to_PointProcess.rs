// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_to_PointProcess.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Sound_to_PointProcess_extrema(me: &Sound, channelNumber: i64, peakInterpolationType: kVector_peakInterpolation, includeMaxima: bool, includeMinima: bool) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut numberOfMaxima = 0;
        let mut numberOfMinima = 0;
        let y = me.z.row(channelNumber as usize);
        for i in 2..=me.nx - 1 {
            if includeMaxima && y[u(i)] > y[u(i - 1)] && y[u(i)] >= y[u(i + 1)] {
                numberOfMaxima += 1;
            }
            if includeMinima && y[u(i)] <= y[u(i - 1)] && y[u(i)] < y[u(i + 1)] {
                numberOfMinima += 1;
            }
        }
        let mut thee = PointProcess_create(me.xmin, me.xmax, numberOfMaxima + numberOfMinima)?;
        let interpolationDepth = kVector_peakInterpolation_to_interpolationDepth(peakInterpolationType);
        for i in 2..=me.nx - 1 {
            let mut time = 0.0;
            let mut i_real = 0.0;
            if includeMaxima && y[u(i)] > y[u(i - 1)] && y[u(i)] >= y[u(i + 1)] {
                NUMimproveMaximum(y, i, interpolationDepth, &mut i_real);
                time = fma((i_real - 1.0), me.dx, me.x1);
                PointProcess_addPoint(&mut thee, time)?;
            }
            if includeMinima && y[u(i)] <= y[u(i - 1)] && y[u(i)] < y[u(i + 1)] {
                NUMimproveMinimum(y, i, interpolationDepth, &mut i_real);
                time = fma((i_real - 1.0), me.dx, me.x1);
                PointProcess_addPoint(&mut thee, time)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: extrema not computed.", messageName(me)))
}
pub fn Sound_to_PointProcess_maxima(me: &Sound, channel: i64, peakInterpolationType: kVector_peakInterpolation) -> R<PointProcess> {
    Ok(Sound_to_PointProcess_extrema(me, channel, peakInterpolationType, true, false)?)
}
pub fn Sound_to_PointProcess_minima(me: &Sound, channel: i64, peakInterpolationType: kVector_peakInterpolation) -> R<PointProcess> {
    Ok(Sound_to_PointProcess_extrema(me, channel, peakInterpolationType, false, true)?)
}
pub fn Sound_to_PointProcess_allExtrema(me: &Sound, channel: i64, peakInterpolationType: kVector_peakInterpolation) -> R<PointProcess> {
    Ok(Sound_to_PointProcess_extrema(me, channel, peakInterpolationType, true, true)?)
}
// REVISAR: índice en f64
/// Con un canal que no existe, Praat lee fuera de los datos.
pub fn Sound_to_PointProcess_zeroes(me: &Sound, channel: i64, includeRaisers: bool, includeFallers: bool) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        if channel < 1 { return throw("The channel number should be at least 1.") }
        let mut numberOfRaisers = 0;
        let mut numberOfFallers = 0;
        let y = me.z.row(channel as usize);
        for i in 2..=me.nx {
            if includeRaisers && y[u(i - 1)] < 0.0 && y[u(i)] >= 0.0 {
                numberOfRaisers += 1;
            }
            if includeFallers && y[u(i - 1)] >= 0.0 && y[u(i)] < 0.0 {
                numberOfFallers += 1;
            }
        }
        let mut thee = PointProcess_create(me.xmin, me.xmax, numberOfRaisers + numberOfFallers)?;
        for i in 2..=me.nx {
            if (includeRaisers && y[u(i - 1)] < 0.0 && y[u(i)] >= 0.0) || (includeFallers && y[u(i - 1)] >= 0.0 && y[u(i)] < 0.0) {
                let time = Sampled_indexToX(me, i - 1) + me.dx * y[u(i - 1)] / (y[u(i - 1)] - y[u(i)]);
                PointProcess_addPoint(&mut thee, time)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: zeroes not computed.", messageName(me)))
}
pub fn Sound_to_PointProcess_periodic_cc(me: &mut Sound, fmin: f64, fmax: f64) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let pitch = Sound_to_Pitch(me, 0.0, fmin, fmax)?;
        let thee = Sound_Pitch_to_PointProcess_cc(me, &pitch)?;
        Ok(thee)
    })().context(|| format!("{}: periodic pulses (cc) not computed.", messageName(me)))
}
pub fn Sound_to_PointProcess_periodic_peaks(me: &mut Sound, fmin: f64, fmax: f64, includeMaxima: bool, includeMinima: bool) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let pitch = Sound_to_Pitch(me, 0.0, fmin, fmax)?;
        let thee = Sound_Pitch_to_PointProcess_peaks(me, &pitch, includeMaxima as i64, includeMinima as i64)?;
        Ok(thee)
    })().context(|| format!("{}: periodic pulses (peaks) not computed.", messageName(me)))
}

