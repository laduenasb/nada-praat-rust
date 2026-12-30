// SPDX-License-Identifier: GPL-3.0-or-later
//! EEG/EEGWindow, EEG/EEGArea y EEG/EEGAnalysisArea (.h y .cpp): la ventana de un EEG, con sus canales, su análisis y sus marcas.
//! Traducido de Praat 7.0.04 (Paul Boersma); el aviso de derechos completo está en el original.
use crate::*;
use praat_melder::Context;
use praat_objetos::clases::EEG;

editor! { structEEGWindow as EEGWindow : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {
    extractSelectedEEGPreserveTimesButton: GuiMenuItem = nulo(), extractSelectedEEGTimeFromZeroButton: GuiMenuItem = nulo(),
} }
impl structEEGWindow {
    pub fn eeg(&self) -> Yo<EEG> { self.data().como() }
    pub fn eegArea(&self) -> SoundArea { self.functionAreas[1].como() }
    pub fn eegAnalysisArea(&self) -> SoundAnalysisArea { self.functionAreas[2].como() }
    pub fn textGridArea(&self) -> TextGridArea { self.functionAreas[3].como() }
}
pub struct claseEEGArea; pub const cEEGArea: claseEEGArea = claseEEGArea;
impl Clase for claseEEGArea {
    fn nombre(&self) -> &'static str { "EEGArea" }
    fn madre(&self) -> &'static dyn Clase { &cSoundArea }
    /// borrowedEEG es el dato de la ventana.
    fn v_getChannelName(&self, dg: DataGui, channelNumber: i64) -> Option<String> {
        let eeg: Yo<EEG> = dg.como::<structSoundArea>().functionEditor().data().como();
        eeg.channelNames.get(channelNumber as usize - 1).cloned().flatten()
    }
}
pub struct claseEEGAnalysisArea; pub const cEEGAnalysisArea: claseEEGAnalysisArea = claseEEGAnalysisArea;
impl Clase for claseEEGAnalysisArea {
    fn nombre(&self) -> &'static str { "EEGAnalysisArea" }
    fn madre(&self) -> &'static dyn Clase { &cSoundAnalysisArea }
    fn v_hasPitch(&self, _: DataGui) -> bool { false }
    fn v_hasIntensity(&self, _: DataGui) -> bool { false }
    fn v_hasFormants(&self, _: DataGui) -> bool { false }
    fn v_hasPulses(&self, _: DataGui) -> bool { false }
}
fn extrae(me: EEGWindow, cmd: EditorCommand, preserveTimes: bool) -> R<()> {
    if me.endSelection <= me.startSelection { return throw("No selection.") }
    let result = praat_ordenes::dw::EEG_extractPart(&me.eeg(), me.startSelection, me.endSelection, preserveTimes)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
pub fn EEGWindow_create(title: &str, eeg: Obj) -> R<EEGWindow> {
    let mut me = EEGWindow::nuevo(Default::default());
    me.classInfo = &cEEGWindow;
    me.functionAreas[1] = SoundArea_create_de(&cEEGArea, structSoundArea::default(), false, None, me).into();
    me.functionAreas[2] = SoundArea_create_de(&cEEGAnalysisArea, structSoundAnalysisArea::default(), false, None, me).into();
    me.functionAreas[3] = TextGridArea_create(true, None, me).into();
    FunctionEditor_init(me, title, eeg).context(|| "EEG window not created.".into())?;
    Ok(me)
}
pub struct claseEEGWindow; pub const cEEGWindow: claseEEGWindow = claseEEGWindow;
impl Clase for claseEEGWindow {
    fn nombre(&self) -> &'static str { "EEGWindow" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v_hasText(&self, _: DataGui) -> bool { true }
    fn v_hasSelectionViewer(&self, _: DataGui) -> bool { true }
    fn v_drawSelectionViewer(&self, dg: DataGui) { TextGridArea_drawSelectionViewer(dg.como::<structEEGWindow>().textGridArea()) }
    fn v_clickSelectionViewer(&self, dg: DataGui, x_fraction: f64, y_fraction: f64) {
        if let Err(e) = TextGridArea_clickSelectionViewer(dg.como::<structEEGWindow>().textGridArea(), x_fraction, y_fraction) { Melder_flushError(&e, "") }
    }
    fn v_selectionViewerName(&self, _: DataGui) -> &'static str { "IPA chart" }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: EEGWindow = dg.como();
        // Al abrir, EEGWindow.h actualiza el texto antes de asociar la rejilla.
        // Al reemplazarla hay que renovar primero los enlaces del editor.
        let inicial = me.textGridArea().textGrid().nulo();
        if inicial { cFunctionEditor.v1_dataChanged(dg, sender); }
        let mut eeg = me.eeg();
        let sonido = eeg.sound.as_mut().map_or(Daata::default(), |x| Daata::de(&mut **x));
        let rejilla = eeg.textgrid.as_mut().map_or(Daata::default(), |x| Daata::de(&mut **x));
        me.eegArea().functionChanged(sonido);
        me.eegAnalysisArea().functionChanged(sonido);
        me.textGridArea().functionChanged(rejilla);
        if !inicial {
            let mut area = me.textGridArea();
            if area.textGrid().si() { area.selectedTier = area.selectedTier.min(area.numberOfTiers()); }
            cFunctionEditor.v1_dataChanged(dg, sender);
        }
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: EEGWindow = dg.como();
        me.eegArea().setGlobalYRange_fraction(0.65, 1.0);
        me.eegAnalysisArea().setGlobalYRange_fraction(0.35, 0.65);
        me.textGridArea().setGlobalYRange_fraction(0.0, 0.35)
    }
    fn v_draw(&self, dg: DataGui) {
        let me: EEGWindow = dg.como();
        FunctionArea_drawOne(me.eegArea());
        if me.eegAnalysisArea().hasContentToShow() {
            FunctionArea_prepareCanvas(me.eegAnalysisArea());
            me.eegAnalysisArea().v_draw_analysis()
        }
        FunctionArea_drawOne(me.textGridArea())
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cFunctionEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "EEGWindow help", '?' as u32, cb!(|_: EEGWindow, _, _| { Melder_help("EEG window"); Ok(()) }));
    }
    fn v_createMenus(&self, dg: DataGui) {
        let mut me: EEGWindow = dg.como();
        cFunctionEditor.v_createMenus(dg);
        let menu = Editor_addMenu(me, "EEG", 0);
        me.extractSelectedEEGPreserveTimesButton = EditorMenu_addCommand(menu, "Extract selected EEG (preserve times)", 0, cb!(|me: EEGWindow, cmd, _| extrae(me, cmd, true)));
        me.extractSelectedEEGTimeFromZeroButton = EditorMenu_addCommand(menu, "Extract selected EEG (time from zero)", 0, cb!(|me: EEGWindow, cmd, _| extrae(me, cmd, false)));
    }
    fn v_updateMenuItems(&self, dg: DataGui) {
        let me: EEGWindow = dg.como();
        cFunctionEditor.v_updateMenuItems(dg);
        let hay = me.endSelection > me.startSelection;
        GuiThing_setSensitive(me.extractSelectedEEGPreserveTimesButton, hay);
        GuiThing_setSensitive(me.extractSelectedEEGTimeFromZeroButton, hay)
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: EEGWindow = dg.como();
        let (tiers, onda) = (me.textGridArea(), me.eegArea());
        FunctionArea_drawLegend(tiers, &[(&cat!(FunctionArea_legend_TEXTGRID, " ##modifiable TextGrid"), DataGui_defaultForegroundColour(tiers, false))]);
        FunctionArea_drawLegend(onda, &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable EEG-internal sound"), DataGui_defaultForegroundColour(onda, false))]);
        SoundAnalysisArea_drawDefaultLegends(me.eegAnalysisArea())
    }
}
