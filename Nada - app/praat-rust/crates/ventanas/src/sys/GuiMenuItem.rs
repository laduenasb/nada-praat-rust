// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiMenuItem.cpp. Copyright (C) 1992-2018,2020,2022-2024,2026 Paul Boersma, 2013 Tom Naughton.
use crate::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use Arg::*;

#[derive(Clone, Copy)]
pub struct GuiMenuItemEvent { pub menuItem: GuiMenuItem, pub shiftKeyPressed: bool, pub commandKeyPressed: bool, pub optionKeyPressed: bool }
clase! { structGuiMenuItem as GuiMenuItem : structGuiThing => structGuiThing; { pub d_menu: GuiMenu, pub d_callback: Cb<GuiMenuItemEvent> } }

/// keyStrings: el nombre de cada tecla en el menú.
fn keyString(acc: u8) -> String {
    const BAJAS: [&str; 29] = ["<-", "->", "Up", "Down", "PAUSE", "Del", "Ins", "Backspace", "Tab", "LineFeed", "Home", "End", "Enter", "PageUp", "PageDown", "Esc", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "Space"];
    match acc {
        4..=32 => BAJAS[acc as usize - 4].into(),
        33..=126 => (acc as char).into(),
        127 => "Del".into(),
        186 => "[".into(), 187 => "]".into(), 188 => ",".into(), 189 => "?".into(), 190 => ".".into(), 191 => "\\".into(), 192 => ";".into(),
        219 => "-".into(), 220 => "`".into(), 221 => "=".into(), 222 => "\'".into(),
        _ => "???".into(),
    }
}
/// El texto de un elemento, con su atajo tras un tabulador.
pub fn textoDeMenu(name: &str, acc: u8, modifiers: i32) -> String {
    let name = _GuiWin_expandAmpersands(name);
    if acc == 0 { return name; }
    let m = |mascara, s| if modifiers & mascara != 0 { s } else { "" };
    format!("{name}\t{}{}{}{}", m(_motif_COMMAND_MASK, "Ctrl+"), m(_motif_OPTION_MASK, "Alt+"), m(_motif_SHIFT_MASK, "Shift+"), keyString(acc))
}
/// ModifyMenu con MF_STRING quita la marca y el gris, como en C++.
pub(crate) fn _GuiWinMenuItem_setText(me: GuiObject) {
    let title = textoDeMenu(&me.name, me.motiff.acceleratorChar, me.motiff.acceleratorModifiers);
    unsafe { ModifyMenuW(me.nat.handle, me.nat.id as u32, MF_BYCOMMAND | MF_STRING, me.nat.id, w(&title).as_ptr()); }
}
fn _guiMotifMenuItem_activateCallback(widget: GuiObject, me: XtPointer, _call: XtPointer) {
    let me = GuiMenuItem::de(me);
    if let Some(f) = me.d_callback.clone() {
        let name = widget.name.clone();
        if let Err(e) = f(GuiMenuItemEvent { menuItem: me, shiftKeyPressed: false, commandKeyPressed: false, optionKeyPressed: false }) {
            Melder_flushError(&e, &format!("Your choice of menu item \"{name}\" was not completely handled."))
        }
    }
}
/// La tecla y los modificadores que salen de unas banderas: (tecla, modificadores).
pub fn atajoDeBanderas(mut flags: u32) -> (u8, i32) {
    let accelerator = flags & 127;
    if accelerator == 0 { return (0, 0); }
    if accelerator >= 32 { flags |= GuiMenu_COMMAND } // for printable characters, the Command key is assumed
    let mut modifiers = 0;
    if flags & GuiMenu_COMMAND != 0 { modifiers |= _motif_COMMAND_MASK }
    if flags & GuiMenu_SHIFT != 0 { modifiers |= _motif_SHIFT_MASK }
    if flags & GuiMenu_OPTION != 0 { modifiers |= _motif_OPTION_MASK }
    if accelerator >= 32 && b"?{}\"<>|_+~".contains(&(accelerator as u8)) { modifiers |= _motif_SHIFT_MASK }
    (accelerator as u8, modifiers)
}
pub fn GuiMenu_addItem(menu: GuiMenu, title: &str, flags: u32, commandCallback: Cb<GuiMenuItemEvent>) -> GuiMenuItem {
    let mut me = GuiMenuItem::nuevo(Default::default());
    me.d_shell = menu.d_shell;
    me.d_parent = menu.into();
    me.d_menu = menu;
    let toggle = flags & (GuiMenu_CHECKBUTTON | GuiMenu_RADIO_FIRST | GuiMenu_RADIO_NEXT | GuiMenu_TOGGLE_ON) != 0;
    // Un título acabado en dos puntos encabeza lo que sigue.
    let neatTitle = if title.ends_with(':') { format!("\u{25BC} {title}") } else { title.into() };
    let mut widget = XtVaCreateWidget(&neatTitle, if toggle { xmToggleButton } else { xmPushButton }, menu.d_widget, &[], true);
    me.d_widget = widget;
    _GuiObject_setUserData(widget, me);
    if flags & GuiMenu_INSENSITIVE != 0 { GuiThing_setSensitive(me, false) }
    if flags & GuiMenu_TOGGLE_ON != 0 { XmToggleButtonGadgetSetState(widget, true, false) }
    let (accelerator, modifiers) = atajoDeBanderas(flags);
    if accelerator != 0 {
        if accelerator < 32 { let mut shell = widget.shell; shell.motiff.shell.lowAccelerators[modifiers as usize] |= 1 << accelerator }
        widget.motiff.acceleratorChar = accelerator;
        widget.motiff.acceleratorModifiers = modifiers;
        // En C++ esto quita la marca o el gris que se acaban de poner: el elemento sale activo hasta el próximo cambio.
        _GuiWinMenuItem_setText(widget);
    }
    me.d_callback = commandCallback;
    XtAddCallback(widget, if toggle { Llamada::XmNvalueChangedCallback } else { Llamada::XmNactivateCallback }, _guiMotifMenuItem_activateCallback, me.p());
    XtAddCallback(widget, Llamada::XmNdestroyCallback, olvida, me.p());
    me
}
pub fn GuiMenu_addSeparator(menu: GuiMenu) -> GuiMenuItem {
    let mut me = GuiMenuItem::nuevo(Default::default());
    me.d_shell = menu.d_shell;
    me.d_parent = menu.into();
    me.d_menu = menu;
    me.d_widget = XtVaCreateWidget("menuSeparator", xmSeparator, menu.d_widget, &[], true);
    XtAddCallback(me.d_widget, Llamada::XmNdestroyCallback, olvida, me.p());
    me
}
pub fn GuiMenuItem_check(me: GuiMenuItem, check: bool) { XmToggleButtonGadgetSetState(me.d_widget, check, false) }
pub fn GuiMenuItem_setText(me: GuiMenuItem, text: &str) { XtVaSetValues(me.d_widget, &[XmNlabelString(text)]) }
