// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/praat_menuCommands.cpp. Copyright (C) 1992-2018,2020-2025 Paul Boersma.
//! praat_doMenuCommand, que usan los guiones, está en praat-ordenes. praat_menuCommands_writeC es de la biblioteca de C.
use crate::*;
use std::cell::{Cell, RefCell};

thread_local! { static theCommands: RefCell<Vec<Praat_Command>> = const { RefCell::new(vec![]) }; static ULTIMO: Cell<i64> = const { Cell::new(0) } }
pub fn praat_menuCommands() -> Vec<Praat_Command> { theCommands.with(|t| t.borrow().clone()) }
pub fn praat_getNumberOfMenuCommands() -> usize { theCommands.with(|t| t.borrow().len()) }
/// Desde 1; nulo si no existe.
pub fn praat_getMenuCommand(i: usize) -> Praat_Command { theCommands.with(|t| t.borrow().get(i.wrapping_sub(1)).copied()).unwrap_or_default() }
pub(crate) fn olvida_ordenes() { theCommands.with(|t| t.borrow_mut().clear()); ULTIMO.set(0) }
/// La primera orden ejecutable con ese título en las ventanas de objetos y de dibujo.
pub(crate) fn busca_orden_de_menu(titulo: &str) -> Option<Praat_Command> {
    theCommands.with(|t| t.borrow().iter().copied().find(|c| {
        c.executable && c.title.as_deref() == Some(titulo) && matches!(c.window.as_deref(), Some("Objects" | "Picture"))
    }))
}

