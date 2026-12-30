// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Eigen.cpp. Copyright (C) 1993-2020, 2026 David Weenink
use crate::comun::*;

pub fn Graphics_ticks(g: &mut Graphics, min: f64, max: f64, hasNumber: bool, hasTick: bool, hasDottedLine: bool, integers: bool) {
    let mut range = max - min;
    let mut scale = 1.0;
    if range == 0.0 {
        return;
    } else if range > 1.0 {
        while range / scale > 10.0 {
            scale *= 10.0;
        }
        range /= scale;
    } else {
        while range / scale < 10.0 {
            scale /= 10.0;
        }
        range *= scale;
    }
    let dtick = (if range < 3.0 { 0.5 } else { 1.0 }) * scale;
    let mut tick = dtick * Melder_roundDown(min / dtick);
    if tick < min {
        tick += dtick;
    }
    while tick <= max {
        let xWC = if integers { round(tick) } else { tick };
        g.Graphics_markBottom(xWC, hasNumber, hasTick, hasDottedLine, None);
        tick += dtick;
    }
}
pub fn Eigen_getEigenvectorsExtrema(me: &Eigen, mut min: Option<&mut f64>, mut max: Option<&mut f64>) {
    let mut min_re = 0.0;
    let mut max_re = 0.0;
    NUMextrema_u_out(&me.eigenvectors.cells, &mut min_re, &mut max_re);
    if !me.onlyReals {
        let mut min_im = 0.0;
        let mut max_im = 0.0;
        NUMextrema_u_out(&me.eigenvectors_im.cells, &mut min_im, &mut max_im);
        min_re = if min_im < min_re { min_im } else { min_re };
        max_re = if max_re < max_im { max_im } else { max_re };
    }
    if let Some(min) = min.as_deref_mut() {
        *min = min_re;
    }
    if let Some(max) = max.as_deref_mut() {
        *max = max_re;
    }
}
pub fn Eigen_drawEigenvalues(me: &Eigen, g: &mut Graphics, mut first: i64, mut last: i64, mut ymin: f64, mut ymax: f64, fractionOfTotal: bool, cumulative: bool, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    let mut scale = 1.0;
    let mut sumOfEigenvalues = 0.0;
    if (first == 0 && last == 0) || last <= first {
        first = 1;
        last = me.numberOfEigenvalues;
    }
    if !(first >= 1 && last <= me.numberOfEigenvalues && first < last) { return throw(format!("The first and last index must be within the interval [1,{}].", me.numberOfEigenvalues)); }
    let xmin = first as f64 - 0.5;
    let xmax = last as f64 + 0.5;
    if me.onlyReals && (fractionOfTotal || cumulative) {
        sumOfEigenvalues = alg::Eigen_getSumOfEigenvalues(me, 0, 0);
        if sumOfEigenvalues <= 0.0 {
            sumOfEigenvalues = 1.0;
        }
        scale = sumOfEigenvalues;
    }
    if ymax <= ymin {
        ymax = alg::Eigen_getSumOfEigenvalues(me, (if cumulative { 1 } else { first }), first) / scale;
        ymin = alg::Eigen_getSumOfEigenvalues(me, (if cumulative { 1 } else { last }), last) / scale;
        if ymin > ymax {
            std::mem::swap(&mut ymin, &mut ymax);
        }
        if ymin == ymax {
            ymin = fma(-0.1, ymin, ymin);
            ymax = fma(0.1, ymax, ymax);
        }
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    for i in first..=last {
        let accu = alg::Eigen_getSumOfEigenvalues(me, (if cumulative { 1 } else { i }), i);
        g.Graphics_mark(i as f64, accu / scale, size_mm, mark);
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textLeft(true, (if fractionOfTotal { (if cumulative { "Cumulative fractional eigenvalue" } else { "Fractional eigenvalue" }) } else { (if cumulative { "Cumulative eigenvalue" } else { "Eigenvalue" }) }));
        Graphics_ticks(g, first as f64, last as f64, true, true, false, true);
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textBottom(true, "Index");
    }
    Ok(())
}
pub fn Eigen_drawEigenvector(me: &Eigen, g: &mut Graphics, ivec: i64, mut first: i64, mut last: i64, mut ymin: f64, mut ymax: f64, weigh: bool, size_mm: f64, mark: &str, connect: bool, rowLabels: Option<&[Option<String>]>, garnish: bool) -> R<()> {
    if ivec < 1 || ivec > me.numberOfEigenvalues {
        return Ok(());
    }
    if first >= last {
        first = 1;
        last = me.dimension;
    }
    if first < 1 || first > me.dimension || last < 1 || last > me.dimension {
        return Ok(());
    }
    let w = (if weigh && me.onlyReals { sqrt(me.eigenvalues[u(ivec)]) } else { 1.0 });
    let mut vec_re = me.eigenvectors.row(ivec as usize).to_vec();
    for v_ in &mut vec_re.iter_mut() { *v_ *= w; }
    let mut vec_im: Vec<f64> = Default::default();
    if !me.onlyReals {
        vec_im = me.eigenvectors_im.row(ivec as usize).to_vec();
        for v_ in &mut vec_im.iter_mut() { *v_ *= w; }
    }
    if ymax == ymin {
        Eigen_getEigenvectorsExtrema(me, Some(&mut ymin), Some(&mut ymax));
        ymax *= w;
        ymin *= w;
    }
    g.Graphics_setInner();
    let xmin = first as f64;
    let xmax = last as f64;
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    for i in first..=last {
        g.Graphics_mark(i as f64, vec_re[u(i)], size_mm, mark);
        if connect && i > first {
            g.Graphics_line(i as f64 - 1.0, vec_re[u(i - 1)], i as f64, vec_re[u(i)]);
        }
    }
    if !me.onlyReals {
        for i in first..=last {
            if connect && i > first {
                g.Graphics_line(i as f64 - 1.0, vec_im[u(i - 1)], i as f64, vec_im[u(i)]);
            }
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_markBottom(first as f64, false, true, false, Some(&rowLabels.map_or_else(|| ftoa::integer(first), |r| s(&r[u(first)]).into())));
        g.Graphics_markBottom(last as f64, false, true, false, Some(&rowLabels.map_or_else(|| ftoa::integer(last), |r| s(&r[u(last)]).into())));
        g.Graphics_drawInnerBox();
        if ymin * ymax < 0.0 {
            g.Graphics_markLeft(0.0, true, true, true, None);
        }
        g.Graphics_marksLeft(2, true, true, false);
        if rowLabels.is_none() {
            g.Graphics_textBottom(true, "Element number");
        }
    }
    Ok(())
}
