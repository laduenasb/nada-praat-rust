// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_and_Spectrum_dft.cpp (David Weenink 2021-2024).
use crate::comun::*;
use crate::fon::*;
use praat_objetos::clases::{Sound, Spectrum};

pub fn Sound_to_Spectrum_resampled(me: &Sound, interpolationDepth: integer) -> R<Spectrum> {
    let fftNumberOfSamples = Melder_iroundUpToPowerOfTwo(me.nx);
    if fftNumberOfSamples == me.nx { return Sound_to_Spectrum(me, true) }
    (|| {
        let samplingFrequency = 1.0 / me.dx;
        let df = samplingFrequency / me.nx as f64;
        let mut x = copia(me);
        x.xmin = 0.0;
        x.xmax = me.nx as f64 * me.dx;
        let y = Sound_resample(&x, fftNumberOfSamples as f64 * df, interpolationDepth)?;
        let extendido = Sound_to_Spectrum(&y, true)?;
        let n = me.nx / 2 + 1;
        let mut thee = Spectrum_create(0.5 * samplingFrequency, n);
        thee.dx = df;
        thee.z = columnas(&extendido.z, 1, n);
        if me.nx % 2 == 0 { thee.z[(2, n as usize)] = 0.0 }
        Ok(thee)
    })().context(|| format!("{}: could not convert to Spectrum by resampling.", messageName(me)))
}
pub fn Spectrum_to_Sound_resampled(me: &Spectrum, interpolationDepth: integer) -> R<Sound> {
    let fftNumberOfSamples = Melder_iroundUpToPowerOfTwo(me.nx - 1);
    if fftNumberOfSamples == me.nx - 1 { return Spectrum_to_Sound(me) }
    (|| {
        let mut e = Spectrum_create(me.xmax, fftNumberOfSamples + 1);
        for c in 1..=2 { e.z.row_mut(c)[..me.nx as usize].copy_from_slice(me.z.row(c)) }
        e.dx = me.dx;
        Sound_resample(&Spectrum_to_Sound(&e)?, iround(2.0 * me.xmax)? as f64, interpolationDepth)
    })().context(|| format!("{}: could not convert to Sound by resampling.", messageName(me)))
}
