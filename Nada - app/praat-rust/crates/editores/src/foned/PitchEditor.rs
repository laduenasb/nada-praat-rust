// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/PitchEditor.h y foned/PitchEditor.cpp: la ventana de un Pitch.
//! Copyright (C) 1992-2005,2007,2009-2012,2015,2016,2018,2020,2022 Paul Boersma (PitchEditor.h), 1992-2012,2014-2022 Paul Boersma (PitchEditor.cpp).
use crate::*;

editor! { structPitchEditor as PitchEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structPitchEditor {
    pub fn pitchArea(&self) -> PitchArea { self.functionAreas[1].como() }
}
fn menu_cb_PitchEditorHelp(_: PitchEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("PitchEditor"); Ok(()) }
fn menu_cb_PitchHelp(_: PitchEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Pitch"); Ok(()) }
pub fn PitchEditor_create(title: &str, data: Obj) -> R<PitchEditor> {
    (|| -> R<PitchEditor> {
        let mut me = PitchEditor::nuevo(Default::default());
        me.classInfo = &cPitchEditor;
        me.functionAreas[1] = PitchArea_create(true, None, me).into();
        FunctionEditor_init(me, title, data)?;
        Ok(me)
    })().context(|| "Pitch window not created.".into())
}
pub struct clasePitchEditor; pub const cPitchEditor: clasePitchEditor = clasePitchEditor;
impl Clase for clasePitchEditor {
    fn nombre(&self) -> &'static str { "PitchEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cFunctionEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "PitchEditor help", '?' as u32, cb!(menu_cb_PitchEditorHelp));
        EditorMenu_addCommand(menu, "Pitch help", 0, cb!(menu_cb_PitchHelp));
    }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: PitchEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.pitchArea().functionChanged(me.data());
    }
    fn v_distributeAreas(&self, dg: DataGui) { dg.como::<structPitchEditor>().pitchArea().setGlobalYRange_fraction(0.0, 1.0) }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        // Pitch_hum, de fon/Pitch_to_Sound.cpp
        let me: PitchEditor = dg.como();
        let sound = praat_ordenes::fon::Pitch_to_Sound(&me.pitchArea().pitch(), startTime, endTime, true)?;
        Sound_playPart(&sound, startTime, endTime, avisa(me));
        Ok(())
    }
}
