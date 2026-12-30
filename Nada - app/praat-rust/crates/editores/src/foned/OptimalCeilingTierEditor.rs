// SPDX-License-Identifier: GPL-3.0-or-later
//! La ventana de un OptimalCeilingTier.
//! Traducido de dwtools/OptimalCeilingTierEditor.h y dwtools/OptimalCeilingTierEditor.cpp (David Weenink); el aviso de derechos completo está en el original.
use crate::*;
use praat_objetos::clases::Sound;

editor! { structOptimalCeilingTierEditor as OptimalCeilingTierEditor : structRealTierEditor => structRealTierEditor, structFunctionEditor, structEditor, structDataGui ; {} }
fn menu_cb_OptimalCeilingTierHelp(_: OptimalCeilingTierEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("OptimalCeilingTier"); Ok(()) }
pub fn OptimalCeilingTierEditor_create(title: &str, tier: Obj, optionalSoundToCopy: Option<&Sound>) -> R<OptimalCeilingTierEditor> {
    (|| -> R<OptimalCeilingTierEditor> {
        let mut me = OptimalCeilingTierEditor::nuevo(Default::default());
        me.classInfo = &cOptimalCeilingTierEditor;
        me.functionAreas[1] = OptimalCeilingTierArea_create(true, None, me).into();
        if let Some(sound) = optionalSoundToCopy { me.functionAreas[2] = SoundArea_create(false, Some(sound), me).into() }
        FunctionEditor_init(me, title, tier)?;
        Ok(me)
    })().context(|| "OptimalCeilingTier window not created.".into())
}
pub struct claseOptimalCeilingTierEditor; pub const cOptimalCeilingTierEditor: claseOptimalCeilingTierEditor = claseOptimalCeilingTierEditor;
impl Clase for claseOptimalCeilingTierEditor {
    fn nombre(&self) -> &'static str { "OptimalCeilingTierEditor" }
    fn madre(&self) -> &'static dyn Clase { &cRealTierEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cRealTierEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "OptimalCeilingTier help", 0, cb!(menu_cb_OptimalCeilingTierHelp));
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: OptimalCeilingTierEditor = dg.como();
        if me.soundArea().si() { Sound_playPart(&me.soundArea().sound(), startTime, endTime, avisa(me)) }
        Ok(())
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: OptimalCeilingTierEditor = dg.como();
        let (tier, onda) = (me.realTierArea(), me.soundArea());
        FunctionArea_drawLegend(tier, &[(&cat!(FunctionArea_legend_LINES_SPECKLES, " ##modifiable OptimalCeilingTier"), DataGui_defaultForegroundColour(tier, false))]);
        if onda.si() { FunctionArea_drawLegend(onda, &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable copy of sound"), DataGui_defaultForegroundColour(onda, false))]) }
    }
}
