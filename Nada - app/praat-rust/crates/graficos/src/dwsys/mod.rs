// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/: un módulo por .cpp, con las funciones de Praat por su nombre.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, ambiguous_glob_reexports, unused_parens, unused_mut, unused_variables, unused_assignments, unused_imports, clippy::all)]
#[path = "Eigen.rs"] pub mod m_Eigen;
pub use m_Eigen::*;
#[path = "FunctionSeries.rs"] pub mod m_FunctionSeries;
pub use m_FunctionSeries::*;
#[path = "Graphics_extensions.rs"] pub mod m_Graphics_extensions;
pub use m_Graphics_extensions::*;
#[path = "NMF.rs"] pub mod m_NMF;
pub use m_NMF::*;
#[path = "Permutation.rs"] pub mod m_Permutation;
pub use m_Permutation::*;
#[path = "Roots.rs"] pub mod m_Roots;
pub use m_Roots::*;
#[path = "Spline.rs"] pub mod m_Spline;
pub use m_Spline::*;
