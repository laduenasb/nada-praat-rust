// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/NUMinterpol.cpp, NUMfilter.cpp y NUMmetrics.cpp (Paul Boersma, David Weenink).
use crate::cmath::*;
use crate::num::*;
use crate::num2::NUMminimize_brent;
use crate::nummath::NUMpi;
use crate::numspecfunc::NUMcombinations;
use praat_melder::{tensor::Mat, throw, R};

pub const NUM_VALUE_INTERPOLATE_NEAREST: i64 = 0;
pub const NUM_VALUE_INTERPOLATE_LINEAR: i64 = 1;
pub const NUM_VALUE_INTERPOLATE_CUBIC: i64 = 2;
pub const NUM_VALUE_INTERPOLATE_SINC70: i64 = 70;
pub const NUM_VALUE_INTERPOLATE_SINC700: i64 = 700;
pub const NUM_PEAK_INTERPOLATE_NONE: i64 = 0;
pub const NUM_PEAK_INTERPOLATE_PARABOLIC: i64 = 1;
pub const NUM_PEAK_INTERPOLATE_CUBIC: i64 = 2;
pub const NUM_PEAK_INTERPOLATE_SINC70: i64 = 3;
pub const NUM_PEAK_INTERPOLATE_SINC700: i64 = 4;

/// Valor de `y` en la posición real `x` (desde 1).
pub fn NUM_interpolate_sinc(y: &[f64], x: f64, maxDepth: i64) -> f64 {
    let n = y.len() as i64;
    let en = |i: i64| y[i as usize - 1];
    if n < 1 { return undefined }
    if x < 1.0 { return en(1) }
    if x > n as f64 { return en(n) }
    let midleft = floor(x) as i64;
    let midright = midleft + 1;
    let (ml, mr) = (midleft as f64, midright as f64);
    if x == ml { return en(midleft) }
    let maxDepth = maxDepth.min(midright - 1).min(n - midleft);
    if maxDepth <= NUM_VALUE_INTERPOLATE_NEAREST { return en(floor(x + 0.5) as i64) }
    if maxDepth == NUM_VALUE_INTERPOLATE_LINEAR { return fma(x - ml, en(midright) - en(midleft), en(midleft)) }
    if maxDepth == NUM_VALUE_INTERPOLATE_CUBIC {
        let (yl, yr) = (en(midleft), en(midright));
        let (dyl, dyr) = (0.5 * (yr - en(midleft - 1)), 0.5 * (en(midright + 1) - yl));
        let (fil, fir) = (x - ml, mr - x);
        let interior = fma(0.5, dyr - dyl, (fil - 0.5) * fma(-2.0, yr - yl, dyl + dyr));
        return fma(-(fil * fir), interior, fma(yl, fir, yr * fil));
    }
    let mut result = 0.0;
    // Una mitad cada vez, con ventana de coseno alzado.
    let mut mitad = |distancia: f64, indices: &mut dyn Iterator<Item = i64>| {
        let depth = maxDepth as f64 + 0.5;
        let windowPhaseStep = NUMpi / depth;
        let (sinStep, cosStep) = (sin(windowPhaseStep), cos(windowPhaseStep));
        let mut phase = NUMpi * distancia;
        let mut halfSinPhase = 0.5 * sin(phase);
        let windowPhase = phase / depth;
        let (mut sinWindow, mut cosWindow) = (sin(windowPhase), cos(windowPhase));
        for ix in indices {
            let sincTimesWindow = halfSinPhase / phase * (1.0 + cosWindow);
            result = fma(en(ix), sincTimesWindow, result);
            phase += NUMpi;
            halfSinPhase = -halfSinPhase;
            (sinWindow, cosWindow) = (fma(cosWindow, sinStep, sinWindow * cosStep), fma(cosWindow, cosStep, -(sinWindow * sinStep)));
        }
    };
    mitad(x - ml, &mut (midright - maxDepth..=midleft).rev());
    mitad(mr - x, &mut (midright..=midleft + maxDepth));
    result
}
/// (valor, posición) del extremo cercano a la muestra `ixmid`.
pub fn NUMimproveExtremum(y: &[f64], ixmid: i64, interpolationDepth: i64, isMaximum: bool) -> (f64, f64) {
    let n = y.len() as i64;
    let en = |i: i64| y[i as usize - 1];
    if ixmid <= 1 { return (en(1), 1.0) }
    if ixmid >= n { return (en(n), n as f64) }
    if interpolationDepth <= NUM_PEAK_INTERPOLATE_NONE { return (en(ixmid), ixmid as f64) }
    if interpolationDepth == NUM_PEAK_INTERPOLATE_PARABOLIC {
        let dy = 0.5 * (en(ixmid + 1) - en(ixmid - 1));
        let d2y = (en(ixmid) - en(ixmid - 1)) + (en(ixmid) - en(ixmid + 1));
        return (en(ixmid) + 0.5 * dy * dy / d2y, ixmid as f64 + dy / d2y);
    }
    let depth = match interpolationDepth {
        NUM_PEAK_INTERPOLATE_CUBIC => NUM_VALUE_INTERPOLATE_CUBIC,
        NUM_PEAK_INTERPOLATE_SINC70 => NUM_VALUE_INTERPOLATE_SINC70,
        _ => NUM_VALUE_INTERPOLATE_SINC700,
    };
    let (x, r) = NUMminimize_brent(|x| { let v = NUM_interpolate_sinc(y, x, depth); if isMaximum { -v } else { v } }, (ixmid - 1) as f64, (ixmid + 1) as f64, 1e-10);
    (if isMaximum { -r } else { r }, x)
}
pub fn NUMimproveMinimum(y: &[f64], ixmid: i64, interpolationDepth: i64) -> (f64, f64) { NUMimproveExtremum(y, ixmid, interpolationDepth, false) }
pub fn NUMimproveMaximum(y: &[f64], ixmid: i64, interpolationDepth: i64) -> (f64, f64) { NUMimproveExtremum(y, ixmid, interpolationDepth, true) }

