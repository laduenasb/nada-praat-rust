// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/: un módulo por .cpp, con las funciones de Praat por su nombre.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, ambiguous_glob_reexports, unused_parens, unused_mut, unused_variables, unused_assignments, unused_imports, clippy::all)]
#[path = "Art_Speaker.rs"] pub mod m_Art_Speaker;
pub use m_Art_Speaker::*;
#[path = "Artword.rs"] pub mod m_Artword;
pub use m_Artword::*;
#[path = "Artword_Speaker.rs"] pub mod m_Artword_Speaker;
pub use m_Artword_Speaker::*;
