// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Polygon_extensions.cpp. Copyright (C) 1993-2020 David Weenink
use crate::comun::*;

pub fn Polygon_Categories_draw(me: &Polygon, thee: &Categories, graphics: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    if me.numberOfPoints != thee.items.len() as i64 {
        return Ok(());
    }
    if xmax == xmin {
        let xrange = &NUMextrema_u(&me.x);
        if xrange.undef() {
            return Ok(());
        }
        let mut tmp = 0.5 * (if xrange.max <= xrange.min { 1.0 } else { 0.0 });
        xmin = xrange.min - tmp;
        xmax = xrange.max + tmp;
    }
    if ymax == ymin {
        let yrange = &NUMextrema_u(&me.y);
        if yrange.undef() {
            return Ok(());
        }
        let tmp = 0.5 * (if yrange.max <= yrange.min { 1.0 } else { 0.0 });
        ymin = yrange.min - tmp;
        ymax = yrange.max + tmp;
    }
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    graphics.Graphics_setTextAlignment(H::Centre, V::Half);
    for i in 1..=me.numberOfPoints {
        let category = como::<SimpleString>(&*thee.items[u(i)]);
        graphics.Graphics_text(me.x[u(i)], me.y[u(i)], s(&category.string));
    }
    graphics.Graphics_unsetInner();
    if garnish {
        graphics.Graphics_drawInnerBox();
        graphics.Graphics_marksLeft(2, true, true, false);
        if ymin * ymax < 0.0 {
            graphics.Graphics_markLeft(0.0, true, true, true, None);
        }
        graphics.Graphics_marksBottom(2, true, true, false);
        if xmin * xmax < 0.0 {
            graphics.Graphics_markBottom(0.0, true, true, true, None);
        }
    }
    Ok(())
}
pub fn Polygon_drawMarks(me: &Polygon, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, size_mm: f64, mark: &str) -> R<()> {
    g.Graphics_setInner();
    if xmax <= xmin {
        xmax = NUMmax_u(&me.x);
        xmin = NUMmin_u(&me.x);
        if xmin == xmax {
            xmin -= 1.0;
            xmax += 1.0;
        }
    }
    if ymax <= ymin {
        ymax = NUMmax_u(&me.y);
        ymin = NUMmin_u(&me.y);
        if ymin == ymax {
            ymin -= 1.0;
            ymax += 1.0;
        }
    }
    if isundef(xmin) || isundef(xmax) || isundef(ymin) || isundef(ymax) {
        return Ok(());
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    for i in 1..=me.numberOfPoints {
        g.Graphics_mark(me.x[u(i)], me.y[u(i)], size_mm, mark);
    }
    g.Graphics_unsetInner();
    Ok(())
}
