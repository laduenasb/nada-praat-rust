// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/ParamCurve.cpp. Copyright (C) 1992-2012,2014-2018,2020,2022,2023 Paul Boersma
use crate::comun::*;

pub fn ParamCurve_draw(me: &ParamCurve, g: &mut Graphics, mut t1: f64, mut t2: f64, mut dt: f64, mut x1: f64, mut x2: f64, mut y1: f64, mut y2: f64, garnish: bool) -> R<()> {
    if t2 <= t1 {
        let tx1 = me.x.as_ref().unwrap().x1;
        let ty1 = me.y.as_ref().unwrap().x1;
        let tx2 = fma((me.x.as_ref().unwrap().nx - 1) as f64, me.x.as_ref().unwrap().dx, me.x.as_ref().unwrap().x1);
        let ty2 = fma((me.y.as_ref().unwrap().nx - 1) as f64, me.y.as_ref().unwrap().dx, me.y.as_ref().unwrap().x1);
        t1 = if tx1 > ty1 { tx1 } else { ty1 };
        t2 = if tx2 < ty2 { tx2 } else { ty2 };
    }
    if x2 <= x1 {
        Matrix_getWindowExtrema(me.x.as_ref().unwrap(), 0, 0, 1, 1, &mut x1, &mut x2);
    }
    if x1 == x2 {
        x1 -= 1.0;
        x2 += 1.0;
    }
    if y2 <= y1 {
        Matrix_getWindowExtrema(me.y.as_ref().unwrap(), 0, 0, 1, 1, &mut y1, &mut y2);
    }
    if y1 == y2 {
        y1 -= 1.0;
        y2 += 1.0;
    }
    if dt <= 0.0 {
        dt = if me.x.as_ref().unwrap().dx < me.y.as_ref().unwrap().dx { me.x.as_ref().unwrap().dx } else { me.y.as_ref().unwrap().dx };
    }
    let numberOfPoints = Melder_iceiling((t2 - t1) / dt)? + 1;
    if numberOfPoints > 0 {
        let mut x = vec![0.0; (numberOfPoints) as usize];
        let mut y = vec![0.0; (numberOfPoints) as usize];
        for i in 1..=numberOfPoints {
            let t = if i == numberOfPoints { t2 } else { fma((i - 1) as f64, dt, t1) };
            let mut index = Sampled_xToIndex(me.x.as_ref().unwrap(), t);
            x[u(i)] = NUM_interpolate_sinc(me.x.as_ref().unwrap().z.row(1 as usize), index, 50);
            index = Sampled_xToIndex(me.y.as_ref().unwrap(), t);
            y[u(i)] = NUM_interpolate_sinc(me.y.as_ref().unwrap().z.row(1 as usize), index, 50);
        }
        g.Graphics_setWindow(x1, x2, y1, y2)?;
        g.Graphics_setInner();
        g.Graphics_polyline((numberOfPoints) as usize, &x, &y)?;
        g.Graphics_unsetInner();
    }
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
