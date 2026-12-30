// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Vector_extensions.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
// REVISAR: campo .double; función ]; función interpolateLinear; instrucción: esperaba ; y hay: ( integer i1 ) -> double { const double x1 = Sampled_indexToX ( me; nombre [; nombre i1; nombre integer
pub fn Vector_getNearestLevelCrossing(me: &Vector, channel: i64, position: f64, level: f64, searchDirection: kVectorSearchDirection) -> R<f64> {
    if position < me.xmin || position > me.xmax {
        return Ok(undefined);
    }
    let amplitude = me.z.row(channel as usize);
    if me.nx == 1 {
        return Ok((if amplitude[u(1)] == level { me.x1 } else { undefined }));
    }
    let mut leftSample = Sampled_xToLowIndex(me, position)?;
    Melder_clip(1, &mut leftSample, me.nx - 1);
    let rightSample = leftSample + 1;
    let interpolateLinear = |i1: i64| { let x1 = Sampled_indexToX(me, i1); let (y1, y2) = (amplitude[u(i1)], amplitude[u(i1 + 1)]); x1 + me.dx * (y1 - level) / (y1 - y2) };
    if leftSample >= 1 && rightSample <= me.nx && (amplitude[u(leftSample)] >= level) != (amplitude[u(rightSample)] >= level) {
        let crossing = interpolateLinear(leftSample);
        return Ok(if searchDirection == kVectorSearchDirection::LEFT { (if crossing <= position { crossing } else { undefined }) } else { (if crossing >= position { crossing } else { undefined }) });
    }
    let mut leftCrossing = undefined;
    if searchDirection == kVectorSearchDirection::LEFT || searchDirection == kVectorSearchDirection::NEAREST {
        for ileft in (1..=leftSample - 1).rev() {
            if (amplitude[u(ileft)] >= level) != (amplitude[u(ileft + 1)] >= level) {
                leftCrossing = interpolateLinear(ileft);
                break;
            }
        }
        if searchDirection == kVectorSearchDirection::LEFT {
            return Ok(leftCrossing);
        }
    }
    let mut rightCrossing = undefined;
    if searchDirection == kVectorSearchDirection::RIGHT || searchDirection == kVectorSearchDirection::NEAREST {
        for iright in rightSample + 1..=me.nx {
            if (amplitude[u(iright)] >= level) != (amplitude[u(iright - 1)] >= level) {
                rightCrossing = interpolateLinear(iright - 1);
                break;
            }
        }
        if searchDirection == kVectorSearchDirection::RIGHT {
            return Ok(rightCrossing);
        }
    }
    Ok(if isdefined(leftCrossing) && isdefined(rightCrossing) { (if position - leftCrossing < rightCrossing - position { leftCrossing } else { rightCrossing }) } else { if isdefined(leftCrossing) { leftCrossing } else { if isdefined(rightCrossing) { rightCrossing } else { undefined } } })
}
