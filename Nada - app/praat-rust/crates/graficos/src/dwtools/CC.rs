// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/CC.cpp. Copyright (C) 1993-2020 David Weenink, 2024 Paul Boersma
use crate::comun::*;

pub fn CC_paint(me: &CC, g: &mut Graphics, xmin: f64, xmax: f64, cmin: i64, cmax: i64, minimum: f64, maximum: f64, garnish: bool) -> R<()> {
    let mut thee = alg::CC_to_Matrix(me);
    Matrix_paintCells(&thee, g, xmin, xmax, cmin as f64, cmax as f64, minimum, maximum)?;
    if garnish {
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, "Coefficients");
    }
    Ok(())
}
pub fn CC_drawC0(me: &CC, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, _nada: bool) -> R<()> {
    if xmin >= xmax {
        xmin = me.xmin;
        xmax = me.xmax;
    }
    let mut bframe = 0;
    let mut eframe = 0;
    let numberOfSelected = Sampled_getWindowSamples(me, xmin, xmax, &mut bframe, &mut eframe);
    if numberOfSelected <= 0 {
        return Ok(());
    }
    let mut c = vec![0.0; (numberOfSelected) as usize];
    for i in 1..=numberOfSelected {
        let cf = &me.frame[u(bframe + i - 1)];
        c[u(i)] = cf.c0;
    }
    if ymin >= ymax {
        NUMextrema_u_out(&c, &mut ymin, &mut ymax);
        if isundef(ymin) || isundef(ymax) {
            return Ok(());
        }
        if ymax <= ymin {
            ymin -= 1.0;
            ymax += 1.0;
        }
    } else {
        VECclip_inplace(ymin, &mut c, ymax);
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_function(&c, (1) as usize, (numberOfSelected) as usize, xmin, xmax)?;
    g.Graphics_unsetInner();
    Ok(())
}
