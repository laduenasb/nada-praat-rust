// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Roots_and_Formant.cpp (David Weenink 1994-2025).
use crate::comun::*;
use praat_numeros::{atan2, fabs, log, NUMpi};
use praat_objetos::clases::{Formant_Formant, Formant_Frame, Roots};

fn Formant_Frame_sort(me: &mut Formant_Frame) {
    let n = me.formant.len();
    for i in 0..n.saturating_sub(1) {
        let mut imin = i;
        for j in i + 1..n { if me.formant[j].frequency < me.formant[imin].frequency { imin = j } }
        me.formant.swap(imin, i);
    }
}
pub fn Roots_into_Formant_Frame(me: &Roots, thee: &mut Formant_Frame, samplingFrequency: f64, margin: f64) {
    thee.formant.clear();
    let nyquistFrequency = 0.5 * samplingFrequency;
    let (fLow, fHigh) = (margin, nyquistFrequency - margin);
    for &(re, im) in &me.roots {
        if im < 0.0 { continue }
        let frequency = fabs(atan2(im, re)) * nyquistFrequency / NUMpi;
        if frequency >= fLow && frequency <= fHigh {
            thee.formant.push(Formant_Formant { frequency, bandwidth: -log(fma(re, re, im * im)) * nyquistFrequency / NUMpi });
        }
    }
    thee.numberOfFormants = thee.formant.len() as integer;
    Formant_Frame_sort(thee);
}
