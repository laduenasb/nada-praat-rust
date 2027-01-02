// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/SpeechRecognizer.cpp (Anastasia Shchupak, 2025, 2026): lo que hay entre Praat y whisper.cpp.
use crate::diarize::{self, Diarizador, DiarizeParams};
use crate::silero::{self, VadParams};
use crate::whisper::{self, Contexto};
use praat_algoritmos::comun::require;
use praat_melder::{throw, Context, R};
use praat_numeros::kar::*;
use praat_objetos::clases::Sound;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::RwLock;

/// struct SpeechSegment
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpeechSegment { pub text: String, pub tmin: f64, pub tmax: f64 }
impl SpeechSegment { pub fn nuevo(text: &str, tmin: f64, tmax: f64) -> Self { SpeechSegment { text: text.into(), tmin, tmax } } }

/// resampleForWhisper: a 16 kHz y a 32 bits; solo cuenta el primer canal.
pub(crate) fn resampleForWhisper(sound: &Sound) -> R<Vec<f32>> {
    let r = praat_algoritmos::fon::Sound_resample(sound, 16000.0, 50)?;
    Ok(r.z.row(1).iter().map(|x| *x as f32).collect())
}
/// static_cast <int> (x * 1000.0); fuera de rango, el procesador da el menor entero.
fn milisegundos(x: f64) -> i32 { let y = x * 1000.0; if y > -2147483649.0 && y < 2147483648.0 { y as i32 } else { i32::MIN } }
pub(crate) fn vad_params(speechProbabilityThreshold: f64, minNonSpeechDuration: f64, minSpeechDuration: f64, speechPad: f64) -> VadParams {
    VadParams { threshold: speechProbabilityThreshold as f32, min_speech_duration_ms: milisegundos(minSpeechDuration), min_silence_duration_ms: milisegundos(minNonSpeechDuration), speech_pad_ms: milisegundos(speechPad), ..Default::default() }
}

#[allow(clippy::too_many_arguments)]
pub fn doSileroVad(sound: &Sound, speechProbabilityThreshold: f64, minNonSpeechDuration: f64, minSpeechDuration: f64, speechPad: f64, nonSpeechLabel: &str, speechLabel: &str) -> R<Vec<SpeechSegment>> {
    let (soundStart, soundEnd) = (sound.xmin, sound.xmax);
    let samples32 = resampleForWhisper(sound)?;
    (|| -> R<Vec<SpeechSegment>> {
        let mut vad = silero::carga_incluido()?;
        let segs = vad.segmentos(vad_params(speechProbabilityThreshold, minNonSpeechDuration, minSpeechDuration, speechPad), &samples32)?;
        // Los tiempos pasan por float (whisper_vad_segments_get_segment_t0).
        let segs: Vec<(f64, f64)> = segs.iter().map(|s| (s.0 as f32 as f64 / 100.0, s.1 as f32 as f64 / 100.0)).collect();
        let mut r = vec![];
        for (i, &(t0, t1)) in segs.iter().enumerate() {
            let previousEnd = if i == 0 { soundStart } else { segs[i - 1].1 };
            if t0 > previousEnd { r.push(SpeechSegment::nuevo(nonSpeechLabel, previousEnd, t0)) }
            r.push(SpeechSegment::nuevo(speechLabel, t0, t1));
            if i == segs.len() - 1 && t1 < soundEnd { r.push(SpeechSegment::nuevo(nonSpeechLabel, t1, soundEnd)) }
        }
        if segs.is_empty() { r.push(SpeechSegment::nuevo(nonSpeechLabel, soundStart, soundEnd)) }
        Ok(r)
    })().or_else(vacia).context(|| "Voice Activity not detected for sound.".into())
}

