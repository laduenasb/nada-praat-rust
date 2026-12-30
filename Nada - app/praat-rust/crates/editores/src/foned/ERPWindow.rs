// SPDX-License-Identifier: GPL-3.0-or-later
//! EEG/ERPWindow y EEG/ERPArea (.h y .cpp): la ventana de un ERP, con sus canales y su reparto por la cabeza.
//! Traducido de Praat 7.0.04 (Paul Boersma); el aviso de derechos completo está en el original.
use crate::*;
use praat_melder::Context;
use praat_objetos::clases::ERP;

editor! { structERPWindow as ERPWindow : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structERPWindow { pub fn erpArea(&self) -> SoundArea { self.functionAreas[1].como() } }
pub struct claseERPArea; pub const cERPArea: claseERPArea = claseERPArea;
impl Clase for claseERPArea {
    fn nombre(&self) -> &'static str { "ERPArea" }
    fn madre(&self) -> &'static dyn Clase { &cSoundArea }
    fn v_getChannelName(&self, dg: DataGui, channelNumber: i64) -> Option<String> {
        let erp: Yo<ERP> = dg.como::<structSoundArea>().data().como();
        erp.channelNames.get(channelNumber as usize - 1).cloned().flatten()
    }
}
pub fn ERPWindow_create(title: &str, erp: Obj) -> R<ERPWindow> {
    let mut me = ERPWindow::nuevo(Default::default());
    me.classInfo = &cERPWindow;
    me.functionAreas[1] = SoundArea_create_de(&cERPArea, structSoundArea::default(), true, None, me).into();
    FunctionEditor_init(me, title, erp).context(|| "ERP window not created.".into())?;
    Ok(me)
}
pub struct claseERPWindow; pub const cERPWindow: claseERPWindow = claseERPWindow;
impl Clase for claseERPWindow {
    fn nombre(&self) -> &'static str { "ERPWindow" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        cFunctionEditor.v1_dataChanged(dg, sender);
        let me: ERPWindow = dg.como();
        me.erpArea().functionChanged(me.data())
    }
    fn v_distributeAreas(&self, dg: DataGui) { dg.como::<structERPWindow>().erpArea().setGlobalYRange_fraction(0.0, 1.0) }
    fn v_hasSelectionViewer(&self, _: DataGui) -> bool { true }
    fn v_drawSelectionViewer(&self, dg: DataGui) {
        let me: ERPWindow = dg.como();
        let (g, area) = (me.graphics, me.erpArea());
        Graphics_setWindow(g, -1.1, 1.1, -1.01, 1.19);
        Graphics_setColour(g, DataGuiColour_WINDOW_BACKGROUND);
        Graphics_fillRectangle(g, -1.1, 1.1, -1.01, 1.19);
        Graphics_setColour(g, Melder_BLACK);
        let erp: Yo<ERP> = me.data().como();
        let escala = |minimum: f64, maximum: f64| match area.iE("scalingStrategy") {
            kSoundArea_scalingStrategy::FIXED_RANGE => (area.iR("scaling_minimum"), area.iR("scaling_maximum")),
            kSoundArea_scalingStrategy::FIXED_HEIGHT => {
                let (mean, alto) = (0.5 * (minimum + maximum), area.iR("scaling_height"));
                ((-0.5f64).mul_add(alto, mean), 0.5f64.mul_add(alto, mean))
            }
            _ => { let absoluteExtremum = if -minimum < maximum { maximum } else { -minimum }; (-absoluteExtremum, absoluteExtremum) }
        };
        let colores = praat_objetos::enums::kGraphics_colourScale(me.iE("scalp_colourScale"));
        if let Err(e) = con_graficos(g, |g| praat_graficos::eeg::ERP_drawSelectionViewer(&erp, g, me.startSelection, me.endSelection, colores, escala)) { Melder_flushError(&e, "") }
    }
    fn v_prefs_addFields(&self, _: DataGui, cmd: EditorCommand) -> R<()> { cmd.OPTIONMENU_ENUM(&kGraphics_colourScale::E, "scalpColourSpace", "Scalp colour space", kGraphics_colourScale::BLUE_TO_RED) }
    fn v_prefs_setValues(&self, dg: DataGui, cmd: EditorCommand) { let me: ERPWindow = dg.como(); cmd.SET_ENUM("scalpColourSpace", &kGraphics_colourScale::E, me.iE("scalp_colourScale")) }
    fn v_prefs_getValues(&self, dg: DataGui, _: EditorCommand, v: &Valores) -> R<()> { let mut me: ERPWindow = dg.como(); me.setInstancePref("scalp_colourScale", v.opcion("scalpColourSpace")); Ok(()) }
}
