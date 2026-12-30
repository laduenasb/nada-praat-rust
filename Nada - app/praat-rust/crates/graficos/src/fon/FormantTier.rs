// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/FormantTier.cpp. Copyright (C) 1992-2007,2011,2012,2014-2020 Paul Boersma
use crate::comun::*;

pub fn FormantTier_speckle(me: &FormantTier, g: &mut Graphics, mut tmin: f64, mut tmax: f64, fmax: f64, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    g.Graphics_setWindow(tmin, tmax, 0.0, fmax)?;
    g.Graphics_setInner();
    let imin = AnyTier_timeToHighIndex(me, tmin);
    let imax = AnyTier_timeToLowIndex(me, tmax);
    if imin > 0 {
        for i in imin..=imax {
            let point = &me.points.at[u(i)];
            let t = point.number;
            for j in 1..=point.numberOfFormants {
                let f = point.formant[u(j)];
                if f <= fmax {
                    g.Graphics_speckle(t, f);
                }
            }
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, "Frequency (Hz)");
    }
    Ok(())
}
