// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/LongSound.cpp, LongSound_playPart. Copyright (C) Paul Boersma, David Weenink, Erez Volk.
//! Comparte con Sound los avisos y la entrega de PCM. LongSound interpola linealmente.
use super::*;
use praat_objetos::longsound::LongSound;
use praat_ordenes::fon::{LongSound_haveWindow, Sampled_getWindowSamples};

pub fn prepara_ventana_larga(me: &mut LongSound, tmin: f64, tmax: f64) -> R<Option<ReproduccionPcm>> {
    (|| -> R<Option<ReproduccionPcm>> {
        if !me.sampleRate.is_finite() || me.sampleRate <= 0.0 || me.numberOfChannels < 1 {
            return throw("Bad sound format.");
        }
        if !LongSound_haveWindow(me, tmin, tmax)? {
            return throw(format!("Sound too long ({} seconds).", praat_melder::ftoa::double(tmax - tmin)));
        }
        let (mut i1, mut i2) = (0, 0);
        let n = Sampled_getWindowSamples(me, tmin, tmax, &mut i1, &mut i2);
        if n < 2 { return Ok(None); }
        let frecuencia = frecuencia_de_salida_windows(me.sampleRate as i64);
        let directo = frecuencia as f64 == me.sampleRate;
        let nuevo_n = if directo { n } else {
            (n as f64 * frecuencia as f64 / me.sampleRate - 1.0) as i64
        };
        if nuevo_n <= 0 { return Ok(None); }

        let preferencias = crate::ajustes_audio::salida();
        let antes = fotogramas_de_silencio(frecuencia, preferencias.antes)?;
        let despues = fotogramas_de_silencio(frecuencia, preferencias.despues)?;
        let canales = me.numberOfChannels as usize;
        let error = || MelderError("Invalid LongSound buffer size.".into());
        let indice = |i: i64| usize::try_from(i).ok().and_then(|n| n.checked_mul(canales)).ok_or_else(error);
        let origen = indice(i1 - me.imin)?;
        let fin = origen.checked_add(indice(n)?).ok_or_else(error)?;
        let entrada = me.buffer.get(origen..fin).ok_or_else(error)?;
        let total = nuevo_n.checked_add(antes).and_then(|n| n.checked_add(despues)).ok_or_else(error)?;
        let mut muestras = Vec::new();
        let elementos = indice(total)?;
        muestras.try_reserve_exact(elementos).map_err(error_buffer)?;
        muestras.resize(elementos, 0i16);
        let salida = &mut muestras[indice(antes)?..indice(antes + nuevo_n)?];
        let dt = 1.0 / frecuencia as f64;
        if directo {
            salida.copy_from_slice(entrada);
        } else {
            for (i, grupo) in salida.chunks_exact_mut(canales).enumerate() {
                let t = me.x1 + i as f64 * dt;
                let x = (t - me.x1) * me.sampleRate;
                let base = (x as usize).min(n as usize - 1);
                let fraccion = x - base as f64;
                // En el extremo, el original puede leer tras la última muestra
                // seleccionada. Nunca se lee otra ventana ni fuera del búfer.
                let siguiente = (base + 1).min(n as usize - 1);
                for (c, valor) in grupo.iter_mut().enumerate() {
                    let a = entrada[base * canales + c] as f64;
                    let b = entrada[siguiente * canales + c] as f64;
                    *valor = ((1.0 - fraccion) * a + fraccion * b) as i16;
                }
            }
        }
        Ok(Some(ReproduccionPcm {
            frecuencia, canales, muestras, tmin, tmax, dt,
            t1: if directo { me.x1 } else { me.x1 + i1 as f64 / me.sampleRate },
            i1: if directo { i1 } else { 0 },
            fotogramas_sonido: nuevo_n, silencio_antes: antes,
        }))
    })().context(|| format!("{}: not played.", messageName(me)))
}
