// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/DataGui.h y sys/DataGui.cpp: lo común a las ventanas de edición y a sus zonas.
//! Copyright (C) 1992-2026 Paul Boersma.
use crate::*;
use std::collections::HashMap;

pub struct structDataGui {
    pub classInfo: &'static dyn Clase, pub name: String, pub instancePrefs: HashMap<&'static str, Pref>,
    _data: Daata, _obj: Option<Obj>, _editable: bool, _boss: Editor, _pictureGraphics: GraphicsScreen,
}
impl Default for structDataGui {
    fn default() -> Self { structDataGui { classInfo: &cDataGui, name: String::new(), instancePrefs: HashMap::new(), _data: Daata::default(), _obj: None, _editable: false, _boss: Yo::default(), _pictureGraphics: nulo() } }
}
pub type DataGui = Yo<structDataGui>;
impl structDataGui {
    /// Un objeto de la lista se busca cada vez: al deshacer se cambia por otro.
    pub fn data(&self) -> Daata { match &self._obj { Some(o) => Daata::de_obj(o), None => self._data } }
    pub fn obj(&self) -> Option<Obj> { self._obj.clone() }
    pub fn editable(&self) -> bool { self._editable }
    pub fn boss(&self) -> Editor { self._boss }
    pub fn pictureGraphics(&self) -> GraphicsScreen { self._pictureGraphics }
    pub fn setData(&mut self, data: Daata) { self._data = data; self._obj = None }
    pub fn setObj(&mut self, obj: Option<Obj>) { self._obj = obj }
}
/// Lo que edita una ventana: un objeto de la lista o, en un Corpus, uno de dentro de otro.
pub enum Dato { Lista(Obj), Dentro(Daata) }
impl From<Obj> for Dato { fn from(x: Obj) -> Self { Dato::Lista(x) } }
impl From<Daata> for Dato { fn from(x: Daata) -> Self { Dato::Dentro(x) } }
impl Dato {
    pub fn data(&self) -> Daata { match self { Dato::Lista(o) => Daata::de_obj(o), Dato::Dentro(x) => *x } }
    /// Lo que pide Editor_init; lo de dentro de otro objeto se pone ya.
    pub fn pon(self, me: impl Into<DataGui>) -> Option<Obj> { match self { Dato::Lista(o) => Some(o), Dato::Dentro(x) => { me.into().setData(x); None } } }
}
/// Thing_new: el objeto con su clase.
pub fn Thing_new<T: Default>(clase: &'static dyn Clase) -> Yo<T> where Yo<T>: Into<DataGui> {
    let me = Yo::nuevo(T::default());
    let mut d: DataGui = me.into();
    d.classInfo = clase;
    me
}
pub fn Thing_setName(me: impl Into<DataGui>, name: &str) { let mut me: DataGui = me.into(); me.name = name.into(); me.v_nameChanged() }
pub fn DataGui_init(me: impl Into<DataGui>, data: Option<Obj>, editable: bool, boss: impl Into<Editor>) {
    let mut me: DataGui = me.into();
    me._obj = data;
    me._editable = editable;
    me._boss = boss.into();
    copyPreferencesToInstance(me);
    me.v9_repairPreferences();
}
pub fn DataGui_defaultForegroundColour(me: impl Into<DataGui>, selected: bool) -> MelderColour {
    match (me.into().editable(), selected) { (true, true) => DataGuiColour_EDITABLE_SELECTED, (true, false) => DataGuiColour_EDITABLE, (false, true) => DataGuiColour_NONEDITABLE_SELECTED, (false, false) => DataGuiColour_NONEDITABLE }
}
pub const DataGuiColour_WINDOW_BACKGROUND: MelderColour = colour(0.95, 0.95, 0.90);
pub const DataGuiColour_AREA_BACKGROUND: MelderColour = colour(1.0, 1.0, 1.0);
pub const DataGuiColour_EDITABLE: MelderColour = colour(0.0, 0.4, 0.5);
pub const DataGuiColour_EDITABLE_FRAME: MelderColour = colour(0.0, 0.8, 1.0);
pub const DataGuiColour_EDITABLE_SELECTED: MelderColour = colour(0.75, 0.35, 0.0);
pub const DataGuiColour_NONEDITABLE: MelderColour = colour(0.25, 0.25, 0.25);
pub const DataGuiColour_NONEDITABLE_FRAME: MelderColour = colour(0.85, 0.85, 0.85);
pub const DataGuiColour_NONEDITABLE_SELECTED: MelderColour = colour(0.8, 0.0, 0.0);

