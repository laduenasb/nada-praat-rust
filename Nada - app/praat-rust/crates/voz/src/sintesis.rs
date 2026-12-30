// SPDX-License-Identifier: GPL-3.0-or-later
// Praat 7.0.04, dwtools/SpeechSynthesizer.cpp. Copyright (C) 2011-2025 David Weenink, 2012,2013,2015-2026 Paul Boersma
//! SpeechSynthesizer_generateSynthesisData y synthCallback: la única entrada a crate::espeak_ng, de una en una.
//! Como en Praat, el estado de espeak sigue vivo de una síntesis a la siguiente del mismo programa.
use crate::{espeak_ng::{apoyo::{self, a0, bytes, texto, Lanzado}, speech::*, synthdata::LookupPhonemeTable, synthesize::DoVoiceChange, tipos::*, translate::option_phoneme_events, voices::{espeak_ng_SetVoiceByName, voice}},
    textgrid::Evento, SpeechSynthesizer};
use std::{panic::{catch_unwind, resume_unwind, AssertUnwindSafe}, ptr::null_mut, sync::Mutex};

/// Lo que rellena synthCallback en el SpeechSynthesizer.
#[derive(Default)]
struct Datos { onda: Vec<i16>, frecuencia: f64, eventos: Vec<Evento> }

#[allow(non_snake_case, non_upper_case_globals)]
unsafe fn synthCallback(wav: *mut i16, numsamples: i32, mut events: *mut espeak_EVENT) -> i32 {
    if wav.is_null() { return 1 }
    let me = &mut *((*events).user_data as *mut Datos);
    while (*events).type_ != espeakEVENT_LIST_TERMINATED {
        let e = &*events;
        if e.type_ == espeakEVENT_SAMPLERATE { me.frecuencia = e.id.number as f64 }
        else {
            let id = match e.type_ {
                espeakEVENT_MARK | espeakEVENT_PLAY => texto(e.id.name),
                espeakEVENT_PHONEME => { let mut n = [0i8; 9]; n[..8].copy_from_slice(&e.id.string); utf8(bytes(a0(&raw mut n))) }
                _ => e.id.number.to_string(),
            };
            me.eventos.push(Evento { tipo: e.type_, posicion: e.text_position, longitud: e.length, ms: e.audio_position, muestra: e.sample, id, unico: e.unique_identifier });
        }
        events = events.add(1);
    }
    me.onda.extend_from_slice(std::slice::from_raw_parts(wav, numsamples.max(0) as usize));
    0
}
/// Melder_peek8to32_u: espeak puede cortar un signo a los 8 bytes.
fn utf8(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }

/// SpeechSynthesizer_generateSynthesisData: muestras de 16 bits, su frecuencia y la tabla de sucesos.
/// `reloj`: los segundos que daría time (NULL), semilla del ruido de espeak; None, los de ahora.
pub fn genera(me: &SpeechSynthesizer, texto: &str, reloj: Option<i64>) -> Result<(Vec<i16>, f64, Vec<Evento>), String> {
    static UNO: Mutex<()> = Mutex::new(());
    let _uno = UNO.lock().unwrap_or_else(|e| e.into_inner());
    let mut datos = Box::<Datos>::default();
    let r = catch_unwind(AssertUnwindSafe(|| unsafe { apoyo::RELOJ = reloj; dentro(me, texto, &raw mut *datos) }));
    let r = match r {
        Ok(r) => r,
        Err(e) => match e.downcast::<Lanzado>() { Ok(l) => Err(l.0), Err(e) => resume_unwind(e) },
    };
    r.map_err(|e| { unsafe { espeak_ng_Terminate(); } format!("{e}\nSpeechSynthesizer: synthesis data not generated.") })?;
    Ok((datos.onda, datos.frecuencia, datos.eventos))
}
unsafe fn dentro(me: &SpeechSynthesizer, texto: &str, datos: *mut Datos) -> Result<(), String> {
    espeak_ng_InitializePath(null_mut());
    let mut context: *mut espeak_ng_ERROR_CONTEXT_ = null_mut();
    let status = espeak_ng_Initialize(&raw mut context);
    if status != ENS_OK { return Err(format!("Internal eSpeak error. {status}")) }
    let mut synth_flags = 0;
    if me.entrada == 3 { synth_flags |= espeakSSML }
    if me.entrada != 1 { synth_flags |= espeakPHONEMES }
    option_phoneme_events = espeakINITIALIZE_PHONEME_EVENTS;
    if me.cod_salida == 2 { option_phoneme_events |= espeakINITIALIZE_PHONEME_IPA }
    espeak_ng_SetParameter(espeakRATE, me.velocidad as i32, 0);
    espeak_ng_SetParameter(espeakPITCH, (49.5 / std::f64::consts::LOG10_2).mul_add(praat_numeros::log10(me.tono), 49.5) as i32, 0);
    espeak_ng_SetParameter(espeakRANGE, (me.rango * 49.5) as i32, 0);
    let mut nombre = format!("{}+{}\0", me.idioma.codigo, me.voz.codigo.rsplit('/').next().unwrap());
    espeak_ng_SetVoiceByName(nombre.as_mut_ptr() as *mut i8);
    espeak_ng_SetParameter(espeakWORDGAP, apoyo::d2i32(me.pausa * 100.0), 0);
    espeak_ng_SetParameter(espeakCAPITALS, 0, 0);
    espeak_ng_SetParameter(espeakPUNCTUATION, espeakPUNCT_NONE, 0);
    espeak_ng_InitializeOutput(ENOUTPUT_MODE_SYNCHRONOUS, 2048, null_mut());
    espeak_SetSynthCallback(Some(synthCallback));
    if me.fonemas.nombre != me.idioma.nombre {
        let mut codigo = format!("{}\0", me.fonemas.codigo);
        let i = LookupPhonemeTable(codigo.as_mut_ptr() as *mut i8);
        if i > 0 { (*voice).phoneme_tab_ix = i; DoVoiceChange(voice); }
    }
    // Windows: el texto va en UTF-16.
    let mut w: Vec<u16> = texto.encode_utf16().chain([0]).collect(); let mut unico = 0u32;
    espeak_ng_Synthesize(w.as_mut_ptr() as *mut u8, w.len() as u64, 0, POS_CHARACTER, 0, (synth_flags | espeakCHARS_WCHAR) as u32, &raw mut unico, datos as *mut u8);
    espeak_ng_Terminate();
    Ok(())
}
