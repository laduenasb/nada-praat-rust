// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/NUMear.cpp (Paul Boersma) y las escalas auditivas y filtros de dwsys/NUM2.cpp (David Weenink).
use crate::cmath::*;
use crate::nummath::NUMln2;

pub fn NUMhertzToBark(hertz: f64) -> f64 {
    let r = hertz / 650.0;
    if hertz < 0.0 { undefined } else { 7.0 * log(r + sqrt(fma(r, r, 1.0))) }
}
pub fn NUMbarkToHertz(bark: f64) -> f64 { if bark < 0.0 { undefined } else { 650.0 * sinh(bark / 7.0) } }
pub fn NUMphonToDifferenceLimens(phon: f64) -> f64 { if phon < 0.0 { undefined } else { 30.0 * (pow(61.0 / 60.0, phon) - 1.0) } }
pub fn NUMdifferenceLimensToPhon(ndli: f64) -> f64 { if ndli < 0.0 { undefined } else { log(1.0 + ndli / 30.0) / log(61.0 / 60.0) } }
pub fn NUMsoundPressureToPhon(soundPressure: f64, bark: f64) -> f64 {
    if soundPressure <= 0.0 || bark < 0.0 { return undefined }
    let mut result = 20.0 * log10(soundPressure / 2.0e-5);
    if result < 90.0 && bark < 8.0 { result -= sqr((90.0 - result) * (8.0 - bark)) / 2500.0 }
    result = fma(5.0, exp(-sqr(bark / 3.6 - 5.0)), result);
    if bark > 20.0 { result = fma(-0.5, sqr(bark - 20.0), result) }
    if result < 0.0 { 0.0 } else { result }
}
pub fn NUMhertzToMel(hertz: f64) -> f64 { if hertz < 0.0 { undefined } else { 550.0 * log(1.0 + hertz / 550.0) } }
pub fn NUMmelToHertz(mel: f64) -> f64 { if mel < 0.0 { undefined } else { 550.0 * (exp(mel / 550.0) - 1.0) } }
pub fn NUMhertzToSemitones(hertz: f64) -> f64 { if hertz <= 0.0 { undefined } else { 12.0 * log(hertz / 100.0) / NUMln2 } }
pub fn NUMsemitonesToHertz(semitones: f64) -> f64 { if isundef(semitones) { undefined } else { 100.0 * exp(semitones * (NUMln2 / 12.0)) } }
pub fn NUMerb(f: f64) -> f64 { fma(6.23e-6 * f, f, 0.09339 * f) + 28.52 }
pub fn NUMhertzToErb(hertz: f64) -> f64 { if hertz < 0.0 { undefined } else { fma(11.17, log((hertz + 312.0) / (hertz + 14680.0)), 43.0) } }
pub fn NUMerbToHertz(erb: f64) -> f64 {
    let dum = exp((erb - 43.0) / 11.17);
    if erb < 0.0 { undefined } else { fma(14680.0, dum, -312.0) / (1.0 - dum) }
}

pub fn NUMmelToHertz3(mel: f64) -> f64 {
    if mel < 0.0 { undefined } else if mel < 1000.0 { mel } else { 1000.0 * (exp(mel * log10(2.0) / 1000.0) - 1.0) }
}
pub fn NUMhertzToMel3(hz: f64) -> f64 {
    if hz < 0.0 { undefined } else if hz < 1000.0 { hz } else { 1000.0 * log10(1.0 + hz / 1000.0) / log10(2.0) }
}
pub fn NUMmelToHertz2(mel: f64) -> f64 { if mel < 0.0 { undefined } else { 700.0 * (pow(10.0, mel / 2595.0) - 1.0) } }
pub fn NUMhertzToMel2(hz: f64) -> f64 { if hz < 0.0 { undefined } else { 2595.0 * log10(1.0 + hz / 700.0) } }
pub fn NUMhertzToBark_traunmueller(hz: f64) -> f64 { if hz < 0.0 { undefined } else { 26.81 * hz / (1960.0 + hz) - 0.53 } }
pub fn NUMbarkToHertz_traunmueller(bark: f64) -> f64 { if bark < 0.0 || bark > 26.28 { undefined } else { 1960.0 * (bark + 0.53) / (26.28 - bark) } }
pub fn NUMbarkToHertz_zwickerterhardt(hz: f64) -> f64 { if hz < 0.0 { undefined } else { fma(13.0, atan(0.00076 * hz), 3.5 * atan(hz / 7500.0)) } }
pub fn NUMbladonlindblomfilter_amplitude(zc: f64, z: f64) -> f64 {
    let dz = zc - z + 0.474;
    pow(10.0, fma(-1.75, sqrt(fma(dz, dz, 1.0)), fma(0.75, dz, 1.581)))
}
pub fn NUMsekeyhansonfilter_amplitude(zc: f64, z: f64) -> f64 {
    let dz = zc - z - 0.215;
    pow(10.0, fma(-1.75, sqrt(fma(dz, dz, 0.196)), fma(-0.75, dz, 0.7)))
}
pub fn NUMtriangularfilter_amplitude(fl: f64, fc: f64, fh: f64, f: f64) -> f64 {
    if f > fl && f < fh { if f < fc { (f - fl) / (fc - fl) } else { (fh - f) / (fh - fc) } } else { 0.0 }
}
pub fn NUMformantfilter_amplitude(fc: f64, bw: f64, f: f64) -> f64 {
    let dq = fma(fc, fc, -(f * f)) / (bw * f);
    1.0 / fma(dq, dq, 1.0)
}
