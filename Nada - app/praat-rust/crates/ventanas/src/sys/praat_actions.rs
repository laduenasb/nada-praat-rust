// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/praat_actions.cpp. Copyright (C) 1992-2018,2020-2026 Paul Boersma.
//! praat_doAction, que usan los guiones, está en praat-ordenes. praat_actions_writeC es de la biblioteca de C.
use crate::*;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::rc::Rc;

const BUTTON_LEFT: i32 = -240;
const BUTTON_RIGHT: i32 = -5;
const BUTTON_VSPACING: i32 = 5;
thread_local! {
    static theActions: RefCell<Vec<Praat_Command>> = const { RefCell::new(vec![]) };
    static praat_writeMenu: Cell<GuiMenu> = const { Cell::new(nulo()) };
    static praat_writeMenuSeparator: Cell<GuiMenuItem> = const { Cell::new(nulo()) };
    static praat_form: Cell<GuiWindow> = const { Cell::new(nulo()) };
    static actionsInvisible: Cell<bool> = const { Cell::new(false) };
    static ULTIMO: Cell<i64> = const { Cell::new(0) };
}
type Clases = [Option<Rc<str>>; 4];
pub fn praat_actions() -> Vec<Praat_Command> { theActions.with(|t| t.borrow().clone()) }
pub fn praat_getNumberOfActions() -> usize { theActions.with(|t| t.borrow().len()) }
/// Desde 1; nulo si no existe.
pub fn praat_getAction(i: usize) -> Praat_Command { theActions.with(|t| t.borrow().get(i.wrapping_sub(1)).copied()).unwrap_or_default() }
pub fn praat_menuSave() -> GuiMenu { praat_writeMenu.get() }
pub(crate) fn olvida_acciones() { theActions.with(|t| t.borrow_mut().clear()); praat_writeMenu.set(nulo()); praat_writeMenuSeparator.set(nulo()); praat_form.set(nulo()); actionsInvisible.set(false); ULTIMO.set(0) }

/// Las tres primeras clases, por nombre y sin huecos. La cuarta se queda donde esté.
pub fn fixSelectionSpecification(c: &mut Clases, n: &mut [i64; 4]) {
    let cambia = |c: &mut Clases, n: &mut [i64; 4], a: usize, b: usize| { c.swap(a, b); n.swap(a, b) };
    if c[0].is_none() && c[1].is_some() { cambia(c, n, 0, 1); n[1] = 0 }
    if c[1].is_none() && c[2].is_some() {
        cambia(c, n, 1, 2);
        n[2] = 0;
        if c[0].is_none() { cambia(c, n, 0, 1); n[1] = 0 }
    }
    let mayor = |c: &Clases, a: usize, b: usize| compara(&c[a], &c[b]) == Ordering::Greater;
    if c[1].is_some() && mayor(c, 0, 1) { cambia(c, n, 0, 1) }
    if c[2].is_some() && mayor(c, 1, 2) {
        cambia(c, n, 1, 2);
        if mayor(c, 0, 1) { cambia(c, n, 0, 1) }
    }
}
fn lookUpMatchingAction(clases: &Clases, title: &str) -> Option<usize> { theActions.with(|t| t.borrow().iter().position(|a| a.clases == *clases && a.title.as_deref() == Some(title))) }
fn nombre(c: &Option<Rc<str>>) -> &str { c.as_deref().unwrap_or("") }

