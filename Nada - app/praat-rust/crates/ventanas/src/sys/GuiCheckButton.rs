// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiCheckButton.cpp. Copyright (C) 1993-2012-2018,2024 Paul Boersma, 2007-2008 Stefan de Konink, 2010 Franz Brausse, 2013 Tom Naughton.
use crate::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy)]
pub struct GuiCheckButtonEvent { pub toggle: GuiCheckButton }
clase! { structGuiCheckButton as GuiCheckButton : structGuiControl => structGuiThing, structGuiControl; { pub d_valueChangedCallback: Cb<GuiCheckButtonEvent> } }
pub const GuiCheckButton_SET: u32 = 1;
pub const GuiCheckButton_INSENSITIVE: u32 = 2;

pub(crate) fn _GuiWinCheckButton_destroy(widget: GuiObject) { _GuiNativeControl_destroy(widget) }
pub(crate) fn _GuiWinCheckButton_handleClick(widget: GuiObject) {
    let me = GuiCheckButton::de(widget.userData);
    if let Some(f) = me.d_valueChangedCallback.clone() { if let Err(e) = f(GuiCheckButtonEvent { toggle: me }) { Melder_flushError(&e, "") } }
}
pub fn GuiCheckButton_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, buttonText: &str, valueChangedCallback: Cb<GuiCheckButtonEvent>, flags: u32) -> GuiCheckButton {
    let parent = parent.into();
    let mut me = GuiCheckButton::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.d_valueChangedCallback = valueChangedCallback;
    let widget = _Gui_initializeWidget(xmToggleButton, parent.d_widget, buttonText);
    me.d_widget = widget;
    _GuiObject_setUserData(widget, me);
    crea_ventana(widget, 0, &w("button"), &_GuiWin_expandAmpersands(buttonText), WS_CHILD | BS_AUTOCHECKBOX as u32 | WS_CLIPSIBLINGS, 1);
    SetWindowFont(widget.window, theWinGuiNormalLabelFont());
    v_positionInForm(widget, left, right, top, bottom);
    if flags & GuiCheckButton_SET != 0 { _GuiNativeControl_check(widget, true) }
    if flags & GuiCheckButton_INSENSITIVE != 0 { GuiThing_setSensitive(me, false) }
    me
}
pub fn GuiCheckButton_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, buttonText: &str, valueChangedCallback: Cb<GuiCheckButtonEvent>, flags: u32) -> GuiCheckButton {
    let me = GuiCheckButton_create(parent, left, right, top, bottom, buttonText, valueChangedCallback, flags);
    GuiThing_show(me);
    me
}
pub fn GuiCheckButton_getValue(me: GuiCheckButton) -> bool { _GuiNativeControl_getCheck(me.d_widget) }
/// GuiControlBlockValueChangedCallbacks no tiene efecto en Windows: BM_SETCHECK no avisa.
pub fn GuiCheckButton_setValue(me: GuiCheckButton, value: bool) { _GuiNativeControl_check(me.d_widget, value) }
