// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/SpeechSynthesizer_and_TextGrid.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn IntervalTier_to_Strings_withOriginData(me: &IntervalTier, from: &mut [i64]) -> R<Strings> {
    (|| -> R<Strings> {
        let mut thee = Strings::default();
        thee.strings = vec![None; (me.intervals.at.len() as i64) as usize];
        for i in 1..=me.intervals.at.len() as i64 {
            let ti = &me.intervals.at[u(i)];
            if ti.text.is_some() && car(s(&ti.text), 0) != '\0' {
                thee.numberOfStrings += 1; let n = thee.numberOfStrings; thee.strings[u(n)] = ti.text.clone();
                from[u(thee.numberOfStrings)] = i;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: no Strings created.", messageName(me)))
}
pub fn IntervalTiers_to_Table_textAlignment(target: &IntervalTier, source: &IntervalTier, costs: Option<&EditCostsTable>) -> R<Table> {
    (|| -> R<Table> {
        let numberOfTargetIntervals = target.intervals.at.len() as i64;
        let numberOfSourceIntervals = source.intervals.at.len() as i64;
        let mut targetOrigin = vec![0; (numberOfTargetIntervals) as usize];
        let mut sourceOrigin = vec![0; (numberOfSourceIntervals) as usize];
        let targets = IntervalTier_to_Strings_withOriginData(target, &mut targetOrigin)?;
        let sources = IntervalTier_to_Strings_withOriginData(source, &mut sourceOrigin)?;
        let mut edit = EditDistanceTable_create(&targets, &sources)?;
        if let Some(costs) = costs {
            EditDistanceTable_setEditCosts(&mut edit, costs)?;
            EditDistanceTable_findPath(&mut edit, None)?;
        }
        let pathLength = edit.pathLength;
        let columnNames = vec!["targetInterval".to_string(), "targetText".to_string(), "targetStart".to_string(), "targetEnd".to_string(), "sourceInterval".to_string(), "sourceText".to_string(), "sourceStart".to_string(), "sourceEnd".to_string(), "operation".to_string()];
        let mut thee = Table_createWithColumnNames(pathLength - 1, &ARRAY_TO_STRVEC(&columnNames))?;
        for i in 2..=pathLength {
            let p = &edit.path[u(i)];
            let p1 = &edit.path[u(i - 1)];
            let mut targetStart = undefined;
            let mut targetEnd = undefined;
            let mut sourceStart = undefined;
            let mut sourceEnd = undefined;
            let mut targetText = "";
            let mut sourceText = "";
            let targetInterval = (if p.y > 1 { targetOrigin[u(p.y - 1)] } else { 0 });
            let sourceInterval = (if p.x > 1 { sourceOrigin[u(p.x - 1)] } else { 0 });
            if targetInterval > 0 {
                let ti = &target.intervals.at[u(targetInterval)];
                targetStart = ti.xmin;
                targetEnd = ti.xmax;
                targetText = s(&ti.text);
            }
            if sourceInterval > 0 {
                let ti = &source.intervals.at[u(sourceInterval)];
                sourceStart = ti.xmin;
                sourceEnd = ti.xmax;
                sourceText = s(&ti.text);
            }
            let irow = i - 1;
            if p.y == p1.y {
                Table_setNumericValue(&mut thee, irow, 1, 0.0)?;
                Table_setStringValue(&mut thee, irow, 2, "")?;
                Table_setNumericValue(&mut thee, irow, 3, undefined)?;
                Table_setNumericValue(&mut thee, irow, 4, undefined)?;
                Table_setNumericValue(&mut thee, irow, 5, sourceInterval as f64)?;
                Table_setStringValue(&mut thee, irow, 6, sourceText)?;
                Table_setNumericValue(&mut thee, irow, 7, sourceStart)?;
                Table_setNumericValue(&mut thee, irow, 8, sourceEnd)?;
                Table_setStringValue(&mut thee, irow, 9, "d")?;
            } else if p.x == p1.x {
                Table_setNumericValue(&mut thee, irow, 1, targetInterval as f64)?;
                Table_setStringValue(&mut thee, irow, 2, targetText)?;
                Table_setNumericValue(&mut thee, irow, 3, targetStart)?;
                Table_setNumericValue(&mut thee, irow, 4, targetEnd)?;
                Table_setNumericValue(&mut thee, irow, 5, 0.0)?;
                Table_setStringValue(&mut thee, irow, 6, "")?;
                Table_setNumericValue(&mut thee, irow, 7, undefined)?;
                Table_setNumericValue(&mut thee, irow, 8, undefined)?;
                Table_setStringValue(&mut thee, irow, 9, "i")?;
            } else {
                Table_setNumericValue(&mut thee, irow, 1, targetInterval as f64)?;
                Table_setStringValue(&mut thee, irow, 2, targetText)?;
                Table_setNumericValue(&mut thee, irow, 3, targetStart)?;
                Table_setNumericValue(&mut thee, irow, 4, targetEnd)?;
                Table_setNumericValue(&mut thee, irow, 5, sourceInterval as f64)?;
                Table_setStringValue(&mut thee, irow, 6, sourceText)?;
                Table_setNumericValue(&mut thee, irow, 7, sourceStart)?;
                Table_setNumericValue(&mut thee, irow, 8, sourceEnd)?;
                Table_setStringValue(&mut thee, irow, 9, if targetText == sourceText { " " } else { "s" })?;
            }
        }
        Ok(thee)
    })().context(|| format!("{} and {} not aligned.", messageName(target), messageName(source)))
}
pub fn TextGrids_to_Table_textAlignment_o(target: &TextGrid, ttier: i64, source: &TextGrid, stier: i64, costs: Option<&EditCostsTable>) -> R<Table> {
    (|| -> R<Table> {
        let targetTier = &TextGrid_checkSpecifiedTierIsIntervalTier(target, ttier)?;
        let sourceTier = &TextGrid_checkSpecifiedTierIsIntervalTier(source, stier)?;
        Ok(IntervalTiers_to_Table_textAlignment(targetTier, sourceTier, costs)?)
    })().context(|| format!("No text alignment table created from TextGrids {} and {}.", messageName(target), messageName(source)))
}
pub fn TextGrids_to_Table_textAlignment(target: &TextGrid, ttier: i64, source: &TextGrid, stier: i64, costs: &EditCostsTable) -> R<Table> { TextGrids_to_Table_textAlignment_o(target, ttier, source, stier, Some(costs)) }
fn IntervalTier_checkRange(me: &IntervalTier, startInterval: i64, endinterval: i64) -> R<()> {
    let n = me.intervals.at.len() as i64;
    if !(startInterval <= endinterval) { return throw("The interval range end number should not be smaller than the interval range start number."); }
    if !(startInterval > 0) { return throw(format!("The specified interval range start number is {startInterval}, but should be at least 1.")); }
    if !(endinterval <= n) { return throw(format!("The specified interval range end number ({endinterval}) exceeds the number of intervals ({n}) in this tier.")); }
    Ok(())
}
/// El segundo valor es el TextGrid, si se pide.
pub fn SpeechSynthesizer_TextInterval_to_Sound(me: &SpeechSynthesizer, thee: &TextInterval, con_textgrid: bool) -> R<(Sound, Option<TextGrid>)> {
    (|| {
        if s(&thee.text).is_empty() { return throw("TextInterval should not be empty."); }
        let (sonido, tg, _) = SpeechSynthesizer_to_Sound(me, s(&thee.text), con_textgrid, false)?;
        Ok((sonido, tg))
    })().context(|| "Sound not created from TextInterval.".into())
}
pub fn SpeechSynthesizer_TextGrid_to_Sound(me: &SpeechSynthesizer, thee: &TextGrid, tierNumber: i64, iinterval: i64, con_textgrid: bool) -> R<(Sound, Option<TextGrid>)> {
    (|| {
        let Some(intervalTier) = TextGrid_checkSpecifiedTierNumberWithinRange(thee, tierNumber)?.as_any().downcast_ref::<IntervalTier>() else { return throw(format!("Tier {tierNumber} is not an interval tier.")) };
        if !(iinterval > 0 && iinterval <= intervalTier.intervals.at.len() as i64) { return throw(format!("Interval {iinterval} does not exist on tier {tierNumber}.")); }
        SpeechSynthesizer_TextInterval_to_Sound(me, &intervalTier.intervals.at[u(iinterval)], con_textgrid)
    })().context(|| "Sound not created from textGrid.".into())
}
fn IntervalTier_getLabelInfo(me: &IntervalTier, label: &str) -> (f64, i64) {
    let (mut labelDurations, mut numberOfOccurences) = (0.0, 0);
    for ti in &me.intervals.at { if s(&ti.text) == label { labelDurations += ti.xmax - ti.xmin; numberOfOccurences += 1; } }
    (labelDurations, numberOfOccurences)
}
fn IntervalTier_splitInterval(me: &mut IntervalTier, time: f64, leftLabel: &str, interval: i64, precision: f64) -> R<()> {
    let cerca = |x: f64, y: f64| (x - y).abs() < precision;
    let Some(i) = (u(interval)..me.intervals.at.len()).find(|&i| { let ti = &me.intervals.at[i]; time < ti.xmax + precision && time > ti.xmin - precision }) else { return Ok(()) };
    let ti = &mut me.intervals.at[i];
    if cerca(time, ti.xmin) || cerca(time, ti.xmax) { return Ok(()) }
    let newInterval = TextInterval_create(ti.xmin, time, leftLabel)?;
    ti.xmin = time;
    inserta_tramo(me, newInterval);
    Ok(())
}
fn TextTier_IntervalTier_cutPartsMatchingLabel(me: &TextTier, thee: &IntervalTier, label: &str, precision: f64) -> R<TextTier> {
    (|| {
        if !(me.xmin == thee.xmin && me.xmax == thee.xmax) { return throw("Domains should be equal."); }
        let (mut myIndex, mut timeCut) = (0, 0.0);
        let mut him = TextTier_create(0.0, me.xmax - me.xmin)?;
        for cut in &thee.intervals.at {
            if s(&cut.text) == label { timeCut += cut.xmax - cut.xmin }
            else {
                while myIndex < me.points.at.len() {
                    let tp = &me.points.at[myIndex];
                    if tp.number < cut.xmin - precision { myIndex += 1 }
                    else if tp.number < cut.xmax + precision { TextTier_addPoint(&mut him, tp.number - me.xmin - timeCut, s(&tp.mark))?; myIndex += 1 }
                    else { break }
                }
            }
        }
        him.xmax -= timeCut;
        Ok(him)
    })().context(|| format!("{}: parts not cut.", messageName(me)))
}
/// Tal cual: Praat pide que los finales sean distintos, así que con dominios iguales siempre da error.
fn IntervalTier_IntervalTier_cutPartsMatchingLabel(me: &IntervalTier, thee: &IntervalTier, label: &str, precision: f64) -> R<IntervalTier> {
    (|| {
        if !(me.xmin == thee.xmin && me.xmax != thee.xmax) { return throw("Domains should be identical."); }
        let mut durations: Vec<f64> = me.intervals.at.iter().map(|ti| ti.xmax - ti.xmin).collect();
        let mut myInterval = 0;
        for cut in &thee.intervals.at {
            if s(&cut.text) != label { continue }
            while myInterval < me.intervals.at.len() {
                let ti = &me.intervals.at[myInterval];
                if ti.xmin > cut.xmin - precision && ti.xmax < cut.xmax + precision { durations[myInterval] = 0.0; myInterval += 1 }
                else if ti.xmin < cut.xmin + precision && cut.xmin < ti.xmax + precision {
                    if cut.xmax > ti.xmax - precision { durations[myInterval] -= ti.xmax - cut.xmin; myInterval += 1 }
                    else { durations[myInterval] -= cut.xmax - cut.xmin; break }
                } else if cut.xmax > ti.xmin - precision && cut.xmin < ti.xmax + precision { durations[myInterval] -= cut.xmax - ti.xmin; break }
                else if ti.xmax < cut.xmin + precision { myInterval += 1 }
            }
        }
        let mut totalDuration = Largo::from(0.0);
        for x in &mut durations { if *x < precision { *x = 0.0 } totalDuration += Largo::from(*x); }
        let mut him = IntervalTier_create(0.0, f64::from(totalDuration))?;
        let (mut time, mut hisInterval) = (0.0, 1);
        for (i, ti) in me.intervals.at.iter().enumerate() {
            if durations[i] <= 0.0 { continue }
            time += durations[i];
            if f64::from(Largo::from(time) - totalDuration).abs() > precision { IntervalTier_splitInterval(&mut him, time, s(&ti.text), hisInterval, precision)?; hisInterval += 1 }
            else { TextInterval_setText(&mut him.intervals.at[u(hisInterval)], s(&ti.text))? }
        }
        Ok(him)
    })().context(|| format!("{}: parts not cut.", messageName(me)))
}
pub fn TextGrid_IntervalTier_cutPartsMatchingLabel(me: &TextGrid, thee: &IntervalTier, label: &str, precision: f64) -> R<TextGrid> {
    (|| {
        if !(me.xmin == thee.xmin && me.xmax == thee.xmax) { return throw("Domains should be equal."); }
        let cutDurations = IntervalTier_getLabelInfo(thee, label).0;
        if cutDurations <= precision { return Ok(copia(me)) }
        let mut him = TextGrid_createWithoutTiers(0.0, thee.xmax - thee.xmin - cutDurations)?;
        for anyTier in &me.tiers.as_ref().unwrap().items {
            let nuevo: Box<dyn Data> = match anyTier.as_any().downcast_ref::<IntervalTier>() {
                Some(t) => Box::new(IntervalTier_IntervalTier_cutPartsMatchingLabel(t, thee, label, precision)?),
                None => Box::new(TextTier_IntervalTier_cutPartsMatchingLabel(anyTier.as_any().downcast_ref().unwrap(), thee, label, precision)?),
            };
            him.tiers.as_mut().unwrap().items.push(nuevo);
        }
        Ok(him)
    })().context(|| format!("{}: no parts cut.", messageName(me)))
}
/// Mete en `me` los tramos de `thee` con esa etiqueta; el resultado va del principio al final de `thee`.
fn IntervalTiers_patch_noBoundaries(me: &IntervalTier, thee: &IntervalTier, patchLabel: &str, precision: f64) -> R<IntervalTier> {
    (|| {
        let n = me.intervals.at.len(); let ultimo = thee.intervals.at.len();
        let mut durations: Vec<f64> = me.intervals.at.iter().map(|t| t.xmax - t.xmin).collect(); durations.push(0.0);
        let (mut myInterval, mut xShift, mut firstShift) = (0, thee.xmin - me.xmin, 0.0);
        for (j, patch) in thee.intervals.at.iter().enumerate() {
            if s(&patch.text) == patchLabel {
                if j == 0 { firstShift = patch.xmax - patch.xmin; xShift += firstShift }
                else if j + 1 == ultimo { durations[n] = patch.xmax - patch.xmin }
                else {
                    while myInterval < n {
                        let ti = &me.intervals.at[myInterval]; let (tixmin, tixmax) = (ti.xmin + xShift, ti.xmax + xShift);
                        if patch.xmin > tixmin - precision && patch.xmin < tixmax + precision { durations[myInterval] += patch.xmax - patch.xmin; break }
                        myInterval += 1;
                    }
                }
            } else { while myInterval < n && me.intervals.at[myInterval].xmax + xShift < patch.xmin + precision { myInterval += 1 } }
        }
        let mut him = IntervalTier_create(thee.xmin, thee.xmax)?;
        let (mut time, mut hisInterval) = (thee.xmin + firstShift, 1);
        if firstShift > 0.0 { IntervalTier_splitInterval(&mut him, time, "", hisInterval, precision)?; hisInterval += 1 }
        for (i, ti) in me.intervals.at.iter().enumerate() {
            time += durations[i];
            IntervalTier_splitInterval(&mut him, time, s(&ti.text), hisInterval, precision)?; hisInterval += 1;
        }
        if durations[n] > 0.0 { time += durations[n]; IntervalTier_splitInterval(&mut him, time, "", hisInterval, precision)? }
        Ok(him)
    })().context(|| format!("{}: not patched.", messageName(me)))
}
fn TextTier_IntervalTier_patch(me: &TextTier, thee: &IntervalTier, patchLabel: &str, precision: f64) -> R<TextTier> {
    (|| {
        let mut myIndex = 0; let ultimo = thee.intervals.at.len();
        let mut him = TextTier_create(thee.xmin, thee.xmax)?;
        let mut xShift = thee.xmin - me.xmin;
        for (i, ti) in thee.intervals.at.iter().enumerate() {
            if s(&ti.text) == patchLabel {
                if i > 0 {
                    while myIndex < me.points.at.len() {
                        let tp = &me.points.at[myIndex]; let time = tp.number + xShift;
                        if time < ti.xmin + precision { TextTier_addPoint(&mut him, time, s(&tp.mark))? } else { break }
                        myIndex += 1;
                    }
                }
                xShift += ti.xmax - ti.xmin;
            } else if i + 1 == ultimo {
                while myIndex < me.points.at.len() {
                    let tp = &me.points.at[myIndex]; let time = tp.number + xShift;
                    if time < ti.xmin + precision { TextTier_addPoint(&mut him, time, s(&tp.mark))? }
                    myIndex += 1;
                }
            }
        }
        Ok(him)
    })().context(|| format!("{}: cannot patch TextTier.", messageName(me)))
}
pub fn TextGrid_IntervalTier_patch(me: &TextGrid, thee: &IntervalTier, patchLabel: &str, precision: f64) -> R<TextGrid> {
    (|| {
        let (patchDurations, _) = IntervalTier_getLabelInfo(thee, patchLabel);
        if patchDurations <= 0.0 || me.xmax - me.xmin >= thee.xmax - thee.xmin { return Ok(copia(me)) }
        let mut him = TextGrid_createWithoutTiers(thee.xmin, thee.xmax)?;
        for anyTier in &me.tiers.as_ref().unwrap().items {
            let nuevo: Box<dyn Data> = match anyTier.as_any().downcast_ref::<IntervalTier>() {
                Some(t) => Box::new(IntervalTiers_patch_noBoundaries(t, thee, patchLabel, precision)?),
                None => Box::new(TextTier_IntervalTier_patch(anyTier.as_any().downcast_ref().unwrap(), thee, patchLabel, precision)?),
            };
            him.tiers.as_mut().unwrap().items.push(nuevo);
        }
        Ok(him)
    })().context(|| format!("{}: not patched.", messageName(me)))
}
/// autoMelderWarningOff
fn sin_avisos<T>(f: impl FnOnce() -> T) -> T { let a = SIN_AVISOS.replace(true); let r = f(); SIN_AVISOS.set(a); r }
fn comprueba(me: &SpeechSynthesizer, thee: &Sound, him: &TextInterval) -> R<()> {
    if !(thee.xmin == him.xmin && thee.xmax == him.xmax) { return throw("Domains of Sound and TextGrid should be equal."); }
    if !((1.0 / thee.dx - me.d_samplingFrequency).abs() < 1e-9) { return throw("The sampling frequencies of the SpeechSynthesizer and the Sound should be equal."); }
    Ok(())
}
/// Ojo: como en Praat, cambia la velocidad del sintetizador si se estima de la voz.
pub fn SpeechSynthesizer_Sound_TextInterval_align(me: &mut SpeechSynthesizer, thee: &Sound, him: &TextInterval, silenceThreshold: f64, minSilenceDuration: f64, minSoundingDuration: f64) -> R<TextGrid> {
    (|| {
        comprueba(me, thee, him)?;
        let numberOfTokens = splitByWhitespace_STRVEC(s(&him.text)).len();
        if !(numberOfTokens > 0) { return throw("The interval should contain text."); }
        let (minPitch, timeStep, precision) = (200.0, 0.005, thee.dx);
        let (mut startTimeOfSounding, mut endTimeOfSounding) = (0.0, 0.0);
        let soundTrimmed = sin_avisos(|| Sound_trimSilencesAtStartAndEnd(thee, 0.0, minPitch, timeStep, silenceThreshold, minSilenceDuration, minSoundingDuration, Some(&mut startTimeOfSounding), Some(&mut endTimeOfSounding)))?;
        let duration_soundTrimmed = soundTrimmed.xmax - soundTrimmed.xmin;
        if !(duration_soundTrimmed > 0.0) { return throw(format!("{} is silent, so we cannot align it with text.", messageName(&soundTrimmed))); }
        let hasSilence_sound = (startTimeOfSounding - thee.xmin).abs() > precision || (endTimeOfSounding - thee.xmax).abs() > precision;
        if me.d_estimateSpeechRate && duration_soundTrimmed != 0.0 {
            let wordsPerMinute_rawTokens = 60.0 * numberOfTokens as f64 / duration_soundTrimmed;
            let wordsPerMinute_rawText = 60.0 * (s(&him.text).chars().count() as f64 / 5.0) / duration_soundTrimmed;
            me.d_wordsPerMinute = (0.5 * (wordsPerMinute_rawTokens + wordsPerMinute_rawText)).floor();
        }
        let (synth, textgrid_synth) = SpeechSynthesizer_TextInterval_to_Sound(me, him, true)?; let textgrid_synth = textgrid_synth.unwrap();
        let (silenceThreshold_synth, minSilenceDuration_synth, minSoundingDuration_synth) = (-40.0, 0.05, 0.05);
        let (mut startTimeOfSounding_synth, mut endTimeOfSounding_synth) = (0.0, 0.0);
        let synthTrimmed = sin_avisos(|| Sound_trimSilencesAtStartAndEnd(&synth, 0.0, minPitch, timeStep, silenceThreshold_synth, minSilenceDuration_synth, minSoundingDuration_synth, Some(&mut startTimeOfSounding_synth), Some(&mut endTimeOfSounding_synth)))?;
        let synthTrimmed_duration = synthTrimmed.xmax - synthTrimmed.xmin;
        let hasSilence_synth = (startTimeOfSounding_synth - synth.xmin).abs() > precision || (endTimeOfSounding_synth - synth.xmax).abs() > precision;
        let textgrid = if hasSilence_synth { TextGrid_extractPart(&textgrid_synth, startTimeOfSounding_synth, endTimeOfSounding_synth, true)? } else { textgrid_synth };
        assert!(synthTrimmed_duration != 0.0);
        let mut slope = duration_soundTrimmed / synthTrimmed_duration;
        slope = if slope > 1.0 { slope } else { 1.0 / slope };
        let constraint = if slope < 1.5 { 4 } else if slope < 2.0 { 3 } else if slope < 3.0 { 2 } else { 1 };
        let (analysisWidth, dt, band) = (0.02, 0.005, 0.0);
        let dtw = alg::Sounds_to_DTW(if hasSilence_sound { &soundTrimmed } else { thee }, if hasSilence_synth { &synthTrimmed } else { &synth }, analysisWidth, dt, band, constraint)?;
        let mut result = alg::DTW_TextGrid_to_TextGrid(&dtw, &textgrid, precision)?;
        if hasSilence_sound {
            if startTimeOfSounding > thee.xmin { TextGrid_setEarlierStartTime(&mut result, thee.xmin, "", "")? }
            if endTimeOfSounding < thee.xmax || result.xmax < thee.xmax { TextGrid_setLaterEndTime(&mut result, thee.xmax, "", "")? }
        }
        Ok(result)
    })().context(|| "SpeechSynthesizer & Sound & TextInterval: not aligned.".into())
}
fn SpeechSynthesizer_Sound_TextInterval_align2(me: &SpeechSynthesizer, thee: &Sound, him: &TextInterval, silenceThreshold: f64, minSilenceDuration: f64, minSoundingDuration: f64, trimDuration: f64) -> R<TextGrid> {
    (|| {
        comprueba(me, thee, him)?;
        let (minPitch, timeStep, precision) = (200.0, 0.005, thee.dx);
        let mut thee_trimmer = TextGrid::default();
        let thee_trimmed = sin_avisos(|| Sound_trimSilences(thee, trimDuration, false, minPitch, timeStep, silenceThreshold, minSilenceDuration, minSoundingDuration, Some(&mut thee_trimmer), "trim"))?;
        let (synth, tg_syn) = SpeechSynthesizer_TextInterval_to_Sound(me, him, true)?;
        let dtw = alg::Sounds_to_DTW(&thee_trimmed, &synth, 0.02, 0.005, 0.0, 4)?;
        let warp = alg::DTW_TextGrid_to_TextGrid(&dtw, &tg_syn.unwrap(), precision)?;
        TextGrid_IntervalTier_patch(&warp, tramo(&thee_trimmer, 1), "trim", 2.0 * thee.dx)
    })().context(|| format!("{}: sound and TextInterval not aligned.", messageName(thee)))
}
fn por_tramos(thee: &Sound, him: &IntervalTier, istart: i64, iend: i64, mut alinea: impl FnMut(&Sound, &TextInterval) -> R<TextGrid>) -> R<TextGrid> {
    let mut textgrids = vec![];
    for iint in istart..=iend {
        let ti = &him.intervals.at[u(iint)];
        if !s(&ti.text).is_empty() { textgrids.push(alinea(&Sound_extractPart(thee, ti.xmin, ti.xmax, kSound_windowShape::RECTANGULAR, 1.0, true)?, ti)?) }
    }
    if textgrids.is_empty() { return throw("Nothing could be aligned. Was your IntervalTier empty?"); }
    TextGrids_to_TextGrid_appendContinuous(&textgrids.iter().collect::<Vec<_>>(), true)
}
pub fn SpeechSynthesizer_Sound_IntervalTier_align(me: &mut SpeechSynthesizer, thee: &Sound, him: &IntervalTier, istart: i64, iend: i64, silenceThreshold: f64, minSilenceDuration: f64, minSoundingDuration: f64) -> R<TextGrid> {
    (|| {
        IntervalTier_checkRange(him, istart, iend)?;
        if !(him.intervals.at[u(istart)].xmin >= thee.xmin && him.intervals.at[u(iend)].xmax <= thee.xmax) { return throw("The chosen interval(s) must lie within the sound."); }
        por_tramos(thee, him, istart, iend, |sound, ti| SpeechSynthesizer_Sound_TextInterval_align(me, sound, ti, silenceThreshold, minSilenceDuration, minSoundingDuration))
    })().context(|| "No aligned TextGrid created.".into())
}
fn SpeechSynthesizer_Sound_IntervalTier_align2(me: &SpeechSynthesizer, thee: &Sound, him: &IntervalTier, istart: i64, iend: i64, silenceThreshold: f64, minSilenceDuration: f64, minSoundingDuration: f64, trimDuration: f64) -> R<TextGrid> {
    (|| {
        IntervalTier_checkRange(him, istart, iend)?;
        por_tramos(thee, him, istart, iend, |sound, ti| SpeechSynthesizer_Sound_TextInterval_align2(me, sound, ti, silenceThreshold, minSilenceDuration, minSoundingDuration, trimDuration))
    })().context(|| "No aligned TextGrid created.".into())
}
pub fn SpeechSynthesizer_Sound_TextGrid_align(me: &mut SpeechSynthesizer, thee: &Sound, him: &TextGrid, tierNumber: i64, istart: i64, iend: i64, silenceThreshold: f64, minSilenceDuration: f64, minSoundingDuration: f64) -> R<TextGrid> {
    (|| {
        if !(thee.xmin == him.xmin && thee.xmax == him.xmax) { return throw("The domains of the Sound and the TextGrid must be equal."); }
        SpeechSynthesizer_Sound_IntervalTier_align(me, thee, TextGrid_checkSpecifiedTierIsIntervalTier(him, tierNumber)?, istart, iend, silenceThreshold, minSilenceDuration, minSoundingDuration)
    })().context(|| format!("{}, {}, {}: Cannot align.", messageName(me), messageName(thee), messageName(him)))
}
pub fn SpeechSynthesizer_Sound_TextGrid_align2(me: &SpeechSynthesizer, thee: &Sound, him: &TextGrid, tierNumber: i64, istart: i64, iend: i64, silenceThreshold: f64, minSilenceDuration: f64, minSoundingDuration: f64, trimDuration: f64) -> R<TextGrid> {
    (|| SpeechSynthesizer_Sound_IntervalTier_align2(me, thee, TextGrid_checkSpecifiedTierIsIntervalTier(him, tierNumber)?, istart, iend, silenceThreshold, minSilenceDuration, minSoundingDuration, trimDuration))().context(|| String::new())
}
