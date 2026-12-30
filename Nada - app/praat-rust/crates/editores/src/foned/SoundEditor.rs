// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/SoundEditor.h y foned/SoundEditor.cpp: la ventana de un Sound, con su onda y sus análisis.
//! Copyright (C) 1992-2005,2007,2009-2012,2014-2016,2018,2020,2022 Paul Boersma (SoundEditor.h), 1992-2022 Paul Boersma (SoundEditor.cpp).
use crate::*;

editor! { structSoundEditor as SoundEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structSoundEditor {
    pub fn soundArea(&self) -> SoundArea { self.functionAreas[1].como() }
    pub fn soundAnalysisArea(&self) -> SoundAnalysisArea { self.functionAreas[2].como() }
}
fn menu_cb_SoundEditorHelp(_: SoundEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("SoundEditor"); Ok(()) }
fn menu_cb_LongSoundEditorHelp(_: SoundEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("LongSoundEditor"); Ok(()) }
pub fn SoundEditor_create(title: &str, sound: Obj) -> R<SoundEditor> {
    (|| -> R<SoundEditor> {
        let mut me = SoundEditor::nuevo(Default::default());
        me.classInfo = &cSoundEditor;
        let corto = sound.borrow().as_any().is::<praat_objetos::clases::Sound>();
        me.functionAreas[1] = if corto { SoundArea_create(true, None, me) } else { LongSoundArea_create(false, None, me) }.into();
        me.functionAreas[2] = SoundAnalysisArea_create(false, None, me).into();
        FunctionEditor_init(me, title, sound)?;
        Ok(me)
    })().context(|| "Sound window not created.".into())
}
pub struct claseSoundEditor; pub const cSoundEditor: claseSoundEditor = claseSoundEditor;
impl Clase for claseSoundEditor {
    fn nombre(&self) -> &'static str { "SoundEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cFunctionEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "SoundEditor help", '?' as u32, cb!(menu_cb_SoundEditorHelp));
        EditorMenu_addCommand(menu, "LongSoundEditor help", 0, cb!(menu_cb_LongSoundEditorHelp));
    }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: SoundEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.soundArea().functionChanged(me.data());
        me.soundAnalysisArea().functionChanged(me.data());
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: SoundEditor = dg.como();
        let (mut onda, mut analisis) = (me.soundArea(), me.soundAnalysisArea());
        if analisis.hasContentToShow() {
            onda.setGlobalYRange_fraction(0.5, 1.0);
            analisis.setGlobalYRange_fraction(0.0, 0.5);
        } else {
            onda.setGlobalYRange_fraction(0.0, 1.0);
            analisis.setGlobalYRange_fraction(0.0, 0.0);
        }
    }
    fn v_draw(&self, dg: DataGui) {
        let me: SoundEditor = dg.como();
        SoundEditor_dibuja(me.soundArea(), me.soundAnalysisArea())
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> { SoundArea_play(dg.como::<structSoundEditor>().soundArea(), startTime, endTime) }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: SoundEditor = dg.como();
        SoundEditor_leyendas(me.soundArea(), me.soundAnalysisArea(), " ##modifiable sound", true)
    }
}
/// La onda, con los pulsos por debajo, y los análisis; TextGridEditor lo hace igual.
pub(crate) fn SoundEditor_dibuja(onda: SoundArea, analisis: SoundAnalysisArea) {
    FunctionArea_prepareCanvas(onda);
    if analisis.iB("pulses_show") { analisis.v_draw_analysis_pulses(); }
    FunctionArea_drawInside(onda);
    if analisis.hasContentToShow() {
        FunctionArea_prepareCanvas(analisis);
        analisis.v_draw_analysis();
    }
}
/// En SoundEditor los pulsos van delante del sonido; en TextGridEditor, detrás.
pub(crate) fn SoundEditor_leyendas(onda: SoundArea, analisis: SoundAnalysisArea, nombre: &str, pulsosDelante: bool) {
    let sonido = cat!(FunctionArea_legend_WAVEFORM, nombre);
    let pulsos = if analisis.hasPulsesToShow() { cat!(FunctionArea_legend_POLES, " %%derived pulses") } else { String::new() };
    let mut textos = [(sonido.as_str(), DataGui_defaultForegroundColour(onda, false)), (&pulsos, Melder_GREY)];
    if pulsosDelante { textos.swap(0, 1) }
    FunctionArea_drawLegend(onda, &textos);
    SoundAnalysisArea_drawDefaultLegends(analisis);
}
