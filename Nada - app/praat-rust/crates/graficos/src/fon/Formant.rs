// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Formant.cpp. Copyright (C) 1992-2009,2011,2012,2014-2020,2022-2025 Paul Boersma
use crate::comun::*;

pub fn Formant_getMinNumFormants(me: &Formant) -> i64 {
    let mut minNumFormants = 100000000;
    for iframe in 1..=me.nx {
        if me.frames[u(iframe)].numberOfFormants < minNumFormants {
            minNumFormants = me.frames[u(iframe)].numberOfFormants;
        }
    }
    minNumFormants
}
pub fn Formant_drawTracks(me: &Formant, g: &mut Graphics, mut tmin: f64, mut tmax: f64, fmax: f64, garnish: bool) -> R<()> {
    let ntrack = Formant_getMinNumFormants(me);
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    if !(Sampled_getWindowSamples(me, tmin, tmax, &mut itmin, &mut itmax) != 0) {
        return Ok(());
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(tmin, tmax, 0.0, fmax)?;
    for itrack in 1..=ntrack {
        for iframe in itmin..itmax {
            let curFrame = &me.frames[u(iframe)];
            let nextFrame = &me.frames[u(iframe + 1)];
            let x1 = Sampled_indexToX(me, iframe);
            let x2 = Sampled_indexToX(me, iframe + 1);
            let f1 = curFrame.formant[u(itrack)].frequency;
            let f2 = nextFrame.formant[u(itrack)].frequency;
            if isdefined(x1) && isdefined(f1) && isdefined(x2) && isdefined(f2) {
                g.Graphics_line(x1, f1, x2, f2);
            }
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_textLeft(true, "Formant frequency (Hz)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeftEvery(1.0, 1000.0, true, true, true)?;
    }
    Ok(())
}
pub fn Formant_drawSpeckles_inside(me: &Formant, g: &mut Graphics, mut tmin: f64, mut tmax: f64, fmin: f64, fmax: f64, suppress_dB: f64, oddColour: Colour, evenColour: Colour, drawWithContrast: bool) -> R<()> {
    let mut maximumIntensity = 0.0;
    let mut minimumIntensity = 0.0;
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    if !(Sampled_getWindowSamples(me, tmin, tmax, &mut itmin, &mut itmax) != 0) {
        return Ok(());
    }
    g.Graphics_setWindow(tmin, tmax, fmin, fmax)?;
    for iframe in itmin..=itmax {
        let frame = &me.frames[u(iframe)];
        if frame.intensity > maximumIntensity {
            maximumIntensity = frame.intensity;
        }
    }
    if maximumIntensity == 0.0 || suppress_dB <= 0.0 {
        minimumIntensity = 0.0;
    } else {
        minimumIntensity = maximumIntensity / pow(10.0, suppress_dB / 10.0);
    }
    for iframe in itmin..=itmax {
        let frame = &me.frames[u(iframe)];
        let x = Sampled_indexToX(me, iframe);
        if frame.intensity < minimumIntensity {
            continue;
        }
        for iformant in 1..=frame.numberOfFormants {
            let frequency = frame.formant[u(iformant)].frequency;
            if frequency >= fmin && frequency <= fmax {
                if drawWithContrast {
                    let original_speckleSize = g.Graphics_inqSpeckleSize();
                    g.Graphics_setSpeckleSize(1.111 * original_speckleSize);
                    g.Graphics_setColour(if iformant % 2 == 1 { evenColour } else { oddColour });
                    g.Graphics_speckle(x, frequency);
                    g.Graphics_setSpeckleSize(0.900 * original_speckleSize);
                    g.Graphics_setColour(if iformant % 2 == 1 { oddColour } else { evenColour });
                    g.Graphics_speckle(x, frequency);
                    g.Graphics_setSpeckleSize(original_speckleSize);
                    let original_lineWidth = g.Graphics_inqLineWidth();
                    let even = (iformant % 2 == 0);
                    let speckleSize = g.Graphics_inqSpeckleSize();
                    g.Graphics_setLineWidth(1.0);
                    if even {
                        g.Graphics_setColour(evenColour);
                        g.Graphics_fillCircle_mm(x, frequency, speckleSize * 1.4);
                        g.Graphics_setColour(oddColour);
                        g.Graphics_circle_mm(x, frequency, speckleSize * 1.4);
                    } else {
                        g.Graphics_setColour(oddColour);
                        g.Graphics_fillCircle_mm(x, frequency, speckleSize * 1.15);
                        g.Graphics_setColour(evenColour);
                        g.Graphics_circle_mm(x, frequency, speckleSize * 1.15);
                    }
                    g.Graphics_setLineWidth(original_lineWidth);
                } else {
                    g.Graphics_setColour(if iformant % 2 == 1 { oddColour } else { evenColour });
                    g.Graphics_speckle(x, frequency);
                }
            }
        }
    }
    Ok(())
}
pub fn Formant_drawSpeckles_inside_bis(me: &Formant, g: &mut Graphics, tmin: f64, tmax: f64, fmin: f64, fmax: f64, suppress_dB: f64) -> R<()> {
    Formant_drawSpeckles_inside(me, g, tmin, tmax, fmin, fmax, suppress_dB, g.Graphics_inqColour(), g.Graphics_inqColour(), false)?;
    Ok(())
}
pub fn Formant_drawSpeckles(me: &Formant, g: &mut Graphics, tmin: f64, tmax: f64, fmax: f64, suppress_dB: f64, garnish: bool) -> R<()> {
    g.Graphics_setInner();
    Formant_drawSpeckles_inside(me, g, tmin, tmax, 0.0, fmax, suppress_dB, Melder_BLACK, Melder_BLACK, false)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_textLeft(true, "Formant frequency (Hz)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeftEvery(1.0, 1000.0, true, true, true)?;
    }
    Ok(())
}
pub fn Formant_getExtrema(me: &Formant, iformant: i64, mut tmin: f64, mut tmax: f64, mut fmin: Option<&mut f64>, mut fmax: Option<&mut f64>) {
    if let Some(fmin) = fmin.as_deref_mut() {
        *fmin = 0.0;
    }
    if let Some(fmax) = fmax.as_deref_mut() {
        *fmax = 0.0;
    }
    if iformant < 1 {
        return;
    }
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    if !(Sampled_getWindowSamples(me, tmin, tmax, &mut itmin, &mut itmax) != 0) {
        return;
    }
    for iframe in itmin..=itmax {
        let frame = &me.frames[u(iframe)];
        if iformant > frame.numberOfFormants {
            continue;
        }
        let f = frame.formant[u(iformant)].frequency;
        if f == 0.0 {
            continue;
        }
        if fmin.is_some() && (f < *fmin.as_deref_mut().unwrap() || *fmin.as_deref_mut().unwrap() == 0.0) {
            *fmin.as_deref_mut().unwrap() = f;
        }
        if fmax.is_some() && f > *fmax.as_deref_mut().unwrap() {
            *fmax.as_deref_mut().unwrap() = f;
        }
    }
}
pub fn Formant_scatterPlot(me: &Formant, g: &mut Graphics, mut tmin: f64, mut tmax: f64, iformant1: i64, mut fmin1: f64, mut fmax1: f64, iformant2: i64, mut fmin2: f64, mut fmax2: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    if iformant1 < 1 || iformant2 < 1 {
        return Ok(());
    }
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    if !(Sampled_getWindowSamples(me, tmin, tmax, &mut itmin, &mut itmax) != 0) {
        return Ok(());
    }
    if fmax1 == fmin1 {
        Formant_getExtrema(me, iformant1, tmin, tmax, Some(&mut fmin1), Some(&mut fmax1));
    }
    if fmax1 == fmin1 {
        return Ok(());
    }
    if fmax2 == fmin2 {
        Formant_getExtrema(me, iformant2, tmin, tmax, Some(&mut fmin2), Some(&mut fmax2));
    }
    if fmax2 == fmin2 {
        return Ok(());
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(fmin1, fmax1, fmin2, fmax2)?;
    for iframe in itmin..=itmax {
        let frame = &me.frames[u(iframe)];
        if iformant1 > frame.numberOfFormants || iformant2 > frame.numberOfFormants {
            continue;
        }
        let x = frame.formant[u(iformant1)].frequency;
        let y = frame.formant[u(iformant2)].frequency;
        if x == 0.0 || y == 0.0 {
            continue;
        }
        g.Graphics_mark(x, y, size_mm, mark);
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, &format!("{}", format!("%%F_{} (Hz)", iformant1)));
        g.Graphics_textLeft(true, &format!("{}", format!("%%F_{} (Hz)", iformant2)));
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
