// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/TextGridEditor.h y foned/TextGridEditor.cpp: la ventana de un TextGrid, solo o con un sonido.
//! Copyright (C) 1992-2005,2007-2022 Paul Boersma (TextGridEditor.h), 1992-2022 Paul Boersma (TextGridEditor.cpp).
use crate::*;
use praat_objetos::clases::{Sound, SpellingChecker, TextGrid};

editor! { structTextGridEditor as TextGridEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; { propietarioCorrector: Option<Obj> = None } }
impl structTextGridEditor {
    pub fn textGridArea(&self) -> TextGridArea { self.functionAreas[1].como() }
    pub fn soundArea(&self) -> SoundArea { self.functionAreas[2].como() }
    pub fn soundAnalysisArea(&self) -> SoundAnalysisArea { self.functionAreas[3].como() }
    pub fn textGrid(&self) -> Yo<TextGrid> { self.data().como() }
}
fn menu_cb_TextGridEditorHelp(_: TextGridEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("TextGridEditor"); Ok(()) }
fn menu_cb_AboutSpecialSymbols(_: TextGridEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Special symbols"); Ok(()) }
fn menu_cb_PhoneticSymbols(_: TextGridEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Phonetic symbols"); Ok(()) }
fn menu_cb_AboutTextStyles(_: TextGridEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Text styles"); Ok(()) }
/// El sonido se copia; el corrector ortográfico, no.
pub fn TextGridEditor_create(title: &str, textGrid: impl Into<Dato>, optionalSoundOrLongSound: Option<&dyn Data>, spellingChecker: Yo<SpellingChecker>, callbackSocket: Option<&str>) -> R<TextGridEditor> {
    (|| -> R<TextGridEditor> {
        let mut me = TextGridEditor::nuevo(Default::default());
        me.classInfo = &cTextGridEditor;
        me.functionAreas[1] = TextGridArea_create(true, None, me).into();
        if let Some(sound) = optionalSoundOrLongSound {
            let corto = sound.as_any().is::<Sound>();
            me.functionAreas[2] = if corto { SoundArea_create(false, Some(sound), me) } else { LongSoundArea_create(false, Some(sound), me) }.into();
            me.functionAreas[3] = SoundAnalysisArea_create(false, None, me).into();
            me.textGridArea().borrowedSoundArea = me.soundArea();
            me.textGridArea().borrowedSoundAnalysisArea = me.soundAnalysisArea();
        }
        me.textGridArea().spellingChecker = spellingChecker;
        me.callbackSocket = callbackSocket.map(String::from);
        FunctionEditor_init(me, title, textGrid)?;
        Melder_assert(isdefined(me.startSelection));
        me.v_updateText(); // el texto del primer intervalo
        if spellingChecker.si() { GuiText_setSelection(me.textArea, 0, 0); }
        if let Some(sound) = optionalSoundOrLongSound.map(praat_ordenes::comun::funcion) { if sound.xmin == 0.0 && me.textGrid().xmin != 0.0 && me.textGrid().xmax > sound.xmax {
            Melder_warning(&cat!("The time domain of the TextGrid (starting at ", Melder_fixed(me.textGrid().xmin, 6), " seconds) does not overlap with that of the sound (which starts at 0 seconds).\nIf you want to repair this, you can select the TextGrid and choose “Shift times to...” from the Modify menu to shift the starting time of the TextGrid to zero."));
        } }
        Ok(me)
    })().context(|| "TextGrid window not created.".into())
}
pub struct claseTextGridEditor; pub const cTextGridEditor: claseTextGridEditor = claseTextGridEditor;
impl Clase for claseTextGridEditor {
    fn v9_destroy(&self, dg: DataGui) {
        let mut me: TextGridEditor = dg.como();
        cFunctionEditor.v9_destroy(dg);
        me.textGridArea().spellingChecker = Yo::NULO;
        me.propietarioCorrector = None;
    }
    fn nombre(&self) -> &'static str { "TextGridEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cFunctionEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "TextGridEditor help", '?' as u32, cb!(menu_cb_TextGridEditorHelp));
        EditorMenu_addCommand(menu, "About special symbols", 0, cb!(menu_cb_AboutSpecialSymbols));
        EditorMenu_addCommand(menu, "Phonetic symbols", 0, cb!(menu_cb_PhoneticSymbols));
        EditorMenu_addCommand(menu, "About text styles", 0, cb!(menu_cb_AboutTextStyles));
    }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: TextGridEditor = dg.como();
        Melder_clipRight!(me.textGridArea().selectedTier, me.textGrid().tiers.as_ref().map_or(0, |t| t.items.len() as i64)); // antes de v_updateText
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.textGridArea().functionChanged(me.data());
        if me.soundArea().si() {
            me.soundArea().functionChanged(Daata::default()); // este objeto no ha cambiado en realidad
            me.soundAnalysisArea().functionChanged(me.soundArea().data());
        }
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: TextGridEditor = dg.como();
        let (mut tiers, mut onda, mut analisis) = (me.textGridArea(), me.soundArea(), me.soundAnalysisArea());
        if onda.nulo() { return tiers.setGlobalYRange_fraction(0.0, 1.0); }
        let showAnalysis = analisis.hasContentToShow();
        let numberOfTiers = tiers.numberOfTiers() as f64;
        let numberOfVisibleChannels = onda.soundOrLongSound().ny.min(8) as f64;
        let soundY = numberOfTiers / (2.0 * numberOfVisibleChannels + numberOfTiers * if showAnalysis { 1.8 } else { 1.3 });
        tiers.setGlobalYRange_fraction(0.0, soundY);
        if showAnalysis {
            let soundY2 = 0.5 * (1.0 + soundY);
            analisis.setGlobalYRange_fraction(soundY, soundY2);
            onda.setGlobalYRange_fraction(soundY2, 1.0);
        } else {
            analisis.setGlobalYRange_fraction(soundY, soundY);
            onda.setGlobalYRange_fraction(soundY, 1.0);
        }
    }
    fn v_draw(&self, dg: DataGui) {
        let me: TextGridEditor = dg.como();
        if me.soundArea().si() { SoundEditor_dibuja(me.soundArea(), me.soundAnalysisArea()) }
        FunctionArea_drawOne(me.textGridArea());
    }
    fn v_hasText(&self, _: DataGui) -> bool { true }
    fn v_hasSelectionViewer(&self, _: DataGui) -> bool { true }
    fn v_drawSelectionViewer(&self, dg: DataGui) { TextGridArea_drawSelectionViewer(dg.como::<structTextGridEditor>().textGridArea()) }
    /// Igual que en reposo, para que no salte al sonar.
    fn v_drawRealTimeSelectionViewer(&self, dg: DataGui, _time: f64) { TextGridArea_drawSelectionViewer(dg.como::<structTextGridEditor>().textGridArea()) }
    fn v_clickSelectionViewer(&self, dg: DataGui, x_fraction: f64, y_fraction: f64) {
        if let Err(e) = TextGridArea_clickSelectionViewer(dg.como::<structTextGridEditor>().textGridArea(), x_fraction, y_fraction) { Melder_flushError(&e, "") }
    }
    fn v_selectionViewerName(&self, _: DataGui) -> &'static str { "IPA chart" }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let onda = dg.como::<structTextGridEditor>().soundArea();
        if onda.si() { SoundArea_play(onda, startTime, endTime)? }
        Ok(())
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: TextGridEditor = dg.como();
        let tiers = me.textGridArea();
        FunctionArea_drawLegend(tiers, &[(&cat!(FunctionArea_legend_TEXTGRID, " ##modifiable TextGrid"), DataGui_defaultForegroundColour(tiers, false))]);
        if me.soundArea().si() { SoundEditor_leyendas(me.soundArea(), me.soundAnalysisArea(), " %%non-modifiable copy of sound", false) }
    }
}