/// Dibujar en la ventana Picture. En C++ se abre y se cierra; aquí `dibuja` recibe el dibujo entre las dos cosas.
pub fn DataGui_pinta(me: impl Into<DataGui>, dibuja: impl FnOnce(&mut praat_graficos::Graphics) -> R<()>) -> R<()> {
    let me: DataGui = me.into();
    let p = programa();
    let (mut dibuja, mut r) = (Some(dibuja), Ok(()));
    p.con_dibujo(&mut |picture| {
        let g = picture.praat_picture_datagui_open(me.iB("picture_eraseFirst"));
        r = dibuja.take().expect("un solo dibujo")(g);
        // El mismo nombre que el título de la ventana, que no es exacto si se editan dos objetos a la vez.
        let data = me.boss().data();
        let donde = me.cE("picture_writeNameAtTop");
        if r.is_ok() && data.si() && donde != kDataGui_writeNameAtTop::NO_ {
            g.Graphics_setNumberSignIsBold(false);
            g.Graphics_setPercentSignIsItalic(false);
            g.Graphics_setCircumflexIsSuperscript(false);
            g.Graphics_setUnderscoreIsSubscript(false);
            g.Graphics_textTop(donde == kDataGui_writeNameAtTop::FAR_, &data.name());
            g.Graphics_setNumberSignIsBold(true);
            g.Graphics_setPercentSignIsItalic(true);
            g.Graphics_setCircumflexIsSuperscript(true);
            g.Graphics_setUnderscoreIsSubscript(true);
        }
        picture.praat_picture_datagui_close();
    });
    r
}

