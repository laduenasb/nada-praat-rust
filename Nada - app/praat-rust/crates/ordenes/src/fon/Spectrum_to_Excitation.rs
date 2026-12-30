// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Spectrum_to_Excitation.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Spectrum_to_Excitation(me: &Spectrum, dbark: f64) -> R<Excitation> {
    (|| -> R<Excitation> {
        let nbark = Melder_iround(25.6 / dbark)?;
        let re = me.z.row(1 as usize);
        let im = me.z.row(2 as usize);
        let mut auditoryFilter = vec![0.0; (nbark) as usize];
        for i in 1..=nbark {
            let bark = fma(dbark, (i - nbark / 2) as f64, 0.474);
            auditoryFilter[u(i)] = pow(10.0, fma(-1.75, sqrt(fma(bark, bark, 1.0)), fma(0.75, bark, 1.581)));
        }
        let mut rFreqs = vec![0.0; (nbark + 1) as usize];
        let mut iFreqs = vec![0; (nbark + 1) as usize];
        for i in 1..=nbark + 1 {
            rFreqs[u(i)] = NUMbarkToHertz(dbark * (i - 1) as f64);
            iFreqs[u(i)] = Sampled_xToNearestIndex(me, rFreqs[u(i)])?;
        }
        let mut inSig = vec![0.0; (nbark) as usize];
        for i in 1..=nbark {
            let low = max(1, iFreqs[u(i)]);
            let high = min(iFreqs[u(i + 1)] - 1, me.nx);
            for j in low..=high {
                inSig[u(i)] += fma(re[u(j)], re[u(j)], im[u(j)] * im[u(j)]);
            }
            if high >= low {
                inSig[u(i)] *= 2.0 * (rFreqs[u(i + 1)] - rFreqs[u(i)]) / (high - low + 1) as f64 * me.dx;
            }
        }
        let mut outSig = vec![0.0; (2 * nbark) as usize];
        for i in 1..=nbark {
            for j in 1..=nbark {
                outSig[u(i + j)] = fma(inSig[u(i)], auditoryFilter[u(j)], outSig[u(i + j)]);
            }
        }
        let mut thee = Excitation_create(dbark, nbark)?;
        for i in 1..=nbark {
            thee.z[p(1, i)] = NUMsoundPressureToPhon(sqrt(outSig[u(i + nbark / 2)]), Sampled_indexToX(&thee, i));
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Excitation.", messageName(me)))
}

