// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/PitchTierEditor.h y foned/PitchTierEditor.cpp: la ventana de un PitchTier, solo o con un sonido.
//! Copyright (C) 1992-2005,2007,2009-2012,2015-2018,2020-2022 Paul Boersma (PitchTierEditor.h), 1992-2012,2015,2016,2018,2020-2022 Paul Boersma (PitchTierEditor.cpp).
use crate::*;
use praat_objetos::clases::Sound;

editor! { structPitchTierEditor as PitchTierEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structPitchTierEditor {
    pub fn pitchTierArea(&self) -> PitchTierArea { self.functionAreas[1].como() }
    pub fn soundArea(&self) -> SoundArea { self.functionAreas[2].como() }
}
fn menu_cb_PitchTierEditorHelp(_: PitchTierEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("PitchTierEditor"); Ok(()) }
fn menu_cb_PitchTierHelp(_: PitchTierEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("PitchTier"); Ok(()) }
pub fn PitchTierEditor_create(title: &str, tier: Obj, optionalSoundToCopy: Option<&Sound>) -> R<PitchTierEditor> {
    (|| -> R<PitchTierEditor> {
        let mut me = PitchTierEditor::nuevo(Default::default());
        me.classInfo = &cPitchTierEditor;
        me.functionAreas[1] = PitchTierArea_create(true, None, me).into();
        if let Some(sound) = optionalSoundToCopy { me.functionAreas[2] = SoundArea_create(false, Some(sound), me).into() }
        FunctionEditor_init(me, title, tier)?;
        Ok(me)
    })().context(|| "PitchTier window not created.".into())
}
pub struct clasePitchTierEditor; pub const cPitchTierEditor: clasePitchTierEditor = clasePitchTierEditor;
impl Clase for clasePitchTierEditor {
    fn nombre(&self) -> &'static str { "PitchTierEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: PitchTierEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.pitchTierArea().functionChanged(me.data());
        if me.soundArea().si() { me.soundArea().functionChanged(Daata::default()) } // la copia seguramente no cambia
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: PitchTierEditor = dg.como();
        let (mut tier, mut onda) = (me.pitchTierArea(), me.soundArea());
        if onda.si() {
            tier.setGlobalYRange_fraction(0.0, 0.618);
            onda.setGlobalYRange_fraction(0.618, 1.0);
        } else {
            tier.setGlobalYRange_fraction(0.0, 1.0);
        }
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cFunctionEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "PitchTierEditor help", 0, cb!(menu_cb_PitchTierEditorHelp));
        EditorMenu_addCommand(menu, "PitchTier help", 0, cb!(menu_cb_PitchTierHelp));
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: PitchTierEditor = dg.como();
        if me.soundArea().si() { Sound_playPart(&me.soundArea().sound(), startTime, endTime, avisa(me)); return Ok(()); }
        // PitchTier_playPart, de fon/PitchTier_to_Sound.cpp
        let sound = praat_ordenes::fon::PitchTier_to_Sound_pulseTrain(&me.data().como(), 44100.0, 0.7, 0.05, 30, false)?;
        Sound_playPart(&sound, startTime, endTime, avisa(me));
        Ok(())
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: PitchTierEditor = dg.como();
        let (tier, onda) = (me.pitchTierArea(), me.soundArea());
        FunctionArea_drawLegend(tier, &[(&cat!(FunctionArea_legend_LINES_SPECKLES, " ##modifiable PitchTier"), DataGui_defaultForegroundColour(tier, false))]);
        if onda.si() { FunctionArea_drawLegend(onda, &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable copy of sound"), DataGui_defaultForegroundColour(onda, false))]) }
    }
}
