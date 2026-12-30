// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/praat_Tiers.cpp, fon/praat_uvafon_init.cpp y fon/PitchTier_to_Sound.cpp,
//! fon/Pitch_to_Sound.cpp, fon/PointProcess_and_Sound.cpp, fon/Manipulation.cpp.
//! Copyright (C) Paul Boersma, David Weenink.
//! PLAY_EACH genera y reproduce cada objeto antes del siguiente.
//! dwtools/praat_David_init.cpp, dwtools/praat_BSS_init.cpp y dwtools/Sound_extensions.cpp.
//! dwtools/KlattGrid.cpp, dwtools/praat_KlattGrid_init.cpp y dwtools/SpeechSynthesizer.cpp.
use super::{de_clase, uno};
use crate::Valor;
use praat_objetos::clases::{MixingMatrix, KlattGrid, SpeechSynthesizer};
use praat_ordenes::comun::messageName;
use praat_algoritmos::dwtools::Spectrum_extensions::Spectrum_shiftFrequencies;
use crate::{Sound_play_seleccion, Context, R, throw};
use praat_objetos::clases::{Pitch, PitchTier, PointProcess, Manipulation, Sound};
use praat_ordenes::fon::*;

fn reproduce_sonidos(funcion: &str, v: &[(String, Valor)]) -> R<()> {
    let campo = |nombre: &str| v.iter().find(|x| x.0 == nombre).map(|x| &x.1);
    let objetos = de_clase("Sound");
    if objetos.is_empty() { return throw("No Sound selected."); }
    let espera = objetos.len() > 1;
    for o in objetos {
        let (salida, desde, hasta) = {
            let datos = o.me.borrow();
            let Some(s) = datos.as_any().downcast_ref::<Sound>() else { return throw("Selection changed!"); };
            let salida = match funcion {
                "PLAY_EACH__Sound_playOneChannel" => {
                    let Some(Valor::Entero(c)) = campo("channel") else { return throw("Missing channel."); };
                    if *c < 1 || *c > s.ny {
                        return throw(format!("{}: there is no channel {}. Sound has only {} channel{}.",
                            messageName(s), c, s.ny, if s.ny > 1 { "s" } else { "" }));
                    }
                    Sound_extractChannel(s, *c)?
                }
                "PLAY_ONE_AND_ONE__Sound_MixingMatrix_play" => {
                    let matriz = uno("MixingMatrix")?;
                    let objeto = matriz.me.borrow();
                    let Some(m) = objeto.as_any().downcast_ref::<MixingMatrix>() else { return throw("Selection changed!"); };
                    praat_ordenes::dw::Sound_MixingMatrix_mixPart(s, m, s.xmin, s.xmax)
                        .context(|| format!("{}: not played.", messageName(s)))?
                }
                "PLAY_EACH__Sound_playAsFrequencyShifted" => {
                    let (Some(Valor::Real(hz)), Some(Valor::Real(fs)), Some(Valor::Entero(profundidad))) =
                        (campo("frequencyShift"), campo("samplingFrequency"), campo("samplePrecision"))
                        else { return throw("Missing frequency shift parameters."); };
                    (|| {
                        let espectro = Sound_to_Spectrum(s, true)?;
                        let nuevo = Spectrum_shiftFrequencies(&espectro, *hz, *fs / 2.0, *profundidad)?;
                        Spectrum_to_Sound(&nuevo)
                    })().context(|| format!("{} not played with frequencies shifted.", messageName(s)))?
                }
                _ => return throw("Unknown playback command."),
            };
            (salida, s.xmin, s.xmax)
        };
        Sound_play_seleccion(&salida, desde, hasta, espera)?;
    }
    Ok(())
}

fn ajustes_klatt(v: &[(String, Valor)]) -> R<praat_ordenes::ui::Args> {
    use praat_ordenes::registro::{registro, Tipo};
    let f = &registro().funciones["PLAY_KlattGrid_playSpecial"];
    let mut a = praat_ordenes::ui::Args { funcion: &f.nombre, v: Vec::new() };
    for campo in &f.campos {
        let nombre = campo.variable.as_str();
        let Some((_, valor)) = v.iter().find(|(n,_)| n == nombre) else {
            return throw(format!("Missing field {nombre}."));
        };
        match (&campo.tipo, valor) {
            (Tipo::Real, Valor::Real(_)) | (Tipo::Boolean, Valor::Logico(_)) |
            (Tipo::Integer | Tipo::Choice, Valor::Entero(_) | Valor::Opcion(_, _)) => (),
            _ => return throw(format!("Invalid field {nombre}.")),
        }
        a.v.push((nombre, valor.clone()));
    }
    Ok(a)
}

