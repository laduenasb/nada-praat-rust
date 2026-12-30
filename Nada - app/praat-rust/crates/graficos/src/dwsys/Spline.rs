// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Spline.cpp. Copyright (C) 1993-2020 David Weenink
use crate::comun::*;

pub fn Spline_drawKnots(me: &dyn SerieDibujable, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    let order = Spline_getOrder(me);
    let Spline { knots, numberOfKnots: numKnots, .. } = como_spline(me);
    let numKnots = *numKnots;
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    if xmax < me.xmin || xmin > me.xmax {
        return Ok(());
    }
    if ymax <= ymin {
        (_, ymin, _, ymax) = me.extremos(xmin, xmax)?;
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    if knots[u(1)] >= xmin && knots[u(1)] <= xmax {
        g.Graphics_markTop(knots[u(1)], false, true, true, Some(&if !garnish { String::new() } else if order == 1 { "t__1_".into() } else if order == 2 { "{t__1_, t__2_}".into() } else { format!("{{t__1_..t__{order}_}}") }));
    }
    for i in 2..=numKnots - 1 {
        if knots[u(i)] >= xmin && knots[u(i)] <= xmax {
            g.Graphics_markTop(knots[u(i)], false, true, true, Some(&if !garnish { String::new() } else { format!("t__{}_", i + order - 1) }));
        }
    }
    if knots[u(numKnots)] >= xmin && knots[u(numKnots)] <= xmax {
        let numberOfKnots = if !garnish { 0 } else { numKnots + 2 * (order - 1) };
        g.Graphics_markTop(knots[u(numKnots)], false, true, true, Some(&if !garnish { String::new() } else if order == 1 { format!("t__{}_", numberOfKnots) } else if order == 2 { format!("{{t__{}_, t__{}_}}", numberOfKnots - 1, numberOfKnots) } else { format!("{{t__{}_..t__{}_}}", numberOfKnots - order + 1, numberOfKnots) }));
    }
    Ok(())
}
pub fn como_spline(me: &dyn SerieDibujable) -> &Spline { let a = me.as_any(); if let Some(x) = a.downcast_ref::<MSpline>() { x } else { a.downcast_ref::<ISpline>().expect("no es un Spline") } }
pub fn Spline_getOrder(me: &dyn SerieDibujable) -> i64 { if let Some(x) = me.as_any().downcast_ref::<MSpline>() { alg::MSpline_getOrder(x) } else { alg::ISpline_getOrder(me.as_any().downcast_ref::<ISpline>().expect("no es un Spline")) } }