/// Preferencias SpeechRecognizer.maxNumberOfThreadsForTranscription y …ForDiarization; 0: la mitad de los procesadores.
pub static HILOS_TRANSCRIBIR: AtomicUsize = AtomicUsize::new(0);
pub static HILOS_HABLANTES: AtomicUsize = AtomicUsize::new(0);
pub fn SpeechRecognizer_setMaxNumberOfThreadsForTranscription(numberOfThreads: usize) { HILOS_TRANSCRIBIR.store(numberOfThreads, Relaxed) }
pub fn SpeechRecognizer_setMaxNumberOfThreadsForDiarization(numberOfThreads: usize) { HILOS_HABLANTES.store(numberOfThreads, Relaxed) }
pub fn SpeechRecognizer_getMaxNumberOfThreadsForTranscription() -> usize { HILOS_TRANSCRIBIR.load(Relaxed) }
pub fn SpeechRecognizer_getMaxNumberOfThreadsForDiarization() -> usize { HILOS_HABLANTES.load(Relaxed) }
fn hilos(p: &AtomicUsize) -> usize { match p.load(Relaxed) { 0 => std::thread::available_parallelism().map_or(1, |n| n.get()) / 2, n => n } }

/// Los intervalos de cada hablante. (En Praat, los tiempos salen de números de 32 bits.)
pub fn doDiarization(sound: &Sound, maxNumSpeakers: i64, allowSpeakersOverlap: bool, clusterThreshold: f64, segmentationStep: f64, nonSpeechLabel: &str, speechLabel: &str) -> R<Vec<Vec<SpeechSegment>>> {
    let samples32 = resampleForWhisper(sound)?;
    (|| -> R<Vec<Vec<SpeechSegment>>> {
        let d = Diarizador::carga(diarize::SEGMENTACION, diarize::EMBEDDING)?;
        let p = DiarizeParams { n_threads: hilos(&HILOS_HABLANTES), max_speakers: maxNumSpeakers as i32, max_simultaneous_speakers: if allowSpeakersOverlap { 2 } else { 1 }, cluster_threshold: clusterThreshold as f32, seg_step_ratio: segmentationStep as f32, ..Default::default() };
        let (segs, n) = d.full(&p, &samples32)?;
        Ok((0..n).map(|i| {
            let (mut r, mut desde) = (vec![], sound.xmin);
            for s in segs.iter().filter(|s| s.speaker == i) {
                let (tmin, tmax) = (s.start as f64, s.end as f64);
                if tmin > desde { r.push(SpeechSegment::nuevo(nonSpeechLabel, desde, tmin)) }
                r.push(SpeechSegment::nuevo(speechLabel, tmin, tmax)); desde = tmax;
            }
            if desde < sound.xmax { r.push(SpeechSegment::nuevo(nonSpeechLabel, desde, sound.xmax)) }
            r
        }).collect())
    })().or_else(vacia).context(|| "Diarization failed.".into())
}

/// Cuántas veces se ha vaciado theGgmlMemoryPool: al fallar algo, Praat suelta la memoria de todos los SpeechRecognizer que haya.
static VACIADOS: AtomicUsize = AtomicUsize::new(0);
fn vacia<T>(e: praat_melder::MelderError) -> R<T> { VACIADOS.fetch_add(1, Relaxed); Err(e) }
/// Melder_debug == 2002: elegir siempre el símbolo más probable en vez de buscar por haces.
pub static VORAZ: AtomicBool = AtomicBool::new(false);

/// Melder_preferencesFolder: la pone quien arranca el programa.
static PREFERENCIAS: RwLock<Option<PathBuf>> = RwLock::new(None);
pub fn pon_carpeta_de_preferencias(p: PathBuf) { *PREFERENCIAS.write().unwrap() = Some(p) }
/// theWhisperModelsFolder: la carpeta models/whispercpp de las preferencias, que se crea si no está.
pub fn theWhisperModelsFolder() -> Option<PathBuf> { let p = PREFERENCIAS.read().unwrap().as_ref()?.join("models").join("whispercpp"); std::fs::create_dir_all(&p).ok()?; Some(p) }
pub fn theCurrentSpeechRecognizerModelNames() -> Vec<String> { theWhisperModelsFolder().and_then(|p| praat_numeros::strvec::fileNames_STRVEC(&format!("{}/*.bin", p.display())).ok()).unwrap_or_default() }
/// Los nombres de los idiomas por orden. Praat para antes del último número, así que falta el cantonés.
pub fn theSpeechRecognizerLanguageNames() -> Vec<String> {
    let l: Vec<String> = whisper::tablas::IDIOMAS[..99].iter().map(|l| l.1[..1].to_uppercase() + &l.1[1..]).collect();
    std::iter::once("Autodetect language".into()).chain(praat_numeros::sort::sort_STRVEC(&l)).collect()
}
pub const NO_MODELS: &str = "Found no Whisper-cpp models to do speech recognition with.\nYou can install them into the subfolder “whispercpp” of the folder “models” in the Praat preferences folder.";

