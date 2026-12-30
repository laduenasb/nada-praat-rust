// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/ConstantQSpectrograms.cpp. Copyright (C) 2021-2022 David Weenink
use crate::comun::*;
use alg::EscalaDeFrecuencias;
/// Las clases de MultiSampledSpectrogram con sus escalas.
pub trait MultiDibujable { fn v_myFrequencyUnitToHertz(&self, f: f64) -> f64; }
impl MultiDibujable for ConstantQLog2FSpectrogram { fn v_myFrequencyUnitToHertz(&self, f: f64) -> f64 { EscalaDeFrecuencias::v_myFrequencyUnitToHertz(self, f) } }
impl MultiDibujable for GaborSpectrogram { fn v_myFrequencyUnitToHertz(&self, f: f64) -> f64 { EscalaDeFrecuencias::v_myFrequencyUnitToHertz(self, f) } }

pub fn MultiSampledSpectrogram_setFrequencyTicks(me: &dyn MultiDibujable, g: &mut Graphics, fmin: f64, fmax: f64, df: f64) {
    let mut f = fmin;
    while f <= fmax {
        let f_hz = me.v_myFrequencyUnitToHertz(f);
        let f_string = &ftoa::fixed(f_hz, 1);
        g.Graphics_markLeft(f, false, true, false, Some(f_string));
        f += df;
    }
}
pub fn ConstantQLog2FSpectrogram_paint(me: &ConstantQLog2FSpectrogram, g: &mut Graphics, mut tmin: f64, mut tmax: f64, fmin_hz: f64, fmax_hz: f64, dBRange: f64, garnish: bool) -> R<()> {
    g.Graphics_setInner();
    let mut fmin = 0.0;
    let mut fmax = 0.0;
    if fmin_hz == 0.0 && fmax_hz == 0.0 {
        fmin = me.xmin;
        fmax = me.xmax;
    } else {
        fmin = (if fmin_hz > 0.0 { me.v_hertzToMyFrequencyUnit(fmin_hz) } else { me.xmin });
        fmax = (if fmax_hz > 0.0 { me.v_hertzToMyFrequencyUnit(fmax_hz) } else { me.xmin });
    }
    if !Function_intersectRangeWithDomain(me, &mut fmin, &mut fmax) {
        return Ok(());
    }
    MultiSampledSpectrogram_paintInside(me, g, tmin, tmax, fmin, fmax, dBRange)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
        [tmin, tmax, fmin, fmax] = g.Graphics_inqWindow();
        MultiSampledSpectrogram_setFrequencyTicks(me, g, fmin, fmax, 1.0);
        g.Graphics_textLeft(true, "Frequency (log__2_Hz)");
    }
    Ok(())
}
pub fn GaborSpectrogram_paint(me: &GaborSpectrogram, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut fmin: f64, mut fmax: f64, dBRange: f64, garnish: bool) -> R<()> {
    Function_bidirectionalAutowindow(me, &mut fmin, &mut fmax);
    if !Function_intersectRangeWithDomain(me, &mut fmin, &mut fmax) {
        return Ok(());
    }
    g.Graphics_setInner();
    MultiSampledSpectrogram_paintInside(me, g, tmin, tmax, fmin, fmax, dBRange)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
        [tmin, tmax, fmin, fmax] = g.Graphics_inqWindow();
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, "Frequency (Hz)");
    }
    Ok(())
}
