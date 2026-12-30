// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/InfoEditor.h y sys/InfoEditor.cpp: la ventana Info, de la que solo hay una.
//! Copyright (C) 2004-2011,2012,2013,2015,2017 Paul Boersma
use crate::*;
use std::cell::Cell;

editor! { structInfoEditor as InfoEditor : structTextEditor => structTextEditor, structEditor, structDataGui ; {} }
thread_local! { static theReferenceToTheOnlyInfoEditor: Cell<InfoEditor> = const { Cell::new(Yo::NULO) }; }
pub fn InfoEditor_getTheReferenceToTheOnlyInstance() -> R<InfoEditor> {
    if theReferenceToTheOnlyInfoEditor.get().nulo() {
        let mut editor = InfoEditor::nuevo(Default::default());
        editor.classInfo = &cInfoEditor;
        TextEditor_init(editor, Some(""))?;
        Thing_setName(editor, "Praat Info");
        theReferenceToTheOnlyInfoEditor.set(editor);
    }
    Ok(theReferenceToTheOnlyInfoEditor.get())
}
fn gui_information(message: &str) {
    match InfoEditor_getTheReferenceToTheOnlyInstance() {
        Ok(editor) => { GuiText_setString(editor.textWidget, message); GuiThing_show(editor.windowForm) }
        Err(e) => Melder_flushError(&e, ""),
    }
}
pub fn InfoEditor_injectInformationProc() { pon_ventana_info(gui_information) }

pub struct claseInfoEditor; pub const cInfoEditor: claseInfoEditor = claseInfoEditor;
impl Clase for claseInfoEditor {
    fn nombre(&self) -> &'static str { "InfoEditor" }
    fn madre(&self) -> &'static dyn Clase { &cTextEditor }
    fn v9_destroy(&self, dg: DataGui) { theReferenceToTheOnlyInfoEditor.set(Yo::NULO); cTextEditor.v9_destroy(dg) }
    fn v_scriptable(&self, _: DataGui) -> bool { false }
    fn v_fileBased(&self, _: DataGui) -> bool { false }
    fn v_clear(&self, _: DataGui) { Melder_clearInfo() }
}
