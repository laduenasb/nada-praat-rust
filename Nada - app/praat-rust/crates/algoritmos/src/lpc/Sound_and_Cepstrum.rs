// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Sound_and_Cepstrum.cpp (David Weenink 1994-2020).
use super::Cepstrum::Cepstrum_create;
use super::Cepstrum_and_Spectrum::{Cepstrum_to_Spectrum, Spectrum_to_Cepstrum};
use crate::comun::*;
use crate::fon::*;
use praat_numeros::*;
use praat_objetos::clases::{Cepstrum, Sound};

/// En Praat, el relleno detrás del sonido queda sin inicializar; aquí es cero.
pub fn Sound_to_Cepstrum_bw(me: &Sound) -> R<Cepstrum> {
    let nfft = Melder_iroundUpToPowerOfTwo(me.nx).max(2);
    let qmax = (me.xmax - me.xmin) * nfft as f64 / me.nx as f64;
    let mut thee = Cepstrum_create(qmax, nfft);
    let mut x = me.z.row(1).to_vec();
    let mut nx: Vec<f64> = x.iter().enumerate().map(|(i, x)| i as f64 * x).collect();
    x.resize(nfft as usize, 0.0);
    nx.resize(nfft as usize, 0.0);
    NUMforwardRealFastFourierTransform(&mut x);
    NUMforwardRealFastFourierTransform(&mut nx);
    let mut lnxa = 0.0;
    for i in 0..2 { if x[i] != 0.0 { lnxa = 2.0 * log(fabs(x[i])); x[i] = nx[i] / x[i] } }
    for i in (2..nfft as usize - 1).step_by(2) {
        let (xr, nxr, xi, nxi) = (x[i], nx[i], x[i + 1], nx[i + 1]);
        let xa = fma(xr, xr, xi * xi);
        if xa > 0.0 { x[i] = fma(xr, nxr, xi * nxi) / xa; x[i + 1] = fma(xr, nxi, -(xi * nxr)) / xa; lnxa += log(xa) } else { x[i] = 0.0; x[i + 1] = 0.0 }
    }
    lnxa /= 2.0 * nfft as f64 / 2.0;
    NUMreverseRealFastFourierTransform(&mut x);
    for i in 2..=me.nx { thee.z[(1, i as usize)] = x[i as usize - 1] / ((i - 1) * nfft) as f64 }
    thee.z[(1, 1)] = lnxa;
    Ok(thee)
}
pub fn Sound_to_Cepstrum(me: &Sound) -> R<Cepstrum> {
    (|| Spectrum_to_Cepstrum(&Sound_to_Spectrum(me, true)?))().context(|| format!("{}: no Cepstrum calculated.", messageName(me)))
}
pub fn Cepstrum_to_Sound(me: &Cepstrum) -> R<Sound> { (|| Spectrum_to_Sound(&Cepstrum_to_Spectrum(me)?))().context(|| format!("{}: no Sound calculated.", messageName(me))) }
