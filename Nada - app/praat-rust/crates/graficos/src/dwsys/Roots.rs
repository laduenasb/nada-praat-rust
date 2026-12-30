// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Roots.cpp. Copyright (C) 1993-2020 David Weenink
use crate::comun::*;

pub fn NUMdcvector_extrema_re(v: &[(f64, f64)], lo: i64, hi: i64, mut out_min: Option<&mut f64>, mut out_max: Option<&mut f64>) {
    let mut min = v[u(lo)].0;
    let mut max = v[u(lo)].0;
    for i in lo + 1..=hi {
        if v[u(i)].0 < min {
            min = v[u(i)].0;
        } else if v[u(i)].0 > max {
            max = v[u(i)].0;
        }
    }
    if let Some(out_min) = out_min.as_deref_mut() {
        *out_min = min;
    }
    if let Some(out_max) = out_max.as_deref_mut() {
        *out_max = max;
    }
}
pub fn NUMdcvector_extrema_im(v: &[(f64, f64)], lo: i64, hi: i64, mut out_min: Option<&mut f64>, mut out_max: Option<&mut f64>) {
    let mut min = v[u(lo)].1;
    let mut max = v[u(lo)].1;
    for i in lo + 1..=hi {
        if v[u(i)].1 < min {
            min = v[u(i)].1;
        } else if v[u(i)].1 > max {
            max = v[u(i)].1;
        }
    }
    if let Some(out_min) = out_min.as_deref_mut() {
        *out_min = min;
    }
    if let Some(out_max) = out_max.as_deref_mut() {
        *out_max = max;
    }
}
pub fn Roots_draw(me: &Roots, g: &mut Graphics, mut rmin: f64, mut rmax: f64, mut imin: f64, mut imax: f64, symbol: &str, fontSize: f64, garnish: bool) -> R<()> {
    let oldFontSize = g.Graphics_inqFontSize();
    let eps = 1e-6;
    if rmax <= rmin {
        NUMdcvector_extrema_re(&me.roots, 1, me.numberOfRoots, Some(&mut rmin), Some(&mut rmax));
    }
    let mut denominator = if fabs(rmax) > fabs(rmin) { fabs(rmax) } else { fabs(rmin) };
    if denominator == 0.0 {
        denominator = 1.0;
    }
    if fabs((rmax - rmin) / denominator) < eps {
        rmin -= 1.0;
        rmax += 1.0;
    }
    if imax <= imin {
        NUMdcvector_extrema_im(&me.roots, 1, me.numberOfRoots, Some(&mut imin), Some(&mut imax));
    }
    denominator = if fabs(imax) > fabs(imin) { fabs(imax) } else { fabs(imin) };
    if denominator == 0.0 {
        denominator = 1.0;
    }
    if fabs((imax - imin) / denominator) < eps {
        imin -= 1.0;
        imax += 1.0;
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(rmin, rmax, imin, imax)?;
    g.Graphics_setFontSize(fontSize);
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    for i in 1..=me.numberOfRoots {
        let re = me.roots[u(i)].0;
        let im = me.roots[u(i)].1;
        if re >= rmin && re <= rmax && im >= imin && im <= imax {
            g.Graphics_text(re, im, symbol);
        }
    }
    g.Graphics_setFontSize(oldFontSize);
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        if rmin * rmax < 0.0 {
            g.Graphics_markLeft(0.0, true, true, true, Some("0"));
        }
        if imin * imax < 0.0 {
            g.Graphics_markBottom(0.0, true, true, true, Some("0"));
        }
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, "Imaginary part");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textBottom(true, "Real part");
    }
    Ok(())
}
