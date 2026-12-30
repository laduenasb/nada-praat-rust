// SPDX-License-Identifier: GPL-3.0-or-later
//! lpc/: un módulo por .cpp, con las funciones de Praat por su nombre.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, ambiguous_glob_reexports, unused_parens, unused_mut, unused_variables, unused_assignments, unused_imports, clippy::all)]
#[path = "FormantModeler.rs"] pub mod m_FormantModeler;
pub use m_FormantModeler::*;
#[path = "FormantModelerList.rs"] pub mod m_FormantModelerList;
pub use m_FormantModelerList::*;
#[path = "FormantPath.rs"] pub mod m_FormantPath;
pub use m_FormantPath::*;
#[path = "LineSpectralFrequencies.rs"] pub mod m_LineSpectralFrequencies;
pub use m_LineSpectralFrequencies::*;
#[path = "LPC.rs"] pub mod m_LPC;
pub use m_LPC::*;
#[path = "PowerCepstrogram.rs"] pub mod m_PowerCepstrogram;
pub use m_PowerCepstrogram::*;
#[path = "PowerCepstrum.rs"] pub mod m_PowerCepstrum;
pub use m_PowerCepstrum::*;
#[path = "VocalTractTier.rs"] pub mod m_VocalTractTier;
pub use m_VocalTractTier::*;
