// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Spectrogram_extensions.cpp (David Weenink 2014-2024). Sin los dibujos.
use crate::comun::*;
use crate::dwtools::{CC::*, MFCC::MFCC_create};
use crate::fon::*;
use crate::fon3::Intensity_create;
use praat_numeros::*;
use praat_objetos::clases::{BandFilterSpectrogram, BarkSpectrogram, Intensity, Matrix, MelSpectrogram, Spectrogram, CC, MFCC};

const DBREF: f64 = 4e-10;
const DBFAC: f64 = 10.0;
/// `v_getValueAtSample`: unidad 0, potencia; otra, dB.
pub fn BandFilterSpectrogram_getValueAtSample(me: &BandFilterSpectrogram, iframe: integer, ifreq: integer, units: integer) -> f64 {
    let z = me.z[(ifreq as usize, iframe as usize)];
    if units == 0 { z } else if z > 0.0 { 10.0 * log10(z / 4e-10) } else { -300.0 }
}
pub fn Spectrogram_to_Matrix_dB(me: &Spectrogram, reference: f64, scaleFactor: f64, floor_dB: f64) -> R<Matrix> {
    let mut thee = comoMatrix(me);
    for x in &mut thee.z.cells {
        require(*x >= 0.0, || "Power in Spectrogram should be positive.".into()).context(|| "Matrix with dB values not created.".into())?;
        *x = max(floor_dB, scaleFactor * log10(*x / reference));
    }
    Ok(thee)
}
fn comoMatrix(me: &Matrix) -> Matrix {
    let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1);
    thee.z = me.z.clone();
    thee
}
pub fn BandFilterSpectrogram_into_CC(me: &BandFilterSpectrogram, thee: &mut CC, numberOfCoefficients: integer) {
    let cosinesTable = MATcosinesTable(me.ny);
    let n = numberOfCoefficients.min(me.ny - 1);
    for frame in 1..=me.nx {
        let x: Vec<f64> = (1..=me.ny).map(|i| BandFilterSpectrogram_getValueAtSample(me, frame, i, 1)).collect();
        let y = VECcosineTransform(&x, &cosinesTable);
        let f = &mut thee.frame[frame as usize - 1];
        CC_Frame_init(f, n);
        f.c.copy_from_slice(&y[1..=n as usize]);
        f.c0 = y[0];
    }
}
pub fn CC_into_BandFilterSpectrogram(me: &CC, thee: &mut BandFilterSpectrogram, first: integer, last: integer, use_c0: bool) {
    let nf = me.maximumNumberOfCoefficients + 1;
    let cosinesTable = MATcosinesTable(nf);
    for (k, f) in me.frame.iter().enumerate() {
        let iend = last.min(f.numberOfCoefficients);
        let mut x = vec![if use_c0 { f.c0 } else { 0.0 }];
        x.extend((1..nf).map(|i| if i < first || i > iend { 0.0 } else { f.c[i as usize - 1] }));
        for (i, y) in VECinverseCosineTransform(&x, &cosinesTable).iter().enumerate() { thee.z[(i + 1, k + 1)] = DBREF * pow(10.0, y / DBFAC) }
    }
}
pub fn MFCC_to_MelSpectrogram(me: &MFCC, mut first: integer, mut last: integer, c0: bool) -> MelSpectrogram {
    let m = me.maximumNumberOfCoefficients;
    if first == 0 && last == 0 { first = 1; last = m }
    first = first.max(1);
    last = last.min(m);
    if first > last { first = 1; last = m }
    let df = (me.fmax - me.fmin) / (m + 1 + 1) as f64;
    let mut thee = MelSpectrogram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.fmin, me.fmax, m + 1, df, df);
    CC_into_BandFilterSpectrogram(me, &mut thee, first, last, c0);
    thee
}
pub fn MelSpectrogram_to_MFCC(me: &MelSpectrogram, mut numberOfCoefficients: integer) -> MFCC {
    if numberOfCoefficients <= 0 || numberOfCoefficients > me.ny - 1 { numberOfCoefficients = me.ny - 1 }
    let mut thee = MFCC_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ny - 1, me.ymin, me.ymax);
    BandFilterSpectrogram_into_CC(me, &mut thee, numberOfCoefficients);
    thee
}
pub fn BarkSpectrogram_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, fmin: f64, fmax: f64, nf: integer, df: f64, f1: f64) -> BarkSpectrogram {
    let mut me = BarkSpectrogram::default();
    Matrix_init(&mut me, tmin, tmax, nt, dt, t1, fmin, fmax, nf, df, f1);
    me
}
pub fn MelSpectrogram_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, fmin: f64, fmax: f64, nf: integer, df: f64, f1: f64) -> MelSpectrogram {
    let mut me = MelSpectrogram::default();
    Matrix_init(&mut me, tmin, tmax, nt, dt, t1, fmin, fmax, nf, df, f1);
    me
}
pub fn BandFilterSpectrogram_to_Matrix(me: &BandFilterSpectrogram, to_dB: bool) -> Matrix {
    let mut thee = comoMatrix(me);
    for i in 1..=me.ny { for j in 1..=me.nx { thee.z[(i as usize, j as usize)] = BandFilterSpectrogram_getValueAtSample(me, j, i, to_dB as integer) } }
    thee
}
pub fn Matrix_to_BarkSpectrogram(me: &Matrix) -> BarkSpectrogram { let mut thee = BarkSpectrogram::default(); *thee = BandFilterSpectrogram { base: comoMatrix(me) }; thee }
pub fn Matrix_to_MelSpectrogram(me: &Matrix) -> MelSpectrogram { let mut thee = MelSpectrogram::default(); *thee = BandFilterSpectrogram { base: comoMatrix(me) }; thee }
fn potencia_dB(me: &BandFilterSpectrogram, j: usize) -> f64 {
    let mut p = Largo::from(0.0);
    for i in 1..=me.ny as usize { p += Largo::from(me.z[(i, j)]) }
    log10(p.f64() / DBREF)
}
pub fn BandFilterSpectrogram_to_Intensity(me: &BandFilterSpectrogram) -> Intensity {
    let mut thee = Intensity_create(me.xmin, me.xmax, me.nx, me.dx, me.x1);
    for j in 1..=me.nx as usize { thee.z[(1, j)] = DBFAC * potencia_dB(me, j) }
    thee
}
pub fn BandFilterSpectrogram_equalizeIntensities(me: &mut BandFilterSpectrogram, intensity_db: f64) {
    for j in 1..=me.nx as usize {
        let factor = pow(10.0, fma(-DBFAC, potencia_dB(me, j), intensity_db) / 10.0);
        for i in 1..=me.ny as usize { me.z[(i, j)] *= factor }
    }
}
/// Como en el original, la primera fila del espectrograma de entrada queda machacada.
pub fn Spectrogram_getLongtermSpectralFlatness(me: &mut Spectrogram, longtimeWindow: f64, shorttimeWindow: f64, fmin: f64, fmax: f64) -> R<Matrix> {
    let s = messageName(me);
    (|| {
        let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 0.5, 1.5, 1, 1.0, 1.0);
        let corta = ifloor(shorttimeWindow / me.dx)?;
        let larga = iround(longtimeWindow / me.dx)?;
        let medio = 0.5 * shorttimeWindow;
        let (de, a) = (ifloor(fmin / me.dy)?.max(1), ifloor(fmax / me.dy)?.min(me.ny));
        require(de < a, || "The low frequency threshold should be smaller than the high frequency threshold.".into())?;
        for f in de as usize..=a as usize {
            for i in 1..=me.nx {
                me.z[(1, i as usize)] = if corta > 1 {
                    let xmid = Sampled_indexToX(me, i);
                    Sampled_getMean(me, xmid - medio, xmid + medio, &|k| me.z[(f, k as usize)], true)?
                } else { me.z[(f, i as usize)] };
            }
            for i in 1..=me.nx {
                let (mut geo, mut ari, mut n) = (Largo::from(0.0), Largo::from(0.0), 0);
                for k in (i - larga + 1).max(1)..=i {
                    let x = me.z[(1, k as usize)];
                    if x > 0.0 { geo += Largo::from(log10(x)); ari += Largo::from(x); n += 1 }
                }
                if n > 0 { geo /= Largo::from(n as f64); ari /= Largo::from(n as f64) }
                thee.z[(1, i as usize)] += if ari.f64() <= 0.0 { 0.0 } else { (geo - Largo::from(log10(ari.f64()))).f64() };
            }
        }
        Ok(thee)
    })().context(|| format!("{s}: cannot determine long term spectral flatness."))
}

/// v_frequencyToHertz de cada clase (Bark y Mel convierten; las demás ya van en hercios). Ninguna orden la llama en Praat.
pub fn BandFilterSpectrogram_getFrequencyInHertz(me: &dyn praat_objetos::thing::Data, f: f64) -> f64 {
    let a = me.as_any();
    if a.is::<BarkSpectrogram>() { NUMbarkToHertz(f) } else if a.is::<MelSpectrogram>() { NUMmelToHertz2(f) } else { f }
}

#[cfg(test)]
mod pruebas_sin_llamada {
    use super::*;
    #[test]
    fn frecuencia_en_hercios() {
        // 2595 mel = 700 (10 - 1) Hz
        assert!((BandFilterSpectrogram_getFrequencyInHertz(&MelSpectrogram::default(), 2595.0) - 6300.0).abs() < 1e-9);
        assert_eq!(BandFilterSpectrogram_getFrequencyInHertz(&Spectrogram::default(), 123.0), 123.0);
    }
}
