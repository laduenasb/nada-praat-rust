// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/SpeechSynthesizer.cpp (David Weenink; las órdenes que no sintetizan), fon/praat_SpeechRecognizer.cpp, y las órdenes de Sound y TextGrid
//! que usan reconocimiento de voz (fon/praat_Sound.cpp, fon/praat_TextGrid_init.cpp; Paul Boersma, Anastasia Shchupak).
use super::*;
use crate::clases::Clase;
use praat_escucha::{SpeechRecognizer as oye, TextGrid_Sound as tgs};
use praat_objetos::{clases::*, thing::Data};
use praat_voz::{Propiedad, CATALOGO};
use std::{cell::RefCell, rc::{Rc, Weak}};

fn tabla(columnas: &[&str], filas: &[Propiedad], celdas: impl Fn(&Propiedad) -> Vec<String>) -> R<Table> {
    let mut me = Table_createWithColumnNames(filas.len() as i64, &columnas.iter().map(|x| x.to_string()).collect::<Vec<_>>())?;
    for (i, p) in filas.iter().enumerate() { for (j, x) in celdas(p).iter().enumerate() { Table_setStringValue(&mut me, i as i64 + 1, j as i64 + 1, x); } }
    Ok(me)
}
/// classSpeechSynthesizer_initClass: ya ordenadas por nombre.
fn idiomas() -> R<Table> { tabla(&["language name", "ISO 639 family/language code", "(internal index)"], &CATALOGO.idiomas, |p| vec![p.nombre.clone(), p.codigo.into(), p.indice.to_string()]) }
fn voces() -> R<Table> {
    tabla(&["voice name", "gender", "age", "variant", "(internal name)", "(internal index)"], &CATALOGO.voces,
        |p| vec![p.nombre.clone(), p.genero.clone(), p.edad.clone(), p.variante.clone(), p.codigo.rsplit('/').next().unwrap_or("").into(), p.indice.to_string()])
}
/// Las listas de los formularios.
pub fn lista(expresion: &str) -> Option<Vec<String>> {
    Some(match expresion.trim_end_matches(" [ i ]") {
        "theSpeechSynthesizerLanguageNames" => CATALOGO.idiomas.iter().map(|p| p.nombre.clone()).collect(),
        "theSpeechSynthesizerVoiceNames" => CATALOGO.voces.iter().map(|p| p.nombre.clone()).collect(),
        "theSpeechRecognizerLanguageNames ( )" => oye::theSpeechRecognizerLanguageNames(),
        "constSTRVEC ( )" => vec![],   // la rellena el formulario al abrirse
        _ => return None,
    })
}
/// SpeechSynthesizer_checkAndRepairLanguageAndVoiceNames
pub fn repara(me: &mut SpeechSynthesizer) -> R<()> {
    let iguales = me.d_languageName == me.d_phonemeSetName;
    let r = |e: String| praat_melder::MelderError(e.trim_end_matches("\nSpeechSynthesizer not created.").into());
    let mut v = praat_voz::SpeechSynthesizer::crear(s(&me.d_languageName), s(&me.d_voiceName)).map_err(r)?;
    me.d_languageName = Some(v.idioma.nombre.clone()); me.d_voiceName = Some(v.voz.nombre.clone());
    if iguales { me.d_phonemeSetName = me.d_languageName.clone() }
    else { me.d_phonemeSetName = { v.conjunto(s(&me.d_phonemeSetName)).map_err(r)?; Some(v.fonemas.nombre.clone()) } }
    Ok(())
}
pub fn SpeechSynthesizer_create(languageName: &str, voiceName: &str) -> R<SpeechSynthesizer> {
    let mut me = SpeechSynthesizer { d_languageName: Some(languageName.into()), d_voiceName: Some(voiceName.into()), d_phonemeSetName: Some(languageName.into()), ..Default::default() };
    repara(&mut me).context(|| "SpeechSynthesizer not created.".into())?;
    me.d_inputTextFormat = 3; me.d_inputPhonemeCoding = 1; me.d_estimateSpeechRate = true;
    SpeechSynthesizer_setSpeechOutputSettings(&mut me, 44100.0, 0.01, 1.0, 1.0, 175.0, 2);
    Ok(me)
}
fn SpeechSynthesizer_setSpeechOutputSettings(me: &mut SpeechSynthesizer, samplingFrequency: f64, wordGap: f64, pitchAdjustment: f64, pitchRange: f64, wordsPerMinute: f64, outputPhonemeCoding: i32) {
    me.d_samplingFrequency = samplingFrequency; me.d_wordGap = wordGap;
    me.d_pitchAdjustment = Melder_clipped(0.5, pitchAdjustment, 2.0); me.d_pitchRange = Melder_clipped(0.0, pitchRange, 2.0);
    me.d_wordsPerMinute = Melder_clipped(80.0, if wordsPerMinute <= 0.0 { 175.0 } else { wordsPerMinute }, 450.0); me.d_outputPhonemeCoding = outputPhonemeCoding;
}
/// v1_info; la codificación de salida la mira Praat en la de entrada.
pub fn info_SpeechSynthesizer(me: &SpeechSynthesizer) {
    info_Daata(me);
    for l in [format!("Language: {}", s(&me.d_languageName)), format!("Voice: {}", s(&me.d_voiceName)), format!("Phoneme set: {}", s(&me.d_phonemeSetName)),
        format!("Input text format: {}", match me.d_inputTextFormat { 1 => "text only", 2 => "phonemes only", _ => "tagged text" }),
        format!("Input phoneme coding: {}", if me.d_inputPhonemeCoding == 1 { "Kirshenbaum" } else { "???" }), format!("Sampling frequency: {} Hz", d(me.d_samplingFrequency)), format!("Word gap: {} s", d(me.d_wordGap)),
        format!("Pitch multiplier: {} (0.5-2.0)", d(me.d_pitchAdjustment)), format!("Pitch range multiplier: {} (0.0-2.0)", d(me.d_pitchRange)),
        format!("Speaking rate: {} words per minute{}", d(me.d_wordsPerMinute), if me.d_estimateSpeechRate { " (but estimated from speech if possible)" } else { " (fixed)" }),
        format!("Output phoneme coding: {}", match me.d_inputPhonemeCoding { 1 => "Kirshenbaum", 2 => "IPA", _ => "???" })] { MelderInfo_writeLine(&l) }
}
pub fn info_SpeechRecognizer(me: &SpeechRecognizer) {
    info_Daata(me);
    for l in oye::SpeechRecognizer::sin_contexto(me.d_modelName.clone(), me.d_languageName.clone()).info().lines() { MelderInfo_writeLine(l) }
}

