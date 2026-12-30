// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/MDS.cpp. Copyright (C) 1993-2020,2026 David Weenink, 2015,2017 Paul Boersma
use crate::comun::*;

pub fn Salience_draw(me: &Salience, g: &mut Graphics, ix: i64, iy: i64, garnish: bool) -> R<()> {
    let (nc1, nc2) = if ix < iy { (ix, iy) } else { (iy, ix) };
    if ix < 1 || ix > me.numberOfColumns || iy < 1 || iy > me.numberOfColumns {
        return Ok(());
    }
    let mut wmax = 1.0;
    for i in 1..=me.numberOfRows {
        for j in nc1..=nc2 {
            if me.data[p(i, j)] > wmax {
                wmax = me.data[p(i, j)];
            }
        }
    }
    let xmin = 0.0;
    let ymin = 0.0;
    let (xmax, ymax) = (wmax, wmax);
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    for i in 1..=me.numberOfRows {
        if me.rowLabels[u(i)].is_some() {
            g.Graphics_text(me.data[p(i, ix)], me.data[p(i, iy)], s(&me.rowLabels[u(i)]));
        }
    }
    g.Graphics_setTextAlignment(H::Left, V::Bottom);
    g.Graphics_line(xmin, ymax, xmin, ymin);
    g.Graphics_line(xmin, ymin, xmax, ymin);
    g.Graphics_unsetInner();
    if garnish {
        if me.columnLabels[u(ix)].is_some() {
            g.Graphics_textBottom(false, s(&me.columnLabels[u(ix)]));
        }
        if me.columnLabels[u(iy)].is_some() {
            g.Graphics_textLeft(false, s(&me.columnLabels[u(iy)]));
        }
    }
    Ok(())
}
pub fn Distance_Configuration_drawScatterDiagram(me: &Distance, him: &Configuration, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    let mut dist = alg::Configuration_to_Distance(him)?;
    Proximity_Distance_drawScatterDiagram(me, &dist, g, xmin, xmax, ymin, ymax, size_mm, mark, garnish)?;
    Ok(())
}
pub fn Proximity_Distance_drawScatterDiagram(me: &Proximity, thee: &Distance, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    let n = me.numberOfRows * (me.numberOfRows - 1) / 2;
    if n == 0 {
        return Ok(());
    }
    if !(me.rowLabels == thee.rowLabels && me.columnLabels == thee.columnLabels) { return throw("The labels should be the same."); }
    let x = &me.data;
    let y = &thee.data;
    if xmax <= xmin {
        let mut extrema: MelderExtremaWithInit = Default::default();
        for i in 1..=thee.numberOfRows - 1 {
            for j in i + 1..=thee.numberOfColumns {
                extrema.update(x[p(i, j)]);
            }
        }
        xmin = extrema.min;
        xmax = extrema.max;
    }
    if ymax <= ymin {
        let mut extrema: MelderExtremaWithInit = Default::default();
        for i in 1..=me.numberOfRows - 1 {
            for j in i + 1..=me.numberOfColumns {
                extrema.update(y[p(i, j)]);
            }
        }
        ymin = extrema.min;
        ymax = extrema.max;
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setInner();
    for i in 1..=thee.numberOfRows - 1 {
        for j in i + 1..=thee.numberOfColumns {
            if x[p(i, j)] >= xmin && x[p(i, j)] <= xmax && y[p(i, j)] >= ymin && y[p(i, j)] <= ymax {
                g.Graphics_mark(x[p(i, j)], y[p(i, j)], size_mm, mark);
            }
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textLeft(true, "Distance");
        g.Graphics_textBottom(true, "Dissimilarity");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
pub fn Dissimilarity_Configuration_drawShepardDiagram(me: &Dissimilarity, him: &Configuration, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    let mut dist = alg::Configuration_to_Distance(him)?;
    Proximity_Distance_drawScatterDiagram(me, &dist, g, xmin, xmax, ymin, ymax, size_mm, mark, garnish)?;
    Ok(())
}
pub fn Dissimilarity_Configuration_drawMonotoneRegression(me: &Dissimilarity, him: &Configuration, g: &mut Graphics, tiesHandling: kMDS_TiesHandling, xmin: f64, xmax: f64, ymin: f64, ymax: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    let mut fit = alg::Dissimilarity_Configuration_monotoneRegression(me, him, tiesHandling)?;
    Proximity_Distance_drawScatterDiagram(me, &fit, g, xmin, xmax, ymin, ymax, size_mm, mark, garnish)?;
    Ok(())
}
pub fn Dissimilarity_Configuration_Weight_drawAbsoluteRegression(d: &Dissimilarity, c: &Configuration, w: Option<&Weight>, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    let mut t = alg::Transformator_create(d.numberOfRows);
    let mut fit = alg::Dissimilarity_Configuration_Transformator_Weight_transform(d, c, &mut t, w)?;
    Proximity_Distance_drawScatterDiagram(d, &fit, g, xmin, xmax, ymin, ymax, size_mm, mark, garnish)?;
    Ok(())
}
pub fn Dissimilarity_Configuration_Weight_drawRatioRegression(d: &Dissimilarity, c: &Configuration, w: Option<&Weight>, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    let mut t = alg::RatioTransformator_create(d.numberOfRows);
    let mut fit = alg::Dissimilarity_Configuration_Transformator_Weight_transform(d, c, &mut t, w)?;
    Proximity_Distance_drawScatterDiagram(d, &fit, g, xmin, xmax, ymin, ymax, size_mm, mark, garnish)?;
    Ok(())
}
pub fn Dissimilarity_Configuration_Weight_drawIntervalRegression(d: &Dissimilarity, c: &Configuration, w: Option<&Weight>, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    Dissimilarity_Configuration_Weight_drawISplineRegression(d, c, w, g, 0.0 as i64, 1.0 as i64, xmin, xmax, ymin, ymax, size_mm, mark, garnish)?;
    Ok(())
}
pub fn Dissimilarity_Configuration_Weight_drawMonotoneRegression(d: &Dissimilarity, c: &Configuration, w: Option<&Weight>, g: &mut Graphics, tiesHandling: kMDS_TiesHandling, xmin: f64, xmax: f64, ymin: f64, ymax: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    let mut t = alg::MonotoneTransformator_create(d.numberOfRows);
    alg::MonotoneTransformator_setTiesProcessing(&mut t, tiesHandling);
    let mut fit = alg::Dissimilarity_Configuration_Transformator_Weight_transform(d, c, &mut t, w)?;
    Proximity_Distance_drawScatterDiagram(d, &fit, g, xmin, xmax, ymin, ymax, size_mm, mark, garnish)?;
    Ok(())
}
pub fn Dissimilarity_Configuration_Weight_drawISplineRegression(d: &Dissimilarity, c: &Configuration, w: Option<&Weight>, g: &mut Graphics, numberOfInternalKnots: i64, order: i64, xmin: f64, xmax: f64, ymin: f64, ymax: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    let mut t = alg::ISplineTransformator_create(d.numberOfRows, numberOfInternalKnots, order);
    let mut fit = alg::Dissimilarity_Configuration_Transformator_Weight_transform(d, c, &mut t, w)?;
    Proximity_Distance_drawScatterDiagram(d, &fit, g, xmin, xmax, ymin, ymax, size_mm, mark, garnish)?;
    Ok(())
}
pub fn drawSplines(g: &mut Graphics, low: f64, high: f64, ymin: f64, ymax: f64, splineType: kMDS_splineType, order: i64, interiorKnots: &str, garnish: bool) -> R<()> {
    let maximumNumberOfKnots = 100;
    let mut k = order;
    // Con un orden negativo, C++ escribe antes del comienzo de knot: aquí hay sitio.
    let kn = |i: i64| (i + 1000) as usize;
    let mut knot: Vec<f64> = vec![0.0; kn(maximumNumberOfKnots + 1)];
    if order < -900 { return throw("Combination of order and index not correct."); }
    if k > maximumNumberOfKnots {
        return Ok(());
    }
    if splineType == kMDS_splineType::I_SPLINE {
        k += 1;
    }
    for i in 1..=k {
        knot[kn(i)] = low;
    }
    let mut numberOfKnots = k;
    {
        // Como strtod: cuando ya no hay número que leer vale 0.0 y no avanza.
        let mut resto = interiorKnots;
        while !resto.is_empty() {
            let (value, n) = strtod(resto);
            resto = &resto[n..];
            if value < low || value > high {
                Melder_warning(&format!("drawSplines: knots should be in interval ({}, {})", d(low), d(high)));
                return Ok(());
            }
            if numberOfKnots == maximumNumberOfKnots {
                Melder_warning(&format!("drawSplines: too many knots ({})", maximumNumberOfKnots + 1));
                return Ok(());
            }
            knot[kn({ numberOfKnots += 1; numberOfKnots })] = value;
        }
    }
    let numberOfInteriorKnots = numberOfKnots - k;
    for i in 1..=k {
        if numberOfKnots == maximumNumberOfKnots {
            Melder_warning(&format!("drawSplines: too many knots ({})", maximumNumberOfKnots + 1));
            return Ok(());
        }
        knot[kn({ numberOfKnots += 1; numberOfKnots })] = high;
    }
    let nSplines = order + numberOfInteriorKnots;
    if nSplines == 0 {
        return Ok(());
    }
    g.Graphics_setWindow(low, high, ymin, ymax)?;
    g.Graphics_setInner();
    let numberOfPoints = 1000;
    let mut y = vec![0.0; (numberOfPoints) as usize];
    let dx = (high - low) / (numberOfPoints - 1) as f64;
    for i in 1..=nSplines {
        for j in 1..=numberOfPoints {
            let x = fma(dx, (j - 1) as f64, low);
            let mut yx = 0.0;
            if splineType == kMDS_splineType::M_SPLINE {
                yx = NUMmspline(&knot[kn(1)..kn(1) + max(0.0, numberOfKnots as f64) as usize], order, i, x)?;
            } else {
                yx = NUMispline(&knot[kn(1)..kn(1) + max(0.0, numberOfKnots as f64) as usize], order, i, x)?;
            }
            y[u(j)] = (if yx < ymin { ymin } else { (if yx > ymax { ymax } else { yx }) });
        }
        g.Graphics_function(&y, (1) as usize, (numberOfPoints) as usize, low, high)?;
    }
    g.Graphics_unsetInner();
    if garnish {
        let mut ts = String::new();
        let lastKnot = (if splineType == kMDS_splineType::I_SPLINE { numberOfKnots - 2 } else { numberOfKnots });
        g.Graphics_drawInnerBox();
        g.Graphics_textLeft(false, (if splineType == kMDS_splineType::M_SPLINE { "\\s{M}\\--spline" } else { "\\s{I}\\--spline" }));
        g.Graphics_marksTop(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        if low <= knot[kn(order)] {
            if order == 1 {
                ts = "t__1_".to_string();
            } else if order == 2 {
                ts = "{t__1_, t__2_}".to_string();
            } else {
                ts = format!("{{t__1_..t__{}_}}", order);
            }
            g.Graphics_markBottom(low, false, false, false, Some(&ts));
        }
        for i in 1..=numberOfInteriorKnots {
            if low <= knot[kn(k + i)] && knot[kn(k + i)] < high {
                ts = format!("t__{}_", order + i);
                g.Graphics_markBottom(knot[kn(k + i)], false, true, true, Some(&ts));
                g.Graphics_markTop(knot[kn(k + i)], true, false, false, None);
            }
        }
        if knot[kn(lastKnot - order + 1)] <= high {
            if order == 1 {
                ts = format!("t__{}_", lastKnot);
            } else {
                ts = format!("{{t__{}_, t__{}_}}", (if order == 2 { lastKnot - 1 } else { lastKnot - order + 1 }), lastKnot);
            }
            g.Graphics_markBottom(high, false, false, false, Some(&ts));
        }
    }
    Ok(())
}
pub fn drawMDSClassRelations(g: &mut Graphics) -> R<()> {
    let nBoxes = 6;
    let boxWidth = 0.3;
    let boxWidth2 = boxWidth / 2.0;
    let boxWidth3 = boxWidth / 3.0;
    let boxHeight = 0.1;
    let boxHeight2 = boxHeight / 2.0;
    let boxHeight3 = boxHeight / 3.0;
    let r_mm = 3.0;
    let dxt = 0.025;
    let dyt = 0.03;
    let dboxx = fma(-2.0, boxWidth, 1.0 - 0.2);
    let dboxy = fma(-4.0, boxHeight, 1.0) / 3.0;
    let mut x1 = 0.0;
    let mut x2 = 0.0;
    let mut xm = 0.0;
    let mut x23 = 0.0;
    let mut x13 = 0.0;
    let mut y1 = 0.0;
    let mut y2 = 0.0;
    let mut ym = 0.0;
    let mut y23 = 0.0;
    let mut y13 = 0.0;
    let x = [0.2, 0.2, 0.7, 0.2, 0.7, 0.2];
    let y = [0.9, 0.6, 0.6, 0.3, 0.3, 0.0];
    let text = vec!["Confusion".to_string(), "Dissimilarity  %\\de__%%ij%_".to_string(), "Similarity".to_string(), "Distance  %d__%%ij%_, %d\\'p__%%ij%_".to_string(), "ScalarProduct".to_string(), "Configuration".to_string()];
    g.Graphics_setWindow(-0.05, 1.05, -0.05, 1.05)?;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    for i in 1..=nBoxes {
        x2 = x[u(i)] + boxWidth;
        y2 = y[u(i)] + boxHeight;
        xm = x[u(i)] + boxWidth2;
        ym = y[u(i)] + boxHeight2;
        g.Graphics_roundedRectangle(x[u(i)], x2, y[u(i)], y2, r_mm);
        g.Graphics_text(xm, ym, &format!("{}", text[u(i)]));
    }
    g.Graphics_setLineWidth(2.0);
    g.Graphics_setTextAlignment(H::Left, V::Bottom);
    xm = x[u(1)] + boxWidth2;
    y2 = y[u(2)] + boxHeight;
    g.Graphics_arrow(xm, y[u(1)], xm, y2);
    g.Graphics_text(xm + dxt, y2 + dboxy / 2.0, "pdf");
    x1 = x[u(1)] + boxWidth;
    xm = x[u(3)] + boxWidth2;
    ym = y[u(1)] + boxHeight2;
    y2 = y[u(3)] + boxHeight;
    g.Graphics_line(x1, ym, xm, ym);
    g.Graphics_arrow(xm, ym, xm, y2);
    y2 += dboxy / 2.0 + dyt / 2.0;
    g.Graphics_text(xm + dxt, y2, "average");
    y2 -= dyt;
    g.Graphics_text(xm + dxt, y2, "houtgast");
    x1 = x[u(2)] + boxWidth;
    y23 = fma(2.0, boxHeight3, y[u(2)]);
    g.Graphics_arrow(x1, y23, x[u(3)], y23);
    y13 = y[u(2)] + boxHeight3;
    g.Graphics_arrow(x[u(3)], y13, x1, y13);
    x13 = x[u(4)] + boxWidth3;
    y1 = y[u(4)] + boxHeight;
    g.Graphics_arrow(x13, y1, x13, y[u(2)]);
    x23 = fma(2.0, boxWidth3, x[u(4)]);
    g.Graphics_arrow(x23, y[u(2)], x23, y1);
    x1 = x23 + dxt;
    y1 = y[u(2)] - dyt;
    x2 = 0.0 + dxt;
    y1 -= dyt;
    g.Graphics_text(x1, y1, "%d\\'p__%%ij%_ = %\\de__%%ij%_");
    g.Graphics_text(x2, y1, "absolute");
    y1 -= dyt;
    g.Graphics_text(x1, y1, "%d\\'p__%%ij%_ = %b\\.c%\\de__%%ij%_");
    g.Graphics_text(x2, y1, "ratio");
    y1 -= dyt;
    g.Graphics_text(x1, y1, "%d\\'p__%%ij%_ = %b\\.c%\\de__%%ij%_+%a");
    g.Graphics_text(x2, y1, "interval");
    y1 -= dyt;
    g.Graphics_text(x1, y1, "%d\\'p__%%ij%_ = \\s{I}-spline (%\\de__%%ij%_)");
    g.Graphics_text(x2, y1, "\\s{I}\\--spline");
    y1 -= dyt;
    g.Graphics_text(x1, y1, "%d\\'p__%%ij%_ = monotone (%\\de__%%ij%_)");
    g.Graphics_text(x2, y1, "monotone");
    x1 = x[u(4)] + boxWidth;
    ym = y[u(4)] + boxHeight2;
    g.Graphics_arrow(x1, ym, x[u(5)], ym);
    y1 = y[u(6)] + boxHeight;
    g.Graphics_arrow(x13, y1, x13, y[u(4)]);
    x13 = x[u(5)] + boxWidth3;
    x23 = fma(2.0, boxWidth3, x[u(6)]);
    y1 = y[u(5)] - dboxy / 2.0;
    g.Graphics_line(x13, y[u(5)], x13, y1);
    g.Graphics_line(x13, y1, x23, y1);
    g.Graphics_arrow(x23, y1, x23, y[u(6)] + boxHeight);
    x1 = x[u(6)] + boxWidth + dboxx / 2.0;
    g.Graphics_setTextAlignment(H::Centre, V::Bottom);
    g.Graphics_text(x1, y1, "\\s{TORSCA}");
    g.Graphics_setTextAlignment(H::Centre, V::Top);
    g.Graphics_text(x1, y1, "\\s{YTL}");
    g.Graphics_setLineType((1) as i32);
    x23 = fma(2.0, boxWidth3, x[u(5)]);
    ym = y[u(6)] + boxHeight2;
    g.Graphics_line(x23, y[u(5)], x23, ym);
    g.Graphics_arrow(x23, ym, x[u(6)] + boxWidth, ym);
    x1 = x[u(6)] + boxWidth + dboxx / 2.0 + boxWidth3;
    g.Graphics_setTextAlignment(H::Centre, V::Bottom);
    g.Graphics_text(x1, ym, "\\s{INDSCAL}");
    ym = y[u(2)] + boxHeight2;
    y2 = y[u(6)] + boxHeight2;
    g.Graphics_line(x[u(2)], ym, 0.0, ym);
    g.Graphics_line(0.0, ym, 0.0, y2);
    g.Graphics_arrow(0.0, y2, x[u(6)], y2);
    g.Graphics_setLineType((0) as i32);
    g.Graphics_setLineWidth(1.0);
    g.Graphics_setTextAlignment(H::Left, V::Bottom);
    Ok(())
}
/// strtod: el número del principio y cuántos bytes ocupa (0 si no hay).
fn strtod(x: &str) -> (f64, usize) {
    let sin = x.trim_start();
    let blanco = x.len() - sin.len();
    let n = (1..=sin.len()).rev().find(|&n| sin.is_char_boundary(n) && sin.as_bytes()[n - 1] < 128 && !sin[..n].ends_with(char::is_whitespace) && sin[..n].parse::<f64>().is_ok());
    n.map_or((0.0, 0), |n| (sin[..n].parse().unwrap(), blanco + n))
}
