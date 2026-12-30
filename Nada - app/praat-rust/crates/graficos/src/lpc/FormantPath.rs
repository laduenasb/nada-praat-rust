// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/FormantPath.cpp. Copyright (C) 2020-2025 David Weenink
use crate::comun::*;

pub fn FormantPath_getPathTierIndicesRange(me: &FormantPath, tmin: f64, tmax: f64) -> MelderIntegerRange {
    let mut range = MelderIntegerRange { first: 1, last: 1 };
    let intervalTier = como::<IntervalTier>(&*me.path.as_ref().unwrap().tiers.as_ref().unwrap().items[u(1)]);
    range.first = alg::IntervalTier_timeToLowIndex(intervalTier, tmin);
    range.last = alg::IntervalTier_timeToHighIndex(intervalTier, tmax);
    range
}
pub fn Formant_speckles_inside(me: &Formant, g: &mut Graphics, mut tmin: f64, mut tmax: f64, fmin: f64, fmax: f64, mut fromFormant: i64, mut toFormant: i64, suppress_dB: f64, drawBandWidths: bool, oddNumberedFormants: Colour, evenNumberedFormants: Colour) -> R<()> {
    let mut maximumIntensity = 0.0;
    let mut minimumIntensity = 0.0;
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut ifmin = 0;
    let mut ifmax = 0;
    if !(Sampled_getWindowSamples(me, tmin, tmax, &mut ifmin, &mut ifmax) != 0) {
        return Ok(());
    }
    if fromFormant == 0 && toFormant == 0 {
        fromFormant = 1;
        toFormant = me.maxnFormants as i64;
    }
    g.Graphics_setWindow(tmin, tmax, fmin, fmax)?;
    for iframe in ifmin..=ifmax {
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
    for iframe in ifmin..=ifmax {
        let frame = &me.frames[u(iframe)];
        let x = Sampled_indexToX(me, iframe);
        if frame.intensity < minimumIntensity {
            continue;
        }
        for iformant in (fromFormant..=min(frame.numberOfFormants, toFormant)).rev() {
            let frequency = frame.formant[u(iformant)].frequency;
            g.Graphics_setColour(if iformant % 2 == 1 { oddNumberedFormants } else { evenNumberedFormants });
            if frequency >= fmin && frequency <= fmax {
                g.Graphics_speckle(x, frequency);
                if drawBandWidths {
                    let bandwidth = frame.formant[u(iformant)].bandwidth;
                    let upper = min(fma(0.5, bandwidth, frequency), fmax);
                    let lower = max(fma(-0.5, bandwidth, frequency), fmin);
                    g.Graphics_line(x, upper, x, lower);
                }
            }
        }
    }
    Ok(())
}
pub fn FormantPath_drawAsGrid_inside(me: &FormantPath, g: &mut Graphics, tmin: f64, tmax: f64, fmax: f64, fromFormant: i64, toFormant: i64, showBandwidths: bool, oddNumberedFormants: Colour, evenNumberedFormants: Colour, mut nrow: i64, mut ncol: i64, spaceBetweenFraction_x: f64, spaceBetweenFraction_y: f64, yGridLineEvery_Hz: f64, xCursor: f64, yCursor: f64, selectedCeilingsColour: Colour, parameters: &[i64], markCandidatesWithinPath: bool, showStress: bool, powerf: f64, showEstimatedModels: bool, garnish: bool) -> R<()> {
    let fmin = 0.0;
    let numberOfCandidates = me.formantCandidates.at.len() as i64;
    if nrow <= 0 || ncol <= 0 {
        getGridLayout(numberOfCandidates, Some(&mut nrow), Some(&mut ncol));
    }
    let mut x1NDC = 0.0;
    let mut x2NDC = 0.0;
    let mut y1NDC = 0.0;
    let mut y2NDC = 0.0;
    [x1NDC, x2NDC, y1NDC, y2NDC] = g.Graphics_inqViewport();
    let fontSize_old = g.Graphics_inqFontSize();
    let mut newFontSize = fontSize_old;
    let vp_width = x2NDC - x1NDC;
    let vp_height = y2NDC - y1NDC;
    let vpi_width = vp_width / fma((ncol - 1) as f64, spaceBetweenFraction_x, ncol as f64);
    let vpi_height = vp_height / fma((nrow - 1) as f64, spaceBetweenFraction_y, nrow as f64);
    let intervalRange = &FormantPath_getPathTierIndicesRange(me, tmin, tmax);
    let intervalTier = como::<IntervalTier>(&*me.path.as_ref().unwrap().tiers.as_ref().unwrap().items[u(1)]);
    let mut ifmin = 0;
    let mut ifmax = 0;
    let numberOfSamples = Sampled_getWindowSamples(me, tmin, tmax, &mut ifmin, &mut ifmax);
    for candidate in 1..=numberOfCandidates {
        let irow = 1 + (candidate - 1) / ncol;
        let icol = 1 + (candidate - 1) % ncol;
        let vpi_x1 = fma((icol - 1) as f64 * vpi_width, (1.0 + spaceBetweenFraction_x), x1NDC);
        let vpi_x2 = vpi_x1 + vpi_width;
        let vpi_y2 = fma(-((irow - 1) as f64 * vpi_height), (1.0 + spaceBetweenFraction_y), y2NDC);
        let vpi_y1 = vpi_y2 - vpi_height;
        let formant = &me.formantCandidates.at[u(candidate)];
        let mut fm: FormantModeler = Default::default();
        if numberOfSamples > 0 {
            fm = alg::Formant_to_FormantModeler(formant, tmin, tmax, parameters)?;
        }
        g.Graphics_setViewport(vpi_x1, vpi_x2, vpi_y1, vpi_y2);
        g.Graphics_setWindow(tmin, tmax, fmin, fmax)?;
        if candidate == 1 {
            newFontSize = Graphics_getFontSizeInsideBox(g, tmax - tmin, spaceBetweenFraction_y * (fmax - fmin), 18.0, 3.0);
            g.Graphics_setFontSize(newFontSize);
        }
        if garnish && markCandidatesWithinPath {
            for interval in intervalRange.first..=intervalRange.last {
                let textInterval = &intervalTier.intervals.at[u(interval)];
                let icandidate = (if textInterval.text.is_some() { ftoa::atoi(s(&textInterval.text)) } else { 0 });
                if icandidate == candidate {
                    let colourCopy = g.Graphics_inqColour();
                    g.Graphics_setColour(selectedCeilingsColour);
                    let mut x1 = textInterval.xmin;
                    let mut x2 = textInterval.xmax;
                    Melder_clipLeft(tmin, &mut x1);
                    Melder_clipRight(&mut x2, tmax);
                    g.Graphics_fillRectangle(x1, x2, 0.0, fmax);
                    g.Graphics_setColour(colourCopy);
                }
            }
        }
        Formant_speckles_inside(formant, g, tmin, tmax, fmin, fmax, fromFormant, toFormant, 100.0, showBandwidths, oddNumberedFormants, evenNumberedFormants)?;
        if showEstimatedModels && numberOfSamples > 0 {
            FormantModeler_drawModel_inside(&fm, g, tmin, tmax, fmax, fromFormant, toFormant, oddNumberedFormants, evenNumberedFormants, 100)?;
        }
        g.Graphics_setColour(Melder_BLACK);
        if garnish {
            g.Graphics_rectangle(tmin, tmax, fmin, fmax);
        }
        g.Graphics_setLineType((0) as i32);
        g.Graphics_setLineWidth(1.0);
        let mut info: String = Default::default();
        if garnish {
            let tLeftPos = fma(-0.01, (tmax - tmin), tmin);
            info.push_str(&format!("Ceiling = {} Hz", ftoa::fixed(me.ceilings[u(candidate)], 0)));
            if showStress && numberOfSamples > 0 {
                let stress = alg::FormantModeler_getStress(&fm, fromFormant, toFormant, 0, powerf)?;
                info.push_str(&format!("\nStress = {}", ftoa::fixed(stress, 2)));
                g.Graphics_setTextAlignment(H::Left, V::Top);
            }
            g.Graphics_setTextAlignment(H::Left, V::Bottom);
            g.Graphics_text(tLeftPos, fmax, &format!("{}", info));
        }
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        if garnish {
            let xTick = getXtick(g, newFontSize) * (tmax - tmin);
            let yTick = getYtick(g, newFontSize) * (fmax - fmin);
            if irow == nrow {
                info.clear();
                info.push_str(&format!("{} s", ftoa::fixed(tmin, 3)));
                g.Graphics_setTextAlignment(H::Left, V::Top);
                g.Graphics_line(tmin, fmin, tmin, fmin - yTick);
                g.Graphics_text(tmin, fmin - yTick, &format!("{}", info));
                info.clear();
                info.push_str(&format!("{} s", ftoa::fixed(tmax, 3)));
                g.Graphics_line(tmax, fmin, tmax, fmin - yTick);
                g.Graphics_setTextAlignment(H::Right, V::Top);
                g.Graphics_text(tmax, fmin - yTick, &format!("{}", info));
            }
            if icol == 1 {
                info.clear();
                info.push_str(&format!("{} Hz", Melder_iround(fmin)?));
                g.Graphics_line(tmin - xTick, fmin, tmin, fmin);
                g.Graphics_setTextAlignment(H::Right, V::Half);
                g.Graphics_text(tmin - xTick, fmin, &format!("{}", info));
                info.clear();
                info.push_str(&format!("{} Hz", Melder_iround(fmax)?));
                g.Graphics_text(tmin - xTick, fmax, &format!("{}", info));
            }
            let mut yGridLine_Hz = yGridLineEvery_Hz;
            g.Graphics_setLineType((1) as i32);
            while yGridLine_Hz < 0.95 * fmax {
                g.Graphics_line(tmin, yGridLine_Hz, tmax, yGridLine_Hz);
                yGridLine_Hz += yGridLineEvery_Hz;
            }
            g.Graphics_setColour(Melder_RED);
            g.Graphics_setLineType((2) as i32);
            if xCursor > tmin && xCursor <= tmax {
                g.Graphics_line(xCursor, 0.0, xCursor, fmax);
            }
            if yCursor > fmin && yCursor < fmax {
                g.Graphics_line(tmin, yCursor, tmax, yCursor);
            }
            g.Graphics_setColour(Melder_BLACK);
            g.Graphics_setLineType((0) as i32);
        }
    }
    g.Graphics_setFontSize(fontSize_old);
    g.Graphics_setViewport(x1NDC, x2NDC, y1NDC, y2NDC);
    Ok(())
}
pub fn FormantPath_drawAsGrid(me: &FormantPath, g: &mut Graphics, mut tmin: f64, mut tmax: f64, fmax: f64, fromFormant: i64, toFormant: i64, showBandwidths: bool, oddNumberedFormants: Colour, evenNumberedFormants: Colour, nrow: i64, ncol: i64, spaceBetweenFraction_x: f64, spaceBetweenFraction_y: f64, yGridLineEvery_Hz: f64, xCursor: f64, yCursor: f64, selected: Colour, parameters: &[i64], markCandidatesWithinPath: bool, showStress: bool, powerf: f64, showEstimatedModels: bool, garnish: bool) -> R<()> {
    Function_bidirectionalAutowindow(me, &mut tmin, &mut tmax);
    g.Graphics_setInner();
    FormantPath_drawAsGrid_inside(me, g, tmin, tmax, fmax, fromFormant, toFormant, showBandwidths, oddNumberedFormants, evenNumberedFormants, nrow, ncol, spaceBetweenFraction_x, spaceBetweenFraction_y, yGridLineEvery_Hz, xCursor, yCursor, selected, parameters, markCandidatesWithinPath, showStress, powerf, showEstimatedModels, garnish)?;
    g.Graphics_unsetInner();
    Ok(())
}
/// Las funciones getXtick y getYtick de FormantPath.cpp y FormantModelerList.cpp.
pub fn getXtick(gg: &Graphics, fontSize: f64) -> f64 {
    let margin = 2.8 * fontSize * gg.dpi / 72.0;
    let wDC = (gg.dc[1] - gg.dc[0]) / (gg.ws[1] - gg.ws[0]) * (gg.v[1] - gg.v[0]);
    let mut dx = 1.5 * margin / wDC;
    let xTick = 0.06 * dx;
    Melder_clipRight(&mut dx, 0.4);
    xTick / fma(-2.0, dx, 1.0)
}
pub fn getYtick(gg: &Graphics, fontSize: f64) -> f64 {
    let margin = 2.8 * fontSize * gg.dpi / 72.0;
    let hDC = (gg.dc[3] - gg.dc[2]).abs() / (gg.ws[3] - gg.ws[2]) * (gg.v[3] - gg.v[2]);
    let mut dy = margin / hDC;
    let yTick = 0.09 * dy;
    Melder_clipRight(&mut dy, 0.4);
    yTick / fma(-2.0, dy, 1.0)
}
