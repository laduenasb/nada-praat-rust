// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Cochleagram.cpp. Copyright (C) 1992-2005,2007,2008,2011,2012,2015-2020 Paul Boersma
use crate::comun::*;

pub fn Cochleagram_paint(me: &Cochleagram, g: &mut Graphics, mut tmin: f64, mut tmax: f64, garnish: bool) -> R<()> {
    let border = vec![0.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0, 65.0, 70.0, 75.0, 80.0];
    let _ = (|| -> R<()> {
        let mut copy = copia(me);
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let mut itmin = 0;
        let mut itmax = 0;
        Matrix_getWindowSamplesX(me, tmin, tmax, &mut itmin, &mut itmax)?;
        for iy in 2..me.ny {
            for ix in itmin..=itmax {
                if me.z[p(iy, ix)] > me.z[p(iy - 1, ix)] && me.z[p(iy, ix)] > me.z[p(iy + 1, ix)] {
                    copy.z[p(iy - 1, ix)] += 10.0;
                    copy.z[p(iy, ix)] += 10.0;
                    copy.z[p(iy + 1, ix)] += 10.0;
                }
            }
        }
        g.Graphics_setInner();
        g.Graphics_setWindow(tmin, tmax, 0.0, me.ny as f64 * me.dy)?;
        g.Graphics_grey(&filas(&part_MAT(&copy.z, 1, me.ny, itmin, itmax)), Matrix_columnToX(me, itmin), Matrix_columnToX(me, itmax), 0.5 * me.dy, (me.ny as f64 - 0.5) * me.dy, 12, &border[1..])?;
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_textBottom(true, "Time (s)");
            g.Graphics_marksBottom(2, true, true, false);
            g.Graphics_textLeft(true, "Place (Bark)");
            g.Graphics_marksLeftEvery(1.0, 5.0, true, true, false)?;
        }
        Ok(())
    })();
    Ok(())
}
