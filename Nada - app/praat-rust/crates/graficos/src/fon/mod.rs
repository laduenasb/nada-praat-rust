// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/: un módulo por .cpp, con las funciones de Praat por su nombre.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, ambiguous_glob_reexports, unused_parens, unused_mut, unused_variables, unused_assignments, unused_imports, clippy::all)]
#[path = "Cochleagram.rs"] pub mod m_Cochleagram;
pub use m_Cochleagram::*;
#[path = "colores.rs"] pub mod m_colores;
pub use m_colores::*;
#[path = "Formant.rs"] pub mod m_Formant;
pub use m_Formant::*;
#[path = "FormantTier.rs"] pub mod m_FormantTier;
pub use m_FormantTier::*;
#[path = "Intensity.rs"] pub mod m_Intensity;
pub use m_Intensity::*;
#[path = "Matrix.rs"] pub mod m_Matrix;
pub use m_Matrix::*;
#[path = "Movie.rs"] pub mod m_Movie;
pub use m_Movie::*;
#[path = "ParamCurve.rs"] pub mod m_ParamCurve;
pub use m_ParamCurve::*;
#[path = "Pitch.rs"] pub mod m_Pitch;
pub use m_Pitch::*;
#[path = "Pitch_Intensity.rs"] pub mod m_Pitch_Intensity;
pub use m_Pitch_Intensity::*;
#[path = "Pitch_to_PitchTier.rs"] pub mod m_Pitch_to_PitchTier;
pub use m_Pitch_to_PitchTier::*;
#[path = "Sampled.rs"] pub mod m_Sampled;
pub use m_Sampled::*;
#[path = "Spectrogram.rs"] pub mod m_Spectrogram;
pub use m_Spectrogram::*;
#[path = "Spectrum.rs"] pub mod m_Spectrum;
pub use m_Spectrum::*;
#[path = "TextGrid_Sound.rs"] pub mod m_TextGrid_Sound;
pub use m_TextGrid_Sound::*;
#[path = "Transition.rs"] pub mod m_Transition;
pub use m_Transition::*;
#[path = "VocalTract.rs"] pub mod m_VocalTract;
pub use m_VocalTract::*;
