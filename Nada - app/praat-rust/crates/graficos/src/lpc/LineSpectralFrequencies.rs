// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LineSpectralFrequencies.cpp. Copyright (C) 2016-2023 David Weenink
use crate::comun::*;

pub fn LineSpectralFrequencies_drawFrequencies(me: &LineSpectralFrequencies, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut fmin: f64, mut fmax: f64, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    if !(Sampled_getWindowSamples(me, tmin, tmax, &mut itmin, &mut itmax) != 0) {
        return Ok(());
    }
    if fmax <= fmin {
        let numberOfSelected = itmax - itmin + 1;
        let mut f1 = vec![0.0; (numberOfSelected) as usize];
        let mut f2 = vec![0.0; (numberOfSelected) as usize];
        for iframe in itmin..=itmax {
            f1[u(iframe - itmin + 1)] = me.d_frames[u(iframe)].frequencies[u(1)];
            f2[u(iframe - itmin + 1)] = me.d_frames[u(iframe)].frequencies[u(me.d_frames[u(iframe)].numberOfFrequencies)];
        }
        let mut f1max = 0.0;
        let mut f2min = 0.0;
        NUMextrema_u_out(&f1, &mut fmin, &mut f1max);
        NUMextrema_u_out(&f2, &mut f2min, &mut fmax);
    }
    if isundef(fmin) || isundef(fmax) {
        return Ok(());
    }
    if fmax == fmin {
        fmin = 0.0;
        fmax += 0.5;
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(tmin, tmax, fmin, fmax)?;
    for iframe in itmin..=itmax {
        let lsf = &me.d_frames[u(iframe)];
        let x = Sampled_indexToX(me, iframe);
        for ifreq in 1..=lsf.numberOfFrequencies {
            let y = lsf.frequencies[u(ifreq)];
            if y >= fmin && y <= fmax {
                g.Graphics_speckle(x, y);
            }
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (seconds)");
        g.Graphics_textLeft(true, "Frequency (Hz)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
