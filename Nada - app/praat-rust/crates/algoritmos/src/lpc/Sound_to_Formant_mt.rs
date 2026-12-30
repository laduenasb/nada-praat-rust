// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Sound_to_Formant_mt.cpp (David Weenink 2024-2025). Las variantes `_mt` no las llama ninguna orden de Praat
//! (y usan el sonido antes de crearlo), así que no se traducen.
use super::LPC_and_Formant::LPC_to_Formant;
use super::Sound_and_LPC::{LPC_and_Sound_to_LPC_robust, Sound_to_LPC_auto};
use crate::comun::*;
use crate::fon::Sound_resample;
use praat_numeros::fabs;
use praat_objetos::clases::{Formant, Sound};

pub fn Sound_to_Formant_robust(me: &Sound, dt_in: f64, numberOfFormants: f64, maximumFrequency: f64, effectiveAnalysisWidth: f64, preEmphasisFrequency: f64, safetyMargin: f64,
    numberOfStandardDeviations: f64, maximumNumberOfIterations: integer, tolerance: f64, wantlocation: bool) -> R<Formant> {
    let dt = if dt_in > 0.0 { dt_in } else { effectiveAnalysisWidth / 4.0 };
    let nyquist = 0.5 / me.dx;
    let predictionOrder = ifloor(2.0 * numberOfFormants)?;
    let r = || {
        let sound = if maximumFrequency <= 0.0 || fabs(maximumFrequency / nyquist - 1.0) < 1.0e-12 { copia(me) } else { Sound_resample(me, maximumFrequency * 2.0, 50)? };
        let lpc = Sound_to_LPC_auto(&sound, predictionOrder, effectiveAnalysisWidth, dt, preEmphasisFrequency)?;
        let lpcRobust = LPC_and_Sound_to_LPC_robust(&lpc, &sound, effectiveAnalysisWidth, preEmphasisFrequency, numberOfStandardDeviations, maximumNumberOfIterations, tolerance, wantlocation)?;
        LPC_to_Formant(&lpcRobust, safetyMargin)
    };
    r().context(|| format!("{}: no robust Formant created.", messageName(me)))
}
