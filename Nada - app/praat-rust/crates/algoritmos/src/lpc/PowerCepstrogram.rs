// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/PowerCepstrogram.cpp (David Weenink 2013-2026). Sin las órdenes de dibujo.
use super::CPP::CPP_create;
use super::PowerCepstrum::*;
use crate::comun::*;
use crate::fon::*;
use crate::tabla::*;
use praat_melder::ftoa;
use praat_numeros::*;
use praat_objetos::clases::{Matrix, PowerCepstrogram, PowerCepstrum, Table, CPP};

pub fn PowerCepstrogram_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, qmin: f64, qmax: f64, nq: integer, dq: f64, q1: f64) -> PowerCepstrogram {
    let mut me = PowerCepstrogram::default();
    Matrix_init(&mut me, tmin, tmax, nt, dt, t1, qmin, qmax, nq, dq, q1);
    me
}
fn columna(me: &Matrix, i: integer, a: &mut PowerCepstrum) { for r in 1..=me.ny as usize { a.z[(1, r)] = me.z[(r, i as usize)] } }
/// Reparte los cuadros en hilos y junta en columnas lo que devuelve cada uno.
fn columnas(me: &PowerCepstrogram, thee: &mut Matrix, (a, b, tipo, ajuste): Ajuste, prepara: impl Fn(&mut PowerCepstrumWorkspace) + Sync, haz: impl Fn(&mut PowerCepstrumWorkspace, integer) -> R<VEC> + Sync) -> R<()> {
    let mut c: Vec<VEC> = vec![vec![]; me.nx as usize];
    por_cuadros(&mut c, 10, || {
        let mut ws = PowerCepstrumWorkspace_create(&PowerCepstrum_create(me.ymax, me.ny), a, b, tipo, ajuste)?;
        prepara(&mut ws);
        Ok(ws)
    }, |ws, i, sale| {
        columna(me, i, &mut ws.powerCepstrum);
        ws.newData();
        ws.getSlopeAndIntercept()?;
        *sale = haz(ws, i)?;
        Ok(())
    })?;
    for (i, c) in c.iter().enumerate() { for (r, v) in c.iter().enumerate() { thee.z[(r + 1, i + 1)] = *v } }
    Ok(())
}
/// Región de la recta de tendencia, tipo de línea y método de ajuste.
pub type Ajuste = (f64, f64, kCepstrum_trendType, kCepstrum_trendFit);
pub fn PowerCepstrogram_subtractTrend(me: &PowerCepstrogram, ajuste: Ajuste) -> R<PowerCepstrogram> {
    let mut thee = PowerCepstrogram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1);
    columnas(me, &mut thee, ajuste, |ws| ws.slopeSelector.queda_en_la_pila = true, |ws, _| { ws.subtractTrend()?; Ok(ws.powerCepstrum.z.row(1).to_vec()) }).context(|| format!("{}: no trend subtracted.", messageName(me)))?;
    Ok(thee)
}
pub fn PowerCepstrogram_subtractTrend_inplace(me: &mut PowerCepstrogram, ajuste: Ajuste) -> R<()> { me.z = PowerCepstrogram_subtractTrend(me, ajuste)?.base.z; Ok(()) }
pub fn PowerCepstrogram_to_Table_hillenbrand(me: &PowerCepstrogram, pitchFloor: f64, pitchCeiling: f64) -> R<Table> {
    let mut thee = Table_createWithColumnNames(me.nx, &["time(s)", "quefrency(s)", "CPP(dB)", "f0(Hz)"]);
    let mut him = PowerCepstrum_create(me.ymax, me.ny);
    for i in 1..=me.nx {
        columna(me, i, &mut him);
        let (cpp, qpeak) = PowerCepstrum_getPeakProminence_hillenbrand(&him, pitchFloor, pitchCeiling).context(|| format!("{}: no Table with cepstral peak prominence values created.", messageName(me)))?;
        for (c, v) in [Sampled_indexToX(me, i), qpeak, cpp, 1.0 / qpeak].into_iter().enumerate() { Table_setNumericValue(&mut thee, i, c as integer + 1, v) }
    }
    Ok(thee)
}
/// Filas: tiempo, pendiente, ordenada, pico (dB), cuefrencia y prominencia. `deltaF0` no se usa en Praat.
pub fn PowerCepstrogram_to_Matrix_CPP(me: &PowerCepstrogram, pitchFloor: f64, pitchCeiling: f64, _deltaF0: f64, t: kVector_peakInterpolation, ajuste: Ajuste) -> R<Matrix> {
    let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 0.5, 6.5, 6, 1.0, 1.0);
    let (x1, dx) = (me.x1, me.dx);
    columnas(me, &mut thee, ajuste, |ws| ws.initPeakSearchPart(1.0 / pitchCeiling, 1.0 / pitchFloor, t), |ws, i| {
        ws.getPeakAndPosition();
        ws.getCPP()?;
        Ok(vec![fma((i - 1) as f64, dx, x1), ws.slope, ws.intercept, ws.peakdB, ws.peakQuefrency, ws.cpp])
    }).context(|| format!("{}: could mot create Matrix with CPP values. ", messageName(me)))?;
    Ok(thee)
}
pub fn PowerCepstrogram_to_CPP(me: &PowerCepstrogram, pitchFloor: f64, pitchCeiling: f64, t: kVector_peakInterpolation, ajuste: Ajuste) -> R<CPP> {
    let mat = PowerCepstrogram_to_Matrix_CPP(me, pitchFloor, pitchCeiling, 0.05, t, ajuste).context(|| format!("{}no CPP created.", messageName(me)))?;
    let mut thee = CPP_create(me.xmin, me.xmax, me.nx, me.dx, me.x1);
    thee.z.row_mut(1).copy_from_slice(mat.z.row(6));
    Ok(thee)
}
pub fn PowerCepstrogram_to_Table_peakProminence(me: &PowerCepstrogram, pitchFloor: f64, pitchCeiling: f64, deltaF0: f64, t: kVector_peakInterpolation, (a, b, tipo, ajuste): Ajuste) -> R<Table> {
    let mut thee = Table_createWithColumnNames(me.nx, &["time", "quefrency", "cpp", "f0", "rnr"]);
    let mut him = PowerCepstrum_create(me.ymax, me.ny);
    for i in 1..=me.nx {
        columna(me, i, &mut him);
        let (cpp, qpeak, rnr) = (|| {
            let (cpp, qpeak) = PowerCepstrum_getPeakProminence(&him, pitchFloor, pitchCeiling, t, a, b, tipo, ajuste)?;
            Ok((cpp, qpeak, PowerCepstrum_getRNR(&him, pitchFloor, pitchCeiling, deltaF0)?))
        })().context(|| format!("{}: no Table with peak prominences created.", messageName(me)))?;
        for (c, v) in [Sampled_indexToX(me, i), qpeak, cpp, 1.0 / qpeak, rnr].into_iter().enumerate() { Table_setNumericValue(&mut thee, i, c as integer + 1, v) }
    }
    Ok(thee)
}
/// Con `decimales` = (del tiempo, de la prominencia, de la cuefrencia). `PowerCepstrogram_listCPP` es la lista de esta tabla.
pub fn PowerCepstrogram_to_Table_CPP(me: &PowerCepstrogram, includeFrameNumber: bool, includeTime: bool, includePeakQuefrency: bool, decimales: (integer, integer, integer),
    pitchFloor: f64, pitchCeiling: f64, _deltaF0: f64, t: kVector_peakInterpolation, (a, b, tipo, ajuste): Ajuste) -> R<Table> {
    let mut nombres = vec![];
    if includeFrameNumber { nombres.push("frame") }
    if includeTime { nombres.push("time(s)") }
    if includePeakQuefrency { nombres.push("quefrency(s)") }
    nombres.push("CPP(dB)");
    let mut thee = Table_createWithColumnNames(me.nx, &nombres);
    let mut him = PowerCepstrum_create(me.ymax, me.ny);
    for i in 1..=me.nx {
        columna(me, i, &mut him);
        let (cpp, q) = PowerCepstrum_getPeakProminence(&him, pitchFloor, pitchCeiling, t, a, b, tipo, ajuste).context(|| format!("{}: no Table with cepstral peak prominence values created.", messageName(me)))?;
        let mut v = vec![];
        if includeFrameNumber { v.push(ftoa::double(i as f64)) }
        if includeTime { v.push(ftoa::fixed(Sampled_indexToX(me, i), decimales.0)) }
        if includePeakQuefrency { v.push(ftoa::fixed(q, decimales.2)) }
        v.push(ftoa::fixed(cpp, decimales.1));
        for (c, v) in v.iter().enumerate() { Table_setStringValue(&mut thee, i, c as integer + 1, v) }
    }
    Ok(thee)
}
pub fn PowerCepstrogram_to_Table_CPPvalues(me: &PowerCepstrogram, pitchFloor: f64, pitchCeiling: f64, deltaF0: f64, t: kVector_peakInterpolation, ajuste: Ajuste) -> R<Table> {
    let m = PowerCepstrogram_to_Matrix_CPP(me, pitchFloor, pitchCeiling, deltaF0, t, ajuste).context(|| "Could not create Table from PowerCepstrogram.".into())?;
    let segunda = if ajuste.2 == kCepstrum_trendType::EXPONENTIAL_DECAY { "dB/ln(s)" } else { "dB/s" };
    let mut thee = Table_createWithColumnNames(me.nx, &["time(s)", segunda, "intercept(dB)", "peak(dB)", "quefrency(s)", "cpp(dB)"]);
    for r in 1..=me.nx { for c in 1..=6 { Table_setNumericValue(&mut thee, r, c, m.z[(c as usize, r as usize)]) } }
    Ok(thee)
}
/// La que usa `PowerCepstrogram_smooth` con `Melder_debug == -5`.
fn PowerCepstrogram_smoothGaussian(me: &PowerCepstrogram, timeAveragingWindow: f64, quefrencyAveragingWindow: f64) -> R<PowerCepstrogram> {
    (|| {
        let mut thee = copia(me);
        let numberOfSigmasInWindow = 4.0;
        let numberOfFrames = timeAveragingWindow / me.dx;
        if numberOfFrames > 1.0 {
            let tabla = NUMFourierTable_create(Melder_iroundUpToPowerOfTwo(me.nx).max(2));
            for iq in 1..=me.ny as usize {
                let mut q = me.z.row(iq).to_vec();
                VECsmooth_gaussian_inplace(&mut q, numberOfFrames / numberOfSigmasInWindow, &tabla)?;
                for (x, y) in thee.z.row_mut(iq).iter_mut().zip(q) { *x = fabs(y) }
            }
        }
        let bins = quefrencyAveragingWindow / me.dy;
        if bins > 1.0 {
            let tabla = NUMFourierTable_create(Melder_iroundUpToPowerOfTwo(me.ny).max(2));
            for i in 1..=me.nx as usize {
                let mut q: Vec<f64> = (1..=me.ny as usize).map(|r| thee.z[(r, i)]).collect();
                VECsmooth_gaussian_inplace(&mut q, bins / numberOfSigmasInWindow, &tabla)?;
                for (r, y) in q.into_iter().enumerate() { thee.z[(r + 1, i)] = fabs(y) }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not smoothed.", messageName(me)))
}
pub fn PowerCepstrogram_smooth(me: &PowerCepstrogram, timeAveragingWindow: f64, quefrencyAveragingWindow: f64) -> R<PowerCepstrogram> {
    let viejo = PowerCepstrum_getCPPcompatibility() == kCepstrum_CPPcompatibility::PRAAT_6_0_48;
    if !viejo && praat_interprete::gsl_fdistinv::MELDER_DEBUG.get() == -5 { return PowerCepstrogram_smoothGaussian(me, timeAveragingWindow, quefrencyAveragingWindow) }
    (|| {
        let mut thee = copia(me);
        let numberOfFrames = ifloor(timeAveragingWindow / me.dx)?;
        if numberOfFrames > 1 {
            let h = 0.5 * timeAveragingWindow;
            for iq in 1..=me.ny as usize {
                let q = if viejo { VECsmoothByMovingAverage(me.z.row(iq), numberOfFrames)? } else {
                    let fila = me.z.row(iq);
                    (1..=me.nx).map(|i| { let xmid = Sampled_indexToX(me, i); Sampled_getMean(me, xmid - h, xmid + h, &|k| fila[k as usize - 1], true) }).collect::<R<VEC>>()?
                };
                thee.z.row_mut(iq).copy_from_slice(&q);
            }
        }
        let bins = ifloor(quefrencyAveragingWindow / me.dy)?;
        if bins > 1 {
            let mut smooth = PowerCepstrum_create(thee.ymax, thee.ny);
            for i in 1..=me.nx {
                columna(&thee, i, &mut smooth);
                if viejo { let q = VECsmoothByMovingAverage(smooth.z.row(1), bins)?; smooth.z.row_mut(1).copy_from_slice(&q) } else { PowerCepstrum_smooth_inplace(&mut smooth, quefrencyAveragingWindow, 1)? }
                for r in 1..=me.ny as usize { thee.z[(r, i as usize)] = smooth.z[(1, r)] }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not smoothed.", messageName(me)))
}
pub fn PowerCepstrogram_to_Matrix(me: &PowerCepstrogram) -> Matrix { copia(&me.base) }
pub fn Matrix_to_PowerCepstrogram(me: &Matrix) -> PowerCepstrogram { PowerCepstrogram { base: copia(me) } }
pub fn PowerCepstrogram_to_PowerCepstrum_slice(me: &PowerCepstrogram, time: f64) -> R<PowerCepstrum> {
    let i = Sampled_xToNearestIndex(me, time)?.clamp(1, me.nx);
    let mut thee = PowerCepstrum_create(me.ymax, me.ny);
    columna(me, i, &mut thee);
    Ok(thee)
}
pub fn PowerCepstrogram_getCPPS(me: &PowerCepstrogram, subtractTrendBeforeSmoothing: bool, timeAveragingWindow: f64, quefrencyAveragingWindow: f64, pitchFloor: f64, pitchCeiling: f64, deltaF0: f64, t: kVector_peakInterpolation, ajuste: Ajuste) -> R<f64> {
    (|| {
        let plano = if subtractTrendBeforeSmoothing { Some(PowerCepstrogram_subtractTrend(me, ajuste)?) } else { None };
        let smooth = PowerCepstrogram_smooth(plano.as_ref().unwrap_or(me), timeAveragingWindow, quefrencyAveragingWindow)?;
        let cpp = PowerCepstrogram_to_Matrix_CPP(&smooth, pitchFloor, pitchCeiling, deltaF0, t, ajuste)?;
        Matrix_getMean(&cpp, cpp.xmin, cpp.xmax, 5.5, 6.5)
    })().context(|| format!("{}: no CPPS value calculated.", messageName(me)))
}
pub fn PowerCepstrogram_getCPPS_hillenbrand(me: &PowerCepstrogram, subtractTrendBeforeSmoothing: bool, timeAveragingWindow: f64, quefrencyAveragingWindow: f64, pitchFloor: f64, pitchCeiling: f64) -> R<f64> {
    (|| {
        let him = if subtractTrendBeforeSmoothing { Some(PowerCepstrogram_subtractTrend(me, (0.001, 0.0, kCepstrum_trendType::LINEAR, kCepstrum_trendFit::LEAST_SQUARES))?) } else { None };
        let smooth = PowerCepstrogram_smooth(him.as_ref().unwrap_or(me), timeAveragingWindow, quefrencyAveragingWindow)?;
        Table_getMean(&PowerCepstrogram_to_Table_hillenbrand(&smooth, pitchFloor, pitchCeiling)?, 3)
    })().context(|| format!("{}: no CPPS value calculated.", messageName(me)))
}
