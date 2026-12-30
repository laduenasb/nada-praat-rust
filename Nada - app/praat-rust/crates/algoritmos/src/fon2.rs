// SPDX-License-Identifier: GPL-3.0-or-later
//! Trozos de fon/ que hacen falta aquí (Paul Boersma 1992-2026): RealTier, picos de un Spectrum y VocalTract.
use crate::comun::*;
use crate::fon::*;
use praat_numeros::numcomplex::dcomplex;
use praat_numeros::*;
use praat_objetos::clases::{Ltas, RealPoint, RealTier, Sound, Spectrum, Vector, VocalTract};

pub fn RealTier_create(tmin: f64, tmax: f64) -> RealTier { let mut me = RealTier::default(); me.xmin = tmin; me.xmax = tmax; me }
pub fn RealTier_addPoint(me: &mut RealTier, t: f64, value: f64) {
    let mut p = RealPoint::default();
    p.number = t;
    p.value = value;
    me.points.add_to_sorted_set(p, |p| p.number);
}
pub fn RealTier_getValueAtTime(me: &RealTier, t: f64) -> f64 {
    let p = &me.points.at;
    let (Some(a), Some(z)) = (p.first(), p.last()) else { return undefined };
    if t <= a.number { return a.value }
    if t >= z.number { return z.value }
    let i = p.partition_point(|p| p.number <= t);
    let (l, r) = (&p[i - 1], &p[i]);
    if t == r.number { r.value } else if l.number == r.number { 0.5 * (l.value + r.value) } else { l.value + (t - l.number) * (r.value - l.value) / (r.number - l.number) }
}
pub fn Vector_to_RealTier_peaks(me: &Vector, channel: integer) -> RealTier {
    let mut thee = RealTier_create(me.xmin, me.xmax);
    let y = S1(me.z.row(channel as usize));
    for i in 2..me.nx {
        if y[i - 1] <= y[i] && y[i + 1] < y[i] {
            let (maximum, x) = Vector_getExtremumAndX(me, fma(i as f64 - 2.5, me.dx, me.x1), fma(i as f64 + 0.5, me.dx, me.x1), channel, kVector_peakInterpolation::PARABOLIC, true);
            RealTier_addPoint(&mut thee, x, maximum);
        }
    }
    thee
}
pub fn Spectrum_to_Ltas_1to1(me: &Spectrum) -> Ltas {
    let mut thee = Ltas::default();
    Matrix_init(&mut thee, me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, 1.0, 1, 1.0, 1.0);
    for i in 1..=me.nx { thee.z[(1, i as usize)] = Spectrum_getValueAtSample(me, i, 0, 2) }
    thee
}
/// Los puntos del SpectrumTier, como RealTier.
pub fn Spectrum_to_SpectrumTier_peaks(me: &Spectrum) -> RealTier { Vector_to_RealTier_peaks(&Spectrum_to_Ltas_1to1(me), 1) }

