// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/: un módulo por .cpp, con las funciones de Praat por su nombre.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, ambiguous_glob_reexports, unused_parens, unused_mut, unused_variables, unused_assignments, unused_imports, clippy::all)]
#[path = "CubeGrid.rs"] pub mod m_CubeGrid;
pub use m_CubeGrid::*;
#[path = "Network.rs"] pub mod m_Network;
pub use m_Network::*;
#[path = "NoulliGrid.rs"] pub mod m_NoulliGrid;
pub use m_NoulliGrid::*;
#[path = "OTGrammar.rs"] pub mod m_OTGrammar;
pub use m_OTGrammar::*;
#[path = "OTMulti.rs"] pub mod m_OTMulti;
pub use m_OTMulti::*;
