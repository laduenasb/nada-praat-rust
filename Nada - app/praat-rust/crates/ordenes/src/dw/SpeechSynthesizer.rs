// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/SpeechSynthesizer.cpp (David Weenink, Paul Boersma): de texto a sonido con los objetos de Praat. La síntesis está en ../voz.
use super::*;
use crate::{comun::*, fon::*, stat::*};
use praat_objetos::clases::*;
use praat_voz::{textgrid, Propiedad, Sesion, CATALOGO};

fn motor(me: &SpeechSynthesizer) -> R<praat_voz::SpeechSynthesizer> {
    // SpeechSynthesizer_getLanguageCode, getPhonemeSetCode y getVoiceCode. El de la voz empieza con «: » en la fuente.
    let nombre = messageName(me);
    let busca = |v: &'static [Propiedad], n: &Option<String>, que: &str, code: &str| -> R<&'static Propiedad> {
        v.iter().find(|p| p.nombre == s(n)).map_or_else(|| throw(format!("{que}{}\".", s(n))).context(|| format!("{nombre}: Cannot find {code} code.")), Ok)
    };
    Ok(praat_voz::SpeechSynthesizer {
        idioma: busca(&CATALOGO.idiomas, &me.d_languageName, "Cannot find language \"", "language")?, voz: busca(&CATALOGO.voces, &me.d_voiceName, ": Cannot find voice \"", "voice")?,
        fonemas: busca(&CATALOGO.idiomas, &me.d_phonemeSetName, "Cannot find phoneme set \"", "phoneme set")?,
        entrada: me.d_inputTextFormat as i32, cod_entrada: me.d_inputPhonemeCoding as i32, cod_salida: me.d_outputPhonemeCoding as i32, frecuencia: me.d_samplingFrequency,
        pausa: me.d_wordGap, tono: me.d_pitchAdjustment, rango: me.d_pitchRange, velocidad: me.d_wordsPerMinute, estimar: me.d_estimateSpeechRate,
    })
}
type Sintesis = (Vec<i16>, f64, Vec<textgrid::Evento>);
fn SpeechSynthesizer_generateSynthesisData(me: &SpeechSynthesizer, text: &str) -> R<Sintesis> {
    praat_voz::sintesis::genera(&motor(me).context(|| "SpeechSynthesizer: synthesis data not generated.".into())?, text, None).map_err(MelderError)
}
fn buffer_to_Sound(wav: &[i16], samplingFrequency: f64) -> R<Sound> {
    (|| {
        let dx = 1.0 / samplingFrequency;
        let mut thee = Sound_create(1, 0.0, wav.len() as f64 * dx, wav.len() as i64, dx, dx / 2.0)?;
        for (z, v) in thee.z.cells.iter_mut().zip(wav) { *z = *v as f64 / 32768.0 }
        Ok(thee)
    })().context(|| "Sound not created from synthesizer data.".into())
}
/// Table_to_TextGrid
fn a_textgrid(eventos: &[textgrid::Evento], text: &str, xmin: f64, xmax: f64) -> R<TextGrid> {
    (|| {
        let mut thee = TextGrid_create(xmin, xmax, "sentence clause word phoneme", "")?;
        for (i, capa) in textgrid::tabla_a_textgrid(eventos, text, xmin, xmax).map_err(MelderError)?.into_iter().enumerate() {
            tramos(&mut thee, i as i64 + 1).intervals.at = capa.iter().map(|t| TextInterval_create(t.xmin, t.xmax, &t.texto)).collect::<R<_>>()?;
        }
        Ok(thee)
    })().context(|| "TextGrid not created from Table with events.".into())
}
/// my d_events, con Table_setEventTypeString.
fn a_tabla(eventos: &[textgrid::Evento]) -> R<Table> {
    let mut me = Table_createWithColumnNames(eventos.len() as i64, &["time", "type", "type-t", "t-pos", "length", "a-pos", "sample", "id", "uniq"].map(String::from))?;
    for (i, e) in eventos.iter().enumerate() {
        for (j, x) in [d(e.tiempo()), e.tipo.to_string(), e.tipo_texto().into(), e.posicion.to_string(), e.longitud.to_string(), e.ms.to_string(), e.muestra.to_string(), e.id.clone(), e.unico.to_string()].iter().enumerate() { Table_setStringValue(&mut me, i as i64 + 1, j as i64 + 1, x); }
    }
    Ok(me)
}
pub fn SpeechSynthesizer_getPhonemesFromText(me: &SpeechSynthesizer, text: &str, separateBySpaces: bool) -> R<String> {
    (|| {
        let (wav, hz, eventos) = SpeechSynthesizer_generateSynthesisData(me, text)?;
        let (Some(a), Some(b)) = (eventos.first(), eventos.last()) else { return throw("There are no phonemes in the tier.") };
        let tmax = wav.len() as f64 * (1.0 / hz);
        let tg = a_textgrid(&eventos, text, a.tiempo().max(0.0), b.tiempo().min(tmax))?;
        let v: Vec<&str> = tramo(&tg, 4).intervals.at.iter().map(|t| s(&t.text)).collect();
        praat_voz::salida::concatenar(&v, separateBySpaces).map_err(|e| MelderError(e.into()))
    })().context(|| "Phonemes not generated.".into())
}
/// Con el TextGrid y la tabla de sucesos, si se piden.
pub fn SpeechSynthesizer_to_Sound(me: &SpeechSynthesizer, text: &str, con_textgrid: bool, con_tabla: bool) -> R<(Sound, Option<TextGrid>, Option<Table>)> {
    (|| {
        let (wav, hz, eventos) = SpeechSynthesizer_generateSynthesisData(me, text)?;
        let mut thee = buffer_to_Sound(&wav, hz)?;
        if me.d_samplingFrequency != hz { thee = Sound_resample(&thee, me.d_samplingFrequency, 50)?; }
        let tg = if con_textgrid {
            let (Some(a), Some(b)) = (eventos.first(), eventos.last()) else { return throw("TextGrid not created from Table with events.") };
            let tg1 = a_textgrid(&eventos, text, a.tiempo().min(thee.xmin), thee.xmax.max(b.tiempo()))?;
            Some(TextGrid_extractPart(&tg1, thee.xmin, thee.xmax, false)?)
        } else { None };
        let tabla = if con_tabla { Some(a_tabla(&eventos)?) } else { None };
        Ok((thee, tg, tabla))
    })().context(|| "SpeechSynthesizer: text not converted to Sound.".into())
}

