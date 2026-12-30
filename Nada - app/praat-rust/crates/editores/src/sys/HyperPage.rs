// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/HyperPage.h y sys/HyperPage.cpp: una ventana con una página de texto y enlaces. Cómo se compone la página está en ../manual/src/HyperPage.rs.
//! Copyright (C) 1996-2025 Paul Boersma
use crate::*;
use praat_graficos::Picture;
use praat_manual::HyperPage as pagina;
use praat_manual::HyperPage::{Cabeceras, Color, Fuente, Horizontal, HyperLink, Impresion, Vertical, PAGE_HEIGHT};
use praat_manual::ManPage_Paragraph;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Los dibujos de los trozos de guion de la página, por el número de su párrafo.
pub type DibujosDeTrozos = Rc<RefCell<HashMap<usize, Picture>>>;
editor! { structHyperPage as HyperPage : structEditor => structEditor, structDataGui ; {
    drawingArea: GuiDrawingArea = nulo(),
    verticalScrollBar: GuiScrollBar = nulo(),
    d_hasExtraRowOfTools: bool = false,
    graphics: GraphicsScreen = nulo(),
    /// El papel, mientras se imprime.
    ps: GraphicsScreen = nulo(),
    /// Dónde se va escribiendo, los enlaces y la historia.
    pagina: pagina::HyperPage = Default::default(),
    dibujos: DibujosDeTrozos = Default::default(),
    fontSizeButton_10: GuiMenuItem = nulo(), fontSizeButton_12: GuiMenuItem = nulo(), fontSizeButton_14: GuiMenuItem = nulo(), fontSizeButton_18: GuiMenuItem = nulo(), fontSizeButton_24: GuiMenuItem = nulo(),
} }
impl structHyperPage {
    /// Donde toca dibujar: la ventana o el papel.
    pub fn lienzo(&self) -> Lienzo { Lienzo { g: if self.pagina.impresion.is_some() { self.ps } else { self.graphics }, dibujos: self.dibujos.clone(), primero: std::ptr::null(), propio: None } }
}
/// Una ventana o el papel, para ../manual. `primero` es el primer párrafo de la página, para saber el número de los demás.
pub struct Lienzo { pub g: GraphicsScreen, dibujos: DibujosDeTrozos, pub primero: *const ManPage_Paragraph, propio: Option<DibujoPropio> }
/// El dibujo de HyperPage_picture, cuando no es de una página del manual.
type DibujoPropio = Rc<dyn Fn(&mut praat_graficos::Graphics) -> R<()>>;
impl Lienzo {
    fn enteras(&self) { Graphics_setViewport(self.g, 0.0, 1.0, 0.0, 1.0); Graphics_setWindow(self.g, 0.0, 1.0, 0.0, 1.0) }
}
impl pagina::Graphics for Lienzo {
    fn setFont(&mut self, fuente: Fuente) { Graphics_setFont(self.g, match fuente { Fuente::Times => kGraphics_font_TIMES, Fuente::Helvetica => kGraphics_font_HELVETICA, Fuente::Courier => kGraphics_font_COURIER }) }
    fn setFontSize(&mut self, puntos: f64) { Graphics_setFontSize(self.g, puntos) }
    fn setFontStyle(&mut self, estilo: i32) { Graphics_setFontStyle(self.g, estilo) }
    fn setWrapWidth(&mut self, ancho: f64) { Graphics_setWrapWidth(self.g, ancho) }
    fn setSecondIndent(&mut self, sangria: f64) { Graphics_setSecondIndent(self.g, sangria) }
    fn setTextAlignment(&mut self, h: Horizontal, v: Vertical) {
        Graphics_setTextAlignment(self.g, match h { Horizontal::LEFT => Graphics_LEFT, Horizontal::CENTRE => Graphics_CENTRE, Horizontal::RIGHT => Graphics_RIGHT }, match v { Vertical::BOTTOM => Graphics_BOTTOM, Vertical::TOP => Graphics_TOP })
    }
    fn setColour(&mut self, color: Color) { Graphics_setColour(self.g, match color { Color::Black => Melder_BLACK, Color::Red => Melder_RED, Color::Magenta => Melder_MAGENTA }) }
    fn setLineWidth(&mut self, ancho: f64) { Graphics_setLineWidth(self.g, ancho) }
    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) { Graphics_line(self.g, x1, y1, x2, y2) }
    fn text(&mut self, x: f64, y: f64, texto: &str) -> Vec<HyperLink> {
        Graphics_text(self.g, x, y, texto);
        Graphics_getLinks().into_iter().map(|l| HyperLink { name: l.name, x1DC: l.x1, x2DC: l.x2, y1DC: l.y1, y2DC: l.y2 }).collect()
    }
    fn inqTextY(&self) -> f64 { Graphics_inqTextY(self.g) }
    fn clearWs(&mut self) { Graphics_clearWs(self.g) }
    fn nextSheetOfPaper(&mut self) { Printer_nextPage() }
    fn picture(&mut self, par: &ManPage_Paragraph, d: [f64; 4]) -> R<()> {
        Graphics_setViewport(self.g, d[0], d[1], d[2], d[3]);
        let r = if let Some(f) = &self.propio { con_graficos(self.g, |g| f(g)) } else { match &par.draw { Some(n) => con_graficos(self.g, |g| praat_ordenes::figuras::dibuja(n, g)), None => Ok(()) } };
        self.enteras();
        r
    }
    /// En C++ se imprime el sitio vacío («BUG: implement»).
    fn script(&mut self, par: &ManPage_Paragraph, d: [f64; 4], imprimiendo: bool) -> R<()> {
        if imprimiendo { return Ok(()); }
        let mut g = self.g;
        let ipar = (par as *const ManPage_Paragraph as usize).wrapping_sub(self.primero as usize) / std::mem::size_of::<ManPage_Paragraph>();
        let (viewportOld, windowOld) = (Graphics_inqWsViewport(g), Graphics_inqWsWindow(g));
        Graphics_setViewport(g, d[0], d[1], d[2], d[3]);
        Graphics_setWindow(g, 0.0, 1.0, 0.0, 1.0);
        let ((x1DC, y2DC), (x2DC, y1DC)) = (Graphics_WCtoDC(g, 0.0, 0.0), Graphics_WCtoDC(g, 1.0, 1.0));
        Graphics_resetWsViewport(g, x1DC, x2DC, y1DC, y2DC);
        Graphics_setWsWindow(g, 0.0, par.width, 0.0, par.height);
        Graphics_setViewport(g, 0.0, par.width, 0.0, par.height);
        if let Some(p) = self.dibujos.borrow().get(&ipar) {
            let antes = (g.dollarSignIsCode, g.backquoteIsVerbatim, g.atSignIsLink);
            (g.dollarSignIsCode, g.backquoteIsVerbatim, g.atSignIsLink) = (false, false, false);
            let cinta = Graphics_create(g.resolution);
            anade_grabacion(cinta, &p.graphics);
            Graphics_play(cinta, g);
            cinta.borra();
            // Solo se vuelven a poner los que estaban puestos, como en C++.
            if antes.0 { g.dollarSignIsCode = true }
            if antes.1 { g.backquoteIsVerbatim = true }
            if antes.2 { g.atSignIsLink = true }
        }
        Graphics_setLineType(g, Graphics_DRAWN);
        Graphics_setLineWidth(g, 1.0);
        Graphics_setArrowSize(g, 1.0);
        Graphics_setSpeckleSize(g, 1.0);
        Graphics_setColour(g, Melder_BLACK);
        let ([a, b, c, d], [e, f, h, i]) = (viewportOld, windowOld);
        Graphics_resetWsViewport(g, a, b, c, d);
        Graphics_setWsWindow(g, e, f, h, i);
        self.enteras();
        Ok(())
    }
}
/// La letra de la página es la de las preferencias de la ventana.
fn letra(mut me: HyperPage) {
    me.pagina.font = if me.iE("font") == kGraphics_font_HELVETICA { Fuente::Helvetica } else { Fuente::Times };
    me.pagina.fontSize = me.iR("fontSize");
}
fn print(mut me: HyperPage, graphics: GraphicsScreen) {
    me.ps = graphics;
    Graphics_setDollarSignIsCode(graphics, true); // for manuals
    Graphics_setBackquoteIsVerbatim(graphics, true); // for notebooks
    Graphics_setAtSignIsLink(graphics, true);
    letra(me);
    let mut g = me.lienzo();
    me.pagina.HyperPage_initSheetOfPaper(&mut g);
    me.v_draw();
}
/// Los datos de la hoja que han puesto en el formulario de imprimir. PAPER_BOTTOM es 13 - el alto del papel.
pub fn hoja(v: &Valores, nombres: [&str; 6], mirror: &str, pagina: &str) -> Impresion {
    let [a, b, c, d, e, f] = nombres.map(|n| v.texto(n));
    let papel = thePrinter.get();
    Impresion { header: Cabeceras { inside: a, middle: b, outside: c }, footer: Cabeceras { inside: d, middle: e, outside: f }, mirror: v.logico(mirror), d_printingPageNumber: v.entero(pagina), paperBottom: 13.0 - papel.paperHeight as f64 / papel.resolution as f64 }
}
/// Printer_print (print, me)
pub fn imprime(me: HyperPage, i: Impresion, dibuja: impl FnOnce(HyperPage, GraphicsScreen)) -> R<()> {
    let numero = std::rc::Rc::new(std::cell::Cell::new(i.d_printingPageNumber));
    let n = numero.clone();
    let r = Printer_print(move |g| {
        let mut me = me;
        let papel = thePrinter.get(); // la impresora se acaba de elegir
        me.pagina.impresion = Some(Impresion { paperBottom: 13.0 - papel.paperHeight as f64 / papel.resolution as f64, ..i });
        dibuja(me, g);
        if let Some(i) = me.pagina.impresion.take() { n.set(i.d_printingPageNumber) }
        me.ps = nulo();
    });
    ULTIMA_HOJA.set(numero.get());
    r
}
thread_local! {
    /// d_printingPageNumber: se queda en la última página impresa, y la próxima vez se propone la siguiente. En C++ es de cada ventana.
    pub static ULTIMA_HOJA: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}

