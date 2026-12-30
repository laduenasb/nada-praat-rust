// SPDX-License-Identifier: GPL-3.0-or-later
//! sensors/Electroglottogram.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn IntervalTier_insertBoundary(me: &mut IntervalTier, t: f64) -> R<()> {
    (|| -> R<()> {
        if (IntervalTier_hasTime(me, t) != 0) { return throw(format!("Cannot add a boundary at {} seconds, because there is already a boundary there.", ftoa::fixed(t, 6))); }
        let intervalNumber = IntervalTier_timeToIndex(me, t);
        if !(intervalNumber != 0) { return throw(format!("Cannot add a boundary at {} seconds, because this is outside the time domain of the intervals.", ftoa::fixed(t, 6))); }
        let interval = &mut me.intervals.at[u(intervalNumber)];
        let newInterval = TextInterval_create(t, interval.xmax, "")?;
        interval.xmax = t;
        inserta_tramo(me, newInterval);
        Ok(())
    })().context(|| format!("{}: boundary not inserted.", messageName(me)))
}
pub fn IntervalTier_setIntervalText(me: &mut IntervalTier, intervalNumber: i64, text: &str) -> R<()> {
    (|| -> R<()> {
        if !(intervalNumber >= 1 && intervalNumber <= me.intervals.at.len() as i64) { return throw(format!("Interval {} does not exist.", intervalNumber)); }
        let interval = &mut me.intervals.at[u(intervalNumber)];
        TextInterval_setText(interval, text)?;
        Ok(())
    })().context(|| format!("{}: interval text not set.", messageName(me)))
}
pub fn Electroglottogram_create(xmin: f64, xmax: f64, nx: i64, dx: f64, x1: f64) -> R<Electroglottogram> {
    (|| -> R<Electroglottogram> {
        let mut me = Electroglottogram::default();
        Matrix_init(&mut me, xmin, xmax, nx, dx, x1, 1.0, 1.0, 1.0 as i64, 1.0, 1.0)?;
        Ok(me)
    })().context(|| "Electroglottogram not created.".into())
}
pub fn Sound_extractElectroglottogram(me: &Sound, channel: i64, invert: bool) -> R<Electroglottogram> {
    (|| -> R<Electroglottogram> {
        if !(channel > 0 && channel <= me.ny) { return throw(format!("The channel number should be in the interval from 1 to {}", me.ny)); }
        let mut thee = Electroglottogram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        asigna(&mut thee.z.cells, me.z.row(channel as usize));
        if invert {
            for v_ in &mut thee.z.cells.iter_mut() { *v_ *= -1.0; }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Electroglottogram.", messageName(me)))
}
pub fn Electroglottogram_to_AmplitudeTier_levels(me: &mut Electroglottogram, pitchFloor: f64, pitchCeiling: f64, closingThreshold: f64, mut out_peaks: Option<&mut AmplitudeTier>, mut out_valleys: Option<&mut AmplitudeTier>) -> R<AmplitudeTier> {
    (|| -> R<AmplitudeTier> {
        let peakPositions = Sound_to_PointProcess_periodic_peaks(me, pitchFloor, pitchCeiling, true, false)?;
        let valleyPositions = Sound_to_PointProcess_periodic_peaks(me, pitchFloor, pitchCeiling, false, true)?;
        let peaks = PointProcess_Sound_to_AmplitudeTier_point(&peakPositions, me)?;
        let valleys = PointProcess_Sound_to_AmplitudeTier_point(&valleyPositions, me)?;
        let thee = Electroglottogram_and_AmplitudeTiers_getLevels(me, &peaks, &valleys, closingThreshold)?;
        if let Some(out_peaks) = out_peaks.as_deref_mut() {
            *out_peaks = peaks;
        }
        if let Some(out_valleys) = out_valleys.as_deref_mut() {
            *out_valleys = valleys;
        }
        Ok(thee)
    })().context(|| format!("{}: AmplitudeTier not created.", messageName(me)))
}
pub fn Electroglottogram_and_AmplitudeTiers_getLevels(me: &Electroglottogram, peaks: &AmplitudeTier, valleys: &AmplitudeTier, closingThreshold: f64) -> R<AmplitudeTier> {
    (|| -> R<AmplitudeTier> {
        if !(me.xmin == peaks.xmin && me.xmax == peaks.xmax) { return throw("The domains of the Electroglottogram and the peaks should be equal."); }
        if !(me.xmin == valleys.xmin && me.xmax == valleys.xmax) { return throw("The domains of the Electroglottogram and the valleys should be equal."); }
        if !(peaks.points.at.len() as i64 > 1 && valleys.points.at.len() as i64 > 1) { return throw("The AmplitudeTiers cannot be empty."); }
        if !(closingThreshold > 0.0 && closingThreshold < 1.0) { return throw("The closing threshold should be a number between 0.0 and 1.0."); }
        let mut thee = AmplitudeTier_create(me.xmin, me.xmax)?;
        let mut peakAmplitudeLeft = RealTier_getValueAtIndex(peaks, 1);
        let mut peakTimeLeft = peaks.points.at[u(1)].number;
        for ipoint in 2..=peaks.points.at.len() as i64 - 1 {
            let peakAmplitudeRight = RealTier_getValueAtIndex(peaks, ipoint);
            let peakTimeRight = peaks.points.at[u(ipoint)].number;
            let indexValley = AnyTier_timeToNearestIndex(valleys, peakTimeRight);
            let timeValley = valleys.points.at[u(indexValley)].number;
            if timeValley > peakTimeLeft && timeValley < peakTimeRight {
                let valleyAmplitude = RealTier_getValueAtIndex(valleys, indexValley);
                let amplitudeRange = peakAmplitudeLeft - valleyAmplitude;
                let level = fma(amplitudeRange, closingThreshold, valleyAmplitude);
                RealTier_addPoint(&mut thee, peakTimeLeft, level)?;
            }
            peakAmplitudeLeft = peakAmplitudeRight;
            peakTimeLeft = peakTimeRight;
        }
        Ok(thee)
    })().context(|| format!("{}: Levels not determined.", messageName(me)))
}
pub fn Electroglottogram_to_TextGrid_closedGlottis(me: &mut Electroglottogram, pitchFloor: f64, pitchCeiling: f64, closingThreshold: f64, peakThresholdFraction: f64) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        let mut peaks: AmplitudeTier = Default::default();
        let mut valleys: AmplitudeTier = Default::default();
        let levels = Electroglottogram_to_AmplitudeTier_levels(me, pitchFloor, pitchCeiling, closingThreshold, Some(&mut peaks), Some(&mut valleys))?;
        let maximum = RealTier_getMaximumValue(&peaks);
        let minimumPeakAmplitude = maximum * peakThresholdFraction;
        let mut thee = TextGrid_create(me.xmin, me.xmax, "closedGlottis", "")?;
        let intervalTier = tramos(&mut thee, 1);
        let mut previousOpeningTime = me.xmin;
        for ipoint in 1..=peaks.points.at.len() as i64 {
            let peak = &peaks.points.at[u(ipoint)];
            let peakPosition = peak.number;
            let peakAmplitude = peak.value;
            let mut closingTime = undefined;
            let mut openingTime = undefined;
            if peakAmplitude > minimumPeakAmplitude {
                let level = RealTier_getValueAtTime(&levels, peakPosition);
                closingTime = Vector_getNearestLevelCrossing(me, 1, peakPosition, level, kVectorSearchDirection::LEFT)?;
                openingTime = Vector_getNearestLevelCrossing(me, 1, peakPosition, level, kVectorSearchDirection::RIGHT)?;
                if isdefined(closingTime) && isdefined(openingTime) && closingTime != previousOpeningTime {
                    IntervalTier_insertBoundary(intervalTier, closingTime)?;
                    IntervalTier_insertBoundary(intervalTier, openingTime)?;
                    let midPoint = 0.5 * (closingTime + openingTime);
                    let intervalNumber = IntervalTier_timeToIndex(intervalTier, midPoint);
                    IntervalTier_setIntervalText(intervalTier, intervalNumber, "c")?;
                    previousOpeningTime = openingTime;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: TextTier not created.", messageName(me)))
}
pub fn Electroglottogram_firstCentralDifference(me: &Electroglottogram, peakAmplitude: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        thee.z[p(1, 1)] = 0.0;
        for i in 2..me.nx {
            thee.z[p(1, i)] = (me.z[p(1, i + 1)] - me.z[p(1, i - 1)]) / (2.0 * me.dx);
        }
        thee.z[p(1, me.nx)] = 0.0;
        if peakAmplitude != 0.0 {
            Vector_scale(&mut thee, peakAmplitude)?;
        }
        Ok(thee)
    })().context(|| format!("{}: cannot create the simple derivative of the Electroglottogram.", messageName(me)))
}
pub fn Electroglottogram_derivative(me: &Electroglottogram, lowPassFrequency: f64, smoothing: f64, peakAmplitude: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound_to_Spectrum(me, false)?;
        for ifreq in 1..=thee.nx {
            let frequency = Sampled_indexToX(&thee, ifreq);
            let im = thee.z[p(2, ifreq)];
            thee.z[p(2, ifreq)] = NUM2pi * frequency * thee.z[p(1, ifreq)];
            thee.z[p(1, ifreq)] = -NUM2pi * frequency * im;
        }
        Spectrum_passHannBand(&mut thee, 0.0, lowPassFrequency, smoothing);
        let mut him = Spectrum_to_Sound(&thee)?;
        if peakAmplitude != 0.0 {
            Vector_scale(&mut him, peakAmplitude)?;
        }
        Ok(him)
    })().context(|| format!("{}: cannot create the derivative of the Electroglottogram.", messageName(me)))
}
pub fn Electroglottogram_highPassFilter(me: &Electroglottogram, fromFrequency: f64, smoothing: f64) -> R<Electroglottogram> {
    (|| -> R<Electroglottogram> {
        let mut thee = copia(me);
        let mut spec = Sound_to_Spectrum(me, true)?;
        { let q = spec.xmax; Spectrum_passHannBand(&mut spec, fromFrequency, q, smoothing) }
        let him = Spectrum_to_Sound(&spec)?;
        { let n = thee.nx; asigna(thee.z.row_mut(1 as usize), part(&him.z.row(1 as usize), 1, n)) }
        Ok(thee)
    })().context(|| format!("{}: not high-pass filered.", messageName(me)))
}
pub fn Electroglottogram_to_Sound(me: &Electroglottogram) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        asigna(thee.z.row_mut(1 as usize), me.z.row(1 as usize));
        Ok(thee)
    })().context(|| format!("{}: not converted to Sound.", messageName(me)))
}
