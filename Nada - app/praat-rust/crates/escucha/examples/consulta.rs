// SPDX-License-Identifier: GPL-3.0-or-later
//! Hace los trabajos de pruebas/comparar.py: uno por línea, con los campos separados por tabuladores.
use praat_escucha::{SpeechRecognizer::*, TextGrid_Sound::*};
use praat_melder::{ftoa, throw, R};
use praat_objetos::clases::*;

/// Un WAV de 16 bits, como lo lee Praat.
fn sonido(ruta: &str) -> R<Sound> {
    let b = std::fs::read(ruta).or_else(|e| throw(format!("{ruta}: {e}")))?;
    let (canales, fs) = (u16::from_le_bytes([b[22], b[23]]) as i64, u32::from_le_bytes([b[24], b[25], b[26], b[27]]) as f64);
    let i = b.windows(4).position(|w| w == b"data").unwrap() + 8; let nx = ((b.len() - i) / 2) as i64 / canales;
    let mut me = praat_algoritmos::fon::Sound_create(canales, 0.0, nx as f64 / fs, nx, 1.0 / fs, 0.5 / fs);
    for (k, x) in b[i..].chunks_exact(2).enumerate().take((nx * canales) as usize) { me.z.row_mut(k % canales as usize + 1)[k / canales as usize] = i16::from_le_bytes([x[0], x[1]]) as f64 / 32768.0 }
    me.name = Some(std::path::Path::new(ruta).file_stem().unwrap().to_string_lossy().into_owned());
    Ok(me)
}
fn escribe(g: &TextGrid) {
    for t in &g.tiers.as_ref().unwrap().items {
        let t: &IntervalTier = t.as_any().downcast_ref().unwrap();
        println!("{} {}", t.name.as_deref().unwrap_or(""), t.intervals.at.len());
        for i in &t.intervals.at { println!("{} {} {}", ftoa::double(i.xmin), ftoa::double(i.xmax), i.text.as_deref().unwrap_or("")) }
    }
}
/// Un TextGrid con un tier, y una frontera si `corte` no es 0.
fn rejilla(s: &Sound, corte: f64, nombre: &str) -> TextGrid {
    let mut g = TextGrid::default(); g.xmin = s.xmin; g.xmax = s.xmax; g.name = s.name.clone();
    let mut t = IntervalTier::default(); t.xmin = s.xmin; t.xmax = s.xmax; t.name = Some(nombre.into());
    let mut a = s.xmin; for b in [corte, s.xmax] { if b != 0.0 { let mut i = TextInterval::default(); i.xmin = a; i.xmax = b; i.text = Some(String::new()); t.intervals.at.push(i); a = b } }
    g.tiers.get_or_insert_with(Default::default).items.push(Box::new(t)); g
}
fn trabajo(c: &[&str]) -> R<()> {
    let mut s = sonido(c[1])?;
    let n = |i: usize| c[i].parse::<f64>().unwrap(); let e = |i: usize| c[i].parse::<i64>().unwrap(); let si = |i: usize| c[i] == "yes";
    let mueve: f64 = n(2); if mueve != 0.0 { s.xmin += mueve; s.xmax += mueve; s.x1 += mueve }
    match c[0] {
        "silero" => escribe(&Sound_to_TextGrid_speechActivity_silero(&s, n(3), n(4), n(5), n(6), c[7], c[8])?),
        "hablantes" => {
            // tier con una frontera en c[9] si no es 0; el intervalo, c[10]
            let mut g = rejilla(&s, n(9), c[11]);
            TextGrid_Sound_diarizeInterval(&mut g, &s, 1, e(10), e(3), si(4), c[7], c[8], n(5), n(6))?; escribe(&g)
        }
        // modelo, idioma, 2002 si es voraz, veces
        "whisper" => {
            VORAZ.store(c[5] == "2002", std::sync::atomic::Ordering::Relaxed);
            let mut r = SpeechRecognizer_create(c[3], c[4])?;
            for _ in 0..e(6) { println!("{}", SpeechRecognizer_recognize(&mut r, &s, VAD_DE_LA_ORDEN)?.fullTranscription.text) }
        }
        // modelo, idioma, voraz, corte, intervalo, tier, y los trece últimos de la orden
        "intervalo" => {
            VORAZ.store(c[5] == "2002", std::sync::atomic::Ordering::Relaxed);
            let mut g = rejilla(&s, n(6), c[8]);
            TextGrid_Sound_transcribeInterval(&mut g, &s, 1, e(7), c[3], c[4], si(9), si(10), (n(11), n(12), n(13), n(14)), si(15), Hablantes { maxNumSpeakers: e(16), allowSpeakersOverlap: si(17), clusterThreshold: n(18), segmentationStep: n(19) })?; escribe(&g)
        }
        // Un SpeechRecognizer que deja de servir cuando otro no se puede crear
        "gastado" => {
            let mut r = SpeechRecognizer_create(c[3], c[4])?; if SpeechRecognizer_create(c[3], "Dutch").is_err() | SpeechRecognizer_create("no-esta-tiny.bin", "Dutch").is_err() { println!("falla") }
            println!("{}", SpeechRecognizer_recognize(&mut r, &s, VAD_DE_LA_ORDEN)?.fullTranscription.text)
        }
        "listas" => { for x in theCurrentSpeechRecognizerModelNames().iter().chain(&theSpeechRecognizerLanguageNames()) { println!("{x}") } }
        _ => { return throw(format!("No conozco {}", c[0])) }
    }
    Ok(())
}
fn main() {
    let t = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    if let Some(p) = std::env::args().nth(2) { pon_carpeta_de_preferencias(p.into()) }
    for (i, l) in t.lines().enumerate() {
        println!("#{i}"); TRAZA.set(Some(vec![]));
        let r = trabajo(&l.split('\t').collect::<Vec<_>>());
        for a in praat_escucha::avisos() { println!("Aviso: {a}") }
        for t in TRAZA.take().unwrap_or_default() { println!("Símbolo: {}; {}: \"{}\" {} {} {}", t.0, t.1, t.2, ftoa::double(t.3), ftoa::double(t.4), ftoa::double(t.5)) }
        if let Err(e) = r { println!("Error: {}", e.0.replace('\n', "\nError: ")) }
    }
}
