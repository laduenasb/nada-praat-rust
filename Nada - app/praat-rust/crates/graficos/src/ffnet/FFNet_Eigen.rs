// SPDX-License-Identifier: GPL-3.0-or-later
//! FFNet/FFNet_Eigen.cpp. Copyright (C) 1994-2019 David Weenink
use crate::comun::*;

pub fn FFNet_Eigen_drawIntersection(me: &FFNet, eigen: &Eigen, g: &mut Graphics, pcx: i64, pcy: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64) -> R<()> {
    if pcx > eigen.numberOfEigenvalues || pcy > eigen.numberOfEigenvalues || me.numberOfInputs != eigen.dimension {
        return Ok(());
    }
    let mut x1 = 0.0;
    let mut x2 = 0.0;
    let mut y1 = 0.0;
    let mut y2 = 0.0;
    if xmax <= xmin || ymax <= ymin {
        [x1, x2, y1, y2] = g.Graphics_inqWindow();
    }
    if xmax <= xmin {
        xmin = x1;
        xmax = x2;
    }
    if ymax <= ymin {
        ymin = y1;
        ymax = y2;
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    for i in 1..=me.numberOfUnitsInLayer[u(1)] {
        let unitOffset = me.numberOfInputs + 1;
        let mut c1 = 0.0;
        let mut c2 = 0.0;
        for j in 1..=me.numberOfInputs {
            c1 = fma(me.w[u(me.wFirst[u(unitOffset + i)] + j - 1)], eigen.eigenvectors[p(pcx, j)], c1);
            c2 = fma(me.w[u(me.wFirst[u(unitOffset + i)] + j - 1)], eigen.eigenvectors[p(pcy, j)], c2);
        }
        let mut x: Vec<f64> = vec![Default::default(); (6) as usize];
        let mut y: Vec<f64> = vec![Default::default(); (6) as usize];
        let mut xs: Vec<f64> = vec![Default::default(); (3) as usize];
        let mut ys: Vec<f64> = vec![Default::default(); (3) as usize];
        x[u(5)] = xmin;
        x[u(2)] = x[u(5)];
        x[u(1)] = x[u(2)];
        x[u(4)] = xmax;
        x[u(3)] = x[u(4)];
        y[u(5)] = ymin;
        y[u(4)] = y[u(5)];
        y[u(1)] = y[u(4)];
        y[u(3)] = ymax;
        y[u(2)] = y[u(3)];
        let mut ns = 0;
        let bias = me.w[u(me.wLast[u(unitOffset + i)])];
        for j in 1..=4 {
            let p1 = fma(c1, x[u(j)], c2 * y[u(j)]) + bias;
            let p2 = fma(c1, x[u(j + 1)], c2 * y[u(j + 1)]) + bias;
            let r = fabs(p1) / (fabs(p1) + fabs(p2));
            if p1 * p2 > 0.0 || r == 0.0 {
                continue;
            }
            if { ns += 1; ns } > 2 {
                break;
            }
            xs[u(ns)] = fma((x[u(j + 1)] - x[u(j)]), r, x[u(j)]);
            ys[u(ns)] = fma((y[u(j + 1)] - y[u(j)]), r, y[u(j)]);
        }
        if ns < 2 {
            eprintln!("Intersection for unit {i} outside range");
        } else {
            g.Graphics_line(xs[u(1)], ys[u(1)], xs[u(2)], ys[u(2)]);
        }
    }
    g.Graphics_unsetInner();
    Ok(())
}
pub fn FFNet_Eigen_drawDecisionPlaneInEigenspace(me: &FFNet, thee: &Eigen, g: &mut Graphics, unit: i64, layer: i64, pcx: i64, pcy: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64) -> R<()> {
    if layer > me.numberOfLayers || unit > me.numberOfUnitsInLayer[u(layer)] || pcx > thee.numberOfEigenvalues || pcy > thee.numberOfEigenvalues {
        return Ok(());
    }
    let numberOfUnitsInLayer_m1 = (if layer == 1 { me.numberOfInputs } else { me.numberOfUnitsInLayer[u(layer - 1)] });
    if numberOfUnitsInLayer_m1 != thee.dimension {
        return Ok(());
    }
    let mut x1 = 0.0;
    let mut x2 = 0.0;
    let mut y1 = 0.0;
    let mut y2 = 0.0;
    [x1, x2, y1, y2] = g.Graphics_inqWindow();
    if xmax <= xmin {
        xmin = x1;
        xmax = x2;
    }
    if ymax <= ymin {
        ymin = y1;
        ymax = y2;
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let node = alg::FFNet_getNodeNumberFromUnitNumber(me, unit, layer);
    if node < 1 {
        return Ok(());
    }
    let iw = me.wFirst[u(node)] - 1;
    let mut we1 = 0.0;
    let mut we2 = 0.0;
    for i in 1..=numberOfUnitsInLayer_m1 {
        we1 = fma(me.w[u(iw + i)], thee.eigenvectors[p(pcx, i)], we1);
        we2 = fma(me.w[u(iw + i)], thee.eigenvectors[p(pcy, i)], we2);
    }
    let bias = me.w[u(me.wLast[u(node)])];
    x1 = xmin;
    x2 = xmax;
    y1 = ymin;
    y2 = ymax;
    if we1 != 0.0 {
        x1 = -bias / we1;
        y1 = 0.0;
    }
    if we2 != 0.0 {
        x2 = 0.0;
        y2 = -bias / we2;
    }
    if we1 == 0.0 && we2 == 0.0 {
        Melder_warning(&format!("We cannot draw the intersection of the neural net decision plane\nfor unit {unit} in layer {layer} with the plane spanned by the eigenvectors because \nboth planes are parallel."));
        return Ok(());
    }
    let c = NUMgetIntersectionsWithRectangle(x1, y1, x2, y2, xmin, ymin, xmax, ymax)?;
    if c.len() == 2 {
        g.Graphics_line(c[0].0, c[0].1, c[1].0, c[1].1);
    } else {
        Melder_warning("There were no intersections in the drawing area.\nPlease enlarge the drawing area.");
    }
    g.Graphics_unsetInner();
    Ok(())
}
