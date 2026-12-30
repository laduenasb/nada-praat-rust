// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/TextGridArea.h y foned/TextGridArea.cpp: los tiers de un TextGrid, con su dibujo, su ratón, su texto y sus menús.
//! Copyright (C) 1992-2005,2007-2022 Paul Boersma (TextGridArea.h), 1992-2026 Paul Boersma (TextGridArea.cpp).
use crate::*;
use praat_escucha::{SpeechRecognizer::{theCurrentSpeechRecognizerModelNames, theSpeechRecognizerLanguageNames}, TextGrid_Sound::{Hablantes, TextGrid_Sound_diarizeInterval, TextGrid_Sound_transcribeInterval}};
use praat_numeros::nummath::NUMscale;
use praat_objetos::clases::{IntervalTier, SpellingChecker, TextGrid, TextInterval, TextPoint, TextTier};
use praat_ordenes::fon::{agrega, AnyTier_hasPoint, AnyTier_timeToHighIndex, AnyTier_timeToLowIndex, AnyTier_timeToNearestIndex, Function_convertStandardToSpecialUnit, Function_convertToNonlogarithmic, IntervalTier_create, IntervalTier_hasBoundary, IntervalTier_hasTime, IntervalTier_removeLeftBoundary, IntervalTier_removeText, IntervalTier_timeToIndex, Sound_extractPart, Sound_getNearestZeroCrossing, SpellingChecker_addNewWord, SpellingChecker_nextNotAllowedWord, TextGrid_addTier_copy, TextGrid_convertToBackslashTrigraphs, TextGrid_convertToUnicode, TextGrid_createWithoutTiers, TextGrid_extractPart, TextInterval_create, TextInterval_setText, TextPoint_create, TextTier_create, TextTier_removeText, Pitch_LEVEL_FREQUENCY};
use praat_graficos::comun::{Melder_findInk};
use praat_ordenes::comun::{Melder_stringMatchesCriterion};
use praat_graficos::fon::{TextGrid_Pitch_drawSeparately, TextGrid_Sound_draw};

