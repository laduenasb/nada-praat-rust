// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LPC.cpp. Copyright (C) 1994-2020, 2026 David Weenink
use crate::comun::*;

pub fn LPC_drawGain(me: &LPC, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut gmin: f64, mut gmax: f64, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    if !(Sampled_getWindowSamples(me, tmin, tmax, &mut itmin, &mut itmax) != 0) {
        return Ok(());
    }
    let numberOfSelected = itmax - itmin + 1;
    let mut gain = vec![0.0; (numberOfSelected) as usize];
    for iframe in itmin..=itmax {
        gain[u(iframe - itmin + 1)] = me.d_frames[u(iframe)].gain;
    }
    if gmax <= gmin {
        NUMextrema_u_out(&gain, &mut gmin, &mut gmax);
    }
    if isundef(gmin) || isundef(gmax) {
        return Ok(());
    }
    if gmax == gmin {
        gmin = 0.0;
        gmax += 0.5;
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(tmin, tmax, gmin, gmax)?;
    for iframe in itmin..=itmax {
        let x = Sampled_indexToX(me, iframe);
        g.Graphics_speckle(x, gain[u(iframe - itmin + 1)]);
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (seconds)");
        g.Graphics_textLeft(true, "Gain");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
pub fn LPC_drawPoles(me: &LPC, g: &mut Graphics, time: f64, garnish: bool) -> R<()> {
    let mut p = alg::LPC_to_Polynomial_slice(me, time)?;
    let mut r = alg::Polynomial_to_Roots(&p)?;
    Roots_draw(&r, g, -1.0, 1.0, -1.0, 1.0, "+", 12.0, garnish)?;
    Ok(())
}
