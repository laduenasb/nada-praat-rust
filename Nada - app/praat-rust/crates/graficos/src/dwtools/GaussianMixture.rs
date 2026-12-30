// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/GaussianMixture.cpp. Copyright (C) 2011-2023 David Weenink
use crate::comun::*;

pub fn GaussianMixture_PCA_drawMarginalPdf(me: &GaussianMixture, thee: &PCA, g: &mut Graphics, d: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, mut npoints: i64, nbins: i64, garnish: bool) -> R<()> {
    if !(me.dimension == thee.dimension) { return throw("The dimensions should agree."); }
    if !(d >= 1 && d <= me.dimension) { return throw(format!("The dimension must be in the range from 1 to {}.", me.dimension)); }
    if npoints <= 1 {
        npoints = 1000;
    }
    let nsigmas = 2.0;
    if xmax <= xmin {
        (xmin, xmax) = alg::GaussianMixture_PCA_getIntervalAlongDirection(me, thee, d, nsigmas)?;
    }
    let dx = (xmax - xmin) / npoints as f64;
    let x1 = fma(0.5, dx, xmin);
    let scalef = (if nbins <= 0 { 1.0 } else { 1.0 });
    let mut p = vec![0.0; (npoints) as usize];
    for i in 1..=npoints {
        let x = fma((i - 1) as f64, dx, x1);
        p[u(i)] = scalef * alg::GaussianMixture_getMarginalProbabilityAtPosition(me, thee.eigenvectors.row(d as usize), x);
    }
    let pmax = NUMmax_u(&p);
    if isundef(pmax) {
        return Ok(());
    }
    if ymin >= ymax {
        ymin = 0.0;
        ymax = pmax;
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_function(&p, (1) as usize, (npoints) as usize, x1, fma(-0.5, dx, xmax))?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_markBottom(xmin, true, true, false, None);
        g.Graphics_markBottom(xmax, true, true, false, None);
        g.Graphics_markLeft(ymin, true, true, false, None);
        g.Graphics_markLeft(ymax, true, true, false, None);
    }
    Ok(())
}
pub fn GaussianMixture_drawMarginalPdf(me: &GaussianMixture, g: &mut Graphics, d: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, mut npoints: i64, _nada: i64, garnish: bool) -> R<()> {
    if !(d >= 1 && d <= me.dimension) { return throw(format!("The dimension should be in the range from 1 to {}.", me.dimension)); }
    if npoints <= 1 {
        npoints = 1000;
    }
    let nsigmas = 2.0;
    if xmax <= xmin {
        (xmin, xmax) = alg::GaussianMixture_getIntervalAlongDirection(me, d, nsigmas)?;
    }
    let dx = (xmax - xmin) / (npoints - 1) as f64;
    let scalef = 1.0;
    let mut p = vec![0.0; (npoints) as usize];
    let mut pos = vec![0.0; (me.dimension) as usize];
    for k in 1..=me.dimension {
        pos[u(k)] = (if k == d { 1.0 } else { 0.0 });
    }
    for i in 1..=npoints {
        let x = fma((i - 1) as f64, dx, xmin);
        p[u(i)] = scalef * alg::GaussianMixture_getMarginalProbabilityAtPosition(me, &pos, x);
    }
    let pmax = NUMmax_u(&p);
    if isundef(pmax) {
        return Ok(());
    }
    if ymin >= ymax {
        ymin = 0.0;
        ymax = pmax;
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_function(&p, (1) as usize, (npoints) as usize, xmin, xmax)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_markBottom(xmin, true, true, false, None);
        g.Graphics_markBottom(xmax, true, true, false, None);
        g.Graphics_markLeft(ymin, true, true, false, None);
        g.Graphics_markLeft(ymax, true, true, false, None);
    }
    Ok(())
}
pub fn GaussianMixture_PCA_drawConcentrationEllipses(me: &GaussianMixture, him: &PCA, g: &mut Graphics, scale: f64, confidence: bool, label: Option<&str>, d1: i64, d2: i64, xmin: f64, xmax: f64, ymin: f64, ymax: f64, fontSize: f64, garnish: bool) -> R<()> {
    if !(me.dimension == him.dimension) { return throw("The numbers of dimensions should agree."); }
    let dim1 = d1.abs();
    let dim2 = d2.abs();
    if !(dim1 >= 1 && dim1 <= me.dimension && dim2 >= 1 && dim2 <= me.dimension) { return throw(format!("The dimension numbers should be in the range from 1 to {} (or the negative of this value for a reversed axis).", me.dimension)); }
    let mut eigenvector1 = him.eigenvectors.row(dim1 as usize).to_vec();
    let mut eigenvector2 = him.eigenvectors.row(dim2 as usize).to_vec();
    if d1 < 0 {
        for v_ in &mut eigenvector1.iter_mut() { *v_ *= -1.0; }
    }
    if d2 < 0 {
        for v_ in &mut eigenvector2.iter_mut() { *v_ *= -1.0; }
    }
    let mut thee = alg::SSCPList_toTwoDimensions(&comoSSCPs(&me.covariances.as_ref().unwrap().items), &eigenvector1, &eigenvector2);
    SSCPList_drawConcentrationEllipses(&comoSSCPs(&thee.items), g, -scale, confidence, label, 1, 2, xmin, xmax, ymin, ymax, fontSize, false)?;
    if garnish {
        let mut llabel = String::new();
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        llabel = Melder_sprint(40, &&format!("pc {}", d2));
        g.Graphics_textLeft(true, &format!("{}", llabel));
        g.Graphics_marksBottom(2, true, true, false);
        llabel = Melder_sprint(40, &&format!("pc {}", d1));
        g.Graphics_textBottom(true, &format!("{}", llabel));
    }
    Ok(())
}
pub fn GaussianMixture_drawConcentrationEllipses(me: &GaussianMixture, g: &mut Graphics, scale: f64, confidence: bool, label: Option<&str>, pcaDirections: bool, d1: i64, d2: i64, xmin: f64, xmax: f64, ymin: f64, ymax: f64, fontSize: f64, garnish: bool) -> R<()> {
    let dim1 = d1.abs();
    let dim2 = d2.abs();
    if !(dim1 >= 1 && dim1 <= me.dimension && dim2 >= 1 && dim2 <= me.dimension) { return throw(format!("The dimensions should be in the range from 1 to {} (or the negative of this value for a reversed axis).", me.dimension)); }
    if !pcaDirections {
        SSCPList_drawConcentrationEllipses(&comoSSCPs(&me.covariances.as_ref().unwrap().items), g, -scale, confidence, label, dim1, dim2, xmin, xmax, ymin, ymax, fontSize, garnish)?;
        return Ok(());
    }
    let mut him = alg::GaussianMixture_to_PCA(me)?;
    GaussianMixture_PCA_drawConcentrationEllipses(me, &him, g, scale, confidence, label, d1, d2, xmin, xmax, ymin, ymax, fontSize, garnish)?;
    Ok(())
}