fn gui_drawingarea_cb_expose(mut me: HyperPage) {
    if me.graphics.nulo() { return; } // could be the case in the very beginning
    letra(me);
    let mut g = me.lienzo();
    me.pagina.empieza(&mut g);
    me.v_draw();
}
fn gui_drawingarea_cb_mouse(mut me: HyperPage, event: &GuiDrawingArea_MouseEvent) {
    if !event.isClick() || me.graphics.nulo() { return; }
    let Some(l) = me.pagina.enlaceEn(event.x as f64, event.y as f64).map(|l| l.name.clone()) else { return };
    let actual = me.pagina.optionalCurrentPageTitle.clone();
    me.pagina.saveHistory(actual.as_deref());
    if let Err(e) = HyperPage_goToPage(me, &l) { Melder_flushError(&e, "") }
}
fn menu_cb_postScriptSettings(_: HyperPage, _: EditorCommand, _: Envio) -> R<()> { praat_llama(false, "GRAPHICS_PostScript_settings", "PostScript settings...", false) }
fn menu_cb_print(me: HyperPage, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Print", None)? {
        cmd.SENTENCE("insideHeader", "Left or inside header", "")?;
        cmd.SENTENCE("middleHeader", "Middle header", "")?;
        cmd.TEXTFIELD("outsideHeader", "Right or outside header", "", 2)?;
        cmd.SENTENCE("insideFooter", "Left or inside footer", "")?;
        cmd.SENTENCE("middleFooter", "Middle footer", "")?;
        cmd.SENTENCE("outsideFooter", "Right or outside footer", "")?;
        cmd.BOOLEAN("mirror", "Mirror even/odd headers", true)?;
        cmd.INTEGER("d_printingPageNumber", "First page number", "0 (= no page numbers)")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        me.v_defaultHeaders(cmd);
        if ULTIMA_HOJA.get() != 0 { cmd.SET_INTEGER("d_printingPageNumber", ULTIMA_HOJA.get() + 1) }
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    imprime(me, hoja(&v, ["insideHeader", "middleHeader", "outsideHeader", "insideFooter", "middleFooter", "outsideFooter"], "mirror", "d_printingPageNumber"), print)
}
fn menu_cb_font(me: HyperPage, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Font", None)? {
        cmd.CHOICE("font", "Font", 1)?;
        cmd.OPTION("Times");
        cmd.OPTION("Helvetica");
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_OPTION("font", match me.iE("font") { kGraphics_font_HELVETICA => 2, kGraphics_font_PALATINO => 3, _ => 1 });
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    me.setInstancePref("font", if v.opcion("font") == 1 { kGraphics_font_TIMES } else { kGraphics_font_HELVETICA });
    Editor_dataChanged(me, Editor::from(me));
    if me.graphics.si() { Graphics_updateWs(me.graphics) }
    Ok(())
}
fn updateSizeMenu(me: HyperPage) {
    for (b, n) in [(me.fontSizeButton_10, 10.0), (me.fontSizeButton_12, 12.0), (me.fontSizeButton_14, 14.0), (me.fontSizeButton_18, 18.0), (me.fontSizeButton_24, 24.0)] { GuiMenuItem_check(b, me.iR("fontSize") == n) }
}
fn setFontSize(me: HyperPage, fontSize: f64) -> R<()> {
    me.setInstancePref("fontSize", fontSize);
    Editor_dataChanged(me, Editor::from(me));
    updateSizeMenu(me);
    if me.graphics.si() { Graphics_updateWs(me.graphics) }
    Ok(())
}
fn menu_cb_10(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> { setFontSize(me, 10.0) }
fn menu_cb_12(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> { setFontSize(me, 12.0) }
fn menu_cb_14(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> { setFontSize(me, 14.0) }
fn menu_cb_18(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> { setFontSize(me, 18.0) }
fn menu_cb_24(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> { setFontSize(me, 24.0) }
fn menu_cb_fontSize(me: HyperPage, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Font size", None)? {
        cmd.POSITIVE("fontSize", "Font size (points)", me.dS("fontSize"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("fontSize", me.iR("fontSize"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    setFontSize(me, v.real("fontSize"))
}
fn menu_cb_searchForPage(me: HyperPage, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Search for page", None)? {
        cmd.TEXTFIELD("page", "Page", "a", 2)?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    HyperPage_goToPage(me, &v.texto("page"))
}

// La barra va en quintos de pulgada: de 0 a PAGE_HEIGHT * 5, con 25 a la vista.
fn a_la_altura(mut me: HyperPage, value: f64) {
    if value != me.pagina.top {
        me.pagina.top = value;
        updateVerticalScrollBar(me);
        Graphics_updateWs(me.graphics)
    }
}
/// This has to be called after changing `my top`.
fn updateVerticalScrollBar(me: HyperPage) { GuiScrollBar_set(me.verticalScrollBar, undefined, undefined, me.pagina.top, 25.0, 1.0, 24.0) }
fn menu_cb_pageUp(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> {
    if me.verticalScrollBar.si() { a_la_altura(me, Melder_clippedLeft(0.0, GuiScrollBar_getValue(me.verticalScrollBar) - 24.0)) }
    Ok(())
}
fn menu_cb_pageDown(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> {
    if me.verticalScrollBar.si() { a_la_altura(me, Melder_clippedRight(GuiScrollBar_getValue(me.verticalScrollBar) + 24.0, PAGE_HEIGHT * 5.0 - 25.0)) }
    Ok(())
}
/// Lo que tienen en común do_back y do_forth. Praat no guarda por dónde iba (`history. top` es siempre 0).
fn historia(mut me: HyperPage, p: usize) -> R<()> {
    me.pagina.historyPointer = p;
    let pageTitle = me.pagina.history[p].clone();
    if me.v_goToPage(pageTitle.as_deref())? != 0 {
        me.pagina.top = 0.0;
        updateVerticalScrollBar(me);
        HyperPage_clear(me)
    }
    Ok(())
}
fn do_back(me: HyperPage) -> R<()> { match me.pagina.historyPointer { 0 => Ok(()), p => historia(me, p - 1) } }
fn do_forth(me: HyperPage) -> R<()> {
    let p = me.pagina.historyPointer;
    if p >= 19 || me.pagina.history[p + 1].is_none() { Ok(()) } else { historia(me, p + 1) }
}
fn previousPage(me: HyperPage) -> R<()> { let n = me.v_getCurrentPageNumber(); HyperPage_goToPage_number(me, if n > 1 { n - 1 } else { me.v_getNumberOfPages() }) }
fn nextPage(me: HyperPage) -> R<()> { let n = me.v_getCurrentPageNumber(); HyperPage_goToPage_number(me, if n < me.v_getNumberOfPages() { n + 1 } else { 1 }) }
fn menu_cb_back(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> { do_back(me) }
fn menu_cb_forth(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> { do_forth(me) }
fn menu_cb_previousPage(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> { previousPage(me) }
fn menu_cb_nextPage(me: HyperPage, _: EditorCommand, _: Envio) -> R<()> { nextPage(me) }

fn gui_drawingarea_cb_resize(mut me: HyperPage, width: i32, height: i32) {
    if me.graphics.nulo() { return; }
    let resolution = Gui_getResolution() as f64;
    Graphics_setWsViewport(me.graphics, 0, width as i64, 0, height as i64);
    me.pagina.rightMargin = width as f64 / resolution;
    Graphics_setWsWindow(me.graphics, 0.0, me.pagina.rightMargin, PAGE_HEIGHT - height as f64 / resolution, PAGE_HEIGHT);
}
pub fn HyperPage_init1(me: impl Into<HyperPage>, title: &str, data: Option<Obj>, backquoteIsVerbatim: bool) -> R<()> {
    let mut me: HyperPage = me.into();
    Editor_init(me, 0, 0, 760, 800, title, data)?;
    me.graphics = Graphics_create_xmdrawingarea(me.drawingArea);
    Graphics_setDollarSignIsCode(me.graphics, true); // for manuals
    if backquoteIsVerbatim { Graphics_setBackquoteIsVerbatim(me.graphics, true) } // for notebooks
    Graphics_setAtSignIsLink(me.graphics, true);
    Graphics_setFont(me.graphics, kGraphics_font_TIMES);
    if ![kGraphics_font_TIMES, kGraphics_font_HELVETICA].contains(&me.iE("font")) { me.setInstancePref("font", kGraphics_font_TIMES) } // ensure Unicode compatibility
    Ok(())
}
pub fn HyperPage_init2(me: impl Into<HyperPage>) {
    let me: HyperPage = me.into();
    updateSizeMenu(me);
    Graphics_updateWs(me.graphics);
    gui_drawingarea_cb_resize(me, GuiControl_getWidth(me.drawingArea), GuiControl_getHeight(me.drawingArea));
    updateVerticalScrollBar(me); // scroll to the top (my top == 0)
}
pub fn HyperPage_init(me: impl Into<HyperPage>, title: &str, data: Option<Obj>) -> R<()> {
    let me: HyperPage = me.into();
    HyperPage_init1(me, title, data, false)?;
    HyperPage_init2(me);
    Ok(())
}
pub fn HyperPage_clear(me: impl Into<HyperPage>) { let mut me: HyperPage = me.into(); me.pagina.links.clear(); Graphics_updateWs(me.graphics) }
pub fn HyperPage_goToPage(me: impl Into<HyperPage>, pageTitle: &str) -> R<()> {
    let mut me: HyperPage = me.into();
    match me.v_goToPage(Some(pageTitle))? {
        -1 => return Ok(()),
        0 => { HyperPage_clear(me); return Ok(()) }
        _ => (),
    }
    me.pagina.saveHistory(Some(pageTitle));
    me.pagina.optionalCurrentPageTitle = Some(pageTitle.into());
    me.pagina.top = 0.0;
    updateVerticalScrollBar(me);
    HyperPage_clear(me);
    Ok(())
}
pub fn HyperPage_goToPage_number(me: impl Into<HyperPage>, optionalPageNumber: i64) -> R<()> {
    let mut me: HyperPage = me.into();
    me.v_goToPage_number(optionalPageNumber)?;
    me.pagina.top = 0.0;
    updateVerticalScrollBar(me);
    HyperPage_clear(me);
    Ok(())
}
pub fn HyperPage_listItem(me: impl Into<HyperPage>, text: &str) {
    let mut me: HyperPage = me.into();
    let (font, size, mut g) = (me.pagina.font, me.pagina.fontSize, me.lienzo());
    me.pagina.HyperPage_any(&mut g, text, font, size, pagina::estilo(praat_manual::kManPage_type::LIST_ITEM).expect("estilo"))
}
pub fn HyperPage_picture(me: impl Into<HyperPage>, width_inches: f64, height_inches: f64, draw: impl Fn(&mut praat_graficos::Graphics) -> R<()> + 'static) -> R<()> {
    let mut me: HyperPage = me.into();
    let mut g = me.lienzo();
    g.propio = Some(Rc::new(draw));
    let par = ManPage_Paragraph { width: width_inches, height: height_inches, ..ManPage_Paragraph::new(praat_manual::kManPage_type::PICTURE, String::new()) };
    me.pagina.HyperPage_picture(&mut g, &par)
}
pub fn HyperPage_setEntryHint(me: impl Into<HyperPage>, hint: &str) { me.into().pagina.HyperPage_setEntryHint(hint) }

pub struct claseHyperPage; pub const cHyperPage: claseHyperPage = claseHyperPage;
impl Clase for claseHyperPage {
    fn nombre(&self) -> &'static str { "HyperPage" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v_hasEditMenu(&self, _: DataGui) -> bool { false }
    fn v_draw(&self, _: DataGui) {}
    fn v_getNumberOfPages(&self, _: DataGui) -> i64 { 0 }
    fn v_getCurrentPageNumber(&self, _: DataGui) -> i64 { 0 }
    fn v_goToPage(&self, _: DataGui, _: Option<&str>) -> R<i32> { Ok(0) }
    fn v_goToPage_number(&self, _: DataGui, _: i64) -> R<()> { Ok(()) }
    fn v_defaultHeaders(&self, _: DataGui, _: EditorCommand) {}
    fn v_hasHistory(&self, _: DataGui) -> bool { false }
    fn v_isOrdered(&self, _: DataGui) -> bool { false }
    fn v9_destroy(&self, dg: DataGui) {
        let mut me: HyperPage = dg.como();
        if me.graphics.si() { Graphics_destroy(me.graphics); me.graphics = nulo() }
        cEditor.v9_destroy(dg)
    }
    fn v1_dataChanged(&self, dg: DataGui, _: Editor) {
        let me: HyperPage = dg.como();
        let t = me.pagina.optionalCurrentPageTitle.clone();
        if let Err(e) = me.v_goToPage(t.as_deref()) { Melder_flushError(&e, "") }
        updateVerticalScrollBar(me);
        HyperPage_clear(me)
    }
    fn v_createMenus(&self, dg: DataGui) {
        let mut me: HyperPage = dg.como();
        cEditor.v_createMenus(dg);
        let yo = me;
        let pon = move |menu: &str, titulo: &str, flags: u32, f: Option<Orden>| Editor_addCommand(yo, menu, titulo, flags, f).expect("menú");
        pon("File", "PostScript settings...", GuiMenu_HIDDEN, cb!(menu_cb_postScriptSettings));
        pon("File", "Print page...", GuiMenu_HIDDEN, cb!(menu_cb_print));
        pon("File", "-- close --", GuiMenu_HIDDEN, None);
        if me.v_hasHistory() {
            Editor_addMenu(me, "Go to", 0);
            pon("Go to", "Back", GuiMenu_COMMAND | GuiMenu_LEFT_ARROW, cb!(menu_cb_back));
            pon("Go to", "Forward", GuiMenu_COMMAND | GuiMenu_RIGHT_ARROW, cb!(menu_cb_forth));
            pon("Go to", "-- browse --", 0, None);
            pon("Go to", "Previous page", GuiMenu_COMMAND | GuiMenu_SHIFT | GuiMenu_LEFT_ARROW, cb!(menu_cb_previousPage));
            pon("Go to", "Next page", GuiMenu_COMMAND | GuiMenu_SHIFT | GuiMenu_RIGHT_ARROW, cb!(menu_cb_nextPage));
            pon("Go to", "-- page --", 0, None);
            pon("Go to", "Page up", GuiMenu_PAGE_UP, cb!(menu_cb_pageUp));
            pon("Go to", "Page down", GuiMenu_PAGE_DOWN, cb!(menu_cb_pageDown));
            pon("Go to", "-- page --", 0, None);
            pon("Go to", "Search for page...", 0, cb!(menu_cb_searchForPage));
        }
        Editor_addMenu(me, "Font", 0);
        pon("Font", "Font size...", 0, cb!(menu_cb_fontSize));
        me.fontSizeButton_10 = pon("Font", "10", GuiMenu_CHECKBUTTON, cb!(menu_cb_10));
        me.fontSizeButton_12 = pon("Font", "12", GuiMenu_CHECKBUTTON, cb!(menu_cb_12));
        me.fontSizeButton_14 = pon("Font", "14", GuiMenu_CHECKBUTTON, cb!(menu_cb_14));
        me.fontSizeButton_18 = pon("Font", "18", GuiMenu_CHECKBUTTON, cb!(menu_cb_18));
        me.fontSizeButton_24 = pon("Font", "24", GuiMenu_CHECKBUTTON, cb!(menu_cb_24));
        pon("Font", "-- font --", 0, None);
        pon("Font", "Font...", 0, cb!(menu_cb_font));
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: HyperPage = dg.como();
        let height = Machine_getTextHeight();
        let y = Machine_getMenuBarBottom() + 4;
        let boton = |x1: i32, x2: i32, t: &str, f: fn(HyperPage) -> R<()>| { GuiButton_createShown(me.windowForm, x1, x2, y, y + height, t, cb(move |_| f(me)), 0); };
        if me.v_hasHistory() {
            boton(4, 48, "<", do_back);
            boton(54, 98, ">", do_forth);
        }
        if me.v_isOrdered() {
            boton(174, 218, "< 1", previousPage);
            boton(224, 268, "1 >", nextPage);
        }
        me.verticalScrollBar = GuiScrollBar_createShown(me.windowForm, -Machine_getScrollBarWidth(), 0,
            Machine_getMenuBarBottom() + if me.d_hasExtraRowOfTools { 2 * height + 19 } else { height + 12 }, -Machine_getScrollBarWidth(),
            [0.0, PAGE_HEIGHT * 5.0, 0.0, 25.0, 1.0, 24.0], cb(move |e: GuiScrollBarEvent| { a_la_altura(me, GuiScrollBar_getValue(e.scrollBar)); Ok(()) }), 0);
        me.drawingArea = GuiDrawingArea_createShown(me.windowForm, 0, -Machine_getScrollBarWidth(),
            y + if me.d_hasExtraRowOfTools { 2 * height + 16 } else { height + 9 }, -Machine_getScrollBarWidth(),
            Avisos {
                expose: cb(move |_| { gui_drawingarea_cb_expose(me); Ok(()) }),
                mouse: cb(move |e| { gui_drawingarea_cb_mouse(me, &e); Ok(()) }), key: None, zoom: None,
                resize: cb(move |e: GuiDrawingArea_ResizeEvent| { gui_drawingarea_cb_resize(me, e.width, e.height); Ok(()) }),
            }, GuiDrawingArea_BORDER);
        GuiDrawingArea_setSwipable(me.drawingArea, nulo(), me.verticalScrollBar);
    }
}
