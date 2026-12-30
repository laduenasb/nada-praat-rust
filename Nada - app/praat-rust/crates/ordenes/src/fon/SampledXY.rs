// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/SampledXY.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: función Melder_roundDown; función Melder_roundUp
pub fn SampledXY_getWindowSamplesY(me: &SampledXY, fromY: f64, toY: f64, iymin: &mut i64, iymax: &mut i64) -> i64 {
    let riymin = 1.0 + Melder_roundUp((fromY - me.y1) / me.dy);
    let riymax = 1.0 + Melder_roundDown((toY - me.y1) / me.dy);
    *iymin = (if riymin < 1.0 { 1 } else { riymin as i64 });
    *iymax = (if riymax > me.ny as f64 { me.ny } else { riymax as i64 });
    if *iymin > *iymax {
        return 0;
    }
    *iymax - *iymin + 1
}
pub fn SampledXY_unidirectionalAutowindowY(me: &SampledXY, ymin: &mut f64, ymax: &mut f64) {
    if *ymin >= *ymax {
        *ymin = me.ymin;
        *ymax = me.ymax;
    }
}
pub fn SampledXY_bidirectionalAutowindowY(me: &SampledXY, y1: &mut f64, y2: &mut f64) {
    if *y1 == *y2 {
        *y1 = me.ymin;
        *y2 = me.ymax;
    }
}

