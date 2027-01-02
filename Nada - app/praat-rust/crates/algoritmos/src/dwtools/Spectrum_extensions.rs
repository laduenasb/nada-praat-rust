// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Spectrum_extensions.cpp (David Weenink 1993-2024; el desenrollado de la fase es el de J. Tribolet 1977).
use crate::comun::*;
use crate::fon::*;
use praat_numeros::*;
use praat_objetos::clases::{Matrix, Spectrum};

const THLCON: f64 = 0.5;
const THLINC: f64 = 1.5;
const EXP2: i32 = 12;
fn PPVPHA(x: f64, y: f64, giro: bool) -> f64 { if giro { atan2(-y, -x) } else { atan2(y, x) } }
fn PHADVT(xr: f64, xi: f64, yr: f64, yi: f64, xa: f64) -> f64 { if xa > 0.0 { fma(xr, yr, xi * yi) / xa } else { 0.0 } }
struct tribolet_struct<'a> { ddf: f64, dvtmn2: f64, x: &'a [f64], l: integer, count: integer, reverse_sign: bool }
fn getSpectralValues(tbs: &mut tribolet_struct, freq_rad: f64) -> (f64, f64, f64, f64) {
    let (cosf, sinf) = (cos(freq_rad), sin(freq_rad));
    let mut a = 2.0 * cosf;
    let (mut u1, mut u2, mut w1, mut w2) = (0.0, 0.0, 0.0, 0.0);
    for (j, &xj) in tbs.x.iter().enumerate() {
        let u0 = fma(a, u1, xj) - u2;
        let w0 = fma(j as f64, xj, a * w1) - w2;
        u2 = u1; u1 = u0; w2 = w1; w1 = w0;
    }
    // Praat machaca aquí u1 y u2 con el coseno y el seno antes de usarlos: es su cálculo, tal cual.
    a = freq_rad * (tbs.x.len() as integer - 1) as f64;
    u1 = cos(a);
    u2 = -sin(a);
    a = fma(-u2, cosf, u1);
    let mut b = u2 * sinf;
    let (xr, xi) = (fma(u1, a, -(u2 * b)), fma(u2, a, u1 * b));
    a = fma(-w2, cosf, w1);
    b = w2 * sinf;
    tbs.count += 1;
    (xr, xi, fma(u1, a, -(u2 * b)), fma(u2, a, u1 * b))
}
fn phase_check(pv: f64, phase: &mut f64, thlcon: f64) -> R<bool> {
    let a0 = (*phase - pv) / NUM2pi;
    let k = ifloor(a0)?;
    let a1 = fma(k as f64, NUM2pi, pv);
    let a2 = a1 + if a0 < 0.0 { -NUM2pi } else { NUM2pi };
    let (a3, a4) = (fabs(a1 - *phase), fabs(a2 - *phase));
    if a3 > thlcon && a4 > thlcon { return Ok(false) }
    *phase = if a3 > a4 { a2 } else { a1 };
    Ok(true)
}
fn phase_unwrap(tbs: &mut tribolet_struct, pfreq: f64, ppv: f64, pdvt: f64, pphase: &mut f64, ppdvt: &mut f64) -> R<f64> {
    let mut pila = vec![(tbs.l + 1, ppv, pdvt)];
    let (mut pindex, mut phase) = (1, 0.0);
    loop {
        let (sindex, sppv, sdvt) = pila[pila.len() - 1];
        let delta = 0.5 * tbs.ddf * (sindex - pindex) as f64;
        let phase_inc = delta * (*ppdvt + sdvt);
        if !(fabs(fma(-delta, tbs.dvtmn2, phase_inc)) > THLINC) {
            phase = *pphase + phase_inc;
            if phase_check(sppv, &mut phase, THLCON)? && !(fabs(phase - *pphase) > NUMpi) {
                if pila.len() == 1 { return Ok(phase) }
                pindex = sindex;
                *pphase = phase;
                *ppdvt = sdvt;
                pila.pop();
                continue;
            }
        }
        if sindex - pindex <= 1 { return Ok(phase) }
        let k = (sindex + pindex) / 2;
        let (xr, xi, nxr, nxi) = getSpectralValues(tbs, fma((k - 1) as f64, tbs.ddf, pfreq));
        let xmsq = fma(xr, xr, xi * xi);
        pila.push((k, PPVPHA(xr, xi, tbs.reverse_sign), PHADVT(xr, xi, nxr, nxi, xmsq)));
    }
}
/// Praat escribe además en Info el número de valores calculados e iphase: se devuelven aparte.
pub fn Spectrum_unwrap(me: &Spectrum) -> R<(Matrix, integer, integer)> {
    (|| {
        let nfft = 2 * Melder_iroundUpToPowerOfTwo(me.nx - 1).max(2);
        require(nfft / 2 == me.nx - 1, || "Dimension of Spectrum should be a power of 2 - 1.".into())?;
        let x = Spectrum_to_Sound(me)?;
        let mut nx = copia(&x);
        for (i, v) in nx.z.row_mut(1).iter_mut().enumerate() { *v *= i as f64 }
        let mut snx = Sound_to_Spectrum(&nx, true)?;
        let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, 2.0, 2, 1.0, 1.0);
        let l = 1 << EXP2;
        let mut tbs = tribolet_struct { ddf: NUM2pi / (l * nfft) as f64, dvtmn2: 0.0, x: x.z.row(1), l, count: 0, reverse_sign: me.z[(1, 1)] < 0.0 };
        let n = me.nx as usize;
        for i in 1..=n {
            let (xr, xi, nxr, nxi) = (me.z[(1, i)], me.z[(2, i)], snx.z[(1, i)], snx.z[(2, i)]);
            let xmsq = fma(xr, xr, xi * xi);
            let pdvt = PHADVT(xr, xi, nxr, nxi, xmsq);
            thee.z[(1, i)] = xmsq;
            snx.z[(2, i)] = pdvt;
            tbs.dvtmn2 += pdvt;
        }
        tbs.dvtmn2 = (fma(2.0, tbs.dvtmn2, -snx.z[(2, 1)]) - snx.z[(2, n)]) / (n - 1) as f64;
        let _progreso = praat_melder::progreso::Progreso::nuevo("Spectrum: Unwrap phase...")?;
        let (mut pphase, mut phase, mut ppdvt) = (0.0, 0.0, snx.z[(2, 1)]);
        thee.z[(2, 1)] = PPVPHA(me.z[(1, 1)], me.z[(2, 1)], tbs.reverse_sign);
        for i in 2..=n {
            let pfreq = NUM2pi * (i - 1) as f64 / nfft as f64;
            let pdvt = snx.z[(2, i)];
            let ppv = PPVPHA(me.z[(1, i)], me.z[(2, i)], tbs.reverse_sign);
            phase = phase_unwrap(&mut tbs, pfreq, ppv, pdvt, &mut pphase, &mut ppdvt)?;
            ppdvt = pdvt;
            pphase = phase;
            thee.z[(2, i)] = phase;
            praat_melder::progreso::avisa(i as f64 / n as f64, &format!("{i} unwrapped phases from {n}."))?;
        }
        let iphase = ifloor(phase / NUMpi + 0.1)?;
        phase /= (n - 1) as f64;
        for i in 2..=n { thee.z[(2, i)] = fma(-phase, (i - 1) as f64, thee.z[(2, i)]) }
        Ok((thee, tbs.count, iphase))
    })().context(|| format!("{}: not unwrapped.", messageName(me)))
}
pub fn Spectra_multiply(me: &Spectrum, thee: &Spectrum) -> R<Spectrum> {
    require(me.nx == thee.nx && me.x1 == thee.x1 && me.xmax == thee.xmax && me.dx == thee.dx, || "Dimensions of both spectra should be the same.".into()).context(|| format!("{}: not multiplied.", messageName(me)))?;
    let mut him = copia(me);
    for i in 1..=me.nx as usize {
        let (a, b, c, e) = (me.z[(1, i)], me.z[(2, i)], thee.z[(1, i)], thee.z[(2, i)]);
        him.z[(1, i)] = fma(a, c, -(b * e));
        him.z[(2, i)] = fma(a, e, b * c);
    }
    Ok(him)
}
pub fn Spectrum_shiftPhaseBy90Degrees(me: &mut Spectrum) { for i in 2..me.nx as usize { let (a, b) = (me.z[(1, i)], me.z[(2, i)]); me.z[(1, i)] = -b; me.z[(2, i)] = a } }
pub fn Spectrum_unshiftPhaseBy90Degrees(me: &mut Spectrum) { for i in 2..me.nx as usize { let (a, b) = (me.z[(1, i)], me.z[(2, i)]); me.z[(1, i)] = b; me.z[(2, i)] = -a } }
pub fn Spectrum_conjugate(me: &mut Spectrum) { for x in me.z.row_mut(2) { *x = -*x } }
/// Remuestrea el espectro como si fuera un sonido de dos canales, tal cual Praat.
pub fn Spectrum_resample(me: &Spectrum, numberOfFrequencies: integer) -> R<Spectrum> {
    (|| {
        let newSamplingFrequency = (1.0 / me.dx) * numberOfFrequencies as f64 / me.nx as f64;
        let mut x = Sound_create(2, me.xmin, me.xmax, me.nx, me.dx, me.x1);
        x.z = me.z.clone();
        let thee = Sound_resample(&x, newSamplingFrequency, 50)?;
        let mut him = Spectrum_create(me.xmax, numberOfFrequencies);
        // Praat se detiene en una comprobación interna.
        require(thee.nx == numberOfFrequencies, || format!("The resampled spectrum has {} frequencies instead of {numberOfFrequencies}.", thee.nx))?;
        him.z = thee.z.clone();
        Ok(him)
    })().context(|| format!("{}: not resampled.", messageName(me)))
}
pub fn Spectrum_shiftFrequencies(me: &Spectrum, shiftBy: f64, newMaximumFrequency: f64, interpolationDepth: integer) -> R<Spectrum> {
    let (mut xmax, mut n) = (me.xmax, me.nx);
    if newMaximumFrequency != 0.0 { n = ifloor(newMaximumFrequency / me.dx)? + 1; xmax = newMaximumFrequency }
    let mut thee = Spectrum_create(xmax, n);
    let (x1, dx) = (thee.x1, thee.dx);
    for i in 1..=n as usize {
        let myf = fma((i - 1) as f64, dx, x1) - shiftBy;
        if myf >= me.xmin && myf <= me.xmax {
            let index = Sampled_xToIndex(me, myf);
            for c in 1..=2 { thee.z[(c, i)] = NUM_interpolate_sinc(me.z.row(c), index, interpolationDepth) }
        }
    }
    for i in [1, n as usize] { thee.z[(1, i)] = hypot(thee.z[(1, i)], thee.z[(2, i)]); thee.z[(2, i)] = 0.0 }
    Ok(thee)
}
pub fn Spectrum_compressFrequencyDomain(me: &Spectrum, fmax: f64, interpolationDepth: integer, freqscale: integer, method: integer) -> R<Spectrum> {
    let fdomain = me.xmax - me.xmin;
    let factor = fdomain / fmax;
    let n = ifloor(me.nx as f64 / factor)?;
    require(n >= 1, || "Maximum frequency too low.".into())?;   // Praat escribe fuera de la matriz
    let mut thee = Spectrum_create(me.xmax / factor, n);
    for c in 1..=2 { thee.z[(c, 1)] = me.z[(c, 1)] }
    let df = if freqscale == 1 { factor * me.dx } else { log10(fdomain) / (n - 1) as f64 };
    for i in 2..=n as usize {
        let f = me.xmin + if freqscale == 1 { (i - 1) as f64 * df } else { pow(10.0, (i - 1) as f64 * df) };
        let index = (f - me.x1) / me.dx + 1.0;
        if index > me.nx as f64 { break }
        for c in 1..=2 { thee.z[(c, i)] = if method == 1 { NUM_interpolate_sinc(me.z.row(c), index, interpolationDepth) } else { undefined } }
    }
    Ok(thee)
}

