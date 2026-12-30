// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/SpectrogramEditor.h y foned/SpectrogramEditor.cpp: la ventana de un Spectrogram.
//! Copyright (C) 1992-2005,2007-2012,2015,2016,2018,2020,2022 Paul Boersma (SpectrogramEditor.h), 1992-2005,2007-2012,2014-2022 Paul Boersma (SpectrogramEditor.cpp).
use crate::*;

editor! { structSpectrogramEditor as SpectrogramEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structSpectrogramEditor {
    pub fn spectrogramArea(&self) -> SpectrogramArea { self.functionAreas[1].como() }
}
pub fn SpectrogramEditor_create(title: &str, data: Obj) -> R<SpectrogramEditor> {
    (|| -> R<SpectrogramEditor> {
        let mut me = SpectrogramEditor::nuevo(Default::default());
        me.classInfo = &cSpectrogramEditor;
        me.functionAreas[1] = SpectrogramArea_create(true, None, me).into();
        FunctionEditor_init(me, title, data)?;
        Ok(me)
    })().context(|| "Spectrogram window not created.".into())
}
pub struct claseSpectrogramEditor; pub const cSpectrogramEditor: claseSpectrogramEditor = claseSpectrogramEditor;
impl Clase for claseSpectrogramEditor {
    fn nombre(&self) -> &'static str { "SpectrogramEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: SpectrogramEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.spectrogramArea().functionChanged(me.data());
    }
    fn v_distributeAreas(&self, dg: DataGui) { dg.como::<structSpectrogramEditor>().spectrogramArea().setGlobalYRange_fraction(0.0, 1.0) }
}