/// En la fuente las dos tablas no se usan (la traducción estaba por hacer) y el resultado sale vacío; nadie la llama.
#[allow(dead_code)]
fn ipa_to_kirshenbaum(_text: &str) -> String {
    const ipaksymbols: [(char, char); 60] = [
        ('a', 'a'), ('b', 'b'), ('c', 'c'), ('d', 'd'), ('e', 'e'), ('f', 'f'), ('g', 'g'), ('ɡ', 'g'), ('h', 'h'), ('i', 'i'), ('j', 'j'), ('k', 'k'), ('l', 'l'), ('m', 'm'), ('n', 'n'), ('o', 'o'),
        ('p', 'p'), ('q', 'q'), ('ɹ', 'r'), ('s', 's'), ('t', 't'), ('u', 'u'), ('v', 'v'), ('w', 'w'), ('x', 'x'), ('y', 'y'), ('z', 'z'), ('ɑ', 'A'), ('β', 'B'), ('ç', 'C'), ('ð', 'D'), ('ɛ', 'E'),
        ('ɢ', 'G'), ('ħ', 'H'), ('ɪ', 'I'), ('ɩ', 'I'), ('ɟ', 'J'), ('ɫ', 'L'), ('ʟ', 'L'), ('ɬ', 'L'), ('ɱ', 'M'), ('ŋ', 'N'), ('ɔ', 'O'), ('Φ', 'P'), ('ɣ', 'Q'), ('ɚ', 'R'), ('ʀ', 'R'), ('ʃ', 'S'),
        ('θ', 'T'), ('ʊ', 'U'), ('ɷ', 'U'), ('ʌ', 'V'), ('œ', 'W'), ('χ', 'X'), ('ø', 'Y'), ('ʒ', 'Z'), ('ʔ', '?'), ('ə', '@'), ('æ', '&'), ('ɾ', '*'),
    ];
    const ipaksymbols2: [(char, &str); 11] = [
        ('ʙ', "b"), ('ɓ', "b"), ('ɗ', "d"), ('ʇ', "t"), ('ɬ', "s"), ('ɮ', "z"), ('ʀ', "r"), ('ɾ', "*"), ('ɺ', "*"), ('ʗ', "c"), ('ʖ', "l"),
    ];
    let _ = (ipaksymbols, ipaksymbols2);
    String::new()
}