/// my whisperContext: en Praat va en el objeto (ni se copia ni se guarda); aquí, al lado de cada objeto vivo.
type Contexto = (Weak<RefCell<Box<dyn Data>>>, oye::SpeechRecognizer);
thread_local! { static CONTEXTOS: RefCell<Vec<Contexto>> = const { RefCell::new(Vec::new()) }; }
fn con_contexto<T>(o: &Obj, f: impl FnOnce(&mut oye::SpeechRecognizer) -> T) -> T {
    let mut m = CONTEXTOS.with(|v| { let mut v = v.borrow_mut(); v.retain(|x| x.0.strong_count() > 0); v.iter().position(|x| Weak::ptr_eq(&x.0, &Rc::downgrade(o))).map(|i| v.swap_remove(i).1) })
        .unwrap_or_else(|| { let me = ver::<SpeechRecognizer>(o); oye::SpeechRecognizer::sin_contexto(me.d_modelName.clone(), me.d_languageName.clone()) });
    let r = f(&mut m);
    CONTEXTOS.with(|v| v.borrow_mut().push((Rc::downgrade(o), m)));
    r
}
fn prepara(c: &Ctx) {
    oye::pon_carpeta_de_preferencias(praat_interprete::interprete::carpeta_de_preferencias().into());
    oye::VORAZ.store(c.h.depura.get() == 2002, std::sync::atomic::Ordering::Relaxed);
}
/// Los avisos de escucha, haya acabado bien o mal.
fn avisa<T>(r: R<T>) -> R<T> { for a in praat_escucha::avisos() { Melder_warning(&a) } r }

