// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Roots_to_Spectrum.cpp (David Weenink 1993-2020).
use crate::comun::*;
use crate::dwsys::Polynomial::Roots_evaluate_z;
use crate::fon::Spectrum_create;
use praat_numeros::numcomplex::dcomplex;
use praat_numeros::*;
use praat_objetos::clases::{Roots, Spectrum};

pub fn Roots_to_Spectrum(me: &Roots, nyquistFrequency: f64, numberOfFrequencies: integer, radius: f64) -> R<Spectrum> {
    require(numberOfFrequencies > 1, || "Number of frequencies should be greater than 1.".into()).context(|| format!("{}: no Spectrum calculated.", messageName(me)))?;
    let mut thee = Spectrum_create(nyquistFrequency, numberOfFrequencies);
    let phi = NUMpi / (numberOfFrequencies - 1) as f64;
    for i in 1..=numberOfFrequencies as usize {
        let a = (i - 1) as f64 * phi;
        let s = Roots_evaluate_z(me, dcomplex(radius * cos(a), radius * sin(a)));
        thee.z[(1, i)] = s.re;
        thee.z[(2, i)] = s.im;
    }
    Ok(thee)
}
