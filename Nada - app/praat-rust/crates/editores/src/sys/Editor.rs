// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Editor.h y sys/Editor.cpp: la ventana de un editor, sus menús y el deshacer.
//! Copyright (C) 1992-2026 Paul Boersma, 2008 Stefan de Konink, 2010 Franz Brausse.
use crate::*;
use praat_interprete::{IntRef, Praat};
use praat_ordenes::registro::Funcion;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
pub struct structEditorCommand {
    pub d_editor: Editor, pub sender: DataGui, pub menu: EditorMenu, pub itemTitle: String, pub itemWidget: GuiMenuItem, pub commandCallback: Option<Orden>, pub script: String, pub d_uiform: UiForm,
    /// Los campos de d_uiform, para los guiones.
    pub funcion: Option<&'static Funcion>,
    /// _alternativeCmd de EDITOR_DO_ALTERNATIVE. En C++ hay uno por función, y aquí uno por orden.
    pub alternativa: EditorCommand,
}
pub type EditorCommand = Yo<structEditorCommand>;
#[derive(Default)]
pub struct structEditorMenu { pub d_editor: Editor, pub menuTitle: String, pub menuWidget: GuiMenu, pub commands: Vec<EditorCommand> }
pub type EditorMenu = Yo<structEditorMenu>;

pub const MAX_DEPTH: usize = 10;
#[derive(Default)]
pub struct Undo { pub data: [Option<Box<dyn Data>>; 1 + MAX_DEPTH], pub description: [Option<String>; 1 + MAX_DEPTH], pub position: usize }
pub type AvisoDeEditor = Rc<dyn Fn(Editor)>;
pub type AvisoDePublicacion = Rc<dyn Fn(Editor, Box<dyn Data>) -> R<()>>;

editor! { structEditor as Editor : structDataGui => structDataGui ; {
    windowForm: GuiWindow = nulo(), undoButton: GuiMenuItem = nulo(), redoButton: GuiMenuItem = nulo(), clearUndoHistoryButton: GuiMenuItem = nulo(), searchButton: GuiMenuItem = nulo(),
    menus: Vec<EditorMenu> = vec![], undo: Undo = Undo::default(),
    d_dataChangedCallback: Option<AvisoDeEditor> = None, d_destructionCallback: Option<AvisoDeEditor> = None, d_publicationCallback: Option<AvisoDePublicacion> = None, callbackSocket: Option<String> = None,
    fileMenu: EditorMenu = Yo::default(), editMenu: EditorMenu = Yo::default(), queryMenu: EditorMenu = Yo::default(), playMenu: EditorMenu = Yo::default(), helpMenu: EditorMenu = Yo::default(),
    /// En C++ el objeto ya no existe.
    destruido: bool = false,
} }

