// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiWindow.cpp. Copyright (C) 1993-2018,2020,2021,2024,2025 Paul Boersma, 2013 Tom Naughton.
//! theGuiTopLowAccelerators solo sirve a menús sin ventana, que en Windows no existen.
use crate::*;
use Arg::*;

clase! { structGuiWindow as GuiWindow : structGuiShell => structGuiThing, structGuiControl, structGuiForm, structGuiShell; { pub d_xmMenuBar: GuiObject } }
pub const GuiWindow_FULLSCREEN: u32 = 1;

pub fn GuiWindow_create(x: i32, y: i32, width: i32, height: i32, _minimumWidth: i32, _minimumHeight: i32, title: &str, goAwayCallback: Cb<()>, flags: u32) -> GuiWindow {
    let mut me = GuiWindow::nuevo(Default::default());
    let conCallback = goAwayCallback.is_some();
    me.d_goAwayCallback = goAwayCallback;
    me.d_xmShell = XmCreateShell(nulo(), if flags & GuiWindow_FULLSCREEN != 0 { "Praatwulgfullscreen" } else { "Praatwulg" });
    XtVaSetValues(me.d_xmShell, &[XmNdeleteResponse(if conCallback { XmDO_NOTHING } else { XmUNMAP })]);
    XtVaSetValues(me.d_xmShell, &[XmNx(x), XmNy(y), XmNwidth(width), XmNheight(height)]);
    if conCallback { XmAddWMProtocolCallback(me.d_xmShell, goAway, me.p()) }
    GuiShell_setTitle(me, title);
    me.d_widget = XmCreateForm(me.d_xmShell, "dialog");
    _GuiObject_setUserData(me.d_widget, me);
    XtAddCallback(me.d_widget, Llamada::XmNdestroyCallback, olvida, me.p());
    XtVaSetValues(me.d_widget, &[XmNdialogStyle(XmDIALOG_MODELESS), XmNautoUnmanage(false)]);
    me.d_width = width;
    me.d_height = height;
    me.d_shell = me.into();
    me
}
pub fn GuiWindow_addMenuBar(mut me: GuiWindow) {
    me.d_xmMenuBar = XmCreateMenuBar(me.d_widget, "menuBar");
    XtVaSetValues(me.d_xmMenuBar, &[XmNleftAttachment(XmATTACH_FORM), XmNrightAttachment(XmATTACH_FORM)]);
    XtManageChild(me.d_xmMenuBar);
}
/// En Windows no hay punto de «sin guardar»: siempre `false`.
pub fn GuiWindow_setDirty(_me: GuiWindow, _dirty: bool) -> bool { false }