/// class SpeechRecognizer. Al copiarlo o leerlo de un archivo, Praat no pone whisperContext, y ya no sirve para transcribir.
pub struct SpeechRecognizer { pub d_modelName: Option<String>, pub d_languageName: Option<String>, whisperContext: Option<Contexto>, vaciados: usize }
impl SpeechRecognizer {
    pub fn sin_contexto(modelName: Option<String>, languageName: Option<String>) -> Self { SpeechRecognizer { d_modelName: modelName, d_languageName: languageName, whisperContext: None, vaciados: 0 } }
    /// Las líneas que v1_info añade a las de Daata.
    pub fn info(&self) -> String { format!("Model: {}\nLanguage: {}\n", self.d_modelName.as_deref().unwrap_or(""), self.d_languageName.as_deref().unwrap_or("")) }
}

pub fn SpeechRecognizer_create(modelName: &str, languageName: &str) -> R<SpeechRecognizer> {
    (|| -> R<SpeechRecognizer> {
        if modelName.contains(".en.bin") {
            require(languageName.contains("Autodetect") || languageName.contains("English"), || format!("Model {modelName} cannot be used for {languageName} transcription. Either select a multilingual model (the model name does not include .en) or select \"Autodetect language\"/\"English\" from the language list."))?;
        }
        let cabezas = [("tiny.en", "tiny_en"), ("tiny", "tiny"), ("base.en", "base_en"), ("base", "base"), ("small.en", "small_en"), ("small", "small"), ("medium.en", "medium_en"), ("medium", "medium"),
            ("large-v3-turbo", "large_v3_turbo"), ("turbo", "large_v3_turbo"), ("large-v3", "large_v3"), ("large-v2", "large_v2"), ("large-v1", "large_v1"), ("large", "large_v1")]
            .iter().find(|m| modelName.contains(m.0)).map(|m| whisper::tablas::cabezas(m.1));
        let modelPath = format!("{}/{modelName}", theWhisperModelsFolder().map_or(String::new(), |p| p.display().to_string()));
        let vaciados = VACIADOS.load(Relaxed);
        let Some(ctx) = Contexto::de_archivo(std::path::Path::new(&modelPath), cabezas)? else { return throw(format!("Cannot create Whisper context from: {modelPath}. Model file not found?")) };
        Ok(SpeechRecognizer { d_modelName: Some(modelName.into()), d_languageName: Some(languageName.into()), whisperContext: Some(ctx), vaciados })
    })().or_else(vacia).context(|| "SpeechRecognizer not created.".into())
}

/// (useVad, speechProbabilityThreshold, minNonSpeechDuration, minSpeechDuration, speechPad); `None` sin VAD.
pub type Vad = Option<(f64, f64, f64, f64)>;
fn SpeechRecognizer_runWhisper(me: &mut SpeechRecognizer, sound: &Sound, useVad: Vad) -> R<()> {
    let samples32 = resampleForWhisper(sound)?;
    let ctx = me.whisperContext.as_mut().unwrap();
    let language = if ctx.is_multilingual() { match &me.d_languageName {
        Some(l) if !l.contains("Autodetect") => { let mut c = l.chars(); let a = c.next().and_then(|c| char::from_u32(Melder_toLowerCase(c as u32))); whisper::idioma(&(a.map(String::from).unwrap_or_default() + c.as_str())) }
        _ => None,
    } } else { Some("en") };
    let p = whisper::Params { voraz: VORAZ.load(Relaxed), n_threads: hilos(&HILOS_TRANSCRIBIR), vad: useVad.map(|v| vad_params(v.0, v.1, v.2, v.3)), language };
    (|| -> R<()> { if ctx.full(&p, &samples32)? != 0 { return throw("Whisper failed to process audio") } Ok(()) })()
        .or_else(vacia).context(|| "Whisper run out of memory. SpeechRecognizer objects are no longer usable and must be recreated.".into())
}

