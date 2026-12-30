// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/DTW.cpp. Copyright (C) 1993-2023 David Weenink, 2017 Paul Boersma
use crate::comun::*;

pub fn DTW_paintDistances_raw(me: &DTW, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, mut minimum: f64, mut maximum: f64, garnish: bool, inset: bool) -> R<()> {
    let mut ixmin = 0;
    let mut ixmax = 0;
    let mut iymin = 0;
    let mut iymax = 0;
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    SampledXY_unidirectionalAutowindowY(me, &mut ymin, &mut ymax);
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
    if inset {
        g.Graphics_setInner();
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_cellArray(&filas(&part_MAT(&me.z, iymin, iymax, ixmin, ixmax)), Matrix_columnToX(me, ixmin as f64 - 0.5), Matrix_columnToX(me, ixmax as f64 + 0.5), Matrix_rowToY(me, iymin as f64 - 0.5), Matrix_rowToY(me, iymax as f64 + 0.5), minimum, maximum)?;
    g.Graphics_rectangle(xmin, xmax, ymin, ymax);
    if inset {
        g.Graphics_unsetInner();
    }
    if garnish {
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
pub fn DTW_paintDistances(me: &DTW, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, minimum: f64, maximum: f64, garnish: bool) -> R<()> {
    DTW_paintDistances_raw(me, g, xmin, xmax, ymin, ymax, minimum, maximum, garnish, true)?;
    Ok(())
}
pub fn DTW_drawPath_raw(me: &DTW, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, garnish: bool, inset: bool) -> R<()> {
    let thee = &me.pathQuery;
    if xmin >= xmax {
        xmin = me.xmin;
        xmax = me.xmax;
    }
    if ymin >= ymax {
        ymin = me.ymin;
        ymax = me.ymax;
    }
    if inset {
        g.Graphics_setInner();
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let mut x1 = RealTier_getXAtIndex(thee.yfromx.as_ref().unwrap(), 1);
    let mut y1 = alg::RealTier_getValueAtIndex(thee.yfromx.as_ref().unwrap(), 1);
    let mut clipper = LineSegmentClipper_create(xmin, xmax, ymin, ymax);
    for i in 2..=thee.yfromx.as_ref().unwrap().points.at.len() as i64 {
        let x2 = RealTier_getXAtIndex(thee.yfromx.as_ref().unwrap(), i);
        let y2 = alg::RealTier_getValueAtIndex(thee.yfromx.as_ref().unwrap(), i);
        let mut x1c = x1;
        let mut y1c = y1;
        let mut x2c = x2;
        let mut y2c = y2;
        if clipper.clip(&mut x1c, &mut y1c, &mut x2c, &mut y2c) {
            g.Graphics_line(x1c, y1c, x2c, y2c);
        }
        x1 = x2;
        y1 = y2;
    }
    if inset {
        g.Graphics_unsetInner();
    }
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
pub fn DTW_drawPath(me: &DTW, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, garnish: bool) -> R<()> {
    DTW_drawPath_raw(me, g, xmin, xmax, ymin, ymax, garnish, true)?;
    Ok(())
}
pub fn DTW_drawWarp_raw(me: &DTW, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, t: f64, garnish: bool, inset: bool, warpX: bool) -> R<()> {
    let tx = (if warpX { t } else { alg::DTW_getXTimeFromYTime(me, t) });
    let ty = (if warpX { alg::DTW_getYTimeFromXTime(me, t) } else { t });
    let lineType = g.Graphics_inqLineType();
    if xmin >= xmax {
        xmin = me.xmin;
        xmax = me.xmax;
    }
    if ymin >= ymax {
        ymin = me.ymin;
        ymax = me.ymax;
    }
    if inset {
        g.Graphics_setInner();
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setLineType((1) as i32);
    if ty <= ymax {
        g.Graphics_line(tx, ymin, tx, ty);
        g.Graphics_line(tx, ty, xmin, ty);
    } else {
        g.Graphics_line(tx, ymin, tx, ymax);
    }
    g.Graphics_setLineType((lineType) as i32);
    if inset {
        g.Graphics_unsetInner();
    }
    if garnish {
        g.Graphics_markBottom(tx, true, true, false, None);
        if ty <= ymax {
            g.Graphics_markLeft(ty, true, true, false, None);
        }
    }
    Ok(())
}
pub fn DTW_drawWarpX(me: &DTW, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, tx: f64, garnish: bool) -> R<()> {
    DTW_drawWarp_raw(me, g, xmin, xmax, ymin, ymax, tx, garnish, true, true)?;
    Ok(())
}
pub fn DTW_drawWarpY(me: &DTW, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, ty: f64, garnish: bool) -> R<()> {
    DTW_drawWarp_raw(me, g, xmin, xmax, ymin, ymax, ty, garnish, true, false)?;
    Ok(())
}
pub fn DTW_Sounds_checkDomains(me: &DTW, y: &Sound, x: &Sound, mut xmin: Option<&mut f64>, mut xmax: Option<&mut f64>, ymin: &mut f64, ymax: &mut f64) -> R<()> {
    if !((me.ymin == (*y).xmin && me.ymax == (*y).xmax && me.xmin == (*x).xmin && me.xmax == (*x).xmax) || (me.ymin == (*x).xmin && me.ymax == (*x).xmax && me.xmin == (*y).xmin && me.xmax == (*y).xmax)) { return throw("The domains of the DTW and the sound(s) should be equal."); }
    if *xmin.as_deref_mut().unwrap() >= *xmax.as_deref_mut().unwrap() {
        *xmin.as_deref_mut().unwrap() = me.xmin;
        *xmax.as_deref_mut().unwrap() = me.xmax;
    }
    if *ymin >= *ymax {
        *ymin = me.ymin;
        *ymax = me.ymax;
    }
    Ok(())
}
pub fn drawBox(g: &mut Graphics) {
    let mut x1WC = 0.0;
    let mut x2WC = 0.0;
    let mut y1WC = 0.0;
    let mut y2WC = 0.0;
    let lineWidth = g.Graphics_inqLineWidth();
    [x1WC, x2WC, y1WC, y2WC] = g.Graphics_inqWindow();
    g.Graphics_setLineWidth(2.0 * lineWidth);
    g.Graphics_rectangle(x1WC, x2WC, y1WC, y2WC);
    g.Graphics_setLineWidth(lineWidth);
}
pub fn _DTW_Sounds_getPartY(g: &mut Graphics, dtw_part_x: f64) -> f64 {
    let mut x1NDC = 0.0;
    let mut x2NDC = 0.0;
    let mut y1NDC = 0.0;
    let mut y2NDC = 0.0;
    [x1NDC, x2NDC, y1NDC, y2NDC] = g.Graphics_inqViewport();
    1.0 - (1.0 - dtw_part_x) * (x2NDC - x1NDC) / (y2NDC - y1NDC)
}
pub fn DTW_Sounds_draw(me: &DTW, y: &Sound, x: &Sound, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    DTW_Sounds_checkDomains(me, y, x, Some(&mut xmin), Some(&mut xmax), &mut ymin, &mut ymax)?;
    g.Graphics_setInner();
    let ovp = g.outer;
    let dtw_part_x = 0.85;
    let dtw_part_y = _DTW_Sounds_getPartY(g, dtw_part_x);
    let mut vp = g.Graphics_insetViewport(1.0 - dtw_part_x, 1.0, 1.0 - dtw_part_y, 1.0);
    DTW_paintDistances_raw(me, g, xmin, xmax, ymin, ymax, 0.0, 0.0, false, false)?;
    DTW_drawPath_raw(me, g, xmin, xmax, ymin, ymax, false, false)?;
    drawBox(g);
    g.Graphics_resetViewport(vp);
    vp = g.Graphics_insetViewport(0.0, 1.0 - dtw_part_x, 1.0 - dtw_part_y, 1.0);
    Sound_draw_btlr(y, g, ymin, ymax, -1.0, 1.0, kSoundDrawingDirection::BOTTOM_TO_TOP, false)?;
    if garnish {
        drawBox(g);
    }
    g.Graphics_resetViewport(vp);
    vp = g.Graphics_insetViewport(1.0 - dtw_part_x, 1.0, 0.0, 1.0 - dtw_part_y);
    Sound_draw_btlr(x, g, xmin, xmax, -1.0, 1.0, kSoundDrawingDirection::LEFT_TO_RIGHT, false)?;
    if garnish {
        drawBox(g);
    }
    g.Graphics_resetViewport(vp);
    let xmin3 = xmax - (xmax - xmin) / dtw_part_x;
    let ymin3 = ymax - (ymax - ymin) / dtw_part_y;
    g.Graphics_setWindow(xmin3, xmax, ymin3, ymax)?;
    g.outer = ovp;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_markLeft(ymin, true, true, false, None);
        g.Graphics_markLeft(ymax, true, true, false, None);
        g.Graphics_markBottom(xmin, true, true, false, None);
        g.Graphics_markBottom(xmax, true, true, false, None);
    }
    Ok(())
}
pub fn DTW_Sounds_drawWarpX(me: &DTW, yy: &Sound, xx: &Sound, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, tx: f64, garnish: bool) -> R<()> {
    let y = yy;
    let x = xx;
    let lineType = g.Graphics_inqLineType();
    DTW_Sounds_checkDomains(me, y, x, Some(&mut xmin), Some(&mut xmax), &mut ymin, &mut ymax)?;
    g.Graphics_setInner();
    let dtw_part_x = 0.85;
    let dtw_part_y = _DTW_Sounds_getPartY(g, dtw_part_x);
    xmin = xmax - (xmax - xmin) / dtw_part_x;
    ymin = ymax - (ymax - ymin) / dtw_part_y;
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let ty = alg::DTW_getYTimeFromXTime(me, tx);
    g.Graphics_setLineType((1) as i32);
    g.Graphics_line(tx, ymin, tx, ty);
    g.Graphics_line(tx, ty, xmin, ty);
    g.Graphics_setLineType((lineType) as i32);
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_markBottom(tx, true, true, false, None);
        g.Graphics_markLeft(ty, true, true, false, None);
    }
    Ok(())
}
pub fn DTW_drawDistancesAlongPath(me: &DTW, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut dmin: f64, mut dmax: f64, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let mut ixmax = 0;
    let mut ixmin = 0;
    if Matrix_getWindowSamplesX(me, xmin, xmax, &mut ixmin, &mut ixmax)? == 0 {
        return Ok(());
    }
    let mut ii = 1;
    while ii < me.pathLength && me.path[u(ii)].x < ixmin {
        ii += 1;
    }
    ixmin = ii;
    while ii <= me.pathLength && me.path[u(ii)].x < ixmax {
        ii += 1;
    }
    ixmax = ii;
    let numberOfSelected = ixmax - ixmin + 1;
    let mut d = vec![0.0; (numberOfSelected) as usize];
    for i in ixmin..=ixmax {
        d[u(i - ixmin + 1)] = me.z[p(me.path[u(i)].y, i)];
    }
    if dmin >= dmax {
        NUMextrema_u_out(&d, &mut dmin, &mut dmax);
        if isundef(dmin) || isundef(dmax) {
            return Ok(());
        }
    } else {
        VECclip_inplace(dmin, &mut d, dmax);
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, dmin, dmax)?;
    g.Graphics_function(&d, (1) as usize, (numberOfSelected) as usize, xmin, xmax)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textLeft(true, "distance");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