/// Nadie la llama en Praat. `shiftBy` se supone no negativo.
pub fn Spectrum_shiftFrequencies2(me: &Spectrum, shiftBy: f64, changeMaximumFrequency: bool) -> R<Spectrum> {
    let (mut xmax, mut n) = (me.xmax, me.nx);
    if changeMaximumFrequency {
        xmax += shiftBy;
        n = (n as f64 + (xmax - me.xmax) / me.dx) as integer;
    }
    let mut thee = Spectrum_create(xmax, n);
    let (x1, dx) = (thee.x1, thee.dx);
    for i in 1..=n as usize {
        let myf = fma((i - 1) as f64, dx, x1) - shiftBy;
        if myf >= me.xmin && myf <= me.xmax {
            let index = Sampled_xToIndex(me, myf);
            for c in 1..=2 { thee.z[(c, i)] = NUM_interpolate_sinc(me.z.row(c), index, 50) }
        }
    }
    Ok(thee)
}

#[cfg(test)]
mod pruebas_sin_llamada {
    use super::*;
    #[test]
    fn desplaza_sin_cambiar_el_maximo() {
        let mut s = Spectrum_create(400.0, 5);
        for (i, x) in [1.0, 2.0, 3.0, 4.0, 5.0].iter().enumerate() { s.z[(1, i + 1)] = *x }
        // Desplazar un paso entero: cada casilla toma la anterior; la primera queda vacía.
        let t = Spectrum_shiftFrequencies2(&s, 100.0, false).unwrap();
        assert_eq!(t.z.row(1), &[0.0, 1.0, 2.0, 3.0, 4.0]);
        assert_eq!(Spectrum_shiftFrequencies2(&s, 100.0, true).unwrap().nx, 6);
    }
}
