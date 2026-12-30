// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/CubeGridEditor.h y gram/CubeGridEditor.cpp: la ventana de un CubeGrid. Copyright (C) 2018-2023 Paul Boersma.
use crate::*;
use praat_algoritmos::gram::CubeGrid::*;
use praat_melder::ftoa;
use praat_objetos::clases::{CubeGrid, Sound};

editor! { structCubeGridEditor as CubeGridEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structCubeGridEditor {
    pub fn cubeGridArea(&self) -> CubeGridArea { self.functionAreas[1].como() }
    pub fn soundArea(&self) -> SoundArea { self.functionAreas[2].como() }
    pub fn cubeGrid(&self) -> Yo<CubeGrid> { self.data().como() }
}
fn drawSelectionOrWindow(me: CubeGridEditor, tmin: f64, tmax: f64) {
    let (g, reja) = (me.graphics, me.cubeGrid());
    for itier in 1..=reja.tiers.at.len() as i64 {
        match CubeGrid_average(&reja, itier, tmin, tmax) { Ok(average) => dibuja(g, me, &average), Err(e) => Melder_flushError(&e, "") }
    }
}
fn dibuja(g: GraphicsScreen, me: CubeGridEditor, average: &praat_objetos::clases::CubePoint) {
    let reja = me.cubeGrid();
    Graphics_setColour(g, colour(average.red, average.green, average.blue));
    Graphics_fillRectangle(g, 0.15, 0.85, 0.3, 1.0);
    Graphics_setColour(g, Melder_BLACK);
    Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_HALF);
    for (y, n, v) in [(0.25, &reja.redName, average.red), (0.15, &reja.greenName, average.green), (0.05, &reja.blueName, average.blue)] {
        Graphics_text(g, 0.5, y, &cat!(n.as_deref().unwrap_or(""), ": ", ftoa::fixed(v, 6)))
    }
}
pub fn CubeGridEditor_create(title: &str, data: Obj, optionalSoundToCopy: Option<&Sound>) -> R<CubeGridEditor> {
    (|| -> R<CubeGridEditor> {
        let mut me = CubeGridEditor::nuevo(Default::default());
        me.classInfo = &cCubeGridEditor;
        me.functionAreas[1] = CubeGridArea_create(true, None, me).into();
        if let Some(sound) = optionalSoundToCopy { me.functionAreas[2] = SoundArea_create(false, Some(sound), me).into() }
        FunctionEditor_init(me, title, data)?;
        Ok(me)
    })().context(|| "CubeGrid window not created.".into())
}
pub struct claseCubeGridEditor; pub const cCubeGridEditor: claseCubeGridEditor = claseCubeGridEditor;
impl Clase for claseCubeGridEditor {
    fn nombre(&self) -> &'static str { "CubeGridEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: CubeGridEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.cubeGridArea().functionChanged(me.data());
        if me.soundArea().si() { me.soundArea().functionChanged(Daata::default()) }
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: CubeGridEditor = dg.como();
        if me.soundArea().si() {
            me.cubeGridArea().setGlobalYRange_fraction(0.0, 0.8);
            me.soundArea().setGlobalYRange_fraction(0.8, 1.0)
        } else { me.cubeGridArea().setGlobalYRange_fraction(0.0, 1.0) }
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: CubeGridEditor = dg.como();
        if me.soundArea().si() { Sound_playPart(&me.soundArea().sound(), startTime, endTime, avisa(me)) }
        Ok(())
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: CubeGridEditor = dg.como();
        let (reja, onda) = (me.cubeGridArea(), me.soundArea());
        FunctionArea_drawLegend(reja, &[(" CubeGrid", DataGui_defaultForegroundColour(reja, false))]);
        if onda.si() { FunctionArea_drawLegend(onda, &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable copy of sound"), DataGui_defaultForegroundColour(onda, false))]) }
    }
    fn v_hasSelectionViewer(&self, _: DataGui) -> bool { true }
    fn v_drawSelectionViewer(&self, dg: DataGui) {
        let me: CubeGridEditor = dg.como();
        Graphics_setWindow(me.graphics, 0.0, 1.0, 0.0, 1.0);
        Graphics_setColour(me.graphics, DataGuiColour_WINDOW_BACKGROUND);
        Graphics_fillRectangle(me.graphics, 0.0, 1.0, 0.0, 1.0);
        drawSelectionOrWindow(me, me.startSelection, me.endSelection)
    }
    fn v_drawRealTimeSelectionViewer(&self, dg: DataGui, time: f64) {
        let me: CubeGridEditor = dg.como();
        Graphics_setWindow(me.graphics, 0.0, 1.0, 0.0, 1.0);
        drawSelectionOrWindow(me, time - 1.0, time + 1.0)
    }
}
