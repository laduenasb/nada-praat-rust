// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_audio.cpp y melder/melder_audio.cpp, Copyright (C) 1992-2026 Paul Boersma.
//! Preparación de Sound_playPart y adaptación de canales de la salida waveOut.
use super::Aviso;
#[path = "longsound_audio.rs"]
mod longsound_audio;
pub use longsound_audio::prepara_ventana_larga;
use praat_melder::error::{throw, Context, MelderError, R};
use praat_objetos::{clases::Sound, enums::kSound_windowShape};
use praat_ordenes::{
    comun::{messageName, Melder_iround, Melder_iround_tieDown},
    fon::{Matrix_getWindowSamplesX, Sound_extractPart, Sound_resample},
};

pub const SILENCIO_ANTES_WINDOWS: f64 = 0.0;
pub const SILENCIO_DESPUES_WINDOWS: f64 = 0.1;

/// Bloque PCM de 16 bits, con los canales intercalados por fotograma.
pub struct ReproduccionPcm {
    pub frecuencia: i64,
    pub canales: usize,
    pub muestras: Vec<i16>,
    tmin: f64,
    tmax: f64,
    dt: f64,
    t1: f64,
    i1: i64,
    fotogramas_sonido: i64,
    silencio_antes: i64,
}

impl ReproduccionPcm {
    pub fn intervalo(&self) -> (f64, f64) { (self.tmin, self.tmax) }

    pub fn fotogramas(&self) -> usize {
        self.muestras.len() / self.canales
    }

    /// La fase 1 antecede a MelderAudio_play16 e ignora el valor devuelto.
    pub fn avisa_inicio(&self, aviso: Option<&Aviso>) {
        if let Some(aviso) = aviso {
            aviso(1, self.tmin, self.tmax, self.tmin);
        }
    }

    /// Traduce melderPlayCallback. Al terminar, el backend debe marcar que ya
    /// dejó de sonar antes de llamar a este método.
    pub fn avisa(&self, aviso: Option<&Aviso>, fotogramas_reproducidos: i64, suena: bool) -> bool {
        let tiempo = if fotogramas_reproducidos <= self.silencio_antes {
            self.tmin
        } else if fotogramas_reproducidos >= self.silencio_antes + self.fotogramas_sonido {
            self.tmax
        } else {
            self.t1 + (self.i1 as f64 - 1.5 + fotogramas_reproducidos as f64
                - self.silencio_antes as f64) * self.dt
        };
        let fase = if suena { 2 } else { 3 };
        aviso.map_or(true, |aviso| aviso(fase, self.tmin, self.tmax, tiempo) != 0)
    }

    /// Reordena el bloque como MelderAudio_play16 cuando waveOut acepta el
    /// reintento en estéreo. Los canales sobrantes van al último grupo.
    pub fn convierte_a_estereo(&mut self) -> R<()> {
        let fotogramas = self.fotogramas();
        if self.canales == 1 {
            self.muestras.try_reserve_exact(fotogramas).map_err(error_buffer)?;
            self.muestras.resize(fotogramas * 2, 0);
            for i in (0..fotogramas).rev() {
                let valor = self.muestras[i];
                self.muestras[2 * i] = valor;
                self.muestras[2 * i + 1] = valor;
            }
        } else if self.canales > 2 {
            for i in 0..fotogramas {
                let inicio = i * self.canales;
                let mitad = inicio + self.canales / 2;
                let promedio = |canal: &[i16]| {
                    let suma: i64 = canal.iter().map(|&valor| i64::from(valor)).sum();
                    (suma / canal.len() as i64) as i16
                };
                let izquierda = promedio(&self.muestras[inicio..mitad]);
                let derecha = promedio(&self.muestras[mitad..inicio + self.canales]);
                self.muestras[2 * i] = izquierda;
                self.muestras[2 * i + 1] = derecha;
            }
            self.muestras.truncate(fotogramas * 2);
        }
        self.canales = 2;
        Ok(())
    }
}

/// MelderAudio_getOutputBestSampleRate para Windows.
pub fn frecuencia_de_salida_windows(frecuencia: i64) -> i64 {
    match frecuencia {
        8000 | 11025 | 16000 | 22050 | 32000 | 44100 | 48000 | 96000 => frecuencia,
        _ => 44100,
    }
}

fn error_buffer(_: std::collections::TryReserveError) -> MelderError {
    MelderError("Not enough memory to prepare the sound output buffer.".into())
}

fn fotogramas_de_silencio(frecuencia: i64, segundos: f64) -> R<i64> {
    let fotogramas = (frecuencia as f64 * segundos).trunc();
    if !(0.0..i64::MAX as f64).contains(&fotogramas) {
        return throw("Invalid duration of output silence.");
    }
    Ok(fotogramas as i64)
}

/// Sound_playPart hasta la llamada a MelderAudio_play16. Detiene el sonido
/// anterior tras el posible remuestreo y antes de buscar muestras, aun si
/// la selección resulta vacía. El backend usa los avisos de ReproduccionPcm.
pub fn prepara_reproduccion_windows(
    me: &Sound,
    tmin: f64,
    tmax: f64,
    silencio_antes: f64,
    silencio_despues: f64,
    detener_anterior: impl FnOnce(),
) -> R<Option<ReproduccionPcm>> {
    (|| -> R<Option<ReproduccionPcm>> {
        let frecuencia = Melder_iround(1.0 / me.dx)?;
        let preferida = frecuencia_de_salida_windows(frecuencia);
        if preferida != frecuencia {
            let parte = Sound_extractPart(me, tmin, tmax, kSound_windowShape::RECTANGULAR, 1.0, true)?;
            let remuestreado = Sound_resample(&parte, preferida as f64, 20)?;
            return prepara_reproduccion_windows(
                &remuestreado, tmin, tmax, silencio_antes, silencio_despues, detener_anterior,
            );
        }

        detener_anterior();
        let (mut i1, mut i2) = (0, 0);
        let fotogramas_sonido = Matrix_getWindowSamplesX(me, tmin, tmax, &mut i1, &mut i2)?;
        if fotogramas_sonido < 1 {
            return Ok(None);
        }

        let silencio_antes = fotogramas_de_silencio(frecuencia, silencio_antes)?;
        let silencio_despues = fotogramas_de_silencio(frecuencia, silencio_despues)?;
        let fotogramas = silencio_antes.checked_add(fotogramas_sonido)
            .and_then(|n| n.checked_add(silencio_despues));
        let longitud = fotogramas.and_then(|n| n.checked_mul(me.ny))
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| MelderError("The sound output buffer is too large.".into()))?;
        let canales = me.ny as usize;
        let mut muestras = Vec::new();
        muestras.try_reserve_exact(longitud).map_err(error_buffer)?;
        muestras.resize(silencio_antes as usize * canales, 0);
        let filas: Vec<_> = (1..=canales).map(|canal| me.z.row(canal)).collect();
        for i in i1..=i2 {
            for fila in &filas {
                let valor = Melder_iround_tieDown(fila[(i - 1) as usize] * 32768.0)?;
                muestras.push(valor.clamp(-32768, 32767) as i16);
            }
        }
        muestras.resize(longitud, 0);

        Ok(Some(ReproduccionPcm {
            frecuencia, canales, muestras, tmin, tmax, dt: me.dx, t1: me.x1,
            i1, fotogramas_sonido, silencio_antes,
        }))
    })().context(|| format!("{}: not played.", messageName(me)))
}
