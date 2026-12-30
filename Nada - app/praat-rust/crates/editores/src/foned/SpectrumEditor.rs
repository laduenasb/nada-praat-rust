// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/SpectrumEditor.h y foned/SpectrumEditor.cpp: la ventana de un Spectrum.
//! Copyright (C) 1992-2005,2007-2013,2015,2016,2018-2020,2022 Paul Boersma (SpectrumEditor.h), 1992-2022 Paul Boersma (SpectrumEditor.cpp).
use crate::*;

editor! { structSpectrumEditor as SpectrumEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structSpectrumEditor {
    pub fn spectrumArea(&self) -> SpectrumArea { self.functionAreas[1].como() }
}
fn menu_cb_help_SpectrumEditor(_: SpectrumEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("SpectrumEditor"); Ok(()) }
fn menu_cb_help_Spectrum(_: SpectrumEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Spectrum"); Ok(()) }
pub fn SpectrumEditor_create(title: &str, data: Obj) -> R<SpectrumEditor> {
    (|| -> R<SpectrumEditor> {
        let mut me = SpectrumEditor::nuevo(Default::default());
        me.classInfo = &cSpectrumEditor;
        me.functionAreas[1] = SpectrumArea_create(true, None, me).into();
        FunctionEditor_init(me, title, data)?;
        Ok(me)
    })().context(|| "Spectrum window not created.".into())
}
pub struct claseSpectrumEditor; pub const cSpectrumEditor: claseSpectrumEditor = claseSpectrumEditor;
impl Clase for claseSpectrumEditor {
    fn nombre(&self) -> &'static str { "SpectrumEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cFunctionEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "SpectrumEditor help", '?' as u32, cb!(menu_cb_help_SpectrumEditor));
        EditorMenu_addCommand(menu, "Spectrum help", 0, cb!(menu_cb_help_Spectrum));
    }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: SpectrumEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.spectrumArea().functionChanged(me.data());
    }
    fn v_distributeAreas(&self, dg: DataGui) { dg.como::<structSpectrumEditor>().spectrumArea().setGlobalYRange_fraction(0.0, 1.0) }
    fn v_play(&self, dg: DataGui, fromFrequency: f64, toFrequency: f64) -> R<()> { SpectrumArea_play(dg.como::<structSpectrumEditor>().spectrumArea(), fromFrequency, toFrequency) }
    fn v_domainName(&self, _: DataGui) -> &'static str { "frequency" }
    fn v_format_domain(&self, _: DataGui) -> &'static str { "Frequency" }
    fn v_format_short(&self, _: DataGui) -> &'static str { "%.0f" }
    fn v_format_long(&self, _: DataGui) -> &'static str { "%.2f" }
    fn v_fixedPrecision_long(&self, _: DataGui) -> i64 { 2 }
    fn v_format_units_long(&self, _: DataGui) -> &'static str { "hertz" }
    fn v_format_units_short(&self, _: DataGui) -> &'static str { "Hz" }
    fn v_format_totalDuration(&self, _: DataGui) -> &'static str { "Total bandwidth %.2f hertz" }
    fn v_format_window(&self, _: DataGui) -> &'static str { "Visible part %.2f hertz" }
    fn v_format_selection(&self, _: DataGui) -> &'static str { "%.2f Hz" }
}