/// El mejor camino: candidato elegido (desde 1) en cada trama. Los índices de las funciones empiezan en 1.
pub fn NUM_viterbi(numberOfFrames: usize, maxnCandidates: usize, getNumberOfCandidates: impl Fn(usize) -> usize,
    getLocalCost: impl Fn(usize, usize) -> f64, getTransitionCost: impl Fn(usize, usize, usize) -> f64) -> R<Vec<usize>>
{
    let mut delta = MAT::zero(numberOfFrames, maxnCandidates);
    let mut psi = Mat::<i64>::zero(numberOfFrames, maxnCandidates);
    let cuantos: Vec<usize> = (1..=numberOfFrames).map(&getNumberOfCandidates).collect();
    for f in 1..=numberOfFrames { for c in 1..=cuantos[f - 1] { delta[(f, c)] = -getLocalCost(f, c) } }
    for f in 2..=numberOfFrames {
        for c2 in 1..=cuantos[f - 1] {
            let (mut maximum, mut place) = (-1e308, 0);
            for c1 in 1..=cuantos[f - 2] {
                let value = delta[(f - 1, c1)] + delta[(f, c2)] - getTransitionCost(f, c1, c2);
                if value > maximum { maximum = value; place = c1 }
            }
            if place == 0 { return throw("Viterbi algorithm cannot compute a track because of weird values.") }
            delta[(f, c2)] = maximum;
            psi[(f, c2)] = place as i64;
        }
    }
    let mut r = vec![0; numberOfFrames];
    if numberOfFrames == 0 { return Ok(r) }
    let mut place = 1;
    for c in 2..=cuantos[numberOfFrames - 1] { if delta[(numberOfFrames, c)] > delta[(numberOfFrames, place)] { place = c } }
    for f in (1..=numberOfFrames).rev() { r[f - 1] = place; place = psi[(f, place)] as usize }
    Ok(r)
}
/// Varias pistas a la vez: resultado [trama][pista].
pub fn NUM_viterbi_multi(nframe: usize, ncand: usize, ntrack: usize, getLocalCost: impl Fn(usize, usize, usize) -> f64,
    getTransitionCost: impl Fn(usize, usize, usize, usize) -> f64) -> R<Vec<Vec<usize>>>
{
    if ntrack > ncand { return throw(format!("(NUM_viterbi_multi:) Number of tracks ({ntrack}) should not exceed number of candidates ({ncand}).")) }
    let ncomb = Melder_iround(NUMcombinations(ncand as i64, ntrack as i64))?;
    if ncomb > 10_000_000 { return throw(format!("(NUM_viterbi_multi:) Unrealistically high number of combinations ({ncomb}).")) }
    let mut indices: Vec<Vec<usize>> = Vec::new();
    let mut icand: Vec<usize> = (1..=ntrack).collect();
    loop {
        indices.push(icand.clone());
        let mut t = ntrack;
        while t >= 1 {
            icand[t - 1] += 1;
            if icand[t - 1] <= ncand - (ntrack - t) {
                for j in t + 1..=ntrack { icand[j - 1] = icand[t - 1] + j - t }
                break;
            }
            t -= 1;
        }
        if t == 0 { break }
    }
    let lugares = NUM_viterbi(nframe, indices.len(), |_| indices.len(),
        |f, c| (1..=ntrack).fold(0.0, |s, t| s + getLocalCost(f, indices[c - 1][t - 1], t)),
        |f, a, b| (1..=ntrack).fold(0.0, |s, t| s + getTransitionCost(f, indices[a - 1][t - 1], indices[b - 1][t - 1], t)))?;
    Ok(lugares.into_iter().map(|p| indices[p - 1].clone()).collect())
}

