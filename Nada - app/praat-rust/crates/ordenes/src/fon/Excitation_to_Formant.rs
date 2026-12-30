// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Excitation_to_Formant.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: índice en f64
pub fn Excitation_to_Formant(me: &Excitation, maximumNumberOfFormants: i64) -> R<Formant> {
    (|| -> R<Formant> {
        let numberOfFrequencies = me.nx;
        let v = me.z.row(1 as usize);
        let mut thee = Formant_create(0.0, 1.0, 1, 1.0, 0.5, maximumNumberOfFormants)?;
        for i in 2..numberOfFrequencies {
            if v[u(i)] > v[u(i - 1)] && v[u(i)] >= v[u(i + 1)] {
                let firstDerivative = v[u(i + 1)] - v[u(i - 1)];
                let secondDerivative = fma(2.0, v[u(i)], -v[u(i - 1)]) - v[u(i + 1)];
                thee.frames[u(1)].formant.push(Default::default());
                thee.frames[u(1)].formant.last_mut().unwrap().frequency = NUMbarkToHertz(fma(me.dx, ((i - 1) as f64 + 0.5 * firstDerivative / secondDerivative), me.x1));
                let min3phon = v[u(i)] + 0.125 * firstDerivative * firstDerivative / secondDerivative - 3.0;
                let mut j = i - 1;
                while v[u(j)] > min3phon && j > 1 {
                    j -= 1;
                }
                let left = NUMbarkToHertz(if v[u(j)] > min3phon { me.xmin } else { fma(me.dx, ((j - 1) as f64 + (min3phon - v[u(j)]) / (v[u(j + 1)] - v[u(j)])), me.x1) });
                j = i + 1;
                while v[u(j)] > min3phon && j < numberOfFrequencies {
                    j += 1;
                }
                let right = NUMbarkToHertz(if v[u(j)] > min3phon { me.xmax } else { fma(me.dx, ((j - 1) as f64 - (min3phon - v[u(j)]) / (v[u(j - 1)] - v[u(j)])), me.x1) });
                thee.frames[u(1)].formant.last_mut().unwrap().bandwidth = right - left;
                if thee.frames[u(1)].formant.len() as i64 == thee.maxnFormants as i64 {
                    break;
                }
            }
        }
        thee.frames[u(1)].numberOfFormants = thee.frames[u(1)].formant.len() as i64;
        Ok(thee)
    })().context(|| format!("{}: not converted to Formant.", messageName(me)))
}