pub fn apunta(t: &mut Tabla) {
    t.insert("CREATE_ONE__TabulateSpeechSynthesizerLanguageProperties", |c| c.nuevo(idiomas()?, "theSpeechSynthesizerLanguageProperties"));
    t.insert("CREATE_ONE__TabulateSpeechSynthesizerVoiceProperties", |c| c.nuevo(voces()?, "theSpeechSynthesizerVoiceProperties"));
    t.insert("CREATE_ONE__SpeechSynthesizer_create", |c| {
        let me = SpeechSynthesizer_create(c.a.s("languageName"), c.a.s("voiceName"))?;
        let nombre = format!("{}_{}", s(&me.d_languageName), s(&me.d_voiceName));
        c.nuevo(me, &nombre)
    });
    t.insert("WINDOW_SpeechSynthesizer_viewAndEdit", |c| {
        let n = |lista: &[Propiedad], v: &str| Some(lista[c.a.i(v) as usize - 1].nombre.clone());
        let o = c.uno::<SpeechSynthesizer>(); let me = &mut *cambia::<SpeechSynthesizer>(&o.0);
        me.d_languageName = n(&CATALOGO.idiomas, "languageIndex"); me.d_voiceName = n(&CATALOGO.voces, "voiceIndex"); me.d_phonemeSetName = n(&CATALOGO.idiomas, "phonemeSetIndex");
        repara(me)
    });
    t.insert("MODIFY_EACH__SpeechSynthesizer_setTextInputSettings", |c| {
        let f = c.a.i("inputTextFormat") as i32;
        c.modifica_cada::<SpeechSynthesizer>(|_, o| {
            let me = &mut *cambia::<SpeechSynthesizer>(o);
            me.d_inputTextFormat = f;
            me.d_inputPhonemeCoding = 1;
            Ok(())
        })
    });
    crate::modifica!(t, "MODIFY_EACH__SpeechSynthesizer_estimateSpeechRateFromSpeech", SpeechSynthesizer, |me, a| {
        me.d_estimateSpeechRate = a.b("estimate");
    });
    t.insert("MODIFY_EACH__SpeechSynthesizer_speechOutputSettings", |c| {
        let (tono, rango) = (c.a.r("pitchMultiplier"), c.a.r("pitchRangeMultiplier"));
        if !(0.5..=2.0).contains(&tono) { return throw("The pitch multiplier should be between 0.5 and 2.0.") }
        if !(0.0..=2.0).contains(&rango) { return throw("The pitch range multiplier should be between 0.0 and 2.0.") }
        c.modifica_cada::<SpeechSynthesizer>(|c, o| {
            SpeechSynthesizer_setSpeechOutputSettings(&mut cambia::<SpeechSynthesizer>(o), c.a.r("samplingFrequency"), c.a.r("wordGap").max(0.0), tono, rango, c.a.r("wordsPerMinute"), c.a.i("outputPhonemeCodes") as i32);
            Ok(())
        })
    });
    t.insert("MODIFY_EACH__SpeechSynthesizer_setSpeechOutputSettings", |c| {
        let tono = 1.5 / 99.0 * c.a.i("pitchAdjustment_0_99").clamp(0, 99) as f64 + 0.5;
        let rango = c.a.i("pitchRange_0_99").clamp(0, 99) as f64 / 49.5;
        c.modifica_cada::<SpeechSynthesizer>(|c, o| {
            let me = &mut *cambia::<SpeechSynthesizer>(o);
            SpeechSynthesizer_setSpeechOutputSettings(me, c.a.r("samplingFrequency"), c.a.r("wordGap").max(0.0), tono, rango, c.a.i("wordsPerMinute") as f64, c.a.i("outputPhonemeCodes") as i32);
            me.d_estimateSpeechRate = c.a.b("estimateWordsPerMinute");
            Ok(())
        })
    });

    t.insert("CONVERT_EACH_TO_ONE__SpeechSynthesizer_to_Sound", |c| {
        let con_tabla = c.h.depura.get() == -2;
        for (o, nombre) in c.todos::<SpeechSynthesizer>() {
            let (sonido, tg, tabla) = SpeechSynthesizer_to_Sound(&ver::<SpeechSynthesizer>(&o), c.a.s("text"), c.a.b("wantTextGrid"), con_tabla)?;
            if let Some(x) = tg { c.nuevo(x, &nombre)? }
            if let Some(x) = tabla { c.nuevo(x, &nombre)? }
            c.nuevo(sonido, &nombre)?;
        }
        Ok(())
    });
    // Se sintetiza (y da sus errores), pero aún no suena: falta melder_play.
    t.insert("PLAY_EACH__SpeechSynthesizer_playText", |c| {
        for (o, _) in c.todos::<SpeechSynthesizer>() { SpeechSynthesizer_to_Sound(&ver::<SpeechSynthesizer>(&o), c.a.s("text"), false, false)?; }
        Melder_casual("Play text: sintetizado, sin reproducir (praat-rust todavía no suena)."); Ok(())
    });
    t.insert("QUERY_ONE_FOR_AUTOSTRING__SpeechSynthesizer_getPhonemesFromText", |c| { let x = SpeechSynthesizer_getPhonemesFromText(&ver::<SpeechSynthesizer>(&c.uno::<SpeechSynthesizer>().0), c.a.s("text"), false)?; c.informa(&x); Ok(()) });
    t.insert("QUERY_ONE_FOR_AUTOSTRING__SpeechSynthesizer_getPhonemesFromTextSpaceSeparated", |c| { let x = SpeechSynthesizer_getPhonemesFromText(&ver::<SpeechSynthesizer>(&c.uno::<SpeechSynthesizer>().0), c.a.s("text"), true)?; c.informa(&x); Ok(()) });
    t.insert("CONVERT_ONE_AND_ONE_TO_ONE__SpeechSynthesizer_TextGrid_to_Sound", |c| {
        let ((me, n), (you, _)) = (c.uno::<SpeechSynthesizer>(), c.uno::<TextGrid>());
        let (sonido, tg) = SpeechSynthesizer_TextGrid_to_Sound(&ver::<SpeechSynthesizer>(&me), &ver::<TextGrid>(&you), c.a.i("tierNumber"), c.a.i("intervalNumber"), c.a.b("createAnnotations"))?;
        if let Some(x) = tg { c.nuevo(x, &n)? }
        c.nuevo(sonido, &n)
    });
    t.insert("CONVERT_ONE_AND_ONE_AND_ONE_TO_ONE__SpeechSynthesizer_Sound_TextGrid_align", |c| {
        let ((me, _), (you, n), (him, _)) = (c.uno::<SpeechSynthesizer>(), c.uno::<Sound>(), c.uno::<TextGrid>());
        let r = SpeechSynthesizer_Sound_TextGrid_align(&mut cambia::<SpeechSynthesizer>(&me), &ver::<Sound>(&you), &ver::<TextGrid>(&him), c.a.i("tierNumber"), c.a.i("fromInterval"), c.a.i("toInterval"),
            c.a.r("silenceThreshold_dB"), c.a.r("minimumSilenceDuration"), c.a.r("minimumSoundingDuration"))?;
        c.nuevo(r, &format!("{n}_aligned"))
    });
    t.insert("CONVERT_ONE_AND_ONE_AND_ONE_TO_ONE__SpeechSynthesizer_Sound_TextGrid_align2", |c| {
        if !(c.a.r("trimDuration") >= 0.0) { return throw("The \"Silence trim duration\" should not be negative.") }
        let ((me, _), (you, _), (him, n)) = (c.uno::<SpeechSynthesizer>(), c.uno::<Sound>(), c.uno::<TextGrid>());
        let r = SpeechSynthesizer_Sound_TextGrid_align2(&ver::<SpeechSynthesizer>(&me), &ver::<Sound>(&you), &ver::<TextGrid>(&him), c.a.i("tierNumber"), c.a.i("fromInterval"), c.a.i("toInterval"),
            c.a.r("silenceThreshold_dB"), c.a.r("minimumSilenceDuration"), c.a.r("minimumSoundingDuration"), c.a.r("trimDuration"))?;
        c.nuevo(r, &format!("{n}_aligned"))
    });
    t.insert("MODIFY_TextGrid_Sound_alignInterval", |c| {
        let (me, you) = (c.uno::<TextGrid>(), c.uno::<Sound>());
        TextGrid_anySound_alignInterval(&mut cambia::<TextGrid>(&me.0), &*ver::<Sound>(&you.0), c.a.i("tierNumber"), c.a.i("intervalNumber"), c.a.s("language"), c.a.b("includeWords"), c.a.b("includePhonemes"))?;
        avisa_cambio(c, &me.0);
        Ok(())
    });
    t.insert("CREATE_ONE__SpeechRecognizer_create", |c| {
        prepara(c);
        let (m, l) = (c.a.s("modelName").to_string(), c.a.s("languageName").to_string());
        let hecho = avisa(oye::SpeechRecognizer_create(&m, &l))?;
        let mut me = SpeechRecognizer { d_modelName: hecho.d_modelName.clone(), d_languageName: hecho.d_languageName.clone(), ..Default::default() };
        me.name = Some(format!("{m}_{l}"));
        c.nuevo(me, "")?;
        let o = c.h.ultimo_objeto();
        CONTEXTOS.with(|v| v.borrow_mut().push((Rc::downgrade(&o), hecho)));
        Ok(())
    });
    t.insert("QUERY_ONE_FOR_STRING__SpeechRecognizer_getModelName", |c| { let x = s(&ver::<SpeechRecognizer>(&c.uno::<SpeechRecognizer>().0).d_modelName).to_string(); c.informa(&x); Ok(()) });
    t.insert("QUERY_ONE_FOR_STRING__SpeechRecognizer_getLanguageName", |c| { let x = s(&ver::<SpeechRecognizer>(&c.uno::<SpeechRecognizer>().0).d_languageName).to_string(); c.informa(&x); Ok(()) });
    t.insert("QUERY_ONE_AND_ONE_FOR_STRING__SpeechRecognizer_Sound_recognize", |c| {
        prepara(c);
        let (me, you) = (c.uno::<SpeechRecognizer>(), c.uno::<Sound>());
        let r = avisa(con_contexto(&me.0, |x| oye::SpeechRecognizer_recognize(x, &ver::<Sound>(&you.0), oye::VAD_DE_LA_ORDEN)))?;
        c.informa(&r.fullTranscription.text); Ok(())
    });
    t.insert("SETTINGS__SpeechRecognizerSettings", |c| {
        for (h, v) in [(&oye::HILOS_TRANSCRIBIR, "maxNumberOfThreadsForTranscription"), (&oye::HILOS_HABLANTES, "maxNumberOfThreadsForDiarization")] { h.store(c.a.i(v).max(0) as usize, std::sync::atomic::Ordering::Relaxed) }
        Ok(())
    });
    t.insert("CONVERT_EACH_TO_ONE__Sound_to_TextGrid_speechActivity_silero", |c| {
        for o in c.todos::<Sound>() {
            let r = avisa(tgs::Sound_to_TextGrid_speechActivity_silero(&ver::<Sound>(&o.0), c.a.r("speechProbabilityThreshold"), c.a.r("minNonSpeechDuration"), c.a.r("minSpeechDuration"), c.a.r("speechPad"), c.a.s("nonSpeechLabel"), c.a.s("speechLabel")))?;
            c.nuevo(r, &o.1)?;
        }
        Ok(())
    });
    t.insert("MODIFY_TextGrid_Sound_diarizeInterval", |c| {
        let (me, you) = (c.uno::<TextGrid>(), c.uno::<Sound>());
        let r = tgs::TextGrid_Sound_diarizeInterval(&mut cambia::<TextGrid>(&me.0), &ver::<Sound>(&you.0), c.a.i("tierNumber"), c.a.i("intervalNumber"), c.a.i("maxNumSpeakers"), c.a.b("allowSpeakersOverlap"),
            c.a.s("nonSpeechLabel"), c.a.s("speechLabel"), c.a.r("clusterThreshold"), c.a.r("segmentationStep"));
        avisa(r)?;
        avisa_cambio(c, &me.0);
        Ok(())
    });
    t.insert("MODIFY_TextGrid_Sound_transcribeInterval", |c| {
        prepara(c);
        let (me, you) = (c.uno::<TextGrid>(), c.uno::<Sound>());
        let r = tgs::TextGrid_Sound_transcribeInterval(&mut cambia::<TextGrid>(&me.0), &ver::<Sound>(&you.0), c.a.i("tierNumber"), c.a.i("intervalNumber"), c.a.s("modelName"), c.a.s("languageName"), c.a.b("includeWords"),
            c.a.b("useVad"), (c.a.r("speechProbabilityThreshold"), c.a.r("minNonSpeechDuration"), c.a.r("minSpeechDuration"), c.a.r("speechPad")), c.a.b("includeDiarization"),
            tgs::Hablantes { maxNumSpeakers: c.a.i("maxNumSpeakers"), allowSpeakersOverlap: c.a.b("allowSpeakersOverlap"), clusterThreshold: c.a.r("clusterThreshold"), segmentationStep: c.a.r("segmentationStep") });
        avisa(r)?;
        avisa_cambio(c, &me.0);
        Ok(())
    });
}
