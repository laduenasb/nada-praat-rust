// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_to_SPINET.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn fgamma(x: f64, n: i64) -> f64 {
    let x2p1 = fma(x, x, 1.0);
    let mut d = x2p1;
    for i in 2..=n {
        d *= x2p1;
    }
    1.0 / d
}
pub fn Sound_to_SPINET(me: &Sound, mut timeStep: f64, windowDuration: f64, minimumFrequencyHz: f64, mut maximumFrequencyHz: f64, numberOfGammaFilters: i64, excitationErbProportion: f64, inhibitionErbProportion: f64) -> R<SPINET> {
    (|| -> R<SPINET> {
        let b = 1.02;
        let samplingFrequency = 1.0 / me.dx;
        if timeStep < me.dx {
            timeStep = me.dx;
        }
        if maximumFrequencyHz > samplingFrequency / 2.0 {
            maximumFrequencyHz = samplingFrequency / 2.0;
        }
        let mut numberOfFrames = 0;
        let mut firstTime = 0.0;
        Sampled_shortTermAnalysis(me, windowDuration, timeStep, &mut numberOfFrames, &mut firstTime)?;
        let mut thee = SPINET_create(me.xmin, me.xmax, numberOfFrames, timeStep, firstTime, minimumFrequencyHz, maximumFrequencyHz, numberOfGammaFilters, excitationErbProportion, inhibitionErbProportion)?;
        let window = praat_algoritmos::fon3::Sound_createGaussian(windowDuration, samplingFrequency)?;
        let mut frame = Sound_createSimple(1, windowDuration, samplingFrequency)?;
        let mut f = vec![0.0; (numberOfGammaFilters) as usize];
        let mut bw = vec![0.0; (numberOfGammaFilters) as usize];
        let mut aex = vec![0.0; (numberOfGammaFilters) as usize];
        let mut ain = vec![0.0; (numberOfGammaFilters) as usize];
        for i in 1..=numberOfGammaFilters {
            f[u(i)] = NUMerbToHertz(fma((i - 1) as f64, thee.dy, thee.y1));
            bw[u(i)] = NUM2pi * b * fma(f[u(i)], fma(6.23e-6, f[u(i)], 93.39e-3), 28.52);
        }
        let _progreso = praat_melder::progreso::Progreso::nuevo("Sound to SPINET...")?;
        for i in 1..=numberOfGammaFilters {
            let bb = (f[u(i)] / 1000.0) * exp(-f[u(i)] / 1000.0);
            let tgammaMax = (thee.gamma - 1) as f64 / bw[u(i)];
            let gammaMaxAmplitude = pow((thee.gamma - 1) as f64 / (NUMe * bw[u(i)]), (thee.gamma - 1) as f64);
            let timeCorrection = tgammaMax - windowDuration / 2.0;
            let gammaTone = alg::Sound_createGammaTone(0.0, 0.1, samplingFrequency, thee.gamma as f64, b, f[u(i)], 0.0, 0.0, false)?;
            let filtered = Sounds_convolve(me, &gammaTone, kSounds_convolve_scaling::SUM, kSounds_convolve_signalOutsideTimeDomain::ZERO)?;
            for j in 1..=numberOfFrames {
                praat_algoritmos::fon3::Sound_into_Sound(&filtered, &mut frame, Sampled_indexToX(&thee, j) + timeCorrection)?;
                praat_algoritmos::fon3::Sounds_multiply(&mut frame, &window);
                thee.y[p(i, j)] = alg::Sound_power(&frame) * bb / gammaMaxAmplitude;
            }
            praat_melder::progreso::avisa(i as f64 / numberOfGammaFilters as f64,
                &format!("SPINET: filter {i} from {numberOfGammaFilters}."))?;
        }
        for i in 1..=numberOfGammaFilters {
            for k in 1..=numberOfGammaFilters {
                let mut fr = (f[u(k)] - f[u(i)]) / bw[u(i)];
                aex[u(i)] += fgamma(fr / thee.excitationErbProportion, thee.gamma);
                ain[u(i)] += fgamma(fr / thee.inhibitionErbProportion, thee.gamma);
            }
        }
        for j in 1..=numberOfFrames {
            for i in 1..=numberOfGammaFilters {
                let mut a = Largo::from(0.0);
                for k in 1..=numberOfGammaFilters {
                    let fr = (f[u(k)] - f[u(i)]) / bw[u(i)];
                    let hexsq = fgamma(fr / thee.excitationErbProportion, thee.gamma);
                    let hinsq = fgamma(fr / thee.inhibitionErbProportion, thee.gamma);
                    a += Largo::from(thee.y[p(k, j)] * (hexsq / aex[u(i)] - hinsq / ain[u(i)]));
                }
                thee.s[p(i, j)] = if a > 0.0 { a.f64() } else { 0.0 };
            }
        }
        Ok(thee)
    })().context(|| format!("{}:  no SPINET created.", messageName(me)))
}
