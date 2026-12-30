// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Minimizers.cpp. Copyright (C) 2001-2020 David Weenink
use crate::comun::*;

pub fn Minimizer_drawHistory(me: &alg::Minimizer, g: &mut Graphics, mut iFrom: i64, mut iTo: i64, mut hmin: f64, mut hmax: f64, garnish: bool) -> R<()> {
    if me.history.is_empty() {
        return Ok(());
    }
    if iTo <= iFrom {
        iFrom = 1;
        iTo = me.iteration;
    }
    let mut itmin = iFrom;
    let mut itmax = iTo;
    Melder_clipLeft(1, &mut itmin);
    Melder_clipRight(&mut itmax, me.iteration);
    if hmax <= hmin {
        NUMextrema_u_out(part(&me.history, itmin, itmax), &mut hmin, &mut hmax);
    }
    if isundef(hmin) || isundef(hmax) {
        return Ok(());
    }
    if hmax <= hmin {
        hmin = fma(-0.5, fabs(hmin), hmin);
        hmax = fma(0.5, fabs(hmax), hmax);
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(iFrom as f64, iTo as f64, hmin, hmax)?;
    g.Graphics_function(&me.history, (itmin) as usize, (itmax) as usize, itmin as f64, itmax as f64)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Number of iterations");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
