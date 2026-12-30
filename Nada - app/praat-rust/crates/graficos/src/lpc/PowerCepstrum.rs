// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/PowerCepstrum.cpp. Copyright (C) 2012-2026 David Weenink
use crate::comun::*;

pub fn PowerCepstrum_draw(me: &PowerCepstrum, g: &mut Graphics, qmin: f64, qmax: f64, dBminimum: f64, dBmaximum: f64, garnish: bool) -> R<()> {
    dibuja_cepstrum(me, g, qmin, qmax, dBminimum, dBmaximum, true, garnish, |v| 10.0 * log10(v + 1e-30))
}
pub fn PowerCepstrum_drawTrendLine(me: &PowerCepstrum, g: &mut Graphics, mut qmin: f64, mut qmax: f64, mut dBminimum: f64, mut dBmaximum: f64, mut qstartFit: f64, mut qendFit: f64, lineType: alg::kCepstrum_trendType, fitMethod: alg::kCepstrum_trendFit) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut qmin, &mut qmax);
    if !(Function_intersectRangeWithDomain(me, &mut qstartFit, &mut qendFit)) { return throw("The fit region should be within the domain."); }
    let qminLine = max(max(qmin, qstartFit), 0.1 * me.dx);
    let i1Line = Sampled_xToHighIndex(me, qminLine)?;
    let qmaxLine = min(qmax, qendFit);
    let i2Line = Sampled_xToLowIndex(me, qmaxLine)?;
    let numberOfQPoints = i2Line - i1Line;
    if numberOfQPoints < 1 {
        return Ok(());
    }
    let mut workspace = alg::PowerCepstrumWorkspace_create(me, qstartFit, qendFit, lineType, fitMethod)?;
    workspace.getSlopeAndIntercept()?;
    if dBminimum >= dBmaximum {
        let mut extrema_db: MelderExtremaWithInit = Default::default();
        // Praat recorre imin..imax sobre un vector que empieza en 1 y solo tiene imax - imin + 1 valores:
        // lo que cae fuera es memoria ajena, y aquí se deja sin contar.
        let mut imin = 0;
        let mut imax = 0;
        Sampled_getWindowSamples(me, qstartFit, qendFit, &mut imin, &mut imax);
        if imin < 2 && (alg::PowerCepstrum_getCPPcompatibility() != alg::kCepstrum_CPPcompatibility::PRAAT_6_0_48 || lineType == alg::kCepstrum_trendType::EXPONENTIAL_DECAY) { imin = 2; }
        for i in imin..=min(imax, imax - imin + 1) {
            extrema_db.update(alg::PowerCepstrum_getValueAtSample(me, imin + i - 1, 1, 1));
        }
        dBmaximum = extrema_db.max;
        dBminimum = extrema_db.min;
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(qmin, qmax, dBminimum, dBmaximum)?;
    let slope = workspace.slope;
    let intercept = workspace.intercept;
    let lineWidth = g.Graphics_inqLineWidth();
    g.Graphics_setLineWidth(2.0);
    if lineType == alg::kCepstrum_trendType::EXPONENTIAL_DECAY {
        let n = 500;
        let dq = (qmaxLine - qminLine) / (n + 1) as f64;
        let mut y = vec![0.0; (n) as usize];
        for i in 1..=n {
            let q = fma((i - 1) as f64, dq, qminLine);
            y[u(i)] = fma(slope, log(q), intercept);
        }
        g.Graphics_function(&y, (1) as usize, (n) as usize, qminLine, qmaxLine)?;
    } else {
        let y1 = fma(slope, qminLine, intercept);
        let y2 = fma(slope, qmaxLine, intercept);
        if y1 >= dBminimum && y2 >= dBminimum {
            g.Graphics_line(qminLine, y1, qmaxLine, y2);
        } else if y1 < dBminimum {
            let qstart = (dBminimum - intercept) / slope;
            g.Graphics_line(qstart, dBminimum, qmaxLine, y2);
        } else if y2 < dBminimum {
            let qend = (dBminimum - intercept) / slope;
            g.Graphics_line(qminLine, y1, qend, dBminimum);
        } else {}
    }
    g.Graphics_setLineWidth(lineWidth);
    g.Graphics_unsetInner();
    Ok(())
}
