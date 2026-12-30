// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/FunctionArea.h y foned/FunctionArea.cpp: una de las zonas en que se reparte la ventana de un FunctionEditor.
//! Copyright (C) 1992-2005,2007-2012,2015-2018,2020-2022,2026 Paul Boersma (FunctionArea.h), 2022 Paul Boersma (FunctionArea.cpp).
use crate::*;

editor! { structFunctionArea as FunctionArea : structDataGui => structDataGui ; {
    _optionalFunctionCopy: Option<Obj> = None, isClickAnchor: bool = false, _ymin_fraction: f64 = 0.0, _ymax_fraction: f64 = 0.0,
} }
impl structFunctionArea {
    pub fn functionEditor(&self) -> FunctionEditor { self.boss().como() }
    pub fn startWindow(&self) -> f64 { self.functionEditor().startWindow }
    pub fn endWindow(&self) -> f64 { self.functionEditor().endWindow }
    pub fn startSelection(&self) -> f64 { self.functionEditor().startSelection }
    pub fn endSelection(&self) -> f64 { self.functionEditor().endSelection }
    pub fn tmin(&self) -> f64 { self.functionEditor().tmin }
    pub fn tmax(&self) -> f64 { self.functionEditor().tmax }
    pub fn graphics(&self) -> GraphicsScreen { self.functionEditor().graphics }
    pub fn functionHasBeenCopied(&self) -> bool { self._optionalFunctionCopy.is_some() }
    pub fn setGlobalYRange_fraction(&mut self, ymin_fraction: f64, ymax_fraction: f64) { self._ymin_fraction = ymin_fraction; self._ymax_fraction = ymax_fraction }
    pub fn setSelection(&self, mut startSelection: f64, mut endSelection: f64) {
        Melder_sort!(startSelection, endSelection);
        let mut e = self.functionEditor();
        e.startSelection = startSelection;
        e.endSelection = endSelection;
    }
    pub fn y_fraction_globalIsInside(&self, globalY_fraction: f64) -> bool { let y_pxlt = self.globalY_fraction_to_pxlt(globalY_fraction); y_pxlt >= self.bottom_pxlt() && y_pxlt < self.top_pxlt() }
    pub fn y_fraction_globalToLocal(&self, globalY_fraction: f64) -> f64 { (self.globalY_fraction_to_pxlt(globalY_fraction) - self.bottom_pxlt()) / (self.top_pxlt() - self.bottom_pxlt()) }
    pub fn functionViewerLeft_WC(&self) -> f64 { self.functionEditor().functionViewerLeft_WC() }
    pub fn functionViewerRight_WC(&self) -> f64 { self.functionEditor().functionViewerRight_WC() }
    fn globalY_fraction_to_pxlt(&self, globalY_fraction: f64) -> f64 { let e = self.functionEditor(); e.dataBottom_pxlt() + globalY_fraction * (e.dataTop_pxlt() - e.dataBottom_pxlt()) }
    pub fn left_pxlt(&self) -> f64 { self.functionEditor().dataLeft_pxlt() }
    pub fn right_pxlt(&self) -> f64 { self.functionEditor().dataRight_pxlt() }
    pub fn bottom_pxlt(&self) -> f64 { self.globalY_fraction_to_pxlt(self._ymin_fraction) }
    /// Arriba quedan 23 de margen para la leyenda.
    pub fn top_pxlt(&self) -> f64 { self.globalY_fraction_to_pxlt(self._ymax_fraction) - 23.0 }
}
pub fn FunctionArea_init(me: impl Into<FunctionArea>, editable: bool, optionalFunctionToCopy: Option<&dyn Data>, boss: impl Into<Editor>) {
    let mut me: FunctionArea = me.into();
    DataGui_init(me, None, editable, boss);
    me._optionalFunctionCopy = optionalFunctionToCopy.map(|x| Obj::new(x.data_copy().into()));
}
impl FunctionArea {
    pub fn invalidateAllDerivedDataCaches(self) { self.v_invalidateAllDerivedDataCaches() }
}
/// FunctionArea::functionChanged, también para las clases hijas.
pub trait FuncionCambiada: Into<FunctionArea> {
    fn functionChanged(self, newFunction: Daata) {
        let mut me: FunctionArea = self.into();
        match me._optionalFunctionCopy.clone() { Some(c) => me.setObj(Some(c)), None => me.setData(newFunction) }
        me.v_invalidateAllDerivedDataCaches();
        me.v_computeAuxiliaryData();
    }
}
impl<T: Into<FunctionArea>> FuncionCambiada for T {}
pub fn FunctionArea_setViewport(me: impl Into<FunctionArea>) { let me: FunctionArea = me.into(); Graphics_setViewport(me.graphics(), me.left_pxlt(), me.right_pxlt(), me.bottom_pxlt(), me.top_pxlt()) }
pub fn FunctionArea_drawOne(me: impl Into<FunctionArea>) { let me: FunctionArea = me.into(); FunctionArea_prepareCanvas(me); FunctionArea_drawInside(me) }
pub fn FunctionArea_drawTwo(me: impl Into<FunctionArea>, you: impl Into<FunctionArea>) { let me: FunctionArea = me.into(); FunctionArea_prepareCanvas(me); FunctionArea_drawInside(me); FunctionArea_drawInside(you) }
pub fn FunctionArea_prepareCanvas(me: impl Into<FunctionArea>) { let me: FunctionArea = me.into(); FunctionArea_setViewport(me); FunctionArea_drawBackground(me) }
pub fn FunctionArea_drawInside(me: impl Into<FunctionArea>) { me.into().v_drawInside() }
pub fn FunctionArea_drawBackground(me: impl Into<FunctionArea>) { let me: FunctionArea = me.into(); FunctionArea_eraseBackground(me); FunctionArea_highlightSelectionBackground(me); FunctionArea_drawFrame(me) }
fn FunctionArea_eraseBackground(me: FunctionArea) {
    let g = me.graphics();
    Graphics_setWindow(g, 0.0, 1.0, 0.0, 1.0);
    Graphics_setColour(g, DataGuiColour_AREA_BACKGROUND);
    Graphics_fillRectangle(g, 0.0, 1.0, 0.0, 1.0);
    Graphics_setColour(g, DataGuiColour_NONEDITABLE);
}
fn FunctionArea_highlightSelectionBackground(me: FunctionArea) {
    Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), 0.0, 1.0);
    me.v_specializedHighlightBackground();
    let (left, right) = (me.startSelection(), me.endSelection());
    if left < right && left < me.endWindow() && right > me.startWindow() { Graphics_highlight(me.graphics(), Melder_clippedLeft(me.startWindow(), left), Melder_clippedRight(right, me.endWindow()), 0.0, 1.0) }
}
fn FunctionArea_drawFrame(me: FunctionArea) {
    let g = me.graphics();
    Graphics_setWindow(g, 0.0, 1.0, 0.0, 1.0);
    Graphics_setLineWidth(g, if me.editable() { 2.0 } else { 1.0 });
    Graphics_setColour(g, if me.editable() { DataGuiColour_EDITABLE_FRAME } else { DataGuiColour_NONEDITABLE_FRAME });
    Graphics_rectangle(g, 0.0, 1.0, 0.0, 1.0);
    Graphics_setColour(g, DataGuiColour_NONEDITABLE);
    Graphics_setLineWidth(g, 1.0);
}
pub fn FunctionArea_save(me: impl Into<FunctionArea>, undoText: &str) { let me: FunctionArea = me.into(); Melder_assert(me.editable()); Editor_save(me.functionEditor(), undoText) }
pub fn FunctionArea_broadcastDataChanged(me: impl Into<FunctionArea>) { let me: FunctionArea = me.into(); Melder_assert(me.editable()); Editor_broadcastDataChanged(me.boss()) }
pub fn FunctionAreaMenu_addCommand(me: EditorMenu, itemTitle: &str, flags: u32, commandCallback: Option<Orden>, commandBoss: impl Into<DataGui>) -> GuiMenuItem { DataGuiMenu_addCommand(me, itemTitle, flags, commandCallback, commandBoss) }

