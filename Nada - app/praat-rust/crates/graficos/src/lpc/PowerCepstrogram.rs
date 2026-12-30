// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/PowerCepstrogram.cpp. Copyright (C) 2013-2025 David Weenink
use crate::comun::*;

pub fn PowerCepstrogram_paint(me: &PowerCepstrogram, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut qmin: f64, mut qmax: f64, mut dBmaximum: f64, autoscaling: i64, dynamicRangedB: f64, dynamicCompression: f64, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    SampledXY_unidirectionalAutowindowY(me, &mut qmin, &mut qmax);
    let mut itmin = 0;
    let mut itmax = 0;
    let mut ifmin = 0;
    let mut ifmax = 0;
    if Matrix_getWindowSamplesX(me, fma(-0.49999, me.dx, tmin), fma(0.49999, me.dx, tmax), &mut itmin, &mut itmax)? == 0 || Matrix_getWindowSamplesY(me, fma(-0.49999, me.dy, qmin), fma(0.49999, me.dy, qmax), &mut ifmin, &mut ifmax)? == 0 {
        return Ok(());
    }
    let mut thee = copia(me);
    let mut extrema: MelderExtremaWithInit = Default::default();
    for irow in 1..=me.ny {
        for icol in 1..=me.nx {
            let val = TO10LOG(me.z[p(irow, icol)]);
            extrema.update(val);
            thee.z[p(irow, icol)] = val;
        }
    }
    let mut dBminimum = dBmaximum - dynamicRangedB;
    if autoscaling != 0 {
        dBminimum = extrema.min;
        dBmaximum = extrema.max;
    }
    for icol in 1..=me.nx {
        let lmax = NUMmax_u(&columna(&thee.z, icol as usize).vec());
        if isundef(lmax) {
            return Ok(());
        }
        let factor = dynamicCompression * (extrema.max - lmax);
        for irow in 1..=thee.ny { thee.z[p(irow, icol)] += factor; }
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(tmin, tmax, qmin, qmax)?;
    g.Graphics_image(&filas(&part_MAT(&thee.z, ifmin, ifmax, itmin, itmax)), Matrix_columnToX(&thee, itmin as f64 - 0.5), Matrix_columnToX(&thee, itmax as f64 + 0.5), Matrix_rowToY(&thee, ifmin as f64 - 0.5), Matrix_rowToY(&thee, ifmax as f64 + 0.5), dBminimum, dBmaximum)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, "Quefrency (s)");
    }
    Ok(())
}
