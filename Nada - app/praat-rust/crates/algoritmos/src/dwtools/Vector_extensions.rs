// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Vector_extensions.cpp (David Weenink 2022).
use crate::comun::*;
use crate::fon::*;
use praat_numeros::undefined;
use praat_objetos::clases::Vector;
use praat_objetos::enums::kVectorSearchDirection as Hacia;
pub fn Vector_getNearestLevelCrossing(me: &Vector, channel: integer, position: f64, level: f64, searchDirection: Hacia) -> R<f64> {
    if position < me.xmin || position > me.xmax { return Ok(undefined) }
    let y = S1(me.z.row(channel as usize));
    if me.nx == 1 { return Ok(if y[1] == level { me.x1 } else { undefined }) }
    let left = Sampled_xToLowIndex(me, position)?.min(me.nx - 1).max(1);
    let cruza = |i: integer| (y[i] >= level) != (y[i + 1] >= level);
    let donde = |i: integer| Sampled_indexToX(me, i) + me.dx * (y[i] - level) / (y[i] - y[i + 1]);
    if cruza(left) {
        let c = donde(left);
        return Ok(if if searchDirection == Hacia::LEFT { c <= position } else { c >= position } { c } else { undefined });
    }
    let a = if searchDirection == Hacia::RIGHT { undefined } else { (1..left).rev().find(|&i| cruza(i)).map_or(undefined, donde) };
    if searchDirection == Hacia::LEFT { return Ok(a) }
    let b = (left + 1..me.nx).find(|&i| cruza(i)).map_or(undefined, donde);
    if searchDirection == Hacia::RIGHT { return Ok(b) }
    Ok(if a.is_nan() { b } else if b.is_nan() || position - a < b - position { a } else { b })
}
