// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/: un módulo por .cpp, con las funciones de Praat por su nombre.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, ambiguous_glob_reexports, unused_parens, unused_mut, unused_variables, unused_assignments, unused_imports, clippy::all)]
#[path = "LogisticRegression.rs"] pub mod m_LogisticRegression;
pub use m_LogisticRegression::*;
#[path = "Table.rs"] pub mod m_Table;
pub use m_Table::*;
#[path = "TableOfReal.rs"] pub mod m_TableOfReal;
pub use m_TableOfReal::*;
