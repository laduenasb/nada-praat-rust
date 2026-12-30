// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/SPINET.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn SampledXY_getWindowExtrema(me: &SampledXY, z: &MAT, mut ixmin: i64, mut ixmax: i64, mut iymin: i64, mut iymax: i64, mut out_minimum: Option<&mut f64>, mut out_maximum: Option<&mut f64>) -> i64 {
    if ixmin == 0 {
        ixmin = 1;
    }
    if ixmax == 0 {
        ixmax = me.nx;
    }
    if iymin == 0 {
        iymin = 1;
    }
    if iymax == 0 {
        iymax = me.ny;
    }
    if ixmin > ixmax || iymin > iymax {
        return 0;
    }
    let mut extrema: MelderExtremaWithInit = Default::default();
    for iy in iymin..=iymax {
        for ix in ixmin..=ixmax {
            extrema.update(z[p(iy, ix)]);
        }
    }
    if let Some(out_minimum) = out_minimum.as_deref_mut() {
        *out_minimum = extrema.min;
    }
    if let Some(out_maximum) = out_maximum.as_deref_mut() {
        *out_maximum = extrema.max;
    }
    (ixmax - ixmin + 1) * (iymax - iymin + 1)
}
// REVISAR: función SampledXY_init
pub fn SPINET_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64, minimumFrequency: f64, maximumFrequency: f64, nFilters: i64, excitationErbProportion: f64, inhibitionErbProportion: f64) -> R<SPINET> {
    (|| -> R<SPINET> {
        let mut me = SPINET::default();
        let minErb = NUMhertzToErb(minimumFrequency);
        let maxErb = NUMhertzToErb(maximumFrequency);
        let dErb = (maxErb - minErb) / nFilters as f64;
        SampledXY_init(&mut me, tmin, tmax, nt, dt, t1, minErb - dErb / 2.0, maxErb + dErb / 2.0, nFilters, dErb, minErb);
        me.y = MAT::zero((nFilters) as usize, (nt) as usize);
        me.s = MAT::zero((nFilters) as usize, (nt) as usize);
        me.gamma = 4;
        me.excitationErbProportion = excitationErbProportion;
        me.inhibitionErbProportion = inhibitionErbProportion;
        Ok(me)
    })().context(|| "SPINET not created.".into())
}
