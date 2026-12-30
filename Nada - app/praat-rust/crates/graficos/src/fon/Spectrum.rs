// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Spectrum.cpp. Copyright (C) 1992-2008,2011,2012,2014-2023 Paul Boersma
use crate::comun::*;

pub fn Spectrum_drawInside(me: &Spectrum, g: &mut Graphics, mut fmin: f64, mut fmax: f64, mut minimum: f64, mut maximum: f64) -> R<()> {
    let autoscaling = (minimum >= maximum);
    if fmax <= fmin {
        fmin = me.xmin;
        fmax = me.xmax;
    }
    let mut ifmin = 0;
    let mut ifmax = 0;
    let nf = Matrix_getWindowSamplesX(me, fmin, fmax, &mut ifmin, &mut ifmax)?;
    if nf == 0 {
        return Ok(());
    }
    let mut yWC = Corrido::new(nf, ifmin);
    if autoscaling {
        maximum = -1e308;
    }
    for ifreq in ifmin..=ifmax {
        let y = me.v_getValueAtSample(ifreq, 0, 2);
        if autoscaling && y > maximum {
            maximum = y;
        }
        yWC[u(ifreq)] = y;
    }
    if autoscaling {
        let defaultDynamicRange_dB = 60.0;
        minimum = maximum - defaultDynamicRange_dB;
        if minimum == maximum {
            g.Graphics_setWindow(0.0, 1.0, 0.0, 1.0)?;
            g.Graphics_setTextAlignment(H::Centre, V::Half);
            g.Graphics_text(0.5, 0.5, "(undefined spectrum values cannot be drawn)");
            return Ok(());
        }
    }
    for ifreq in ifmin..=ifmax {
        Melder_clip(minimum, &mut yWC[u(ifreq)], maximum);
    }
    g.Graphics_setWindow(fmin, fmax, minimum, maximum)?;
    g.Graphics_function(yWC.desde(ifmin), 1, nf as usize, Matrix_columnToX(me, ifmin), Matrix_columnToX(me, ifmax))?;
    Ok(())
}
pub fn Spectrum_draw(me: &Spectrum, g: &mut Graphics, fmin: f64, fmax: f64, minimum: f64, maximum: f64, garnish: bool) -> R<()> {
    g.Graphics_setInner();
    Spectrum_drawInside(me, g, fmin, fmax, minimum, maximum)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Frequency (Hz)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textLeft(true, "Sound pressure level (dB/Hz)");
        g.Graphics_marksLeftEvery(1.0, 20.0, true, true, false)?;
    }
    Ok(())
}
pub fn Spectrum_drawLogFreq(me: &Spectrum, g: &mut Graphics, mut fmin: f64, mut fmax: f64, mut minimum: f64, mut maximum: f64, garnish: bool) -> R<()> {
    let autoscaling = (minimum >= maximum);
    if fmax <= fmin {
        fmin = me.xmin;
        fmax = me.xmax;
    }
    let mut ifmin = 0;
    let mut ifmax = 0;
    let nf = Matrix_getWindowSamplesX(me, fmin, fmax, &mut ifmin, &mut ifmax)?;
    if nf == 0 {
        return Ok(());
    }
    if ifmin == 1 {
        ifmin = 2;
    }
    let mut xWC = Corrido::new(nf, ifmin);
    let mut yWC = Corrido::new(nf, ifmin);
    if autoscaling {
        maximum = -1e6;
    }
    for ifreq in ifmin..=ifmax {
        xWC[u(ifreq)] = log10(fma((ifreq - 1) as f64, me.dx, me.x1));
        yWC[u(ifreq)] = me.v_getValueAtSample(ifreq, 0, 2);
        if autoscaling && yWC[u(ifreq)] > maximum {
            maximum = yWC[u(ifreq)];
        }
    }
    if autoscaling {
        minimum = maximum - 60.0;
    }
    for ifreq in ifmin..=ifmax {
        Melder_clip(minimum, &mut yWC[u(ifreq)], maximum);
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(log10(fmin), log10(fmax), minimum, maximum)?;
    g.Graphics_polyline((ifmax - ifmin + 1) as usize, xWC.desde(ifmin), yWC.desde(ifmin))?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Frequency (Hz)");
        g.Graphics_marksBottomLogarithmic(3, true, true, false)?;
        g.Graphics_textLeft(true, "Sound pressure level (dB/Hz)");
        g.Graphics_marksLeftEvery(1.0, 20.0, true, true, false)?;
    }
    Ok(())
}
