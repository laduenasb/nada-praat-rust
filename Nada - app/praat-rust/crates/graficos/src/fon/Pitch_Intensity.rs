// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Pitch_Intensity.cpp. Copyright (C) 1992-2007,2011,2014-2017,2019 Paul Boersma
use crate::comun::*;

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
pub fn Pitch_Intensity_draw(pitchObject: &Pitch, intensityObject: &Intensity, g: &mut Graphics, mut f1: f64, mut f2: f64, mut s1: f64, mut s2: f64, garnish: bool, connect: i64) -> R<()> {
    if f1 == f2 {
        Pitch_getExtrema(pitchObject, &mut f1, &mut f2);
    }
    if f1 == 0.0 {
        return Ok(());
    }
    if f1 == f2 {
        f1 -= 1.0;
        f2 += 1.0;
    }
    if s1 == s2 {
        Matrix_getWindowExtrema(intensityObject, 0, 0, 1, 1, &mut s1, &mut s2);
    }
    if s1 == s2 {
        s1 -= 1.0;
        s2 += 1.0;
    }
    g.Graphics_setWindow(f1, f2, s1, s2)?;
    g.Graphics_setInner();
    let mut previousPitchValue = undefined;
    let mut previousIntensityValue = undefined;
    let mut previousPitchFrameNumber = 0;
    for ipitchFrame in 1..=pitchObject.nx {
        let pitchMeasurementWillBeValid = Pitch_isVoiced_i(pitchObject, ipitchFrame);
        if !pitchMeasurementWillBeValid {
            continue;
        }
        let pitchFrame = &pitchObject.frames[u(ipitchFrame)];
        let winningPitchCandidateNumber = 1;
        let pitchValue = pitchFrame.candidates[u(winningPitchCandidateNumber)].frequency;
        let time = Sampled_indexToX(pitchObject, ipitchFrame);
        let onlyIntensityChannel = 1;
        let defaultUnit = 0;
        let intensityValue = Sampled_getValueAtX(intensityObject, time, onlyIntensityChannel, defaultUnit, true)?;
        let intensityMeasurementIsValid = isdefined(intensityValue);
        if !intensityMeasurementIsValid {
            continue;
        }
        let shouldSpeckle_mask = 1;
        let shouldCurve_mask = 2;
        if (connect & shouldSpeckle_mask) != 0 {
            g.Graphics_speckle(pitchValue, intensityValue);
        }
        if (connect & shouldCurve_mask) != 0 && isdefined(previousPitchValue) {
            if previousPitchFrameNumber >= 1 && previousPitchFrameNumber < ipitchFrame - 1 {
                g.Graphics_setLineType((1) as i32);
            }
            g.Graphics_line(previousPitchValue, previousIntensityValue, pitchValue, intensityValue);
            g.Graphics_setLineType((0) as i32);
        }
        previousPitchValue = pitchValue;
        previousIntensityValue = intensityValue;
        previousPitchFrameNumber = ipitchFrame;
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Fundamental frequency (Hz)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textLeft(true, "Intensity (dB)");
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
