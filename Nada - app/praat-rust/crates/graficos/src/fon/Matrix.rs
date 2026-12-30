// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Matrix.cpp. Copyright (C) 1992-2025 Paul Boersma
use crate::comun::*;

pub fn Matrix_xToNearestColumn(me: &Matrix, x: f64) -> R<i64> {
    Ok(Melder_iround(Matrix_xToColumn(me, x))?)
}
pub fn Matrix_getWindowSamplesX(me: &Matrix, xmin: f64, xmax: f64, ixmin: &mut i64, ixmax: &mut i64) -> R<i64> {
    *ixmin = 1 + Melder_iceiling((xmin - me.x1) / me.dx)?;
    *ixmax = 1 + Melder_ifloor((xmax - me.x1) / me.dx)?;
    if *ixmin < 1 {
        *ixmin = 1;
    }
    if *ixmax > me.nx {
        *ixmax = me.nx;
    }
    if *ixmin > *ixmax {
        return Ok(0);
    }
    Ok(*ixmax - *ixmin + 1)
}
pub fn Matrix_getWindowSamplesY(me: &Matrix, ymin: f64, ymax: f64, iymin: &mut i64, iymax: &mut i64) -> R<i64> {
    *iymin = 1 + Melder_iceiling((ymin - me.y1) / me.dy)?;
    *iymax = 1 + Melder_ifloor((ymax - me.y1) / me.dy)?;
    if *iymin < 1 {
        *iymin = 1;
    }
    if *iymax > me.ny {
        *iymax = me.ny;
    }
    if *iymin > *iymax {
        return Ok(0);
    }
    Ok(*iymax - *iymin + 1)
}
pub fn Matrix_getWindowExtrema(me: &Matrix, mut ixmin: i64, mut ixmax: i64, mut iymin: i64, mut iymax: i64, minimum: &mut f64, maximum: &mut f64) -> i64 {
    if ixmin == 0 {
        ixmin = 1;
    }
    if ixmax == 0 {
        ixmax = me.nx;
    }
    if iymin == 0 {
        iymin = 1;
    }
    if iymax == 0 {
        iymax = me.ny;
    }
    if ixmin > ixmax || iymin > iymax {
        return 0;
    }
    let mut extrema: MelderExtremaWithInit = Default::default();
    for iy in iymin..=iymax {
        for ix in ixmin..=ixmax {
            extrema.update(me.z[p(iy, ix)]);
        }
    }
    *minimum = extrema.min;
    *maximum = extrema.max;
    (ixmax - ixmin + 1) * (iymax - iymin + 1)
}
pub fn Matrix_paintContours(me: &Matrix, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, mut minimum: f64, mut maximum: f64) -> R<()> {
    let mut border: Vec<f64> = vec![Default::default(); (1 + 30) as usize];
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    SampledXY_unidirectionalAutowindowY(me, &mut ymin, &mut ymax);
    let mut ixmin = 0;
    let mut ixmax = 0;
    let mut iymin = 0;
    let mut iymax = 0;
    Matrix_getWindowSamplesX(me, xmin, xmax, &mut ixmin, &mut ixmax)?;
    Matrix_getWindowSamplesY(me, ymin, ymax, &mut iymin, &mut iymax)?;
    if maximum <= minimum {
        Matrix_getWindowExtrema(me, ixmin, ixmax, iymin, iymax, &mut minimum, &mut maximum);
    }
    if maximum <= minimum {
        minimum -= 1.0;
        maximum += 1.0;
    }
    for iborder in 1..=30 {
        border[u(iborder)] = minimum + iborder as f64 * (maximum - minimum) / (30 + 1) as f64;
    }
    if xmin >= xmax || ymin >= ymax {
        return Ok(());
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_grey(&filas(&part_MAT(&me.z, iymin, iymax, ixmin, ixmax)), Matrix_columnToX(me, ixmin), Matrix_columnToX(me, ixmax), Matrix_rowToY(me, iymin), Matrix_rowToY(me, iymax), 30, &border)?;
    g.Graphics_rectangle(xmin, xmax, ymin, ymax);
    g.Graphics_unsetInner();
    Ok(())
}
pub fn cellArrayOrImage(me: &Matrix, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, mut minimum: f64, mut maximum: f64, interpolate: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    SampledXY_unidirectionalAutowindowY(me, &mut ymin, &mut ymax);
    let mut ixmin = 0;
    let mut ixmax = 0;
    let mut iymin = 0;
    let mut iymax = 0;
    Matrix_getWindowSamplesX(me, fma(-0.49999, me.dx, xmin), fma(0.49999, me.dx, xmax), &mut ixmin, &mut ixmax)?;
    Matrix_getWindowSamplesY(me, fma(-0.49999, me.dy, ymin), fma(0.49999, me.dy, ymax), &mut iymin, &mut iymax)?;
    if maximum <= minimum {
        Matrix_getWindowExtrema(me, ixmin, ixmax, iymin, iymax, &mut minimum, &mut maximum);
    }
    if maximum <= minimum {
        minimum -= 1.0;
        maximum += 1.0;
    }
    if xmin >= xmax || ymin >= ymax {
        return Ok(());
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    if interpolate {
        g.Graphics_image(&filas(&part_MAT(&me.z, iymin, iymax, ixmin, ixmax)), Matrix_columnToX(me, ixmin as f64 - 0.5), Matrix_columnToX(me, ixmax as f64 + 0.5), Matrix_rowToY(me, iymin as f64 - 0.5), Matrix_rowToY(me, iymax as f64 + 0.5), minimum, maximum)?;
    } else {
        g.Graphics_cellArray(&filas(&part_MAT(&me.z, iymin, iymax, ixmin, ixmax)), Matrix_columnToX(me, ixmin as f64 - 0.5), Matrix_columnToX(me, ixmax as f64 + 0.5), Matrix_rowToY(me, iymin as f64 - 0.5), Matrix_rowToY(me, iymax as f64 + 0.5), minimum, maximum)?;
    }
    g.Graphics_rectangle(xmin, xmax, ymin, ymax);
    g.Graphics_unsetInner();
    Ok(())
}
