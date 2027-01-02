// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/PowerCepstrum.cpp (David Weenink 2012-2026) y Cepstrum_enums.h. Sin las órdenes de dibujo.
use super::Cepstrum::Cepstrum_create;
use crate::comun::*;
use crate::dwsys::SlopeSelector::*;
use crate::fon::*;
use crate::opciones;
use crate::tabla::*;
use praat_numeros::*;
use praat_objetos::clases::{Cepstrum, Matrix, PowerCepstrum, Table};
use std::sync::atomic::{AtomicI32, Ordering};

opciones!(kCepstrum_peakInterpolation, PARABOLIC, 0 NONE "none", 1 PARABOLIC "parabolic", 2 CUBIC "cubic");
opciones!(kCepstrum_trendType, LINEAR, 1 LINEAR "Straight", 2 EXPONENTIAL_DECAY "Exponential decay");
opciones!(kCepstrum_trendFit, ROBUST_THEIL_COMPLETE, 1 ROBUST_THEIL_INCOMPLETE "Robust", 2 LEAST_SQUARES "Least squares", 3 ROBUST_THEIL_COMPLETE "Robust slow", 4 ROBUST_SIEGEL "Robust (Siegel)");
opciones!(kCepstrum_CPPcompatibility, CURRENT, 1 CURRENT "current", 2 PRAAT_6_0_48 "6.0.48");
static theCPPcompatibility: AtomicI32 = AtomicI32::new(1);
pub fn PowerCepstrum_CPPcompatibilitySettings(c: kCepstrum_CPPcompatibility) { theCPPcompatibility.store(c.0, Ordering::Relaxed) }
pub fn PowerCepstrum_getCPPcompatibility() -> kCepstrum_CPPcompatibility { kCepstrum_CPPcompatibility(theCPPcompatibility.load(Ordering::Relaxed)) }
fn es6048() -> bool { PowerCepstrum_getCPPcompatibility() == kCepstrum_CPPcompatibility::PRAAT_6_0_48 }

pub fn PowerCepstrum_create(qmax: f64, nq: integer) -> PowerCepstrum { PowerCepstrum { base: Cepstrum_create(qmax, nq) } }
/// `structPowerCepstrum :: v_getValueAtSample`.
pub fn PowerCepstrum_getValueAtSample(me: &Matrix, isamp: integer, row: integer, units: i32) -> f64 {
    if row != 1 { return undefined }
    let z = me.z[(1, isamp as usize)];
    if units == 0 { z } else { 10.0 * log10(z + 1e-30) }
}
fn relativa(x: f64, y: f64) -> f64 { if x == 0.0 || y == 0.0 { x - y } else { (x - y) / fabs(x) } }
fn greaterThanOrEqual(x: f64, y: f64) -> bool { relativa(x, y) > -1e-12 }
fn greaterThan(x: f64, y: f64) -> bool { relativa(x, y) > 1e-12 }
/// (máximo, x), buscando desde el principio o, con `startHigh`, desde el final.
fn Vector_getMaximumAndX_twoSideApproach(me: &Matrix, mut xmin: f64, mut xmax: f64, tipo: kVector_peakInterpolation, startHigh: bool) -> (f64, f64) {
    let fila = me.z.row(1);
    let y = S1(fila);
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let (n, mut imin, mut imax) = Sampled_getWindowSamples(me, xmin, xmax);
    if n == 0 {
        let t = if tipo > kVector_peakInterpolation::NONE { kVector_valueInterpolation::LINEAR } else { kVector_valueInterpolation::NEAREST };
        let (yleft, yright) = (valorEnX(me, xmin, t), valorEnX(me, xmax, t));
        return (max(yleft, yright), if yleft == yright { (xmin + xmax) / 2.0 } else if yleft > yright { xmin } else { xmax });
    }
    let (mut maximum, mut x) = (y[imin], imin as f64);
    if y[imax] > maximum { maximum = y[imax]; x = imax as f64; }
    if imin == 1 { imin += 1 }
    if imax == me.nx { imax -= 1 }
    let mut mira = |i: integer, antes: integer, despues: integer| if greaterThan(y[i], y[antes]) && greaterThanOrEqual(y[i], y[despues]) {
        let (local, i_real) = NUMimproveMaximum(fila, i, kVector_peakInterpolation_to_interpolationDepth(tipo));
        if local > maximum { maximum = local; x = i_real; }
    };
    if startHigh { for i in (imin..=imax).rev() { mira(i, i + 1, i - 1) } } else { for i in imin..=imax { mira(i, i - 1, i + 1) } }
    (maximum, clip(xmin, fma(x - 1.0, me.dx, me.x1), xmax))
}
fn como_vector(me: &Matrix) -> praat_objetos::clases::Vector { let mut v = praat_objetos::clases::Vector::default(); v.base = me.clone(); v }
fn valorEnX(me: &Matrix, x: f64, t: kVector_valueInterpolation) -> f64 { Vector_getValueAtX(&como_vector(me), x, 1, t) }