editor! { structTextGridArea as TextGridArea : structFunctionArea => structFunctionArea, structDataGui ; {
    borrowedSoundArea: SoundArea = Yo::NULO, borrowedSoundAnalysisArea: SoundAnalysisArea = Yo::NULO,
    selectedTier: i64 = 1, suppressRedraw: bool = false, suppressTextCursorJump: bool = false,
    findString: Option<String> = None, spellingChecker: Yo<SpellingChecker> = Yo::NULO,
    // Solo en v_mouse: el tramo al que se puede arrastrar y los tiers que se arrastran.
    anchorTime: f64 = undefined, clickedLeftBoundary: i64 = 0, leftDraggingBoundary: f64 = undefined, rightDraggingBoundary: f64 = undefined, draggingTime: f64 = undefined, draggingTiers: Vec<bool> = vec![], hasBeenDraggedBeyondVicinityRadiusAtLeastOnce: bool = false,
    extractSelectedTextGridPreserveTimesButton: GuiMenuItem = nulo(), extractSelectedTextGridTimeFromZeroButton: GuiMenuItem = nulo(),
} }
impl structTextGridArea {
    pub fn textGrid(&self) -> Yo<TextGrid> { self.data().como() }
    pub fn numberOfTiers(&self) -> i64 { self.textGrid().tiers.as_ref().map_or(0, |t| t.items.len() as i64) }
}
pub fn TextGridArea_create(editable: bool, optionalTextGridToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> TextGridArea { SoundArea_create_de(&cTextGridArea, structTextGridArea::default(), editable, optionalTextGridToCopy, boss) }
fn tier_en(me: TextGridArea, itier: i64) -> Daata { Daata::de(&mut *me.textGrid().tiers.as_mut().unwrap().items[itier as usize - 1]) }
pub fn AnyTextGridTier_identifyClass(anyTier: Daata) -> (Yo<IntervalTier>, Yo<TextTier>) { if anyTier.es::<IntervalTier>() { (anyTier.como(), Yo::NULO) } else { (Yo::NULO, anyTier.como()) } }
fn s(x: &Option<String>) -> &str { x.as_deref().unwrap_or("") }
/// Los elementos de una colección, desde 1.
trait En<T> { fn en(&self, i: i64) -> Yo<T>; fn size(&self) -> i64; }
impl<T> En<T> for praat_objetos::thing::CollectionOf<T> { fn en(&self, i: i64) -> Yo<T> { Yo::de((&self.at[i as usize - 1] as *const T).cast_mut()) } fn size(&self) -> i64 { self.at.len() as i64 } }
/// theSpeechSynthesizerLanguageNames
fn theSpeechSynthesizerLanguageNames() -> Vec<String> { praat_voz::CATALOGO.idiomas.iter().map(|p| p.nombre.clone()).collect() }
/// NUMfindFirst de textos: 0 si no está.
fn NUMfindFirst(x: &[String], y: &str) -> i64 { x.iter().position(|x| x == y).map_or(0, |i| i as i64 + 1) }
#[allow(non_snake_case)]
mod TranscriptionDefaults { pub const modelName: &str = "ggml-base.bin"; pub const languageName: &str = "Autodetect language"; }
#[allow(non_snake_case)]
mod DiarizationDefaults { pub const maxNumSpeakers: &str = "2"; pub const allowOverlap: bool = true; pub const nonSpeechLabel: &str = ""; pub const speechLabel: &str = "speech"; pub const clusterThreshold: &str = "0.7"; pub const segmentationStep: &str = "0.1"; }

fn checkTierSelection(mut me: TextGridArea, verbPhrase: &str) -> R<()> {
    if me.selectedTier < 1 || me.selectedTier > me.numberOfTiers() {
        return throw(cat!("To ", verbPhrase, ", first select a tier by clicking anywhere inside it."));
    }
    Ok(())
}
fn getSelectedInterval(mut me: TextGridArea) -> i64 {
    Melder_assert(me.selectedTier >= 1 || me.selectedTier <= me.numberOfTiers());
    let tier = tier_en(me, me.selectedTier).como::<IntervalTier>();
    IntervalTier_timeToIndex(&tier, me.startSelection())
}
fn getSelectedLeftBoundary(mut me: TextGridArea) -> i64 {
    Melder_assert(me.selectedTier >= 1 || me.selectedTier <= me.numberOfTiers());
    let tier = tier_en(me, me.selectedTier).como::<IntervalTier>();
    IntervalTier_hasBoundary(&tier, me.startSelection())
}
fn getSelectedPoint(mut me: TextGridArea) -> i64 {
    Melder_assert(me.selectedTier >= 1 || me.selectedTier <= me.numberOfTiers());
    let tier = tier_en(me, me.selectedTier).como::<TextTier>();
    Melder_assert(isdefined(me.startSelection()));
    AnyTier_hasPoint(&*tier, me.startSelection())
}
fn timeToInterval(mut me: TextGridArea, mut t: f64, mut tierNumber: i64, out_tmin: &mut f64, out_tmax: &mut f64) {
    Melder_assert(isdefined(t));
    let tier = tier_en(me, tierNumber);
    let (mut intervalTier, mut textTier) = AnyTextGridTier_identifyClass(tier);
    if intervalTier.si() {
        let mut iinterval: i64 = IntervalTier_timeToIndex(&intervalTier, t);
        if iinterval == 0 {
            if t < me.tmin() {
                iinterval = 1;
            } else {
                iinterval = intervalTier.intervals.size();
            }
        }
        Melder_assert(iinterval >= 1);
        Melder_assert(iinterval <= intervalTier.intervals.size());
        let mut interval = intervalTier.intervals.en(iinterval);
        *out_tmin = interval.xmin;
        *out_tmax = interval.xmax;
    } else {
        let n: i64 = textTier.points.size();
        if n == 0 {
            *out_tmin = me.tmin();
            *out_tmax = me.tmax();
        } else {
            let mut ipointleft: i64 = AnyTier_timeToLowIndex(&*textTier, t);
            *out_tmin = if ipointleft == 0 { me.tmin() } else { textTier.points.en(ipointleft).number };
            *out_tmax = if ipointleft == n { me.tmax() } else { textTier.points.en(ipointleft + 1).number };
        }
    }
    Melder_clipLeft!(me.tmin(), *out_tmin);
    Melder_clipRight!(*out_tmax, me.tmax());
}
fn insertBoundaryOrPoint(mut me: TextGridArea, mut itier: i64, mut t1: f64, mut t2: f64, mut insertSecond: bool) -> R<()> {
    let numberOfTiers: i64 = me.numberOfTiers();
    if itier < 1 || itier > numberOfTiers { return throw(cat!("No tier ", itier, ".")); }
    let (mut intervalTier, mut textTier) = AnyTextGridTier_identifyClass(tier_en(me, itier));
    Melder_assert(t1 <= t2);
    if intervalTier.si() {
        let mut rightNewInterval;
        let midNewInterval;
        let t1IsABoundary: bool = IntervalTier_hasTime(&intervalTier, t1) != 0;
        let t2IsABoundary: bool = IntervalTier_hasTime(&intervalTier, t2) != 0;
        if t1 == t2 && t1IsABoundary {
            return throw(cat!("Cannot add a boundary at ", Melder_fixed(t1, 6), " seconds, because there is already a boundary there."));
        }
        if t1IsABoundary && t2IsABoundary {
            return throw(cat!("Cannot add boundaries at ", Melder_fixed(t1, 6), " and ", Melder_fixed(t2, 6), " seconds, because there are already boundaries there."));
        }
        let iinterval: i64 = IntervalTier_timeToIndex(&intervalTier, t1);
        let iinterval2: i64 = if t1 == t2 { iinterval } else { IntervalTier_timeToIndex(&intervalTier, t2) };
        if iinterval == 0 || iinterval2 == 0 { return throw("The selection is outside the time domain of the intervals."); }
        let correctedIinterval2: i64 = if t2IsABoundary && iinterval2 == intervalTier.intervals.size() { iinterval2 + 1 } else { iinterval2 };
        if correctedIinterval2 > iinterval + 1 || (correctedIinterval2 > iinterval && !t2IsABoundary) { return throw("The selection straddles a boundary."); }
        let mut interval = intervalTier.intervals.en(iinterval);
        if t1 == t2 {
            FunctionArea_save(me, "Add boundary");
        } else {
            FunctionArea_save(me, "Add interval");
        }
        if itier == me.selectedTier {
            // El texto se reparte: lo de detrás de la selección, al intervalo de la derecha, y lo seleccionado, al del medio.
            let (text, left, right) = GuiText_getStringAndSelectionPosition(me.functionEditor().textArea);
            let text: Vec<char> = text.chars().collect();
            let (left, right) = (left as usize, right as usize);
            let trozo = |a: usize, b: usize| text[a..b].iter().collect::<String>();
            let wholeTextIsSelected = right - left == text.len();
            rightNewInterval = TextInterval_create(t2, interval.xmax, &trozo(right, text.len()))?;
            midNewInterval = TextInterval_create(t1, t2, &trozo(left, right))?;
            TextInterval_setText(&mut interval, &if !wholeTextIsSelected || t1 != t2 { trozo(0, left) } else { trozo(0, right) })?;
        } else {
            rightNewInterval = TextInterval_create(t2, interval.xmax, "")?;
            midNewInterval = TextInterval_create(t1, t2, "")?;
        }
        if t1IsABoundary {
            if interval.xmin != t1 { panic!("{}", &cat!("Boundary unequal: ", interval.xmin, " versus ", t1, ".")); }
            interval.xmax = t2;
            { let x = &cat!(s(&interval.text), s(&midNewInterval.text)); TextInterval_setText(&mut interval, &x)?; }
        } else if t2IsABoundary {
            if interval.xmax != t2 { panic!("{}", &cat!("Boundary unequal: ", interval.xmax, " versus ", t2, ".")); }
            interval.xmax = t1;
            Melder_assert(rightNewInterval.xmin == t2);
            Melder_assert(rightNewInterval.xmax == t2);
            rightNewInterval.xmin = t1;
            { let x = &cat!(s(&midNewInterval.text), s(&rightNewInterval.text)); TextInterval_setText(&mut rightNewInterval, &x)?; }
        } else {
            interval.xmax = t1;
            if t1 != t2 { agrega(&mut intervalTier.intervals, midNewInterval); }
        }
        agrega(&mut intervalTier.intervals, rightNewInterval);
        if insertSecond && numberOfTiers >= 2 && t1 == t2 {
            let mut tlast: f64 = interval.xmin;
            for jtier in 1..=numberOfTiers {
                if jtier != itier {
                    let mut startInterval: f64 = 0.0;
                    let mut endInterval: f64 = 0.0;
                    timeToInterval(me, t1, jtier, &mut startInterval, &mut endInterval);
                    if startInterval > tlast { tlast = startInterval; }
                }
            }
            if tlast > interval.xmin && tlast < t1 {
                let mut newInterval = TextInterval_create(tlast, t1, "")?;
                interval.xmax = tlast;
                agrega(&mut intervalTier.intervals, newInterval);
            }
        }
    } else {
        Melder_assert(isdefined(t1));
        if AnyTier_hasPoint(&*textTier, t1) != 0 {
            return throw(cat!("Cannot add a point at ", Melder_fixed(t1, 6), " seconds, because there is already a point there."));
        }
        FunctionArea_save(me, "Add point");
        let mut newPoint = TextPoint_create(t1, "")?;
        agrega(&mut textTier.points, newPoint);
    }
    me.setSelection(t1, t1);
    Ok(())
}
fn do_drawIntervalTier(mut me: TextGridArea, tier: Yo<IntervalTier>, mut itier: i64) {
    let platformUsesAntiAliasing: bool = false;
    let mut x1DC: i64 = 0;
    let mut x2DC: i64 = 0;
    let mut yDC: i64 = 0;
    (x1DC, yDC) = Graphics_WCtoDC(me.graphics(), me.startWindow(), 0.0);
    (x2DC, yDC) = Graphics_WCtoDC(me.graphics(), me.endWindow(), 0.0);
    Graphics_setPercentSignIsItalic(me.graphics(), me.iB("useTextStyles"));
    Graphics_setNumberSignIsBold(me.graphics(), me.iB("useTextStyles"));
    Graphics_setCircumflexIsSuperscript(me.graphics(), me.iB("useTextStyles"));
    Graphics_setUnderscoreIsSubscript(me.graphics(), me.iB("useTextStyles"));
    let selectedInterval: i64 = if itier == me.selectedTier { getSelectedInterval(me) } else { 0 };
    let numberOfIntervals: i64 = tier.intervals.size();
    if me.startSelection() == me.endSelection() && me.startSelection() >= me.startWindow() && me.startSelection() <= me.endWindow() {
        let mut cursorAtBoundary: bool = false;
        for iinterval in 2..=numberOfIntervals {
            let mut interval = tier.intervals.en(iinterval);
            if interval.xmin == me.startSelection() { cursorAtBoundary = true; }
        }
        if !cursorAtBoundary {
            let dy: f64 = Graphics_dyMMtoWC(me.graphics(), 1.5);
            Graphics_setGrey(me.graphics(), 0.8);
            Graphics_setLineWidth(me.graphics(), if platformUsesAntiAliasing { 6.0 } else { 5.0 });
            Graphics_line(me.graphics(), me.startSelection(), 0.0, me.startSelection(), 1.0);
            Graphics_setLineWidth(me.graphics(), 1.0);
            if me.editable() {
                Graphics_setColour(me.graphics(), Melder_BLUE);
                Graphics_circle_mm(me.graphics(), me.startSelection(), 1.0 - dy, 3.0);
            }
        }
    }
    Graphics_setTextAlignment(me.graphics(), me.iE("alignment"), Graphics_HALF);
    for iinterval in 1..=numberOfIntervals {
        let mut interval = tier.intervals.en(iinterval);
        let mut startInterval: f64 = interval.xmin;
        let mut endInterval: f64 = interval.xmax;
        Melder_clipLeft!(me.tmin(), startInterval);
        Melder_clipRight!(endInterval, me.tmax());
        if startInterval >= endInterval { continue; }
        let intervalIsSelected: bool = (selectedInterval == iinterval);
        if startInterval >= me.startWindow() && startInterval <= me.endWindow() && iinterval > 1 {
            let boundaryIsSelected: bool = (me.selectedTier == itier && startInterval == me.startSelection());
            Graphics_setColour(me.graphics(), DataGui_defaultForegroundColour(me, boundaryIsSelected));
            Graphics_setLineWidth(me.graphics(), if platformUsesAntiAliasing { 6.0 } else { 5.0 });
            Graphics_line(me.graphics(), startInterval, 0.0, startInterval, 1.0);
            if startInterval == me.startSelection() {
                Graphics_setColour(me.graphics(), Melder_YELLOW);
                Graphics_setLineWidth(me.graphics(), if platformUsesAntiAliasing { 2.0 } else { 1.0 });
                Graphics_line(me.graphics(), startInterval, 0.0, startInterval, 1.0);
            }
        }
        Graphics_setLineWidth(me.graphics(), 1.0);
        if interval.text.is_some() && endInterval >= me.startWindow() && startInterval <= me.endWindow() {
            let t1: f64 = max(me.startWindow(), startInterval);
            let t2: f64 = min(me.endWindow(), endInterval);
            Graphics_setColour(me.graphics(), DataGui_defaultForegroundColour(me, intervalIsSelected));
            Graphics_rectangleText_wrapAndTruncate(me.graphics(), t1, t2, 0.0, 1.0, s(&interval.text));
            Graphics_setColour(me.graphics(), Melder_BLACK);
        }
    }
    Graphics_setPercentSignIsItalic(me.graphics(), true);
    Graphics_setNumberSignIsBold(me.graphics(), true);
    Graphics_setCircumflexIsSuperscript(me.graphics(), true);
    Graphics_setUnderscoreIsSubscript(me.graphics(), true);
}
fn do_drawTextTier(mut me: TextGridArea, tier: Yo<TextTier>, mut itier: i64) {
    let platformUsesAntiAliasing: bool = false;
    let numberOfPoints: i64 = tier.points.size();
    Graphics_setPercentSignIsItalic(me.graphics(), me.iB("useTextStyles"));
    Graphics_setNumberSignIsBold(me.graphics(), me.iB("useTextStyles"));
    Graphics_setCircumflexIsSuperscript(me.graphics(), me.iB("useTextStyles"));
    Graphics_setUnderscoreIsSubscript(me.graphics(), me.iB("useTextStyles"));
    if me.startSelection() == me.endSelection() && me.startSelection() >= me.startWindow() && me.startSelection() <= me.endWindow() {
        let mut cursorAtPoint: bool = false;
        for ipoint in 1..=numberOfPoints {
            let mut point = tier.points.en(ipoint);
            if point.number == me.startSelection() { cursorAtPoint = true; }
        }
        if !cursorAtPoint {
            let dy: f64 = Graphics_dyMMtoWC(me.graphics(), 1.5);
            Graphics_setGrey(me.graphics(), 0.8);
            Graphics_setLineWidth(me.graphics(), if platformUsesAntiAliasing { 6.0 } else { 5.0 });
            Graphics_line(me.graphics(), me.startSelection(), 0.0, me.startSelection(), 1.0);
            Graphics_setLineWidth(me.graphics(), 1.0);
            if me.editable() {
                Graphics_setColour(me.graphics(), DataGuiColour_EDITABLE);
                Graphics_circle_mm(me.graphics(), me.startSelection(), 1.0 - dy, 3.0);
            }
        }
    }
    Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_HALF);
    for ipoint in 1..=numberOfPoints {
        let mut point = tier.points.en(ipoint);
        let t: f64 = point.number;
        if t >= me.startWindow() && t <= me.endWindow() {
            let pointIsSelected: bool = (itier == me.selectedTier && t == me.startSelection());
            Graphics_setColour(me.graphics(), DataGui_defaultForegroundColour(me, pointIsSelected));
            Graphics_setLineWidth(me.graphics(), if platformUsesAntiAliasing { 6.0 } else { 5.0 });
            Graphics_line(me.graphics(), t, 0.0, t, 0.2);
            Graphics_line(me.graphics(), t, 0.8, t, 1.0);
            Graphics_setLineWidth(me.graphics(), 1.0);
            if me.startSelection() == t || me.endSelection() == t {
                Graphics_setLineWidth(me.graphics(), 1.0);
                Graphics_setColour(me.graphics(), DataGuiColour_AREA_BACKGROUND);
                Graphics_line(me.graphics(), t, 0.2, t, 0.8);
                Graphics_setLineWidth(me.graphics(), 1.0);
            }
            if me.startSelection() == me.endSelection() && t == me.startSelection() {
                Graphics_setColour(me.graphics(), Melder_YELLOW);
                Graphics_setLineWidth(me.graphics(), if platformUsesAntiAliasing { 2.0 } else { 1.0 });
                Graphics_line(me.graphics(), t, 0.0, t, 0.2);
                Graphics_line(me.graphics(), t, 0.8, t, 1.0);
                Graphics_setLineWidth(me.graphics(), 1.0);
            }
            Graphics_setColour(me.graphics(), DataGui_defaultForegroundColour(me, pointIsSelected));
            if let Some(mark) = &point.mark { Graphics_text(me.graphics(), t, 0.5, mark); }
        }
    }
    Graphics_setPercentSignIsItalic(me.graphics(), true);
    Graphics_setNumberSignIsBold(me.graphics(), true);
    Graphics_setCircumflexIsSuperscript(me.graphics(), true);
    Graphics_setUnderscoreIsSubscript(me.graphics(), true);
}
fn localY_fraction_toTier(mut me: TextGridArea, mut localY_fraction: f64) -> R<i64> {
    let numberOfTiers: i64 = me.numberOfTiers();
    let mut tierNumber: i64 = numberOfTiers - Melder_ifloor(localY_fraction * (numberOfTiers as f64))?;
    Melder_clip!(1, tierNumber, numberOfTiers);
    Ok(tierNumber)
}
fn menu_cb_SaveWholeTextGridAsTextFile(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let Some(file) = cmd.EDITOR_SAVE(e, "Save whole TextGrid as text file", None, || cat!(me.data().name(), ".TextGrid"))? else { return Ok(()) };
    Data_writeToTextFile(&*me.textGrid(), &file)?;
    Ok(())
}
fn menu_cb_Cut(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    GuiText_cut(me.functionEditor().textArea);
    Ok(())
}
fn menu_cb_Copy(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    GuiText_copy(me.functionEditor().textArea);
    Ok(())
}
fn menu_cb_Paste(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    GuiText_paste(me.functionEditor().textArea);
    Ok(())
}
fn menu_cb_Erase(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    GuiText_remove(me.functionEditor().textArea);
    Ok(())
}
fn menu_cb_ConvertToBackslashTrigraphs(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    FunctionArea_save(me, "Convert to Backslash Trigraphs");
    TextGrid_convertToBackslashTrigraphs(&mut *me.textGrid())?;
    Melder_assert(isdefined(me.startSelection()));
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_ConvertToUnicode(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    FunctionArea_save(me, "Convert to Unicode");
    TextGrid_convertToUnicode(&mut *me.textGrid())?;
    Melder_assert(isdefined(me.startSelection()));
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
/// Dónde empieza `find` en `text`, en letras desde 0.
fn str32str(text: &str, find: &str) -> Option<i64> { text.find(find).map(|i| text[..i].chars().count() as i64) }
fn Melder_length(x: &str) -> i64 { x.chars().count() as i64 }
fn findInTier(mut me: TextGridArea) -> R<()> {
    checkTierSelection(me, "find a text")?;
    let anyTier = tier_en(me, me.selectedTier);
    let findString = me.findString.clone().unwrap_or_default();
    if anyTier.es::<IntervalTier>() {
        let tier = anyTier.como::<IntervalTier>();
        for iinterval in IntervalTier_timeToIndex(&tier, me.startSelection()) + 1..=tier.intervals.size() {
            let mut interval = tier.intervals.en(iinterval);
            if let Some(position) = interval.text.as_ref().and_then(|text| str32str(text, &findString)) {
                me.setSelection(interval.xmin, interval.xmax);
                Melder_assert(isdefined(me.startSelection()));
                FunctionEditor_scrollToNewSelection(me.functionEditor(), me.startSelection());
                if me.editable() { GuiText_setSelection(me.functionEditor().textArea, position, position + Melder_length(&findString)); }
                return Ok(());
            }
        }
        Melder_beep();
    } else {
        let tier = anyTier.como::<TextTier>();
        for ipoint in AnyTier_timeToLowIndex(&*tier, me.startSelection()) + 1..=tier.points.size() {
            let mut point = tier.points.en(ipoint);
            if let Some(position) = point.mark.as_ref().and_then(|text| str32str(text, &findString)) {
                me.setSelection(point.number, point.number);
                Melder_assert(isdefined(me.startSelection()));
                FunctionEditor_scrollToNewSelection(me.functionEditor(), point.number);
                if me.editable() { GuiText_setSelection(me.functionEditor().textArea, position, position + Melder_length(&findString)); }
                return Ok(());
            }
        }
        Melder_beep();
    }
    Ok(())
}
fn do_find(me: TextGridArea) -> R<()> {
    let Some(findString) = &me.findString else { return Ok(()) };
    if me.editable() {
        let (label, _, right) = GuiText_getStringAndSelectionPosition(me.functionEditor().textArea);
        let resto: String = label.chars().skip(right as usize).collect();
        if let Some(position) = str32str(&resto, findString) {
            let position = right + position;
            GuiText_setSelection(me.functionEditor().textArea, position, position + Melder_length(findString));
            return Ok(());
        }
    }
    findInTier(me)
}
fn menu_cb_Find(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Find text", None)? {
        cmd.TEXTFIELD("findString", "Text", "", 3)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut findString = v.texto("findString");
    me.findString = Some(findString);
    do_find(me)?;
    Ok(())
}
fn menu_cb_FindAgain(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_find(me)?;
    Ok(())
}
fn QUERY_DATA_FOR_REAL__GetStartingPointOfInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    checkTierSelection(me, "query the starting point of an interval")?;
    let anyTier = tier_en(me, me.selectedTier);
    if !(anyTier.es::<IntervalTier>()) { return throw("The selected tier is not an interval tier.") }
    let tier = anyTier.como::<IntervalTier>();
    let iinterval: i64 = IntervalTier_timeToIndex(&tier, me.startSelection());
    let result: f64 = if iinterval < 1 || iinterval > tier.intervals.size() { undefined } else { tier.intervals.en(iinterval).xmin };
    cmd.FOR_REAL(result, " seconds");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__GetEndPointOfInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    checkTierSelection(me, "query the end point of an interval")?;
    let anyTier = tier_en(me, me.selectedTier);
    if !(anyTier.es::<IntervalTier>()) { return throw("The selected tier is not an interval tier.") }
    let tier = anyTier.como::<IntervalTier>();
    let iinterval: i64 = IntervalTier_timeToIndex(&tier, me.startSelection());
    let result: f64 = if iinterval < 1 || iinterval > tier.intervals.size() { undefined } else { tier.intervals.en(iinterval).xmax };
    cmd.FOR_REAL(result, " seconds");
    Ok(())
}
fn QUERY_DATA_FOR_STRING__GetLabelOfInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    checkTierSelection(me, "query the label of an interval")?;
    let anyTier = tier_en(me, me.selectedTier);
    if !(anyTier.es::<IntervalTier>()) { return throw("The selected tier is not an interval tier.") }
    let tier = anyTier.como::<IntervalTier>();
    let iinterval: i64 = IntervalTier_timeToIndex(&tier, me.startSelection());
    let result = if iinterval < 1 || iinterval > tier.intervals.size() { String::new() } else { s(&tier.intervals.en(iinterval).text).to_string() };
    cmd.FOR_STRING(&result);
    Ok(())
}
fn gui_text_cb_changed(mut me: TextGridArea, t: GuiTextEvent) -> R<()> {
    if me.suppressRedraw { return Ok(()); }
    if me.selectedTier != 0 {
        let mut text = GuiText_getString(me.functionEditor().textArea);
        let (mut intervalTier, mut textTier) = AnyTextGridTier_identifyClass(tier_en(me, me.selectedTier));
        if intervalTier.si() {
            let selectedInterval: i64 = getSelectedInterval(me);
            if selectedInterval != 0 {
                let mut interval = intervalTier.intervals.en(selectedInterval);
                TextInterval_setText(&mut interval, &text)?;
                me.suppressTextCursorJump = true;
                FunctionArea_broadcastDataChanged(me);
                me.suppressTextCursorJump = false;
            }
        } else {
            let selectedPoint: i64 = getSelectedPoint(me);
            if selectedPoint != 0 {
                let mut point = textTier.points.en(selectedPoint);
                point.mark = Melder_findInk(&text).map(|_| text.clone()); // sin tinta no hay texto
                me.suppressTextCursorJump = true;
                FunctionArea_broadcastDataChanged(me);
                me.suppressTextCursorJump = false;
            }
        }
    }
    Ok(())
}
fn menu_cb_TextGridSettings(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("TextGrid settings", None)? {
        cmd.POSITIVE("fontSize", "Font size (points)", me.dS("fontSize"))?;
        cmd.OPTIONMENU_ENUM(&kGraphics_horizontalAlignment::E, "textAlignmentInIntervals", "Text alignment in intervals", kGraphics_horizontalAlignment::E.omision)?;
        cmd.OPTIONMENU("useTextStyles", "The symbols %#_^ in labels", me.dB("useTextStyles") as i64 + 1)?;
        cmd.OPTION("are shown as typed");
        cmd.OPTION("mean italic/bold/sub/super");
    if me.editable() {
        cmd.OPTIONMENU("shiftDragMultiple", "With the shift key, you drag", me.dB("shiftDragMultiple") as i64 + 1)?;
            cmd.OPTION("a single boundary");
            cmd.OPTION("multiple boundaries");
    }
        cmd.OPTIONMENU_ENUM(&kTextGridArea_showNumberOf::E, "showNumberOf", "Show number of", kTextGridArea_showNumberOf::E.omision)?;
        cmd.OPTIONMENU_ENUM(&kMelder_string::E, "paintIntervalsGreenWhoseLabel", "Paint intervals green whose label...", kMelder_string::E.omision)?;
        cmd.SENTENCE("theText", "...the text", me.dS("greenString"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_OPTION("useTextStyles", me.iB("useTextStyles") as i32 + 1);
        cmd.SET_REAL("fontSize", me.iR("fontSize"));
        cmd.SET_ENUM("textAlignmentInIntervals", &kGraphics_horizontalAlignment::E, me.iE("alignment"));
    if me.editable() { cmd.SET_OPTION("shiftDragMultiple", me.iB("shiftDragMultiple") as i32 + 1); }
        cmd.SET_ENUM("showNumberOf", &kTextGridArea_showNumberOf::E, me.iE("showNumberOf"));
        cmd.SET_ENUM("paintIntervalsGreenWhoseLabel", &kMelder_string::E, me.iE("greenMethod"));
        cmd.SET_STRING("theText", &me.iS("greenString"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut fontSize = v.real("fontSize");
    let mut textAlignmentInIntervals = v.opcion("textAlignmentInIntervals");
    let mut useTextStyles = v.opcion("useTextStyles");
    let mut showNumberOf = v.opcion("showNumberOf");
    let mut paintIntervalsGreenWhoseLabel = v.opcion("paintIntervalsGreenWhoseLabel");
    let mut theText = v.texto("theText");
    me.setInstancePref("useTextStyles", useTextStyles != 1);
    me.setInstancePref("fontSize", fontSize);
    me.setInstancePref("alignment", textAlignmentInIntervals);
    if me.editable() { me.setInstancePref("shiftDragMultiple", v.opcion("shiftDragMultiple") != 1); }
    me.setInstancePref("showNumberOf", showNumberOf);
    me.setInstancePref("greenMethod", paintIntervalsGreenWhoseLabel);
    me.setInstancePref("greenString", theText);
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn do_selectAdjacentTier(mut me: TextGridArea, mut previous: bool) {
    let n: i64 = me.numberOfTiers();
    if n >= 2 {
        me.selectedTier = if previous { if me.selectedTier > 1 { me.selectedTier - 1 } else { n } } else if me.selectedTier < n { me.selectedTier + 1 } else { 1 };
        let mut startInterval: f64 = 0.0;
        let mut endInterval: f64 = 0.0;
        timeToInterval(me, me.startSelection(), me.selectedTier, &mut startInterval, &mut endInterval);
        me.setSelection(startInterval, endInterval);
        Melder_assert(isdefined(me.startSelection()));
        FunctionEditor_selectionMarksChanged(me.functionEditor());
    }
}
fn menu_cb_SelectPreviousTier(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_selectAdjacentTier(me, true);
    Ok(())
}
fn menu_cb_SelectNextTier(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_selectAdjacentTier(me, false);
    Ok(())
}
fn do_selectAdjacentInterval(mut me: TextGridArea, mut previous: bool, mut shift: bool) {
    if me.selectedTier < 1 || me.selectedTier > me.numberOfTiers() { return; }
    let (intervalTier, textTier) = AnyTextGridTier_identifyClass(tier_en(me, me.selectedTier));
    if intervalTier.si() {
        let n: i64 = intervalTier.intervals.size();
        if n >= 2 {
            let mut iinterval: i64 = IntervalTier_timeToIndex(&intervalTier, me.startSelection());
            if shift {
                let binterval: i64 = IntervalTier_timeToIndex(&intervalTier, me.startSelection());
                let mut einterval: i64 = IntervalTier_timeToIndex(&intervalTier, me.endSelection());
                if me.endSelection() == intervalTier.xmax { einterval += 1; }
                if binterval < iinterval && einterval > iinterval + 1 {
                    let mut interval = intervalTier.intervals.en(iinterval);
                    me.setSelection(interval.xmin, interval.xmax);
                } else if previous {
                    if einterval > iinterval + 1 {
                        if einterval <= n + 1 {
                            let mut interval = intervalTier.intervals.en(einterval - 1);
                            me.setSelection(me.startSelection(), interval.xmin);
                        }
                    } else if binterval > 1 {
                        let mut interval = intervalTier.intervals.en(binterval - 1);
                        me.setSelection(interval.xmin, me.endSelection());
                    }
                } else {
                    if binterval < iinterval {
                        if binterval > 0 {
                            let mut interval = intervalTier.intervals.en(binterval);
                            me.setSelection(interval.xmax, me.endSelection());
                        }
                    } else if einterval <= n {
                        let mut interval = intervalTier.intervals.en(einterval);
                        me.setSelection(me.startSelection(), interval.xmax);
                    }
                }
            } else {
                iinterval = if previous { if iinterval > 1 { iinterval - 1 } else { n } } else if iinterval < n { iinterval + 1 } else { 1 };
                let mut interval = intervalTier.intervals.en(iinterval);
                me.setSelection(interval.xmin, interval.xmax);
            }
            Melder_assert(isdefined(me.startSelection()));
            FunctionEditor_scrollToNewSelection(me.functionEditor(), if iinterval == n { me.startSelection() } else if iinterval == 1 { me.endSelection() } else { 0.5 * (me.startSelection() + me.endSelection()) });
        }
    } else {
        let n: i64 = textTier.points.size();
        if n >= 2 {
            let mut ipoint: i64 = AnyTier_timeToHighIndex(&*textTier, me.startSelection());
            ipoint = if previous { if ipoint > 1 { ipoint - 1 } else { n } } else if ipoint < n { ipoint + 1 } else { 1 };
            let mut point = textTier.points.en(ipoint);
            me.setSelection(point.number, point.number);
            Melder_assert(isdefined(me.startSelection()));
            FunctionEditor_scrollToNewSelection(me.functionEditor(), me.startSelection());
        }
    }
}
fn menu_cb_SelectPreviousInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_selectAdjacentInterval(me, true, false);
    Ok(())
}
fn menu_cb_SelectNextInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_selectAdjacentInterval(me, false, false);
    Ok(())
}
fn menu_cb_ExtendSelectPreviousInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_selectAdjacentInterval(me, true, true);
    Ok(())
}
fn menu_cb_ExtendSelectNextInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_selectAdjacentInterval(me, false, true);
    Ok(())
}
fn menu_cb_DrawVisibleTextGrid(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Draw visible TextGrid", None)? {
    me.v_form_pictureWindow(cmd)?;
    me.v_form_pictureMargins(cmd)?;
    me.v_form_pictureSelection(cmd)?;
        cmd.BOOLEAN("garnish", "Garnish", me.dB("picture_garnish"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    me.v_ok_pictureWindow(cmd);
    me.v_ok_pictureMargins(cmd);
    me.v_ok_pictureSelection(cmd);
        cmd.SET_BOOLEAN("garnish", me.cB("picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.v_do_pictureMargins(cmd, &v);
    me.v_do_pictureSelection(cmd, &v);
    me.setClassPref("picture_garnish", garnish);
    DataGui_pinta(me, |g| {
        TextGrid_Sound_draw(&me.textGrid(), None, g, me.startWindow(), me.endWindow(), true, me.iB("useTextStyles"), garnish)?;
        FunctionArea_garnishPicture(me, g);
        Ok(())
    })?;
    Ok(())
}
fn menu_cb_DrawVisibleSoundAndTextGrid(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Draw visible sound and TextGrid", None)? {
    me.v_form_pictureWindow(cmd)?;
    me.v_form_pictureMargins(cmd)?;
    me.v_form_pictureSelection(cmd)?;
        cmd.BOOLEAN("garnish", "Garnish", me.dB("picture_garnish"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    me.v_ok_pictureWindow(cmd);
    me.v_ok_pictureMargins(cmd);
    me.v_ok_pictureSelection(cmd);
        cmd.SET_BOOLEAN("garnish", me.cB("picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.v_do_pictureMargins(cmd, &v);
    me.v_do_pictureSelection(cmd, &v);
    me.setClassPref("picture_garnish", garnish);
    DataGui_pinta(me, |g| {
        {
            let mut sound = me.borrowedSoundArea.trozo(me.startWindow(), me.endWindow(), true)?;
            TextGrid_Sound_draw(&me.textGrid(), Some(&sound), g, me.startWindow(), me.endWindow(), true, me.iB("useTextStyles"), garnish)?;
        }
        FunctionArea_garnishPicture(me, g);
        Ok(())
    })?;
    Ok(())
}
fn menu_cb_DrawTextGridAndPitch(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Draw TextGrid and Pitch separately", None)? {
    me.v_form_pictureWindow(cmd)?;
        cmd.COMMENT("TextGrid:")?;
        cmd.BOOLEAN("showBoundariesAndPoints", "Show boundaries and points", me.dB("picture_showBoundaries"))?;
        cmd.COMMENT("Pitch:")?;
        cmd.BOOLEAN("speckle", "Speckle", me.dB("picture_pitch_speckle"))?;
    me.v_form_pictureMargins(cmd)?;
    me.v_form_pictureSelection(cmd)?;
        cmd.BOOLEAN("garnish", "Garnish", me.dB("picture_garnish"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    me.v_ok_pictureWindow(cmd);
        cmd.SET_BOOLEAN("showBoundariesAndPoints", me.cB("picture_showBoundaries"));
        cmd.SET_BOOLEAN("speckle", me.cB("picture_pitch_speckle"));
    me.v_ok_pictureMargins(cmd);
    me.v_ok_pictureSelection(cmd);
        cmd.SET_BOOLEAN("garnish", me.cB("picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut showBoundariesAndPoints = v.logico("showBoundariesAndPoints");
    let mut speckle = v.logico("speckle");
    let mut garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.setClassPref("picture_showBoundaries", showBoundariesAndPoints);
    me.setClassPref("picture_pitch_speckle", speckle);
    me.v_do_pictureMargins(cmd, &v);
    me.v_do_pictureSelection(cmd, &v);
    me.setClassPref("picture_garnish", garnish);
    SoundAnalysisArea_haveVisiblePitch(me.borrowedSoundAnalysisArea)?;
    DataGui_pinta(me, |g| {
        let borrowedPitchUnit = me.borrowedSoundAnalysisArea.dynamic_instancePref_pitch_unit();
        let pitchFloor_hidden: f64 = Function_convertStandardToSpecialUnit(&*me.borrowedSoundAnalysisArea.d_pitch.get(), me.borrowedSoundAnalysisArea.dynamic_instancePref_pitch_floor(), Pitch_LEVEL_FREQUENCY, (borrowedPitchUnit as i64));
        let pitchCeiling_hidden: f64 = Function_convertStandardToSpecialUnit(&*me.borrowedSoundAnalysisArea.d_pitch.get(), me.borrowedSoundAnalysisArea.dynamic_instancePref_pitch_ceilingOrTop(), Pitch_LEVEL_FREQUENCY, (borrowedPitchUnit as i64));
        let pitchFloor_overt: f64 = Function_convertToNonlogarithmic(&*me.borrowedSoundAnalysisArea.d_pitch.get(), pitchFloor_hidden, Pitch_LEVEL_FREQUENCY, (borrowedPitchUnit as i64));
        let pitchCeiling_overt: f64 = Function_convertToNonlogarithmic(&*me.borrowedSoundAnalysisArea.d_pitch.get(), pitchCeiling_hidden, Pitch_LEVEL_FREQUENCY, (borrowedPitchUnit as i64));
        let borrowedPitchViewFrom: f64 = me.borrowedSoundAnalysisArea.dynamic_instancePref_pitch_viewFrom();
        let borrowedPitchViewTo: f64 = me.borrowedSoundAnalysisArea.dynamic_instancePref_pitch_viewTo();
        let pitchViewFrom_overt: f64 = if borrowedPitchViewFrom < borrowedPitchViewTo { borrowedPitchViewFrom } else { pitchFloor_overt };
        let pitchViewTo_overt: f64 = if borrowedPitchViewFrom < borrowedPitchViewTo { borrowedPitchViewTo } else { pitchCeiling_overt };
        TextGrid_Pitch_drawSeparately(&me.textGrid(), &me.borrowedSoundAnalysisArea.d_pitch.get(), g, me.startWindow(), me.endWindow(), pitchViewFrom_overt, pitchViewTo_overt, showBoundariesAndPoints, me.iB("useTextStyles"), garnish, speckle, ek::kPitch_unit(borrowedPitchUnit))?;
        FunctionArea_garnishPicture(me, g);
        Ok(())
    })?;
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractSelectedTextGrid_preserveTimes(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.endSelection() <= me.startSelection() { return throw("No selection."); }
    let mut result = TextGrid_extractPart(&me.textGrid(), me.startSelection(), me.endSelection(), true)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractSelectedTextGrid_timeFromZero(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.endSelection() <= me.startSelection() { return throw("No selection."); }
    let mut result = TextGrid_extractPart(&me.textGrid(), me.startSelection(), me.endSelection(), false)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
fn menu_cb_AlignInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    checkTierSelection(me, "align words")?;
    let tier = tier_en(me, me.selectedTier);
    if !tier.es::<IntervalTier>() {
        return throw(cat!("Alignment works only for interval tiers, whereas tier ", me.selectedTier, " is a point tier.\nSelect an interval tier instead."));
    }
    let intervalNumber: i64 = getSelectedInterval(me);
    if intervalNumber == 0 { return throw("Select an interval first"); }
    if !me.iB("align_includeWords") && !me.iB("align_includePhonemes") {
        return throw("Nothing to be done.\nPlease switch on \"Include words\" and/or \"Include phonemes\" in the \"Alignment settings\".");
    }
    FunctionArea_save(me, "Align interval");
    let idioma = me.iS("align_language").to_string();
    // Praat lee de un LongSound solo el intervalo; aquí se lee entero, así que un archivo muy largo gasta más memoria. Sin comparar todavía.
    let (largo, corto) = (me.borrowedSoundArea.longSound(), me.borrowedSoundArea.sound());
    let entero = if largo.si() { let mut s = praat_ordenes::fon::LongSound_extractPart(&largo, largo.xmin, largo.xmax, true)?; s.name = largo.name.clone(); Some(s) } else { None };
    praat_ordenes::fon::TextGrid_anySound_alignInterval(&mut me.textGrid(), match &entero { Some(s) => s, None => &corto }, me.selectedTier, intervalNumber, &idioma, me.iB("align_includeWords"), me.iB("align_includePhonemes"))?;
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_AlignmentSettings(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Alignment settings", None)? {
        cmd.OPTIONMENU("language", "Language", NUMfindFirst(&theSpeechSynthesizerLanguageNames(), "English (Great Britain)"))?;
    for i in 1..=theSpeechSynthesizerLanguageNames().len() {
            cmd.OPTION(&theSpeechSynthesizerLanguageNames()[i as usize - 1]);
    }
        cmd.BOOLEAN("includeWords", "Include words", me.dB("align_includeWords"))?;
        cmd.BOOLEAN("includePhonemes", "Include phonemes", me.dB("align_includePhonemes"))?;
        cmd.BOOLEAN("allowSilences", "Allow silences", me.dB("align_allowSilences"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    let mut prefVoice: i32 = (NUMfindFirst(&theSpeechSynthesizerLanguageNames(), &me.iS("align_language")) as i32);
    if prefVoice == 0 {
        prefVoice = (NUMfindFirst(&theSpeechSynthesizerLanguageNames(), "English (Great Britain)") as i32);
    }
        cmd.SET_OPTION("language", prefVoice);
        cmd.SET_BOOLEAN("includeWords", me.iB("align_includeWords"));
        cmd.SET_BOOLEAN("includePhonemes", me.iB("align_includePhonemes"));
        cmd.SET_BOOLEAN("allowSilences", me.iB("align_allowSilences"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut language = v.opcion("language");
    let mut includeWords = v.logico("includeWords");
    let mut includePhonemes = v.logico("includePhonemes");
    let mut allowSilences = v.logico("allowSilences");
    me.setInstancePref("align_language", theSpeechSynthesizerLanguageNames()[language as usize - 1].clone());
    me.setInstancePref("align_includeWords", includeWords);
    me.setInstancePref("align_includePhonemes", includePhonemes);
    me.setInstancePref("align_allowSilences", allowSilences);
    Ok(())
}
fn menu_cb_TranscribeInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    checkTierSelection(me, "transcribe interval")?;
    let tier = tier_en(me, me.selectedTier);
    if !tier.es::<IntervalTier>() {
        return throw(cat!("Transcription works only for interval tiers, whereas tier ", me.selectedTier, " is a point tier.\nSelect an interval tier instead."));
    }
    let intervalNumber: i64 = getSelectedInterval(me);
    if intervalNumber == 0 { return throw("Select an interval first"); }
    {
        FunctionArea_save(me, "Transcribe interval");
        let mut textGrid = me.textGrid();
        TextGrid_Sound_transcribeInterval(&mut textGrid, &me.borrowedSoundArea.sound(), me.selectedTier, intervalNumber, &me.iS("transcribe_model"), &me.iS("transcribe_language"), me.iB("transcribe_includeWords"), me.iB("transcribe_useVad"), (me.iR("vad_speechThreshold"), me.iR("vad_minNonSpeech"), me.iR("vad_minSpeech"), me.iR("vad_speechPadding")), me.iB("transcribe_diarize"),
            Hablantes { maxNumSpeakers: me.iI("diarize_maxNumSpeakers"), allowSpeakersOverlap: me.iB("diarize_allowOverlap"), clusterThreshold: me.iR("diarize_clusterThreshold"), segmentationStep: me.iR("diarize_segmentationStep") })?;
    }
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_TranscriptionSettings(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Transcription settings", Some("transcription with whisper.cpp"))? {
        cmd.HEADING("Transcription...")?;
        cmd.LIST("modelIndex", "Whisper model", vec![], 1)?;
        cmd.OPTIONMENU("language", "Language", NUMfindFirst(&theSpeechRecognizerLanguageNames(), TranscriptionDefaults::languageName))?;
    for i in 1..=theSpeechRecognizerLanguageNames().len() {
            cmd.OPTION(&theSpeechRecognizerLanguageNames()[i as usize - 1]);
    }
        cmd.BOOLEAN("includeWords", "Include words", me.dB("transcribe_includeWords"))?;
        cmd.HEADING("Non-speech detection...")?;
        cmd.BOOLEAN("useVad", "Detect non-speech", me.dB("transcribe_useVad"))?;
        cmd.NONNEGATIVE("speechProbabilityThreshold", "Speech probability threshold (0-1)", me.dS("vad_speechThreshold"))?;
        cmd.NONNEGATIVE("minNonSpeechDuration", "Min. gap between speech segments (s)", me.dS("vad_minNonSpeech"))?;
        cmd.NONNEGATIVE("minSpeechDuration", "Min. speech segment (s)", me.dS("vad_minSpeech"))?;
        cmd.NONNEGATIVE("speechPad", "Padding around speech segments (s)", me.dS("vad_speechPadding"))?;
        cmd.HEADING("Diarization...")?;
        cmd.BOOLEAN("includeDiarization", "Include diarization", me.dB("transcribe_diarize"))?;
        cmd.NATURAL("maxNumSpeakers", "Max. number of speakers (≥ 2)", DiarizationDefaults::maxNumSpeakers)?;
        cmd.BOOLEAN("allowSpeakersOverlap", "Allow speakers to overlap", DiarizationDefaults::allowOverlap)?;
        cmd.POSITIVE("clusterThreshold", "Clustering threshold (0-2)", DiarizationDefaults::clusterThreshold)?;
        cmd.POSITIVE("segmentationStep", "Segmentation step (0-1)", DiarizationDefaults::segmentationStep)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    let modelNames = theCurrentSpeechRecognizerModelNames();
    if !(!modelNames.is_empty()) { return throw("Found no Whisper-cpp models to do speech recognition with.\nYou can install them into the subfolders “whispercpp” of the folder “models” in the Praat preferences folder.") }
        cmd.SET_BOOLEAN("includeWords", me.iB("transcribe_includeWords"));
        cmd.SET_BOOLEAN("includeDiarization", me.iB("transcribe_diarize"));
        cmd.SET_BOOLEAN("useVad", me.iB("transcribe_useVad"));
        cmd.SET_REAL("speechProbabilityThreshold", me.iR("vad_speechThreshold"));
        cmd.SET_REAL("minNonSpeechDuration", me.iR("vad_minNonSpeech"));
        cmd.SET_REAL("minSpeechDuration", me.iR("vad_minSpeech"));
        cmd.SET_REAL("speechPad", me.iR("vad_speechPadding"));
        cmd.SET_INTEGER("maxNumSpeakers", me.iI("diarize_maxNumSpeakers"));
        cmd.SET_BOOLEAN("allowSpeakersOverlap", me.iB("diarize_allowOverlap"));
        cmd.SET_REAL("clusterThreshold", me.iR("diarize_clusterThreshold"));
        cmd.SET_REAL("segmentationStep", me.iR("diarize_segmentationStep"));
    let mut prefModel: i64 = NUMfindFirst(&modelNames, &me.iS("transcribe_model"));
    if prefModel == 0 { prefModel = NUMfindFirst(&modelNames, TranscriptionDefaults::modelName); }
        cmd.SET_INTEGER("modelIndex", prefModel);
        cmd.SET_LIST("modelIndex", modelNames, prefModel);
    let mut prefLanguage: i64 = NUMfindFirst(&theSpeechRecognizerLanguageNames(), &me.iS("transcribe_language"));
    if prefLanguage == 0 {
        prefLanguage = NUMfindFirst(&theSpeechRecognizerLanguageNames(), TranscriptionDefaults::languageName);
    }
        cmd.SET_OPTION("language", prefLanguage as i32);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut language = v.opcion("language");
    let mut includeWords = v.logico("includeWords");
    let mut useVad = v.logico("useVad");
    let mut speechProbabilityThreshold = v.real("speechProbabilityThreshold");
    let mut minNonSpeechDuration = v.real("minNonSpeechDuration");
    let mut minSpeechDuration = v.real("minSpeechDuration");
    let mut speechPad = v.real("speechPad");
    let mut includeDiarization = v.logico("includeDiarization");
    let mut maxNumSpeakers = v.entero("maxNumSpeakers");
    let mut allowSpeakersOverlap = v.logico("allowSpeakersOverlap");
    let mut clusterThreshold = v.real("clusterThreshold");
    let mut segmentationStep = v.real("segmentationStep");
    me.setInstancePref("transcribe_model", v.texto("modelIndex"));
    me.setInstancePref("transcribe_language", theSpeechRecognizerLanguageNames()[language as usize - 1].clone());
    me.setInstancePref("transcribe_includeWords", includeWords);
    me.setInstancePref("transcribe_diarize", includeDiarization);
    me.setInstancePref("transcribe_useVad", useVad);
    me.setInstancePref("vad_speechThreshold", speechProbabilityThreshold);
    me.setInstancePref("vad_minNonSpeech", minNonSpeechDuration);
    me.setInstancePref("vad_minSpeech", minSpeechDuration);
    me.setInstancePref("vad_speechPadding", speechPad);
    me.setInstancePref("diarize_maxNumSpeakers", maxNumSpeakers);
    me.setInstancePref("diarize_allowOverlap", allowSpeakersOverlap);
    me.setInstancePref("diarize_clusterThreshold", clusterThreshold);
    me.setInstancePref("diarize_segmentationStep", segmentationStep);
    Ok(())
}
fn menu_cb_DiarizeInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    checkTierSelection(me, "diarize interval")?;
    let tier = tier_en(me, me.selectedTier);
    if !tier.es::<IntervalTier>() {
        return throw(cat!("Diarization works only for interval tiers, whereas tier ", me.selectedTier, " is a point tier.\nSelect an interval tier instead."));
    }
    let intervalNumber: i64 = getSelectedInterval(me);
    if intervalNumber == 0 { return throw("Select an interval first"); }
    {
        FunctionArea_save(me, "Diarize interval");
        let mut textGrid = me.textGrid();
        TextGrid_Sound_diarizeInterval(&mut textGrid, &me.borrowedSoundArea.sound(), me.selectedTier, intervalNumber, me.iI("diarize_maxNumSpeakers"), me.iB("diarize_allowOverlap"), &me.iS("diarize_nonSpeechLabel"), &me.iS("diarize_speechLabel"), me.iR("diarize_clusterThreshold"), me.iR("diarize_segmentationStep"))?;
    }
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_DiarizationSettings(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Diarization settings", Some("speaker diarization with adapted pyannote.audio"))? {
        cmd.NATURAL("maxNumSpeakers", "Max. number of speakers (≥ 2)", DiarizationDefaults::maxNumSpeakers)?;
        cmd.BOOLEAN("allowSpeakersOverlap", "Allow speakers to overlap", DiarizationDefaults::allowOverlap)?;
        cmd.WORD("nonSpeechLabel", "Non-speech interval label", DiarizationDefaults::nonSpeechLabel)?;
        cmd.WORD("speechLabel", "Speech interval label", DiarizationDefaults::speechLabel)?;
        cmd.POSITIVE("clusterThreshold", "Clustering threshold (0-2)", DiarizationDefaults::clusterThreshold)?;
        cmd.POSITIVE("segmentationStep", "Segmentation step (0-1)", DiarizationDefaults::segmentationStep)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_INTEGER("maxNumSpeakers", me.iI("diarize_maxNumSpeakers"));
        cmd.SET_BOOLEAN("allowSpeakersOverlap", me.iB("diarize_allowOverlap"));
        cmd.SET_STRING("nonSpeechLabel", &me.iS("diarize_nonSpeechLabel"));
        cmd.SET_STRING("speechLabel", &me.iS("diarize_speechLabel"));
        cmd.SET_REAL("clusterThreshold", me.iR("diarize_clusterThreshold"));
        cmd.SET_REAL("segmentationStep", me.iR("diarize_segmentationStep"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut maxNumSpeakers = v.entero("maxNumSpeakers");
    let mut allowSpeakersOverlap = v.logico("allowSpeakersOverlap");
    let mut nonSpeechLabel = v.texto("nonSpeechLabel");
    let mut speechLabel = v.texto("speechLabel");
    let mut clusterThreshold = v.real("clusterThreshold");
    let mut segmentationStep = v.real("segmentationStep");
    me.setInstancePref("diarize_maxNumSpeakers", maxNumSpeakers);
    me.setInstancePref("diarize_allowOverlap", allowSpeakersOverlap);
    me.setInstancePref("diarize_nonSpeechLabel", nonSpeechLabel);
    me.setInstancePref("diarize_speechLabel", speechLabel);
    me.setInstancePref("diarize_clusterThreshold", clusterThreshold);
    me.setInstancePref("diarize_segmentationStep", segmentationStep);
    Ok(())
}
fn do_insertIntervalOnTier(mut me: TextGridArea, itier: i64) -> R<()> {
    (|| -> R<()> {
        insertBoundaryOrPoint(me, itier, if me.functionEditor().duringPlay { me.functionEditor().playCursor } else { me.startSelection() }, if me.functionEditor().duringPlay { me.functionEditor().playCursor } else { me.endSelection() }, true)?;
        me.selectedTier = itier;
        FunctionArea_broadcastDataChanged(me);
        Ok(())
    })().context(|| "Interval not inserted.".into())
}
fn menu_cb_InsertIntervalOnTier1(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertIntervalOnTier(me, 1)?;
    Ok(())
}
fn menu_cb_InsertIntervalOnTier2(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertIntervalOnTier(me, 2)?;
    Ok(())
}
fn menu_cb_InsertIntervalOnTier3(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertIntervalOnTier(me, 3)?;
    Ok(())
}
fn menu_cb_InsertIntervalOnTier4(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertIntervalOnTier(me, 4)?;
    Ok(())
}
fn menu_cb_InsertIntervalOnTier5(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertIntervalOnTier(me, 5)?;
    Ok(())
}
fn menu_cb_InsertIntervalOnTier6(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertIntervalOnTier(me, 6)?;
    Ok(())
}
fn menu_cb_InsertIntervalOnTier7(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertIntervalOnTier(me, 7)?;
    Ok(())
}
fn menu_cb_InsertIntervalOnTier8(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertIntervalOnTier(me, 8)?;
    Ok(())
}
fn menu_cb_RemovePointOrBoundary(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    checkTierSelection(me, "remove a point or boundary")?;
    let anyTier = tier_en(me, me.selectedTier);
    if anyTier.es::<IntervalTier>() {
        let mut tier = anyTier.como::<IntervalTier>();
        let selectedLeftBoundary: i64 = getSelectedLeftBoundary(me);
        if selectedLeftBoundary == 0 { return throw("To remove a boundary, first click on it."); }
        FunctionArea_save(me, "Remove boundary");
        IntervalTier_removeLeftBoundary(&mut *tier, selectedLeftBoundary)?;
    } else {
        let mut tier = anyTier.como::<TextTier>();
        let selectedPoint: i64 = getSelectedPoint(me);
        if selectedPoint == 0 { return throw("To remove a point, first click on it."); }
        FunctionArea_save(me, "Remove point");
        tier.points.at.remove(selectedPoint as usize - 1);
    }
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn do_movePointOrBoundary(mut me: TextGridArea, cual: i32) -> R<()> {
    if cual == 0 && !(me.borrowedSoundArea.si() && me.borrowedSoundArea.sound().si()) { return Ok(()); }
    checkTierSelection(me, "move a point or boundary")?;
    let anyTier = tier_en(me, me.selectedTier);
    if anyTier.es::<IntervalTier>() {
        let tier = anyTier.como::<IntervalTier>();
        let boundarySaveText = ["Move boundary to zero crossing", "Move boundary to B", "Move boundary to E"];
        let selectedLeftBoundary: i64 = getSelectedLeftBoundary(me);
        if selectedLeftBoundary == 0 { return throw("To move a boundary, first click on it."); }
        let mut left = tier.intervals.en(selectedLeftBoundary - 1);
        let mut right = tier.intervals.en(selectedLeftBoundary);
        let position: f64 = if cual == 1 { me.startSelection() } else if cual == 2 { me.endSelection() } else { Sound_getNearestZeroCrossing(&me.borrowedSoundArea.sound(), left.xmax, 1)? };
        if isundef(position) { return throw("There is no zero crossing to move to."); }
        if position <= left.xmin || position >= right.xmax { return throw("Cannot move a boundary past its neighbour."); }
        FunctionArea_save(me, boundarySaveText[cual as usize]);
        right.xmin = position;
        left.xmax = right.xmin;
        me.setSelection(position, position);
    } else {
        let mut tier = anyTier.como::<TextTier>();
        let pointSaveText = ["Move point to zero crossing", "Move point to B", "Move point to E"];
        let selectedPoint: i64 = getSelectedPoint(me);
        if selectedPoint == 0 { return throw("To move a point, first click on it."); }
        let mut point = tier.points.en(selectedPoint);
        let position: f64 = if cual == 1 { me.startSelection() } else if cual == 2 { me.endSelection() } else { Sound_getNearestZeroCrossing(&me.borrowedSoundArea.sound(), point.number, 1)? };
        if isundef(position) { return throw("There is no zero crossing to move to."); }
        FunctionArea_save(me, pointSaveText[cual as usize]);
        point.number = position;
        me.setSelection(position, position);
    }
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_MoveToB(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_movePointOrBoundary(me, 1)?;
    Ok(())
}
fn menu_cb_MoveToE(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_movePointOrBoundary(me, 2)?;
    Ok(())
}
fn menu_cb_MoveToZero(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_movePointOrBoundary(me, 0)?;
    Ok(())
}
fn do_insertOnTier(mut me: TextGridArea, mut itier: i64) -> R<()> {
    (|| -> R<()> {
        insertBoundaryOrPoint(me, itier, if me.functionEditor().duringPlay { me.functionEditor().playCursor } else { me.startSelection() }, if me.functionEditor().duringPlay { me.functionEditor().playCursor } else { me.endSelection() }, false)?;
        me.selectedTier = itier;
        FunctionArea_broadcastDataChanged(me);
        Ok(())
    })().context(|| "Boundary or point not inserted.".into())
}
fn menu_cb_InsertOnSelectedTier(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertOnTier(me, me.selectedTier)?;
    Ok(())
}
fn menu_cb_InsertOnTier1(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertOnTier(me, 1)?;
    Ok(())
}
fn menu_cb_InsertOnTier2(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertOnTier(me, 2)?;
    Ok(())
}
fn menu_cb_InsertOnTier3(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertOnTier(me, 3)?;
    Ok(())
}
fn menu_cb_InsertOnTier4(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertOnTier(me, 4)?;
    Ok(())
}
fn menu_cb_InsertOnTier5(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertOnTier(me, 5)?;
    Ok(())
}
fn menu_cb_InsertOnTier6(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertOnTier(me, 6)?;
    Ok(())
}
fn menu_cb_InsertOnTier7(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertOnTier(me, 7)?;
    Ok(())
}
fn menu_cb_InsertOnTier8(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_insertOnTier(me, 8)?;
    Ok(())
}
fn menu_cb_InsertOnAllTiers(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let saveTier: i64 = me.selectedTier;
    for itier in 1..=me.numberOfTiers() {
        do_insertOnTier(me, itier)?;
    }
    me.selectedTier = saveTier;
    Ok(())
}
fn menu_cb_RenameTier(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Rename tier", None)? {
        cmd.SENTENCE("newName", "New name", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    checkTierSelection(me, "rename a tier")?;
    let tier = tier_en(me, me.selectedTier);
        cmd.SET_STRING("newName", &tier.name());
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut newName = v.texto("newName");
    checkTierSelection(me, "rename a tier")?;
    let tier = tier_en(me, me.selectedTier);
    FunctionArea_save(me, "Rename tier");
    { let mut tier = tier; tier.thing_mut().name = Some(newName); }
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn CONVERT_DATA_TO_ONE__PublishTier(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    checkTierSelection(me, "publish a tier")?;
    let tier = tier_en(me, me.selectedTier);
    let mut result = TextGrid_createWithoutTiers(1e308, -1e308)?;
    TextGrid_addTier_copy(&mut result, &*tier)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, &tier.name())?;
    Ok(())
}
fn menu_cb_RemoveAllTextFromTier(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    checkTierSelection(me, "remove all text from a tier")?;
    let (mut intervalTier, mut textTier) = AnyTextGridTier_identifyClass(tier_en(me, me.selectedTier));
    FunctionArea_save(me, "Remove text from tier");
    if intervalTier.si() {
        IntervalTier_removeText(&mut *intervalTier);
    } else {
        TextTier_removeText(&mut *textTier);
    }
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_RemoveTier(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.numberOfTiers() <= 1 { return throw("Sorry, I refuse to remove the last tier."); }
    checkTierSelection(me, "remove a tier")?;
    FunctionArea_save(me, "Remove tier");
    me.textGrid().tiers.as_mut().unwrap().items.remove(me.selectedTier as usize - 1);
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_AddIntervalTier(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add interval tier", None)? {
        cmd.NATURAL("position", "Position", "1 (= at top)")?;
        cmd.SENTENCE("name", "Name", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_INTEGER_AS_STRING("position", cat!(me.numberOfTiers() + 1, " (= at bottom)"));
        cmd.SET_STRING("name", "");
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut position = v.entero("position");
    let mut name = v.texto("name");
    {
        let mut tier = IntervalTier_create(me.textGrid().xmin, me.textGrid().xmax)?;
        Melder_clipRight!(position, me.numberOfTiers() + 1);
        tier.name = Some(name);
        FunctionArea_save(me, "Add interval tier");
        me.textGrid().tiers.as_mut().unwrap().items.insert(position as usize - 1, Box::new(tier));
    }
    me.selectedTier = position;
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_AddPointTier(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add point tier", None)? {
        cmd.NATURAL("position", "Position", "1 (= at top)")?;
        cmd.SENTENCE("name", "Name", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_INTEGER_AS_STRING("position", cat!(me.numberOfTiers() + 1, " (= at bottom)"));
        cmd.SET_STRING("name", "");
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut position = v.entero("position");
    let mut name = v.texto("name");
    {
        let mut tier = TextTier_create(me.textGrid().xmin, me.textGrid().xmax)?;
        Melder_clipRight!(position, me.numberOfTiers() + 1);
        tier.name = Some(name);
        FunctionArea_save(me, "Add point tier");
        me.textGrid().tiers.as_mut().unwrap().items.insert(position as usize - 1, Box::new(tier));
    }
    me.selectedTier = position;
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_DuplicateTier(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Duplicate tier", None)? {
        cmd.NATURAL("position", "Position", "1 (= at top)")?;
        cmd.SENTENCE("name", "Name", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    if me.selectedTier != 0 {
            cmd.SET_INTEGER("position", me.selectedTier + 1);
            cmd.SET_STRING("name", &tier_en(me, me.selectedTier).name());
    }
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut position = v.entero("position");
    let mut name = v.texto("name");
    checkTierSelection(me, "duplicate a tier")?;
    let tier = tier_en(me, me.selectedTier);
    {
        let mut newTier = tier.data_copy();
        Melder_clipRight!(position, me.numberOfTiers() + 1);
        newTier.thing_mut().name = Some(name);
        FunctionArea_save(me, "Duplicate tier");
        me.textGrid().tiers.as_mut().unwrap().items.insert(position as usize - 1, newTier);
    }
    me.selectedTier = position;
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn checkSpellingInTier(mut me: TextGridArea) -> R<()> {
    checkTierSelection(me, "check spelling")?;
    let anyTier = tier_en(me, me.selectedTier);
    if anyTier.es::<IntervalTier>() {
        let tier = anyTier.como::<IntervalTier>();
        let mut iinterval: i64 = IntervalTier_timeToIndex(&tier, me.startSelection()) + 1;
        while iinterval <= tier.intervals.size() {
            let mut interval = tier.intervals.en(iinterval);
            if let Some(text) = &interval.text {
                let mut position: i64 = 0;
                if let Some(notAllowed) = SpellingChecker_nextNotAllowedWord(&me.spellingChecker, text, &mut position) {
                    me.setSelection(interval.xmin, interval.xmax);
                    Melder_assert(isdefined(me.startSelection()));
                    FunctionEditor_scrollToNewSelection(me.functionEditor(), me.startSelection());
                    GuiText_setSelection(me.functionEditor().textArea, position, position + Melder_length(&notAllowed));
                    return Ok(());
                }
            }
            iinterval += 1;
        }
        if iinterval > tier.intervals.size() { Melder_beep(); }
    } else {
        let tier = anyTier.como::<TextTier>();
        let mut ipoint: i64 = AnyTier_timeToLowIndex(&*tier, me.startSelection()) + 1;
        while ipoint <= tier.points.size() {
            let mut point = tier.points.en(ipoint);
            if let Some(text) = &point.mark {
                let mut position: i64 = 0;
                if let Some(notAllowed) = SpellingChecker_nextNotAllowedWord(&me.spellingChecker, text, &mut position) {
                    me.setSelection(point.number, point.number);
                    Melder_assert(isdefined(me.startSelection()));
                    FunctionEditor_scrollToNewSelection(me.functionEditor(), point.number);
                    GuiText_setSelection(me.functionEditor().textArea, position, position + Melder_length(&notAllowed));
                    return Ok(());
                }
            }
            ipoint += 1;
        }
        if ipoint > tier.points.size() { Melder_beep(); }
    }
    Ok(())
}
fn menu_cb_CheckSpelling(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.spellingChecker.si() {
        let (label, _, right) = GuiText_getStringAndSelectionPosition(me.functionEditor().textArea);
        let mut position: i64 = right;
        if let Some(notAllowed) = SpellingChecker_nextNotAllowedWord(&me.spellingChecker, &label, &mut position) {
            GuiText_setSelection(me.functionEditor().textArea, position, position + Melder_length(&notAllowed));
        } else {
            checkSpellingInTier(me)?;
        }
    }
    Ok(())
}
fn menu_cb_CheckSpellingInInterval(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.spellingChecker.si() {
        let (label, _, right) = GuiText_getStringAndSelectionPosition(me.functionEditor().textArea);
        let mut position: i64 = right;
        if let Some(notAllowed) = SpellingChecker_nextNotAllowedWord(&me.spellingChecker, &label, &mut position) {
            GuiText_setSelection(me.functionEditor().textArea, position, position + Melder_length(&notAllowed));
        }
    }
    Ok(())
}
fn menu_cb_AddToUserDictionary(mut me: TextGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.spellingChecker.si() {
        let word = GuiText_getSelection(me.functionEditor().textArea);
        SpellingChecker_addNewWord(&mut me.spellingChecker, word.as_deref().unwrap_or(""))?;
        FunctionArea_broadcastDataChanged(me);
    }
    Ok(())
}
/// La tabla de símbolos fonéticos.
const characters: [[&str; 10]; 12] = [
    ["ɑ", "ɐ", "ɒ", "æ", "ʙ", "ɓ", "β", "ç", "ɕ", "ð"],
    ["ɗ", "ɖ", "ɛ", "ɜ", "ə", "ɢ", "ɠ", "ʛ", "ɣ", "ɤ"],
    ["ˠ", "ʜ", "ɦ", "ħ", "ʰ", "ɧ", "ɪ", "ɨ", "ı", "ɟ"],
    ["ʝ", "ʄ", "ᴊ", "ʲ", "ʟ", "ɬ", "ɭ", "ɮ", "ɫ", "ˡ"],
    ["ɰ", "ɯ", "ɱ", "ɴ", "ŋ", "ɲ", "ɳ", "ⁿ", "ɔ", "ɵ"],
    ["ø", "œ", "ɶ", "ɸ", "ɹ", "ʀ", "ʁ", "ɾ", "ɽ", "ɺ"],
    ["ɻ", "ʃ", "ʂ", "θ", "ʈ", "ʉ", "ʊ", "ʌ", "ʋ", "ʍ"],
    ["ʷ", "χ", "ʎ", "ʏ", "ɥ", "ʒ", "ʐ", "ʑ", "ˑ", "ː"],
    ["ʔ", "ʡ", "ʕ", "ʢ", "ˤ", "ǃ", "ʘ", "ǀ", "ǁ", "ǂ"],
    ["ʤ", "ɘ", "ɚ", "ɝ", "ʱ", "ˢ", "ʧ", "ɞ", "ʦ", "ʣ"],
    ["ʨ", "ʥ", "z̊", "z̥", "z̤", "z̰", "z̪", "z̩", "z̝", "z̞"],
    ["ý", "ȳ", "ỳ", "ÿ", "ỹ", "o̟", "o̱", "o̹", "o̜", "t̚"],
];
pub fn TextGridArea_drawSelectionViewer(mut me: TextGridArea) {
    Graphics_setWindow(me.graphics(), 0.5, 10.5, 0.5, 12.5);
    Graphics_setColour(me.graphics(), Melder_WHITE);
    Graphics_fillRectangle(me.graphics(), 0.5, 10.5, 0.5, 12.5);
    Graphics_setColour(me.graphics(), Melder_BLACK);
    Graphics_setFont(me.graphics(), kGraphics_font_TIMES);
    let pointsPerMillimetre: f64 = 72.0 / 25.4;
    let cellWidth_points: f64 = Graphics_dxWCtoMM(me.graphics(), 1.0) * pointsPerMillimetre;
    let cellHeight_points: f64 = Graphics_dyWCtoMM(me.graphics(), 1.0) * pointsPerMillimetre;
    let fontSize: f64 = min(0.8 * cellHeight_points, 1.2 * cellWidth_points);
    Graphics_setFontSize(me.graphics(), fontSize);
    Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_HALF);
    for irow in 1..=12 {
        for icol in 1..=10 {
            Graphics_text(me.graphics(), 0.0 + 1.0 * icol as f64, 13.0 - 1.0 * irow as f64, characters[irow as usize - 1][icol as usize - 1]);
        }
    }
}
pub fn TextGridArea_clickSelectionViewer(mut me: TextGridArea, mut x_fraction: f64, mut y_fraction: f64) -> R<()> {
    let rowNumber: i64 = Melder_iceiling((1.0 - y_fraction) * 12.0)?;
    let columnNumber: i64 = Melder_iceiling(x_fraction * 10.0)?;
    if rowNumber < 1 || rowNumber > 12 { return Ok(()); }
    if columnNumber < 1 || columnNumber > 10 { return Ok(()); }
    // Del texto de la casilla, solo la última letra: para los diacríticos, sin la «z», la «o» o la «t» que los sostiene.
    let character = characters[rowNumber as usize - 1][columnNumber as usize - 1].chars().last().unwrap();
    if me.functionEditor().textArea.si() {
        let (oldText, first, last) = GuiText_getStringAndSelectionPosition(me.functionEditor().textArea);
        let newText: String = oldText.chars().take(first as usize).chain([character]).chain(oldText.chars().skip(last as usize)).collect();
        if me.selectedTier != 0 {
            let (mut intervalTier, mut textTier) = AnyTextGridTier_identifyClass(tier_en(me, me.selectedTier));
            if intervalTier.si() {
                let selectedInterval: i64 = getSelectedInterval(me);
                if selectedInterval != 0 {
                    let mut interval = intervalTier.intervals.en(selectedInterval);
                    TextInterval_setText(&mut interval, &newText)?;
                    me.suppressRedraw = true;
                    GuiText_setString(me.functionEditor().textArea, &newText);
                    GuiText_setSelection(me.functionEditor().textArea, first + 1, first + 1);
                    me.suppressRedraw = false;
                    me.suppressTextCursorJump = true;
                    FunctionArea_broadcastDataChanged(me);
                    me.suppressTextCursorJump = false;
                }
            } else {
                let selectedPoint: i64 = getSelectedPoint(me);
                if selectedPoint != 0 {
                    let mut point = textTier.points.en(selectedPoint);
                    point.mark = Melder_findInk(&newText).map(|_| newText.clone());
                    me.suppressRedraw = true;
                    GuiText_setString(me.functionEditor().textArea, &newText);
                    GuiText_setSelection(me.functionEditor().textArea, first + 1, first + 1);
                    me.suppressRedraw = false;
                    me.suppressTextCursorJump = true;
                    FunctionArea_broadcastDataChanged(me);
                    me.suppressTextCursorJump = false;
                }
            }
        }
    }
    Ok(())
}
pub struct claseTextGridArea; pub const cTextGridArea: claseTextGridArea = claseTextGridArea;
impl Clase for claseTextGridArea {
    fn nombre(&self) -> &'static str { "TextGridArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v1_info(&self, dg: DataGui) { let mut me: TextGridArea = dg.como();
        MelderInfo_writeLine(&cat!("Selected tier: ", me.selectedTier));
        MelderInfo_writeLine(&cat!("TextGrid uses text styles: ", me.iB("useTextStyles")));
        MelderInfo_writeLine(&cat!("TextGrid font size: ", me.iR("fontSize")));
        MelderInfo_writeLine(&cat!("TextGrid alignment: ", kGraphics_horizontalAlignment::E.texto(me.iE("alignment"))));
    }
    fn maximumInitialLengthOfWindow(&self, _: DataGui) -> f64 { 30.0 }
    fn v_specializedHighlightBackground(&self, dg: DataGui) { let mut me: TextGridArea = dg.como();
        Melder_assert(me.textGrid().si());
        let numberOfTiers: i64 = me.numberOfTiers();
        for itier in 1..=numberOfTiers {
            let anyTier = tier_en(me, itier);
            if !anyTier.es::<IntervalTier>() { continue; }
            let mut tier = anyTier.como::<IntervalTier>();
            let selectedInterval: i64 = if itier == me.selectedTier { getSelectedInterval(me) } else { 0 };
            let numberOfIntervals: i64 = tier.intervals.size();
            for iinterval in 1..=numberOfIntervals {
                let mut interval = tier.intervals.en(iinterval);
                let mut startInterval: f64 = interval.xmin;
                let mut endInterval: f64 = interval.xmax;
                if endInterval > me.startWindow() && startInterval < me.endWindow() {
                    let intervalIsSelected: bool = (iinterval == selectedInterval);
                    let labelDoesMatch: bool = Melder_stringMatchesCriterion(s(&interval.text), ek::kMelder_string(me.iE("greenMethod")), &me.iS("greenString"), true).unwrap_or(false);
                    Melder_clipLeft!(me.startWindow(), startInterval);
                    Melder_clipRight!(endInterval, me.endWindow());
                    let bottom: f64 = 1.0 - (itier) as f64 / numberOfTiers as f64;
                    let top: f64 = 1.0 - (itier - 1) as f64 / numberOfTiers as f64;
                    if labelDoesMatch {
                        Graphics_setColour(me.graphics(), Melder_LIME);
                        Graphics_fillRectangle(me.graphics(), startInterval, endInterval, bottom, top);
                    }
                    if intervalIsSelected {
                        Graphics_setColour(me.graphics(), Melder_YELLOW);
                        Graphics_fillRectangle(me.graphics(), if labelDoesMatch { 0.85 * startInterval + 0.15 * endInterval } else { startInterval }, if labelDoesMatch { 0.15 * startInterval + 0.85 * endInterval } else { endInterval }, if labelDoesMatch { 0.85 * bottom + 0.15 * top } else { bottom }, if labelDoesMatch { 0.15 * bottom + 0.85 * top } else { top });
                    }
                }
            }
        }
        Graphics_setColour(me.graphics(), Melder_BLACK);
    }
    fn v_drawInside(&self, dg: DataGui) { let mut me: TextGridArea = dg.como();
        let numberOfTiers: i64 = me.numberOfTiers();
        let oldFont = Graphics_inqFont(me.graphics());
        let oldFontSize: f64 = Graphics_inqFontSize(me.graphics());
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), 0.0, 1.0);
        let xleft: f64 = me.functionViewerLeft_WC();
        let xright: f64 = me.functionViewerRight_WC();
        for itier in 1..=numberOfTiers {
            let anyTier = tier_en(me, itier);
            let tierIsSelected: bool = (itier == me.selectedTier);
            let isIntervalTier: bool = (anyTier.es::<IntervalTier>());
            let vp2 = Graphics_insetViewport(me.graphics(), 0.0, 1.0, 1.0 - (itier as f64) / (numberOfTiers as f64), 1.0 - (itier - 1) as f64 / (numberOfTiers as f64));
            Graphics_setColour(me.graphics(), Melder_BLACK);
            if itier != 1 { Graphics_line(me.graphics(), me.startWindow(), 1.0, me.endWindow(), 1.0); }
            if tierIsSelected {
                let mut oldColour = Graphics_inqColour(me.graphics());
                Graphics_setColour(me.graphics(), Melder_YELLOW);
                Graphics_fillRectangle(me.graphics(), xleft, me.startWindow(), 0.0, 1.0);
                Graphics_fillRectangle(me.graphics(), me.endWindow(), xright, 0.0, 1.0);
                Graphics_setColour(me.graphics(), oldColour);
            }
            Graphics_setColour(me.graphics(), DataGui_defaultForegroundColour(me, tierIsSelected));
            Graphics_setFont(me.graphics(), oldFont);
            Graphics_setFontSize(me.graphics(), 14.0);
            if !anyTier.name().is_empty() {
                Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
                Graphics_rectangleText_maximalFit(me.graphics(), [me.endWindow(), xright, 0.05, 0.5, 0.0, 1.0, 0.01, 0.1], &anyTier.name());
            }
            Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
            if me.iE("showNumberOf") == kTextGridArea_showNumberOf::NOTHING {
                Graphics_rectangleText_maximalFit(me.graphics(), [xleft, me.startWindow(), 0.05, 0.5, 0.0, 1.0, 0.01, 0.1], &cat!("##", itier));
            } else {
                let units = if isIntervalTier { " int" } else { " pts" };
                if me.iE("showNumberOf") == kTextGridArea_showNumberOf::INTERVALS_OR_POINTS {
                    let count: i64 = if isIntervalTier { anyTier.como::<IntervalTier>().intervals.size() } else { anyTier.como::<TextTier>().points.size() };
                    let position: i64 = if itier == me.selectedTier { if isIntervalTier { getSelectedInterval(me) } else { getSelectedPoint(me) } } else { 0 };
                    if position != 0 {
                        Graphics_rectangleText_maximalFit(me.graphics(), [xleft, me.startWindow(), 0.05, 0.5, 0.0, 1.0, 0.01, 0.1], &cat!(if tierIsSelected { "\\s{(" } else { "     \\s{(" }, position, "/", count, units, ")}  ##", itier));
                    } else {
                        Graphics_rectangleText_maximalFit(me.graphics(), [xleft, me.startWindow(), 0.05, 0.5, 0.0, 1.0, 0.01, 0.1], &cat!(if tierIsSelected { "\\s{(" } else { "     \\s{(" }, count, units, ")}  ##", itier));
                    }
                } else {
                    Melder_assert(me.iE("showNumberOf") == kTextGridArea_showNumberOf::NONEMPTY_INTERVALS_OR_POINTS);
                    let mut count: i64 = 0;
                    if isIntervalTier {
                        let tier = anyTier.como::<IntervalTier>();
                        let numberOfIntervals: i64 = tier.intervals.size();
                        for iinterval in 1..=numberOfIntervals {
                            let mut interval = tier.intervals.en(iinterval);
                            if !s(&interval.text).is_empty() { count += 1; }
                        }
                    } else {
                        let tier = anyTier.como::<TextTier>();
                        let numberOfPoints: i64 = tier.points.size();
                        for ipoint in 1..=numberOfPoints {
                            let mut point = tier.points.en(ipoint);
                            if !s(&point.mark).is_empty() { count += 1; }
                        }
                    }
                    Graphics_rectangleText_maximalFit(me.graphics(), [xleft, me.startWindow(), 0.05, 0.5, 0.0, 1.0, 0.01, 0.1], &cat!(if tierIsSelected { "\\s{(##" } else { "     \\s{(##" }, count, units, "#)}  ##", itier));
                }
            }
            Graphics_setColour(me.graphics(), Melder_BLACK);
            Graphics_setFont(me.graphics(), kGraphics_font_TIMES);
            Graphics_setFontSize(me.graphics(), me.iR("fontSize"));
            if isIntervalTier {
                do_drawIntervalTier(me, anyTier.como(), itier);
            } else {
                do_drawTextTier(me, anyTier.como(), itier);
            }
            Graphics_resetViewport(me.graphics(), vp2);
        }
        Graphics_setColour(me.graphics(), Melder_BLACK);
        Graphics_setFont(me.graphics(), oldFont);
        Graphics_setFontSize(me.graphics(), oldFontSize);
        if isdefined(me.draggingTime) && me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce {
            Graphics_xorOn(me.graphics(), Melder_MAROON);
            for itier in 1..=numberOfTiers {
                if me.draggingTiers[itier as usize - 1] {
                    let ymin: f64 = 1.0 - (itier as f64) / numberOfTiers as f64;
                    let ymax: f64 = 1.0 - (itier - 1) as f64 / numberOfTiers as f64;
                    Graphics_setLineWidth(me.graphics(), 7.0);
                    Graphics_line(me.graphics(), me.draggingTime, ymin, me.draggingTime, ymax);
                }
            }
            me.functionEditor().viewDataAsWorldByFraction();
            Graphics_setLineWidth(me.graphics(), 1.0);
            Graphics_line(me.graphics(), me.draggingTime, 0.0, me.draggingTime, 1.0);
            Graphics_text(me.graphics(), me.draggingTime, 1.0, &cat!(Melder_fixed(me.draggingTime, 6)));
            Graphics_xorOff(me.graphics());
        }
    }
    fn v_mouse(&self, dg: DataGui, event: &GuiDrawingArea_MouseEvent, mut x_world: f64, localY_fraction: f64) -> R<bool> { let mut me: TextGridArea = dg.como();
        let numberOfTiers: i64 = me.numberOfTiers();
        let oldSelectedTier: i64 = me.selectedTier;
        let clickingVicinityRadius_mm: f64 = 1.0;
        let draggingVicinityRadius_mm: f64 = clickingVicinityRadius_mm + 0.2;
        let droppingVicinityRadius_mm: f64 = 1.5;
        let mouseTier: i64 = localY_fraction_toTier(me, localY_fraction)?;
        me.draggingTime = undefined;
        if event.isClick() {
            if isdefined(me.anchorTime) { return Ok(false); }
            Melder_assert(me.clickedLeftBoundary == 0);
            Melder_assert(!me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce);
            me.draggingTiers.clear();
            me.selectedTier = mouseTier;
            let mut startInterval: f64 = 0.0;
            let mut endInterval: f64 = 0.0;
            timeToInterval(me, x_world, me.selectedTier, &mut startInterval, &mut endInterval);
            if event.optionKeyPressed != event.commandKeyPressed {
                if event.isLeftBottomFunctionKeyPressed() {
                    me.setSelection(if x_world - startInterval < endInterval - x_world { startInterval } else { endInterval }, me.endSelection());
                    return Ok(FunctionEditor_UPDATE_NEEDED);
                }
                if event.isRightBottomFunctionKeyPressed() {
                    me.setSelection(me.startSelection(), if x_world - startInterval < endInterval - x_world { startInterval } else { endInterval });
                    return Ok(FunctionEditor_UPDATE_NEEDED);
                }
            }
            Melder_assert(!me.functionEditor().clickWasModifiedByOptionKey && !me.functionEditor().clickWasModifiedByCommandKey || me.functionEditor().clickWasModifiedByOptionKey && me.functionEditor().clickWasModifiedByCommandKey);
            let (mut selectedIntervalTier, mut selectedTextTier) = AnyTextGridTier_identifyClass(tier_en(me, me.selectedTier));
            if x_world <= me.startWindow() || x_world >= me.endWindow() { return Ok(FunctionEditor_UPDATE_NEEDED); }
            if selectedIntervalTier.si() {
                let clickedIntervalNumber: i64 = IntervalTier_timeToIndex(&selectedIntervalTier, x_world);
                let theyClickedOutsidetheTimeDomainOfTheIntervals: bool = (clickedIntervalNumber == 0);
                if theyClickedOutsidetheTimeDomainOfTheIntervals { return Ok(FunctionEditor_UPDATE_NEEDED); }
                let mut interval = selectedIntervalTier.intervals.en(clickedIntervalNumber);
                if x_world > 0.5 * (interval.xmin + interval.xmax) {
                    me.anchorTime = interval.xmax;
                    me.clickedLeftBoundary = clickedIntervalNumber + 1;
                } else {
                    me.anchorTime = interval.xmin;
                    me.clickedLeftBoundary = clickedIntervalNumber;
                }
            } else {
                let clickedPointNumber: i64 = AnyTier_timeToNearestIndex(&*selectedTextTier, x_world);
                if clickedPointNumber != 0 {
                    let mut point = selectedTextTier.points.en(clickedPointNumber);
                    me.anchorTime = point.number;
                }
            }
            Melder_assert(!(selectedIntervalTier.si() && me.clickedLeftBoundary == 0));
            let nearBoundaryOrPoint: bool = (isdefined(me.anchorTime) && fabs(Graphics_dxWCtoMM(me.graphics(), x_world - me.anchorTime)) < 1.5);
            Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), 0.0, 1.0);
            let distanceToCursorCircle: f64 = if me.startSelection() != me.endSelection() { undefined } else { Graphics_distanceWCtoMM(me.graphics(), x_world, localY_fraction, me.startSelection(), (numberOfTiers + 1 - me.selectedTier) as f64 / numberOfTiers as f64 - Graphics_dyMMtoWC(me.graphics(), 1.5)) };
            let nearCursorCircle: bool = (distanceToCursorCircle < 1.5);
            if nearBoundaryOrPoint {
                let mut boundaryOrPointIsMovable: bool = true;
                if selectedIntervalTier.si() {
                    let isLeftEdgeOfFirstInterval: bool = (me.clickedLeftBoundary <= 1);
                    let isRightEdgeOfLastInterval: bool = (me.clickedLeftBoundary > selectedIntervalTier.intervals.size());
                    boundaryOrPointIsMovable = !isLeftEdgeOfFirstInterval && !isRightEdgeOfLastInterval;
                }
                let rubberBanding: bool = me.functionEditor().clickWasModifiedByOptionKey && me.functionEditor().clickWasModifiedByCommandKey;
                if event.shiftKeyPressed && !rubberBanding {
                    if me.anchorTime > 0.5 * (me.startSelection() + me.endSelection()) {
                        me.setSelection(me.startSelection(), me.anchorTime);
                    } else {
                        me.setSelection(me.anchorTime, me.endSelection());
                    }
                }
                if !boundaryOrPointIsMovable {
                    me.draggingTime = undefined;
                    me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce = false;
                    me.anchorTime = undefined;
                    me.clickedLeftBoundary = 0;
                    return Ok(FunctionEditor_UPDATE_NEEDED);
                }
                me.draggingTiers = vec![false; numberOfTiers as usize];
                if rubberBanding {
                    me.leftDraggingBoundary = me.startSelection();
                    me.rightDraggingBoundary = me.endSelection();
                } else {
                    me.leftDraggingBoundary = me.tmin();
                    me.rightDraggingBoundary = me.tmax();
                }
                for itier in 1..=numberOfTiers {
                    if itier == mouseTier || me.functionEditor().clickWasModifiedByShiftKey == me.iB("shiftDragMultiple") {
                        let (mut intervalTier, mut textTier) = AnyTextGridTier_identifyClass(tier_en(me, itier));
                        if intervalTier.si() {
                            let ibound: i64 = IntervalTier_hasBoundary(&intervalTier, me.anchorTime);
                            if ibound != 0 {
                                let mut leftInterval = intervalTier.intervals.en(ibound - 1);
                                let mut rightInterval = intervalTier.intervals.en(ibound);
                                me.draggingTiers[itier as usize - 1] = true;
                                if !rubberBanding {
                                    Melder_clipLeft!(leftInterval.xmin, me.leftDraggingBoundary);
                                    Melder_clipRight!(me.rightDraggingBoundary, rightInterval.xmax);
                                }
                            }
                        } else {
                            Melder_assert(isdefined(me.anchorTime));
                            if AnyTier_hasPoint(&*textTier, me.anchorTime) != 0 { me.draggingTiers[itier as usize - 1] = true; }
                        }
                    }
                }
            } else if nearCursorCircle && me.editable() {
                Melder_assert(isdefined(me.startSelection()));
                if me.selectedTier != oldSelectedTier { me.v_updateText(); }
                insertBoundaryOrPoint(me, mouseTier, me.startSelection(), me.startSelection(), false)?;
                FunctionArea_broadcastDataChanged(me);
            } else {
                if selectedIntervalTier.si() { me.setSelection(startInterval, endInterval); }
            }
        } else if event.isDrag() {
            if me.editable() && isdefined(me.anchorTime) && !me.draggingTiers.is_empty() {
                me.draggingTime = x_world;
                if !me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce {
                    let distanceToAnchor_mm: f64 = fabs(Graphics_dxWCtoMM(me.graphics(), x_world - me.anchorTime));
                    if distanceToAnchor_mm > draggingVicinityRadius_mm { me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce = true; }
                }
            }
        } else if event.isDrop() {
            if isundef(me.anchorTime) || me.draggingTiers.is_empty() {
                me.draggingTime = undefined;
                me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce = false;
                me.anchorTime = undefined;
                me.clickedLeftBoundary = 0;
                return Ok(FunctionEditor_UPDATE_NEEDED);
            }
            if event.shiftKeyPressed && !me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce {
                me.draggingTime = undefined;
                me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce = false;
                me.anchorTime = undefined;
                me.clickedLeftBoundary = 0;
                return Ok(FunctionEditor_UPDATE_NEEDED);
            }
            let itierDrop: i64 = localY_fraction_toTier(me, localY_fraction)?;
            let mut droppedOnABoundaryOrPointInsideAnUnselectedTier: bool = false;
            if x_world > 0.0 && !me.draggingTiers[itierDrop as usize - 1] {
                let anyTierDrop = tier_en(me, itierDrop);
                if anyTierDrop.es::<IntervalTier>() {
                    let tierDrop = anyTierDrop.como::<IntervalTier>();
                    for ibound in 1..tierDrop.intervals.size() {
                        let mut left = tierDrop.intervals.en(ibound);
                        let mouseDistanceToBoundary: f64 = fabs(Graphics_dxWCtoMM(me.graphics(), x_world - left.xmax));
                        if mouseDistanceToBoundary < droppingVicinityRadius_mm {
                            x_world = left.xmax;
                            droppedOnABoundaryOrPointInsideAnUnselectedTier = true;
                        }
                    }
                } else {
                    let tierDrop = anyTierDrop.como::<TextTier>();
                    for ipoint in 1..=tierDrop.points.size() {
                        let mut point = tierDrop.points.en(ipoint);
                        let mouseDistanceToPoint_mm: f64 = fabs(Graphics_dxWCtoMM(me.graphics(), x_world - point.number));
                        if mouseDistanceToPoint_mm < droppingVicinityRadius_mm {
                            x_world = point.number;
                            droppedOnABoundaryOrPointInsideAnUnselectedTier = true;
                        }
                    }
                }
            }
            if me.startSelection() == me.endSelection() && me.startSelection() != me.anchorTime {
                let mouseDistanceToCursor: f64 = fabs(Graphics_dxWCtoMM(me.graphics(), x_world - me.startSelection()));
                if mouseDistanceToCursor < droppingVicinityRadius_mm { x_world = me.startSelection(); }
            }
            if !me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce && !droppedOnABoundaryOrPointInsideAnUnselectedTier {
                me.setSelection(me.anchorTime, me.anchorTime);
                me.draggingTime = undefined;
                me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce = false;
                me.anchorTime = undefined;
                me.clickedLeftBoundary = 0;
                return Ok(FunctionEditor_UPDATE_NEEDED);
            }
            if !me.editable() {
                me.draggingTime = undefined;
                me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce = false;
                me.anchorTime = undefined;
                me.clickedLeftBoundary = 0;
                return Ok(FunctionEditor_UPDATE_NEEDED);
            }
            if x_world <= me.leftDraggingBoundary || x_world >= me.rightDraggingBoundary {
                Melder_beep();
                me.draggingTime = undefined;
                me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce = false;
                me.anchorTime = undefined;
                me.clickedLeftBoundary = 0;
                return Ok(FunctionEditor_UPDATE_NEEDED);
            }
            let rubberBanding: bool = me.functionEditor().clickWasModifiedByOptionKey && me.functionEditor().clickWasModifiedByCommandKey;
            FunctionArea_save(me, if rubberBanding { "Rubber banding" } else { "Drag" });
            for itier in 1..=numberOfTiers {
                if !me.draggingTiers[itier as usize - 1] { continue; }
                let (mut intervalTier, mut textTier) = AnyTextGridTier_identifyClass(tier_en(me, itier));
                if rubberBanding {
                    if intervalTier.si() {
                        for iinterval in 1..=intervalTier.intervals.size() {
                            let mut interval = intervalTier.intervals.en(iinterval);
                            if interval.xmin > me.leftDraggingBoundary && interval.xmin < me.rightDraggingBoundary {
                                if interval.xmin < me.anchorTime {
                                    NUMscale(&mut interval.xmin, me.leftDraggingBoundary, me.anchorTime, me.leftDraggingBoundary, x_world);
                                } else {
                                    NUMscale(&mut interval.xmin, me.anchorTime, me.rightDraggingBoundary, x_world, me.rightDraggingBoundary);
                                }
                            }
                            if interval.xmax > me.leftDraggingBoundary && interval.xmax < me.rightDraggingBoundary {
                                if interval.xmax < me.anchorTime {
                                    NUMscale(&mut interval.xmax, me.leftDraggingBoundary, me.anchorTime, me.leftDraggingBoundary, x_world);
                                } else {
                                    NUMscale(&mut interval.xmax, me.anchorTime, me.rightDraggingBoundary, x_world, me.rightDraggingBoundary);
                                }
                            }
                        }
                    } else {
                        for ipoint in 1..=textTier.points.size() {
                            let mut point = textTier.points.en(ipoint);
                            if point.number > me.leftDraggingBoundary && point.number < me.rightDraggingBoundary {
                                if point.number < me.anchorTime {
                                    NUMscale(&mut point.number, me.leftDraggingBoundary, me.anchorTime, me.leftDraggingBoundary, x_world);
                                } else {
                                    NUMscale(&mut point.number, me.anchorTime, me.rightDraggingBoundary, x_world, me.rightDraggingBoundary);
                                }
                            }
                        }
                    }
                } else {
                    if intervalTier.si() {
                        let numberOfIntervals: i64 = intervalTier.intervals.size();
                        for ibound in 2..=numberOfIntervals {
                            let mut left = intervalTier.intervals.en(ibound - 1);
                            let mut right = intervalTier.intervals.en(ibound);
                            if left.xmax == me.anchorTime {
                                right.xmin = x_world;
                                left.xmax = right.xmin;
                                break;
                            }
                        }
                    } else {
                        Melder_assert(isdefined(me.anchorTime));
                        let iDraggedPoint: i64 = AnyTier_hasPoint(&*textTier, me.anchorTime);
                        if iDraggedPoint != 0 {
                            Melder_assert(isdefined(x_world));
                            let dropSiteHasPoint: i64 = AnyTier_hasPoint(&*textTier, x_world);
                            if dropSiteHasPoint != 0 {
                                Melder_warning("Cannot drop point on an existing point.");
                            } else {
                                let mut point = textTier.points.en(iDraggedPoint);
                                let mut newPoint = TextPoint::clone(&point);
                                newPoint.number = x_world;
                                textTier.points.at.remove(iDraggedPoint as usize - 1);
                                agrega(&mut textTier.points, newPoint);
                            }
                        }
                    }
                }
            }
            me.setSelection(x_world, x_world);
            me.draggingTime = undefined;
            me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce = false;
            me.anchorTime = undefined;
            me.clickedLeftBoundary = 0;
            FunctionArea_broadcastDataChanged(me);
        }
        Ok(FunctionEditor_UPDATE_NEEDED)
    }
    fn v_createMenuItems_save(&self, dg: DataGui, menu: EditorMenu) { let mut me: TextGridArea = dg.como();
        FunctionAreaMenu_addCommand(menu, "- Save TextGrid to disk:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Save whole TextGrid as text file... || Save TextGrid as text file... || Write TextGrid to text file...", 'S' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_SaveWholeTextGridAsTextFile), me);
    }
    fn v_createMenuItems_edit(&self, dg: DataGui, menu: EditorMenu) { let mut me: TextGridArea = dg.como();
        if me.editable() {
            FunctionAreaMenu_addCommand(menu, "-- cut copy paste --", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Cut text", 'X' as u32, cb!(menu_cb_Cut), me);
            FunctionAreaMenu_addCommand(menu, "Cut", GuiMenu_HIDDEN, cb!(menu_cb_Cut), me);
            FunctionAreaMenu_addCommand(menu, "Copy text", 'C' as u32, cb!(menu_cb_Copy), me);
            FunctionAreaMenu_addCommand(menu, "Copy", GuiMenu_HIDDEN, cb!(menu_cb_Copy), me);
            FunctionAreaMenu_addCommand(menu, "Paste text", 'V' as u32, cb!(menu_cb_Paste), me);
            FunctionAreaMenu_addCommand(menu, "Paste", GuiMenu_HIDDEN, cb!(menu_cb_Paste), me);
            FunctionAreaMenu_addCommand(menu, "Erase text", 0, cb!(menu_cb_Erase), me);
            FunctionAreaMenu_addCommand(menu, "Erase", GuiMenu_HIDDEN, cb!(menu_cb_Erase), me);
        }
        FunctionAreaMenu_addCommand(menu, "-- search --", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Find...", 'F' as u32, cb!(menu_cb_Find), me);
        FunctionAreaMenu_addCommand(menu, "Find again", 'G' as u32, cb!(menu_cb_FindAgain), me);
    }
    fn v_createMenus(&self, dg: DataGui) { let mut me: TextGridArea = dg.como();
        let mut textGridMenu = Editor_addMenu(me.functionEditor(), "TextGrid", 0);
        FunctionAreaMenu_addCommand(textGridMenu, "TextGrid settings... || TextGrid preferences...", 0, cb!(menu_cb_TextGridSettings), me);
        if me.editable() {
            FunctionAreaMenu_addCommand(textGridMenu, "-- encoding --", 0, None, me);
            FunctionAreaMenu_addCommand(textGridMenu, "Convert entire TextGrid to backslash trigraphs", 0, cb!(menu_cb_ConvertToBackslashTrigraphs), me);
            FunctionAreaMenu_addCommand(textGridMenu, "Convert entire TextGrid to Unicode", 0, cb!(menu_cb_ConvertToUnicode), me);
        }
        FunctionAreaMenu_addCommand(textGridMenu, "- Select by TextGrid:", 0, None, me);
        FunctionAreaMenu_addCommand(textGridMenu, "Select previous tier", GuiMenu_OPTION | GuiMenu_UP_ARROW | GuiMenu_DEPTH_1, cb!(menu_cb_SelectPreviousTier), me);
        FunctionAreaMenu_addCommand(textGridMenu, "Select next tier", GuiMenu_OPTION | GuiMenu_DOWN_ARROW | GuiMenu_DEPTH_1, cb!(menu_cb_SelectNextTier), me);
        FunctionAreaMenu_addCommand(textGridMenu, "Select previous interval", GuiMenu_OPTION | GuiMenu_LEFT_ARROW | GuiMenu_DEPTH_1, cb!(menu_cb_SelectPreviousInterval), me);
        FunctionAreaMenu_addCommand(textGridMenu, "Select next interval", GuiMenu_OPTION | GuiMenu_RIGHT_ARROW | GuiMenu_DEPTH_1, cb!(menu_cb_SelectNextInterval), me);
        FunctionAreaMenu_addCommand(textGridMenu, "Extend-select left", GuiMenu_SHIFT | GuiMenu_OPTION | GuiMenu_LEFT_ARROW | GuiMenu_DEPTH_1, cb!(menu_cb_ExtendSelectPreviousInterval), me);
        FunctionAreaMenu_addCommand(textGridMenu, "Extend-select right", GuiMenu_SHIFT | GuiMenu_OPTION | GuiMenu_RIGHT_ARROW | GuiMenu_DEPTH_1, cb!(menu_cb_ExtendSelectNextInterval), me);
        FunctionAreaMenu_addCommand(textGridMenu, "- Draw TextGrid to picture window:", 0, None, me);
        FunctionAreaMenu_addCommand(textGridMenu, "Draw visible TextGrid...", 1, cb!(menu_cb_DrawVisibleTextGrid), me);
        if me.borrowedSoundArea.si() {
            FunctionAreaMenu_addCommand(textGridMenu, "Draw visible sound and TextGrid...", 1, cb!(menu_cb_DrawVisibleSoundAndTextGrid), me);
        }
        if me.borrowedSoundAnalysisArea.si() {
            FunctionAreaMenu_addCommand(textGridMenu, "Draw visible pitch contour and TextGrid...", 1, cb!(menu_cb_DrawTextGridAndPitch), me);
        }
        FunctionAreaMenu_addCommand(textGridMenu, "- Extract TextGrid to objects window:", 0, None, me);
        me.extractSelectedTextGridPreserveTimesButton = FunctionAreaMenu_addCommand(textGridMenu, "Extract selected TextGrid (preserve times)", 1, cb!(CONVERT_DATA_TO_ONE__ExtractSelectedTextGrid_preserveTimes), me);
        me.extractSelectedTextGridTimeFromZeroButton = FunctionAreaMenu_addCommand(textGridMenu, "Extract selected TextGrid (time from 0)", 1, cb!(CONVERT_DATA_TO_ONE__ExtractSelectedTextGrid_timeFromZero), me);
        let mut intervalMenu = Editor_addMenu(me.functionEditor(), "Interval", 0);
        if me.editable() {
            if me.borrowedSoundArea.si() {
                FunctionAreaMenu_addCommand(intervalMenu, "Align interval", 'E' as u32, cb!(menu_cb_AlignInterval), me);
                FunctionAreaMenu_addCommand(intervalMenu, "Alignment settings...", 0, cb!(menu_cb_AlignmentSettings), me);
                FunctionAreaMenu_addCommand(intervalMenu, "-- after align --", 0, None, me);
                FunctionAreaMenu_addCommand(intervalMenu, "Transcribe interval", 'T' as u32, cb!(menu_cb_TranscribeInterval), me);
                FunctionAreaMenu_addCommand(intervalMenu, "Transcription settings...", 0, cb!(menu_cb_TranscriptionSettings), me);
                FunctionAreaMenu_addCommand(intervalMenu, "-- after transcribe --", 0, None, me);
                FunctionAreaMenu_addCommand(intervalMenu, "Diarize interval", 'D' as u32, cb!(menu_cb_DiarizeInterval), me);
                FunctionAreaMenu_addCommand(intervalMenu, "Diarization settings...", 0, cb!(menu_cb_DiarizationSettings), me);
                FunctionAreaMenu_addCommand(intervalMenu, "-- after diarize --", 0, None, me);
            }
            FunctionAreaMenu_addCommand(intervalMenu, "New interval:", 0, None, me);
            FunctionAreaMenu_addCommand(intervalMenu, "Add interval on tier 1", GuiMenu_COMMAND | '1' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertIntervalOnTier1), me);
            FunctionAreaMenu_addCommand(intervalMenu, "Add interval on tier 2", GuiMenu_COMMAND | '2' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertIntervalOnTier2), me);
            FunctionAreaMenu_addCommand(intervalMenu, "Add interval on tier 3", GuiMenu_COMMAND | '3' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertIntervalOnTier3), me);
            FunctionAreaMenu_addCommand(intervalMenu, "Add interval on tier 4", GuiMenu_COMMAND | '4' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertIntervalOnTier4), me);
            FunctionAreaMenu_addCommand(intervalMenu, "Add interval on tier 5", GuiMenu_COMMAND | '5' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertIntervalOnTier5), me);
            FunctionAreaMenu_addCommand(intervalMenu, "Add interval on tier 6", GuiMenu_COMMAND | '6' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertIntervalOnTier6), me);
            FunctionAreaMenu_addCommand(intervalMenu, "Add interval on tier 7", GuiMenu_COMMAND | '7' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertIntervalOnTier7), me);
            FunctionAreaMenu_addCommand(intervalMenu, "Add interval on tier 8", GuiMenu_COMMAND | '8' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertIntervalOnTier8), me);
        }
        FunctionAreaMenu_addCommand(intervalMenu, "- Query interval:", 0, None, me);
        FunctionAreaMenu_addCommand(intervalMenu, "Get starting point of interval", 1, cb!(QUERY_DATA_FOR_REAL__GetStartingPointOfInterval), me);
        FunctionAreaMenu_addCommand(intervalMenu, "Get end point of interval", 1, cb!(QUERY_DATA_FOR_REAL__GetEndPointOfInterval), me);
        FunctionAreaMenu_addCommand(intervalMenu, "Get label of interval", 1, cb!(QUERY_DATA_FOR_STRING__GetLabelOfInterval), me);
        let mut boundaryMenu = Editor_addMenu(me.functionEditor(), "Boundary", 0);
        if me.editable() {
            FunctionAreaMenu_addCommand(boundaryMenu, "New boundary or point:", 0, None, me);
            FunctionAreaMenu_addCommand(boundaryMenu, "Add on selected tier", GuiMenu_ENTER | GuiMenu_DEPTH_1, cb!(menu_cb_InsertOnSelectedTier), me);
            FunctionAreaMenu_addCommand(boundaryMenu, "Add on tier 1", GuiMenu_COMMAND_EXTRA | '1' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertOnTier1), me);
            FunctionAreaMenu_addCommand(boundaryMenu, "Add on tier 2", GuiMenu_COMMAND_EXTRA | '2' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertOnTier2), me);
            FunctionAreaMenu_addCommand(boundaryMenu, "Add on tier 3", GuiMenu_COMMAND_EXTRA | '3' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertOnTier3), me);
            FunctionAreaMenu_addCommand(boundaryMenu, "Add on tier 4", GuiMenu_COMMAND_EXTRA | '4' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertOnTier4), me);
            FunctionAreaMenu_addCommand(boundaryMenu, "Add on tier 5", GuiMenu_COMMAND_EXTRA | '5' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertOnTier5), me);
            FunctionAreaMenu_addCommand(boundaryMenu, "Add on tier 6", GuiMenu_COMMAND_EXTRA | '6' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertOnTier6), me);
            FunctionAreaMenu_addCommand(boundaryMenu, "Add on tier 7", GuiMenu_COMMAND_EXTRA | '7' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertOnTier7), me);
            FunctionAreaMenu_addCommand(boundaryMenu, "Add on tier 8", GuiMenu_COMMAND_EXTRA | '8' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertOnTier8), me);
            FunctionAreaMenu_addCommand(boundaryMenu, "Add on all tiers", GuiMenu_COMMAND_EXTRA | '9' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_InsertOnAllTiers), me);
            FunctionAreaMenu_addCommand(boundaryMenu, "- Modify boundary or point:", 0, None, me);
            if me.borrowedSoundArea.si() && !largo(me.borrowedSoundArea) {
                FunctionAreaMenu_addCommand(boundaryMenu, "Move to nearest zero crossing", 1, cb!(menu_cb_MoveToZero), me);
            }
            FunctionAreaMenu_addCommand(boundaryMenu, "Remove", GuiMenu_OPTION | GuiMenu_BACKSPACE | GuiMenu_DEPTH_1, cb!(menu_cb_RemovePointOrBoundary), me);
        }
        let mut tierMenu = Editor_addMenu(me.functionEditor(), "Tier", 0);
        if me.editable() {
            FunctionAreaMenu_addCommand(tierMenu, "New tier:", 0, None, me);
            FunctionAreaMenu_addCommand(tierMenu, "Add interval tier...", 1, cb!(menu_cb_AddIntervalTier), me);
            FunctionAreaMenu_addCommand(tierMenu, "Add point tier...", 1, cb!(menu_cb_AddPointTier), me);
            FunctionAreaMenu_addCommand(tierMenu, "Duplicate tier...", 1, cb!(menu_cb_DuplicateTier), me);
            FunctionAreaMenu_addCommand(tierMenu, "- Modify tier:", 0, None, me);
            FunctionAreaMenu_addCommand(tierMenu, "Rename tier...", 1, cb!(menu_cb_RenameTier), me);
            FunctionAreaMenu_addCommand(tierMenu, "Remove all text from tier", 1, cb!(menu_cb_RemoveAllTextFromTier), me);
            FunctionAreaMenu_addCommand(tierMenu, "Remove entire tier", 1, cb!(menu_cb_RemoveTier), me);
        }
        FunctionAreaMenu_addCommand(tierMenu, "- Extract to list of objects:", 0, None, me);
        FunctionAreaMenu_addCommand(tierMenu, "Extract entire selected tier", 1, cb!(CONVERT_DATA_TO_ONE__PublishTier), me);
        if me.functionEditor().textArea.si() { GuiText_setChangedCallback(me.functionEditor().textArea, Some(std::rc::Rc::new(move |t| gui_text_cb_changed(me, t)))); }
        if me.spellingChecker.si() {
            let mut spellMenu = Editor_addMenu(me.functionEditor(), "Spell", 0);
            FunctionAreaMenu_addCommand(spellMenu, "Check spelling in tier", GuiMenu_COMMAND_EXTRA | 'L' as u32, cb!(menu_cb_CheckSpelling), me);
            FunctionAreaMenu_addCommand(spellMenu, "Check spelling in interval", 0, cb!(menu_cb_CheckSpellingInInterval), me);
            FunctionAreaMenu_addCommand(spellMenu, "-- edit lexicon --", 0, None, me);
            FunctionAreaMenu_addCommand(spellMenu, "Add selected word to user dictionary", 0, cb!(menu_cb_AddToUserDictionary), me);
        }
    }
    fn v_updateMenuItems(&self, dg: DataGui) { let mut me: TextGridArea = dg.como();
        GuiThing_setSensitive(me.extractSelectedTextGridPreserveTimesButton, me.endSelection() > me.startSelection());
        GuiThing_setSensitive(me.extractSelectedTextGridTimeFromZeroButton, me.endSelection() > me.startSelection());
    }
    fn v_updateText(&self, dg: DataGui) { let mut me: TextGridArea = dg.como();
        if me.textGrid().nulo() { return; }
        if me.suppressTextCursorJump { return; }
        let mut newText = String::new();
        if me.selectedTier != 0 {
            let (mut intervalTier, mut textTier) = AnyTextGridTier_identifyClass(tier_en(me, me.selectedTier));
            if intervalTier.si() {
                let iinterval: i64 = IntervalTier_timeToIndex(&intervalTier, me.startSelection());
                if iinterval != 0 {
                    let mut interval = intervalTier.intervals.en(iinterval);
                    if let Some(x) = &interval.text { newText = x.clone(); }
                }
            } else {
                Melder_assert(isdefined(me.startSelection()));
                let ipoint: i64 = AnyTier_hasPoint(&*textTier, me.startSelection());
                if ipoint != 0 {
                    let mut point = textTier.points.en(ipoint);
                    if let Some(x) = &point.mark { newText = x.clone(); }
                }
            }
        }
        if me.functionEditor().textArea.si() {
            me.suppressRedraw = true;
            GuiText_setString(me.functionEditor().textArea, &newText);
            let cursor: i64 = Melder_length(&newText);
            GuiText_setSelection(me.functionEditor().textArea, cursor, cursor);
            me.suppressRedraw = false;
        }
    }
}
