// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Spectrum_to_Formant.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Spectrum_to_Formant(me: &Spectrum, maxnFormants: i64) -> R<Formant> {
    (|| -> R<Formant> {
        let nfreq = me.nx;
        let mut power = vec![0.0; (nfreq) as usize];
        let fakeDuration = 1.0;
        let fakeTimeStep = 1.0;
        let mut thee = Formant_create(0.0, fakeDuration, 1, fakeTimeStep, 0.5 * fakeDuration, maxnFormants)?;
        for i in 1..=nfreq {
            power[u(i)] = fma(me.z[p(1, i)], me.z[p(1, i)], me.z[p(2, i)] * me.z[p(2, i)]);
        }
        for i in 2..nfreq {
            if power[u(i)] > power[u(i - 1)] && power[u(i)] >= power[u(i + 1)] {
                let firstDerivative = power[u(i + 1)] - power[u(i - 1)];
                let secondDerivative = fma(2.0, power[u(i)], -power[u(i - 1)]) - power[u(i + 1)];
                thee.frames[u(1)].formant.push(Default::default());
                thee.frames[u(1)].formant.last_mut().unwrap().frequency = me.dx * ((i - 1) as f64 + 0.5 * firstDerivative / secondDerivative);
                let min3dB = 0.5 * (power[u(i)] + 0.125 * firstDerivative * firstDerivative / secondDerivative);
                let mut j = i - 1;
                while power[u(j)] > min3dB && j > 1 {
                    j -= 1;
                }
                if power[u(j)] > min3dB {
                    thee.frames[u(1)].formant.last_mut().unwrap().bandwidth = thee.frames[u(1)].formant.last_mut().unwrap().frequency;
                } else {
                    thee.frames[u(1)].formant.last_mut().unwrap().bandwidth = fma(-me.dx, ((j - 1) as f64 + (min3dB - power[u(j)]) / (power[u(j + 1)] - power[u(j)])), thee.frames[u(1)].formant.last_mut().unwrap().frequency);
                }
                j = i + 1;
                while power[u(j)] > min3dB && j < nfreq {
                    j += 1;
                }
                if power[u(j)] > min3dB {
                    thee.frames[u(1)].formant.last_mut().unwrap().bandwidth += me.xmax - thee.frames[u(1)].formant.last_mut().unwrap().frequency;
                } else {
                    thee.frames[u(1)].formant.last_mut().unwrap().bandwidth += fma(me.dx, ((j - 1) as f64 - (min3dB - power[u(j)]) / (power[u(j - 1)] - power[u(j)])), -thee.frames[u(1)].formant.last_mut().unwrap().frequency);
                }
                if thee.frames[u(1)].formant.len() as i64 == maxnFormants {
                    break;
                }
            }
        }
        thee.frames[u(1)].numberOfFormants = thee.frames[u(1)].formant.len() as i64;
        Ok(thee)
    })().context(|| format!("{}: not converted to Formant.", messageName(me)))
}

