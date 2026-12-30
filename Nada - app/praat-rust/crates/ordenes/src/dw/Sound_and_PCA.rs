// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_and_PCA.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn checkChannelsWithinRange(channels: &[i64], min: i64, max: i64) -> R<()> {
    for i in 1..=channels.len() as i64 {
        if !(channels[u(i)] >= min && channels[u(i)] <= max) { return throw(format!("Channel number {} has the value {} which is not in the valid range from {} to {}.", i, channels[u(i)], min, max)); }
    }
    Ok(())
}
pub fn Sound_to_PCA_channels(me: &Sound, startTime: f64, endTime: f64) -> R<PCA> {
    (|| -> R<PCA> {
        let thee = Sound_to_CrossCorrelationTable(me, startTime, endTime, 0.0)?;
        let him = alg::SSCP_to_PCA(&thee)?;
        Ok(him)
    })().context(|| format!("{}: no PCA created.", messageName(me)))
}
pub fn Sound_PCA_to_Sound_pc_selectedChannels(me: &Sound, thee: &PCA, mut numberOfComponents: i64, channels: &[i64]) -> R<Sound> {
    (|| -> R<Sound> {
        if numberOfComponents <= 0 || numberOfComponents > thee.numberOfEigenvalues {
            numberOfComponents = thee.numberOfEigenvalues;
        }
        numberOfComponents = if numberOfComponents > me.ny { me.ny } else { numberOfComponents };
        checkChannelsWithinRange(channels, 1, me.ny)?;
        let mut him = copia(me);
        for k in 1..=thee.dimension {
            for i in 1..=numberOfComponents {
                let ev_ik = thee.eigenvectors[p(i, k)];
                for j in 1..=me.nx {
                    him.z[p(channels[u(i)], j)] = fma(ev_ik, me.z[p(channels[u(k)], j)], him.z[p(channels[u(i)], j)]);
                }
            }
        }
        Ok(him)
    })().context(|| format!("{}: no principal components calculated with {}", messageName(me), messageName(thee)))
}
pub fn Sound_PCA_principalComponents(me: &Sound, thee: &PCA, numberOfComponents: i64) -> R<Sound> {
    let channels = to_INTVEC(me.ny);
    Ok(Sound_PCA_to_Sound_pc_selectedChannels(me, thee, numberOfComponents, &channels)?)
}
pub fn Sound_PCA_whitenSelectedChannels(me: &Sound, thee: &PCA, mut numberOfComponents: i64, channels: &[i64]) -> R<Sound> {
    (|| -> R<Sound> {
        if numberOfComponents <= 0 || numberOfComponents > thee.numberOfEigenvalues {
            numberOfComponents = thee.numberOfEigenvalues;
        }
        checkChannelsWithinRange(channels, 1, me.ny)?;
        let mut whiten = MAT::zero((thee.dimension) as usize, (thee.dimension) as usize);
        for i in 1..=thee.dimension {
            for j in i..=thee.dimension {
                let mut wij = Largo::from(0.0);
                for k in 1..=numberOfComponents {
                    wij += Largo::from(thee.eigenvectors[p(k, i)] * thee.eigenvectors[p(k, j)] / sqrt(thee.eigenvalues[u(k)]));
                }
                whiten[p(j, i)] = wij.f64();
                whiten[p(i, j)] = whiten[p(j, i)];
            }
        }
        let mut him = Sound_create(me.ny, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        for k in 1..=channels.len() as i64 {
            for i in 1..=channels.len() as i64 {
                let w_ik = whiten[p(i, k)];
                for j in 1..=me.nx {
                    him.z[p(channels[u(i)], j)] = fma(w_ik, me.z[p(channels[u(k)], j)], him.z[p(channels[u(i)], j)]);
                }
            }
        }
        Ok(him)
    })().context(|| "Sound not created.".into())
}
pub fn Sound_PCA_whitenChannels(me: &Sound, thee: &PCA, numberOfComponents: i64) -> R<Sound> {
    let channels = to_INTVEC(me.ny);
    Ok(Sound_PCA_whitenSelectedChannels(me, thee, numberOfComponents, &channels)?)
}
