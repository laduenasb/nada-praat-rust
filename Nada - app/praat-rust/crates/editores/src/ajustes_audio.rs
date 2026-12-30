// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/praat_Sound.cpp, melder/melder_audio.cpp y melder/melder_enums.h.
//! Copyright (C) Paul Boersma, David Weenink. Preferencias de la sesión Windows.
use crate::*;
use praat_ordenes::fon::{LongSound_getBufferSizePref_seconds, LongSound_setBufferSizePref_seconds};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Salida {
    pub maximo: i64,
    pub antes: f64,
    pub despues: f64,
}
thread_local! {
    static SALIDA: Cell<Salida> = const { Cell::new(Salida {
        maximo: 3, antes: SILENCIO_ANTES_WINDOWS, despues: SILENCIO_DESPUES_WINDOWS,
    }) };
}
pub fn salida() -> Salida { SALIDA.get() }
pub(crate) fn restaura(s: Salida) { SALIDA.set(s); }

/// Los niveles 0 a 3 son síncrono, con avisos, interrumpible y asíncrono.
pub(crate) fn nivel(lote: bool, espera: bool) -> i64 {
    salida().maximo.min(if lote { 0 } else if espera { 2 } else { 3 })
}

pub(crate) fn rellena(funcion: &str, dia: UiForm) {
    match funcion {
        "SETTINGS__SoundPlayingSettings" => {
            let s = salida();
            UiForm_setOption(dia, "maximumAsynchronicity", s.maximo as i32 + 1);
            UiForm_setReal(dia, "silenceBefore", s.antes);
            UiForm_setReal(dia, "silenceAfter", s.despues);
            UiForm_setOption(dia, "outputSoundSystem", 1);
        }
        "SETTINGS__SoundRecordingSettings" => {
            UiForm_setInteger(dia, "bufferSize", SoundRecorder_getBufferSizePref_MB());
            UiForm_setOption(dia, "inputSoundSystem", 1);
        }
        "SETTINGS__LongSoundSettings" =>
            UiForm_setInteger(dia, "maximumViewablePart", LongSound_getBufferSizePref_seconds()),
        _ => (),
    }
}

pub(crate) fn aplica(funcion: &str, v: &[(String, Valor)]) -> Option<R<()>> {
    let campo = |nombre: &str| v.iter().find(|x| x.0 == nombre).map(|x| &x.1);
    let entero = |nombre: &str| match campo(nombre) {
        Some(Valor::Entero(i) | Valor::Opcion(i, _)) => Ok(*i),
        _ => throw(format!("Missing field {nombre}.")),
    };
    let segundos = |nombre: &str| match campo(nombre) {
        Some(Valor::Real(x)) if x.is_finite() && *x >= 0.0 => Ok(*x),
        _ => throw("Silence duration must be finite and non-negative."),
    };
    Some(match funcion {
        "SETTINGS__SoundPlayingSettings" => (|| {
            let maximo = entero("maximumAsynchronicity")?;
            if !(0..=3).contains(&maximo) { return throw("Invalid maximum asynchronicity."); }
            if entero("outputSoundSystem")? != 1 {
                return throw("MME via PortAudio is not available in this build.");
            }
            let s = Salida { maximo, antes: segundos("silenceBefore")?, despues: segundos("silenceAfter")? };
            MelderAudio_stopPlaying(MelderAudio_IMPLICIT);
            SALIDA.set(s);
            Ok(())
        })(),
        "SETTINGS__SoundRecordingSettings" => (|| {
            let mb = entero("bufferSize")?;
            if mb > 1000 { return throw("Buffer size cannot exceed 1000 megabytes."); }
            if entero("inputSoundSystem")? != 1 { return throw("Invalid input sound system."); }
            SoundRecorder_setBufferSizePref_MB(mb);
            Ok(())
        })(),
        "SETTINGS__LongSoundSettings" => (|| {
            LongSound_setBufferSizePref_seconds(entero("maximumViewablePart")?);
            Ok(())
        })(),
        _ => return None,
    })
}
