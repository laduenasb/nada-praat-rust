// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/FormantModeler.cpp. Copyright (C) 2014-2024 David Weenink
use crate::comun::*;

pub fn checkTrackAutoRange(me: &FormantModeler, fromTrack: &mut i64, toTrack: &mut i64) -> R<()> {
    if *fromTrack == 0 && *toTrack == 0 {
        *fromTrack = 1;
        *toTrack = me.trackmodelers.at.len() as i64;
        return Ok(());
    }
    if *toTrack == 0 {
        *toTrack = me.trackmodelers.at.len() as i64;
    }
    if !(*fromTrack <= *toTrack) { return throw("\"FromTrack\" should not exceed \"toTrack\"."); }
    if *toTrack > me.trackmodelers.at.len() as i64 {
        *toTrack = me.trackmodelers.at.len() as i64;
    }
    if !(*fromTrack >= 1 && *toTrack <= me.trackmodelers.at.len() as i64) { return throw(format!("1 \\=< \"fromTrack\" \\=< \"toTrack\" \\=< {}.", me.trackmodelers.at.len() as i64)); }
    Ok(())
}
pub fn FormantModeler_drawBasisFunction(me: &FormantModeler, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut fmin: f64, mut fmax: f64, itrack: i64, iterm: i64, scaled: bool, numberOfPoints: i64, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    if itrack < 1 || itrack > me.trackmodelers.at.len() as i64 {
        return Ok(());
    }
    g.Graphics_setInner();
    let ffi = &me.trackmodelers.at[u(itrack)];
    DataModeler_drawBasisFunction_inside(ffi, g, tmin, tmax, fmin, fmax, iterm, scaled, numberOfPoints)?;
    g.Graphics_unsetInner();
    if garnish {
        [tmin, tmax, fmin, fmax] = g.Graphics_inqWindow();
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_textLeft(true, (if scaled { "Frequency (Hz)" } else { "Amplitude" }));
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_markLeft(fmin, true, true, false, Some(""));
        g.Graphics_markLeft(fmax, true, true, false, Some(""));
    }
    Ok(())
}
pub fn FormantModeler_drawingSpecifiers_x(me: &FormantModeler, xmin: &mut f64, xmax: &mut f64, ixmin: &mut i64, ixmax: &mut i64) -> i64 {
    let fm = &me.trackmodelers.at[u(1)];
    DataModeler_getDrawingSpecifiers_x(fm, Some(xmin), Some(xmax), Some(ixmin), Some(ixmax))
}
pub fn FormantModeler_getCumulativeChiScores(me: &FormantModeler, chisq: &mut [f64]) -> R<()> {
    (|| -> R<()> {
        let numberOfDataPoints = alg::FormantModeler_getNumberOfDataPoints(me);
        let numberOfTracks = me.trackmodelers.at.len() as i64;
        for itrack in 1..=numberOfTracks {
            let fm = &me.trackmodelers.at[u(itrack)];
            let mut zscores = alg::DataModeler_getZScores(fm)?;
            let mut chisqif = alg::DataModeler_getChisqScoresFromZScores(&zscores, true);
            for ipoint in 1..=numberOfDataPoints {
                chisq[u(ipoint)] += chisqif[u(ipoint)];
            }
        }
        Ok(())
    })().context(|| format!("{}cannot determine cumulative chi squares.", messageName(me)))
}
pub fn FormantModeler_getVariancesBetweenTrackAndEstimatedTrack(me: &FormantModeler, itrack: i64, estimatedTrack: i64) -> R<Vec<f64>> {
    (|| -> R<Vec<f64>> {
        let mut numberOfDataPoints = alg::FormantModeler_getNumberOfDataPoints(me);
        let numberOfTracks = me.trackmodelers.at.len() as i64;
        let mut var: Vec<f64> = Default::default();
        if itrack < 1 || itrack > numberOfTracks || estimatedTrack < 1 || estimatedTrack > numberOfTracks {
            return Ok(var);
        }
        var.resize(numberOfDataPoints as usize, 0.0);
        let fi = &me.trackmodelers.at[u(itrack)];
        let fe = &me.trackmodelers.at[u(estimatedTrack)];
        for ipoint in 1..=numberOfDataPoints {
            var[u(ipoint)] = undefined;
            if fi.data[u(ipoint)].status != kDataModelerData::INVALID {
                let ye = alg::f_evaluate(fe, fe.data[u(ipoint)].x, &fe.parameters);
                let diff = ye - fi.data[u(ipoint)].y;
                var[u(ipoint)] = diff * diff;
            }
        }
        Ok(var)
    })().context(|| format!("{}Cannot get variances between track and estimate.", messageName(me)))
}
pub fn FormantModeler_getSumOfVariancesBetweenShiftedAndEstimatedTracks(me: &FormantModeler, shiftDirection: kFormantModelerTrackShift, fromTrack: &mut i64, toTrack: &mut i64) -> R<Vec<f64>> {
    (|| -> R<Vec<f64>> {
        let numberOfTracks = me.trackmodelers.at.len() as i64;
        if *fromTrack < 1 || *fromTrack > numberOfTracks || *toTrack < 1 || *toTrack > numberOfTracks || *toTrack < *fromTrack {
            *toTrack = 1;
            *fromTrack = numberOfTracks;
        }
        let mut formantTrack = *fromTrack;
        let mut estimatedTrack = *fromTrack;
        if shiftDirection == kFormantModelerTrackShift::DOWN {
            estimatedTrack = *fromTrack;
            formantTrack = *fromTrack + 1;
            *fromTrack = (if *fromTrack == 1 { 2 } else { *fromTrack });
        } else if shiftDirection == kFormantModelerTrackShift::UP {
            formantTrack = *fromTrack;
            estimatedTrack = *fromTrack + 1;
            *toTrack = (if *toTrack == numberOfTracks { numberOfTracks - 1 } else { *toTrack });
        }
        let numberOfDataPoints = alg::FormantModeler_getNumberOfDataPoints(me);
        let mut sumOfVariances = vec![0.0; (numberOfDataPoints) as usize];
        for itrack in *fromTrack..=*toTrack {
            let mut vari = FormantModeler_getVariancesBetweenTrackAndEstimatedTrack(me, formantTrack, estimatedTrack)?;
            for ipoint in 1..=numberOfDataPoints {
                if isdefined(vari[u(ipoint)]) {
                    sumOfVariances[u(ipoint)] += vari[u(ipoint)];
                }
            }
            formantTrack += 1;
            estimatedTrack += 1;
        }
        Ok(sumOfVariances)
    })().context(|| format!("{} cannot get variances.", messageName(me)))
}
pub fn FormantModeler_drawVariancesOfShiftedTracks(me: &FormantModeler, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, shiftDirection: kFormantModelerTrackShift, mut fromTrack: i64, mut toTrack: i64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        let mut ixmin = 0;
        let mut ixmax = 0;
        checkTrackAutoRange(me, &mut fromTrack, &mut toTrack)?;
        if !(FormantModeler_drawingSpecifiers_x(me, &mut xmin, &mut xmax, &mut ixmin, &mut ixmax) > 0) { return throw("The are not enough data points in the drawing range."); }
        let mut varShifted = FormantModeler_getSumOfVariancesBetweenShiftedAndEstimatedTracks(me, shiftDirection, &mut fromTrack, &mut toTrack)?;
        let mut var = FormantModeler_getSumOfVariancesBetweenShiftedAndEstimatedTracks(me, kFormantModelerTrackShift::NO_, &mut fromTrack, &mut toTrack)?;
        for ipoint in ixmin + 1..=ixmax {
            if isdefined(varShifted[u(ipoint)]) && isdefined(var[u(ipoint)]) {
                var[u(ipoint)] -= varShifted[u(ipoint)];
            }
        }
        if ymax <= ymin {
            NUMextrema_u_out(part(&var, ixmin, ixmax), &mut ymin, &mut ymax);
        }
        if isundef(ymin) || isundef(ymax) {
            return Ok(());
        }
        if ymin == ymax {
            ymin -= 0.5;
            ymax += 0.5;
        }
        g.Graphics_setInner();
        g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
        let thee = &me.trackmodelers.at[u(1)];
        while isundef(var[u(ixmin)]) && ixmin <= ixmax {
            ixmin += 1;
        }
        let mut xp = thee.data[u(ixmin)].x;
        let mut yp = var[u(ixmin)];
        for ipoint in ixmin + 1..=ixmax {
            if isdefined(var[u(ipoint)]) {
                g.Graphics_line(xp, yp, thee.data[u(ipoint)].x, var[u(ipoint)]);
                xp = thee.data[u(ipoint)].x;
                yp = var[u(ipoint)];
            }
        }
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_marksBottom(2, true, true, false);
            g.Graphics_marksLeft(2, true, true, false);
        }
        Ok(())
    })();
    Ok(())
}
pub fn FormantModeler_drawCumulativeChiScores(me: &FormantModeler, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        let mut ixmin = 0;
        let mut ixmax = 0;
        if !(FormantModeler_drawingSpecifiers_x(me, &mut xmin, &mut xmax, &mut ixmin, &mut ixmax) > 0) { return throw("Not enough data points in drawing range."); }
        let numberOfDataPoints = alg::FormantModeler_getNumberOfDataPoints(me);
        let mut chisq = vec![0.0; (numberOfDataPoints) as usize];
        FormantModeler_getCumulativeChiScores(me, &mut chisq)?;
        if ymax <= ymin {
            NUMextrema_u_out(part(&chisq, ixmin, ixmax), &mut ymin, &mut ymax);
        }
        if isundef(ymin) || isundef(ymax) {
            return Ok(());
        }
        g.Graphics_setInner();
        g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
        let thee = &me.trackmodelers.at[u(1)];
        for ipoint in ixmin + 1..=ixmax {
            g.Graphics_line(thee.data[u(ipoint - 1)].x, chisq[u(ipoint - 1)], thee.data[u(ipoint)].x, chisq[u(ipoint)]);
        }
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_marksBottom(2, true, true, false);
            g.Graphics_marksLeft(2, true, true, false);
        }
        Ok(())
    })();
    Ok(())
}
pub fn FormantModeler_drawOutliersMarked(me: &FormantModeler, g: &mut Graphics, mut tmin: f64, mut tmax: f64, fmax: f64, mut fromTrack: i64, mut toTrack: i64, numberOfSigmas: f64, mark: &str, marksFontSize: f64, oddTracks: Colour, evenTracks: Colour, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    checkTrackAutoRange(me, &mut fromTrack, &mut toTrack)?;
    g.Graphics_setInner();
    let currectFontSize = g.Graphics_inqFontSize();
    for itrack in fromTrack..=toTrack {
        let ffi = &me.trackmodelers.at[u(itrack)];
        g.Graphics_setColour(if itrack % 2 == 1 { oddTracks } else { evenTracks });
        DataModeler_drawOutliersMarked_inside(ffi, g, tmin, tmax, 0.0, fmax, numberOfSigmas, mark, marksFontSize)?;
    }
    g.Graphics_setFontSize(currectFontSize);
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
pub fn FormantModeler_normalProbabilityPlot(me: &FormantModeler, g: &mut Graphics, itrack: i64, numberOfQuantiles: i64, numberOfSigmas: f64, labelSize: f64, label: &str, garnish: bool) -> R<()> {
    if itrack > 0 || itrack <= me.trackmodelers.at.len() as i64 {
        let ff = &me.trackmodelers.at[u(itrack)];
        DataModeler_normalProbabilityPlot(ff, g, numberOfQuantiles, numberOfSigmas, labelSize, label, garnish)?;
    }
    Ok(())
}
pub fn FormantModeler_drawModel_inside(me: &FormantModeler, g: &mut Graphics, tmin: f64, tmax: f64, fmax: f64, mut fromTrack: i64, mut toTrack: i64, oddTracks: Colour, evenTracks: Colour, numberOfPoints: i64) -> R<()> {
    checkTrackAutoRange(me, &mut fromTrack, &mut toTrack)?;
    for itrack in fromTrack..=toTrack {
        let ffi = &me.trackmodelers.at[u(itrack)];
        g.Graphics_setColour(Melder_BLUE);
        DataModeler_drawModel_inside(ffi, g, tmin, tmax, 0.0, fmax, numberOfPoints)?;
    }
    Ok(())
}
pub fn FormantModeler_drawTracks_inside(me: &FormantModeler, g: &mut Graphics, xmin: f64, xmax: f64, fmax: f64, mut fromTrack: i64, mut toTrack: i64, useEstimatedTrack: bool, numberOfParameters: i64, oddTracks: Colour, evenTracks: Colour) -> R<()> {
    checkTrackAutoRange(me, &mut fromTrack, &mut toTrack)?;
    for itrack in fromTrack..=toTrack {
        let ffi = &me.trackmodelers.at[u(itrack)];
        g.Graphics_setColour(if itrack % 2 == 1 { oddTracks } else { evenTracks });
        DataModeler_drawTrack_inside(ffi, g, xmin, xmax, 0.0, fmax, useEstimatedTrack)?;
    }
    Ok(())
}
pub fn FormantModeler_drawTracks(me: &FormantModeler, g: &mut Graphics, mut tmin: f64, mut tmax: f64, fmax: f64, mut fromTrack: i64, mut toTrack: i64, useEstimatedTrack: bool, numberOfParameters: i64, oddTracks: Colour, evenTracks: Colour, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    checkTrackAutoRange(me, &mut fromTrack, &mut toTrack)?;
    g.Graphics_setInner();
    FormantModeler_drawTracks_inside(me, g, tmin, tmax, fmax, fromTrack, toTrack, useEstimatedTrack, numberOfParameters, oddTracks, evenTracks)?;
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
pub fn FormantModeler_speckle_inside(me: &FormantModeler, g: &mut Graphics, xmin: f64, xmax: f64, fmax: f64, mut fromTrack: i64, mut toTrack: i64, useEstimatedTrack: bool, errorBars: bool, oddTracks: Colour, evenTracks: Colour) -> R<()> {
    checkTrackAutoRange(me, &mut fromTrack, &mut toTrack)?;
    for itrack in fromTrack..=toTrack {
        let ffi = &me.trackmodelers.at[u(itrack)];
        g.Graphics_setColour(if itrack % 2 == 1 { oddTracks } else { evenTracks });
        DataModeler_speckle_inside(ffi, g, xmin, xmax, 0.0, fmax, useEstimatedTrack, errorBars, 0.0)?;
    }
    Ok(())
}
pub fn FormantModeler_speckle(me: &FormantModeler, g: &mut Graphics, mut tmin: f64, mut tmax: f64, fmax: f64, mut fromTrack: i64, mut toTrack: i64, useEstimatedTrack: bool, numberOfParameters: i64, errorBars: bool, oddTracks: Colour, evenTracks: Colour, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    checkTrackAutoRange(me, &mut fromTrack, &mut toTrack)?;
    g.Graphics_setInner();
    FormantModeler_speckle_inside(me, g, tmin, tmax, fmax, fromTrack, toTrack, useEstimatedTrack, errorBars, oddTracks, evenTracks)?;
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