pub struct claseDataGui; pub const cDataGui: claseDataGui = claseDataGui;
impl Clase for claseDataGui {
    fn nombre(&self) -> &'static str { "DataGui" }
    fn madre(&self) -> &'static dyn Clase { &cDataGui }
    fn v1_info(&self, _: DataGui) {}
    fn v9_destroy(&self, _: DataGui) {}
    fn v9_repairPreferences(&self, _: DataGui) {}
    fn v_nameChanged(&self, _: DataGui) {}
    fn v_createMenuItems_prefs(&self, _: DataGui, _: EditorMenu) {}
    fn v_createMenuItems_save(&self, _: DataGui, _: EditorMenu) {}
    fn v_createMenuItems_edit(&self, _: DataGui, _: EditorMenu) {}
    fn v_createMenuItems_play(&self, _: DataGui, _: EditorMenu) {}
    fn v_createMenuItems_help(&self, _: DataGui, _: EditorMenu) {}
    fn v_createMenus(&self, _: DataGui) {}
    fn v_updateMenuItems(&self, _: DataGui) {}
    fn v_prefs_addFields(&self, _: DataGui, _: EditorCommand) -> R<()> { Ok(()) }
    fn v_prefs_setValues(&self, _: DataGui, _: EditorCommand) {}
    fn v_prefs_getValues(&self, _: DataGui, _: EditorCommand, _: &Valores) -> R<()> { Ok(()) }
    fn v_form_pictureWindow(&self, _: DataGui, cmd: EditorCommand) -> R<()> {
        cmd.COMMENT("Picture window:")?;
        cmd.BOOLEAN("v_form_pictureWindow__eraseFirst", "Erase first", true)
    }
    fn v_ok_pictureWindow(&self, me: DataGui, cmd: EditorCommand) { cmd.SET_BOOLEAN("v_form_pictureWindow__eraseFirst", me.iB("picture_eraseFirst")) }
    fn v_do_pictureWindow(&self, me: DataGui, _: EditorCommand, v: &Valores) { me.setInstancePref("picture_eraseFirst", v.logico("v_form_pictureWindow__eraseFirst")) }
    fn v_form_pictureMargins(&self, _: DataGui, cmd: EditorCommand) -> R<()> {
        cmd.COMMENT("Margins:")?;
        cmd.OPTIONMENU_ENUM(&kDataGui_writeNameAtTop::E, "v_form_pictureMargins__writeNameAtTop", "Write name at top", kDataGui_writeNameAtTop::E.omision)
    }
    fn v_ok_pictureMargins(&self, me: DataGui, cmd: EditorCommand) { cmd.SET_ENUM("v_form_pictureMargins__writeNameAtTop", &kDataGui_writeNameAtTop::E, me.cE("picture_writeNameAtTop")) }
    fn v_do_pictureMargins(&self, me: DataGui, _: EditorCommand, v: &Valores) { me.setClassPref("picture_writeNameAtTop", v.opcion("v_form_pictureMargins__writeNameAtTop")) }
    // Lo que solo existe en las clases hijas: su valor de fábrica está aquí, porque todas acaban preguntando a esta.
    fn v_dataToSaveForUndo(&self, me: DataGui) -> Option<Box<dyn Data>> { me.data().si().then(|| me.data().data_copy()) }
    fn v_restoreDataFromUndo(&self, me: DataGui, savedData: &mut Box<dyn Data>) {
        if let Some(o) = me.obj() { std::mem::swap(&mut *o.borrow_mut(), savedData) }
        else if let (true, Some(x)) = (me.data().es::<praat_objetos::clases::TextGrid>(), savedData.as_any_mut().downcast_mut()) { std::mem::swap(&mut *me.data().como::<praat_objetos::clases::TextGrid>(), x) }
    }
    fn v_goAway(&self, me: DataGui) { forget(me.como::<structEditor>()) }
    fn v_canFullScreen(&self, _: DataGui) -> bool { false }
    fn v_scriptable(&self, _: DataGui) -> bool { true }
    fn v_hasMenuBar(&self, _: DataGui) -> bool { true }
    fn v_canReportSettings(&self, _: DataGui) -> bool { true }
    fn v_hasEditMenu(&self, _: DataGui) -> bool { true }
    fn v_hasPlayMenu(&self, _: DataGui) -> bool { false }
    fn v_hasHelpMenu(&self, _: DataGui) -> bool { true }
    fn v_createChildren(&self, _: DataGui) {}
    fn v1_dataChanged(&self, _: DataGui, _: Editor) {}
    fn v_distributeAreas(&self, _: DataGui) {}
    fn v_draw(&self, _: DataGui) {}
    fn v_windowChanged(&self, _: DataGui) {}
    fn v_hasSelectionViewer(&self, _: DataGui) -> bool { false }
    fn v_drawSelectionViewer(&self, _: DataGui) {}
    fn v_drawRealTimeSelectionViewer(&self, _: DataGui, _: f64) {}
    fn v_domainName(&self, _: DataGui) -> &'static str { "time" }
    fn v_selectionViewerName(&self, _: DataGui) -> &'static str { "selection viewer" }
    fn v_format_domain(&self, _: DataGui) -> &'static str { "Time" }
    fn v_format_short(&self, _: DataGui) -> &'static str { "%.3f" }
    fn v_format_long(&self, _: DataGui) -> &'static str { "%f" }
    fn v_format_units_long(&self, _: DataGui) -> &'static str { "seconds" }
    fn v_format_units_short(&self, _: DataGui) -> &'static str { "s" }
    fn v_format_totalDuration(&self, _: DataGui) -> &'static str { "Total duration %f seconds" }
    fn v_format_window(&self, _: DataGui) -> &'static str { "Visible part %f seconds" }
    fn v_format_selection(&self, _: DataGui) -> &'static str { "%f (%.3f / s)" }
    fn v_fixedPrecision_long(&self, _: DataGui) -> i64 { 6 }
    fn v_hasText(&self, _: DataGui) -> bool { false }
    fn v_play(&self, _: DataGui, _: f64, _: f64) -> R<()> { Ok(()) }
    fn v_mouseInWideDataView(&self, _: DataGui, _: &GuiDrawingArea_MouseEvent, _: f64, _: f64) -> R<bool> { Ok(false) }
    fn v_clickSelectionViewer(&self, _: DataGui, _: f64, _: f64) {}
    fn v_playCallback(&self, _: DataGui, _: i32, _: f64, _: f64, _: f64) -> i32 { 1 }
    fn v_updateText(&self, _: DataGui) {}
    fn v_drawLegends(&self, _: DataGui) {}
    fn v_invalidateAllDerivedDataCaches(&self, _: DataGui) {}
    fn v_computeAuxiliaryData(&self, _: DataGui) {}
    fn v_specializedHighlightBackground(&self, _: DataGui) {}
    fn v_drawInside(&self, _: DataGui) {}
    fn v_form_pictureSelection(&self, _: DataGui, _: EditorCommand) -> R<()> { Ok(()) }
    fn v_ok_pictureSelection(&self, _: DataGui, _: EditorCommand) {}
    fn v_do_pictureSelection(&self, _: DataGui, _: EditorCommand, _: &Valores) {}
    fn v_mouse(&self, _: DataGui, _: &GuiDrawingArea_MouseEvent, _: f64, _: f64) -> R<bool> { Ok(false) }
    fn maximumInitialLengthOfWindow(&self, _: DataGui) -> f64 { undefined }
    fn v_getChannelName(&self, _: DataGui, _: i64) -> Option<String> { None }
    fn v_draw_analysis(&self, _: DataGui) {}
    fn v_draw_analysis_pulses(&self, _: DataGui) {}
    fn v_draw_analysis_formants(&self, _: DataGui) {}
    fn v_hasSpectrogram(&self, _: DataGui) -> bool { true }
    fn v_hasPitch(&self, _: DataGui) -> bool { true }
    fn v_hasIntensity(&self, _: DataGui) -> bool { true }
    fn v_hasFormants(&self, _: DataGui) -> bool { true }
    fn v_hasPulses(&self, _: DataGui) -> bool { true }
    fn v_reset_analysis(&self, _: DataGui) {}
    fn v_createMenuItems_formant(&self, _: DataGui, _: EditorMenu) {}
    fn v_spectrogramInfo(&self, _: DataGui) {}
    fn v_pitchInfo(&self, _: DataGui) {}
    fn v_intensityInfo(&self, _: DataGui) {}
    fn v_formantsInfo(&self, _: DataGui) {}
    fn v_pulsesInfo(&self, _: DataGui) {}
}
