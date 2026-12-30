// SPDX-License-Identifier: GPL-3.0-or-later
//! ffnet/: un módulo por .cpp, con las funciones de Praat por su nombre.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, ambiguous_glob_reexports, unused_parens, unused_mut, unused_variables, unused_assignments, unused_imports, clippy::all)]
#[path = "FFNet.rs"] pub mod m_FFNet;
pub use m_FFNet::*;
#[path = "FFNet_Eigen.rs"] pub mod m_FFNet_Eigen;
pub use m_FFNet_Eigen::*;
#[path = "FFNet_PatternList.rs"] pub mod m_FFNet_PatternList;
pub use m_FFNet_PatternList::*;
