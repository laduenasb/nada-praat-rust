// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Function.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Function_getMinimumUnit(me: &dyn Muestras, level: i64) -> i64 {
    me.v_getMinimumUnit(level)
}
pub fn Function_getMaximumUnit(me: &dyn Muestras, level: i64) -> i64 {
    me.v_getMaximumUnit(level)
}
pub fn Function_getUnitText(me: &dyn Muestras, level: i64, unit: i64, flags: i64) -> &'static str {
    me.v_getUnitText(level, unit, flags)
}
pub fn Function_isUnitLogarithmic(me: &dyn Muestras, level: i64, unit: i64) -> bool {
    me.v_isUnitLogarithmic(level, unit)
}
pub fn Function_convertStandardToSpecialUnit(me: &dyn Muestras, value: f64, level: i64, unit: i64) -> f64 {
    if isdefined(value) { me.v_convertStandardToSpecialUnit(value, level, unit) } else { undefined }
}
pub fn Function_convertSpecialToStandardUnit(me: &dyn Muestras, value: f64, level: i64, unit: i64) -> f64 {
    if isdefined(value) { me.v_convertSpecialToStandardUnit(value, level, unit) } else { undefined }
}
pub fn Function_convertToNonlogarithmic(me: &dyn Muestras, value: f64, level: i64, unit: i64) -> f64 {
    if isdefined(value) && me.v_isUnitLogarithmic(level, unit) { pow(10.0, value) } else { value }
}
pub fn Function_window(tim: f64, windowType: i64) -> f64 {
    let mut one_by_bessi_0_12 = 0.0;
    let mut one_by_bessi_0_20 = 0.0;
    match windowType {
        Function_RECTANGULAR => {
            if tim < -0.5 || tim > 0.5 {
                return 0.0;
            }
            return 1.0;
        }
        Function_TRIANGULAR => {
            if tim < -0.5 || tim > 0.5 {
                return 0.0;
            }
            return 1.0 - tim - tim;
        }
        Function_PARABOLIC => {
            if tim < -0.5 || tim > 0.5 {
                return 0.0;
            }
            return fma(-(4.0 * tim), tim, 1.0);
        }
        Function_HANNING => {
            if tim < -0.5 || tim > 0.5 {
                return 0.0;
            }
            return fma(0.5, cos(2.0 * NUMpi * tim), 0.5);
        }
        Function_HAMMING => {
            if tim < -0.5 || tim > 0.5 {
                return 0.0;
            }
            return fma(0.46, cos(2.0 * NUMpi * tim), 0.54);
        }
        Function_POTTER => {
            if tim < -0.77 || tim > 0.77 {
                return 0.0;
            }
            return fma(0.46, cos(2.0 * NUMpi * tim), 0.54);
        }
        Function_KAISER12 => {
            if tim < -0.77 || tim > 0.77 {
                return 0.0;
            }
            if one_by_bessi_0_12 == 0.0 {
                one_by_bessi_0_12 = 1.0 / NUMbessel_i0_f(12.0);
            }
            return NUMbessel_i0_f(12.0 * sqrt(fma(-((1.0 / 0.77 / 0.77) * tim), tim, 1.0))) * one_by_bessi_0_12;
        }
        Function_KAISER20 => {
            if tim <= -1.0 || tim >= 1.0 {
                return 0.0;
            }
            if one_by_bessi_0_20 == 0.0 {
                one_by_bessi_0_20 = 1.0 / NUMbessel_i0_f(20.24);
            }
            return NUMbessel_i0_f(20.24 * sqrt(fma(-tim, tim, 1.0))) * one_by_bessi_0_20;
        }
        Function_GAUSSIAN => {
            return exp(-NUMpi * NUMpi * tim * tim);
        }
        _ => {
            return 0.0;
        }
    }
}
pub fn Function_unidirectionalAutowindow(me: &Function, xmin: &mut f64, xmax: &mut f64) {
    if *xmin >= *xmax {
        *xmin = me.xmin;
        *xmax = me.xmax;
    }
}
pub fn Function_bidirectionalAutowindow(me: &Function, x1: &mut f64, x2: &mut f64) {
    if *x1 == *x2 {
        *x1 = me.xmin;
        *x2 = me.xmax;
    }
}
pub fn Function_intersectRangeWithDomain(me: &Function, x1: &mut f64, x2: &mut f64) -> bool {
    if *x1 == *x2 {
        return false;
    }
    if *x1 < *x2 {
        if *x1 < me.xmin {
            *x1 = me.xmin;
        }
        if *x2 > me.xmax {
            *x2 = me.xmax;
        }
        if *x2 <= *x1 {
            return false;
        }
    } else {
        if *x2 < me.xmin {
            *x2 = me.xmin;
        }
        if *x1 > me.xmax {
            *x1 = me.xmax;
        }
        if *x1 <= *x2 {
            return false;
        }
    }
    true
}