fn praat_addAction4__(mut clases: Clases, mut n: [i64; 4], title: Option<&str>, after: Option<&str>, flags: u32, callback: Option<&str>) -> R<()> {
    let mut a = structPraat_Command::default();
    let mut depth = flags;
    if flags > 7 {
        depth = (flags & GuiMenu_DEPTH(7)) >> 16;
        a.unhidable = flags & GuiMenu_UNHIDABLE != 0;
        a.hidden = flags & GuiMenu_HIDDEN != 0 && !a.unhidable;
        a.attractive = flags & GuiMenu_ATTRACTIVE != 0;
    }
    fixSelectionSpecification(&mut clases, &mut n);
    let t = title.unwrap_or("");
    if callback.is_some() && title.is_none() { return throw(format!("An action command with callback has no title. Classes: {} {} {} {}.", nombre(&clases[0]), nombre(&clases[1]), nombre(&clases[2]), nombre(&clases[3]))); }
    if clases[0].is_none() { return throw(format!("The action command \"{t}\" has no first class.")); }
    let position = match after {
        Some(x) => match lookUpMatchingAction(&clases, x) { Some(i) => i + 1, None => return throw(format!("The action command \"{t}\" cannot be put after \"{x}\",\nbecause the latter command does not exist.")) },
        None => praat_getNumberOfActions(),
    };
    (a.clases, a.n, a.title, a.depth, a.callback) = (clases, n, title.map(Into::into), depth as i32, callback.map(Into::into));
    theActions.with(|t| t.borrow_mut().insert(position, Praat_Command::nuevo(a)));
    Ok(())
}
/// praat_addAction1_ … praat_addAction4_. El atajo de teclado que pudiera llevar no se usa, como en C++.
pub fn praat_addAction_(clases: &[(&str, i64)], title: Option<&str>, after: Option<&str>, flags: u32, callback: Option<&str>) {
    let mut c = Clases::default();
    let mut n = [0; 4];
    for (i, (k, m)) in clases.iter().enumerate() { (c[i], n[i]) = (Some((*k).into()), *m) }
    for (t, f) in alternativas(title, flags) { if let Err(e) = praat_addAction4__(c.clone(), n, t.as_deref(), after, f, callback) { Melder_flushError(&e, "") } }
}

