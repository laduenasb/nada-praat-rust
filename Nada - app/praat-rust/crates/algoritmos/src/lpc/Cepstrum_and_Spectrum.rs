// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Cepstrum_and_Spectrum.cpp (David Weenink 1994-2023).
use super::Cepstrum::Cepstrum_create;
use super::PowerCepstrum::PowerCepstrum_create;
use crate::comun::*;
use crate::fon::*;
use praat_numeros::*;
use praat_objetos::clases::{Cepstrum, PowerCepstrum, Sound, Spectrum};

fn logaritmo(me: &Spectrum) -> R<Sound> {
    let mut s = copia(me);
    for i in 1..=me.nx as usize {
        let (re, im) = (me.z[(1, i)], me.z[(2, i)]);
        s.z[(1, i)] = log(fma(re, re, im * im) + 1e-300);
        s.z[(2, i)] = 0.0;
    }
    Spectrum_to_Sound(&s)
}
pub fn Spectrum_to_PowerCepstrum(me: &Spectrum) -> R<PowerCepstrum> {
    let cepstrum = logaritmo(me).context(|| format!("{}: not converted to Sound.", messageName(me)))?;
    let mut thee = PowerCepstrum_create(0.5 / me.dx, me.nx);
    for i in 1..=me.nx as usize { let v = cepstrum.z[(1, i)]; thee.z[(1, i)] = v * v }
    Ok(thee)
}
pub fn PowerCepstrum_to_Spectrum(me: &PowerCepstrum, randomPhases: bool) -> R<Spectrum> {
    let mut him = Sound_createSimple(1, me.xmax, 1.0 / me.dx)?;
    let n = him.nx.min(me.nx) as usize;
    for i in 1..=n { him.z[(1, i)] = sqrt(me.z[(1, i)]) }
    let mean = NUMmean(him.z.row(1));
    him.z.row_mut(1).iter_mut().for_each(|x| *x -= mean);
    let mut thee = Sound_to_Spectrum(&him, true)?;
    for i in 1..=thee.nx as usize { thee.z[(1, i)] = exp(0.5 * thee.z[(1, i)] / thee.dx); thee.z[(2, i)] = 0.0; }
    if randomPhases {
        for i in 1..=thee.nx as usize {
            let phase = NUMrandomUniform(0.0, NUMpi);
            thee.z[(2, i)] = thee.z[(1, i)] * sin(phase);
            thee.z[(1, i)] *= cos(phase);
        }
    }
    Ok(thee)
}
pub fn Spectrum_to_Cepstrum(me: &Spectrum) -> R<Cepstrum> {
    let cepstrum = logaritmo(me).context(|| format!("{}: not converted to Sound.", messageName(me)))?;
    let mut thee = Cepstrum_create(0.5 / me.dx, me.nx);
    thee.z.row_mut(1).copy_from_slice(&cepstrum.z.row(1)[..me.nx as usize]);
    Ok(thee)
}
pub fn Cepstrum_to_Spectrum(me: &Cepstrum) -> R<Spectrum> {
    let mut c = copia(me);
    c.z.row_mut(1)[1..].iter_mut().for_each(|x| *x *= 2.0);
    let mut thee = Sound_to_Spectrum(&c, true)?;
    for i in 1..=thee.nx as usize { thee.z[(1, i)] = exp(0.5 * thee.z[(1, i)]); thee.z[(2, i)] = 0.0; }
    Ok(thee)
}
pub fn Spectrum_to_Cepstrum_hillenbrand(me: &Spectrum) -> R<Cepstrum> {
    require(me.x1 == 0.0, || format!("A Fourier-transformable Spectrum should have a first frequency of 0 Hz, not {} Hz.", d(me.x1)))
        .context(|| format!("{}: not converted to Sound.", messageName(me)))?;
    let numberOfSamples = (me.nx - 1) as f64;
    let mut thee = Cepstrum_create(0.5 / me.dx, me.nx);
    let mut amp: Vec<f64> = (1..=me.nx).map(|i| Spectrum_getValueAtSample(me, i, 0, 2)).collect();
    NUMfft_forward(&NUMFourierTable_create(me.nx), &mut amp);
    for (z, a) in thee.z.row_mut(1).iter_mut().zip(&amp) { let v = a / numberOfSamples; *z = v * v }
    Ok(thee)
}
