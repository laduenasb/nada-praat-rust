// SPDX-License-Identifier: GPL-3.0-or-later
//! sensors/: un módulo por .cpp, con las funciones de Praat por su nombre.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, ambiguous_glob_reexports, unused_parens, unused_mut, unused_variables, unused_assignments, unused_imports, clippy::all)]
#[path = "Electroglottogram.rs"] pub mod m_Electroglottogram;
pub use m_Electroglottogram::*;