fn deleteDynamicMenu() {
    if praatP_phase() != praat_HANDLING_EVENTS || actionsInvisible.get() { return; }
    for mut a in praat_actions() {
        match a.button {
            Boton::Boton(b) if b.d_widget.subMenuId.si() => GuiObject_destroy(b.d_widget.parent), // un botón de submenú: la fila con el botón y su menú
            Boton::Boton(b) if b.d_parent == praat_form.get().into() => GuiObject_destroy(b.d_widget),
            Boton::Rotulo(b) => GuiObject_destroy(b.d_widget),
            _ => (), // los elementos de menú mueren con su menú
        }
        a.button = Boton::Nada
    }
    let m = praat_writeMenu.get();
    if m.si() {
        let titulo = m.d_xmMenuTitle;
        GuiObject_destroy(titulo);
        GuiObject_destroy(m.d_widget);
        praat_writeMenu.set(GuiMenu_createInWindow(praatP_menuBar(), "Save", 0));
        praat_writeMenuSeparator.set(nulo());
    }
    actionsInvisible.set(true)
}
fn updateDynamicMenu() {
    if praatP_phase() != praat_HANDLING_EVENTS { return; }
    praat_sortActions();
    deleteDynamicMenu();
    praat_show()
}
fn clasesDe(nombres: [&str; 3]) -> R<Clases> {
    let mut c = Clases::default();
    for (i, n) in nombres.iter().enumerate() { if !n.is_empty() { programa().clase(n)?; c[i] = Some((*n).into()) } }
    Ok(c)
}
pub fn praat_addActionScript(nombres: [&str; 3], n: [i64; 3], title: &str, after: &str, depth: i64, script: &str) -> R<()> {
    (|| {
        let mut clases = clasesDe(nombres)?;
        let mut n = [n[0], n[1], n[2], 0];
        fixSelectionSpecification(&mut clases, &mut n);
        if !script.is_empty() && title.is_empty() { return throw(format!("Command with callback has no title. Classes: {} {} {}.", nombres[0], nombres[1], nombres[2])); }
        if nombres[0].is_empty() { return throw(format!("Command \"{title}\" has no first class.")); }
        // If the button already exists, remove it. Si estaba a la vista se queda en la ventana, tapado por los nuevos, como en C++.
        if let Some(i) = lookUpMatchingAction(&clases, title) { theActions.with(|t| t.borrow_mut().remove(i)); }
        let position = if after.is_empty() { None } else { lookUpMatchingAction(&clases, after).map(|i| i + 1) }.unwrap_or(praat_getNumberOfActions());
        ULTIMO.set(ULTIMO.get() + (praatP_phase() >= praat_READING_BUTTONS) as i64);
        let a = structPraat_Command {
            clases, n, title: Some(title.to_string()).filter(|t| !t.is_empty()), depth: depth as i8 as i32, callback: if script.is_empty() { None } else { Some(DO_RunTheScriptFromAnyAddedMenuCommand.into()) },
            script: if script.is_empty() { None } else { Some(rutaCompleta(script)) }, after: Some(after.to_string()).filter(|t| !t.is_empty()), phase: praatP_phase(),
            uniqueID: if praatP_phase() >= praat_READING_BUTTONS { ULTIMO.get() } else { 0 }, added: true, ..Default::default()
        };
        theActions.with(|t| t.borrow_mut().insert(position, Praat_Command::nuevo(a)));
        updateDynamicMenu();
        Ok(())
    })().or_else(|e: MelderError| throw(format!("{}\nPraat: script action not added.", e.0.trim_end_matches('\n'))))
}
fn listaDeClases(c: &Clases) -> String { c.iter().flatten().map(|x| &**x).collect::<Vec<_>>().join(" & ") }
pub fn praat_removeAction(nombres: &[&str], title: &str) -> R<()> {
    let mut c = Clases::default();
    for (i, k) in nombres.iter().enumerate() { if !k.is_empty() { c[i] = Some((*k).into()) } }
    fixSelectionSpecification(&mut c, &mut [0; 4]);
    match lookUpMatchingAction(&c, title) {
        Some(i) => { theActions.with(|t| t.borrow_mut().remove(i)); Ok(()) }
        // Con menos de tres clases, C++ sigue aquí un puntero nulo.
        None => throw(format!("Action command \"{}: {title}\" not found.\nPraat: action not removed.", listaDeClases(&c))),
    }
}
pub fn praat_removeAction_classNames(nombres: [&str; 3], title: &str) -> R<()> {
    clasesDe(nombres).and_then(|_| praat_removeAction(&nombres, title)).or_else(|e| throw(format!("{}\nPraat: action not removed.", e.0.trim_end_matches('\n'))))?;
    updateDynamicMenu();
    Ok(())
}
fn oculta(nombres: [&str; 3], title: &str, si: bool) -> R<()> {
    let fin = if si { "Praat: action not hidden." } else { "Praat: action not shown." };
    let mut c = clasesDe(nombres).or_else(|e| throw(format!("{}\n{fin}", e.0.trim_end_matches('\n'))))?;
    fixSelectionSpecification(&mut c, &mut [0; 4]);
    let Some(i) = lookUpMatchingAction(&c, title) else { return throw(format!("{} command \"{}: {title}\" not found.\n{fin}\n{fin}", if si { "Praat: action" } else { "Action" }, listaDeClases(&c))) };
    let mut a = praat_getAction(i + 1);
    // Aquí `unhidable` no cuenta.
    if a.hidden != si {
        a.hidden = si;
        if praatP_phase() >= praat_READING_BUTTONS { a.toggled = !a.toggled }
        updateDynamicMenu()
    }
    Ok(())
}
pub fn praat_hideAction_classNames(nombres: [&str; 3], title: &str) -> R<()> { oculta(nombres, title, true) }
pub fn praat_showAction_classNames(nombres: [&str; 3], title: &str) -> R<()> { oculta(nombres, title, false) }