fn endsWithTerminalPunctuation(t: &str) -> bool { t.ends_with(['.', '!', '?', '。', '！', '？']) }
fn alfanum(c: char) -> bool { Melder_isAlphanumeric(c as u32) }
fn isPurePunctuation(t: &str) -> bool { !t.is_empty() && !t.chars().any(alfanum) }
/// Melder_assert: en Praat cierra el programa; aquí es un error.
fn asegura(bien: bool, que: &str) -> R<()> { if bien { Ok(()) } else { throw(format!("Assertion failed: {que}")) } }

/// Melder_str8IsValidUtf8 y Melder_8to32_e: algo más permisivos que el UTF-8 de Rust (admiten 0xE0 0x80…); lo que no es un carácter sale como U+FFFD.
fn de_utf8(b: &[u8]) -> Option<String> {
    let mut r = String::new(); let mut i = 0;
    while i < b.len() {
        let k = b[i] as u32; i += 1;
        let (n, mut c) = match k { 0..=0x7F => (0, k), 0x80..=0xC1 => return None, 0xC2..=0xDF => (1, k & 0x1F), 0xE0..=0xEF => (2, k & 0x0F), 0xF0..=0xF4 => (3, k & 0x07), _ => return None };
        for _ in 0..n { let x = *b.get(i)? as u32; if x & 0xC0 != 0x80 { return None } c = c << 6 | x & 0x3F; i += 1 }
        r.push(char::from_u32(c).unwrap_or('\u{FFFD}'));
    }
    Some(r)
}

thread_local! { /// Si hay lista, se apunta cada símbolo: segmento, sitio, texto, t_dtw, t0 y t1. Praat.exe lo escribe siempre en stderr (se dejaron un TRACE).
    pub static TRAZA: std::cell::RefCell<Option<Vec<(usize, usize, String, f64, f64, f64)>>> = const { std::cell::RefCell::new(None) }; }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WhisperTranscription { pub fullTranscription: SpeechSegment, pub words: Vec<SpeechSegment>, pub sentences: Vec<SpeechSegment> }