// ---- melder/NUMfilter.cpp
/// (a1, a2)
pub fn NUMfbtoa(formant: f64, bandwidth: f64, dt: f64) -> (f64, f64) {
    (2.0 * exp(-NUMpi * bandwidth * dt) * cos(2.0 * NUMpi * formant * dt), exp(-2.0 * NUMpi * bandwidth * dt))
}
pub fn VECfilterSecondOrderSection_a_inplace(x: &mut [f64], a1: f64, a2: f64) {
    if x.len() < 2 { return }
    x[1] = fma(a1, x[0], x[1]);
    for i in 2..x.len() { x[i] += fma(a1, x[i - 1], -(a2 * x[i - 2])) }
}
pub fn VECfilterSecondOrderSection_fb_inplace(x: &mut [f64], dt: f64, formant: f64, bandwidth: f64) {
    let (a1, a2) = NUMfbtoa(formant, bandwidth, dt);
    VECfilterSecondOrderSection_a_inplace(x, a1, a2);
}
pub fn NUMftopreemphasis(f: f64, dt: f64) -> f64 { exp(-2.0 * NUMpi * f * dt) }
pub fn VECpreemphasize_a_inplace(x: &mut [f64], preemphasis: f64) { for i in (1..x.len()).rev() { x[i] = fma(-preemphasis, x[i - 1], x[i]) } }
pub fn VECdeemphasize_a_inplace(x: &mut [f64], preemphasis: f64) { for i in 1..x.len() { x[i] = fma(preemphasis, x[i - 1], x[i]) } }
pub fn VECpreemphasize_f_inplace(x: &mut [f64], dt: f64, frequency: f64) { VECpreemphasize_a_inplace(x, NUMftopreemphasis(frequency, dt)) }
pub fn VECdeemphasize_f_inplace(x: &mut [f64], dt: f64, frequency: f64) { VECdeemphasize_a_inplace(x, NUMftopreemphasis(frequency, dt)) }

// ---- melder/NUMmetrics.cpp
/// Vueltas que da el polígono alrededor del punto.
pub fn NUMrotationsPointInPolygon(x0: f64, y0: f64, x: &[f64], y: &[f64]) -> i64 {
    let n = x.len();
    let mut nup = 0;
    let mut upold = y[n - 1] > y0;
    for i in 0..n {
        let upnew = y[i] > y0;
        if upnew != upold {
            let j = if i == 0 { n - 1 } else { i - 1 };
            if x0 < x[i] + (x[j] - x[i]) * (y0 - y[i]) / (y[j] - y[i]) { nup += if upnew { 1 } else { -1 } }
            upold = upnew;
        }
    }
    nup
}