pub(super) fn ejecuta(funcion: &str, v: &[(String, Valor)]) -> Option<R<()>> {
    let clase = match funcion {
        "PLAY_KlattGrid_play" | "PLAY_KlattGrid_playSpecial" => "KlattGrid",
        "PLAY_EACH__SpeechSynthesizer_playText" => "SpeechSynthesizer",
        "PLAY_EACH__Sound_playOneChannel" | "PLAY_EACH__Sound_playAsFrequencyShifted" |
        "PLAY_ONE_AND_ONE__Sound_MixingMatrix_play" => return Some(reproduce_sonidos(funcion, v)),
        "PLAY_Pitch_play" | "PLAY_Pitch_hum" => "Pitch",
        "PLAY_PitchTier_play" | "PLAY_PitchTier_hum" | "PLAY_PitchTier_playSine" => "PitchTier",
        "PLAY_PointProcess_play" | "PLAY_PointProcess_hum" => "PointProcess",
        "PLAY_Manipulation_play_lpc" | "PLAY_Manipulation_play_overlapAdd" => "Manipulation",
        _ => return None,
    };
    Some((|| {
        let objetos = de_clase(clase);
        let espera = objetos.len() > 1;
        if objetos.is_empty() { return throw(format!("No {clase} selected.")); }
        for o in objetos {
            // No retener RefMut durante un aviso de reproducción o una espera.
            let genera = || -> R<(Sound, f64, f64)> {
                let mut datos = o.me.borrow_mut();
                let objeto = datos.as_any_mut();
                if let Some(me) = objeto.downcast_mut::<KlattGrid>() {
                    if funcion == "PLAY_KlattGrid_playSpecial" {
                        praat_ordenes::a_mano::klattgrid::opciones_especiales(me, &ajustes_klatt(v)?, false);
                    } else {
                        praat_algoritmos::dwtools::KlattGrid::KlattGrid_setDefaultPlayOptions(me);
                    }
                    return crate::prepara_klatt(me);
                }
                if let Some(me) = objeto.downcast_mut::<SpeechSynthesizer>() {
                    let Some((_,Valor::Texto(texto))) = v.iter().find(|(n,_)| n == "text")
                        else { return throw("Missing text."); };
                    let (s,_,_) = praat_ordenes::dw::SpeechSynthesizer_to_Sound(me, texto, false, false)?;
                    let (a,b) = (s.xmin, s.xmax);
                    return Ok((s, a, b));
                }
                if let Some(p) = objeto.downcast_mut::<Pitch>() {
                    let sonido = Pitch_to_Sound(p, p.xmin, p.xmax, funcion == "PLAY_Pitch_hum")?;
                    return Ok((sonido, p.xmin, p.xmax));
                }
                if let Some(p) = objeto.downcast_mut::<PitchTier>() {
                    let sonido = if funcion == "PLAY_PitchTier_playSine" {
                        PitchTier_to_Sound_sine(p, p.xmin, p.xmax, 44100.0)?
                    } else {
                        PitchTier_to_Sound_pulseTrain(p, 44100.0, 0.7, 0.05, 30, funcion == "PLAY_PitchTier_hum")?
                    };
                    return Ok((sonido, p.xmin, p.xmax));
                }
                if let Some(p) = objeto.downcast_mut::<PointProcess>() {
                    let sonido = if funcion == "PLAY_PointProcess_hum" {
                        PointProcess_to_Sound_hum(p)?
                    } else {
                        PointProcess_to_Sound_pulseTrain(p, 44100.0, 0.7, 0.05, 30)?
                    };
                    return Ok((sonido, p.xmin, p.xmax));
                }
                if let Some(m) = objeto.downcast_mut::<Manipulation>() {
                    let metodo = if funcion == "PLAY_Manipulation_play_lpc" {
                        Manipulation_PITCH_LPC
                    } else { Manipulation_OVERLAPADD };
                    let sonido = Manipulation_to_Sound(m, metodo)?;
                    let (a, b) = (sonido.xmin, sonido.xmax);
                    return Ok((sonido, a, b));
                }
                throw("Selection changed!")
            };
            let (sonido, a, b) = genera().context(|| format!("{}: not played.", o.title))?;
            Sound_play_seleccion(&sonido, a, b, espera)?;
        }
        Ok(())
    })())
}
