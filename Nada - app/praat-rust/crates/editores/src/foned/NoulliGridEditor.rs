// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/NoulliGridEditor.h y gram/NoulliGridEditor.cpp: la ventana de un NoulliGrid. Copyright (C) 2018-2023 Paul Boersma.
use crate::*;
use kNoulliGridEditor_showCategoryInSelectionViewerAs as Ver;
use praat_algoritmos::gram::NoulliGrid::*;
use praat_graficos::base::{Melder_cyclingBackgroundColour, Melder_cyclingTextColour};
use praat_numeros::Melder_equ_firstCharacterCaseInsensitive;
use praat_objetos::clases::{NoulliGrid, Sound};

editor! { structNoulliGridEditor as NoulliGridEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structNoulliGridEditor {
    pub fn noulliGridArea(&self) -> NoulliGridArea { self.functionAreas[1].como() }
    pub fn soundArea(&self) -> SoundArea { self.functionAreas[2].como() }
    pub fn noulliGrid(&self) -> Yo<NoulliGrid> { self.data().como() }
}
fn drawSelectionOrWindow(me: NoulliGridEditor, tmin: f64, tmax: f64) {
    let (g, reja) = (me.graphics, me.noulliGrid());
    for itier in 1..=reja.tiers.at.len() as i64 {
        match NoulliGrid_average(&reja, itier, tmin, tmax) { Ok(average) => dibuja(g, me, &average), Err(e) => Melder_flushError(&e, "") }
    }
    Graphics_setColour(g, Melder_BLACK)
}
fn dibuja(g: GraphicsScreen, me: NoulliGridEditor, average: &praat_objetos::clases::NoulliPoint) {
    let winningCategory = NoulliPoint_getWinningCategory(average);
    let winningCategoryName = me.noulliGrid().categoryNames.get((winningCategory - 1) as usize).cloned().flatten().unwrap_or_default();
    if winningCategory != 0 && average.probabilities[winningCategory as usize - 1] > 1.0 / 3.0 {
        let ver = me.iE("showCategoryInSelectionViewerAs");
        let es = |s: &str| Melder_equ_firstCharacterCaseInsensitive(&winningCategoryName, s);
        let (fondo, letra) = (Melder_cyclingBackgroundColour(winningCategory), Melder_cyclingTextColour(winningCategory));
        let (fondo, letra) = (colour(fondo[0], fondo[1], fondo[2]), colour(letra[0], letra[1], letra[2]));
        let shouldDrawPicture = (ver == Ver::PICTURE || ver == Ver::PICTURE_AND_TEXT) && ["happy", "neutral", "sad", "scared", "angry"].into_iter().any(es);
        Graphics_setColour(g, fondo);
        Graphics_fillEllipse(g, -0.985, 0.985, -0.985, 0.985);
        if shouldDrawPicture {
            Graphics_setColour(g, letra);
            // Draw the eyes.
            if es("happy") {
                Graphics_setLineWidth(g, 15.0);
                let (dx, y, radius, angle) = (0.375, 0.10, 0.18, 85.0);
                Graphics_arc(g, -dx, y, radius, 90.0 - angle, 90.0 + angle);
                Graphics_arc(g, dx, y, radius, 90.0 - angle, 90.0 + angle);
            } else {
                let (dx, y, radius) = (0.375, 0.1875, 0.125);
                Graphics_fillCircle(g, -dx, y, radius);
                Graphics_fillCircle(g, dx, y, radius);
            }
            // Draw the mouth.
            Graphics_setLineWidth(g, 8.0);
            if es("happy") {
                Graphics_arc(g, 0.0, -0.20, 0.35, 270.0 - 55.0, 270.0 + 55.0);
            } else if es("neutral") {
                Graphics_setLineWidth(g, 13.0);
                Graphics_line(g, -0.20, -0.50, 0.20, -0.50);
            } else if es("sad") || es("angry") {
                Graphics_arc(g, 0.0, -0.80, 0.35, 90.0 - 55.0, 90.0 + 55.0);
            } else if es("scared") {
                let (y, dx, dy) = (-0.50, 0.10, 0.25);
                Graphics_fillEllipse(g, -dx, dx, y - dy, y + dy);
            }
            // Draw the eyebrows.
            Graphics_setLineWidth(g, 12.0);
            let cejas = if es("sad") { Some((0.60, 0.30, 0.40, 0.60)) } else if es("scared") { Some((0.60, 0.30, 0.45, 0.60)) } else if es("angry") { Some((0.25, 0.55, 0.40, 0.60)) } else { None };
            if let Some((dx1, dx2, y1, y2)) = cejas {
                Graphics_line(g, -dx2, y2, -dx1, y1);
                Graphics_line(g, dx1, y1, dx2, y2);
            }
            Graphics_setLineWidth(g, 1.0);
        }
        if ver == Ver::COLOUR_AND_TEXT || ver == Ver::PICTURE_AND_TEXT || ver == Ver::PICTURE && !shouldDrawPicture {
            Graphics_setColour(g, letra);
            Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_HALF);
            Graphics_text(g, 0.0, 0.0, &winningCategoryName);
        }
    } else {
        Graphics_setColour(g, Melder_WHITE);
        Graphics_fillEllipse(g, -0.985, 0.985, -0.985, 0.985);
        Graphics_setColour(g, Melder_BLACK);
        Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_HALF);
        Graphics_text(g, 0.0, 0.0, "?");
    }
}
pub fn NoulliGridEditor_create(title: &str, data: Obj, optionalSoundToCopy: Option<&Sound>) -> R<NoulliGridEditor> {
    (|| -> R<NoulliGridEditor> {
        let mut me = NoulliGridEditor::nuevo(Default::default());
        me.classInfo = &cNoulliGridEditor;
        me.functionAreas[1] = NoulliGridArea_create(true, None, me).into();
        if let Some(sound) = optionalSoundToCopy { me.functionAreas[2] = SoundArea_create(false, Some(sound), me).into() }
        FunctionEditor_init(me, title, data)?;
        Ok(me)
    })().context(|| "NoulliGrid window not created.".into())
}
pub struct claseNoulliGridEditor; pub const cNoulliGridEditor: claseNoulliGridEditor = claseNoulliGridEditor;
impl Clase for claseNoulliGridEditor {
    fn nombre(&self) -> &'static str { "NoulliGridEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: NoulliGridEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.noulliGridArea().functionChanged(me.data());
        if me.soundArea().si() { me.soundArea().functionChanged(Daata::default()) }
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: NoulliGridEditor = dg.como();
        if me.soundArea().si() {
            me.noulliGridArea().setGlobalYRange_fraction(0.0, 0.8);
            me.soundArea().setGlobalYRange_fraction(0.8, 1.0)
        } else { me.noulliGridArea().setGlobalYRange_fraction(0.0, 1.0) }
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: NoulliGridEditor = dg.como();
        if me.soundArea().si() { Sound_playPart(&me.soundArea().sound(), startTime, endTime, avisa(me)) }
        Ok(())
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: NoulliGridEditor = dg.como();
        let (reja, onda) = (me.noulliGridArea(), me.soundArea());
        FunctionArea_drawLegend(reja, &[(" NoulliGrid", DataGui_defaultForegroundColour(reja, false))]);
        if onda.si() { FunctionArea_drawLegend(onda, &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable copy of sound"), DataGui_defaultForegroundColour(onda, false))]) }
    }
    fn v_prefs_addFields(&self, _: DataGui, cmd: EditorCommand) -> R<()> { cmd.OPTIONMENU_ENUM(&Ver::E, "showCategoryInSelectionViewerAs", "Show category in selection viewer as", Ver::PICTURE) }
    fn v_prefs_setValues(&self, dg: DataGui, cmd: EditorCommand) { let me: NoulliGridEditor = dg.como(); cmd.SET_ENUM("showCategoryInSelectionViewerAs", &Ver::E, me.iE("showCategoryInSelectionViewerAs")) }
    fn v_prefs_getValues(&self, dg: DataGui, _: EditorCommand, v: &Valores) -> R<()> { let mut me: NoulliGridEditor = dg.como(); me.setInstancePref("showCategoryInSelectionViewerAs", v.opcion("showCategoryInSelectionViewerAs")); Ok(()) }
    fn v_hasSelectionViewer(&self, _: DataGui) -> bool { true }
    fn v_drawSelectionViewer(&self, dg: DataGui) {
        let me: NoulliGridEditor = dg.como();
        Graphics_setWindow(me.graphics, -1.0, 1.0, -1.0, 1.0);
        Graphics_setColour(me.graphics, DataGuiColour_WINDOW_BACKGROUND);
        Graphics_fillRectangle(me.graphics, -1.0, 1.0, -1.0, 1.0);
        drawSelectionOrWindow(me, me.startSelection, me.endSelection)
    }
    fn v_drawRealTimeSelectionViewer(&self, dg: DataGui, time: f64) {
        let me: NoulliGridEditor = dg.como();
        Graphics_setWindow(me.graphics, -1.0, 1.0, -1.0, 1.0);
        drawSelectionOrWindow(me, time - 1.0, time + 1.0)
    }
}
