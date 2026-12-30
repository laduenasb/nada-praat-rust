// SPDX-License-Identifier: GPL-3.0-or-later
//! Los editores de Praat 7.0.04 para Windows, traducidos de sys/ y foned/ sobre praat-ventanas.
//! Un archivo por cada archivo de la fuente. Los nombres son los de C++.
#![cfg(windows)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
pub mod enums;
pub mod foned;
pub mod melder;
pub mod waveout;
pub mod ajustes_audio;
pub mod preferencias;
#[macro_use]
pub mod nucleo;
pub mod ordenes;
mod pelicula;
pub mod puente;
pub mod sys;
pub use enums::*;
pub use praat_objetos::enums as ek;
pub use foned::*;
pub use melder::*;
pub use nucleo::*;
pub use praat_interprete::Obj;
pub use praat_melder::error::Context;
pub use praat_objetos::thing::Data;
pub use praat_ordenes::ui::Valor;
pub use praat_ventanas::*;
pub use puente::*;
pub use sys::*;
// Los nombres que también tiene praat-ventanas.
pub use melder::Arg;
pub use sys::Valores;
