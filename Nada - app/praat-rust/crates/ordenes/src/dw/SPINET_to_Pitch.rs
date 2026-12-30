// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/SPINET_to_Pitch.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn SPINET_to_Pitch(me: &SPINET, harmonicFallOffSlope: f64, ceiling: f64, maxnCandidates: i64) -> R<Pitch> {
    (|| -> R<Pitch> {
        let nPointsPerOctave = 48;
        let fmin = NUMerbToHertz(SampledXY_indexToY(me, 1));
        let fmax = NUMerbToHertz(SampledXY_indexToY(me, me.ny));
        let fminl2 = NUMlog2(fmin);
        let fmaxl2 = NUMlog2(fmax);
        let points = (fmaxl2 - fminl2) * nPointsPerOctave as f64;
        let dfl2 = (fmaxl2 - fminl2) / (points - 1.0);
        let numberOfFrequencyPoints = Melder_ifloor(points)?;
        let maxHarmonic = Melder_ifloor(fmax / fmin)?;
        let unvoicedCriterium = 0.45;
        if !(numberOfFrequencyPoints > 1) { return throw("Frequency range too small."); }
        if !(fmin < ceiling) { return throw("The centre frequency of the lowest filter should be smaller than the ceiling."); }
        let mut thee = Pitch_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, ceiling, maxnCandidates)?;
        let mut power = vec![0.0; (me.nx) as usize];
        let mut pitch = vec![0.0; (numberOfFrequencyPoints) as usize];
        let mut sumspec = vec![0.0; (numberOfFrequencyPoints) as usize];
        let mut y = vec![0.0; (me.ny) as usize];
        let mut yv2 = vec![0.0; (me.ny) as usize];
        let mut fl2 = vec![0.0; (me.ny) as usize];
        for i in 1..=me.ny {
            let mut f = NUMerbToHertz(fma((i - 1) as f64, me.dy, me.y1));
            fl2[u(i)] = NUMlog2(f);
        }
        let mut maxStrength = 0.0;
        let mut maxPower = 0.0;
        for j in 1..=me.nx {
            let p = NUMsum(&columna(&me.s, j as usize).vec());
            if p > maxPower {
                maxPower = p;
            }
            power[u(j)] = p;
        }
        if !(maxPower != 0.0) { return throw("The sound should not have all amplitudes equal to zero."); }
        for j in 1..=me.nx {
            let pitchFrame = &mut thee.frames[u(j)];
            pitchFrame.intensity = power[u(j)] / maxPower;
            asigna(&mut y, &columna(&me.s, j as usize).vec());
            yv2 = NUMcubicSplineInterpolation_getSecondDerivatives(&fl2, &y, 1e30, 1e30);
            for k in 1..=numberOfFrequencyPoints {
                let mut f = fma((k - 1) as f64, dfl2, fminl2);
                pitch[u(k)] = NUMcubicSplineInterpolation(&fl2, &y, &yv2, f)?;
                sumspec[u(k)] = 0.0;
            }
            for m in 1..=maxHarmonic {
                let hm = fma(-harmonicFallOffSlope, NUMlog2(m as f64), 1.0);
                let kb = 1 + Melder_ifloor(nPointsPerOctave as f64 * NUMlog2(m as f64))?;
                for k in kb..=numberOfFrequencyPoints {
                    if pitch[u(k)] > 0.0 {
                        sumspec[u(k - kb + 1)] = fma(pitch[u(k)], hm, sumspec[u(k - kb + 1)]);
                    }
                }
            }
            Pitch_Frame_init(pitchFrame, maxnCandidates);
            pitchFrame.candidates.resize({ pitchFrame.nCandidates = 0; pitchFrame.nCandidates } as usize, Default::default());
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
                    if strength > maxStrength {
                        maxStrength = strength;
                    }
                    Pitch_Frame_addPitch(pitchFrame, f, strength, maxnCandidates);
                }
            }
        }
        for j in 1..=me.nx {
            let mut f0 = 0.0;
            let mut localStrength = 0.0;
            Pitch_Frame_getPitch(&thee.frames[u(j)], Some(&mut f0), Some(&mut localStrength));
            Pitch_Frame_resizeStrengths(&mut thee.frames[u(j)], localStrength / maxStrength, unvoicedCriterium);
        }
        Ok(thee)
    })().context(|| format!("{}: no Pitch created.", messageName(me)))
}
