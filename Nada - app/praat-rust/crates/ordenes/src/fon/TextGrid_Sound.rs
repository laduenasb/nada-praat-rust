// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/TextGrid_Sound.cpp (Paul Boersma), sin los dibujos.
use super::*;
use praat_objetos::longsound::LongSound;
pub fn IntervalTier_check(me: &IntervalTier) -> bool {
    for iinterval in 1..=me.intervals.at.len() as i64 {
        let interval = &me.intervals.at[u(iinterval)];
        if interval.xmin >= interval.xmax {
            Melder_casual(&format!("Interval {iinterval} starts at {} but ends at {} seconds.", d(interval.xmin), d(interval.xmax)));
            return false;
        }
    }
    if (me.intervals.at.len() as i64) < 2 {
        return true;
    }
    for iinterval in 1..me.intervals.at.len() as i64 {
        let thisInterval = &me.intervals.at[u(iinterval)];
        let nextInterval = &me.intervals.at[u(iinterval + 1)];
        if thisInterval.xmax != nextInterval.xmin {
            Melder_casual(&format!("Interval {iinterval} ends at {} but the next interval starts at {} seconds.", d(thisInterval.xmax), d(nextInterval.xmin)));
            return false;
        }
    }
    true
}
pub fn IntervalTier_insertIntervalDestructively(me: &mut IntervalTier, tmin: f64, tmax: f64) -> R<()> {
    if !(IntervalTier_hasTime(me, tmin) != 0) {
        let mut intervalNumber = IntervalTier_timeToIndex(me, tmin);
        if !(intervalNumber > 0) { return throw(format!("Cannot add a boundary at {} seconds, because this is outside the time domain of the intervals.", ftoa::fixed(tmin, 6))); }
        let leftPart = &mut me.intervals.at[u(intervalNumber)];
        let mut rightPart = TextInterval_create(tmin, leftPart.xmax, "")?;
        leftPart.xmax = tmin;
        agrega(&mut me.intervals, rightPart);
    }
    if !(IntervalTier_hasTime(me, tmax) != 0) {
        let intervalNumber = IntervalTier_timeToIndex(me, tmax);
        if !(intervalNumber > 0) { return throw(format!("Cannot add a boundary at {} seconds, because this is outside the time domain of the intervals.", ftoa::fixed(tmax, 6))); }
        let rightPart = &mut me.intervals.at[u(intervalNumber)];
        let leftPart = TextInterval_create(rightPart.xmin, tmax, "")?;
        rightPart.xmin = tmax;
        agrega(&mut me.intervals, leftPart);
    }
    let firstIntervalNumber = IntervalTier_timeToIndex(me, tmin);
    let lastIntervalNumber = IntervalTier_hasTime(me, tmax);
    for iinterval in (firstIntervalNumber + 1..=lastIntervalNumber).rev() {
        let interval = &me.intervals.at[u(iinterval)];
        if interval.xmin < tmax {
            me.intervals.at.remove(u(iinterval));
        }
    }
    let newEmptyInterval = &mut me.intervals.at[u(firstIntervalNumber)];
    newEmptyInterval.xmax = tmax;
    TextInterval_setText(newEmptyInterval, "")?;
    Ok(())
}
pub fn IntervalTier_boundaryTimeClosestTo(me: &IntervalTier, tmin: f64, tmax: f64) -> f64 {
    let intervalNumber = IntervalTier_timeToLowIndex(me, tmax);
    if intervalNumber != 0 {
        let interval = &me.intervals.at[u(intervalNumber)];
        if interval.xmin > tmin && interval.xmin < tmax {
            return interval.xmin;
        }
    }
    0.5 * (tmin + tmax)
}
// REVISAR: función IntervalTier_removeBoundariesBetweenIdenticallyLabeledIntervals
pub fn IntervalTier_removeEmptyIntervals(me: &mut IntervalTier, boss: Option<&IntervalTier>) -> R<()> {
    IntervalTier_removeBoundariesBetweenIdenticallyLabeledIntervals(me, "")?;
    if (me.intervals.at.len() as i64) < 2 {
        return Ok(());
    }
    let firstInterval = &me.intervals.at[u(1)];
    if s(&firstInterval.text) == "" {
        IntervalTier_removeLeftBoundary(me, 2)?;
    }
    if (me.intervals.at.len() as i64) < 2 {
        return Ok(());
    }
    let lastInterval = &me.intervals.at[u(me.intervals.at.len() as i64)];
    if s(&lastInterval.text) == "" {
        { let n = me.intervals.at.len() as i64; IntervalTier_removeLeftBoundary(me, n) }?;
    }
    if (me.intervals.at.len() as i64) < 3 {
        return Ok(());
    }
    for iinterval in (2..=me.intervals.at.len() as i64 - 1).rev() {
        let interval = &me.intervals.at[u(iinterval)];
        if s(&interval.text) == "" {
            let newBoundaryTime = if let Some(boss) = boss { IntervalTier_boundaryTimeClosestTo(boss, interval.xmin, interval.xmax) } else { 0.5 * (interval.xmin + interval.xmax) };
            me.intervals.at[u(iinterval - 1)].xmax = newBoundaryTime;
            me.intervals.at[u(iinterval + 1)].xmin = newBoundaryTime;
            me.intervals.at.remove(u(iinterval));
        }
    }
    Ok(())
}
// REVISAR: función SoundList_create
pub fn TextGrid_Sound_extractAllIntervals(me: &TextGrid, sound: &Sound, tierNumber: i64, preserveTimes: bool) -> R<SoundList> {
    (|| -> R<SoundList> {
        let tier = TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        let mut list = SoundList::default();
        for iseg in 1..=tier.intervals.at.len() as i64 {
            let segment = &tier.intervals.at[u(iseg)];
            let mut interval = Sound_extractPart(sound, segment.xmin, segment.xmax, kSound_windowShape::RECTANGULAR, 1.0, preserveTimes)?;
            interval.name = Some(if segment.text.is_some() { s(&segment.text) } else { "untitled" }.to_string());
            list.items.push(Box::new(interval));
        }
        Ok(list)
    })().context(|| format!("{} & {}: intervals not extracted.", messageName(me), messageName(sound)))
}
// REVISAR: función SoundList_create
pub fn TextGrid_Sound_extractNonemptyIntervals(me: &TextGrid, sound: &Sound, tierNumber: i64, preserveTimes: bool) -> R<SoundList> {
    (|| -> R<SoundList> {
        let tier = TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        let mut list = SoundList::default();
        for iseg in 1..=tier.intervals.at.len() as i64 {
            let segment = &tier.intervals.at[u(iseg)];
            if segment.text.is_some() && car(s(&segment.text), 0) != '\0' {
                let mut interval = Sound_extractPart(sound, segment.xmin, segment.xmax, kSound_windowShape::RECTANGULAR, 1.0, preserveTimes)?;
                interval.name = Some(if segment.text.is_some() { s(&segment.text) } else { "untitled" }.to_string());
                list.items.push(Box::new(interval));
            }
        }
        if list.items.len() as i64 == 0 {
            Melder_warning("No non-empty intervals were found.");
        }
        Ok(list)
    })().context(|| format!("{} & {}: non-empty intervals not extracted.", messageName(me), messageName(sound)))
}
// REVISAR: función SoundList_create; función kMelder_string_getText
pub fn TextGrid_Sound_extractIntervalsWhere(me: &TextGrid, sound: &Sound, tierNumber: i64, which: kMelder_string, text: &str, preserveTimes: bool) -> R<SoundList> {
    (|| -> R<SoundList> {
        let tier = TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        let mut list = SoundList::default();
        let mut count = 0;
        for iseg in 1..=tier.intervals.at.len() as i64 {
            let segment = &tier.intervals.at[u(iseg)];
            if Melder_stringMatchesCriterion(s(&segment.text), which, text, true)? {
                let mut interval = Sound_extractPart(sound, segment.xmin, segment.xmax, kSound_windowShape::RECTANGULAR, 1.0, preserveTimes)?;
                interval.name = Some(format!("{}_{}_{}", if sound.name.is_some() { s(&sound.name) } else { "" }, text, { count += 1; count }));
                list.items.push(Box::new(interval));
            }
        }
        if list.items.len() as i64 == 0 {
            Melder_warning(&format!("No label that {} the text \"{}\" was found.", which.text(), text));
        }
        Ok(list)
    })().context(|| format!("{} & {}: intervals not extracted.", messageName(me), messageName(sound)))
}
pub fn TextGrid_anySound_alignInterval(me: &mut TextGrid, sonido: &dyn Data, tierNumber: i64, intervalNumber: i64, languageName: &str, includeWords: bool, includePhonemes: bool) -> R<()> {
    use crate::clases::Clase;
    use crate::dw::{inserta_tramo, tramo, tramos, SpeechSynthesizer_Sound_TextInterval_align};
    let nombres = (messageName(me), messageName(sonido));
    (|| -> R<()> {
        let headTier = TextGrid_checkSpecifiedTierIsIntervalTier(me, tierNumber)?;
        if intervalNumber < 1 || intervalNumber > headTier.intervals.at.len() as i64 { return throw(format!("Interval {intervalNumber} does not exist.")); }
        let interval = headTier.intervals.at[u(intervalNumber)].clone();
        let nombre = s(&headTier.name).to_string();
        if !includeWords && !includePhonemes { return throw("Nothing to be done, because you asked neither for word alignment nor for phoneme alignment."); }
        if nombre.contains('/') { return throw("The current tier already has a slash (\"/\") in its name. Cannot create a word or phoneme tier from it."); }
        let (part, sampleRate) = if let Some(largo) = sonido.as_any().downcast_ref::<LongSound>() {
            (LongSound_extractPart(largo, interval.xmin, interval.xmax, true)?, largo.sampleRate)
        } else {
            let Some(corto) = Sound::de(sonido) else { return throw("The audio object must be a Sound or LongSound."); };
            (Sound_extractPart(corto, interval.xmin, interval.xmax, kSound_windowShape::RECTANGULAR, 1.0, true)?, 1.0 / corto.dx)
        };
        let mut synthesizer = crate::a_mano::voz::SpeechSynthesizer_create(languageName, "Female1")?;
        synthesizer.d_samplingFrequency = sampleRate.round();
        let mut analysis = None; let mut tries = 0; const maxTries: i32 = 5;
        let fallo = |tries: i32| {
            Melder_casual(&format!("TRY {tries} FAILED (SpeechSynthesizer & Sound & TextInterval: align):\n    Tier {tierNumber}\n    Interval {intervalNumber}: {} .. {} “{}”", d(interval.xmin), d(interval.xmax), s(&interval.text)));
        };
        if !s(&interval.text).is_empty() {
            loop {
                match SpeechSynthesizer_Sound_TextInterval_align(&mut synthesizer, &part, &interval, -30.0, 0.1, 0.1) {
                    Err(e) => {
                        tries += 1;
                        if tries >= maxTries { return Err(e).context(|| format!("All {maxTries} tries failed.")); }
                        fallo(tries); Melder_casual(&format!("REASON OF THIS TEMPORARY FAILURE (now comes a suppressed Praat error message):\n{}\n(GOING TO RETRY...)", e.0));
                    }
                    Ok(mut a) => {
                        assert!((a.xmin - interval.xmin).abs() < 1e-12);
                        if a.xmax != interval.xmax {
                            Melder_casual(&format!("Analysis ends at {} but interval at {} seconds.", d(a.xmax), d(interval.xmax)));
                            a.xmax = interval.xmax;
                            for i in 1..=4 { let t = tramos(&mut a, i); t.xmax = interval.xmax; t.intervals.at.last_mut().unwrap().xmax = interval.xmax; }
                        }
                        tries += 1;
                        if IntervalTier_check(tramo(&a, 3)) { analysis = Some(a); break }
                        if tries >= maxTries { return throw(format!("All {maxTries} tries failed.")); }
                        fallo(tries); Melder_casual("REASON OF THIS TEMPORARY FAILURE:\n\nAnalysis word tier out of order.\n(GOING TO RETRY...)");
                    }
                }
            }
            if tries > 1 { Melder_casual(&format!("(TRY {tries} SUCCEEDED)")) }
        }
        if let Some(a) = &mut analysis {
            let (xmin, xmax) = (a.xmin, a.xmax);
            let bordes = |t: &mut IntervalTier| { assert!(t.xmax == xmax); t.intervals.at.first_mut().unwrap().xmin = xmin; t.intervals.at.last_mut().unwrap().xmax = xmax; };
            IntervalTier_removeEmptyIntervals(tramos(a, 3), None)?;
            bordes(tramos(a, 3));
            if !IntervalTier_check(tramo(a, 3)) { return throw("Analysis word tier out of order (2)."); }
            let palabras = tramo(a, 3).clone();
            if !IntervalTier_check(tramo(a, 4)) { return throw("Analysis phoneme tier out of order."); }
            IntervalTier_removeEmptyIntervals(tramos(a, 4), Some(&palabras))?;
            bordes(tramos(a, 4));
            if !IntervalTier_check(tramo(a, 4)) { return throw("Analysis phoneme tier out of order (2)."); }
        }
        let mut wordTierNumber = 0;
        for (quiere, sufijo, clase, capa) in [(includeWords, "/word", "word", 3), (includePhonemes, "/phon", "phoneme", 4)] {
            if !quiere { continue }
            let nuevo = format!("{nombre}{sufijo}"); let mut numero = 0;
            for (i, tier) in me.tiers.as_ref().unwrap().items.iter().enumerate() {
                if s(&tier.thing().name) == nuevo {
                    if tier.as_any().downcast_ref::<IntervalTier>().is_none() { return throw(format!("A tier with the prospective {clase} tier name ({nuevo}) already exists, but it is not an interval tier.\nPlease change its name or remove it.")); }
                    numero = i as i64 + 1; break;
                }
            }
            if numero == 0 {
                let mut t = IntervalTier_create(me.xmin, me.xmax)?; t.name = Some(nuevo);
                numero = if wordTierNumber != 0 { wordTierNumber } else { tierNumber } + 1;
                me.tiers.as_mut().unwrap().items.insert(u(numero), Box::new(t));
            }
            if capa == 3 { wordTierNumber = numero }
            let tier = tramos(me, numero);
            IntervalTier_insertIntervalDestructively(tier, interval.xmin, interval.xmax)?;
            let mut n = IntervalTier_hasTime(tier, interval.xmin); assert!(n != 0);
            if let Some(a) = &analysis {
                if capa == 3 && !IntervalTier_check(tramo(a, 3)) { return throw("Analysis word tier out of order (3)."); }
                if capa == 3 && !IntervalTier_check(tier) { return throw("Word tier out of order (3)."); }
                for t in &tramo(a, capa).intervals.at {
                    if t.xmax == a.xmax { TextInterval_setText(&mut tier.intervals.at[u(n)], s(&t.text))? }
                    else {
                        tier.intervals.at[u(n)].xmin = t.xmax;
                        inserta_tramo(tier, TextInterval_create(t.xmin, t.xmax, s(&t.text))?); n += 1;
                    }
                }
                if capa == 3 && !IntervalTier_check(tier) { return throw("Word tier out of order (4)."); }
            }
        }
        Ok(())
    })().context(|| format!("{} & {}: interval not aligned.", nombres.0, nombres.1))
}