pub fn VocalTract_create(nx: integer, dx: f64) -> VocalTract {
    let mut me = VocalTract::default();
    Matrix_init(&mut me, 0.0, nx as f64 * dx, nx, dx, 0.5 * dx, 1.0, 1.0, 1, 1.0, 1.0);
    me
}
// melder/complex.h
fn cdiv(a: dcomplex, b: dcomplex) -> dcomplex {
    if fabs(b.re) >= fabs(b.im) {
        let r = b.im / b.re;
        let den = fma(r, b.im, b.re);
        dcomplex(fma(r, a.im, a.re) / den, fma(-r, a.re, a.im) / den)
    } else {
        let r = b.re / b.im;
        let den = fma(r, b.re, b.im);
        dcomplex(fma(a.re, r, a.im) / den, fma(a.im, r, -a.re) / den)
    }
}
fn cexp(z: dcomplex) -> dcomplex { let s = exp(z.re); dcomplex(s * cos(z.im), s * sin(z.im)) }
fn csqrt(z: dcomplex) -> dcomplex {
    if z.re == 0.0 && z.im == 0.0 { return dcomplex(0.0, 0.0) }
    let (x, y) = (fabs(z.re), fabs(z.im));
    let w = if x >= y { let r = y / x; sqrt(x) * sqrt(0.5 * (1.0 + sqrt(fma(r, r, 1.0)))) } else { let r = x / y; sqrt(y) * sqrt(0.5 * (r + sqrt(fma(r, r, 1.0)))) };
    if z.re >= 0.0 { dcomplex(w, z.im / (2.0 * w)) } else { let im = if z.im >= 0.0 { w } else { -w }; dcomplex(z.im / (2.0 * im), im) }
}
fn TUBE_transfer(area: S1, n: integer, sectionLength: f64, frequency: f64, glottalDamping: f64, hasRadiationDamping: bool, hasInternalDamping: bool) -> (f64, f64) {
    const cc: f64 = 353.0;
    const rho: f64 = 1.14;
    const mu: f64 = 1.86e-5;
    const lambda: f64 = 0.0055;
    const cp: f64 = 240.0;
    const eta: f64 = 1.4;
    let omega = 2.0 * NUMpi * frequency;
    let (mut re, mut im);
    let ka = omega * sqrt(area[n] / NUMpi) / cc;
    if hasInternalDamping {
        let bareResistance = sqrt(mu * rho / 2.0) * sqrt(omega);
        let bareConductance = (eta - 1.0) / (rho * cc * cc) * sqrt(lambda / (2.0 * cp * rho)) * sqrt(omega);
        let mut c = dcomplex(glottalDamping * area[1] / (rho * cc), 0.0);
        let mut d = dcomplex(1.0, 0.0);
        for section in 1..=n {
            let a = area[section];
            let perimeter = 2.0 * 2.0 * sqrt(NUMpi * a);
            let perimeter_by_a2 = perimeter / (a * a);
            let inertance = rho / a;
            let compliance = a / (rho * cc * cc);
            let cascade = dcomplex(perimeter_by_a2 * bareResistance, fma(omega, inertance, perimeter_by_a2 * bareResistance));
            let parallel = dcomplex(perimeter * bareConductance, omega * compliance);
            let gamma = csqrt(dcomplex_mul(cascade, parallel));
            let impedance = cdiv(gamma, parallel);
            let help = cexp(dcomplex(sectionLength * gamma.re, sectionLength * gamma.im));
            let help = dcomplex(0.5 * help.re, 0.5 * help.im);
            let help1 = cdiv(dcomplex(0.25, 0.0), help);
            let (sinhg, coshg) = (help - help1, help + help1);
            let nuevo = dcomplex_mul(c, coshg) + cdiv(dcomplex_mul(d, sinhg), impedance);
            d = dcomplex_mul(d, coshg) + dcomplex_mul(dcomplex_mul(impedance, c), sinhg);
            c = nuevo;
        }
        (re, im) = (d.re, d.im);
        if hasRadiationDamping {
            let z = rho * cc / area[n];
            let resistencia = z * ka * ka / 2.0;
            let reactancia = z * 8.0 * ka / 3.0 / NUMpi;
            re = fma(-c.im, reactancia, fma(c.re, resistencia, d.re));
            im = fma(c.re, reactancia, fma(c.im, resistencia, d.im));
        }
    } else {
        let angle = omega * sectionLength / cc;
        let (cosAngle, sinAngle) = (cos(angle), sin(angle));
        let (mut c_re, mut c_im) = (glottalDamping * cosAngle, sinAngle);
        re = cosAngle;
        im = glottalDamping * sinAngle;
        for section in 1..n {
            let k = area[section] / area[section + 1];
            let reDummy = fma(c_re * k, cosAngle, -(im * sinAngle));
            let imDummy = fma(c_im * k, cosAngle, re * sinAngle);
            re = fma(re, cosAngle, -(c_im * k * sinAngle));
            im = fma(im, cosAngle, c_re * k * sinAngle);
            c_re = reDummy;
            c_im = imDummy;
        }
        if hasRadiationDamping {
            let resistencia = ka * ka / 2.0;
            let reactancia = 8.0 * ka / 3.0 / NUMpi;
            re += fma(c_re, resistencia, -(c_im * reactancia));
            im += fma(c_re, reactancia, c_im * resistencia);
        }
    }
    let power = fma(re, re, im * im);
    if power != 0.0 { (re / power, im / power) } else { (re, im) }
}
pub fn VocalTract_to_Spectrum(me: &VocalTract, numberOfFrequencies: integer, maximumFrequency: f64, glottalDamping: f64, hasRadiationDamping: bool, hasInternalDamping: bool) -> Spectrum {
    let mut thee = Spectrum_create(maximumFrequency, numberOfFrequencies);
    for i in 1..=numberOfFrequencies {
        let (re, im) = TUBE_transfer(S1(me.z.row(1)), me.nx, me.dx, (i as f64 - 0.9999) * maximumFrequency / (numberOfFrequencies - 1) as f64, glottalDamping, hasRadiationDamping, hasInternalDamping);
        thee.z[(1, i as usize)] = re * 0.02;
        thee.z[(2, i as usize)] = im * 0.02;
    }
    thee
}
/// Sound_extractPart con ventana rectangular, anchura 1 y conservando los tiempos.
pub fn Sound_extractPart_rectangular(me: &Sound, mut tmin: f64, mut tmax: f64) -> R<Sound> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let (itmin, itmax) = (1 + iceiling((tmin - me.x1) / me.dx)?, 1 + ifloor((tmax - me.x1) / me.dx)?);
    require(itmax >= itmin, || "Extracted Sound would contain no samples.".into()).context(|| format!("{}: part not extracted.", messageName(me)))?;
    let mut thee = Sound_create(me.ny, tmin, tmax, itmax - itmin + 1, me.dx, praat_numeros::fma((itmin - 1) as f64, me.dx, me.x1));
    for c in 1..=me.ny as usize { for i in itmin.max(1)..=itmax.min(me.nx) { thee.z[(c, (i - itmin + 1) as usize)] = me.z[(c, i as usize)] } }
    Ok(thee)
}
