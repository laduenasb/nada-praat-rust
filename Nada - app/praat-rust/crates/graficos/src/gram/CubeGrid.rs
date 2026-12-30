// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/CubeGrid.cpp. Copyright (C) 2023 Paul Boersma
use crate::comun::*;

pub fn CubeGrid_paintInside(me: &CubeGrid, graphics: &mut Graphics, mut tmin: f64, mut tmax: f64) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    graphics.Graphics_setColour(Melder_WHITE);
    graphics.Graphics_setWindow(0.0, 1.0, 0.0, 1.0)?;
    graphics.Graphics_fillRectangle(0.0, 1.0, 0.0, 1.0);
    graphics.Graphics_setWindow(tmin, tmax, 0.0, (me.tiers.at.len() as i64) as f64)?;
    for itier in 1..=me.tiers.at.len() as i64 {
        let tier = &me.tiers.at[u(itier)];
        let ymin = (me.tiers.at.len() as i64 - itier) as f64;
        let ymax = ymin + 1.0;
        for ipoint in 1..=tier.points.at.len() as i64 {
            let point = &tier.points.at[u(ipoint)];
            if point.xmax > tmin && point.xmin < tmax {
                let xmin = Melder_clippedLeft(tmin, point.xmin);
                let xmax = Melder_clippedRight(point.xmax, tmax);
                graphics.Graphics_setColour([point.red, point.green, point.blue]);
                graphics.Graphics_fillRectangle(xmin, xmax, ymin, ymax);
            }
        }
        graphics.Graphics_setColour(Melder_BLACK);
        if itier > 1 {
            graphics.Graphics_setLineWidth(1.0);
            graphics.Graphics_line(tmin, ymax, tmax, ymax);
        }
    }
    graphics.Graphics_setLineWidth(1.0);
    graphics.Graphics_setColour(Melder_BLACK);
    Ok(())
}
pub fn CubeGrid_paint(me: &CubeGrid, g: &mut Graphics, tmin: f64, tmax: f64, garnish: bool) -> R<()> {
    g.Graphics_setInner();
    CubeGrid_paintInside(me, g, tmin, tmax)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
    }
    Ok(())
}
