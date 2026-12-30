// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/AnalyticSound.cpp y Spectrum_and_AnalyticSound.cpp (David Weenink 2021-2023).
use super::Spectrum_extensions::*;
use crate::comun::*;
use crate::fon::*;
use crate::fon3::Intensity_create;
use praat_numeros::*;
use praat_objetos::clases::{AnalyticSound, Intensity, Sound, Spectrum};

pub fn AnalyticSound_create(xmin: f64, xmax: f64, nx: integer, dx: f64, x1: f64) -> AnalyticSound {
    let mut me = AnalyticSound::default();
    Matrix_init(&mut me, xmin, xmax, nx, dx, x1, 1.0, 2.0, 2, 1.0, 1.0);
    me
}
pub fn Sound_to_AnalyticSound(me: &Sound) -> R<AnalyticSound> {
    let mut thee = AnalyticSound_create(me.xmin, me.xmax, me.nx, me.dx, me.x1);
    Sound_into_AnalyticSound(me, &mut thee).context(|| format!("{}: could not create AnalyticSound.", messageName(me)))?;
    Ok(thee)
}
pub fn Sound_into_AnalyticSound(me: &Sound, thee: &mut AnalyticSound) -> R<()> {
    let nx = me.nx.min(thee.nx) as usize;
    let mut spectrum = Sound_to_Spectrum(me, false)?;
    Spectrum_shiftPhaseBy90Degrees(&mut spectrum);
    let hilbert = Spectrum_to_Sound(&spectrum)?;
    thee.z.row_mut(1)[..nx].copy_from_slice(&me.z.row(1)[..nx]);
    thee.z.row_mut(2)[..nx].copy_from_slice(&hilbert.z.row(1)[..nx]);
    Ok(())
}
pub fn AnalyticSound_to_Sound(me: &AnalyticSound) -> R<Sound> {
    let mut thee = Sound_create(me.ny, me.xmin, me.xmax, me.nx, me.dx, me.x1);
    thee.z = me.z.clone();
    Ok(thee)
}
pub fn AnalyticSound_to_Intensity(me: &AnalyticSound) -> R<Intensity> {
    let mut thee = Intensity_create(me.xmin, me.xmax, me.nx, me.dx, me.x1);
    for i in 1..=me.nx as usize {
        let (a, b) = (me.z[(1, i)], me.z[(2, i)]);
        let v = (a * a + b * b).sqrt();
        thee.z[(1, i)] = 10.0 * log10(max(v * v / 4.0e-10, 1e-30));
    }
    Ok(thee)
}
pub fn Spectrum_to_AnalyticSound(me: &mut Spectrum) -> R<AnalyticSound> {
    (|| {
        let him = Spectrum_to_Sound(me)?;
        let mut thee = AnalyticSound_create(him.xmin, him.xmax, him.nx, him.dx, him.x1);
        thee.z.row_mut(1).copy_from_slice(him.z.row(1));
        Spectrum_shiftPhaseBy90Degrees(me);
        let him = Spectrum_to_Sound(me)?;
        thee.z.row_mut(2).copy_from_slice(him.z.row(1));
        Spectrum_unshiftPhaseBy90Degrees(me);
        Ok(thee)
    })().context(|| format!("{}: could not create AnalyticSound.", messageName(me)))
}
pub fn Spectrum_to_AnalyticSound_demodulateBand(me: &Spectrum, startSample: integer, endSample: integer, approximateOverSampling: f64, window: &[f64]) -> R<AnalyticSound> {
    (|| {
        let (start, end) = (startSample.max(1), endSample.min(me.nx));
        require(start < end, || "The start spectral sample should lie before the end spectral sample.".into())?;
        let extra = if start > 1 { 1 } else { 0 };   // el primer valor no puede ser imaginario
        let n = end - start + 1;
        require(window.len() as integer <= n, || "The window size should not exceed the number of selected spectral values.".into())?;
        let enBanda = extra + if approximateOverSampling <= 1.0 { n } else { iceiling(approximateOverSampling * n as f64)? };
        let nfft = Melder_iroundUpToPowerOfTwo(enBanda);
        let mut demod = Spectrum_create(me.dx * nfft as f64, nfft + 1);
        let w1 = if start == 1 { n - window.len() as integer + 1 } else { 2 };
        for f in 1..=2 {
            let r = demod.z.row_mut(f);
            r[extra as usize..(n + extra) as usize].copy_from_slice(&me.z.row(f)[start as usize - 1..end as usize]);
            for (x, w) in r[w1 as usize - 1..].iter_mut().zip(window) { *x *= w }
        }
        Spectrum_to_AnalyticSound(&mut demod)
    })().context(|| format!("{}: could not create AnalyticSound.", messageName(me)))
}
