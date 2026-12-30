// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/NoulliGrid.cpp. Copyright (C) 2018,2020,2021,2023 Paul Boersma
use crate::comun::*;

pub fn NoulliGrid_paintInside(me: &NoulliGrid, graphics: &mut Graphics, mut tmin: f64, mut tmax: f64) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    graphics.Graphics_setColour(Melder_WHITE);
    graphics.Graphics_setWindow(0.0, 1.0, 0.0, 1.0)?;
    graphics.Graphics_fillRectangle(0.0, 1.0, 0.0, 1.0);
    if me.numberOfCategories == 2 {
        graphics.Graphics_setWindow(tmin, tmax, 0.0, 1.0)?;
        graphics.Graphics_setLineWidth(3.0);
        for itier in 1..=me.tiers.at.len() as i64 {
            let tier = &me.tiers.at[u(itier)];
            for ipoint in 1..tier.points.at.len() as i64 {
                let point = &tier.points.at[u(ipoint)];
                let nextPoint = &tier.points.at[u(ipoint + 1)];
                let time = 0.5 * (point.xmin + point.xmax);
                let nextTime = 0.5 * (nextPoint.xmin + nextPoint.xmax);
                if time > tmin && nextTime < tmax {
                    let prob = point.probabilities[u(1)];
                    let nextProb = nextPoint.probabilities[u(1)];
                    graphics.Graphics_setColour(Melder_cyclingBackgroundColour(itier));
                    graphics.Graphics_line(time, prob, nextTime, nextProb);
                }
            }
            graphics.Graphics_setColour(Melder_BLACK);
        }
    } else {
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
                    let mut prob1 = 1.0;
                    for icategory in 1..=point.numberOfCategories {
                        let prob2 = prob1;
                        prob1 -= point.probabilities[u(icategory)];
                        graphics.Graphics_setColour(Melder_cyclingBackgroundColour(icategory));
                        graphics.Graphics_fillRectangle(xmin, xmax, fma(prob1, (ymax - ymin), ymin), fma(prob2, (ymax - ymin), ymin));
                    }
                }
            }
            graphics.Graphics_setColour(Melder_BLACK);
            if itier > 1 {
                graphics.Graphics_setLineWidth(1.0);
                graphics.Graphics_line(tmin, ymax, tmax, ymax);
            }
        }
    }
    graphics.Graphics_setLineWidth(1.0);
    graphics.Graphics_setColour(Melder_BLACK);
    Ok(())
}
pub fn NoulliGrid_paint(me: &NoulliGrid, g: &mut Graphics, tmin: f64, tmax: f64, garnish: bool) -> R<()> {
    g.Graphics_setInner();
    NoulliGrid_paintInside(me, g, tmin, tmax)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
    }
    Ok(())
}