thread_local! {
    static EDITORES: RefCell<Vec<Editor>> = RefCell::default();
    static GUION: RefCell<Option<Rc<dyn Fn(Editor, EditorCommand, &str) -> R<()>>>> = RefCell::default();
    static BUSCA: RefCell<Option<Rc<dyn Fn()>>> = RefCell::default();
}
/// Los editores abiertos, para pruebas y guiones.
pub fn editores() -> Vec<Editor> { EDITORES.with(|e| e.borrow().clone()) }
/// praat_executeScriptFromEditorCommand es del programa.
pub fn pon_guion(f: impl Fn(Editor, EditorCommand, &str) -> R<()> + 'static) { GUION.with(|g| *g.borrow_mut() = Some(Rc::new(f))) }
/// Melder_search: buscar en el manual.
pub fn pon_busca(f: impl Fn() + 'static) { BUSCA.with(|g| *g.borrow_mut() = Some(Rc::new(f))) }
pub fn praat_executeScriptFromEditorCommand(me: impl Into<Editor>, cmd: EditorCommand, script: &str) -> R<()> {
    match GUION.with(|g| g.borrow().clone()) { Some(f) => f(me.into(), cmd, script), None => throw(cat!("Script “", script, "” not run: there is no interpreter for editors.")) }
}

/// Lo que en C++ hace commonCallback cuando una orden falla.
pub fn avisa_de_orden(e: MelderError, itemTitle: &str) { let s = !e.0.contains("Script exited."); Melder_flushError(&e, &if s { cat!("Menu command “", itemTitle, "” not completed.") } else { String::new() }) }
fn commonCallback(me: EditorCommand) {
    if me.d_editor.si() && me.d_editor.v_scriptable() && !me.itemTitle.contains("...") {
        UiHistory_write("\n");
        UiHistory_write_colonize(&me.itemTitle);
    }
    if let Err(e) = me.commandCallback.expect("orden")(me.sender, me, Envio::Menu) { avisa_de_orden(e, &me.itemTitle) }
}
fn DataGuiMenu_addCommand_(mut me: EditorMenu, mut itemTitle: &str, mut flags: u32, commandCallback: Option<Orden>, optionalSender: DataGui) -> GuiMenuItem {
    let mut thee = EditorCommand::nuevo(structEditorCommand { d_editor: me.d_editor, sender: if optionalSender.si() { optionalSender } else { me.d_editor.into() }, menu: me, ..Default::default() });
    let titleIsHeader = itemTitle.ends_with(':');
    if titleIsHeader {
        flags |= GuiMenu_UNDERLINED;
        if let Some(s) = itemTitle.strip_prefix("- ") { GuiMenu_addSeparator(me.menuWidget); itemTitle = s; }
    }
    let depth = (flags & GuiMenu_DEPTH_3) >> 16;   // the maximum depth in editor windows is 3
    thee.itemTitle = itemTitle.into();
    let texto = if depth > 0 { cat!("      ", itemTitle) } else { itemTitle.into() };
    if commandCallback.is_none() { flags |= GuiMenu_INSENSITIVE }
    thee.itemWidget =
        if titleIsHeader { GuiMenu_addItem(me.menuWidget, &texto, flags, None) }
        else if commandCallback.is_none() { GuiMenu_addSeparator(me.menuWidget) }
        else if flags & GuiMenu_HIDDEN != 0 { nulo() }
        else { GuiMenu_addItem(me.menuWidget, &texto, flags, cb(move |_| { commonCallback(thee); Ok(()) })) };
    thee.commandCallback = commandCallback;
    me.commands.push(thee);
    thee.itemWidget
}
/// Con « || » hay varios nombres para la misma orden: solo el primero se ve en el menú.
pub fn DataGuiMenu_addCommand(me: EditorMenu, itemTitle: &str, mut flags: u32, commandCallback: Option<Orden>, optionalSender: impl Into<DataGui>) -> GuiMenuItem {
    let sender = optionalSender.into();
    if flags < 3 { flags *= GuiMenu_DEPTH_1 }   // turn 1..3 into GuiMenu_DEPTH_1..GuiMenu_DEPTH_3
    let mut result = nulo();
    for (i, titulo) in itemTitle.split(" || ").enumerate() {
        let menuItem = DataGuiMenu_addCommand_(me, titulo, if i == 0 { flags } else { flags | GuiMenu_HIDDEN }, commandCallback, sender);
        if menuItem.si() { result = menuItem }
    }
    result
}
pub fn EditorMenu_addCommand(me: EditorMenu, itemTitle: &str, flags: u32, commandCallback: Option<Orden>) -> GuiMenuItem { DataGuiMenu_addCommand(me, itemTitle, flags, commandCallback, DataGui::default()) }
pub fn Editor_addMenu(me: impl Into<Editor>, menuTitle: &str, flags: u32) -> EditorMenu {
    let mut me: Editor = me.into();
    let thee = EditorMenu::nuevo(structEditorMenu { d_editor: me, menuTitle: menuTitle.into(), menuWidget: GuiMenu_createInWindow(me.windowForm, menuTitle, flags), commands: vec![] });
    me.menus.push(thee);
    thee
}
fn findMenu(me: Editor, menuTitle: &str) -> Option<EditorMenu> { me.menus.iter().copied().find(|m| m.menuTitle == menuTitle) }
pub fn Editor_addCommand(me: impl Into<Editor>, menuTitle: &str, itemTitle: &str, flags: u32, commandCallback: Option<Orden>) -> R<GuiMenuItem> {
    match findMenu(me.into(), menuTitle) {
        Some(m) => Ok(EditorMenu_addCommand(m, itemTitle, flags, commandCallback)),
        None => throw(cat!("Menu “", menuTitle, "” does not exist.\nCommand “", itemTitle, "” not inserted in menu “", menuTitle, "”.")),
    }
}
fn Editor_scriptCallback(me: DataGui, cmd: EditorCommand, _: Envio) -> R<()> { praat_executeScriptFromEditorCommand(me.como::<structEditor>(), cmd, &cmd.script) }
fn EditorMenu_addCommandScript(mut me: EditorMenu, mut itemTitle: &str, mut flags: u32, script: &str) -> GuiMenuItem {
    let mut cmd = EditorCommand::nuevo(structEditorCommand { d_editor: me.d_editor, sender: me.d_editor.into(), menu: me, ..Default::default() });
    let titleIsHeader = itemTitle.ends_with(':');
    if titleIsHeader {
        if let Some(s) = itemTitle.strip_prefix("- ") { flags |= GuiMenu_UNDERLINED; GuiMenu_addSeparator(me.menuWidget); itemTitle = s; }
        flags |= GuiMenu_INSENSITIVE;
    } else { cmd.commandCallback = Some(Editor_scriptCallback) }
    let mut texto: String = if itemTitle.starts_with('-') { itemTitle.into() } else { cat!("\u{207A}", itemTitle) };
    if (flags & GuiMenu_DEPTH_3) >> 16 > 0 { texto = cat!("      ", texto) }
    cmd.itemTitle = texto.clone();
    cmd.itemWidget =
        if texto.starts_with('-') { GuiMenu_addSeparator(me.menuWidget) }
        else if titleIsHeader { GuiMenu_addItem(me.menuWidget, &texto, flags, None) }
        else { GuiMenu_addItem(me.menuWidget, &texto, flags, cb(move |_| { commonCallback(cmd); Ok(()) })) };
    cmd.script = if script.is_empty() { String::new() } else { rutaCompleta(script) };
    me.commands.push(cmd);
    cmd.itemWidget
}
pub fn Editor_addCommandScript(me: impl Into<Editor>, menuTitle: &str, itemTitle: &str, flags: u32, script: &str) -> GuiMenuItem {
    let me: Editor = me.into();
    if let Some(menu) = findMenu(me, menuTitle) { return EditorMenu_addCommandScript(menu, itemTitle, flags, script); }
    // Try again, in case the menu title is obsolete.
    let otro = match menuTitle { "Spectrum" => "Spectrogram", "View" | "Select" => "Time", "Formant" => "Formants", "Query" => "Edit", _ => "" };
    if let Some(menu) = findMenu(me, otro) {
        let menuItem = EditorMenu_addCommandScript(menu, itemTitle, flags, script);
        thread_local! { static warningGiven: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
        if !warningGiven.replace(true) {
            Melder_warning(&cat!("The menu “", menuTitle, "” no longer exists. The command “", itemTitle, "” has been installed in the menu “", otro, "” instead. You could consider updating the script that installed “", script, "”, which is either the buttons file or a plug-in."));
        }
        return menuItem;
    }
    Melder_warning(&cat!("Menu “", menuTitle, "” does not exist.\nCommand “", itemTitle, "” not inserted in menu “", menuTitle, "”.\nTo fix this, go to Praat->Preferences->Buttons->Editors, and remove the script from this menu.\nYou may then want to install the script in a different menu."));
    nulo()
}
pub fn Editor_setMenuSensitive(me: impl Into<Editor>, menuTitle: &str, sensitive: bool) { if let Some(m) = findMenu(me.into(), menuTitle) { GuiThing_setSensitive(m.menuWidget, sensitive) } }
pub fn Editor_getMenuCommand(me: impl Into<Editor>, menuTitle: &str, itemTitle: &str) -> R<EditorCommand> {
    match me.into().menus.iter().filter(|m| m.menuTitle == menuTitle).flat_map(|m| m.commands.iter()).find(|c| c.itemTitle == itemTitle) { Some(c) => Ok(*c), None => throw(cat!("Command “", itemTitle, "” not found in menu “", menuTitle, "”.")) }
}
/// Una orden mandada por un guion, con su intérprete.
pub fn Editor_doMenuCommand(me: impl Into<Editor>, commandTitle: &str, e: Envio, p: &mut Praat, interpreter: Option<IntRef>) -> R<()> {
    let me: Editor = me.into();
    let c = me.menus.iter().flat_map(|m| m.commands.iter()).find(|c| c.itemTitle == commandTitle).copied();
    match c.and_then(|c| Some((c, c.commandCallback?))) {
        Some((c, f)) => con_interprete(p, interpreter, || f(c.sender, c, e)),
        None => throw(cat!("Command not available in ", Thing_className(me), ".")),
    }
}

pub fn Editor_raise(me: impl Into<Editor>) { GuiThing_show(me.into().windowForm) }
pub fn Editor_dataChanged(me: impl Into<Editor>, sender: impl Into<Editor>) { me.into().v1_dataChanged(sender.into()) }
pub fn Editor_setDataChangedCallback(me: impl Into<Editor>, f: Option<AvisoDeEditor>) { me.into().d_dataChangedCallback = f }
pub fn Editor_setDestructionCallback(me: impl Into<Editor>, f: Option<AvisoDeEditor>) { me.into().d_destructionCallback = f }
pub fn Editor_setPublicationCallback(me: impl Into<Editor>, f: Option<AvisoDePublicacion>) { me.into().d_publicationCallback = f }
/// The editor has to call this after every menu command, click or key press that causes a change in the data.
pub fn Editor_broadcastDataChanged(me: impl Into<Editor>) { let me: Editor = me.into(); if let Some(f) = me.d_dataChangedCallback.clone() { f(me) } }
pub fn Editor_broadcastPublication(me: impl Into<Editor>, publication: Box<dyn Data>) -> R<()> { let me: Editor = me.into(); match me.d_publicationCallback.clone() { Some(f) => f(me, publication), None => Ok(()) } }
/// forget: destruirlo. La memoria se queda, como la de las ventanas; se sueltan los datos copiados.
pub fn forget(me: impl Into<Editor>) {
    let mut me: Editor = me.into();
    if std::mem::replace(&mut me.destruido, true) { return; }
    me.v9_destroy();
    EDITORES.with(|e| e.borrow_mut().retain(|x| *x != me));
    me.undo = Undo::default();
}

fn menu_cb_sendBackToCallingProgram(me: Editor, _: EditorCommand, _: Envio) -> R<()> {
    // Escribe el objeto en praat_backToCaller.Data, en la carpeta de preferencias.
    if me.data().si() { crate::preferencias::devuelve(&*me.data())?; }
    me.v_goAway();
    Ok(())
}
fn menu_cb_close(me: Editor, _: EditorCommand, _: Envio) -> R<()> { me.v_goAway(); Ok(()) }
fn menu_cb_quit(_: Editor, _: EditorCommand, _: Envio) -> R<()> { DO_Quit() }
fn menu_cb_undo(mut me: Editor, _: EditorCommand, _: Envio) -> R<()> {
    if me.data().nulo() || me.undo.position == 0 { return Ok(()); }
    let p = me.undo.position;
    let savedDescription = me.undo.description[p].clone();
    me.undo.position -= 1;
    if !restaura(me, p) { return Ok(()); }
    // The new text on the Undo button will be the description of the next-lower saved commmand.
    if me.undo.position == 0 {
        GuiThing_setSensitive(me.undoButton, false);
        GuiMenuItem_setText(me.undoButton, "Can't undo");
    } else { GuiMenuItem_setText(me.undoButton, &corta(cat!("Undo ", me.undo.description[me.undo.position]))) }
    // The new text on the Redo button will be the description of the commmand just undone.
    GuiThing_setSensitive(me.redoButton, true);
    GuiMenuItem_setText(me.redoButton, &corta(cat!("Redo ", savedDescription)));
    Editor_broadcastDataChanged(me);
    Ok(())
}
/// Melder_sprint en 100 letras, con su cero.
fn corta(s: String) -> String { s.chars().take(99).collect() }
fn restaura(mut me: Editor, p: usize) -> bool {
    let Some(mut savedData) = me.undo.data[p].take() else { return false };
    me.v_restoreDataFromUndo(&mut savedData);
    me.undo.data[p] = Some(savedData);
    true
}
fn menu_cb_redo(mut me: Editor, _: EditorCommand, _: Envio) -> R<()> {
    if me.data().nulo() || me.undo.position == MAX_DEPTH { return Ok(()); }
    me.undo.position += 1;
    let p = me.undo.position;
    let savedDescription = me.undo.description[p].clone();
    if !restaura(me, p) { return Ok(()); }
    if p == MAX_DEPTH || me.undo.data[p + 1].is_none() {
        GuiThing_setSensitive(me.redoButton, false);
        GuiMenuItem_setText(me.redoButton, "Can't redo");
    } else { GuiMenuItem_setText(me.redoButton, &corta(cat!("Redo ", me.undo.description[p + 1]))) }
    GuiThing_setSensitive(me.undoButton, true);
    GuiMenuItem_setText(me.undoButton, &corta(cat!("Undo ", savedDescription)));
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_clearUndoHistory(mut me: Editor, _: EditorCommand, _: Envio) -> R<()> {
    me.undo = Undo::default();
    GuiThing_setSensitive(me.undoButton, false);
    GuiThing_setSensitive(me.redoButton, false);
    GuiThing_setSensitive(me.clearUndoHistoryButton, false);
    GuiMenuItem_setText(me.undoButton, "Can't undo");
    GuiMenuItem_setText(me.redoButton, "Can't redo");
    Ok(())
}
fn menu_cb_searchManual(_: Editor, _: EditorCommand, _: Envio) -> R<()> { if let Some(f) = BUSCA.with(|b| b.borrow().clone()) { f() } Ok(()) }
thread_local! { static NUEVO_GUION: RefCell<Option<Rc<dyn Fn(Editor, bool) -> R<()>>>> = RefCell::default(); }
/// ScriptEditor_createFromText con este editor de dueño; `true` para elegir además el archivo.
pub fn pon_nuevo_guion(f: impl Fn(Editor, bool) -> R<()> + 'static) { NUEVO_GUION.with(|g| *g.borrow_mut() = Some(Rc::new(f))) }
fn nuevo_guion(me: Editor, abre: bool) -> R<()> { match NUEVO_GUION.with(|g| g.borrow().clone()) { Some(f) => f(me, abre), None => throw("ScriptEditor: not available.") } }
fn menu_cb_newScript(me: Editor, _: EditorCommand, _: Envio) -> R<()> { nuevo_guion(me, false) }
fn menu_cb_openScript(me: Editor, _: EditorCommand, _: Envio) -> R<()> { nuevo_guion(me, true) }
/// Thing_info de un objeto: el informe de praat-ordenes, en la ventana Info.
pub fn Thing_info(me: Daata) -> R<()> { MelderInfo_open(); praat_ordenes::a_mano::sistema::info(&*me)?; MelderInfo_close(); Ok(()) }
fn INFO_EDITOR__settingsReport(me: Editor, cmd: EditorCommand, _: Envio) -> R<()> {
    MelderInfo_open();
    me.v1_info();
    MelderInfo_close();
    cmd.INFO_END();
    Ok(())
}
fn INFO_DATA__info(me: Editor, cmd: EditorCommand, _: Envio) -> R<()> {
    if me.data().si() { Thing_info(me.data())? }
    cmd.INFO_END();
    Ok(())
}

pub fn Editor_init(me: impl Into<Editor>, x: i32, y: i32, mut width: i32, mut height: i32, title: &str, data: Option<Obj>) -> R<()> {
    let mut me: Editor = me.into();
    DataGui_init(me, data, true, me);   // I am my own boss! BUG: check editability
    // Zero widths are taken from the preferences; negative widths are relative to the whole screen.
    if width == 0 { width = me.cI("shellWidth") as i32 }
    if height == 0 { height = me.cI("shellHeight") as i32 }
    let [xmin, ymin, widthmax, heightmax] = Gui_getWindowPositioningBounds().map(|x| x as i32);
    if width < 0 { width += widthmax }
    if height < 0 { height += heightmax }
    // Don't start with a maximized window, and make sure that the window has at least a sane size.
    Melder_clipRight!(width, widthmax - 100);
    Melder_clipRight!(height, heightmax - 100);
    Melder_clipLeft!(200, width);
    Melder_clipLeft!(150, height);
    let azar = |a: i32, b: i32| praat_numeros::numrandom::NUMrandomInteger(a as i64, b as i64) as i32;
    let left = if x > 0 { xmin + x } else if x < 0 { xmin + widthmax + x - width } else { azar(xmin + 4, xmin + widthmax - width - 4) };
    let top = if y > 0 { ymin + y } else if y < 0 { ymin + heightmax + y - height } else { azar(ymin + 4, ymin + heightmax - height - 4) };
    me.windowForm = GuiWindow_create(left, top, width, height, 450, 350, title, cb(move |_| { me.v_goAway(); Ok(()) }), if me.v_canFullScreen() { GuiWindow_FULLSCREEN } else { 0 });
    EDITORES.with(|e| e.borrow_mut().push(me));
    Thing_setName(me, title);
    if me.v_hasMenuBar() { GuiWindow_addMenuBar(me.windowForm) }
    me.v_createChildren();
    if me.v_hasMenuBar() {
        me.fileMenu = Editor_addMenu(me, "File", 0);
        let fileMenu = me.fileMenu;
        if me.v_canReportSettings() {
            EditorMenu_addCommand(fileMenu, "Editor info || Settings report", 0, cb!(INFO_EDITOR__settingsReport));
            if me.data().si() { EditorMenu_addCommand(fileMenu, &cat!(me.data().class_info().name, " info"), 0, cb!(INFO_DATA__info)); }
        }
        me.v_createMenus();
        let helpMenu = Editor_addMenu(me, "Help", 0);
        me.v_createMenuItems_help(helpMenu);
        EditorMenu_addCommand(helpMenu, "-- search --", 0, None);
        me.searchButton = EditorMenu_addCommand(helpMenu, "Search manual...", 'M' as u32, cb!(menu_cb_searchManual));
        if me.v_scriptable() {
            EditorMenu_addCommand(fileMenu, "-- scripting --", 0, None);
            EditorMenu_addCommand(fileMenu, "New editor script", 0, cb!(menu_cb_newScript));
            EditorMenu_addCommand(fileMenu, "Open editor script...", 0, cb!(menu_cb_openScript));
        }
        // Add the scripted commands.
        praat_addCommandsToEditor(Thing_className(me), |menu, title, depth, script| { Editor_addCommandScript(me, menu, title, depth, script); });
        EditorMenu_addCommand(fileMenu, "-- closing --", 0, None);
        if me.callbackSocket.is_some() { EditorMenu_addCommand(fileMenu, "Send back to calling program", 0, cb!(menu_cb_sendBackToCallingProgram)); }
        EditorMenu_addCommand(fileMenu, "Close", 'W' as u32, cb!(menu_cb_close));
        EditorMenu_addCommand(fileMenu, "Quit Praat || Quit", 'Q' as u32, cb!(menu_cb_quit));
    }
    GuiThing_show(me.windowForm);
    Ok(())
}
pub fn Editor_save(me: impl Into<Editor>, description: &str) {
    let mut me: Editor = me.into();
    let Some(dataToSaveForUndo) = me.v_dataToSaveForUndo() else { return };
    let u = &mut me.undo;
    if u.position == MAX_DEPTH { for i in 1..MAX_DEPTH { u.data.swap(i, i + 1); u.description.swap(i, i + 1); } } else { u.position += 1 }
    let p = u.position;
    u.data[p] = Some(dataToSaveForUndo);
    u.description[p] = Some(description.into());
    // Tal cual: el último hueco no se vacía.
    for i in p + 1..MAX_DEPTH { u.data[i] = None; u.description[i] = None; }
    if me.undoButton.nulo() { return; }
    GuiThing_setSensitive(me.undoButton, true);
    GuiMenuItem_setText(me.undoButton, &corta(cat!("Undo ", description)));
    GuiThing_setSensitive(me.clearUndoHistoryButton, true);
}

pub struct claseEditor; pub const cEditor: claseEditor = claseEditor;
impl Clase for claseEditor {
    fn nombre(&self) -> &'static str { "Editor" }
    fn madre(&self) -> &'static dyn Clase { &cDataGui }
    fn v9_destroy(&self, dg: DataGui) {
        let mut me: Editor = dg.como();
        MelderAudio_stopPlaying(MelderAudio_IMPLICIT);
        // Los formularios de las órdenes, antes que la ventana.
        for c in me.menus.iter().flat_map(|m| m.commands.iter()) {
            for f in [c.d_uiform, if c.alternativa.si() { c.alternativa.d_uiform } else { nulo() }] { if f.si() { UiForm_destroy(f) } }
        }
        me.menus.clear();
        AL_DESTRUIR.with(|a| a.borrow().clone()).iter().for_each(|f| f(me));
        if let Some(f) = me.d_destructionCallback.clone() { f(me) }
        if me.windowForm.si() { GuiObject_destroy(me.windowForm.d_xmShell) }
        cDataGui.v9_destroy(dg)
    }
    fn v1_info(&self, dg: DataGui) {
        let me: Editor = dg.como();
        // skipping parent classes
        MelderInfo_writeLine(&cat!("Editor type: ", Thing_className(me)));
        MelderInfo_writeLine(&cat!("Editor name: ", if me.name.is_empty() { "<no name>" } else { &me.name }));
        MelderInfo_writeLine(&cat!("Date: ", praat_ordenes::a_mano::sistema::fecha(), "\n"));
        if me.data().si() {
            MelderInfo_writeLine(&cat!("Data type: ", me.data().class_info().name));
            MelderInfo_writeLine(&cat!("Data name: ", me.data().thing().name));
        }
    }
    fn v_nameChanged(&self, dg: DataGui) {
        let me: Editor = dg.como();
        GuiShell_setTitle(me.windowForm, &me.name);
        AL_CAMBIAR_NOMBRE.with(|a| a.borrow().clone()).iter().for_each(|f| f(me));
    }
    fn v_createMenuItems_edit(&self, dg: DataGui, menu: EditorMenu) {
        let mut me: Editor = dg.como();
        if me.data().si() {
            me.undoButton = EditorMenu_addCommand(menu, "Can't undo", GuiMenu_INSENSITIVE + 'Z' as u32, cb!(menu_cb_undo));
            me.redoButton = EditorMenu_addCommand(menu, "Can't redo", GuiMenu_INSENSITIVE + 'Y' as u32, cb!(menu_cb_redo));
            me.clearUndoHistoryButton = EditorMenu_addCommand(menu, "Clear undo history", GuiMenu_INSENSITIVE, cb!(menu_cb_clearUndoHistory));
        }
    }
    fn v_createMenus(&self, dg: DataGui) {
        let mut me: Editor = dg.como();
        me.v_createMenuItems_prefs(me.fileMenu);
        me.v_createMenuItems_save(me.fileMenu);
        if me.v_hasEditMenu() {
            me.editMenu = Editor_addMenu(me, "Edit", 0);
            me.v_createMenuItems_edit(me.editMenu);
        }
    }
}
thread_local! {
    static AL_DESTRUIR: RefCell<Vec<AvisoDeEditor>> = RefCell::default();
    static AL_CAMBIAR_NOMBRE: RefCell<Vec<AvisoDeEditor>> = RefCell::default();
}
/// Los editores de guiones viven aparte: cierran los suyos cuando muere su dueño y cambian su título con él.
pub fn al_destruir(f: AvisoDeEditor) { AL_DESTRUIR.with(|a| a.borrow_mut().push(f)) }
pub fn al_cambiar_nombre(f: AvisoDeEditor) { AL_CAMBIAR_NOMBRE.with(|a| a.borrow_mut().push(f)) }