pub const FunctionArea_legend_LINES: &str = "—";
pub const FunctionArea_legend_SPECKLES: &str = "\\s{• •}";
pub const FunctionArea_legend_LINES_SPECKLES: &str = "–●–";
pub const FunctionArea_legend_POLES: &str = "|||";
pub const FunctionArea_legend_WAVEFORM: &str = "~";
pub const FunctionArea_legend_GREYS: &str = "\\s{▒}";
pub const FunctionArea_legend_TEXTGRID: &str = "☵";

pub fn FunctionArea_drawRightMark(me: impl Into<FunctionArea>, mut yWC: f64, yWC_string: &str, units: &str, verticalAlignment: i32) {
    let me: FunctionArea = me.into();
    let text = cat!(yWC_string, units);
    let textWidth = Graphics_textWidth(me.graphics(), &text) + Graphics_dxMMtoWC(me.graphics(), 0.5);
    if verticalAlignment != Graphics_HALF { Graphics_line(me.graphics(), me.endWindow(), yWC, me.endWindow() + textWidth, yWC) }
    Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, verticalAlignment);
    if verticalAlignment == Graphics_BOTTOM { yWC -= Graphics_dyMMtoWC(me.graphics(), 0.5) }
    Graphics_text(me.graphics(), me.endWindow(), yWC, &text);
}
/// Hasta cuatro textos con su color, encima de la zona y a la derecha.
pub fn FunctionArea_drawLegend(me: impl Into<FunctionArea>, textos: &[(&str, MelderColour)]) {
    let me: FunctionArea = me.into();
    let g = me.graphics();
    let nada = ("", Melder_BLACK);
    let [c1, c2, c3, c4]: [(&str, MelderColour); 4] = std::array::from_fn(|i| textos.get(i).copied().unwrap_or(nada));
    FunctionArea_setViewport(me);
    Graphics_setWindow(g, 0.0, 1.0, me.bottom_pxlt(), me.top_pxlt());
    Graphics_setColour(g, c1.1);
    Graphics_setTextAlignment(g, Graphics_RIGHT, Graphics_BASELINE);
    let oldFontSize = Graphics_inqFontSize(g);
    let mut fontSize = oldFontSize;
    Graphics_setFont(g, kGraphics_font_TIMES);
    let vale = |s: &str| !s.is_empty();
    let separa = |si: bool| if si { "    " } else { "" };
    let separator1 = separa(vale(c1.0) && (vale(c2.0) || vale(c3.0) || vale(c4.0)));
    let separator2 = separa(vale(c2.0) && (vale(c3.0) || vale(c4.0)));
    let separator3 = separa(vale(c3.0) && vale(c4.0));
    let mide = || [c1.0, separator1, c2.0, separator2, c3.0, separator3, c4.0].map(|s| Graphics_textWidth(g, s));
    let total = |l: &[f64; 7]| l[0] + l[1] + l[2] + l[3] + l[4] + l[5] + l[6];
    let mut l = mide();
    if total(&l) > 1.0 { fontSize = (fontSize / total(&l)).floor(); Graphics_setFontSize(g, fontSize); l = mide(); }
    if total(&l) > 1.0 { fontSize -= 1.0; Graphics_setFontSize(g, fontSize); l = mide(); }
    let [_, lengthSep1, lengthText2, lengthSep2, lengthText3, lengthSep3, lengthText4] = l;
    let y = me.top_pxlt() + 2.0;
    let mut pon = |x: f64, s: &str, c: MelderColour| { Graphics_setColour(g, c); Graphics_text(g, x, y, s) };
    pon(1.0 - lengthText4 - lengthSep3 - lengthText3 - lengthSep2 - lengthText2 - lengthSep1, c1.0, c1.1);
    pon(1.0 - lengthText4 - lengthSep3 - lengthText3 - lengthSep2, c2.0, c2.1);
    pon(1.0 - lengthText4 - lengthSep3, c3.0, c3.1);
    pon(1.0, c4.0, c4.1);
    pon(1.0 - lengthText4 - lengthSep3 - lengthText3 - lengthSep2 - lengthText2, separator1, Melder_BLACK);
    pon(1.0 - lengthText4 - lengthSep3 - lengthText3, separator2, Melder_BLACK);
    pon(1.0 - lengthText4, separator3, Melder_BLACK);
    Graphics_setFont(g, kGraphics_font_HELVETICA);
    Graphics_setFontStyle(g, Graphics_NORMAL);
    Graphics_setFontSize(g, oldFontSize);
}
/// Los tiempos y las rayas de la selección en la ventana Picture.
pub fn FunctionArea_garnishPicture(me: impl Into<FunctionArea>, g: &mut praat_graficos::Graphics) {
    let me: FunctionArea = me.into();
    let (a, b, ve) = (me.startSelection(), me.endSelection(), |x: f64| x >= me.startWindow() && x <= me.endWindow());
    for (n, texto) in [("picture_drawSelectionTimes", true), ("picture_drawSelectionHairs", false)] {
        if me.cB(n) {
            if ve(a) { g.Graphics_markTop(a, texto, texto, !texto, None) }
            if b != a && ve(b) { g.Graphics_markTop(b, texto, texto, !texto, None) }
        }
    }
}

