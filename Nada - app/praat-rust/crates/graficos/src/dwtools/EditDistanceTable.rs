// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/EditDistanceTable.cpp. Copyright (C) 2012-2020,2022 David Weenink, 2025,2026 Paul Boersma
use crate::comun::*;

pub fn EditDistanceTable_draw(me: &EditDistanceTable, graphics: &mut Graphics, iformat: i64, precision: i64, angle: f64) -> R<()> {
    let rowmin = 1;
    let rowmax = me.numberOfRows;
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(0.5, me.numberOfColumns as f64 + 0.5, 0.0, 1.0)?;
    let leftMargin = getLeftMargin(graphics);
    let lineSpacing = getLineSpacing(graphics);
    let maxTextWidth = getMaxRowLabelWidth(me, graphics, rowmin, rowmax);
    let mut y = fma(0.1, lineSpacing, 1.0);
    let mut onPath = praat_melder::tensor::Mat::<bool>::zero(me.numberOfRows as usize, me.numberOfColumns as usize);
    for i in 1..=me.pathLength {
        let poi = &me.path[u(i)];
        onPath[p(poi.y, poi.x)] = true;
    }
    for irow in (0 + 1..=me.numberOfRows).rev() {
        graphics.Graphics_setTextAlignment(H::Right, V::Half);
        if !me.rowLabels.is_empty() && me.rowLabels[u(irow)].is_some() && car(s(&me.rowLabels[u(irow)]), 0) != '\0' {
            graphics.Graphics_text(0.5 - leftMargin, y, s(&me.rowLabels[u(irow)]));
        }
        graphics.Graphics_setTextAlignment(H::Centre, V::Half);
        for icol in 1..=me.numberOfColumns {
            let mut text = String::new();
            print4(&mut text, me.data[p(irow, icol)], iformat, 0, precision);
            graphics.Graphics_setBold(onPath[p(irow, icol)]);
            graphics.Graphics_text(icol as f64, y, &format!("{}", text));
            if onPath[p(irow, icol)] {
                graphics.Graphics_rectangle(icol as f64 - 0.5, icol as f64 + 0.5, fma(-0.5, lineSpacing, y), fma(0.5, lineSpacing, y));
            }
        }
        y -= lineSpacing;
        graphics.Graphics_setBold(false);
    }
    let mut left = 0.5;
    if maxTextWidth > 0.0 {
        left -= fma(2.0, leftMargin, maxTextWidth);
    }
    graphics.Graphics_line(left, y, me.numberOfColumns as f64 + 0.5, y);
    graphics.Graphics_setTextRotation(angle);
    if angle < 0.0 {
        y = fma(-0.3, lineSpacing, y);
        graphics.Graphics_setTextAlignment(H::Left, V::Half);
    } else if angle > 0.0 {
        graphics.Graphics_setTextAlignment(H::Right, V::Half);
        y = fma(-0.3, lineSpacing, y);
    } else {
        graphics.Graphics_setTextAlignment(H::Centre, V::Top);
    }
    for icol in 1..=me.numberOfColumns {
        if !me.columnLabels.is_empty() && me.columnLabels[u(icol)].is_some() && car(s(&me.columnLabels[u(icol)]), 0) != '\0' {
            graphics.Graphics_text(icol as f64, y, s(&me.columnLabels[u(icol)]));
        }
    }
    graphics.Graphics_setTextRotation(0.0);
    y -= lineSpacing;
    graphics.Graphics_line(0.5, y, 0.5, fma(0.5, lineSpacing, 1.0));
    graphics.Graphics_unsetInner();
    Ok(())
}
pub fn EditDistanceTable_drawEditOperations(me: &EditDistanceTable, graphics: &mut Graphics) -> R<()> {
    let oinsertion = "i";
    let insertion = "*";
    let odeletion = "d";
    let deletion = "*";
    let osubstitution = "s";
    let oequal = "";
    graphics.Graphics_setWindow(0.5, me.pathLength as f64 - 0.5, 0.0, 1.0)?;
    let lineSpacing = getLineSpacing(graphics);
    let ytarget = 1.0 - lineSpacing;
    let ysource = fma(-2.0, lineSpacing, ytarget);
    let yoper = ysource - lineSpacing;
    graphics.Graphics_setTextAlignment(H::Centre, V::Bottom);
    for i in 2..=me.pathLength {
        let p = &me.path[u(i)];
        let p1 = &me.path[u(i - 1)];
        let x = (i - 1) as f64;
        if p.x == p1.x {
            graphics.Graphics_text(x, ytarget, s(&me.rowLabels[u(p.y)]));
            graphics.Graphics_text(x, ysource, deletion);
            graphics.Graphics_text(x, yoper, oinsertion);
        } else if p.y == p1.y {
            graphics.Graphics_text(x, ytarget, insertion);
            graphics.Graphics_text(x, ysource, s(&me.columnLabels[u(p.x)]));
            graphics.Graphics_text(x, yoper, odeletion);
        } else {
            graphics.Graphics_text(x, ytarget, s(&me.rowLabels[u(p.y)]));
            graphics.Graphics_text(x, ysource, s(&me.columnLabels[u(p.x)]));
            graphics.Graphics_text(x, yoper, (if s(&me.rowLabels[u(p.y)]) == s(&me.columnLabels[u(p.x)]) { oequal } else { osubstitution }));
        }
        graphics.Graphics_line(x, ysource + lineSpacing, x, fma(-0.1, lineSpacing, ytarget));
    }
    Ok(())
}