/// Por ventana y menú, sin mover lo demás. Los botones fijos, sin menú, van delante.
pub fn praat_sortMenuCommands() { theCommands.with(|t| t.borrow_mut().sort_by(|a, b| (&a.window, &a.menu).cmp(&(&b.window, &b.menu)))) }
fn lookUpMatchingMenuCommand_0(window: &str, menu: &str, title: &str) -> Option<usize> {
    theCommands.with(|t| t.borrow().iter().position(|c| c.window.as_deref() == Some(window) && c.menu.as_deref() == Some(menu) && c.title.as_deref() == Some(title)))
}
fn do_menu(me: Praat_Command, isModified: bool) {
    let r = if me.esGuion() {
        UiHistory_write("\nrunScript: ");
        programa().guion(me.script.as_deref().unwrap_or(""))
    } else {
        if !me.titulo().contains("...") { UiHistory_write("\n"); UiHistory_write(me.titulo()) }
        praat_llama(false, me.callback.as_deref().unwrap_or(""), me.titulo(), isModified)
    };
    if let Err(e) = r { Melder_flushError(&e, &format!("Command \"{}\" not executed.", me.titulo())) }
    praat_updateSelection()
}
fn windowMenuToWidget(window: &str, menu: &str) -> GuiMenu {
    match window { "Picture" => praat_picture_resolveMenu(menu), "Objects" => praat_objects_resolveMenu(menu), _ => nulo() }
}
fn inserta(i: usize, c: Praat_Command) { theCommands.with(|t| t.borrow_mut().insert(i, c)) }
/// El submenú en el que cae una orden: el primero que se encuentra subiendo.
fn padre(position: usize, depth: i32, menu: Option<&str>) -> GuiMenu {
    let l = praat_menuCommands();
    match l[..position].iter().rev().find(|p| p.depth == depth - 1 && (menu.is_none() || p.menu.as_deref() == menu)) {
        Some(p) if p.callback.is_none() && p.title.is_some() && !p.titulo().starts_with('-') => match p.button { Boton::Item(b) => b.d_menu, _ => panic!("No button for {}.", p.titulo()) },
        _ => nulo(),
    }
}
fn praat_addMenuCommand__(window: &str, menu: &str, title: Option<&str>, after: Option<&str>, flags: u32, callback: Option<&str>) -> GuiMenuItem {
    let mut c = structPraat_Command::default();
    let (mut depth, mut guiFlags) = (flags, 0);
    if flags > 7 {
        depth = (flags & GuiMenu_DEPTH(7)) >> 16;
        c.unhidable = flags & GuiMenu_UNHIDABLE != 0;
        c.hidden = flags & GuiMenu_HIDDEN != 0 && !c.unhidable;
        c.noApi = flags & GuiMenu_NO_API != 0;
        c.forceApi = flags & GuiMenu_FORCE_API != 0;
        c.deprecationYear = if flags & GuiMenu_DEPRECATED == GuiMenu_DEPRECATED { 2000 + (flags >> 24) as i32 } else { 0 };
        guiFlags = if flags & 0xFF != 0 { flags & (0xFF | GuiMenu_SHIFT | GuiMenu_OPTION | GuiMenu_BUTTON_STATE_MASK) } else { flags & GuiMenu_BUTTON_STATE_MASK };
    }
    let falla = |s: String| { Melder_flushError(&MelderError(String::new()), &s); nulo() };
    if callback.is_some() && title.is_none() { return falla(format!("praat_addMenuCommand: command with callback has no title. Window \"{window}\", menu \"{menu}\".")); }
    let position = match after {
        Some(a) => match lookUpMatchingMenuCommand_0(window, menu, a) {
            Some(i) => i + 1,
            None => return falla(format!("praat_addMenuCommand: the command \"{}\" cannot be put after \"{a}\",\nin the menu \"{menu}\" in the window \"{window}\"\nbecause the latter command does not exist.", title.unwrap_or(""))),
        },
        None => praat_getNumberOfMenuCommands(),
    };
    c.window = Some(window.into());
    c.menu = Some(menu.into());
    c.title = title.map(Into::into);
    c.depth = depth as i32;
    c.callback = callback.map(Into::into);
    c.executable = callback.is_some();
    let mut me = Praat_Command::nuevo(c);
    let mut item = nulo();
    if !batch() {
        let mut parentMenu = if depth == 0 { nulo() } else { padre(position, depth as i32, Some(menu)) };
        if parentMenu.nulo() { parentMenu = windowMenuToWidget(window, menu) } // fallback: put the command in the window's top menu
        if parentMenu.nulo() { return nulo(); }
        item = match title {
            None => GuiMenu_addSeparator(parentMenu),
            Some(t) if t.starts_with('-') => GuiMenu_addSeparator(parentMenu),
            Some(t) if callback.is_none() => GuiMenu_createInMenu(parentMenu, t, 0).d_menuItem,
            Some(t) => GuiMenu_addItem(parentMenu, t, guiFlags, cb(move |e: GuiMenuItemEvent| { do_menu(me, e.shiftKeyPressed || e.commandKeyPressed || e.optionKeyPressed); Ok(()) })),
        };
        me.button = Boton::Item(item);
        if me.hidden { GuiThing_hide(item) }
    }
    inserta(position, me);
    item
}
/// Los títulos separados por « || » son la misma orden: el primero se ve y los otros valen en los guiones.
pub fn praat_addMenuCommand_(window: &str, menu: &str, title: Option<&str>, after: Option<&str>, flags: u32, callback: Option<&str>) -> GuiMenuItem {
    let mut r: GuiMenuItem = nulo();
    let todas = alternativas(title, flags);
    let n = todas.len();
    // Como en C++, da el último que no sea el final.
    for (i, (t, f)) in todas.into_iter().enumerate() { let m = praat_addMenuCommand__(window, menu, t.as_deref(), after, f, callback); if m.si() && (n == 1 || i + 1 < n) { r = m } }
    r
}
pub fn praat_addMenuCommandScript(window: &str, menu: &str, title: &str, after: &str, depth: i64, script: &str) -> R<()> {
    if !script.is_empty() && title.is_empty() { return throw(format!("Command with script has no title. Window \"{window}\", menu \"{menu}\".\nScript menu command not added.")); }
    let position = if after.is_empty() { None } else { lookUpMatchingMenuCommand_0(window, menu, after).map(|i| i + 1) }.unwrap_or(praat_getNumberOfMenuCommands());
    let mut me = Praat_Command::nuevo(structPraat_Command {
        window: Some(window.into()), menu: Some(menu.into()), title: Some(title.to_string()).filter(|t| !t.is_empty()), // allow old-fashioned untitled separators
        depth: depth as i8 as i32, callback: if script.is_empty() { None } else { Some(DO_RunTheScriptFromAnyAddedMenuCommand.into()) }, executable: !script.is_empty(), noApi: true,
        script: Some(if script.is_empty() { String::new() } else { rutaCompleta(script) }), // empty string, which will be needed to signal origin
        after: Some(after.to_string()).filter(|t| !t.is_empty()), ..Default::default()
    });
    if praatP_phase() >= praat_READING_BUTTONS { ULTIMO.set(ULTIMO.get() + 1); me.uniqueID = ULTIMO.get() }
    if !batch() {
        // Aquí el submenú no tiene que ser del mismo menú.
        let mut parentMenu = if depth == 0 { nulo() } else { padre(position, depth as i32, None) };
        if parentMenu.nulo() { parentMenu = windowMenuToWidget(window, menu) }
        if parentMenu.si() {
            let t = format!("\u{207A}{title}");
            me.button = Boton::Item(if title.is_empty() || title.starts_with('-') { GuiMenu_addSeparator(parentMenu) }
                else if script.is_empty() { GuiMenu_createInMenu(parentMenu, &t, 0).d_menuItem }
                else { GuiMenu_addItem(parentMenu, &t, 0, cb(move |e: GuiMenuItemEvent| { do_menu(me, e.shiftKeyPressed || e.commandKeyPressed || e.optionKeyPressed); Ok(()) })) });
        }
    }
    inserta(position, me);
    if praatP_phase() >= praat_HANDLING_EVENTS { praat_sortMenuCommands() }
    Ok(())
}
fn oculta(window: &str, menu: &str, title: &str, si: bool) {
    if batch() { return; }
    let Some(i) = lookUpMatchingMenuCommand_0(window, menu, title) else { return };
    let mut c = praat_getMenuCommand(i + 1);
    if c.hidden == si || si && c.unhidable { return; }
    c.hidden = si;
    if praatP_phase() >= praat_READING_BUTTONS { c.toggled = !c.toggled }
    let b = c.button.cosa();
    if b.si() { if si { GuiThing_hide(b) } else { GuiThing_show(b) } }
}
pub fn praat_hideMenuCommand(window: &str, menu: &str, title: &str) { oculta(window, menu, title, true) }
pub fn praat_showMenuCommand(window: &str, menu: &str, title: &str) { oculta(window, menu, title, false) }
/// Para Buttons.txt, en el orden en que se añadieron.
pub fn praat_saveAddedMenuCommands(buffer: &mut String) {
    let mut l: Vec<_> = praat_menuCommands().into_iter().filter(|c| c.uniqueID > 0 && !c.hidden && c.window.is_some() && c.menu.is_some() && c.title.is_some()).collect();
    l.sort_by_key(|c| c.uniqueID);
    for me in l {
        *buffer += &format!("Add menu command... \"{}\" \"{}\" \"{}\" \"{}\" {} {}\n", me.window.as_deref().unwrap(), me.menu.as_deref().unwrap(), me.titulo(), me.after.as_deref().unwrap_or(""), me.depth, me.script.as_deref().unwrap_or(""))
    }
}
pub fn praat_saveToggledMenuCommands(buffer: &mut String) {
    for me in praat_menuCommands() {
        if let (true, Some(w), Some(m), Some(t), 0, None) = (me.toggled, &me.window, &me.menu, &me.title, me.uniqueID, &me.script) { *buffer += &format!("{} menu command... \"{w}\" \"{m}\" {t}\n", if me.hidden { "Hide" } else { "Show" }) }
    }
}

