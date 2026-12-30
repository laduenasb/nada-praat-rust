// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/PointEditor.h y foned/PointEditor.cpp: la ventana de un PointProcess, solo o encima de un sonido.
//! Copyright (C) 1992-2011,2012,2015,2016,2018,2022 Paul Boersma (PointEditor.h), 1992-2022 Paul Boersma (PointEditor.cpp).
use crate::*;
use praat_objetos::clases::Sound;
use praat_ordenes::fon::{PointProcess_to_Sound_pulseTrain, Sound_convertToMono};

editor! { structPointEditor as PointEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structPointEditor {
    pub fn pointArea(&self) -> PointArea { self.functionAreas[1].como() }
    pub fn soundArea(&self) -> SoundArea { self.functionAreas[2].como() }
}
fn HELP__PointEditorHelp(_: PointEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("PointEditor"); Ok(()) }
pub fn PointEditor_create(title: &str, data: Obj, optionalSoundToCopy: Option<&Sound>) -> R<PointEditor> {
    (|| -> R<PointEditor> {
        let mut me = PointEditor::nuevo(Default::default());
        me.classInfo = &cPointEditor;
        me.functionAreas[1] = PointArea_create(true, None, me).into();
        if let Some(sound) = optionalSoundToCopy {
            let monoSound = Sound_convertToMono(sound)?;
            me.functionAreas[2] = SoundArea_create(false, Some(&monoSound), me).into();
            me.pointArea().borrowedSoundArea = me.soundArea();
        }
        FunctionEditor_init(me, title, data)?;
        Ok(me)
    })().context(|| "PointProcess window not created.".into())
}
pub struct clasePointEditor; pub const cPointEditor: clasePointEditor = clasePointEditor;
impl Clase for clasePointEditor {
    fn nombre(&self) -> &'static str { "PointEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cFunctionEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "PointEditor help", '?' as u32, cb!(HELP__PointEditorHelp));
    }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: PointEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.pointArea().functionChanged(me.data());
        if me.soundArea().si() { me.soundArea().functionChanged(Daata::default()) }
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: PointEditor = dg.como();
        me.pointArea().setGlobalYRange_fraction(0.0, 1.0);
        if me.soundArea().si() { me.soundArea().setGlobalYRange_fraction(0.0, 1.0) }
    }
    fn v_draw(&self, dg: DataGui) {
        let me: PointEditor = dg.como();
        if me.soundArea().si() { FunctionArea_drawTwo(me.soundArea(), me.pointArea()) } else { FunctionArea_drawOne(me.pointArea()) }
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: PointEditor = dg.como();
        if me.soundArea().si() { Sound_playPart(&me.soundArea().sound(), startTime, endTime, avisa(me)); return Ok(()); }
        // PointProcess_playPart, de fon/PointProcess_and_Sound.cpp
        let sound = PointProcess_to_Sound_pulseTrain(&me.pointArea().pointProcess(), 44100.0, 0.7, 0.05, 30)?;
        Sound_playPart(&sound, startTime, endTime, avisa(me));
        Ok(())
    }
}
