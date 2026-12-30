// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_and_Spectrogram_extensions.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn Sound_to_Spectrogram_pitchDependent(me: &Sound, analysisWidth: f64, dt: f64, f1_hz: f64, fmax_hz: f64, df_hz: f64, relative_bw: f64, pitchFloor: f64, pitchCeiling: f64) -> R<Spectrogram> {
    (|| -> R<Spectrogram> {
        let thee = Sound_to_Pitch(me, dt, pitchFloor, pitchCeiling)?;
        Ok(alg::Sound_Pitch_to_Spectrogram(me, &thee, analysisWidth, dt, f1_hz, fmax_hz, df_hz, relative_bw)?)
    })().context(|| format!("{}: no Spectrogram created.", messageName(me)))
}
// REVISAR: función Melder_progress
