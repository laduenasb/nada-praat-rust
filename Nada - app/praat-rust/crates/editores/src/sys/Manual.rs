// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Manual.h y sys/Manual.cpp: la ventana del manual y la de un cuaderno en marcha. Lo que no es ventana está en ../manual/src/Manual.rs. También helpProc, de sys/praat.cpp.
//! Copyright (C) 1996-2026 Paul Boersma
use crate::*;
use praat_manual::Manual::{Destino, Manual as Logica};
use praat_manual::{kManPage_type, ManPages_toHtml::*, Paginas};
use praat_melder::Context;
use praat_ordenes::manual::{guarda_html, Figuras, Trozos};
use std::cell::RefCell;
use std::rc::Rc;

pub type ManPages = Rc<RefCell<Paginas>>;
editor! { structManual as Manual : structHyperPage => structHyperPage, structEditor, structDataGui ; {
    manPages: ManPages = Default::default(),
    /// La navegación y la búsqueda; sus páginas y su HyperPage se le prestan en cada llamada.
    logica: Option<Logica> = None,
    /// Los objetos y las variables de los trozos de guion de la página.
    trozos: Option<Trozos> = None,
    searchText: GuiText = nulo(),
    recordButton: GuiButton = nulo(), playButton: GuiButton = nulo(), publishButton: GuiButton = nulo(),
} }
impl structManual {
    fn visible(&self) -> Option<usize> { self.logica.as_ref().and_then(|m| m.visiblePageNumber) }
    fn con<T>(&mut self, f: impl FnOnce(&mut Logica) -> T) -> T {
        let mut m = self.logica.take().expect("manual");
        let paginas = self.manPages.clone();
        std::mem::swap(&mut m.manPages, &mut paginas.borrow_mut());
        std::mem::swap(&mut m.hyperPage, &mut self.pagina);
        let r = f(&mut m);
        std::mem::swap(&mut m.hyperPage, &mut self.pagina);
        std::mem::swap(&mut m.manPages, &mut paginas.borrow_mut());
        self.logica = Some(m);
        r
    }
}
/// Manual_runAllChunksToCache. En C++ el error de un trozo solo sale en la página.
fn runAllChunksToCache(mut me: Manual) -> R<()> {
    let Some(i) = me.visible() else { return Ok(()) };
    if !me.manPages.borrow().pages[i].paragraphs.iter().any(|p| p.tipo == kManPage_type::SCRIPT) { return Ok(()); }
    let mut t = me.trozos.take().unwrap_or_default();
    use praat_graficos::Font;
    t.letra = (match me.iE("font") {
        kGraphics_font_HELVETICA => Font::Helvetica,
        kGraphics_font_COURIER => Font::Courier,
        kGraphics_font_PALATINO => Font::Palatino,
        _ => Font::Times,
    }, me.iR("fontSize"));
    t.pagina(&me.manPages.borrow().pages[i]);
    me.dibujos = t.dibujos.clone();
    let r = me.con(|m| { let n = m.manPages.avisos.len(); let r = m.runAllChunksToCache(Some(&mut t)); m.manPages.avisos.truncate(n); r });
    me.trozos = Some(t);
    r
}
fn menu_cb_writeOneToHtmlFile(me: Manual, cmd: EditorCommand, e: Envio) -> R<()> {
    let nombre = || me.visible().map_or(String::new(), |i| me.manPages.borrow().pages[i].title.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect::<String>() + ".html");
    let Some(file) = cmd.EDITOR_SAVE(e, "Save as HTML file", None, nombre)? else { return Ok(()) };
    let Some(i) = me.visible() else { return Ok(()) }; // en la página de la búsqueda, C++ lee fuera de la lista
    let mut t = Trozos::new();
    t.pagina(&me.manPages.borrow().pages[i]);
    let mut f = Figuras { carpeta: file.parent().unwrap_or(std::path::Path::new("")), dibujos: t.dibujos.clone() };
    ManPages_writeOneToHtmlFile(&mut me.manPages.borrow_mut(), Some(&mut t), Some(&mut f), i, &file)
}
fn menu_cb_writeAllToHtmlFolder(me: Manual, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Save all pages as HTML files", None)? {
        cmd.FOLDER("folder", "Folder", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_STRING("folder", &me.manPages.borrow().rootDirectory.to_string_lossy());
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    guarda_html(&mut me.manPages.borrow_mut(), std::path::Path::new(&v.texto("folder")))
}
fn menu_cb_searchForPageList(me: Manual, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Search for page", None)? {
        let titulos = me.manPages.borrow_mut().ManPages_getTitles()?.into_iter().map(String::from).collect();
        cmd.LIST("page", "Page", titulos, 1)?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    HyperPage_goToPage_number(me, v.entero("page"))
}
fn menu_cb_printRange(me: Manual, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Print range", None)? {
        cmd.SENTENCE("leftOrInsideHeader", "Left or inside header", "")?;
        cmd.SENTENCE("middleHeader", "Middle header", "")?;
        cmd.SENTENCE("rightOrOutsideHeader", "Right or outside header", "Manual")?;
        cmd.SENTENCE("leftOrInsideFooter", "Left or inside footer", "")?;
        cmd.SENTENCE("middleFooter", "Middle footer", "")?;
        cmd.SENTENCE("rightOrOutsideFooter", "Right or outside footer", "")?;
        cmd.BOOLEAN("mirrorEvenOddHeaders", "Mirror even/odd headers", true)?;
        cmd.TEXTFIELD("printAllPagesWhoseTitleStartsWith", "Print all pages whose title starts with", "Intro", 2)?;
        cmd.INTEGER("firstPageNumber", "First page number", "1")?;
        cmd.BOOLEAN("suppressLinksToThisPage", "Suppress \"Links to this page\"", false)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_STRING("leftOrInsideHeader", &praat_numeros::date_STR());
        cmd.SET_STRING("rightOrOutsideHeader", &me.name);
        if ULTIMA_HOJA.get() != 0 { cmd.SET_INTEGER("firstPageNumber", ULTIMA_HOJA.get() + 1) }
        if let Some(i) = me.visible() { cmd.SET_STRING("printAllPagesWhoseTitleStartsWith", &me.manPages.borrow().pages[i].title) }
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let principio = v.texto("printAllPagesWhoseTitleStartsWith");
    let i = hoja(&v, ["leftOrInsideHeader", "middleHeader", "rightOrOutsideHeader", "leftOrInsideFooter", "middleFooter", "rightOrOutsideFooter"], "mirrorEvenOddHeaders", "firstPageNumber");
    let suprime = v.logico("suppressLinksToThisPage");
    imprime(me.into(), i, move |yo, graphics| {
        let mut me: Manual = me;
        let mut yo = yo;
        yo.ps = graphics;
        Graphics_setDollarSignIsCode(graphics, true); // for manuals
        Graphics_setBackquoteIsVerbatim(graphics, true); // for notebooks
        Graphics_setAtSignIsLink(graphics, true);
        let mut g = yo.lienzo();
        yo.pagina.HyperPage_initSheetOfPaper(&mut g);
        let antes = me.visible().map_or(0, |i| i as i64 + 1);
        for i in 0..me.v_getNumberOfPages() {
            if !me.manPages.borrow().pages[i as usize].title.starts_with(&principio) { continue; }
            if let Some(m) = &mut me.logica { m.suppressLinksHither = suprime }
            if me.v_goToPage_number(i + 1).is_ok() { me.v_draw() }
            let _ = me.v_goToPage_number(antes);
        }
    })
}

fn search(mut me: Manual, query: &str) -> R<()> {
    me.con(|m| m.matches = praat_manual::Manual::busca(&m.manPages, query));
    HyperPage_goToPage_number(me, 0)
}
pub fn Manual_search(me: Manual, query: &str) -> R<()> { GuiText_setString(me.searchText, query); search(me, query) }
fn gui_button_cb_home(me: Manual) -> R<()> {
    let iHome = me.manPages.borrow_mut().ManPages_lookUp("Intro")?;
    HyperPage_goToPage_number(me, iHome.map_or(1, |i| i as i64 + 1))
}
/// Record y Play apagan los tres botones mientras duran.
fn con_botones_apagados(me: Manual, f: impl FnOnce()) {
    let todos = |si: bool| for b in [me.recordButton, me.playButton, me.publishButton] { GuiThing_setSensitive(b, si) };
    todos(false);
    f();
    todos(true)
}

/// `manPages` es de quien llama, o solo de esta ventana.
pub fn Manual_create(openingPageTitle: &str, manPages: ManPages, backquoteIsVerbatim: bool) -> R<Manual> {
    (|| {
        // Manual_create se queda con las páginas también si falla: antes se mira que esté la primera.
        if manPages.borrow_mut().ManPages_lookUp(openingPageTitle)?.is_none() { return throw(cat!("Page “", openingPageTitle, "” not found.")); }
        let mut logica = Logica::Manual_create(openingPageTitle, std::mem::take(&mut *manPages.borrow_mut()))?;
        *manPages.borrow_mut() = std::mem::take(&mut logica.manPages);
        let mut me = Manual::nuevo(Default::default());
        me.classInfo = &cManual;
        me.pagina = std::mem::take(&mut logica.hyperPage);
        let windowTitle = logica.windowTitle.clone();
        me.manPages = manPages;
        me.logica = Some(logica);
        HyperPage_init1(me, &windowTitle, None, backquoteIsVerbatim)?;
        runAllChunksToCache(me)?; // la salida de la primera página
        HyperPage_init2(me);
        Ok(me)
    })().context(|| "Manual window not created.".into())
}
thread_local! {
    /// theCurrentPraatApplication -> manPages
    static MANUAL_DE_PRAAT: RefCell<Option<ManPages>> = RefCell::default();
}
pub fn manual_de_praat() -> R<ManPages> {
    if let Some(m) = MANUAL_DE_PRAAT.with(|m| m.borrow().clone()) { return Ok(m); }
    let m: ManPages = Rc::new(RefCell::new(praat_manual::ManPages::manualDePraat()?));
    MANUAL_DE_PRAAT.with(|x| *x.borrow_mut() = Some(m.clone()));
    Ok(m)
}
/// helpProc, de sys/praat.cpp
pub fn helpProc(query: &str) {
    if batch() { return Melder_flushError(&MelderError(String::new()), "Cannot view manual from batch."); }
    let r = manual_de_praat().and_then(|m| Manual_create(query, m, true)).map(|_| ()).context(|| cat!("help: no help on \"", query, "\"."));
    if let Err(e) = r { Melder_flushError(&e, "") }
}
/// Ventana inicial para «Search Praat manual...» y «Go to manual page...».
pub(crate) fn abre_introduccion_del_manual() -> R<Manual> {
    if batch() { return throw("Cannot view a manual from batch."); }
    Manual_create("Intro", manual_de_praat()?, true)
}
/// Un manual leído de un archivo, con su aviso si lleva guiones.
pub fn Manual_de_archivo(manPages: ManPages) -> R<Manual> {
    let (titulo, executable) = { let m = manPages.borrow(); (m.pages[0].title.clone(), m.executable) };
    let manual = Manual_create(&titulo, manPages, false)?;
    if executable { Melder_warning("These manual pages contain links to executable scripts.\nOnly navigate these pages if you trust their author!") }
    Ok(manual)
}

pub struct claseManual; pub const cManual: claseManual = claseManual;
impl Clase for claseManual {
    fn nombre(&self) -> &'static str { "Manual" }
    fn madre(&self) -> &'static dyn Clase { &cHyperPage }
    fn v_scriptable(&self, _: DataGui) -> bool { false }
    fn v_canReportSettings(&self, _: DataGui) -> bool { false }
    fn v_hasHistory(&self, _: DataGui) -> bool { true }
    fn v_isOrdered(&self, _: DataGui) -> bool { true }
    fn v_draw(&self, dg: DataGui) {
        let mut me: Manual = dg.como();
        let mut g = me.lienzo();
        if let Some(i) = me.visible() { g.primero = me.manPages.borrow().pages[i].paragraphs.as_ptr() }
        if let Err(e) = me.con(|m| m.v_draw(&mut g)) { Melder_flushError(&e, "") }
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: Manual = dg.como();
        let hasRecordingButtons = { let m = me.manPages.borrow(); m.dynamic && m.pages[0].recordingTime > 0.0 };
        me.d_hasExtraRowOfTools = hasRecordingButtons;
        cHyperPage.v_createChildren(dg);
        let height = Machine_getTextHeight();
        let y = Machine_getMenuBarBottom() + 4;
        GuiButton_createShown(me.windowForm, 104, 168, y, y + height, "Home", cb(move |_| gui_button_cb_home(me)), 0);
        if hasRecordingButtons {
            let y = y + height + 8;
            me.recordButton = GuiButton_createShown(me.windowForm, 4, 79, y, y + height, "Record", cb(move |_| {
                let duracion = me.visible().map_or(1.0, |i| me.manPages.borrow().pages[i].recordingTime);
                con_botones_apagados(me, || Melder_record(duracion));
                Ok(())
            }), 0);
            me.playButton = GuiButton_createShown(me.windowForm, 85, 160, y, y + height, "Play", cb(move |_| { con_botones_apagados(me, Melder_play); Ok(()) }), 0);
            me.publishButton = GuiButton_createShown(me.windowForm, 166, 166 + 175, y, y + height, "Copy last played to list", cb(|_| { Melder_publishPlayed(); Ok(()) }), 0);
        }
        GuiButton_createShown(me.windowForm, 274, 274 + 69, y, y + height, "Search:", cb(move |_| search(me, &GuiText_getString(me.searchText))), GuiButton_DEFAULT);
        me.searchText = GuiText_createShown(me.windowForm, 274 + 69 + 2, 452 + 2 - 2, y, y + Gui_TEXTFIELD_HEIGHT, 0);
    }
    fn v_createMenus(&self, dg: DataGui) {
        let me: Manual = dg.como();
        cHyperPage.v_createMenus(dg);
        let pon = |menu: &str, titulo: &str, flags: u32, f: Option<Orden>| { Editor_addCommand(me, menu, titulo, flags, f); };
        pon("File", "Print manual...", 0, cb!(menu_cb_printRange));
        pon("File", "Save page as HTML file...", 'S' as u32, cb!(menu_cb_writeOneToHtmlFile));
        pon("File", "Save manual to HTML folder...", 0, cb!(menu_cb_writeAllToHtmlFolder));
        pon("File", "Save manual to HTML directory...", GuiMenu_DEPRECATED_(2020), cb!(menu_cb_writeAllToHtmlFolder));
        pon("File", "-- close --", 0, None);
        pon("Go to", "Search for page (list)...", 0, cb!(menu_cb_searchForPageList));
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cHyperPage.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "Manual help", '?' as u32, cb!(|me: Manual, _, _| HyperPage_goToPage(me, "Manual")));
    }
    fn v_defaultHeaders(&self, dg: DataGui, cmd: EditorCommand) {
        let me: Manual = dg.como();
        if let Some(i) = me.visible() {
            let m = me.manPages.borrow();
            cmd.SET_STRING("outsideHeader", &m.pages[i].title);
            cmd.SET_STRING("insideFooter", &m.pages[i].signature);
        }
    }
    fn v_getNumberOfPages(&self, dg: DataGui) -> i64 { let me: Manual = dg.como(); let n = me.manPages.borrow().pages.len(); n as i64 }
    fn v_getCurrentPageNumber(&self, dg: DataGui) -> i64 { let me: Manual = dg.como(); me.visible().map_or(1, |i| i as i64 + 1) }
    fn v_goToPage_number(&self, dg: DataGui, goToPageNumber: i64) -> R<()> {
        let mut me: Manual = dg.como();
        me.con(|m| m.v_goToPage_number(goToPageNumber))?;
        runAllChunksToCache(me)
    }
    fn v_goToPage(&self, dg: DataGui, title: Option<&str>) -> R<i32> {
        let mut me: Manual = dg.como();
        match me.con(|m| m.v_goToPage(title))? {
            Destino::Pagina => { runAllChunksToCache(me)?; Ok(1) }
            Destino::Sonido(file) => { Melder_recordFromFile(&file); Ok(-1) }
            Destino::Guion(s) => {
                let carpeta = me.manPages.borrow().rootDirectory.to_string_lossy().into_owned();
                let r = con_fondo(|| en_el_interprete(Yo::NULO, None, |p| p.en_carpeta(carpeta, |p| p.praat_executeScriptFromFileNameWithArguments(&s))));
                if let Err(e) = r { Melder_flushError(&e, "") }
                Ok(0)
            }
        }
    }
}