// FIXED BUTTONS
pub fn praat_addFixedButtonCommand_(parent: GuiWindow, title: &str, callback: &str, x: i32, y: i32) {
    let mut me = Praat_Command::nuevo(structPraat_Command { window: Some("Objects".into()), title: Some(title.into()), callback: Some(callback.into()), unhidable: true, noApi: title == "Inspect", ..Default::default() });
    if !batch() {
        let b = GuiButton_create(parent, x, x + 82, -y - Gui_PUSHBUTTON_HEIGHT, -y, title, cb(move |e: GuiButtonEvent| { do_menu(me, e.shiftKeyPressed || e.commandKeyPressed || e.optionKeyPressed); Ok(()) }), 0);
        me.button = Boton::Boton(b);
        GuiThing_setSensitive(b, false);
        GuiThing_show(b);
    }
    // Posición 0: al final, como addItemAtPosition_move.
    inserta(praat_getNumberOfMenuCommands(), me)
}
pub fn praat_sensitivizeFixedButtonCommand(title: &str, sensitive: bool) {
    let mut c = praat_menuCommands().into_iter().find(|c| c.title.as_deref() == Some(title)).unwrap_or_else(|| panic!("Unkown fixed button <<{title}>>"));
    c.executable = sensitive;
    if !batch() && !Melder_backgrounding() { GuiThing_setSensitive(c.button.cosa(), sensitive) }
}
/// Las órdenes que un guion ha añadido a los menús de un editor: menú, título, banderas y guion.
pub fn praat_addCommandsToEditor(windowClassName: &str, mut Editor_addCommandScript: impl FnMut(&str, &str, u32, &str)) {
    for c in praat_menuCommands() { if c.window.as_deref() == Some(windowClassName) { Editor_addCommandScript(c.menu.as_deref().unwrap_or(""), c.titulo(), (c.depth as u32) << 16, c.script.as_deref().unwrap_or("")) } }
}
