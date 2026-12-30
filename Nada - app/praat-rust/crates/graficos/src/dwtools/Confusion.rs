// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Confusion.cpp. Copyright (C) 1993-2020 David Weenink
use crate::comun::*;

pub fn Polygon_createPointer() -> R<Polygon> {
    (|| -> R<Polygon> {
        let numberOfPoints = 6;
        let x = [0.0, 0.9, 1.0, 0.9, 0.0, 0.0];
        let y = [0.0, 0.0, 0.5, 1.0, 1.0, 0.0];
        let mut me = alg::Polygon_create(numberOfPoints);
        for i in 1..=numberOfPoints {
            me.x[u(i)] = x[u(i)];
            me.y[u(i)] = y[u(i)];
        }
        Ok(me)
    })().context(|| "Polygon not created.".into())
}
pub fn Polygon_drawInside(me: &mut Polygon, g: &mut Graphics) -> R<()> {
    g.Graphics_polyline((me.numberOfPoints) as usize, &me.x, &me.y)?;
    Ok(())
}
pub fn Confusion_Matrix_draw(me: &Confusion, thee: &Matrix, g: &mut Graphics, index: i64, lowerPercentage: f64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    let mut ib = 1;
    let mut ie = me.numberOfRows;
    if index > 0 && index <= me.numberOfColumns {
        ie = index;
        ib = ie;
    }
    if !(thee.ny == me.numberOfRows) { return throw("The number of stimuli should equal the number of rows in the matrix."); }
    if xmax <= xmin {
        Matrix_getWindowExtrema(thee, 1, 1, 1, thee.ny, &mut xmin, &mut xmax);
    }
    if xmax <= xmin {
        return Ok(());
    }
    if ymax <= ymin {
        Matrix_getWindowExtrema(thee, 2, 2, 1, thee.ny, &mut ymin, &mut ymax);
    }
    if ymax <= ymin {
        return Ok(());
    }
    let rmax = fabs(xmax - xmin) / 10.0;
    let rmin = rmax / 10.0;
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin - rmax, xmax + rmax, ymin - rmax, ymax + rmax)?;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    for i in 1..=me.numberOfRows {
        g.Graphics_text(thee.z[p(i, 1)], thee.z[p(i, 2)], s(&me.rowLabels[u(i)]));
    }
    for i in ib..=ie {
        let xSum = NUMsum(me.data.row(i as usize));
        if xSum <= 0.0 {
            continue;
        }
        let x1 = thee.z[p(i, 1)];
        let y1 = thee.z[p(i, 2)];
        let r = rmax * me.data[p(i, i)] / xSum;
        g.Graphics_circle(x1, y1, (if r > rmin { r } else { rmin }));
        for j in 1..=me.numberOfColumns {
            let x2 = thee.z[p(j, 1)];
            let y2 = thee.z[p(j, 2)];
            let perc = 100.0 * me.data[p(i, j)] / xSum;
            let dx = x2 - x1;
            let dy = y2 - y1;
            let alpha = atan2(dy, dx);
            if perc == 0.0 || perc < lowerPercentage || j == i {
                continue;
            }
            xmin = x1;
            xmax = x2;
            if x2 < x1 {
                xmin = x2;
                xmax = x1;
            }
            ymin = y1;
            xmax = y2;
            if y2 < y1 {
                ymin = y2;
                ymax = y1;
            }
            let mut p = Polygon_createPointer()?;
            let mut xs = fma(-2.2, r, hypot(dx, dy));
            if xs < 0.0 {
                xs = 0.0;
            }
            let ys = perc * rmax / 100.0;
            alg::Polygon_scale(&mut p, xs, ys);
            alg::Polygon_translate(&mut p, x1, y1 - ys / 2.0);
            alg::Polygon_rotate(&mut p, alpha, x1, y1);
            alg::Polygon_translate(&mut p, 1.1 * r * cos(alpha), 1.1 * r * sin(alpha));
            Polygon_drawInside(&mut p, g)?;
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        if ymin * ymax < 0.0 {
            g.Graphics_markLeft(0.0, true, true, true, None);
        }
        g.Graphics_marksLeft(2, true, true, false);
        if xmin * xmax < 0.0 {
            g.Graphics_markBottom(0.0, true, true, true, None);
        }
    }
    Ok(())
}
pub fn Confusion_drawAsNumbers(me: &Confusion, g: &mut Graphics, marginals: bool, iformat: i64, precision: i64) -> R<()> {
    let mut thee: &TableOfReal = me;
    let mut athee: TableOfReal = Default::default();
    if marginals {
        athee = alg::Confusion_to_TableOfReal_marginals(me)?;
        thee = &athee;
    }
    TableOfReal_drawAsNumbers(thee, g, 1, thee.numberOfRows, iformat, precision)?;
    Ok(())
}