pub struct PowerCepstrumWorkspace {
    /// Copia del PowerCepstrum; `subtractTrend` la cambia y quien llama la recoge.
    pub powerCepstrum: PowerCepstrum,
    asdBs: Matrix, x: VEC, y: VEC, imin: integer, imax: integer,
    trendLineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit, compatibleWith6048: bool,
    pub slope: f64, pub intercept: f64, slopeKnown: bool,
    qminPeakSearch: f64, qmaxPeakSearch: f64, peakInterpolationType: kVector_peakInterpolation,
    peakKnown: bool, pub peakdB: f64, pub peakQuefrency: f64, pub trenddB: f64, pub cpp: f64,
    maximumNumberOfRhamonics: integer, pub(crate) slopeSelector: SlopeSelector, pub numberOfRhamonics: integer, pub rhamonics: MAT,
}
pub fn PowerCepstrumWorkspace_create(me: &PowerCepstrum, mut qminFit: f64, mut qmaxFit: f64, trendLineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<PowerCepstrumWorkspace> {
    (|| {
        Function_unidirectionalAutowindow(me, &mut qminFit, &mut qmaxFit);
        require(qminFit >= me.xmin && qmaxFit <= me.xmax, || "Your quefrency range is outside the domain.".into())?;
        let (_, mut imin, imax) = Matrix_getWindowSamplesX(me, qminFit, qmaxFit)?;
        let compatibleWith6048 = es6048();
        if !compatibleWith6048 || trendLineType == kCepstrum_trendType::EXPONENTIAL_DECAY { imin = imin.max(2) }
        let n = imax - imin + 1;
        require(n > 2, || "Not enough points in the selection.".into())?;
        let mut ws = PowerCepstrumWorkspace {
            powerCepstrum: me.clone(), asdBs: Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1),
            x: vec![0.0; n as usize], y: vec![0.0; n as usize], imin, imax, trendLineType, fitMethod, compatibleWith6048,
            slope: 0.0, intercept: 0.0, slopeKnown: false, qminPeakSearch: 0.0, qmaxPeakSearch: 0.0, peakInterpolationType: kVector_peakInterpolation::NONE,
            peakKnown: false, peakdB: 0.0, peakQuefrency: 0.0, trenddB: 0.0, cpp: 0.0, maximumNumberOfRhamonics: 15, slopeSelector: SlopeSelector_create(&vec![0.0; n as usize], &vec![0.0; n as usize]), numberOfRhamonics: 0, rhamonics: MAT::zero(0, 6),
        };
        ws.newData();
        Ok(ws)
    })().context(|| "Cannot create PowerCepstrumWorkspace.".into())
}
impl PowerCepstrumWorkspace {
    pub fn getSlopeAndIntercept(&mut self) -> R<()> {
        use kCepstrum_trendFit as F;
        (self.slope, self.intercept) = if self.fitMethod == F::ROBUST_THEIL_INCOMPLETE { NUMlineFit(&self.x, &self.y, 2)? } else {
            let m = match self.fitMethod { F::LEAST_SQUARES => kSlopeSelector_method::LEAST_SQUARES, F::ROBUST_THEIL_COMPLETE => kSlopeSelector_method::THEILSEN, _ => kSlopeSelector_method::SIEGEL };
            self.slopeSelector.newDataPoints(&self.x, &self.y);
            SlopeSelector_getSlopeAndIntercept(&mut self.slopeSelector, m)?
        };
        self.slopeKnown = true;
        Ok(())
    }
    pub fn getTrend(&mut self, quefrency: f64) -> R<f64> {
        if !self.slopeKnown { self.getSlopeAndIntercept()? }
        let xq = if self.trendLineType == kCepstrum_trendType::EXPONENTIAL_DECAY { log(quefrency) } else { quefrency };
        self.trenddB = fma(self.slope, xq, self.intercept);
        Ok(self.trenddB)
    }
    pub fn subtractTrend(&mut self) -> R<()> {
        let approximateFirstBin = self.compatibleWith6048 || self.trendLineType == kCepstrum_trendType::EXPONENTIAL_DECAY;
        for j in 1..=self.powerCepstrum.nx {
            let dx = self.powerCepstrum.dx;
            let q = if j == 1 && approximateFirstBin { 0.5 * dx } else { (j - 1) as f64 * dx };
            let fondo = self.getTrend(q)?;
            let v = PowerCepstrum_getValueAtSample(&self.powerCepstrum, j, 1, 1) - fondo;
            let diff = if v < 0.0 { 0.0 } else { v };
            self.powerCepstrum.z[(1, j as usize)] = exp(diff * NUMln10 / 10.0);
        }
        Ok(())
    }
    /// Los datos nuevos se ponen antes en `self.powerCepstrum`.
    pub fn newData(&mut self) {
        for (k, i) in (self.imin..=self.imax).enumerate() {
            let x = Sampled_indexToX(&self.powerCepstrum, i);
            self.x[k] = if self.trendLineType == kCepstrum_trendType::EXPONENTIAL_DECAY { log(x) } else { x };
            self.y[k] = PowerCepstrum_getValueAtSample(&self.powerCepstrum, i, 1, 1);
        }
        self.todBs();
        self.peakKnown = false;
        self.slopeKnown = false;
    }
    /// Nadie las llama en Praat.
    pub fn fromdBs(&mut self) { for i in 1..=self.powerCepstrum.nx as usize { self.powerCepstrum.z[(1, i)] = pow(10.0, self.powerCepstrum.z[(1, i)] / 10.0) - 1e-30 } }
    pub fn setMaximumNumberOfRhamonics(&mut self, maximumNumberOfRhamonics: integer) { self.maximumNumberOfRhamonics = maximumNumberOfRhamonics }
    pub fn todBs(&mut self) { for i in 1..=self.powerCepstrum.nx { self.asdBs.z[(1, i as usize)] = PowerCepstrum_getValueAtSample(&self.powerCepstrum, i, 1, 1) } }
    pub fn getPeakAndPosition(&mut self) {
        let thee = &self.asdBs;
        let (a, b, t) = (self.qminPeakSearch, self.qmaxPeakSearch, self.peakInterpolationType);
        self.peakKnown = true;
        if self.compatibleWith6048 {
            let t = if t == kVector_peakInterpolation::CUBIC { kVector_peakInterpolation::SINC700 } else { t };
            (self.peakdB, self.peakQuefrency) = Vector_getExtremumAndX(&como_vector(thee), a, b, 1, t, true);
            return
        }
        (self.peakdB, self.peakQuefrency) = Vector_getMaximumAndX_twoSideApproach(thee, a, b, t, false);
        let index = Sampled_xToIndex(thee, self.peakQuefrency) as integer;
        let (_, derecha) = Vector_getMaximumAndX_twoSideApproach(thee, a, b, t, true);
        let indexR = Sampled_xToIndex(thee, derecha) as integer;
        if index != indexR && indexR - index <= 5 {
            let indexm = 0.5 * (index + indexR) as f64;
            self.peakQuefrency = fma(indexm - 1.0, thee.dx, thee.x1);
            self.peakdB = thee.z[(1, index as usize)];
        }
    }
    pub fn getCPP(&mut self) -> R<()> {
        if !self.slopeKnown { self.getSlopeAndIntercept()? }
        if !self.peakKnown { self.getPeakAndPosition() }
        self.trenddB = self.getTrend(self.peakQuefrency)?;
        self.cpp = self.peakdB - self.trenddB;
        Ok(())
    }
    fn getNumberOfRhamonics(&mut self, qmin: f64, qmax: f64) {
        let mut n = 2;
        if !self.peakKnown { self.getPeakAndPosition() }
        while self.peakQuefrency >= qmin && self.peakQuefrency * n as f64 <= qmax { n += 1 }
        self.numberOfRhamonics = (n - 1).min(self.maximumNumberOfRhamonics);
    }
    fn getRhamonicsPower(&mut self, qmin: f64, qmax: f64, f0fractionalWidth: f64) -> R<()> {
        self.getSlopeAndIntercept()?;
        self.getPeakAndPosition();
        self.getNumberOfRhamonics(qmin, qmax);
        self.rhamonics = MAT::zero(self.numberOfRhamonics as usize, 6);
        for r in 1..=self.numberOfRhamonics as usize {
            let quefrency = r as f64 * self.peakQuefrency;
            let f = 1.0 / quefrency;
            let flow = f * (1.0 - f0fractionalWidth);
            let fhigh = f * (1.0 + f0fractionalWidth);
            let qlow = 1.0 / fhigh;
            let qhigh = if f0fractionalWidth >= 1.0 { self.powerCepstrum.xmax } else { 1.0 / flow };
            let (_, a, b) = Matrix_getWindowSamplesX(&self.powerCepstrum, qlow, qhigh)?;
            let mut power = 0.0;
            for iq in a..=b { power += self.powerCepstrum.z[(1, iq as usize)] }
            for (c, v) in [power, qlow, quefrency, qhigh, self.peakdB].into_iter().enumerate() { self.rhamonics[(r, c + 1)] = v }
        }
        Ok(())
    }
    fn getRhamonicPeaks(&mut self, qmin: f64, qmax: f64) {
        self.getPeakAndPosition();
        self.getNumberOfRhamonics(qmin, qmax);
        self.rhamonics = MAT::zero(self.numberOfRhamonics as usize, 6);
        self.rhamonics[(1, 2)] = self.peakQuefrency;
        self.rhamonics[(1, 1)] = self.peakdB;
        let t = if self.peakInterpolationType > kVector_peakInterpolation::NONE { kVector_valueInterpolation::LINEAR } else { kVector_valueInterpolation::NEAREST };
        for r in 2..=self.numberOfRhamonics as usize {
            let quefrency = r as f64 * self.peakQuefrency;
            self.rhamonics[(r, 2)] = quefrency;
            self.rhamonics[(r, 1)] = valorEnX(&self.asdBs, quefrency, t);
        }
    }
    fn getRNR(&mut self, qmin: f64, qmax: f64, f0fractionalWidth: f64) -> R<f64> {
        self.getRhamonicsPower(qmin, qmax, f0fractionalWidth)?;
        let sum = NUMsum(&(1..=self.numberOfRhamonics as usize).map(|r| self.rhamonics[(r, 1)]).collect::<Vec<_>>());
        let mut power = 0.0;
        for iq in self.imin..=self.imax { power += self.powerCepstrum.z[(1, iq as usize)] }
        Ok(sum / (power - sum))
    }
    pub fn initPeakSearchPart(&mut self, qmin: f64, qmax: f64, t: kVector_peakInterpolation) { self.qminPeakSearch = qmin; self.qmaxPeakSearch = qmax; self.peakInterpolationType = t; }
}
/// Devuelve (pendiente, ordenada en el origen).
pub fn PowerCepstrum_fitTrendLine(me: &PowerCepstrum, mut a: f64, mut b: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<(f64, f64)> {
    Function_intersectRangeWithDomain(me, &mut a, &mut b);
    let mut ws = PowerCepstrumWorkspace_create(me, a, b, lineType, fitMethod)?;
    ws.getSlopeAndIntercept()?;
    Ok((ws.slope, ws.intercept))
}
pub fn PowerCepstrum_getTrendLineValue(me: &PowerCepstrum, quefrency: f64, mut a: f64, mut b: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<f64> {
    Function_intersectRangeWithDomain(me, &mut a, &mut b);
    if !(quefrency >= me.xmin && quefrency <= me.xmax) { return Ok(undefined) }
    PowerCepstrumWorkspace_create(me, a, b, lineType, fitMethod)?.getTrend(quefrency)
}
pub fn PowerCepstrum_subtractTrend_inplace(me: &mut PowerCepstrum, mut a: f64, mut b: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<()> {
    Function_intersectRangeWithDomain(me, &mut a, &mut b);
    let mut ws = PowerCepstrumWorkspace_create(me, a, b, lineType, fitMethod)?;
    ws.subtractTrend()?;
    me.z = std::mem::take(&mut ws.powerCepstrum.z);
    Ok(())
}
pub fn PowerCepstrum_subtractTrend(me: &PowerCepstrum, a: f64, b: f64, lineType: kCepstrum_trendType, fitMethod: kCepstrum_trendFit) -> R<PowerCepstrum> {
    let mut thee = copia(me);
    PowerCepstrum_subtractTrend_inplace(&mut thee, a, b, lineType, fitMethod).context(|| format!("{}: couldn't subtract trend line.", messageName(me)))?;
    Ok(thee)
}
/// Nadie la llama en Praat (la suave va por `PowerCepstrum_smooth_inplace`, que usa las rectangulares).
pub fn PowerCepstrum_smooth_inplaceGaussian(me: &mut PowerCepstrum, quefrencyAveragingWindow: f64, numberOfIterations: integer) -> R<()> {
    let nombre = messageName(me);
    (|| {
        let bins = quefrencyAveragingWindow / me.dx;
        if bins > 1.0 {
            // Dos gaussianas seguidas son una: s² = s1² + s2².
            let sigma = sqrt(numberOfIterations as f64) * (bins / 4.0);
            let mut q = me.z.row(1).to_vec();
            VECsmooth_gaussian_inplace(&mut q, sigma, &NUMFourierTable_create(Melder_iroundUpToPowerOfTwo(me.nx)))?;
            for (x, y) in me.z.row_mut(1).iter_mut().zip(q) { *x = fabs(y) }
        }
        Ok(())
    })().context(|| format!("{nombre}: not smoothed."))
}
pub fn PowerCepstrum_smooth_inplace(me: &mut PowerCepstrum, quefrencyAveragingWindow: f64, numberOfIterations: integer) -> R<()> {
    let nombre = messageName(me);
    (|| {
        let anchura = quefrencyAveragingWindow / me.dx;
        if es6048() {
            let bins = ifloor(anchura)?;
            if bins > 1 { for _ in 0..numberOfIterations { let q = VECsmoothByMovingAverage(me.z.row(1), bins)?; me.z.row_mut(1).copy_from_slice(&q) } }
        } else if anchura > 1.0 {
            let h = 0.5 * quefrencyAveragingWindow;
            for _ in 0..numberOfIterations {
                let mut q = vec![0.0; me.nx as usize];
                for i in 1..=me.nx { let xmid = Sampled_indexToX(me, i); q[i as usize - 1] = Sampled_getMean(me, xmid - h, xmid + h, &|k| me.z[(1, k as usize)], true)? }
                me.z.row_mut(1).copy_from_slice(&q);
            }
        }
        Ok(())
    })().context(|| format!("{nombre}: not smoothed."))
}
pub fn PowerCepstrum_smooth(me: &PowerCepstrum, quefrencyAveragingWindow: f64, numberOfIterations: integer) -> R<PowerCepstrum> {
    let mut thee = copia(me);
    PowerCepstrum_smooth_inplace(&mut thee, quefrencyAveragingWindow, numberOfIterations)?;
    Ok(thee)
}
/// Las dos devuelven (pico en dB, cuefrencia).
pub fn PowerCepstrum_getMaximumAndQuefrency_q(me: &PowerCepstrum, mut a: f64, mut b: f64, t: kCepstrum_peakInterpolation) -> R<(f64, f64)> {
    Function_intersectRangeWithDomain(me, &mut a, &mut b);
    pico(me, a, b, match t.0 { 1 => kVector_peakInterpolation::PARABOLIC, 2 => kVector_peakInterpolation::CUBIC, _ => kVector_peakInterpolation::NONE })
}
pub fn PowerCepstrum_getMaximumAndQuefrency_pitch(me: &PowerCepstrum, pitchFloor: f64, pitchCeiling: f64, t: kVector_peakInterpolation) -> R<(f64, f64)> {
    pico(me, 1.0 / pitchCeiling, min(me.xmax, 1.0 / pitchFloor), t)
}
fn area_de_busqueda(me: &PowerCepstrum, a: f64, b: f64, t: kVector_peakInterpolation) -> R<PowerCepstrumWorkspace> {
    let mut ws = PowerCepstrumWorkspace_create(me, a, b, kCepstrum_trendType::LINEAR, kCepstrum_trendFit::ROBUST_THEIL_COMPLETE)?;
    ws.initPeakSearchPart(a, b, t);
    Ok(ws)
}
fn pico(me: &PowerCepstrum, a: f64, b: f64, t: kVector_peakInterpolation) -> R<(f64, f64)> {
    let mut ws = area_de_busqueda(me, a, b, t)?;
    ws.getPeakAndPosition();
    Ok((ws.peakdB, ws.peakQuefrency))
}
pub fn PowerCepstrum_tabulateRhamonics(me: &PowerCepstrum, pitchFloor: f64, pitchCeiling: f64, t: kVector_peakInterpolation) -> R<Table> {
    let (a, b) = (1.0 / pitchCeiling, min(me.xmax, 1.0 / pitchFloor));
    let mut ws = area_de_busqueda(me, a, b, t).context(|| format!("{}: rhamonics could not be tabulated.", messageName(me)))?;
    ws.getRhamonicPeaks(a, b);
    let mut thee = Table_createWithColumnNames(ws.numberOfRhamonics, &["peak(dB)", "quefrency(s)"]);
    for r in 1..=ws.numberOfRhamonics { for c in 1..=2 { Table_setNumericValue(&mut thee, r, c, ws.rhamonics[(r as usize, c as usize)]) } }
    Ok(thee)
}
pub fn PowerCepstrum_getRNR(me: &PowerCepstrum, pitchFloor: f64, pitchCeiling: f64, f0fractionalWidth: f64) -> R<f64> {
    let (a, b) = (1.0 / pitchCeiling, min(me.xmax, 1.0 / pitchFloor));
    area_de_busqueda(me, a, b, kVector_peakInterpolation::CUBIC)?.getRNR(a, b, f0fractionalWidth)
}
/// Nadie la llama en Praat. Por fila: potencia, q1, q, q2 y pico en dB.
pub fn PowerCepstrum_getRhamonicsPower(me: &PowerCepstrum, pitchFloor: f64, pitchCeiling: f64, f0fractionalWidth: f64) -> R<MAT> {
    let (a, b) = (1.0 / pitchCeiling, min(me.xmax, 1.0 / pitchFloor));
    (|| {
        let mut ws = area_de_busqueda(me, a, b, kVector_peakInterpolation::CUBIC)?;
        ws.getRhamonicsPower(a, b, f0fractionalWidth)?;
        Ok(ws.rhamonics)
    })().context(|| format!("{}: rhamonics could not be calculated.", messageName(me)))
}
/// Las dos devuelven (prominencia, cuefrencia del pico).
pub fn PowerCepstrum_getPeakProminence_hillenbrand(me: &PowerCepstrum, pitchFloor: f64, pitchCeiling: f64) -> R<(f64, f64)> {
    let nada = kVector_peakInterpolation::NONE;
    if es6048() {
        let mut ws = PowerCepstrumWorkspace_create(me, 0.001, 0.0, kCepstrum_trendType::LINEAR, kCepstrum_trendFit::LEAST_SQUARES)?;
        ws.subtractTrend()?;
        ws.todBs();
        ws.initPeakSearchPart(1.0 / pitchCeiling, 1.0 / pitchFloor, nada);
        ws.getPeakAndPosition();
        return Ok((ws.peakdB, ws.peakQuefrency))
    }
    let mut ws = PowerCepstrumWorkspace_create(me, 0.001, me.xmax, kCepstrum_trendType::LINEAR, kCepstrum_trendFit::LEAST_SQUARES)?;
    ws.initPeakSearchPart(1.0 / pitchCeiling, min(me.xmax, 1.0 / pitchFloor), nada);
    ws.getCPP()?;
    Ok((ws.cpp, ws.peakQuefrency))
}
pub fn PowerCepstrum_getPeakProminence(me: &PowerCepstrum, pitchFloor: f64, pitchCeiling: f64, t: kVector_peakInterpolation, mut a: f64, mut b: f64, tipo: kCepstrum_trendType, ajuste: kCepstrum_trendFit) -> R<(f64, f64)> {
    Function_intersectRangeWithDomain(me, &mut a, &mut b);
    let mut ws = PowerCepstrumWorkspace_create(me, a, b, tipo, ajuste)?;
    ws.initPeakSearchPart(1.0 / pitchCeiling, min(me.xmax, 1.0 / pitchFloor), t);
    ws.getCPP()?;
    Ok((ws.cpp, ws.peakQuefrency))
}
pub fn Cepstrum_downto_PowerCepstrum(me: &Cepstrum) -> PowerCepstrum {
    let mut thee = PowerCepstrum_create(me.xmax, me.nx);
    for i in 1..=me.nx as usize { thee.z[(1, i)] = me.z[(1, i)] * me.z[(1, i)] }
    thee
}
pub fn PowerCepstrum_to_Matrix(me: &PowerCepstrum) -> Matrix { let m: &Matrix = me; copia(m) }
pub fn Matrix_to_PowerCepstrum(me: &Matrix) -> R<PowerCepstrum> {
    require(me.ny == 1, || "Matrix should have exactly 1 row.".into()).context(|| format!("{}: not converted to PowerCepstrum.", messageName(me)))?;
    Ok(PowerCepstrum { base: Cepstrum { base: copia(me) } })
}
pub fn Matrix_to_PowerCepstrum_row(me: &Matrix, row: integer) -> R<PowerCepstrum> {
    let mut thee = PowerCepstrum_create(me.xmax, me.nx);
    require(row > 0 && row <= me.ny, || format!("Row number should be between 1 and {} inclusive.", me.ny)).context(|| format!("{}: no PowerCepstrum created.", messageName(me)))?;
    thee.z.row_mut(1).copy_from_slice(me.z.row(row as usize));
    Ok(thee)
}
pub fn Matrix_to_PowerCepstrum_column(me: &Matrix, col: integer) -> R<PowerCepstrum> {
    let mut thee = PowerCepstrum_create(me.ymax, me.ny);
    require(col > 0 && col <= me.nx, || format!("Column number should be between 1 and {} inclusive.", me.nx)).context(|| format!("{}: no PowerCepstrum created.", messageName(me)))?;
    for r in 1..=me.ny as usize { thee.z[(1, r)] = me.z[(r, col as usize)] }
    Ok(thee)
}

#[cfg(test)]
mod pruebas_sin_llamada {
    use super::*;
    #[test]
    fn gaussiana_armonicos_y_vuelta_de_los_db() {
        let mut c = PowerCepstrum_create(0.02, 201);
        for i in 1..=201usize { c.z[(1, i)] = if i == 51 { 100.0 } else if i == 101 { 10.0 } else { 1.0 } }
        // ventana menor que un paso: no toca nada
        let mut a = c.clone();
        PowerCepstrum_smooth_inplaceGaussian(&mut a, 0.5 * c.dx, 1).unwrap();
        assert_eq!(a.z.row(1), c.z.row(1));
        // lejos de los bordes, la suma no cambia (ganancia 1 en frecuencia cero) y el pico baja
        let mut a = PowerCepstrum_create(0.02, 201);
        a.z[(1, 101)] = 100.0;
        PowerCepstrum_smooth_inplaceGaussian(&mut a, 8.0 * c.dx, 1).unwrap();
        assert!(a.z[(1, 101)] < 50.0 && a.z[(1, 102)] > 1.0 && (a.z[(1, 100)] - a.z[(1, 102)]).abs() < 1e-9);
        let suma: f64 = a.z.row(1).iter().sum();
        assert!((suma - 100.0).abs() < 1e-6, "{suma}");
        // pico en q = 0.005 s (muestra 51): el segundo armónico es 0.01 s
        let r = PowerCepstrum_getRhamonicsPower(&c, 60.0, 333.3, 0.05).unwrap();
        assert!((r[(1, 3)] - 0.005).abs() < 1e-4, "{}", r[(1, 3)]);
        assert!((r[(2, 3)] - 2.0 * r[(1, 3)]).abs() < 1e-15);
        assert!((r[(1, 2)] - r[(1, 3)] / 1.05).abs() < 1e-15 && (r[(1, 4)] - r[(1, 3)] / 0.95).abs() < 1e-15);
        assert_eq!(r[(1, 1)], 100.0 + 4.0);   // de 0.00476 a 0.00526 s caen las muestras 49 a 53
        let mut ws = PowerCepstrumWorkspace_create(&c, 0.001, 0.02, kCepstrum_trendType::LINEAR, kCepstrum_trendFit::LEAST_SQUARES).unwrap();
        ws.setMaximumNumberOfRhamonics(2);
        ws.powerCepstrum.z[(1, 1)] = 20.0;
        ws.fromdBs();
        assert_eq!(ws.powerCepstrum.z[(1, 1)], 100.0);
    }
}
