// SPDX-License-Identifier: GPL-3.0-or-later
//! Funciones de la biblioteca de C que usa Formula.cpp, llamadas directamente (sin que el compilador las sustituya).
mod c {
    extern "C" {
        pub fn sin(x: f64) -> f64;
        pub fn cos(x: f64) -> f64;
        pub fn tan(x: f64) -> f64;
        pub fn asin(x: f64) -> f64;
        pub fn acos(x: f64) -> f64;
        pub fn atan(x: f64) -> f64;
        pub fn exp(x: f64) -> f64;
        pub fn sinh(x: f64) -> f64;
        pub fn cosh(x: f64) -> f64;
        pub fn tanh(x: f64) -> f64;
        pub fn asinh(x: f64) -> f64;
        pub fn acosh(x: f64) -> f64;
        pub fn atanh(x: f64) -> f64;
        pub fn log(x: f64) -> f64;
        pub fn log10(x: f64) -> f64;
        pub fn log1p(x: f64) -> f64;
        pub fn expm1(x: f64) -> f64;
        pub fn exp2(x: f64) -> f64;
        pub fn log2(x: f64) -> f64;
        pub fn pow(x: f64, y: f64) -> f64;
        pub fn atan2(y: f64, x: f64) -> f64;
        pub fn hypot(x: f64, y: f64) -> f64;
    }
}
macro_rules! una { ($($f:ident)*) => { $(#[inline] pub fn $f(x: f64) -> f64 { unsafe { c::$f(x) } })* } }
macro_rules! dos { ($($f:ident)*) => { $(#[inline] pub fn $f(x: f64, y: f64) -> f64 { unsafe { c::$f(x, y) } })* } }
una! { sin cos tan asin acos atan exp sinh cosh tanh asinh acosh atanh log log10 log1p expm1 exp2 log2 }
dos! { pow atan2 hypot }
#[inline]
pub fn fabs(x: f64) -> f64 { x.abs() }
#[inline]
pub fn sqrt(x: f64) -> f64 { x.sqrt() }
#[inline]
pub fn floor(x: f64) -> f64 { x.floor() }

/// `undefined` y `isundef` de melder_real.h: indefinido es NaN o ±infinito.
pub const undefined: f64 = f64::NAN;
#[inline]
pub fn isundef(x: f64) -> bool { !x.is_finite() }
#[inline]
pub fn isdefined(x: f64) -> bool { x.is_finite() }
#[inline]
pub fn sqr(x: f64) -> f64 { x * x }
/// a·b + c con un solo redondeo. Praat para Windows se compila con FMA (-ffp-contract=on): en cada expresión de C,
/// un producto que se suma o se resta se funde así; las traducciones escriben `fma` en los mismos sitios.
#[inline]
pub fn fma(a: f64, b: f64, c: f64) -> f64 { a.mul_add(b, c) }
