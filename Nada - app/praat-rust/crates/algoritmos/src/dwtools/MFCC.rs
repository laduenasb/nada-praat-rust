// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/MFCC.cpp y Sound_to_MFCC.cpp (David Weenink 1993-2023).
use crate::comun::*;
use crate::dwtools::{CC::*, Sound_and_Spectrogram_extensions::Sound_to_MelSpectrogram, Spectrogram_extensions::*};
use crate::fon::*;
use crate::fon3::*;
use crate::stat::*;
use praat_numeros::*;
use praat_objetos::clases::{CC_Frame, Matrix, Sound, TableOfReal, MFCC};
use praat_objetos::enums::{kSounds_convolve_scaling, kSounds_convolve_signalOutsideTimeDomain};

pub fn MFCC_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, maximumNumberOfCoefficients: integer, fmin_mel: f64, fmax_mel: f64) -> MFCC {
    let mut me = MFCC::default();
    CC_init(&mut me, tmin, tmax, nt, dt, t1, maximumNumberOfCoefficients, fmin_mel, fmax_mel);
    me
}
pub fn Sound_to_MFCC(me: &Sound, numberOfCoefficients: integer, analysisWidth: f64, dt: f64, f1_mel: f64, fmax_mel: f64, df_mel: f64) -> R<MFCC> {
    (|| Ok(MelSpectrogram_to_MFCC(&Sound_to_MelSpectrogram(me, analysisWidth, dt, f1_mel, fmax_mel, df_mel)?, numberOfCoefficients)))().context(|| format!("{}: no MFCC created.", messageName(me)))
}
/// `lifter / 2` es división entera, como en el original.
pub fn MFCC_lifter(me: &mut MFCC, lifter: integer) {
    let c: Vec<f64> = (1..=me.maximumNumberOfCoefficients).map(|i| fma((lifter / 2) as f64, sin(NUMpi * i as f64 / lifter as f64), 1.0)).collect();
    for f in &mut me.frame { for (x, k) in f.c.iter_mut().zip(&c) { *x *= k } }
}
pub fn MFCC_to_TableOfReal(me: &MFCC, includeC0: bool) -> R<TableOfReal> {
    let offset = usize::from(includeC0);
    let nc = me.maximumNumberOfCoefficients + offset as integer;
    let mut thee = TableOfReal_create(me.nx, nc).context(|| format!("{}: not converted to TabelOfReal.", messageName(me)))?;
    for i in 1..=nc { TableOfReal_setColumnLabel(&mut thee, i, Some(&format!("c{}", i - offset as integer))) }
    for (i, f) in me.frame.iter().enumerate() {
        for (j, c) in f.c.iter().enumerate() { thee.data[(i + 1, j + 1 + offset)] = *c }
        if includeC0 { thee.data[(i + 1, 1)] = f.c0 }
    }
    Ok(thee)
}
pub fn MFCC_to_Sound(me: &MFCC) -> R<Sound> {
    let n = me.frame[0].c.len();
    let mut thee = Sound_create(n as integer, me.xmin, me.xmax, me.nx, me.dx, me.x1);
    for (i, f) in me.frame.iter().enumerate() {
        if f.c.len() != n { return throw(format!("MFCC_to_Sound: {} {n}", f.c.len())) }   // Praat se detiene aquí
        for (j, c) in f.c.iter().enumerate() { thee.z[(j + 1, i + 1)] = *c }
    }
    Ok(thee)
}
fn checkMFCCpair(me: &MFCC, thee: &MFCC) -> R<()> {
    require(me.dx == thee.dx, || "The samplings of the two MFCC's should be equal.".into())?;
    require(me.maximumNumberOfCoefficients == thee.maximumNumberOfCoefficients, || "The maximum number of coefficients in the two MFCC's should be equal.".into())?;
    require(me.frame[0].c.len() == thee.frame[0].c.len(), || "The number of coefficients in the two MFCC's should be equal.".into())
}
pub fn MFCCs_crossCorrelate(me: &MFCC, thee: &MFCC, scaling: kSounds_convolve_scaling, fuera: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    (|| { checkMFCCpair(me, thee)?; Sounds_crossCorrelate(&MFCC_to_Sound(me)?, &MFCC_to_Sound(thee)?, scaling, fuera) })().context(|| format!("No cross-correlation between {} and {} calculated.", messageName(me), messageName(thee)))
}
pub fn MFCCs_convolve(me: &MFCC, thee: &MFCC, scaling: kSounds_convolve_scaling, fuera: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    (|| { checkMFCCpair(me, thee)?; Sounds_convolve(&MFCC_to_Sound(me)?, &MFCC_to_Sound(thee)?, scaling, fuera) })().context(|| format!("{} and {} not convolved.", messageName(me), messageName(thee)))
}
fn CC_Frames_distance(me: &CC_Frame, thee: &CC_Frame, includeEnergy: bool) -> f64 {
    let mut dist = 0.0;
    if includeEnergy { let d0 = me.c0 - thee.c0; dist = fma(d0, d0, dist) }
    for (a, b) in me.c.iter().zip(&thee.c) { let di = a - b; dist = fma(di, di, dist) }
    sqrt(dist)
}
/// Praat usa el índice del desplazamiento `j` también como número de coeficiente; se conserva.
/// Si la ventana llega a más cuadros que coeficientes hay, Praat lee fuera de la memoria; aquí es un error.
pub fn MFCC_to_Matrix_features(me: &MFCC, windowLength: f64, includeEnergy: bool) -> R<Matrix> {
    (|| {
        let nw = ifloor(windowLength / me.dx / 2.0)?;
        let him = MFCC_to_MelSpectrogram(me, 0, 0, true);
        let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, 4.0, 4, 1.0, 1.0);
        for iframe in 2..me.nx {
            let c = |i: integer| &me.frame[i as usize - 1];
            let nwi = (if iframe > nw { nw } else { iframe - 1 }).min(me.nx - iframe);
            let numer = Largo::from(2.0 * (1..=nwi).fold(0.0, |s, j| fma(j as f64, j as f64, s)));
            let mut dsq = 0.0;
            let mut pendiente = |f: &dyn Fn(integer) -> R<f64>| -> R<()> {
                let mut s = Largo::from(0.0);
                for j in 1..=nwi { s += Largo::from(j as f64 * f(j)?) }
                s /= numer;
                dsq = (Largo::from(dsq) + s * s).f64();
                Ok(())
            };
            if includeEnergy { pendiente(&|j| Ok(c(iframe + j).c0 - c(iframe - j).c0))? }
            for _ in 1..=me.maximumNumberOfCoefficients {
                pendiente(&|j| {
                    let (a, b) = (c(iframe + j).c.get(j as usize - 1), c(iframe - j).c.get(j as usize - 1));
                    match (a, b) { (Some(a), Some(b)) => Ok(a - b), _ => throw("The window is longer than the number of coefficients.") }
                })?
            }
            let k = iframe as usize;
            thee.z[(1, k)] = dsq;
            thee.z[(2, k)] = (CC_Frames_distance(c(iframe), c(iframe - 1), includeEnergy) + CC_Frames_distance(c(iframe), c(iframe + 1), includeEnergy)) / 2.0;
            let (mut msm, mut sm) = (Largo::from(0.0), Largo::from(0.0));
            for j in 1..=him.ny as usize { let z = him.z[(j, k)]; sm += Largo::from(z); msm += Largo::from(j as f64 * z) }
            thee.z[(3, k)] = if sm.f64() == 0.0 { 0.0 } else { (msm / sm).f64() };
        }
        Ok(thee)
    })().context(|| format!("{}: no features calculated.", messageName(me)))
}
