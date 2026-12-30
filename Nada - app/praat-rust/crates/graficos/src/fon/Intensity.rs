// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Intensity.cpp. Copyright (C) 1992-2007,2011,2012,2015-2019,2022,2023 Paul Boersma
use crate::comun::*;

pub fn Intensity_drawInside(me: &mut Intensity, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut minimum: f64, mut maximum: f64) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    Matrix_getWindowSamplesX(me, tmin, tmax, &mut itmin, &mut itmax)?;
    if maximum <= minimum {
        Matrix_getWindowExtrema(me, itmin, itmax, 1, 1, &mut minimum, &mut maximum);
    }
    if maximum <= minimum {
        minimum -= 10.0;
        maximum += 10.0;
    }
    g.Graphics_setWindow(tmin, tmax, minimum, maximum)?;
    g.Graphics_function(me.z.row(1 as usize), (itmin) as usize, (itmax) as usize, Matrix_columnToX(me, itmin), Matrix_columnToX(me, itmax))?;
    Ok(())
}
pub fn Intensity_draw(me: &mut Intensity, g: &mut Graphics, tmin: f64, tmax: f64, minimum: f64, maximum: f64, garnish: bool) -> R<()> {
    g.Graphics_setInner();
    Intensity_drawInside(me, g, tmin, tmax, minimum, maximum)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, "Intensity (dB)");
    }
    Ok(())
}
