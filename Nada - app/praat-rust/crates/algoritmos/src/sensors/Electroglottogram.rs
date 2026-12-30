// SPDX-License-Identifier: GPL-3.0-or-later
//! sensors/Electroglottogram.cpp (David Weenink 2019-2023).
//! Electroglottogram_to_AmplitudeTier_levels y …_to_TextGrid_closedGlottis buscan los picos con Sound_to_PointProcess_periodic_peaks (fon/, que está en
//! praat-ordenes); aquí reciben los picos y los valles ya encontrados (PointProcess_Sound_to_AmplitudeTier_point).
use crate::comun::*;
use crate::dwtools::Sound_extensions::Vector_scale;
use crate::dwtools::Vector_extensions::Vector_getNearestLevelCrossing;
use crate::fon::*;
use crate::fon2::{RealTier_addPoint, RealTier_getValueAtTime};
use crate::lpc::FormantPath::IntervalTier_timeToIndex;
use praat_melder::ftoa::fixed;
use praat_numeros::*;
use praat_objetos::clases::{AmplitudeTier, Electroglottogram, FunctionList, IntervalTier, PointProcess, Sound, Spectrum, TextGrid, TextInterval};
use praat_objetos::enums::kVectorSearchDirection;

pub fn Electroglottogram_create(xmin: f64, xmax: f64, nx: integer, dx: f64, x1: f64) -> Electroglottogram {
    let mut me = Electroglottogram::default();
    Matrix_init(&mut me, xmin, xmax, nx, dx, x1, 1.0, 1.0, 1, 1.0, 1.0);
    me
}
pub fn Sound_extractElectroglottogram(me: &Sound, channel: integer, invert: bool) -> R<Electroglottogram> {
    require(channel > 0 && channel <= me.ny, || format!("The channel number should be in the interval from 1 to {}", me.ny)).context(|| format!("{}: not converted to Electroglottogram.", messageName(me)))?;
    let mut thee = Electroglottogram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1);
    thee.z.row_mut(1).copy_from_slice(me.z.row(channel as usize));
    if invert { for x in &mut thee.z.cells { *x *= -1.0 } }
    Ok(thee)
}
/// fon/AmplitudeTier.cpp
pub fn PointProcess_Sound_to_AmplitudeTier_point(me: &PointProcess, thee: &Sound) -> R<AmplitudeTier> {
    let mut him = AmplitudeTier::default();
    him.xmin = me.xmin;
    him.xmax = me.xmax;
    let (n, imin, imax) = PointProcess_getWindowPoints(me, me.xmin, me.xmax);
    require(n >= 3, || "Too few points.".into())?;   // Praat devuelve un objeto vacío
    for i in imin..=imax {
        let t = me.t[i as usize - 1];
        let v = Vector_getValueAtX(thee, t, 0, kVector_valueInterpolation::SINC700);
        if !v.is_nan() { RealTier_addPoint(&mut him, t, v) }
    }
    Ok(him)
}
fn PointProcess_getWindowPoints(me: &PointProcess, tmin: f64, tmax: f64) -> (integer, integer, integer) {
    let (a, b) = (me.t.partition_point(|&t| t < tmin) as integer + 1, me.t.partition_point(|&t| t <= tmax) as integer);
    (b - a + 1, a, b)
}
pub fn Electroglottogram_and_AmplitudeTiers_getLevels(me: &Electroglottogram, peaks: &AmplitudeTier, valleys: &AmplitudeTier, closingThreshold: f64) -> R<AmplitudeTier> {
    (|| {
        require(me.xmin == peaks.xmin && me.xmax == peaks.xmax, || "The domains of the Electroglottogram and the peaks should be equal.".into())?;
        require(me.xmin == valleys.xmin && me.xmax == valleys.xmax, || "The domains of the Electroglottogram and the valleys should be equal.".into())?;
        let (p, v) = (&peaks.points.at, &valleys.points.at);
        require(p.len() > 1 && v.len() > 1, || "The AmplitudeTiers cannot be empty.".into())?;
        require(closingThreshold > 0.0 && closingThreshold < 1.0, || "The closing threshold should be a number between 0.0 and 1.0.".into())?;
        let mut thee = AmplitudeTier::default();
        thee.xmin = me.xmin;
        thee.xmax = me.xmax;
        for w in p[..p.len() - 1].windows(2) {
            let (tl, tr) = (w[0].number, w[1].number);
            // AnyTier_timeToNearestIndex
            let bajo = v.partition_point(|x| x.number <= tr);
            let j = if bajo == 0 { 0 } else if bajo == v.len() || tr - v[bajo - 1].number <= v[bajo].number - tr { bajo - 1 } else { bajo };
            if v[j].number > tl && v[j].number < tr {
                let rango = w[0].value - v[j].value;
                RealTier_addPoint(&mut thee, tl, fma(rango, closingThreshold, v[j].value));
            }
        }
        Ok(thee)
    })().context(|| format!("{}: Levels not determined.", messageName(me)))
}
fn IntervalTier_insertBoundary(me: &mut IntervalTier, t: f64) -> R<()> {
    let n = IntervalTier_timeToIndex(me, t);
    require(!me.intervals.at.iter().any(|x| x.xmin == t || x.xmax == t), || format!("Cannot add a boundary at {} seconds, because there is already a boundary there.", fixed(t, 6)))
        .and_then(|_| require(n != 0, || format!("Cannot add a boundary at {} seconds, because this is outside the time domain of the intervals.", fixed(t, 6))))
        .context(|| format!("{}: boundary not inserted.", messageName(me)))?;
    let i = &mut me.intervals.at[n as usize - 1];
    let mut nuevo = TextInterval::default();
    nuevo.xmin = t;
    nuevo.xmax = i.xmax;
    nuevo.text = Some(String::new());
    i.xmax = t;
    me.intervals.add_to_sorted_set(nuevo, |t| t.xmin);
    Ok(())
}
pub fn Electroglottogram_AmplitudeTiers_to_TextGrid_closedGlottis(me: &Electroglottogram, peaks: &AmplitudeTier, valleys: &AmplitudeTier, closingThreshold: f64, peakThresholdFraction: f64) -> R<TextGrid> {
    (|| {
        let levels = Electroglottogram_and_AmplitudeTiers_getLevels(me, peaks, valleys, closingThreshold)?;
        let mut maximum = undefined;
        for p in &peaks.points.at { if maximum.is_nan() || p.value > maximum { maximum = p.value } }
        let minimumPeakAmplitude = maximum * peakThresholdFraction;
        let mut tier = IntervalTier::default();
        tier.xmin = me.xmin;
        tier.xmax = me.xmax;
        tier.name = Some("closedGlottis".into());
        let mut i = TextInterval::default();
        i.xmin = me.xmin;
        i.xmax = me.xmax;
        i.text = Some(String::new());
        tier.intervals.at.push(i);
        let mut previa = me.xmin;
        for p in &peaks.points.at {
            if p.value > minimumPeakAmplitude {
                let level = RealTier_getValueAtTime(&levels, p.number);
                let cierra = Vector_getNearestLevelCrossing(me, 1, p.number, level, kVectorSearchDirection::LEFT)?;
                let abre = Vector_getNearestLevelCrossing(me, 1, p.number, level, kVectorSearchDirection::RIGHT)?;
                if !cierra.is_nan() && !abre.is_nan() && cierra != previa {
                    IntervalTier_insertBoundary(&mut tier, cierra)?;
                    IntervalTier_insertBoundary(&mut tier, abre)?;
                    let n = IntervalTier_timeToIndex(&tier, 0.5 * (cierra + abre));
                    tier.intervals.at[n as usize - 1].text = Some("c".into());
                    previa = abre;
                }
            }
        }
        let mut thee = TextGrid::default();
        thee.xmin = me.xmin;
        thee.xmax = me.xmax;
        let mut tiers = FunctionList::default();
        tiers.items.push(Box::new(tier));
        thee.tiers = Some(Box::new(tiers));
        Ok(thee)
    })().context(|| format!("{}: TextTier not created.", messageName(me)))
}
pub fn Electroglottogram_firstCentralDifference(me: &Electroglottogram, peakAmplitude: f64) -> R<Sound> {
    let mut thee = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1);
    for i in 2..me.nx as usize { thee.z[(1, i)] = (me.z[(1, i + 1)] - me.z[(1, i - 1)]) / (2.0 * me.dx) }
    if peakAmplitude != 0.0 { Vector_scale(&mut thee, peakAmplitude)? }
    Ok(thee)
}
/// fon/Spectrum.cpp
pub fn Spectrum_passHannBand(me: &mut Spectrum, fmin: f64, fmax0: f64, smooth: f64) {
    let fmax = if fmax0 == 0.0 { me.xmax } else { fmax0 };
    let (f1, f2, f3, f4) = (fmin - smooth, fmin + smooth, fmax - smooth, fmax + smooth);
    let h = if smooth != 0.0 { NUMpi / (2.0 * smooth) } else { 0.0 };
    for i in 1..=me.nx as usize {
        let f = fma((i - 1) as f64, me.dx, me.x1);
        if f < f1 || f > f4 { me.z[(1, i)] = 0.0; me.z[(2, i)] = 0.0 }
        let k = if f < f2 && fmin > 0.0 { fma(-0.5, cos(h * (f - f1)), 0.5) } else if f > f3 && fmax < me.xmax { fma(0.5, cos(h * (f - f3)), 0.5) } else { continue };
        me.z[(1, i)] *= k;
        me.z[(2, i)] *= k;
    }
}
/// Electroglottogram_derivative y Sound_derivative (dwtools/Sound_extensions.cpp).
pub fn Sound_derivative(me: &Sound, lowPassFrequency: f64, smoothing: f64, peakAmplitude: f64) -> R<Sound> {
    let mut thee = Sound_to_Spectrum(me, false)?;
    for i in 1..thee.nx {
        let f = Sampled_indexToX(&thee, i);
        let i = i as usize;
        let im = thee.z[(2, i)];
        thee.z[(2, i)] = NUM2pi * f * thee.z[(1, i)];
        thee.z[(1, i)] = -NUM2pi * f * im;
    }
    let n = thee.nx as usize;
    thee.z[(2, n)] = 0.0;
    thee.z[(1, n)] = 0.0;
    Spectrum_passHannBand(&mut thee, 0.0, lowPassFrequency, smoothing);
    let mut him = Spectrum_to_Sound(&thee)?;
    if peakAmplitude != 0.0 { Vector_scale(&mut him, peakAmplitude)? }
    Ok(him)
}
pub fn Electroglottogram_highPassFilter(me: &Electroglottogram, fromFrequency: f64, smoothing: f64) -> R<Electroglottogram> {
    let mut thee = me.clone();
    let mut spec = Sound_to_Spectrum(me, true)?;
    let xmax = spec.xmax;
    Spectrum_passHannBand(&mut spec, fromFrequency, xmax, smoothing);
    let him = Spectrum_to_Sound(&spec)?;
    let n = thee.nx as usize;
    thee.z.row_mut(1).copy_from_slice(&him.z.row(1)[..n]);
    Ok(thee)
}
pub fn Electroglottogram_to_Sound(me: &Electroglottogram) -> R<Sound> {
    let mut thee = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1);
    thee.z.row_mut(1).copy_from_slice(me.z.row(1));
    Ok(thee)
}