pub struct claseFunctionArea; pub const cFunctionArea: claseFunctionArea = claseFunctionArea;
impl Clase for claseFunctionArea {
    fn nombre(&self) -> &'static str { "FunctionArea" }
    fn madre(&self) -> &'static dyn Clase { &cDataGui }
    fn v_mouse(&self, dg: DataGui, event: &GuiDrawingArea_MouseEvent, x_world: f64, _: f64) -> R<bool> { let me: FunctionArea = dg.como(); Ok(FunctionEditor_defaultMouseInWideDataView(me.functionEditor(), event, x_world)) }
    fn v_form_pictureSelection(&self, dg: DataGui, cmd: EditorCommand) -> R<()> { let mut me: FunctionArea = dg.como();
        cmd.BOOLEAN("v_form_pictureSelection__drawSelectionTimes", "Draw selection times", true)?;
        cmd.BOOLEAN("v_form_pictureSelection__drawSelectionHairs", "Draw selection hairs", true)?;
        Ok(())
    }
    fn v_ok_pictureSelection(&self, dg: DataGui, cmd: EditorCommand) { let mut me: FunctionArea = dg.como();
            cmd.SET_BOOLEAN("v_form_pictureSelection__drawSelectionTimes", me.cB("picture_drawSelectionTimes"));
            cmd.SET_BOOLEAN("v_form_pictureSelection__drawSelectionHairs", me.cB("picture_drawSelectionHairs"));
    }
    fn v_do_pictureSelection(&self, dg: DataGui, cmd: EditorCommand, v: &Valores) { let mut me: FunctionArea = dg.como();
        me.setClassPref("picture_drawSelectionTimes", v.logico("v_form_pictureSelection__drawSelectionTimes"));
        me.setClassPref("picture_drawSelectionHairs", v.logico("v_form_pictureSelection__drawSelectionHairs"));
    }
}
