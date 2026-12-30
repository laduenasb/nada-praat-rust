// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiScrolledWindow.cpp. Copyright (C) 1993-2011,2012,2015,2016,2017 Paul Boersma, 2013 Tom Naughton.
use crate::*;
use windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow;

clase! { structGuiScrolledWindow as GuiScrolledWindow : structGuiControl => structGuiThing, structGuiControl; {} }
pub(crate) fn _GuiWinScrolledWindow_destroy(widget: GuiObject) { unsafe { DestroyWindow(widget.window); } }
pub fn GuiScrolledWindow_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, _horizontalScrollbarPersistence: i32, _verticalScrollbarPersistence: i32, _flags: u32) -> GuiScrolledWindow {
    let parent = parent.into();
    let mut me = GuiScrolledWindow::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.d_widget = XmCreateScrolledWindow(parent.d_widget, "scrolledWindow");
    _GuiObject_setUserData(me.d_widget, me);
    v_positionInForm(me.d_widget, left, right, top, bottom);
    me
}
pub fn GuiScrolledWindow_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, h: i32, v: i32, flags: u32) -> GuiScrolledWindow {
    let me = GuiScrolledWindow_create(parent, left, right, top, bottom, h, v, flags);
    GuiThing_show(me);
    me
}
