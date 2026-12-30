// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LPC_and_Tube.cpp (David Weenink 1993-2023).
use super::LPC::LPC_Frame_init;
use super::LPC_and_Formant::*;
use super::LPC_to_Spectrum::LPC_Frame_into_Spectrum;
use super::Tube::*;
use crate::comun::*;
use crate::fon::*;
use crate::fon2::*;
use praat_numeros::*;
use praat_objetos::clases::{Formant_Frame, LPC_Frame, Tube_Frame, VocalTract, LPC};

pub fn LPC_Frame_into_Tube_Frame_rc(me: &LPC_Frame, thee: &mut Tube_Frame) -> R<()> {
    thee.c = VECrc_from_lpc(&me.a)?;
    thee.numberOfSegments = thee.c.len() as i16;
    Ok(())
}
pub fn LPC_Frame_into_Tube_Frame_area(me: &LPC_Frame, thee: &mut Tube_Frame) -> R<()> {
    let a = VECarea_from_lpc(&me.a)?;
    thee.c[..a.len()].copy_from_slice(&a);
    Ok(())
}
pub fn VocalTract_LPC_Frame_getMatchingLength(me: &VocalTract, thee: &LPC_Frame, glottalDamping: f64, radiationDamping: bool, internalDamping: bool) -> R<f64> {
    let vts = VocalTract_to_Spectrum(me, 1000, 5000.0, glottalDamping, radiationDamping, internalDamping);
    let samplingFrequency = 1000.0 * me.nx as f64;
    let mut lps = Spectrum_create(0.5 * samplingFrequency, 1000);
    LPC_Frame_into_Spectrum(thee, &mut lps, 0.0, 50.0).context(|| "Length could not be determined from VocalTract and LPC_Frame.".into())?;
    let (vt, lp) = (Spectrum_to_SpectrumTier_peaks(&vts).points.at, Spectrum_to_SpectrumTier_peaks(&lps).points.at);
    if vt.len() < 2 || lp.len() < 2 { return Ok(undefined) }
    let (df1, df2) = (lp[0].number - vt[0].number, lp[1].number - vt[1].number);
    let df = 0.5 * (df1 + df2);
    let dl = -df / lp[1].number;
    Ok(me.dx * me.nx as f64 * (1.0 + dl))
}
/// Ninguna orden la usa.
pub fn LPC_Frame_getVTL_wakita(me: &LPC_Frame, samplingPeriod: f64, refLength: f64) -> f64 {
    (|| -> R<f64> {
        let n = me.nCoefficients as integer;
        let (mut lpc, mut rc, mut af) = (LPC_Frame::default(), Tube_Frame::default(), Tube_Frame::default());
        LPC_Frame_init(&mut lpc, n);
        Tube_Frame_init(&mut rc, n, refLength)?;
        Tube_Frame_init(&mut af, n, refLength)?;
        let mut f = Formant_Frame::default();
        LPC_Frame_into_Formant_Frame(me, &mut f, samplingPeriod, 0.0)?;
        require(f.numberOfFormants > 0, || "Not enough formants.".into())?;
        let (mut lmin, mut length, mut plength, mut varMin) = (0.10, 0.10, refLength, 1e308);
        while length <= 0.25 {
            Formant_Frame_scale(&mut f, plength / length);
            Formant_Frame_into_LPC_Frame(&f, &mut lpc, samplingPeriod);
            rc.length = length;
            LPC_Frame_into_Tube_Frame_rc(&lpc, &mut rc)?;
            Tube_Frames_rc_into_area(&rc, &mut af)?;
            let mut logSum = 0.0;
            for a in &mut af.c { *a = log(*a); logSum += *a }
            let mut var = 0.0;
            for a in &af.c { let delta = a - logSum / af.numberOfSegments as f64; var = fma(delta, delta, var) }
            if var < varMin { lmin = length; varMin = var; }
            plength = length;
            length += 0.001;
        }
        Ok(lmin)
    })().unwrap_or(undefined)
}
pub fn VocalTract_setLength(me: &mut VocalTract, newLength: f64) {
    me.xmax = newLength;
    me.dx = newLength / me.nx as f64;
    me.x1 = 0.5 * me.dx;
}
pub fn LPC_Frame_to_VocalTract(me: &LPC_Frame, length: f64) -> R<VocalTract> {
    (|| {
        let m = me.nCoefficients as integer;
        let mut thee = VocalTract_create(m, length / m as f64);
        let mut a = VECarea_from_lpc(&me.a[..m as usize])?;
        a.reverse();
        thee.z.row_mut(1).copy_from_slice(&a);
        Ok(thee)
    })().context(|| "No VocalTract created from LPC_Frame.".into())
}
fn cuadro(me: &LPC, time: f64) -> R<&LPC_Frame> { Ok(&me.d_frames[Sampled_xToNearestIndex(me, time)?.clamp(1, me.nx) as usize - 1]) }
pub fn LPC_to_VocalTract_slice_special(me: &LPC, time: f64, glottalDamping: f64, radiationDamping: bool, internalDamping: bool) -> R<VocalTract> {
    (|| {
        let lpc = cuadro(me, time)?;
        let mut thee = LPC_Frame_to_VocalTract(lpc, 0.17)?;
        let length = VocalTract_LPC_Frame_getMatchingLength(&thee, lpc, glottalDamping, radiationDamping, internalDamping)?;
        VocalTract_setLength(&mut thee, length);
        Ok(thee)
    })().context(|| format!("{}: no VocalTract created.", messageName(me)))
}
pub fn LPC_to_VocalTract_slice(me: &LPC, time: f64, length: f64) -> R<VocalTract> {
    (|| LPC_Frame_to_VocalTract(cuadro(me, time)?, length))().context(|| format!("{}: no VocalTract created.", messageName(me)))
}
