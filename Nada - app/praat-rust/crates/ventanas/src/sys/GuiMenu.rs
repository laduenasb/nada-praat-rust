// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiMenu.cpp. Copyright (C) 1992-2005,2007-2026 Paul Boersma, 2008 Stefan de Konink, 2010 Franz Brausse, 2013 Tom Naughton.
//! GuiMenu_empty no hace nada en Windows.
use crate::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use Arg::*;

clase! { structGuiMenu as GuiMenu : structGuiThing => structGuiThing; { pub d_menuItem: GuiMenuItem, pub d_cascadeButton: GuiButton, pub d_xmMenuTitle: GuiObject, pub d_xmMenuBar: GuiObject } }

fn _guiMotifMenu_destroyCallback(widget: GuiObject, _me: XtPointer, _call: XtPointer) {
    let mut me = GuiMenu::de(widget.userData);
    if me.nulo() { return; } // we could be destroying me
    me.d_widget = nulo();
    if me.d_cascadeButton.si() { me.d_cascadeButton.d_widget = nulo() }
    if me.d_menuItem.si() { me.d_menuItem.d_widget = nulo() }
}
/// No toca `insensitive`: un menú gris en la barra solo lo sabe Windows.
pub(crate) fn v_setSensitive(me: GuiMenu, sensitive: bool) {
    let parent = me.d_widget.parent;
    if parent.widgetClass == xmMenuBar {
        unsafe {
            EnableMenuItem(parent.nat.handle, me.d_widget.nat.id as u32, MF_BYCOMMAND | if sensitive { MF_ENABLED } else { MF_GRAYED });
            DrawMenuBar(me.d_widget.shell.window);
        }
    } else { XtSetSensitive(me.d_xmMenuTitle, sensitive) }
}
fn nuevo(shell: GuiShell, parent: GuiThing) -> GuiMenu {
    let mut me = GuiMenu::nuevo(Default::default());
    me.clase = Virtual::Menu;
    me.d_shell = shell;
    me.d_parent = parent;
    me
}
fn acaba(me: GuiMenu, boton: GuiObject, flags: u32) {
    if flags & GuiMenu_INSENSITIVE != 0 { XtSetSensitive(boton, false) }
    _GuiObject_setUserData(me.d_widget, me);
    XtAddCallback(me.d_widget, Llamada::XmNdestroyCallback, _guiMotifMenu_destroyCallback, me.p());
}
pub fn GuiMenu_createInWindow(window: GuiWindow, title: &str, flags: u32) -> GuiMenu {
    let mut me = nuevo(window.into(), window.into());
    me.d_xmMenuTitle = XmCreateCascadeButton(window.d_xmMenuBar, title);
    if title == "Help" { XtVaSetValues(window.d_xmMenuBar, &[XmNmenuHelpWidget(me.d_xmMenuTitle)]) }
    me.d_widget = XmCreatePulldownMenu(window.d_xmMenuBar, title);
    XtVaSetValues(me.d_xmMenuTitle, &[XmNsubMenuId(me.d_widget)]);
    XtManageChild(me.d_xmMenuTitle);
    acaba(me, me.d_xmMenuTitle, flags);
    me
}
pub fn GuiMenu_createInMenu(supermenu: GuiMenu, title: &str, flags: u32) -> GuiMenu {
    let mut me = nuevo(supermenu.d_shell, supermenu.into());
    let mut item = GuiMenuItem::nuevo(Default::default());
    item.d_shell = me.d_shell;
    item.d_parent = supermenu.into();
    item.d_menu = me;
    me.d_menuItem = item;
    item.d_widget = XmCreateCascadeButton(supermenu.d_widget, title);
    me.d_widget = XmCreatePulldownMenu(supermenu.d_widget, title);
    XtVaSetValues(item.d_widget, &[XmNsubMenuId(me.d_widget)]);
    XtManageChild(item.d_widget);
    acaba(me, item.d_widget, flags);
    me
}
/// Un botón que abre un menú: los de la lista dinámica de la ventana de objetos.
pub fn GuiMenu_createInForm(form: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, title: &str, flags: u32) -> GuiMenu {
    let form = form.into();
    let mut me = nuevo(form.d_shell, form.into());
    let mut boton = GuiButton::nuevo(Default::default());
    boton.d_shell = me.d_shell;
    boton.d_parent = form.into();
    boton.d_menu = me;
    me.d_cascadeButton = boton;
    let mut neatTitle = title.to_string();
    if let Some(t) = title.strip_suffix('-') { neatTitle = format!("\u{202F}\u{202F}   {t} >") } // narrow spaces for precise alignment
    // En una ventana sin barra de menús, XmCreateMenuBar daría aquí una barra de verdad, como en C++.
    me.d_xmMenuBar = XmCreateMenuBar(form.d_widget, "dynamicSubmenuBar");
    v_positionInForm(me.d_xmMenuBar, left, right, top, bottom);
    boton.d_widget = XmCreateCascadeButton(me.d_xmMenuBar, &neatTitle);
    v_positionInForm(boton.d_widget, 0, right - left - 4, 0, bottom - top);
    me.d_widget = XmCreatePulldownMenu(me.d_xmMenuBar, &neatTitle);
    XtVaSetValues(boton.d_widget, &[XmNsubMenuId(me.d_widget)]);
    XtManageChild(boton.d_widget);
    XtManageChild(me.d_xmMenuBar);
    acaba(me, boton.d_widget, flags);
    me
}
