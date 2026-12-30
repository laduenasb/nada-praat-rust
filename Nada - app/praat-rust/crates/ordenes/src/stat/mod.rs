// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/: tablas y estadística de Praat (Paul Boersma, David Weenink), un módulo por .cpp.
#![allow(unused_variables, unused_mut, unused_assignments, unused_parens, unused_imports, clippy::all)]
use crate::comun::*;
use crate::fon::*;
macro_rules! modulos { ($($m:ident $f:literal)*) => { $(#[path = $f] pub mod $m; pub use $m::*;)* } }
modulos!( f_Table "Table.rs" f_TableOfReal "TableOfReal.rs" f_Distributions "Distributions.rs" f_Distributions_and_Strings "Distributions_and_Strings.rs" f_LogisticRegression "LogisticRegression.rs" f_PairDistribution "PairDistribution.rs" f_Regression "Regression.rs");