/// Por clases; las órdenes de Daata, que valen para todo, van delante.
pub fn praat_sortActions() {
    theActions.with(|t| t.borrow_mut().sort_by(|a, b| {
        let daata = |c: &Praat_Command| c.clases[0].as_deref() != Some("Daata");
        daata(a).cmp(&daata(b)).then_with(|| a.clases[..3].cmp(&b.clases[..3]))
    }))
}
/// Cuántos objetos de cada clase pide la orden y si la selección es justo esa. El segundo dice si además cuadran los números.
fn encaja(a: Praat_Command) -> (bool, bool) {
    let total = praat_numberOfSelected(None);
    let mut suma = 0;
    let mut cuadra = true;
    for i in 0..4 {
        let Some(k) = &a.clases[i] else { if i == 0 { return (false, false) } else { continue } };
        // «Daata» solo vale por cualquier clase en primer lugar.
        let s = if i == 0 && &**k == "Daata" { total } else { praat_numberOfSelected(Some(k)) };
        if s == 0 { return (false, false); }
        cuadra &= a.n[i] == 0 || s == a.n[i];
        suma += s
    }
    (suma == total, suma == total && cuadra)
}
/// Lo que hay que comprobar al pulsar OK en un formulario que lleva un rato abierto.
pub fn allowExecutionHook(callback: &str) -> R<bool> {
    let l: Vec<_> = praat_actions().into_iter().filter(|a| a.callback.as_deref() == Some(callback)).collect();
    if l.iter().any(|a| encaja(*a).1) { return Ok(true); }
    let [me] = l[..] else { return throw("Selection changed!") };
    let mut s = String::from("Selection changed! It should be:");
    for i in 0..4 {
        let Some(k) = &me.clases[i] else { continue };
        let n = me.n[i];
        s += &format!("\n   {} {} {}", match n { 1 => "one", 2 => "two", 3 => "three", _ => "any number of" }, if &**k == "Daata" { "" } else { k }, if n == 1 { "object" } else { "objects" });
    }
    throw(s)
}
fn do_menu(me: Praat_Command, isModified: bool) {
    let r = if me.esGuion() {
        UiHistory_write("\nrunScript: ");
        programa().guion(me.script.as_deref().unwrap_or(""))
    } else {
        let f = me.callback.clone().unwrap_or_default();
        if !me.titulo().contains("...") { UiHistory_write("\n"); UiHistory_write(me.titulo()) }
        let g = f.clone();
        Ui_setAllowExecutionHook(Some(Rc::new(move || allowExecutionHook(&g))));
        let r = praat_llama(true, &f, me.titulo(), isModified);
        Ui_setAllowExecutionHook(None);
        r
    };
    if let Err(e) = r { Melder_flushError(&e, &format!("Command \"{}\" not executed.", me.titulo())) }
    praat_updateSelection()
}
/// Rehace el menú dinámico para lo que está seleccionado.
pub fn praat_actions_show() {
    let trabaja = !batch() && !Melder_backgrounding();
    if !batch() {
        deleteDynamicMenu();
        if trabaja {
            GuiThing_setSensitive(praat_writeMenu.get(), false);
            if praat_writeMenuSeparator.get().si() { GuiThing_hide(praat_writeMenuSeparator.get()) }
            if praat_numberOfSelected(None) != 0 { GuiThing_setSensitive(praat_writeMenu.get(), true) }
        }
    }
    let l = praat_actions();
    for a in &l {
        let mut a = *a;
        let (vale, cuadra) = encaja(a);
        a.visible = vale && !a.hidden;
        a.executable = cuadra && a.callback.is_some(); // separators are not executable
    }
    if !trabaja { return; }
    actionsInvisible.set(false);
    let form = praat_form.get();
    let (mut currentSubmenu1, mut currentSubmenu2): (GuiMenu, GuiMenu) = (nulo(), nulo());
    let mut writeMenuGoingToSeparate = false;
    let mut y = Machine_getMenuBarBottom() + 10;
    for (i, me) in l.iter().enumerate() {
        let mut me = *me;
        // prevent attachment of later deep actions to earlier submenus after removal of label
        if me.depth == 0 { currentSubmenu1 = nulo() }
        if me.depth <= 1 { currentSubmenu2 = nulo() }
        if !me.visible { continue; }
        let rotulo = me.rotulo();
        if me.callback.is_some() {
            let mut parentMenu = if me.depth > 1 && currentSubmenu2.si() { currentSubmenu2 } else if me.depth > 0 { currentSubmenu1 } else { nulo() };
            if ["Save ", "Write ", "Append to ", "Export "].iter().any(|p| me.titulo().starts_with(p)) {
                parentMenu = praat_writeMenu.get();
                if praat_writeMenuSeparator.get().nulo() {
                    if writeMenuGoingToSeparate { praat_writeMenuSeparator.set(GuiMenu_addSeparator(parentMenu)) } else if me.titulo() == "Save as binary file..." { writeMenuGoingToSeparate = true }
                }
            }
            me.button = if parentMenu.si() {
                Boton::Item(GuiMenu_addItem(parentMenu, &rotulo, if me.executable { 0 } else { GuiMenu_INSENSITIVE }, cb(move |e: GuiMenuItemEvent| { do_menu(me, e.shiftKeyPressed || e.commandKeyPressed || e.optionKeyPressed); Ok(()) })))
            } else {
                let flags = if me.executable { 0 } else { GuiButton_INSENSITIVE } | if me.attractive { GuiButton_ATTRACTIVE } else { 0 };
                y += Gui_PUSHBUTTON_HEIGHT + BUTTON_VSPACING;
                Boton::Boton(GuiButton_createShown(form, BUTTON_LEFT, BUTTON_RIGHT, y - Gui_PUSHBUTTON_HEIGHT - BUTTON_VSPACING, y - BUTTON_VSPACING, &rotulo, cb(move |e: GuiButtonEvent| { do_menu(me, e.shiftKeyPressed || e.commandKeyPressed || e.optionKeyPressed); Ok(()) }), flags))
            }
        } else if l.get(i + 1).is_none_or(|a| a.depth == 0) {
            // Sin nada debajo: un rótulo.
            me.button = Boton::Rotulo(GuiLabel_createShown(form, BUTTON_LEFT, BUTTON_RIGHT, y, y + Gui_LABEL_HEIGHT, &rotulo, 0));
            y += Gui_LABEL_HEIGHT + BUTTON_VSPACING
        } else if me.titulo().is_empty() || me.titulo().starts_with('-') {
            // these separators are not shown in a flattened menu
            if currentSubmenu1.si() || currentSubmenu2.si() {
                let b = GuiMenu_addSeparator(if currentSubmenu2.si() { currentSubmenu2 } else { currentSubmenu1 });
                GuiThing_show(b);
                me.button = Boton::Item(b)
            }
        } else if me.depth == 0 || currentSubmenu1.nulo() {
            currentSubmenu1 = GuiMenu_createInForm(form, BUTTON_LEFT, BUTTON_RIGHT, y, y + Gui_PUSHBUTTON_HEIGHT, &rotulo, 0);
            y += Gui_PUSHBUTTON_HEIGHT + BUTTON_VSPACING;
            me.button = Boton::Boton(currentSubmenu1.d_cascadeButton);
            GuiThing_show(currentSubmenu1.d_cascadeButton)
        } else {
            currentSubmenu2 = GuiMenu_createInMenu(currentSubmenu1, &rotulo, 0);
            me.button = Boton::Item(currentSubmenu2.d_menuItem);
            GuiThing_show(currentSubmenu2.d_menuItem)
        }
    }
}
pub fn praat_actions_createWriteMenu(window: GuiWindow) { if !batch() { praat_writeMenu.set(GuiMenu_createInWindow(window, "Save", GuiMenu_INSENSITIVE)) } }
pub fn praat_actions_createDynamicMenu(window: GuiWindow) { if !batch() { praat_form.set(window) } }
fn oVacio(c: &Option<Rc<str>>) -> &str { c.as_deref().unwrap_or("\"\"") }
/// Para Buttons.txt, en el orden en que se añadieron.
pub fn praat_saveAddedActions(buffer: &mut String) {
    let mut l: Vec<_> = praat_actions().into_iter().filter(|a| a.uniqueID > 0 && !a.hidden && a.title.is_some()).collect();
    l.sort_by_key(|a| a.uniqueID);
    for me in l {
        *buffer += &format!("Add action command... {} {} {} {} {} {} \"{}\" \"{}\" {} {}\n", oVacio(&me.clases[0]), me.n[0], oVacio(&me.clases[1]), me.n[1], oVacio(&me.clases[2]), me.n[2],
            me.titulo(), me.after.as_deref().unwrap_or(""), me.depth, me.script.as_deref().unwrap_or(""))
    }
}
pub fn praat_saveToggledActions(buffer: &mut String) {
    for me in praat_actions() {
        if me.toggled && me.title.is_some() && me.uniqueID == 0 && me.script.is_none() { *buffer += &format!("{} action command... {} {} {} {}\n", if me.hidden { "Hide" } else { "Show" }, oVacio(&me.clases[0]), oVacio(&me.clases[1]), oVacio(&me.clases[2]), me.titulo()) }
    }
}
