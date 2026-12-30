// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo que necesita el código generado por genera_c.py (LAPACK, BLAS y FFTPACK).
//! `generado!` lo compila dos veces: con las instrucciones FMA del procesador y sin ellas; el resultado es idéntico.
pub(crate) use crate::cmath::{cos, log, sin};
#[inline(always)]
pub fn fma(a: f64, b: f64, c: f64) -> f64 { a.mul_add(b, c) }
#[inline(always)]
pub fn max_r(a: f64, b: f64) -> f64 { if a < b { b } else { a } }
#[inline(always)]
pub fn min_r(a: f64, b: f64) -> f64 { if b < a { b } else { a } }
#[inline(always)]
pub fn max_i(a: i64, b: i64) -> i64 { a.max(b) }
#[inline(always)]
pub fn min_i(a: i64, b: i64) -> i64 { a.min(b) }

pub fn hay_fma() -> bool {
    #[cfg(target_arch = "x86_64")]
    { std::arch::is_x86_feature_detected!("fma") && std::arch::is_x86_feature_detected!("avx2") }
    #[cfg(not(target_arch = "x86_64"))]
    { false }
}
#[allow(unused)]
macro_rules! con_fma { ($($f:item)*) => { $( #[target_feature(enable = "fma,avx2")] $f )* } }
macro_rules! sin_fma { ($($f:item)*) => { $( $f )* } }
#[allow(unused)]
pub(crate) use con_fma;
pub(crate) use sin_fma;
/// `generado! { "ruta/gen.rs", use … }`: submódulos `con_fma` y `sin_fma`.
macro_rules! generado { ($ruta:literal, $($uso:tt)*) => {
    #[cfg(target_arch = "x86_64")]
    #[allow(unused, clippy::all)]
    mod con_fma {
        use crate::generado::*;
        $($uso)*
        use crate::generado::con_fma as modulo;
        include!($ruta);
    }
    #[allow(unused, clippy::all)]
    mod sin_fma {
        use crate::generado::*;
        $($uso)*
        use crate::generado::sin_fma as modulo;
        include!($ruta);
    }
} }
pub(crate) use generado;
/// Llama a la función en la versión que admite el procesador.
macro_rules! llama { ($f:ident ($($a:expr),* $(,)?)) => {{
    #[cfg(target_arch = "x86_64")]
    { if crate::generado::hay_fma() { con_fma::$f($($a),*) } else { sin_fma::$f($($a),*) } }
    #[cfg(not(target_arch = "x86_64"))]
    { sin_fma::$f($($a),*) }
}} }
pub(crate) use llama;
