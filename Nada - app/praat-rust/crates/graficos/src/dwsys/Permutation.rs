// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Permutation.cpp. Copyright (C) 2005-2022, 2025 David Weenink
use crate::comun::*;

pub fn Permutation_drawAsLine(me: &Permutation, g: &mut Graphics, garnish: bool) -> R<()> {
    let xmin = 0.0;
    let xmax = me.numberOfElements as f64 + 1.0;
    let ymin = xmin;
    let ymax = xmax;
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let mut x = vec![0.0; (me.numberOfElements) as usize];
    let mut y = vec![0.0; (me.numberOfElements) as usize];
    for i in 1..=me.numberOfElements {
        x[u(i)] = i as f64;
        y[u(i)] = me.p[u(i)] as f64;
    }
    g.Graphics_polyline((me.numberOfElements) as usize, &x, &y)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_markLeft(1.0, true, true, false, Some(""));
        g.Graphics_markLeft(me.numberOfElements as f64, true, true, false, Some(""));
        g.Graphics_markBottom(1.0, true, true, false, Some(""));
        g.Graphics_markBottom(me.numberOfElements as f64, true, true, false, Some(""));
    }
    Ok(())
}
