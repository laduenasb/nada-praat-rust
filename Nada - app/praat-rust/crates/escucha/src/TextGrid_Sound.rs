// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/TextGrid_Sound.cpp (Anastasia Shchupak): transcribir y separar hablantes en un intervalo; y
//! dwtools/Sound_and_TextGrid_extensions.cpp (David Weenink): Sound_to_TextGrid_speechActivity_silero.
use crate::SpeechRecognizer::*;
use crate::TextGrid::*;
use praat_algoritmos::comun::{messageName, require};
use praat_melder::{throw, Context, R};
use praat_objetos::clases::*;

pub fn splitIntervalIntoWhisperSegments(tier: &mut IntervalTier, tierNumber: i64, originalTmin: f64, originalTmax: f64, segments: &[SpeechSegment]) -> R<()> {
    for (i, segment) in segments.iter().enumerate() {
        let currentTmin = originalTmin + segment.tmin;
        let currentTmax = if i + 1 == segments.len() { originalTmax } else { originalTmin + segment.tmax };
        if i == 0 {
            let n = IntervalTier_hasTime(tier, originalTmin);
            // En un tier nuevo no hay frontera en originalTmin si el intervalo no es el primero: Praat usa el intervalo 0 y se cierra.
            if n < 1 { return throw(format!("Tier {tierNumber} has no boundary at {} seconds. (Praat stops here.)", praat_melder::ftoa::double(originalTmin))) }
            let originalInterval = &mut tier.intervals.at[u(n)];
            originalInterval.xmax = currentTmax;
            TextInterval_setText(originalInterval, &segment.text)?;
        } else { agrega(tier, TextInterval_create(currentTmin, currentTmax, &segment.text)?) }
    }
    if !IntervalTier_check(tier) { return throw(format!("Tier {tierNumber} is out of order.")) }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn Sound_to_TextGrid_speechActivity_silero(me: &Sound, speechProbabilityThreshold: f64, minNonSpeechDuration: f64, minSpeechDuration: f64, speechPad: f64, nonSpeechLabel: &str, speechLabel: &str) -> R<TextGrid> {
    (|| -> R<TextGrid> {
        require(speechProbabilityThreshold <= 1.0, || "The speech probability threshold should be in the interval [0, 1]".into())?;
        let vadIntervals = doSileroVad(me, speechProbabilityThreshold, minNonSpeechDuration, minSpeechDuration, speechPad, nonSpeechLabel, speechLabel)?;
        // TextGrid_create (my xmin, my xmax, U"VAD", U"")
        let mut thee = TextGrid::default(); thee.xmin = me.xmin; thee.xmax = me.xmax;
        let mut tier = IntervalTier_create(me.xmin, me.xmax)?; tier.name = Some("VAD".into());
        splitIntervalIntoWhisperSegments(&mut tier, 1, me.xmin, me.xmax, &vadIntervals)?;
        thee.tiers.get_or_insert_with(Default::default).items.push(Box::new(tier));
        Ok(thee)
    })().context(|| format!("{}: could not detect speech activity.", messageName(me)))
}

/// La función `getIntervalTier` de las dos órdenes: el tier con ese nombre si hay que aprovecharlo, o uno nuevo detrás de `prevTierNumber`.
fn getIntervalTier(me: &mut TextGrid, tierName: &str, prevTierNumber: i64, overwrite: bool) -> R<i64> {
    let (xmin, xmax) = (me.xmin, me.xmax); let tiers = &mut me.tiers.as_mut().unwrap().items;
    if overwrite { if let Some(i) = tiers.iter().position(|t| t.thing().name.as_deref().unwrap_or("") == tierName) {
        if tiers[i].class_info().name != "IntervalTier" { return throw(format!("A tier with the prospective tier name ({tierName}) already exists, but it is not an interval tier.\nPlease change its name or remove it.")) }
        return Ok(i as i64 + 1)
    } }
    let mut newTier = IntervalTier_create(xmin, xmax)?; newTier.name = Some(tierName.into());
    tiers.insert(prevTierNumber as usize, Box::new(newTier));
    Ok(prevTierNumber + 1)
}

#[allow(clippy::too_many_arguments)]
pub fn TextGrid_Sound_diarizeInterval(me: &mut TextGrid, sound: &Sound, tierNumber: i64, intervalNumber: i64, maxNumSpeakers: i64, allowSpeakersOverlap: bool, nonSpeechLabel: &str, speechLabel: &str, clusterThreshold: f64, segmentationStep: f64) -> R<()> {
    let nombre = messageName(me);
    (|| -> R<()> {
        let headTier = TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        let headTierName = s(&headTier.name).to_string();
        require(intervalNumber <= headTier.intervals.at.len() as i64, || format!("Interval {intervalNumber} does not exist."))?;
        require(maxNumSpeakers >= 2, || "The maximum number of speakers should be at least 2".into())?;
        require(clusterThreshold <= 2.0, || "The clustering threshold should not be greater than 2.0.".into())?;
        require(segmentationStep <= 1.0, || "The segmentation step should not be greater than 1.0.".into())?;
        let i = &headTier.intervals.at[u(intervalNumber)]; let (originalTmin, originalTmax) = (i.xmin, i.xmax);
        if headTierName.contains('/') { return throw("The current tier already has a slash (\"/\") in its name. Cannot create a speaker tier from it.") }
        let soundPart = Sound_extractPart(sound, originalTmin, originalTmax)?;
        let speakerSegments = doDiarization(&soundPart, maxNumSpeakers, allowSpeakersOverlap, clusterThreshold, segmentationStep, nonSpeechLabel, speechLabel)?;
        if speakerSegments.is_empty() { return throw("Diarization detected 0 speakers. Diarization tiers are not created.") }
        // El tier de partida pasa a ser el del hablante 1.
        tier_mut(me, tierNumber).name = Some(format!("{headTierName}/sp1"));
        splitIntervalIntoWhisperSegments(tier_mut(me, tierNumber), tierNumber, originalTmin, originalTmax, &speakerSegments[0])?;
        for i in 2..=speakerSegments.len() as i64 {
            let n = getIntervalTier(me, &format!("{headTierName}/sp{i}"), tierNumber + i - 2, false)?;
            splitIntervalIntoWhisperSegments(tier_mut(me, n), n, originalTmin, originalTmax, &speakerSegments[u(i)])?;
        }
        Ok(())
    })().context(|| format!("{nombre} & {}: interval not diarized.", messageName(sound)))
}

/// Lo que se solapa una palabra con lo que dice un hablante; se supone que cae como mucho en dos intervalos.
fn computeSpeakerOverlap(w: &SpeechSegment, tier: &IntervalTier) -> R<f64> {
    let n = IntervalTier_timeToLowIndex(tier, w.tmin); let Some(i) = tier.intervals.at.get(u(n)) else { return throw(format!("No interval at {} seconds. (Praat stops here.)", w.tmin)) };
    let calla = s(&i.text).is_empty();
    Ok(if i.xmax > w.tmax { if calla { 0.0 } else { w.tmax - w.tmin } } else if calla { w.tmax - i.xmax } else { i.xmax - w.tmin })
}

/// Lo de diarizar, en TextGrid_Sound_transcribeInterval; `None`: includeDiarization = false.
#[derive(Clone, Copy)]
pub struct Hablantes { pub maxNumSpeakers: i64, pub allowSpeakersOverlap: bool, pub clusterThreshold: f64, pub segmentationStep: f64 }

/// `useVad`: la primera casilla; los números se comprueban aunque no se usen.
#[allow(clippy::too_many_arguments)]
pub fn TextGrid_Sound_transcribeInterval(me: &mut TextGrid, sound: &Sound, tierNumber: i64, intervalNumber: i64, modelName: &str, languageName: &str, includeWords: bool, useVad: bool, vad: (f64, f64, f64, f64), includeDiarization: bool, h: Hablantes) -> R<()> {
    let nombre = messageName(me);
    (|| -> R<()> {
        let headTier = TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?; let headTierName = s(&headTier.name).to_string();
        require(intervalNumber <= headTier.intervals.at.len() as i64, || format!("Interval {intervalNumber} does not exist."))?;
        require(vad.0 <= 1.0, || "The speech probability threshold should be in the interval [0, 1].".into())?;
        require(h.maxNumSpeakers >= 2, || "The maximum number of speakers should be at least 2.".into())?;
        require(h.clusterThreshold <= 2.0, || "The clustering threshold should not be greater than 2.0.".into())?;
        require(h.segmentationStep <= 1.0, || "The segmentation step should not be greater than 1.0.".into())?;
        let i = &headTier.intervals.at[u(intervalNumber)]; let (originalTmin, originalTmax) = (i.xmin, i.xmax);
        if headTierName.contains('/') { return throw("The current tier already has a slash (\"/\") in its name. Cannot create a word tier from it.") }
        let soundPart = Sound_extractPart(sound, originalTmin, originalTmax)?;
        let mut speechRecognizer = SpeechRecognizer_create(modelName, languageName)?;
        let t = SpeechRecognizer_recognize(&mut speechRecognizer, &soundPart, useVad.then_some(vad))?;
        let speakerSegments = if includeDiarization { doDiarization(&soundPart, h.maxNumSpeakers, h.allowSpeakersOverlap, h.clusterThreshold, h.segmentationStep, "", "s")? } else { vec![] };
        let numberOfSpeakers = speakerSegments.len();
        if includeDiarization && numberOfSpeakers < 2 { crate::aviso(format!("Diarization detected {numberOfSpeakers} speaker{}. Diarization tiers are not created.", if numberOfSpeakers == 1 { "" } else { "s" })) }

        if numberOfSpeakers < 2 {
            splitIntervalIntoWhisperSegments(tier_mut(me, tierNumber), tierNumber, originalTmin, originalTmax, &t.sentences)?;
            if includeWords {
                let n = getIntervalTier(me, &format!("{headTierName}/word"), tierNumber, true)?;
                IntervalTier_insertIntervalDestructively(tier_mut(me, n), originalTmin, originalTmax)?;
                splitIntervalIntoWhisperSegments(tier_mut(me, n), n, originalTmin, originalTmax, &t.words)?;
            }
            return Ok(())
        }

        // Un tier de frases por hablante; el de partida es el del primero.
        tier_mut(me, tierNumber).name = Some(format!("{headTierName}/sp1"));
        for i in 2..=numberOfSpeakers as i64 { getIntervalTier(me, &format!("{headTierName}/sp{i}"), tierNumber + i - 2, false)?; }
        let mut virtualSpeakerTiers = vec![];
        for sp in &speakerSegments { let mut v = IntervalTier_create(me.xmin, me.xmax)?; splitIntervalIntoWhisperSegments(&mut v, 0, originalTmin, originalTmax, sp)?; virtualSpeakerTiers.push(v) }
        // Quién dice cada palabra: el que más se solapa con ella; si dudan, el de la anterior. (Hablantes desde 0.)
        let words: Vec<&SpeechSegment> = t.words.iter().filter(|w| !w.text.is_empty()).collect();
        let mut speaker: Vec<usize> = vec![];
        for (k, w) in words.iter().enumerate() {
            let overlaps = virtualSpeakerTiers.iter().map(|v| computeSpeakerOverlap(w, v)).collect::<R<Vec<f64>>>()?;
            let prev = if k > 0 { Some(speaker[k - 1]) } else { None };
            let (mut resolved, mut longest) = (0, overlaps[0]);
            for (i, &o) in overlaps.iter().enumerate().skip(1) { if o > longest { resolved = i; longest = o } else if o == longest && prev == Some(i) { resolved = i } }
            if let Some(p) = prev { if longest < (w.tmax - w.tmin) / 2.0 && words[k - 1].tmax == w.tmin { resolved = p } }
            speaker.push(resolved);
        }
        // Las frases se parten donde cambia el hablante.
        let tier_de = |sp: usize| tierNumber + sp as i64;
        let mut current = 0;
        for sentence in t.sentences.iter().filter(|x| !x.text.is_empty()) {
            let firstS = current; while current < words.len() && words[current].tmin < sentence.tmax { current += 1 }
            // Una frase sin palabras: Praat mira la palabra siguiente, y si no la hay se cierra.
            if firstS >= words.len() { return throw("A sentence without words. (Praat stops here.)") }
            if firstS + 1 < current && speaker[firstS] != speaker[firstS + 1] { speaker[firstS] = speaker[firstS + 1] }
            let mut inserta = |sp: usize, text: &str, a: usize, b: isize| -> R<()> {
                if b < 0 { return throw("A sentence without words. (Praat stops here.)") } let b = b as usize;
                let (tmin, tmax) = (originalTmin + words[a].tmin, originalTmin + words[b].tmax);
                if !(tmin < tmax) { return throw("Assertion failed: subsentenceTmin < subsentenceTmax") }
                let tier = tier_mut(me, tier_de(sp)); IntervalTier_insertIntervalDestructively(tier, tmin, tmax)?;
                let full = format!("{}{text}{}", if a != firstS { "... " } else { "" }, if b as isize == current as isize - 1 { "." } else { "..." });
                let n = IntervalTier_hasTime(tier, tmin); TextInterval_setText(&mut tier.intervals.at[u(n)], &full)
            };
            let (mut sp, mut a, mut text) = (speaker[firstS], firstS, words[firstS].text.clone());
            for i in firstS + 1..current {
                if speaker[i] != sp { inserta(sp, &text, a, i as isize - 1)?; sp = speaker[i]; a = i; text = words[i].text.clone() } else { text.push(' '); text.push_str(&words[i].text) }
            }
            inserta(sp, &text, a, current as isize - 1)?;
        }
        if includeWords {
            // Los tiers de palabras se meten entre los de frases: el del hablante i queda en tierNumber + 2 (i - 1) + 1.
            let mut n = vec![];
            for i in 1..=numberOfSpeakers as i64 { n.push(getIntervalTier(me, &format!("{headTierName}/sp{i}/w"), tierNumber + 2 * (i - 1), false)?) }
            for (w, sp) in words.iter().zip(&speaker) {
                let (tmin, tmax) = (originalTmin + w.tmin, originalTmin + w.tmax); let tier = tier_mut(me, n[*sp]);
                IntervalTier_insertIntervalDestructively(tier, tmin, tmax)?;
                let k = IntervalTier_hasTime(tier, tmin); TextInterval_setText(&mut tier.intervals.at[u(k)], &w.text)?;
            }
        }
        Ok(())
    })().context(|| format!("{nombre} & {}: interval not transcribed.", messageName(sound)))
}
