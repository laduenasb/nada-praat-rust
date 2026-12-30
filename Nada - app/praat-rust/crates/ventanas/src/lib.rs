// SPDX-License-Identifier: GPL-3.0-or-later
//! La capa de ventanas de Praat 7.0.04 para Windows, traducida de sys/ (ramas motif y gdi).
//! Un archivo por cada archivo de la fuente. Los nombres son los de C++.
//!
//! Praat pasa punteros a objetos que pueden haber muerto. Aquí un widget destruido no libera su memoria
//! (unos 600 bytes), así que esos punteros colgados son inofensivos y se ve el mismo comportamiento.
#![cfg(windows)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]
pub mod base;
pub mod sys;
pub use base::*;
pub use sys::*;
pub use praat_melder::{throw, MelderError, R};