pub fn SpeechRecognizer_recognize(me: &mut SpeechRecognizer, sound: &Sound, useVad: Vad) -> R<WhisperTranscription> {
    (|| -> R<WhisperTranscription> {
        if me.vaciados != VACIADOS.load(Relaxed) { me.whisperContext = None }
        require(me.whisperContext.is_some(), || "This SpeechRecognizer object is not usable anymore as it ran out of memory. Please remove it and create a new one.".into())?;
        SpeechRecognizer_runWhisper(me, sound, useVad)?;
        let ctx = me.whisperContext.as_ref().unwrap();
        if ctx.result_all.is_empty() {
            let x = |t: &str| SpeechSegment::nuevo(t, sound.xmin, sound.xmax);
            return Ok(WhisperTranscription { fullTranscription: x("[BLANK_AUDIO]"), words: vec![x("BLANKAUDIO")], sentences: vec![x("[BLANK_AUDIO]")] })
        }
        let useVad = useVad.is_some();
        struct VadSegment { origStart: f64, origEnd: f64, vadStart: f64 }
        let vadSegments: Vec<VadSegment> = ctx.vad_segments.iter().map(|v| VadSegment { origStart: (v.orig_start as f64 / 100.0).min(sound.xmax), origEnd: (v.orig_end as f64 / 100.0).min(sound.xmax), vadStart: v.vad_start as f64 / 100.0 }).collect();
        // El final, en tiempo de VAD, del trozo que contiene vadTime; sin contar los 0.1 s que Whisper añade ni los 0.1 s de ceros.
        let vadSegmentEnd = |vadTime: f64| -> R<f64> {
            asegura(vadTime >= vadSegments[0].vadStart, "vadTime >= vadSegments [1]. vadStart")?;
            let mut k = 0; while k + 1 < vadSegments.len() && vadSegments[k + 1].vadStart <= vadTime { k += 1 }
            Ok(vadSegments[k].vadStart + (vadSegments[k].origEnd - vadSegments[k].origStart))
        };

        // Los símbolos en una lista; los que traen un carácter partido se juntan con los siguientes.
        struct RawToken { text: String, tmax: f64, whisperSegment: usize }
        let mut rawTokens: Vec<RawToken> = vec![]; let mut partialTokenText: Vec<u8> = vec![];
        for (i, seg) in ctx.result_all.iter().enumerate() {
            let mut isFirst = true;
            for (j, t) in seg.tokens.iter().enumerate().filter(|t| t.1.id < ctx.token_eot()) {
                if isFirst {
                    if let Some(ultimo) = rawTokens.last() {
                        // El final del segmento anterior no puede pasar del principio de este.
                        let previousSegment = ultimo.whisperSegment; let mut lastPreserved = rawTokens.len();
                        let mut border = { let (a, b) = (t.t0 as f64 / 100.0, t.t_dtw as f64 / 100.0); if b < a { b } else { a } };
                        let baja = |mut l: usize, border: f64| { while l >= 1 && rawTokens[l - 1].whisperSegment == previousSegment && rawTokens[l - 1].tmax > border { l -= 1 } l };
                        lastPreserved = baja(lastPreserved, border);
                        if useVad && !vadSegments.is_empty() && lastPreserved >= 1 && lastPreserved < rawTokens.len() {
                            let ceiling = vadSegmentEnd(rawTokens[lastPreserved - 1].tmax)?;
                            if ceiling < border { border = ceiling; lastPreserved = baja(lastPreserved, border) }
                        }
                        for r in &mut rawTokens[lastPreserved..] { r.tmax = border }
                    }
                    isFirst = false;
                }
                partialTokenText.extend(ctx.texto(t.id));
                if let Some(text) = de_utf8(&partialTokenText) {
                    TRAZA.with_borrow_mut(|l| if let Some(l) = l {
                        let real = |x: f64| { if !useVad || vadSegments.is_empty() { return x } let mut k = 0; while k + 1 < vadSegments.len() && vadSegments[k + 1].vadStart <= x { k += 1 } x + vadSegments[k].origStart - vadSegments[k].vadStart };
                        l.push((i, j, text.clone(), real(t.t_dtw as f64 / 100.0), real(t.t0 as f64 / 100.0), real(t.t1 as f64 / 100.0)));
                    });
                    rawTokens.push(RawToken { text, tmax: t.t_dtw as f64 / 100.0, whisperSegment: i }); partialTokenText.clear() }
            }
        }

        // De símbolos a palabras: empieza una con cada espacio.
        #[derive(Default)]
        struct WhisperWord { whisperTokens: Vec<(String, f64)>, textWithPunctuation: String, tmax: f64 }
        let mut whisperWords: Vec<WhisperWord> = vec![];
        for rawToken in &rawTokens {
            let isNewWord = rawToken.text.starts_with(' ');
            let isLastWordDash = whisperWords.last().is_some_and(|w| w.textWithPunctuation == "-");
            if (isNewWord || whisperWords.is_empty()) && !isLastWordDash { whisperWords.push(WhisperWord::default()) }
            let word = whisperWords.last_mut().unwrap();
            let text = rawToken.text[isNewWord as usize..].to_string();
            word.textWithPunctuation += &text;
            word.tmax = if !word.whisperTokens.is_empty() && isPurePunctuation(&text) && !text.starts_with([')', ']']) { (word.tmax + rawToken.tmax) / 2.0 } else { rawToken.tmax };
            word.whisperTokens.push((text, rawToken.tmax));
        }
        // Las palabras que acaban a la vez se reparten el tiempo.
        let mut iword = 0;
        while iword < whisperWords.len() {
            let tmax = whisperWords[iword].tmax; let mut k = iword + 1; while k < whisperWords.len() && whisperWords[k].tmax == tmax { k += 1 }
            let n = k - iword;
            if n >= 2 {
                let prevTmax = if iword > 0 { whisperWords[iword - 1].tmax } else { 0.0 }; let interval = (tmax - prevTmax) / n as f64;
                for l in 1..n { whisperWords[iword + l - 1].tmax = interval.mul_add(l as f64, prevTmax) }
            }
            iword = k;
        }

        // Los intervalos, con silencios entre los trozos del VAD.
        let mut wordIntervals: Vec<(String, f64)> = vec![];
        if !useVad || vadSegments.is_empty() { wordIntervals = whisperWords.into_iter().map(|w| (w.textWithPunctuation, w.tmax)).collect() } else {
            let appendSilence = |l: &mut Vec<(String, f64)>, tmax: f64| match l.last_mut() { Some(u) if u.0.is_empty() => u.1 = tmax, _ => l.push((String::new(), tmax)) };
            if vadSegments[0].origStart > sound.xmin { appendSilence(&mut wordIntervals, vadSegments[0].origStart) }
            let ultimo = vadSegments.len() - 1; let mut current = 0;
            for word in whisperWords {
                let tk = &word.whisperTokens; let lastToken = &tk[tk.len() - 1].0;
                let mut first = 0; while first + 1 < tk.len() && isPurePunctuation(&tk[first].0) { first += 1 }
                let lands = current == ultimo || tk[first].1 < vadSegments[current + 1].vadStart && lastToken.chars().next().is_some_and(|c| Melder_isPunctuationOrSymbol(c as u32));
                if !lands { while current < ultimo && word.tmax > vadSegments[current + 1].vadStart { appendSilence(&mut wordIntervals, vadSegments[current + 1].origStart); current += 1 } }
                // appendWord
                let v = &vadSegments[current];
                asegura(word.tmax >= v.vadStart, "word. tmax >= vadSegments [vadSegment]. vadStart")?;
                let tmax = { let a = word.tmax - v.vadStart + v.origStart; if v.origEnd < a { v.origEnd } else { a } };
                if word.textWithPunctuation.is_empty() || word.textWithPunctuation.starts_with(['(', '[']) { appendSilence(&mut wordIntervals, tmax) } else { wordIntervals.push((word.textWithPunctuation, tmax)) }
            }
            if wordIntervals.last().is_some_and(|w| w.1 < sound.xmax) { appendSilence(&mut wordIntervals, sound.xmax) }
        }

        // Las palabras, sin puntuación alrededor, y las frases.
        let (mut sentenceText, mut fullText) = (String::new(), String::new());
        let (mut words, mut sentences): (Vec<SpeechSegment>, Vec<SpeechSegment>) = (vec![], vec![]);
        let (mut sentenceTmin, mut previousWordTmax) = (sound.xmin, sound.xmin); let n = wordIntervals.len();
        for (i, (text, wordTmax)) in wordIntervals.iter().enumerate() {
            let (wordTmin, wordTmax) = (previousWordTmax, *wordTmax); previousWordTmax = wordTmax;
            let clean = text.trim_matches(|c| !alfanum(c) && c != '\'');
            if !text.is_empty() { for t in [&mut sentenceText, &mut fullText] { if !t.is_empty() { t.push(' ') } t.push_str(text) } }
            asegura(wordTmax >= wordTmin, "wordTmax >= wordTmin")?;
            if wordTmax > wordTmin { words.push(SpeechSegment::nuevo(clean, wordTmin, wordTmax)) }
            else if !clean.is_empty() { if let Some(l) = words.last_mut() { l.text = format!("{} {clean}", l.text) } }
            if endsWithTerminalPunctuation(text) || i + 1 == n || (text.is_empty() && sentenceText.is_empty()) {
                if wordTmax > sentenceTmin { sentences.push(SpeechSegment::nuevo(&sentenceText, sentenceTmin, wordTmax)); sentenceText.clear(); sentenceTmin = wordTmax }
                else if let Some(l) = sentences.last_mut() { if !sentenceText.is_empty() { l.text = format!("{} {sentenceText}", l.text) } sentenceText.clear() }
            }
        }
        Ok(WhisperTranscription { fullTranscription: SpeechSegment::nuevo(&fullText, sound.xmin, sound.xmax), words, sentences })
    })().context(|| "Sound not transcribed.".into())
}
/// La orden «Transcribe» de SpeechRecognizer y Sound, con sus valores fijos.
pub const VAD_DE_LA_ORDEN: Vad = Some((0.5, 0.1, 0.25, 0.03));
