// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/RealTierEditor.h y foned/RealTierEditor.cpp: la ventana de un RealTier, solo o con un sonido.
//! Copyright (C) 1992-2005,2007-2012,2015-2018,2020-2022 Paul Boersma (RealTierEditor.h), 1992-2022 Paul Boersma (RealTierEditor.cpp).
use crate::*;
use praat_objetos::clases::Sound;

editor! { structRealTierEditor as RealTierEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structRealTierEditor {
    pub fn realTierArea(&self) -> RealTierArea { self.functionAreas[1].como() }
    pub fn soundArea(&self) -> SoundArea { self.functionAreas[2].como() }
}
pub fn RealTierEditor_create(title: &str, tier: Obj, optionalSoundToCopy: Option<&Sound>) -> R<RealTierEditor> {
    (|| -> R<RealTierEditor> {
        let mut me = RealTierEditor::nuevo(Default::default());
        me.classInfo = &cRealTierEditor;
        me.functionAreas[1] = RealTierArea_create(true, None, me).into();
        if let Some(sound) = optionalSoundToCopy { me.functionAreas[2] = SoundArea_create(false, Some(sound), me).into() }
        FunctionEditor_init(me, title, tier)?;
        Ok(me)
    })().context(|| "RealTier window not created.".into())
}
pub struct claseRealTierEditor; pub const cRealTierEditor: claseRealTierEditor = claseRealTierEditor;
impl Clase for claseRealTierEditor {
    fn nombre(&self) -> &'static str { "RealTierEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: RealTierEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.realTierArea().functionChanged(me.data());
        if me.soundArea().si() { me.soundArea().functionChanged(Daata::default()) } // la copia seguramente no cambia
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: RealTierEditor = dg.como();
        let (mut tier, mut onda) = (me.realTierArea(), me.soundArea());
        if onda.si() {
            tier.setGlobalYRange_fraction(0.0, 0.618);
            onda.setGlobalYRange_fraction(0.618, 1.0);
        } else {
            tier.setGlobalYRange_fraction(0.0, 1.0);
        }
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: RealTierEditor = dg.como();
        if me.soundArea().si() { Sound_playPart(&me.soundArea().sound(), startTime, endTime, avisa(me)) }
        Ok(())
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: RealTierEditor = dg.como();
        let (tier, onda) = (me.realTierArea(), me.soundArea());
        FunctionArea_drawLegend(tier, &[(&cat!(FunctionArea_legend_LINES_SPECKLES, " ##modifiable RealTier"), DataGui_defaultForegroundColour(tier, false))]);
        if onda.si() { FunctionArea_drawLegend(onda, &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable copy of sound"), DataGui_defaultForegroundColour(onda, false))]) }
    }
}
