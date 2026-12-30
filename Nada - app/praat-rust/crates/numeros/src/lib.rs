// SPDX-License-Identifier: GPL-3.0-or-later
//! Bibliotecas numérica y de textos de Praat 7.0.04, traducidas de C++. Ver COPYING y PENDIENTE.md.
//! Todo lo que se llama desde las fórmulas está también en la raíz, con el nombre de Praat.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types)]
#![allow(clippy::excessive_precision, clippy::too_many_arguments, clippy::needless_range_loop, clippy::many_single_char_names, clippy::approx_constant)]
pub mod aviso;
pub mod blake3;
pub mod cmath;
pub mod fft;
mod generado;
pub mod gsl;
pub mod kar;
mod kar_datos;
pub mod lapack;
pub mod largo;
pub mod longchar;
pub mod mat;
pub mod num;
pub mod num2;
pub mod numcomplex;
pub mod numear;
pub mod numinterpol;
pub mod nummath;
pub mod nummathlib;
pub mod numrandom;
mod numrandom_datos;
pub mod numspecfunc;
pub mod numvarios;
pub mod regular_exp;
pub mod search;
pub mod sort;
pub mod std_sort;
pub mod str32;
pub mod str_;
pub mod strvec;
pub mod svd;
pub mod time;
pub mod vec;

pub use aviso::*;
pub use blake3::{blake3_VEC, blake3_VEC_MAT, blake3_VEC_STR};
pub use cmath::*;
pub use kar::*;
pub use longchar::{Longchar_genericize, Longchar_nativize};
pub use mat::*;
pub use fft::*;
pub use num::*;
pub use num2::*;
pub use numcomplex::*;
pub use numear::*;
pub use numinterpol::*;
pub use nummath::*;
pub use nummathlib::*;
pub use numrandom::*;
pub use numspecfunc::*;
pub use numvarios::*;
pub use search::*;
pub use sort::*;
pub use std_sort::std_sort;
pub use str32::*;
pub use str_::*;
pub use strvec::*;
pub use svd::*;
pub use time::*;
pub use vec::*;
