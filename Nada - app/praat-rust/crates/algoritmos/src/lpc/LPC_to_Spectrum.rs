// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LPC_to_Spectrum.cpp (David Weenink 1994-2024), con Spectrum_create de fon/Spectrum.cpp (Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use praat_numeros::*;
use praat_objetos::clases::{LPC_Frame, Spectrum, LPC};

pub fn Spectrum_create(fmax: f64, nf: integer) -> Spectrum {
    let mut me = Spectrum::default();
    Matrix_init(&mut me, 0.0, fmax, nf, fmax / (nf - 1) as f64, 0.0, 1.0, 2.0, 2, 1.0, 1.0);
    me
}
pub fn LPC_Frame_into_Spectrum(me: &LPC_Frame, thee: &mut Spectrum, bandwidthReduction: f64, deEmphasisFrequency: f64) -> R<()> {
    if me.nCoefficients == 0 { thee.z.cells.fill(0.0); return Ok(()) }
    let nx = thee.nx as usize;
    let nfft = 2 * (nx - 1);
    let mut ndata = me.a.len() + 1;
    let mut scale = 1.0 / sqrt(2.0 * thee.xmax * thee.dx);
    if ndata + 1 >= nfft && (deEmphasisFrequency < thee.xmax || ndata > nfft) { return throw("Spectrum size not large enough.") }
    let mut f = vec![0.0; nfft];
    f[0] = 1.0;
    f[1..ndata].copy_from_slice(&me.a);
    if deEmphasisFrequency < thee.xmax {
        let b = exp(-NUM2pi * deEmphasisFrequency / thee.xmax);
        ndata += 1;
        for i in (1..ndata).rev() { f[i] = fma(-b, f[i - 1], f[i]) }
    }
    let g = exp(NUMpi * bandwidthReduction / (thee.dx * nfft as f64));
    for i in 1..ndata { f[i] *= pow(g, i as f64) }
    NUMforwardRealFastFourierTransform(&mut f);
    if me.gain > 0.0 { scale *= sqrt(me.gain) }
    let z = &mut thee.z;
    z[(1, 1)] = scale / f[0];
    z[(2, 1)] = 0.0;
    for i in 2..=nfft / 2 {
        let (re, im) = (f[2 * i - 2], f[2 * i - 1]);
        let invSquared = scale / fma(re, re, im * im);
        z[(1, i)] = re * invSquared;
        z[(2, i)] = -im * invSquared;
    }
    z[(1, nx)] = scale / f[1];
    z[(2, nx)] = 0.0;
    Ok(())
}
pub fn LPC_to_Spectrum(me: &LPC, t: f64, mut dfMin: f64, bandwidthReduction: f64, deEmphasisFrequency: f64) -> R<Spectrum> {
    let mut r = || {
        let samplingFrequency = 1.0 / me.samplingPeriod;
        let frame = &me.d_frames[clip(1, Sampled_xToNearestIndex(me, t)?, me.nx) as usize - 1];
        let mut nfft = 2;
        if dfMin <= 0.0 { nfft = 512; dfMin = samplingFrequency / 512.0; }
        while samplingFrequency / nfft as f64 > dfMin || nfft <= frame.nCoefficients as integer { nfft *= 2 }
        let mut thee = Spectrum_create(samplingFrequency / 2.0, nfft / 2 + 1);
        LPC_Frame_into_Spectrum(frame, &mut thee, bandwidthReduction, deEmphasisFrequency)?;
        Ok(thee)
    };
    r().context(|| format!("{}: no Spectrum created.", messageName(me)))
}
