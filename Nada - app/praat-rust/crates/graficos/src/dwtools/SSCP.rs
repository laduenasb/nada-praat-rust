// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/SSCP.cpp. Copyright (C) 1993-2020 David Weenink
use crate::comun::*;

pub fn getEllipseBoundingBoxCoordinates(me: &SSCP, scale: f64, confidence: bool, mut out_xmin: Option<&mut f64>, mut out_xmax: Option<&mut f64>, mut out_ymin: Option<&mut f64>, mut out_ymax: Option<&mut f64>) -> R<()> {
    let (a, b, cs, _) = NUMeigencmp22(me.data[p(1, 1)], me.data[p(1, 2)], me.data[p(2, 2)]);
    let (width, height) = NUMgetEllipseBoundingBox(sqrt(a), sqrt(b), cs)?;
    let lscale = alg::SSCP_getEllipseScalefactor(me, scale, confidence)?;
    let xmin = me.centroid[u(1)] - lscale * width / 2.0;
    let xmax = fma(lscale, width, xmin);
    let ymin = me.centroid[u(2)] - lscale * height / 2.0;
    let ymax = fma(lscale, height, ymin);
    if let Some(out_xmin) = out_xmin.as_deref_mut() {
        *out_xmin = xmin;
    }
    if let Some(out_xmax) = out_xmax.as_deref_mut() {
        *out_xmax = xmax;
    }
    if let Some(out_ymin) = out_ymin.as_deref_mut() {
        *out_ymin = ymin;
    }
    if let Some(out_ymax) = out_ymax.as_deref_mut() {
        *out_ymax = ymax;
    }
    Ok(())
}
pub fn _SSCP_extractTwoDimensions(me: &SSCP, d1: i64, d2: i64) -> SSCP {
    let mut thee = alg::SSCP_create(2);
    if me.numberOfRows == 1 {
        thee.data[p(1, 1)] = me.data[p(1, d1)];
        thee.data[p(2, 2)] = me.data[p(1, d2)];
    } else {
        thee.data[p(1, 1)] = me.data[p(d1, d1)];
        thee.data[p(2, 2)] = me.data[p(d2, d2)];
        thee.data[p(1, 2)] = me.data[p(d1, d2)];
        thee.data[p(2, 1)] = thee.data[p(1, 2)];
    }
    thee.centroid[u(1)] = me.centroid[u(d1)];
    thee.centroid[u(2)] = me.centroid[u(d2)];
    thee.numberOfObservations = me.numberOfObservations;
    alg::TableOfReal_setColumnLabel(&mut thee, 1, me.columnLabels[u(d1)].as_deref());
    alg::TableOfReal_setColumnLabel(&mut thee, 2, me.columnLabels[u(d2)].as_deref());
    alg::TableOfReal_setRowLabel(&mut thee, 1, me.columnLabels[u(d1)].as_deref());
    alg::TableOfReal_setRowLabel(&mut thee, 2, me.columnLabels[u(d2)].as_deref());
    thee
}
pub fn SSCP_drawTwoDimensionalEllipse_inside(me: &SSCP, g: &mut Graphics, scale: f64, label: &str, fontSize: f64) -> R<()> {
    let _ = (|| -> R<()> {
        let nsteps = 100;
        let mut x = vec![0.0; (nsteps + 1) as usize];
        let mut y = vec![0.0; (nsteps + 1) as usize];
        let (eval1, eval2, cosine, sine) = NUMeigencmp22(me.data[p(1, 1)], me.data[p(1, 2)], me.data[p(2, 2)]);
        let a = scale * sqrt(eval1) / 2.0;
        let b = scale * sqrt(eval2) / 2.0;
        let angle_inc = NUM2pi / nsteps as f64;
        for i in 1..=nsteps + 1 {
            let phi = (i - 1) as f64 * angle_inc;
            x[u(i)] = a * cos(phi);
            y[u(i)] = b * sin(phi);
        }
        for i in 1..=nsteps + 1 {
            let xp = fma(cosine, x[u(i)], -(sine * y[u(i)]));
            y[u(i)] = fma(sine, x[u(i)], cosine * y[u(i)]);
            x[u(i)] = xp;
        }
        for v_ in &mut x.iter_mut() { *v_ += me.centroid[u(1)]; }
        for v_ in &mut y.iter_mut() { *v_ += me.centroid[u(2)]; }
        g.Graphics_polyline((nsteps + 1) as usize, &x, &y)?;
        if true && fontSize > 0.0 {
            let oldFontSize = g.Graphics_inqFontSize();
            g.Graphics_setFontSize(fontSize);
            g.Graphics_setTextAlignment(H::Centre, V::Half);
            g.Graphics_text(me.centroid[u(1)], me.centroid[u(2)], label);
            g.Graphics_setFontSize(oldFontSize);
        }
        Ok(())
    })();
    Ok(())
}
pub fn SSCP_drawConcentrationEllipse(me: &SSCP, g: &mut Graphics, mut scale: f64, confidence: i64, d1: i64, d2: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    if !(d1 > 0 && d1 <= me.numberOfRows && d2 > 0 && d2 <= me.numberOfRows && d1 != d2) { return throw("Incorrect axes."); }
    let mut thee = _SSCP_extractTwoDimensions(me, d1, d2);
    let mut xmn = 0.0;
    let mut xmx = 0.0;
    let mut ymn = 0.0;
    let mut ymx = 0.0;
    getEllipseBoundingBoxCoordinates(&thee, scale, confidence != 0, Some(&mut xmn), Some(&mut xmx), Some(&mut ymn), Some(&mut ymx))?;
    if xmax == xmin {
        xmin = xmn;
        xmax = xmx;
    }
    if ymax == ymin {
        ymin = ymn;
        ymax = ymx;
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setInner();
    scale = alg::SSCP_getEllipseScalefactor(&thee, scale, confidence != 0)?;
    if !(scale > 0.0) { return throw("The scale factor should be larger than zero."); }
    SSCP_drawTwoDimensionalEllipse_inside(&thee, g, scale, Default::default(), 0.0)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_marksBottom(2, true, true, false);
    }
    Ok(())
}
pub fn SSCPList_drawConcentrationEllipses(me: &[&SSCP], g: &mut Graphics, scale: f64, confidence: bool, label: Option<&str>, dimension1: i64, dimension2: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, fontSize: f64, garnish: bool) -> R<()> {
    (|| -> R<()> {
        let t = me[0];
        if !(dimension1 > 0) { return throw(format!("Dimension 1 should be positive, not {}.", dimension1)); }
        if !(dimension1 <= t.numberOfColumns) { return throw(format!("Dimension 1 should not exceed the number of dimensions ({}), but is in fact {}.", t.numberOfColumns, dimension1)); }
        if !(dimension2 > 0) { return throw(format!("Dimension 2 should be positive, not {}.", dimension2)); }
        if !(dimension2 <= t.numberOfColumns) { return throw(format!("Dimension 2 should not exceed the number of dimensions ({}), but is in fact {}.", t.numberOfColumns, dimension2)); }
        if !(dimension1 != dimension2) { return throw(format!("Dimension 1 and dimension 2 should be different, but are in fact {} and {}.", dimension1, dimension2)); }
        let mut thee = alg::SSCPList_extractTwoDimensions(me, dimension1, dimension2);
        if xmin == xmax || ymin == ymax {
            let [boundingBox_xmin, boundingBox_xmax, boundingBox_ymin, boundingBox_ymax] = alg::SSCPList_getEllipsesBoundingBoxCoordinates(&comoSSCPs(&thee.items), scale, confidence)?.map(|x| x.clamp(-f64::MAX, f64::MAX));   // MelderExtremaWithInit empieza en DBL_MAX
            if xmin == xmax {
                xmin = boundingBox_xmin;
                xmax = boundingBox_xmax;
            }
            if ymin == ymax {
                ymin = boundingBox_ymin;
                ymax = boundingBox_ymax;
            }
        }
        g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
        g.Graphics_setInner();
        for i in 1..=thee.items.len() as i64 {
            let ti = como_sscp(&*thee.items[u(i)]);
            let lscale = alg::SSCP_getEllipseScalefactor(ti, scale, confidence)?;
            if lscale < 0.0 {
                continue;
            }
            if label.is_none_or(|l| Melder_cmp(l, s(&ti.name)) as i64 == 0) {
                SSCP_drawTwoDimensionalEllipse_inside(ti, g, lscale, s(&ti.name), fontSize)?;
            }
        }
        g.Graphics_unsetInner();
        if garnish {
            let t1 = me[0];
            g.Graphics_drawInnerBox();
            g.Graphics_marksLeft(2, true, true, false);
            g.Graphics_textLeft(true, &t1.columnLabels[u(dimension2)].clone().unwrap_or_else(|| format!("Dimension {}", dimension2)));
            g.Graphics_marksBottom(2, true, true, false);
            g.Graphics_textBottom(true, &t1.columnLabels[u(dimension1)].clone().unwrap_or_else(|| format!("Dimension {}", dimension1)));
        }
        Ok(())
    })().context(|| "Concentration ellipses not drawn.".into())
}
/// Las clases que heredan de SSCP, vistas como SSCP.
pub fn como_sscp(x: &dyn Data) -> &SSCP { let a = x.as_any(); if let Some(x) = a.downcast_ref::<SSCP>() { x } else if let Some(x) = a.downcast_ref::<Covariance>() { x } else { a.downcast_ref::<Correlation>().expect("no es un SSCP") } }
pub fn comoSSCPs(me: &[Box<dyn Data>]) -> Vec<&SSCP> { me.iter().map(|x| como_sscp(&**x)).collect() }
