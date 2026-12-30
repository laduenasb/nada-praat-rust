// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/VocalTractTier.cpp. Copyright (C) 2012-2020 David Weenink
use crate::comun::*;

pub fn VocalTract_drawSegments(me: &VocalTract, g: &mut Graphics, maxLength: f64, maxArea: f64, closedAtGlottis: bool) -> R<()> {
    g.Graphics_setInner();
    let maxCrossection = sqrt(maxArea);
    g.Graphics_setWindow(0.0, maxLength, -maxCrossection, maxCrossection)?;
    for isection in 1..=me.nx {
        let x1 = (isection as f64 - 1.0) * me.dx;
        let x2 = x1 + me.dx;
        let crosssection2 = sqrt(me.z[p(1, isection)]);
        g.Graphics_line(x1, crosssection2, x2, crosssection2);
        g.Graphics_line(x1, -crosssection2, x2, -crosssection2);
        if isection > 1 {
            let crosssection1 = sqrt(me.z[p(1, isection - 1)]);
            g.Graphics_line(x1, crosssection1, x1, crosssection2);
            g.Graphics_line(x1, -crosssection1, x1, -crosssection2);
        } else if isection == 1 && closedAtGlottis {
            g.Graphics_line(x1, crosssection2, x1, -crosssection2);
        }
    }
    g.Graphics_unsetInner();
    Ok(())
}
