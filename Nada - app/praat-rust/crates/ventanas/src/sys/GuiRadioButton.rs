// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiRadioButton.cpp. Copyright (C) 1993-2018,2024 Paul Boersma.
use crate::*;
use std::cell::Cell;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy)]
pub struct GuiRadioButtonEvent { pub toggle: GuiRadioButton, pub position: i32 }
clase! { structGuiRadioButton as GuiRadioButton : structGuiControl => structGuiThing, structGuiControl; { pub d_previous: GuiRadioButton, pub d_next: GuiRadioButton, pub d_valueChangedCallback: Cb<GuiRadioButtonEvent> } }
pub const GuiRadioButton_SET: u32 = 1;
pub const GuiRadioButton_INSENSITIVE: u32 = 2;
thread_local!(static latestRadioButton: Cell<GuiRadioButton> = const { Cell::new(nulo()) });

fn _GuiRadioButton_getPosition(mut me: GuiRadioButton) -> i32 {
    let mut position = 1;
    while me.d_previous.si() { position += 1; me = me.d_previous }
    position
}
pub(crate) fn _GuiWinRadioButton_destroy(widget: GuiObject) { _GuiNativeControl_destroy(widget) }
pub(crate) fn _GuiWinRadioButton_handleClick(widget: GuiObject) {
    let me = GuiRadioButton::de(widget.userData);
    GuiRadioButton_set(me);
    if let Some(f) = me.d_valueChangedCallback.clone() { if let Err(e) = f(GuiRadioButtonEvent { toggle: me, position: _GuiRadioButton_getPosition(me) }) { Melder_flushError(&e, "") } }
}
pub fn GuiRadioGroup_begin() { latestRadioButton.set(nulo()) }
pub fn GuiRadioGroup_end() { latestRadioButton.set(nulo()) }
pub fn GuiRadioButton_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, buttonText: &str, valueChangedCallback: Cb<GuiRadioButtonEvent>, flags: u32) -> GuiRadioButton {
    let parent = parent.into();
    let mut me = GuiRadioButton::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.d_valueChangedCallback = valueChangedCallback;
    me.d_previous = latestRadioButton.get();
    let mut widget = _Gui_initializeWidget(xmToggleButton, parent.d_widget, buttonText);
    me.d_widget = widget;
    _GuiObject_setUserData(widget, me);
    widget.isRadioButton = true;
    crea_ventana(widget, 0, &w("button"), &_GuiWin_expandAmpersands(buttonText), WS_CHILD | if widget.parent.radioBehavior { BS_AUTORADIOBUTTON } else { BS_RADIOBUTTON } as u32 | WS_CLIPSIBLINGS, 1);
    SetWindowFont(widget.window, theWinGuiNormalLabelFont());
    v_positionInForm(widget, left, right, top, bottom);
    if flags & GuiRadioButton_SET != 0 { _GuiNativeControl_check(widget, true) }
    if flags & GuiRadioButton_INSENSITIVE != 0 { GuiThing_setSensitive(me, false) }
    if me.d_previous.si() { let mut p = me.d_previous; p.d_next = me }
    latestRadioButton.set(me);
    me
}
pub fn GuiRadioButton_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, buttonText: &str, valueChangedCallback: Cb<GuiRadioButtonEvent>, flags: u32) -> GuiRadioButton {
    let me = GuiRadioButton_create(parent, left, right, top, bottom, buttonText, valueChangedCallback, flags);
    GuiThing_show(me);
    me
}
pub fn GuiRadioButton_getValue(me: GuiRadioButton) -> bool { _GuiNativeControl_getCheck(me.d_widget) }
/// Lo marca y desmarca a sus hermanos.
pub fn GuiRadioButton_set(me: GuiRadioButton) {
    _GuiNativeControl_check(me.d_widget, true);
    let mut s = me.d_previous;
    while s.si() { _GuiNativeControl_check(s.d_widget, false); s = s.d_previous }
    let mut s = me.d_next;
    while s.si() { _GuiNativeControl_check(s.d_widget, false); s = s.d_next }
}
