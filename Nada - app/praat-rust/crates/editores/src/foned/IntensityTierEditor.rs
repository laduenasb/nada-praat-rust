// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/IntensityTierEditor.h y foned/IntensityTierEditor.cpp: la ventana de un IntensityTier.
//! Copyright (C) 1992-2005,2007,2009-2012,2015-2018,2020-2022 Paul Boersma (IntensityTierEditor.h), 1992-2012,2014-2016,2018,2020-2022 Paul Boersma (IntensityTierEditor.cpp).
use crate::*;
use praat_objetos::clases::Sound;

editor! { structIntensityTierEditor as IntensityTierEditor : structRealTierEditor => structRealTierEditor, structFunctionEditor, structEditor, structDataGui ; {} }
fn HELP_IntensityTierHelp(_: IntensityTierEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("IntensityTier"); Ok(()) }
pub fn IntensityTierEditor_create(title: &str, tier: Obj, optionalSoundToCopy: Option<&Sound>) -> R<IntensityTierEditor> {
    (|| -> R<IntensityTierEditor> {
        let mut me = IntensityTierEditor::nuevo(Default::default());
        me.classInfo = &cIntensityTierEditor;
        me.functionAreas[1] = IntensityTierArea_create(true, None, me).into();
        if let Some(sound) = optionalSoundToCopy { me.functionAreas[2] = SoundArea_create(false, Some(sound), me).into() }
        FunctionEditor_init(me, title, tier)?;
        Ok(me)
    })().context(|| "IntensityTier window not created.".into())
}
pub struct claseIntensityTierEditor; pub const cIntensityTierEditor: claseIntensityTierEditor = claseIntensityTierEditor;
impl Clase for claseIntensityTierEditor {
    fn nombre(&self) -> &'static str { "IntensityTierEditor" }
    fn madre(&self) -> &'static dyn Clase { &cRealTierEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cRealTierEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "IntensityTier help", 0, cb!(HELP_IntensityTierHelp));
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: IntensityTierEditor = dg.como();
        if me.soundArea().si() { Sound_playPart(&me.soundArea().sound(), startTime, endTime, avisa(me)) }
        Ok(())
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: IntensityTierEditor = dg.como();
        let (tier, onda) = (me.realTierArea(), me.soundArea());
        FunctionArea_drawLegend(tier, &[(&cat!(FunctionArea_legend_LINES_SPECKLES, " ##modifiable IntensityTier"), DataGui_defaultForegroundColour(tier, false))]);
        if onda.si() { FunctionArea_drawLegend(onda, &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable copy of sound"), DataGui_defaultForegroundColour(onda, false))]) }
    }
}
