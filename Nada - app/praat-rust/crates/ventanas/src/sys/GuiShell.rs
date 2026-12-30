// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiShell.cpp. Copyright (C) 1993-2018,2020-2022,2024,2025 Paul Boersma, 2013 Tom Naughton.
use crate::*;
use windows_sys::Win32::{Graphics::Gdi::UpdateWindow, UI::WindowsAndMessaging::SetWindowTextW};

clase! { structGuiShell as GuiShell : structGuiForm => structGuiThing, structGuiControl, structGuiForm; {
    pub d_width: i32, pub d_height: i32, pub d_xmShell: GuiObject, pub d_goAwayCallback: Cb<()>, pub drawingArea: GuiDrawingArea,
} }
pub fn GuiShell_getShellWidth(me: impl Into<GuiShell>) -> i32 { me.into().d_xmShell.width }
pub fn GuiShell_getShellHeight(me: impl Into<GuiShell>) -> i32 { me.into().d_xmShell.height }
pub fn GuiShell_setTitle(me: impl Into<GuiShell>, title: &str) { unsafe { SetWindowTextW(me.into().d_xmShell.window, w(title).as_ptr()); } }
pub fn GuiShell_drain(me: impl Into<GuiShell>, _waitUntilItHasHappened: bool, _allowOtherEvents: bool) { unsafe { UpdateWindow(me.into().d_xmShell.window); } }
/// La cruz de la ventana. En C++ un error aquí se sale del bucle de mensajes; aquí se enseña.
pub(crate) fn goAway(_widget: GuiObject, me: XtPointer, _call: XtPointer) {
    if let Some(f) = GuiShell::de(me).d_goAwayCallback.clone() { if let Err(e) = f(()) { Melder_flushError(&e, "") } }
}
