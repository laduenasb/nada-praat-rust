// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/DurationTierEditor.h y foned/DurationTierEditor.cpp: la ventana de un DurationTier.
//! Copyright (C) 1992-2005,2007,2009-2012,2014-2018,2020-2022 Paul Boersma (DurationTierEditor.h), 1992-2012,2014-2016,2018,2020,2022 Paul Boersma (DurationTierEditor.cpp).
use crate::*;
use praat_objetos::clases::Sound;

editor! { structDurationTierEditor as DurationTierEditor : structRealTierEditor => structRealTierEditor, structFunctionEditor, structEditor, structDataGui ; {} }
fn menu_cb_DurationTierHelp(_: DurationTierEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("DurationTier"); Ok(()) }
pub fn DurationTierEditor_create(title: &str, tier: Obj, optionalSoundToCopy: Option<&Sound>) -> R<DurationTierEditor> {
    (|| -> R<DurationTierEditor> {
        let mut me = DurationTierEditor::nuevo(Default::default());
        me.classInfo = &cDurationTierEditor;
        me.functionAreas[1] = DurationTierArea_create(true, None, me).into();
        if let Some(sound) = optionalSoundToCopy { me.functionAreas[2] = SoundArea_create(false, Some(sound), me).into() }
        FunctionEditor_init(me, title, tier)?;
        Ok(me)
    })().context(|| "DurationTier window not created.".into())
}
pub struct claseDurationTierEditor; pub const cDurationTierEditor: claseDurationTierEditor = claseDurationTierEditor;
impl Clase for claseDurationTierEditor {
    fn nombre(&self) -> &'static str { "DurationTierEditor" }
    fn madre(&self) -> &'static dyn Clase { &cRealTierEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cRealTierEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "DurationTier help", 0, cb!(menu_cb_DurationTierHelp));
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: DurationTierEditor = dg.como();
        if me.soundArea().si() { Sound_playPart(&me.soundArea().sound(), startTime, endTime, None) }
        Ok(())
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: DurationTierEditor = dg.como();
        let (tier, onda) = (me.realTierArea(), me.soundArea());
        FunctionArea_drawLegend(tier, &[(&cat!(FunctionArea_legend_LINES_SPECKLES, " ##modifiable DurationTier"), DataGui_defaultForegroundColour(tier, false))]);
        if onda.si() { FunctionArea_drawLegend(onda, &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable copy of sound"), DataGui_defaultForegroundColour(onda, false))]) }
    }
}
