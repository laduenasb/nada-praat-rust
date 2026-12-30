// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Polynomial_to_Spectrum.cpp (David Weenink 1993-2020).
use crate::comun::*;
use crate::fon::Spectrum_create;
use praat_numeros::largo::Largo;
use praat_numeros::*;
use praat_objetos::clases::{Polynomial, Spectrum};

fn Polynomial_evaluate_z_cart(me: &Polynomial, r: f64, phi: f64) -> (f64, f64) {
    let (mut rn, mut re, mut im) = (Largo::from(1.0), Largo::from(me.coefficients[0]), Largo::from(0.0));
    for (i, c) in me.coefficients.iter().enumerate().skip(1) {
        rn = rn * Largo::from(r);
        let arg = Largo::from(i as f64 * phi);
        re = re + Largo::from(*c) * rn * arg.cosl();
        im = im + Largo::from(*c) * rn * arg.sinl();
    }
    (re.into(), im.into())
}
/// `radius` no puede ser 0 (Praat dejaría los valores sin escribir).
pub fn Polynomial_to_Spectrum(me: &Polynomial, nyquistFrequency: f64, numberOfFrequencies: integer, radius: f64) -> R<Spectrum> {
    require(numberOfFrequencies > 1, || "Number of frequencies should be greater than 1.".into()).context(|| format!("{}: no Spectrum calculated.", messageName(me)))?;
    let mut thee = Spectrum_create(nyquistFrequency, numberOfFrequencies);
    let phi = NUMpi / (numberOfFrequencies - 1) as f64;
    for i in 1..=numberOfFrequencies as usize {
        let (re, im) = Polynomial_evaluate_z_cart(me, radius, (i - 1) as f64 * phi);
        thee.z[(1, i)] = re;
        thee.z[(2, i)] = im;
    }
    Ok(thee)
}
