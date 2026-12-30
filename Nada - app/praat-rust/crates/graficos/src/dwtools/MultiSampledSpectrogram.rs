// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/MultiSampledSpectrogram.cpp. Copyright (C) 2021-2022 David Weenink
use crate::comun::*;

pub fn MultiSampledSpectrogram_paintInside(me: &MultiSampledSpectrogram, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut fmin: f64, mut fmax: f64, dBRange: f64) -> R<()> {
    let mut itmin = 0;
    let mut itmax = 0;
    let mut ifmin = 0;
    let mut ifmax = 0;
    if tmax <= tmin {
        tmin = me.tmin;
        tmax = me.tmax;
    }
    if fmax <= fmin {
        fmax = me.xmax;
        fmin = me.xmin;
    }
    if Sampled_getWindowSamples(me, fmin, fmax, &mut ifmin, &mut ifmax) == 0 {
        return Ok(());
    }
    let maximumNumberOfTimeFrames = Sampled_getWindowSamples(&me.frequencyBins.at[u(ifmax)], tmin, tmax, &mut itmin, &mut itmax);
    if maximumNumberOfTimeFrames == 0 {
        return Ok(());
    }
    g.Graphics_setWindow(tmin, tmax, fmin, fmax)?;
    let mut celdas = MAT::zero(0, 0);
    let mut powerExtrema: MelderExtremaWithInit = Default::default();
    for ifreq in ifmin..=ifmax {
        let frequencyBin = &me.frequencyBins.at[u(ifreq)];
        if Sampled_getWindowSamples(frequencyBin, tmin, tmax, &mut itmin, &mut itmax) == 0 {
            continue;
        }
        for iframe in itmin..=itmax {
            let powerdB = frequencyBin.v_getValueAtSample(iframe, 0, 2);
            powerExtrema.update(powerdB);
        }
    }
    if powerExtrema.max == 0.0 {
        return Ok(());
    }
    let maximum = powerExtrema.max;
    let minimum = max(maximum - dBRange, powerExtrema.min);
    let mut tmin_previousBin = undefined;
    let mut tmax_previousBin = undefined;
    for ifreq in ifmin..=ifmax {
        let frequencyBin = &me.frequencyBins.at[u(ifreq)];
        let dx = frequencyBin.dx;
        let numberOfFrames = Sampled_getWindowSamples(frequencyBin, fma(-0.4999, dx, tmin), fma(0.4999, dx, tmax), &mut itmin, &mut itmax);
        if numberOfFrames == 0 {
            continue;
        }
        celdas = MAT::zero(1, numberOfFrames as usize);
        let mut index = 0;
        for iframe in itmin..=itmax {
            celdas[p(1, { index += 1; index })] = frequencyBin.v_getValueAtSample(iframe, 0, 2);
        }
        let mut tmin_bin = fma(-0.5, dx, Sampled_indexToX(frequencyBin, itmin));
        let mut tmax_bin = fma(0.5, dx, Sampled_indexToX(frequencyBin, itmax));
        Melder_clipRight(&mut tmin_bin, tmin_previousBin);
        Melder_clipLeft(tmax_previousBin, &mut tmax_bin);
        tmin_previousBin = tmin_bin;
        tmax_previousBin = tmax_bin;
        let freq = Sampled_indexToX(me, ifreq);
        let ymin = fma(-0.5, me.dx, freq);
        let ymax = fma(0.5, me.dx, freq);
        g.Graphics_image(&filas(&celdas), tmin_bin, tmax_bin, ymin, ymax, minimum, maximum)?;
    }
    Ok(())
}
