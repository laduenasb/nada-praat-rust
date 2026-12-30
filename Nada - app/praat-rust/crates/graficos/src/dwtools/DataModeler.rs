// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/DataModeler.cpp. Copyright (C) 2014-2025 David Weenink, 2017 Paul Boersma
use crate::comun::*;

pub fn DataModeler_drawBasisFunction_inside(me: &DataModeler, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, iterm: i64, scale: bool, numberOfPoints: i64) -> R<()> {
    if iterm > me.numberOfParameters {
        return Ok(());
    }
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let mut x = vec![0.0; (numberOfPoints) as usize];
    let mut y = vec![0.0; (numberOfPoints) as usize];
    let mut term = vec![0.0; (me.numberOfParameters) as usize];
    for i in 1..=numberOfPoints {
        x[u(i)] = xmin + (i as f64 - 0.5) * (xmax - xmin) / numberOfPoints as f64;
        term.copy_from_slice(&alg::f_evaluateBasisFunctions(me, x[u(i)]));
        y[u(i)] = term[u(iterm)];
        y[u(i)] = (if scale { y[u(i)] * me.parameters[u(iterm)].value } else { y[u(i)] });
    }
    if ymax <= ymin {
        let mut extrema: MelderExtremaWithInit = Default::default();
        for i in 1..=numberOfPoints {
            extrema.update(y[u(i)]);
        }
        ymax = extrema.max;
        ymin = extrema.min;
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    for i in 2..=numberOfPoints {
        g.Graphics_line(x[u(i - 1)], y[u(i - 1)], x[u(i)], y[u(i)]);
    }
    Ok(())
}
pub fn DataModeler_getDrawingSpecifiers_x(me: &DataModeler, mut xmin: Option<&mut f64>, mut xmax: Option<&mut f64>, mut out_ixmin: Option<&mut i64>, mut out_ixmax: Option<&mut i64>) -> i64 {
    if *xmax.as_deref_mut().unwrap() <= *xmin.as_deref_mut().unwrap() {
        *xmin.as_deref_mut().unwrap() = me.xmin;
        *xmax.as_deref_mut().unwrap() = me.xmax;
    }
    let mut ixmin = 1;
    let mut ixmax = me.numberOfDataPoints;
    if let Some(out_ixmin) = out_ixmin.as_deref_mut() {
        while me.data[u(ixmin)].x < *xmin.as_deref_mut().unwrap() && ixmin < me.numberOfDataPoints {
            ixmin += 1;
        }
        *out_ixmin = ixmin;
    }
    if let Some(out_ixmax) = out_ixmax.as_deref_mut() {
        while me.data[u(ixmax)].x > *xmax.as_deref_mut().unwrap() && ixmax > 1 {
            ixmax -= 1;
        }
        *out_ixmax = ixmax;
    }
    ixmax - ixmin + 1
}
pub fn DataModeler_drawOutliersMarked_inside(me: &DataModeler, g: &mut Graphics, mut xmin: f64, mut xmax: f64, ymin: f64, ymax: f64, numberOfSigmas: f64, mark: &str, marksFontSize: f64) -> R<()> {
    let mut ixmin = 0;
    let mut ixmax = 0;
    if DataModeler_getDrawingSpecifiers_x(me, Some(&mut xmin), Some(&mut xmax), Some(&mut ixmin), Some(&mut ixmax)) < 1 {
        return Ok(());
    }
    let mut zscores = alg::DataModeler_getZScores(me)?;
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setFontSize(marksFontSize);
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    let currentFontSize = g.Graphics_inqFontSize();
    for ipoint in ixmin..=ixmax {
        let y = me.data[u(ipoint)].y;
        if me.data[u(ipoint)].status != kDataModelerData::INVALID {
            if y >= ymin && y <= ymax && fabs(zscores[u(ipoint)]) > numberOfSigmas {
                g.Graphics_text(me.data[u(ipoint)].x, y, mark);
            }
        }
    }
    g.Graphics_setFontSize(currentFontSize);
    Ok(())
}
pub fn DataModeler_drawResiduals(me: &DataModeler, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    let mut ixmin = 1;
    let mut ixmax = me.numberOfDataPoints;
    let numberOfPointsToDraw = DataModeler_getDrawingSpecifiers_x(me, Some(&mut xmin), Some(&mut xmax), Some(&mut ixmin), Some(&mut ixmax));
    if numberOfPointsToDraw < 1 {
        return Ok(());
    }
    let mut residuals = vec![0.0; (numberOfPointsToDraw) as usize];
    let mut ipoint = ixmin;
    let mut ires = 1;
    while ipoint <= ixmax {
        let estimate = alg::f_evaluate(me, me.data[u(ipoint)].x, &me.parameters);
        residuals[u(ires)] = estimate - me.data[u(ipoint)].y;
        ipoint += 1; ires += 1;
    }
    if ymax == ymin {
        ymin = NUMmin_u(&residuals);
        ymax = NUMmax_u(&residuals);
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let mut ipoint = ixmin;
    let mut ires = 1;
    while ipoint <= ixmax {
        let x = me.data[u(ipoint)].x;
        let residual = residuals[u(ires)];
        if residual >= ymin && residual <= ymax {
            g.Graphics_speckle(x, residual);
        }
        ipoint += 1; ires += 1;
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        if ymin * ymax < 0.0 {
            g.Graphics_markLeft(0.0, true, true, true, Some(""));
        }
        g.Graphics_textLeft(true, "Residuals");
        g.Graphics_textBottom(true, s(&me.xVariableName));
    }
    Ok(())
}
pub fn DataModeler_draw_inside(me: &DataModeler, g: &mut Graphics, mut xmin: f64, mut xmax: f64, ymin: f64, ymax: f64, estimated: bool, errorbars: bool, connectPoints: bool, barWidth_wc: f64, drawDots: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let mut ixmin = 1;
    while ixmin <= me.numberOfDataPoints && me.data[u(ixmin)].x < xmin {
        ixmin += 1;
    }
    let mut ixmax = me.numberOfDataPoints;
    while ixmax > 0 && me.data[u(ixmax)].x > xmax {
        ixmax -= 1;
    }
    if ixmin > ixmax {
        return Ok(());
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let mut x1 = 0.0;
    let mut y1 = 0.0;
    let mut x2 = 0.0;
    let mut y2 = 0.0;
    let mut x1defined = false;
    let mut x2defined = false;
    let mut clipper = LineSegmentClipper_create(xmin, xmax, ymin, ymax);
    for ipoint in ixmin..=ixmax {
        if me.data[u(ipoint)].status != kDataModelerData::INVALID {
            let x = me.data[u(ipoint)].x;
            let y = me.data[u(ipoint)].y;
            if !x1defined {
                x1 = x;
                y1 = (if estimated { alg::f_evaluate(me, x, &me.parameters) } else { y });
                x1defined = true;
            } else {
                x2 = x;
                y2 = (if estimated { alg::f_evaluate(me, x, &me.parameters) } else { y });
                x2defined = true;
            }
            if x1defined && drawDots {
                if y >= ymin && y <= ymax {
                    g.Graphics_speckle(x, y);
                }
            }
            if x2defined {
                if connectPoints {
                    let mut x1c = x1;
                    let mut y1c = y1;
                    let mut x2c = x2; // En Praat dice `x2c = x2c`: un valor sin iniciar.
                    let mut y2c = y2;
                    if clipper.clip(&mut x1c, &mut y1c, &mut x2c, &mut y2c) {
                        g.Graphics_line(x1c, y1c, x2c, y2c);
                    }
                }
                x1 = x;
                y1 = y2;
            }
            let sigma = me.data[u(ipoint)].sigmaY;
            if errorbars && isdefined(sigma) && sigma > 0.0 && x1defined {
                let ym = y1;
                let mut yt = fma(0.5, sigma, ym);
                let mut yb = fma(-0.5, sigma, ym);
                if estimated {
                    yt = (if (y - y1) > 0.0 { y } else { y1 });
                    yb = (if (y - y1) > 0.0 { y1 } else { y });
                }
                let topOutside = yt > ymax;
                let bottomOutside = yb < ymin;
                yt = (if topOutside { ymax } else { yt });
                yb = (if bottomOutside { ymin } else { yb });
                g.Graphics_line(x1, yb, x1, yt);
                if barWidth_wc > 0.0 && !estimated {
                    let xl = fma(-0.5, barWidth_wc, x1);
                    let xr = xl + barWidth_wc;
                    if !topOutside {
                        g.Graphics_line(xl, yt, xr, yt);
                    }
                    if !bottomOutside {
                        g.Graphics_line(xl, yb, xr, yb);
                    }
                }
            }
        }
    }
    Ok(())
}
pub fn DataModeler_drawModel_inside(me: &DataModeler, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, numberOfPoints: i64) -> R<()> {
    Function_bidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let mut x = vec![0.0; (numberOfPoints) as usize];
    let mut y = vec![0.0; (numberOfPoints) as usize];
    let dx = (xmax - xmin) / numberOfPoints as f64;
    for ipoint in 1..=numberOfPoints {
        x[u(ipoint)] = fma((ipoint - 1) as f64, dx, xmin);
        y[u(ipoint)] = alg::f_evaluate(me, x[u(ipoint)], &me.parameters);
    }
    if ymin == 0.0 && ymax == 0.0 {
        ymin = NUMmin_u(&y);
        ymax = NUMmax_u(&y);
    }
    if isundef(ymin) || isundef(ymax) {
        return Ok(());
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let mut clipper = LineSegmentClipper_create(xmin, xmax, ymin, ymax);
    for ipoint in 2..=numberOfPoints {
        let mut x1 = x[u(ipoint - 1)];
        let mut y1 = y[u(ipoint - 1)];
        let mut x2 = x[u(ipoint)];
        let mut y2 = y[u(ipoint)];
        if clipper.clip(&mut x1, &mut y1, &mut x2, &mut y2) {
            g.Graphics_line(x1, y1, x2, y2);
        }
    }
    Ok(())
}
pub fn DataModeler_drawModel(me: &DataModeler, g: &mut Graphics, mut xmin: f64, mut xmax: f64, ymin: f64, ymax: f64, numberOfPoints: i64, garnish: bool) -> R<()> {
    Function_bidirectionalAutowindow(me, &mut xmin, &mut xmax);
    g.Graphics_setInner();
    DataModeler_drawModel_inside(me, g, xmin, xmax, ymin, ymax, numberOfPoints)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, s(&me.yVariableName));
        g.Graphics_textBottom(true, s(&me.xVariableName));
    }
    Ok(())
}
pub fn DataModeler_drawTrack_inside(me: &DataModeler, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, estimated: bool) -> R<()> {
    let errorbars = false;
    let connectPoints = true;
    let barWidth_mm = 0.0;
    DataModeler_draw_inside(me, g, xmin, xmax, ymin, ymax, estimated, errorbars, connectPoints, barWidth_mm, false)?;
    Ok(())
}
pub fn DataModeler_drawTrack(me: &DataModeler, g: &mut Graphics, xmin: f64, xmax: f64, mut ymin: f64, mut ymax: f64, estimated: bool, garnish: bool) -> R<()> {
    if ymax <= ymin {
        (ymin, ymax) = alg::DataModeler_getExtremaY(me);
    }
    g.Graphics_setInner();
    DataModeler_drawTrack_inside(me, g, xmin, xmax, ymin, ymax, estimated)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, s(&me.yVariableName));
        g.Graphics_textBottom(true, s(&me.xVariableName));
    }
    Ok(())
}
pub fn DataModeler_speckle_inside(me: &DataModeler, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, estimated: bool, errorbars: bool, barWidth_wc: f64) -> R<()> {
    let connectPoints = false;
    DataModeler_draw_inside(me, g, xmin, xmax, ymin, ymax, estimated, errorbars, connectPoints, barWidth_wc, true)?;
    Ok(())
}
pub fn DataModeler_speckle(me: &DataModeler, g: &mut Graphics, xmin: f64, xmax: f64, mut ymin: f64, mut ymax: f64, estimated: bool, errorbars: bool, barWidth_mm: f64, garnish: bool) -> R<()> {
    if ymax <= ymin {
        (ymin, ymax) = alg::DataModeler_getExtremaY(me);
    }
    g.Graphics_setInner();
    DataModeler_speckle_inside(me, g, xmin, xmax, ymin, ymax, estimated, errorbars, barWidth_mm)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, s(&me.yVariableName));
        g.Graphics_textBottom(true, s(&me.xVariableName));
    }
    Ok(())
}
pub fn DataModeler_normalProbabilityPlot(me: &DataModeler, g: &mut Graphics, numberOfQuantiles: i64, numberOfSigmas: f64, labelSize: f64, label: &str, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        let mut thee = alg::DataModeler_to_Table_zscores(me)?;
        Table_normalProbabilityPlot(&mut thee, g, 2, numberOfQuantiles, numberOfSigmas, labelSize, label, garnish)?;
        Ok(())
    })();
    Ok(())
}
