// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/FormantGridEditor.h y foned/FormantGridEditor.cpp: la ventana de un FormantGrid.
//! Copyright (C) 2008-2018,2020,2022 Paul Boersma & David Weenink (FormantGridEditor.h), 2008-2022 Paul Boersma & David Weenink (FormantGridEditor.cpp).
use crate::*;

editor! { structFormantGridEditor as FormantGridEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structFormantGridEditor {
    pub fn formantGridArea(&self) -> FormantGridArea { self.functionAreas[1].como() }
}
pub fn FormantGridEditor_create(title: &str, data: Obj) -> R<FormantGridEditor> {
    (|| -> R<FormantGridEditor> {
        let mut me = FormantGridEditor::nuevo(Default::default());
        me.classInfo = &cFormantGridEditor;
        me.functionAreas[1] = FormantGridArea_create(true, None, me).into();
        FunctionEditor_init(me, title, data)?;
        Ok(me)
    })().context(|| "FormantGrid window not created.".into())
}
pub struct claseFormantGridEditor; pub const cFormantGridEditor: claseFormantGridEditor = claseFormantGridEditor;
impl Clase for claseFormantGridEditor {
    fn nombre(&self) -> &'static str { "FormantGridEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: FormantGridEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        let mut area = me.formantGridArea();
        area._formantGrid = me.data().como();
        let mut grid = area._formantGrid;
        let tiers = if area.editingBandwidths { &mut grid.bandwidths } else { &mut grid.formants };
        area.functionChanged(Daata::de(&mut tiers.at[area.selectedFormant as usize - 1]));
    }
    fn v_distributeAreas(&self, dg: DataGui) { dg.como::<structFormantGridEditor>().formantGridArea().setGlobalYRange_fraction(0.0, 1.0) }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> { FormantGridArea_playPart(dg.como::<structFormantGridEditor>().formantGridArea(), startTime, endTime, avisa(dg.como::<structFormantGridEditor>())) }
}
