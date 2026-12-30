// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_to_Pitch2.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn Sound_approximateLocalSampleMean(me: &Sound, fromTime: f64, toTime: f64) -> R<f64> {
    let n1 = Melder_clippedLeft(1, Sampled_xToNearestIndex(me, fromTime)?);
    let n2 = Melder_clippedRight(Sampled_xToNearestIndex(me, toTime)?, me.nx);
    Ok(if n1 <= n2 { NUMmean(part(&me.z.row(1 as usize), n1, n2)) } else { undefined })
}
pub fn spec_enhance_SHS(a: &mut [f64]) {
    let mut posmax = vec![0; ((a.len() as i64 + 1) / 2) as usize];
    let mut nmax = 0;
    if a[u(1)] > a[u(2)] {
        nmax += 1; posmax[u(nmax)] = 1;
    }
    for i in 2..=a.len() as i64 - 1 {
        if a[u(i)] > a[u(i - 1)] && a[u(i)] >= a[u(i + 1)] {
            nmax += 1; posmax[u(nmax)] = i;
        }
    }
    if a[u(a.len() as i64)] > a[u(a.len() as i64 - 1)] {
        nmax += 1; posmax[u(nmax)] = a.len() as i64;
    }
    if nmax == 1 {
        llena(part_mut(a, 1, posmax[u(1)] - 3), 0.0);
        { let n = a.len() as i64; llena(part_mut(a, posmax[u(1)] + 3, n), 0.0) };
    } else {
        for i in 2..=nmax {
            llena(part_mut(a, posmax[u(i - 1)] + 3, posmax[u(i)] - 3), 0.0);
        }
    }
}
pub fn spec_smoooth_SHS(a: &mut [f64]) {
    let mut a_i_minus_1 = 0.0;
    for i in 1..=a.len() as i64 - 1 {
        let a_i = a[u(i)];
        a[u(i)] = 0.25 * (fma(2.0, a_i, a_i_minus_1) + a[u(i + 1)]);
        a_i_minus_1 = a_i;
    }
    a[u(a.len() as i64)] = 0.25 * fma(2.0, a[u(a.len() as i64)], a_i_minus_1);
}
pub fn Sound_to_Pitch_shs(me: &Sound, timeStep: f64, pitchFloor: f64, maximumFrequency: f64, pitchCeiling: f64, maxnSubharmonics: i64, maxnCandidates: i64, compressionFactor: f64, numberOfPointsPerOctave: i64) -> R<Pitch> {
    (|| -> R<Pitch> {
        let newSamplingFrequency = 2.0 * maximumFrequency;
        let windowDuration = 2.0 / pitchFloor;
        let halfWindow = 0.5 * windowDuration;
        let atans = fma(numberOfPointsPerOctave as f64, NUMlog2(65.0 / 50.0), -1.0);
        let numberOfSamples = Melder_iround(windowDuration * newSamplingFrequency)?;
        let frameDuration = numberOfSamples as f64 / newSamplingFrequency;
        let nfft = Melder_clippedLeft(256, Melder_iroundUpToPowerOfTwo(numberOfSamples));
        let nfft2 = nfft / 2 + 1;
        let fftframeDuration = nfft as f64 / newSamplingFrequency;
        let df = newSamplingFrequency / nfft as f64;
        let fminl2 = NUMlog2(pitchFloor);
        let fmaxl2 = NUMlog2(maximumFrequency);
        let numberOfFrequencyPoints = Melder_ifloor((fmaxl2 - fminl2) * numberOfPointsPerOctave as f64)?;
        let dfl2 = (fmaxl2 - fminl2) / (numberOfFrequencyPoints - 1) as f64;
        let sound = Sound_resample(me, newSamplingFrequency, 50)?;
        let mut numberOfFrames = 0;
        let mut firstTime = 0.0;
        Sampled_shortTermAnalysis(&sound, windowDuration, timeStep, &mut numberOfFrames, &mut firstTime)?;
        let mut fftframe = Sound_createSimple(1, fftframeDuration, newSamplingFrequency)?;
        let mut analysisframe = Sound_createSimple(1, frameDuration, newSamplingFrequency)?;
        let hamming = alg::Sound_createHamming(frameDuration, newSamplingFrequency)?;
        let mut thee = Pitch_create(me.xmin, me.xmax, numberOfFrames, timeStep, firstTime, pitchCeiling, maxnCandidates)?;
        let mut cc_ = vec![0.0; (numberOfFrames) as usize];
        let mut specAmp = vec![0.0; (nfft2) as usize];
        let mut fl2 = vec![0.0; (nfft2) as usize];
        let mut yv2 = vec![0.0; (nfft2) as usize];
        let mut arctg = vec![0.0; (numberOfFrequencyPoints) as usize];
        let mut al2 = vec![0.0; (numberOfFrequencyPoints) as usize];
        let globalMean = Sound_approximateLocalSampleMean(&sound, sound.xmin, sound.xmax)?;
        let globalPeak = alg::Sound_localPeak(&sound, sound.xmin, sound.xmax, globalMean)?;
        for i in 2..=nfft2 {
            fl2[u(i)] = NUMlog2((i - 1) as f64 * df);
        }
        fl2[u(1)] = fma(2.0, fl2[u(2)], -fl2[u(3)]);
        for i in 1..=numberOfFrequencyPoints {
            arctg[u(i)] = 0.5 + atan(3.0 * (i as f64 - atans) / numberOfPointsPerOctave as f64) / NUMpi;
        }
        for iframe in 1..=numberOfFrames {
            let tmid = Sampled_indexToX(&thee, iframe);
            let pitchFrame = &mut thee.frames[u(iframe)];
            praat_algoritmos::fon3::Sound_into_Sound(&sound, &mut analysisframe, tmid - halfWindow)?;
            praat_algoritmos::fon3::Sounds_multiply(&mut analysisframe, &hamming);
            let localMean = Sound_approximateLocalSampleMean(&sound, fma(-3.0, halfWindow, tmid), fma(3.0, halfWindow, tmid))?;
            let localPeak = alg::Sound_localPeak(&sound, tmid - halfWindow, tmid + halfWindow, localMean)?;
            pitchFrame.intensity = if localPeak > globalPeak { 1.0 } else { localPeak / globalPeak };
            asigna(part_mut(fftframe.z.row_mut(1 as usize), 1, analysisframe.nx), analysisframe.z.row(1 as usize));
            let spec = Sound_to_Spectrum(&fftframe, true)?;
            for j in 1..=nfft2 {
                let rs = spec.z[p(1, j)];
                let im = spec.z[p(2, j)];
                specAmp[u(j)] = hypot(rs, im);
            }
            spec_enhance_SHS(&mut specAmp);
            spec_smoooth_SHS(&mut specAmp);
            yv2 = NUMcubicSplineInterpolation_getSecondDerivatives(&fl2, &specAmp, 1e30, 1e30);
            for j in 1..=numberOfFrequencyPoints {
                let mut f = fma((j - 1) as f64, dfl2, fminl2);
                al2[u(j)] = NUMcubicSplineInterpolation(&fl2, &specAmp, &yv2, f)?;
            }
            for j in 1..=numberOfFrequencyPoints {
                al2[u(j)] = (if al2[u(j)] > 0.0 { al2[u(j)] * arctg[u(j)] } else { 0.0 });
            }
            Pitch_Frame_init(pitchFrame, maxnCandidates);
            let mut sumspec = vec![0.0; (numberOfFrequencyPoints) as usize];
            pitchFrame.candidates.resize({ pitchFrame.nCandidates = 0; pitchFrame.nCandidates } as usize, Default::default());
            let mut hm = 1.0;
            for m in 1..=maxnSubharmonics + 1 {
                let kb = 1 + Melder_ifloor(numberOfPointsPerOctave as f64 * NUMlog2(m as f64))?;
                for k in kb..=numberOfFrequencyPoints {
                    sumspec[u(k - kb + 1)] = fma(al2[u(k)], hm, sumspec[u(k - kb + 1)]);
                }
                hm *= compressionFactor;
            }
            Pitch_Frame_addPitch(pitchFrame, 0.0, 0.0, maxnCandidates);
            for k in 2..=numberOfFrequencyPoints - 1 {
                let y1 = sumspec[u(k - 1)];
                let y2 = sumspec[u(k)];
                let y3 = sumspec[u(k + 1)];
                if y2 > y1 && y2 >= y3 {
                    let denum = fma(-2.0, y2, y1) + y3;
                    let tmp = fma(-4.0, y2, y3);
                    let x = dfl2 * (y1 - y3) / (2.0 * denum);
                    let f = pow(2.0, fma((k - 1) as f64, dfl2, fminl2) + x);
                    let strength = fma(-tmp, tmp, fma(2.0 * y1, fma(4.0, y2, y3), -(y1 * y1))) / (8.0 * denum);
                    Pitch_Frame_addPitch(pitchFrame, f, strength, maxnCandidates);
                }
            }
            let mut pitch_strength = 0.0;
            let mut f0 = 0.0;
            Pitch_Frame_getPitch(pitchFrame, Some(&mut f0), Some(&mut pitch_strength));
            if f0 > 0.0 {
                cc_[u(iframe)] = alg::Sound_correlateParts(&sound, tmid - 1.0 / f0, tmid, 1.0 / f0)?;
            }
        }
        let vuvCriterion = 0.52;
        for i in 1..=numberOfFrames {
            Pitch_Frame_resizeStrengths(&mut thee.frames[u(i)], cc_[u(i)], vuvCriterion);
        }
        Ok(thee)
    })().context(|| format!("{}: no Pitch (shs) created.", messageName(me)))
}
pub fn Sound_to_Pitch_SPINET(me: &Sound, timeStep: f64, windowDuration: f64, minimumFrequencyHz: f64, maximumFrequencyHz: f64, nFilters: i64, ceiling: f64, maxnCandidates: i64) -> R<Pitch> {
    (|| -> R<Pitch> {
        let him = Sound_to_SPINET(me, timeStep, windowDuration, minimumFrequencyHz, maximumFrequencyHz, nFilters, 0.4, 0.6)?;
        let thee = SPINET_to_Pitch(&him, 0.15, ceiling, maxnCandidates)?;
        Ok(thee)
    })().context(|| format!("{}: no Pitch (SPINET) created.", messageName(me)))
}
