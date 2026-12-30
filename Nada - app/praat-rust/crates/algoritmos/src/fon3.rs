// SPDX-License-Identifier: GPL-3.0-or-later
//! Más piezas de fon/ (Paul Boersma y David Weenink) que usa dwtools: Sound.cpp (convolución), Sound_extensions.cpp (marcos), Pitch.cpp, Polygon.cpp.
use crate::comun::*;
use crate::dwtools::SoundFrames::windowShape_into_VEC;
use crate::fon::*;
use praat_numeros::*;
use praat_objetos::clases::{Intensity, Matrix, Pitch, Polygon, Sound};
use praat_objetos::enums::{kSounds_convolve_scaling, kSounds_convolve_signalOutsideTimeDomain};

fn multiplica(me: &mut Matrix, k: f64) { for x in &mut me.z.cells { *x *= k } }
fn correla(me: &Sound, thee: &Sound, mut him: Sound, conj: bool, scaling: kSounds_convolve_scaling, fuera: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    let (n1, n2) = (me.nx as usize, thee.nx as usize);
    let n3 = n1 + n2 - 1;
    let nfft = Melder_iroundUpToPowerOfTwo(n3 as integer) as usize;
    for canal in 1..=him.ny as usize {
        let mut d1 = me.z.row(if me.ny == 1 { 1 } else { canal }).to_vec();
        let mut d2 = thee.z.row(if thee.ny == 1 { 1 } else { canal }).to_vec();
        d1.resize(nfft, 0.0);
        d2.resize(nfft, 0.0);
        NUMrealft(&mut d1, 1);
        NUMrealft(&mut d2, 1);
        d2[0] *= d1[0];
        if nfft > 1 { d2[1] *= d1[1] }
        for i in (2..nfft).step_by(2) {
            let (a, b, c, e) = (d1[i], d1[i + 1], d2[i], d2[i + 1]);
            if conj { d2[i] = fma(a, c, b * e); d2[i + 1] = fma(a, e, -(b * c)) } else { d2[i] = fma(a, c, -(b * e)); d2[i + 1] = fma(a, e, b * c) }
        }
        NUMrealft(&mut d2, -1);
        let a = him.z.row_mut(canal);
        if conj { a[..n1 - 1].copy_from_slice(&d2[nfft - (n1 - 1)..]); a[n1 - 1..].copy_from_slice(&d2[..n2]) } else { a.copy_from_slice(&d2[..n3]) }
        if fuera == kSounds_convolve_signalOutsideTimeDomain::SIMILAR {
            let edge = n1.min(n2);
            for i in 1..edge { let f = edge as f64 / i as f64; a[i - 1] *= f; a[n3 - i] *= f }
        }
    }
    let n = nfft as f64;
    match scaling {
        kSounds_convolve_scaling::INTEGRAL => multiplica(&mut him, me.dx / n),
        kSounds_convolve_scaling::SUM => multiplica(&mut him, 1.0 / n),
        kSounds_convolve_scaling::NORMALIZE => { let f = NUMnorm_MAT(&me.z, 2.0) * NUMnorm_MAT(&thee.z, 2.0); if f != 0.0 { multiplica(&mut him, 1.0 / n / f) } }
        _ => { let e = NUMextremum_e_MAT(&him.z)?; if e != 0.0 { multiplica(&mut him, 0.99 / e) } }
    }
    Ok(him)
}
pub fn Sounds_convolve(me: &Sound, thee: &Sound, scaling: kSounds_convolve_scaling, fuera: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    (|| {
        require(me.ny == 1 || thee.ny == 1 || me.ny == thee.ny, || "The numbers of channels of the two sounds have to be equal or 1.".into())?;
        require(me.dx == thee.dx, || "The sampling frequencies of the two sounds have to be equal.".into())?;
        let him = Sound_create(me.ny.max(thee.ny), me.xmin + thee.xmin, me.xmax + thee.xmax, me.nx + thee.nx - 1, me.dx, me.x1 + thee.x1);
        correla(me, thee, him, false, scaling, fuera)
    })().context(|| format!("{} & {}: not convolved.", messageName(me), messageName(thee)))
}
pub fn Sounds_crossCorrelate(me: &Sound, thee: &Sound, scaling: kSounds_convolve_scaling, fuera: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    (|| {
        require(me.ny == 1 || thee.ny == 1 || me.ny == thee.ny, || "The numbers of channels of the two sounds have to be equal or 1.".into())?;
        require(me.dx == thee.dx, || "The sampling frequencies of the two sounds have to be equal.".into())?;
        let my_xlast = fma((me.nx - 1) as f64, me.dx, me.x1);
        let him = Sound_create(me.ny.max(thee.ny), thee.xmin - me.xmax, thee.xmax - me.xmin, me.nx + thee.nx - 1, me.dx, thee.x1 - my_xlast);
        correla(me, thee, him, true, scaling, fuera)
    })().context(|| format!("{} & {}: not cross-correlated.", messageName(me), messageName(thee)))
}
// --- dwtools/Sound_extensions.cpp (David Weenink)
pub fn Sound_createGaussian(windowDuration: f64, samplingFrequency: f64) -> R<Sound> {
    let mut me = Sound_createSimple(1, windowDuration, samplingFrequency).context(|| "Sound not created from Gaussian function.".into())?;
    // windowShape_into_VEC parte de un vector a cero y lo rellena
    let w = me.z.row_mut(1);
    w.fill(1.0);
    windowShape_into_VEC(kSound_windowShape::GAUSSIAN_2, w);
    Ok(me)
}
pub fn Sounds_multiply(me: &mut Sound, thee: &Sound) { for (a, b) in me.z.row_mut(1).iter_mut().zip(thee.z.row(1)) { *a *= b } }
pub fn Sound_into_Sound(me: &Sound, to: &mut Sound, startTime: f64) -> R<()> {
    let index = Sampled_xToNearestIndex(me, startTime)?;
    let z = me.z.row(1);
    for (i, x) in to.z.row_mut(1).iter_mut().enumerate() { let j = index + i as integer; *x = if j < 1 || j > me.nx { 0.0 } else { z[j as usize - 1] } }
    Ok(())
}
// --- Intensity.cpp, Polygon.cpp y Pitch.cpp
pub fn Intensity_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64) -> Intensity {
    let mut me = Intensity::default();
    Matrix_init(&mut me, tmin, tmax, nt, dt, t1, 1.0, 1.0, 1, 1.0, 1.0);
    me
}
pub fn Polygon_create(numberOfPoints: integer) -> Polygon { Polygon { numberOfPoints, x: vec![0.0; numberOfPoints as usize], y: vec![0.0; numberOfPoints as usize], ..Default::default() } }
/// Pitch_getQuantile en Hz.
pub fn Pitch_getQuantile_Hz(me: &Pitch, mut tmin: f64, mut tmax: f64, quantile: f64) -> R<f64> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    if !Function_intersectRangeWithDomain(me, &mut tmin, &mut tmax) { return Ok(undefined) }
    let (_, a, b) = Sampled_getWindowSamples(me, tmin, tmax);
    let mut v: Vec<f64> = (a..=b).map(|i| Pitch_getValueInFrame(me, i)).filter(|x| isdefined(*x)).collect();
    if v.is_empty() { return Ok(undefined) }
    v.sort_by(f64::total_cmp);
    Ok(NUMquantile(&v, quantile))
}
/// `Sampled_getValueAtSample` en semitonos respecto a 100 Hz.
pub fn Pitch_semitonos_100(me: &Pitch, i: integer) -> f64 { let f = Pitch_getValueInFrame(me, i); if isundef(f) || f <= 0.0 { undefined } else { (12.0 / NUMln2) * log(f / 100.0) } }
