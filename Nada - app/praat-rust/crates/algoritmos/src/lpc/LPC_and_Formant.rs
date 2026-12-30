// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LPC_and_Formant.cpp (David Weenink 1994-2025) y lo que usa de fon/Formant.cpp (Paul Boersma).
use super::LPC::{LPC_Frame_init, LPC_create};
use super::LPC_and_Polynomial::LPC_Frame_to_Polynomial;
use super::Roots_and_Formant::Roots_into_Formant_Frame;
use crate::comun::*;
use crate::dwsys::Roots::{Polynomial_to_Roots, Roots_fixIntoUnitCircle};
use crate::fon::*;
use praat_numeros::{cos, exp, NUM2pi, NUMpi};
use praat_objetos::clases::{Formant, Formant_Formant, Formant_Frame, LPC_Frame, LPC};

pub fn Formant_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, maximumNumberOfFormants: integer) -> Formant {
    let mut me = Formant { frames: vec![Formant_Frame::default(); nt as usize], maxnFormants: maximumNumberOfFormants as i16, ..Default::default() };
    Sampled_init(&mut me, tmin, tmax, nt, dt, t1);
    me
}
pub fn Formant_Frame_init(me: &mut Formant_Frame, numberOfFormants: integer) {
    if numberOfFormants > 0 { me.formant = vec![Formant_Formant::default(); numberOfFormants as usize] }
    me.numberOfFormants = me.formant.len() as integer;
}
pub fn LPC_into_Formant(inputLPC: &LPC, outputFormant: &mut Formant, margin: f64) -> R<()> {
    Sampleds_requireEqualDomainsAndSampling(inputLPC, &messageName(inputLPC), outputFormant, &messageName(outputFormant))?;
    let _progreso = praat_melder::progreso::Progreso::nuevo("LPC to LineSpectralFrequencies...")?;
    // el Formant_sort final de Praat no cambia nada: cada cuadro ya sale ordenado
    por_cuadros(&mut outputFormant.frames, 40, || Ok(()), |_, i, f| LPC_Frame_into_Formant_Frame(&inputLPC.d_frames[i as usize - 1], f, inputLPC.samplingPeriod, margin))
}
pub fn LPC_to_Formant(me: &LPC, margin: f64) -> R<Formant> {
    let n = me.maxnCoefficients as integer;
    let r = || {
        require(n < 100, || "We cannot find the roots of a polynomial of order > 99.".into())?;
        let mut thee = Formant_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, if margin == 0.0 { n } else { (n + 1) / 2 });
        LPC_into_Formant(me, &mut thee, margin)?;
        Ok(thee)
    };
    r().context(|| format!("{}: no Formant created.", messageName(me)))
}
pub fn Formant_Frame_scale(me: &mut Formant_Frame, scale: f64) { for f in &mut me.formant { f.frequency *= scale; f.bandwidth *= scale; } }
pub fn LPC_Frame_into_Formant_Frame(me: &LPC_Frame, thee: &mut Formant_Frame, samplingPeriod: f64, margin: f64) -> R<()> {
    thee.intensity = me.gain;
    if me.nCoefficients == 0 { thee.formant.clear(); thee.numberOfFormants = 0; return Ok(()) }
    let mut r = Polynomial_to_Roots(&LPC_Frame_to_Polynomial(me))?;
    Roots_fixIntoUnitCircle(&mut r);
    Roots_into_Formant_Frame(&r, thee, 1.0 / samplingPeriod, margin);
    Ok(())
}
pub fn Formant_Frame_into_LPC_Frame(me: &Formant_Frame, thee: &mut LPC_Frame, samplingPeriod: f64) {
    if me.numberOfFormants < 1 { return }
    let nyquistFrequency = 0.5 / samplingPeriod;
    let numberOfPoles = 2 * me.numberOfFormants;
    let mut lpc = V1::zero(numberOfPoles + 2);
    lpc[2] = 1.0;
    let mut m = 2;
    for f in &me.formant {
        if f.frequency > nyquistFrequency { continue }
        let r = exp(-NUMpi * f.bandwidth * samplingPeriod);
        let p = -2.0 * r * cos(NUM2pi * f.frequency * samplingPeriod);
        let q = r * r;
        for j in (3..=m + 2).rev() { lpc[j] += fma(p, lpc[j - 1], q * lpc[j - 2]) }
        m += 2;
    }
    for i in 1..=numberOfPoles.min(thee.nCoefficients as integer) { thee.a[i as usize - 1] = lpc[i + 2] }
    thee.gain = me.intensity;
}
pub fn Formant_to_LPC(me: &Formant, samplingPeriod: f64) -> R<LPC> {
    let mut thee = LPC_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 2 * me.maxnFormants as integer, samplingPeriod);
    por_cuadros(&mut thee.d_frames, 80, || Ok(()), |_, i, l| {
        let f = &me.frames[i as usize - 1];
        LPC_Frame_init(l, 2 * f.numberOfFormants);
        Formant_Frame_into_LPC_Frame(f, l, samplingPeriod);
        Ok(())
    }).context(|| format!("{}: no LPC created.", messageName(me)))?;
    Ok(thee)
}
