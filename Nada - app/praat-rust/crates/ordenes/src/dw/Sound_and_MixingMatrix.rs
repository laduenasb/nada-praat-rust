// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_and_MixingMatrix.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn Sound_MixingMatrix_mix(me: &Sound, thee: &MixingMatrix) -> R<Sound> {
    Ok(Sound_MixingMatrix_mixPart(me, thee, me.xmin, me.xmax)?)
}
pub fn Sound_MixingMatrix_mixPart(me: &Sound, thee: &MixingMatrix, mut fromTime: f64, mut toTime: f64) -> R<Sound> {
    (|| -> R<Sound> {
        if !(me.ny == thee.numberOfColumns) { return throw("The number of inputs in the MixingMatrix and the number of channels in the Sound should be equal."); }
        if fromTime == toTime {
            fromTime = me.xmin;
            toTime = me.xmax;
        }
        let ix1 = 1 + Melder_iceiling((fromTime - me.x1) / me.dx)?;
        let ix2 = 1 + Melder_ifloor((toTime - me.x1) / me.dx)?;
        if !(ix1 <= ix2) { return throw("Mixed Sound would contain no samples."); }
        let mut him = Sound_create(thee.numberOfRows, fromTime, toTime, ix2 - ix1 + 1, me.dx, fma((ix1 - 1) as f64, me.dx, me.x1))?;
        if !(toTime < me.xmin || fromTime > me.xmax) {
            let mut off1 = 0;
            let mut off2 = 0;
            let mut to_i1 = 1;
            let mut to_i2 = him.nx;
            if ix1 < 1 {
                off1 = 1 - ix1;
                to_i1 = 1 - ix1;
                to_i2 = to_i1 + me.nx;
                if ix2 < me.nx {
                    to_i2 = 1 - ix1 + ix2;
                }
            } else {
                off2 = ix1 - 1;
                to_i2 = to_i1 + ix2 - ix1;
                if ix2 > me.nx {
                    to_i2 = him.nx;
                }
            }
            for i in 1..=thee.numberOfRows {
                for ichan in 1..=me.ny {
                    let mixingCoeffient = thee.data[p(i, ichan)];
                    if mixingCoeffient != 0.0 {
                        for j in 1..=to_i2 - to_i1 + 1 {
                            him.z[p(i, j + off1)] = fma(mixingCoeffient, me.z[p(ichan, j + off2)], him.z[p(i, j + off1)]);
                        }
                    }
                }
            }
        }
        Ok(him)
    })().context(|| format!("{}: not mixed.", messageName(me)))
}
// REVISAR: función mul_MAT_out
pub fn Sound_MixingMatrix_unmix(me: &Sound, thee: &MixingMatrix) -> R<Sound> {
    (|| -> R<Sound> {
        if !(me.ny == thee.numberOfColumns) { return throw("The number of inputs in the MixingMatrix and the number of channels in the Sound should be equal."); }
        let minv = newMATpseudoInverse(&thee.data, 0.0)?;
        let mut him = Sound_create(thee.numberOfColumns, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        mul_MAT_out(&mut him.z, &minv, &me.z);
        Ok(him)
    })().context(|| format!("{}: not unmixed.", messageName(me)))
}
