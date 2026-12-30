// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/AmplitudeTierEditor.h y foned/AmplitudeTierEditor.cpp: la ventana de un AmplitudeTier.
//! Copyright (C) 2003-2005,2007,2009-2012,2014-2018,2020-2022 Paul Boersma (AmplitudeTierEditor.h), 2003-2012,2014-2016,2018,2020-2022 Paul Boersma (AmplitudeTierEditor.cpp).
use crate::*;
use praat_objetos::clases::Sound;

editor! { structAmplitudeTierEditor as AmplitudeTierEditor : structRealTierEditor => structRealTierEditor, structFunctionEditor, structEditor, structDataGui ; {} }
fn HELP_AmplitudeTierHelp(_: AmplitudeTierEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("AmplitudeTier"); Ok(()) }
pub fn AmplitudeTierEditor_create(title: &str, tier: Obj, optionalSoundToCopy: Option<&Sound>) -> R<AmplitudeTierEditor> {
    (|| -> R<AmplitudeTierEditor> {
        let mut me = AmplitudeTierEditor::nuevo(Default::default());
        me.classInfo = &cAmplitudeTierEditor;
        me.functionAreas[1] = AmplitudeTierArea_create(true, None, me).into();
        if let Some(sound) = optionalSoundToCopy { me.functionAreas[2] = SoundArea_create(false, Some(sound), me).into() }
        FunctionEditor_init(me, title, tier)?;
        Ok(me)
    })().context(|| "AmplitudeTier window not created.".into())
}
pub struct claseAmplitudeTierEditor; pub const cAmplitudeTierEditor: claseAmplitudeTierEditor = claseAmplitudeTierEditor;
impl Clase for claseAmplitudeTierEditor {
    fn nombre(&self) -> &'static str { "AmplitudeTierEditor" }
    fn madre(&self) -> &'static dyn Clase { &cRealTierEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cRealTierEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "AmplitudeTier help", 0, cb!(HELP_AmplitudeTierHelp));
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: AmplitudeTierEditor = dg.como();
        if me.soundArea().si() { Sound_playPart(&me.soundArea().sound(), startTime, endTime, avisa(me)) }
        Ok(())
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: AmplitudeTierEditor = dg.como();
        let (tier, onda) = (me.realTierArea(), me.soundArea());
        FunctionArea_drawLegend(tier, &[(&cat!(FunctionArea_legend_LINES_SPECKLES, " ##modifiable AmplitudeTier"), DataGui_defaultForegroundColour(tier, false))]);
        if onda.si() { FunctionArea_drawLegend(onda, &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable copy of sound"), DataGui_defaultForegroundColour(onda, false))]) }
    }
}
