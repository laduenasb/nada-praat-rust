// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/VocalTract_to_Spectrum.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: función dcomplex_add; función dcomplex_div; función dcomplex_exp; función dcomplex_mul; función dcomplex_rmul; función dcomplex_sqrt; función dcomplex_sub; instrucción: esperaba ; y hay: ( omega ) ; dcomplex c { glottalDamping * area [ 1 ] /; instrucción: esperaba ; y hay: * bareResistance } ; dcomplex parallel { perimeter * bareConductance , omega * compliance; instrucción: esperaba ; y hay: * cc ) ; dcomplex cascade { perimeter_by_a2 * bareResistance , omega * inertance; instrucción: esperaba ; y hay: , 0.0 } ; dcomplex d { 1.0 , 0.0 } ; for (; nombre c; nombre cascade; nombre cc; nombre cp;
pub fn TUBE_transfer(area: &[f64], numberOfSections: i64, sectionLength: f64, frequency: f64, re: &mut f64, im: &mut f64, glottalDamping: f64, hasRadiationDamping: bool, hasInternalDamping: bool) {
    let omega = 2.0 * NUMpi * frequency;
    if hasInternalDamping {
        let bareResistance = sqrt(mu * rho / 2.0) * sqrt(omega);
        let bareConductance = (eta - 1.0) / (rho * cc * cc) * sqrt(lambda / (2.0 * cp * rho)) * sqrt(omega);
        let mut c = dcomplex { re: glottalDamping * area[u(1)] / (rho * cc), im: 0.0 };
        let mut d = dcomplex { re: 1.0, im: 0.0 };
        for section in 1..=numberOfSections {
            let a = area[u(section)];
            let perimeter = shapeFactor * 2.0 * sqrt(NUMpi * a);
            let perimeter_by_a2 = perimeter / (a * a);
            let inertance = rho / a;
            let compliance = a / (rho * cc * cc);
            let cascade = dcomplex { re: perimeter_by_a2 * bareResistance, im: fma(omega, inertance, perimeter_by_a2 * bareResistance) };
            let parallel = dcomplex { re: perimeter * bareConductance, im: omega * compliance };
            let mut gamma = dcomplex_sqrt(dcomplex_mul(cascade, parallel));
            let impedance = dcomplex_div(gamma, parallel);
            gamma = dcomplex_rmul(sectionLength, gamma);
            let mut help = dcomplex_rmul(0.5, dcomplex_exp(gamma));
            let help1 = dcomplex_div(dcomplex { re: 0.25, im: 0.0 }, help);
            let sinhg = dcomplex_sub(help, help1);
            let coshg = dcomplex_add(help, help1);
            help = dcomplex_add(dcomplex_mul(c, coshg), dcomplex_div(dcomplex_mul(d, sinhg), impedance));
            d = dcomplex_add(dcomplex_mul(d, coshg), dcomplex_mul(dcomplex_mul(impedance, c), sinhg));
            c = help;
        }
        if hasRadiationDamping {
            let mut ka = omega * sqrt(area[u(numberOfSections)] / NUMpi) / cc;
            let z = rho * cc / area[u(numberOfSections)];
            let mut radiationResistance = z * ka * ka / 2.0;
            let mut radiationReactance = z * 8.0 * ka / 3.0 / NUMpi;
            *re = fma(-c.im, radiationReactance, fma(c.re, radiationResistance, d.re));
            *im = fma(c.re, radiationReactance, fma(c.im, radiationResistance, d.im));
        } else {
            *re = d.re;
            *im = d.im;
        }
    } else {
        let mut c_re = 0.0;
        let mut c_im = 0.0;
        let angle = omega * sectionLength / cc;
        let cosAngle = cos(angle);
        let sinAngle = sin(angle);
        c_re = glottalDamping * cosAngle;
        c_im = sinAngle;
        *re = cosAngle;
        *im = glottalDamping * sinAngle;
        for section in 1..numberOfSections {
            let k = area[u(section)] / area[u(section + 1)];
            let reDummy = fma(c_re * k, cosAngle, -(*im * sinAngle));
            let imDummy = fma(c_im * k, cosAngle, *re * sinAngle);
            *re = fma(*re, cosAngle, -(c_im * k * sinAngle));
            *im = fma(*im, cosAngle, c_re * k * sinAngle);
            c_re = reDummy;
            c_im = imDummy;
        }
        if hasRadiationDamping {
            let ka = omega * sqrt(area[u(numberOfSections)] / NUMpi) / cc;
            let radiationResistance = ka * ka / 2.0;
            let radiationReactance = 8.0 * ka / 3.0 / NUMpi;
            *re += fma(c_re, radiationResistance, -(c_im * radiationReactance));
            *im += fma(c_re, radiationReactance, c_im * radiationResistance);
        }
    }
    {
        let power = fma(*re, *re, *im * *im);
        if power != 0.0 {
            *re = *re / power;
            *im = *im / power;
        }
    }
}
pub fn VocalTract_to_Spectrum(me: &VocalTract, numberOfFrequencies: i64, maximumFrequency: f64, glottalDamping: f64, hasRadiationDamping: bool, hasInternalDamping: bool) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        let mut thee = Spectrum_create(maximumFrequency, numberOfFrequencies)?;
        for ifreq in 1..=numberOfFrequencies {
            let (mut re, mut im) = (0.0, 0.0);
            TUBE_transfer(me.z.row(1 as usize), me.nx, me.dx, (ifreq as f64 - 0.9999) * maximumFrequency / (numberOfFrequencies - 1) as f64, &mut re, &mut im, glottalDamping, hasRadiationDamping, hasInternalDamping);
            thee.z[p(1, ifreq)] = re * 0.02;
            thee.z[p(2, ifreq)] = im * 0.02;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Spectrum.", messageName(me)))
}

