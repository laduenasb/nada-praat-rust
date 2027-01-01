// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/SpeechSynthesizer.cpp (David Weenink).
use crate::clases::SpeechSynthesizer;
use praat_melder::{MelderError, R};

impl SpeechSynthesizer {
    /// SpeechSynthesizer_checkAndRepairLanguageAndVoiceNames.
    pub fn repara_nombres(&mut self) -> R<()> {
        let mismos_nombres = self.d_languageName == self.d_phonemeSetName;
        let error = |mensaje: String| MelderError(mensaje.trim_end_matches("\nSpeechSynthesizer not created.").into());
        let mut sintetizador = praat_voz::SpeechSynthesizer::crear(
            self.d_languageName.as_deref().unwrap_or(""),
            self.d_voiceName.as_deref().unwrap_or(""),
        ).map_err(error)?;
        self.d_languageName = Some(sintetizador.idioma.nombre.clone());
        self.d_voiceName = Some(sintetizador.voz.nombre.clone());
        if mismos_nombres {
            self.d_phonemeSetName = self.d_languageName.clone();
        } else {
            sintetizador.conjunto(self.d_phonemeSetName.as_deref().unwrap_or("")).map_err(error)?;
            self.d_phonemeSetName = Some(sintetizador.fonemas.nombre.clone());
        }
        Ok(())
    }
}
