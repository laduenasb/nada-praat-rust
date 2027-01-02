// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Sound_to_Formant_mt.cpp (David Weenink 2024-2025). Las variantes `_mt` no las llama ninguna orden de Praat
//! y usan el sonido antes de crearlo: Praat se cerraría, aquí es un error.
use super::LPC_and_Formant::LPC_to_Formant;
use super::LPC_and_Formant::{Formant_create, LPC_into_Formant};
use super::Sound_and_LPC::{LPC_and_Sound_to_LPC_robust, Sound_into_LPC_burg, Sound_to_LPC_auto};
use crate::dwtools::SoundFrames::getPhysicalAnalysisWidth;
use crate::fon::{kSound_windowShape, Sampled_shortTermAnalysis};
use praat_melder::throw;
use praat_objetos::clases::LPC;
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
/// `Sampled_shortTermAnalysis` recibe el sonido remuestreado antes de que exista: Praat se cierra siempre aquí.
fn Sound_to_Formant_common() -> R<(Formant, LPC, Sound)> { throw("Cannot create Formant or LPC or Sound.") }
pub fn createFormant_common(me: &Sound, dt: f64, numberOfPoles: integer, effectiveAnalysisWidth: f64, safetyMargin: f64) -> R<Formant> {
    let physicalAnalysisWidth = getPhysicalAnalysisWidth(effectiveAnalysisWidth, kSound_windowShape::GAUSSIAN_2);
    let (numberOfFrames, t1) = Sampled_shortTermAnalysis(me, &messageName(me), physicalAnalysisWidth, dt)?;
    let numberOfFormants = if safetyMargin == 0.0 { numberOfPoles } else { (numberOfPoles + 1) / 2 };
    Ok(Formant_create(me.xmin, me.xmax, numberOfFrames, dt, t1, numberOfFormants))
}
pub fn Sound_into_Formant_burg(me: &Sound, intermediateLPC: &mut LPC, outputFormant: &mut Formant, effectiveAnalysisWidth: f64, safetyMargin: f64) -> R<()> {
    Sound_into_LPC_burg(me, intermediateLPC, effectiveAnalysisWidth)?;
    LPC_into_Formant(intermediateLPC, outputFormant, safetyMargin)
}
pub fn Sound_to_Formant_robust_mt(inputSound: &Sound) -> R<Formant> {
    Sound_to_Formant_common().map(|x| x.0).context(|| format!("{}: no robust Formant created.", messageName(inputSound)))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::fon::Sound_createSimple;
    #[test]
    fn variantes_mt() {
        // 0.1 s a 10 kHz; ventana física 0.05 s y paso 0.01 s: 6 cuadros, el primero en 0.025 s.
        let mut s = Sound_createSimple(1, 0.1, 10000.0).unwrap();
        for (i, x) in s.z.row_mut(1).iter_mut().enumerate() { *x = (0.3 * i as f64).sin() + 0.5 * (1.1 * i as f64).sin() + 1e-3 * (i as f64 * i as f64).sin() }
        let mut f = createFormant_common(&s, 0.01, 10, 0.025, 50.0).unwrap();
        assert_eq!((f.nx, f.maxnFormants), (6, 5));
        assert!((f.x1 - 0.025).abs() < 1e-12);
        let mut lpc = crate::lpc::LPC::LPC_createCompletelyInitialized(s.xmin, s.xmax, f.nx, f.dx, f.x1, 10, s.dx);
        Sound_into_Formant_burg(&s, &mut lpc, &mut f, 0.025, 50.0).unwrap();
        assert!(f.frames.iter().all(|q| q.numberOfFormants > 0 && q.formant.windows(2).all(|p| p[0].frequency < p[1].frequency)));
        assert!(Sound_to_Formant_robust_mt(&s).unwrap_err().0.contains("Cannot create Formant or LPC or Sound."));
    }
}
