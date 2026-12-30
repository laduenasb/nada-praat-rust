// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiButton.cpp. Copyright (C) 1993-2008,2010-2020,2024,2026 Paul Boersma, 2007-2008 Stefan de Konink, 2010 Franz Brausse, 2013 Tom Naughton.
use crate::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy)]
pub struct GuiButtonEvent { pub button: GuiButton, pub shiftKeyPressed: bool, pub commandKeyPressed: bool, pub optionKeyPressed: bool }
clase! { structGuiButton as GuiButton : structGuiControl => structGuiThing, structGuiControl; { pub d_activateCallback: Cb<GuiButtonEvent>, pub d_menu: GuiMenu, pub d_sequentalIdInDialog: i64 } }
pub const GuiButton_DEFAULT: u32 = 1;
pub const GuiButton_CANCEL: u32 = 2;
pub const GuiButton_INSENSITIVE: u32 = 4;
pub const GuiButton_ATTRACTIVE: u32 = 8;
pub const GuiButton_MULTILINE: u32 = 16;

pub(crate) fn _GuiWinButton_destroy(widget: GuiObject) {
    let mut shell = widget.shell;
    if widget == shell.defaultButton { shell.defaultButton = nulo() }
    if widget == shell.cancelButton { shell.cancelButton = nulo() }
    _GuiNativeControl_destroy(widget);
}
fn activa(widget: GuiObject, modo: &str) -> bool {
    let me = GuiButton::de(widget.userData);
    let Some(f) = me.d_activateCallback.clone() else { return false };
    if let Err(e) = f(GuiButtonEvent { button: me, shiftKeyPressed: false, commandKeyPressed: false, optionKeyPressed: false }) {
        Melder_flushError(&e, &format!("Your {modo} on button \"{}\" was not completely handled.", widget.name)) // si el widget ha muerto, sin nombre
    }
    true
}
pub(crate) fn _GuiWinButton_handleClick(widget: GuiObject) { activa(widget, "click"); }
/// Responde aunque el botón esté gris: aquí no se mira.
pub(crate) fn _GuiWinButton_tryToHandleShortcutKey(widget: GuiObject) -> bool { activa(widget, "key click") }

/// Sin `activateCallback` es un botón de un cuadro que espera (GuiDialog_run).
pub fn GuiButton_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, buttonText: &str, activateCallback: Cb<GuiButtonEvent>, flags: u32) -> GuiButton {
    let parent = parent.into();
    let mut me = GuiButton::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.d_activateCallback = activateCallback;
    if me.d_activateCallback.is_none() {
        let mut dialog = GuiDialog::de(me.d_shell.p());
        dialog.latestCreatedButtonId += 1;
        me.d_sequentalIdInDialog = dialog.latestCreatedButtonId;
        me.d_activateCallback = cb(move |e: GuiButtonEvent| { let mut d = dialog; d.clickedButtonId = e.button.d_sequentalIdInDialog; Ok(()) });
        if flags & GuiButton_DEFAULT != 0 { dialog.defaultButtonId = me.d_sequentalIdInDialog; dialog.defaultButton = me }
    }
    let widget = _Gui_initializeWidget(xmPushButton, parent.d_widget, buttonText);
    me.d_widget = widget;
    _GuiObject_setUserData(widget, me);
    let style = WS_CHILD | if flags & (GuiButton_DEFAULT | GuiButton_ATTRACTIVE) != 0 { BS_DEFPUSHBUTTON } else { BS_PUSHBUTTON } as u32 | if flags & GuiButton_MULTILINE != 0 { BS_MULTILINE as u32 } else { 0 } | WS_CLIPSIBLINGS;
    crea_ventana(widget, 0, &w("button"), &_GuiWin_expandAmpersands(&widget.name), style, 1);
    SetWindowFont(widget.window, if flags & GuiButton_DEFAULT != 0 { theWinGuiBoldLabelFont() } else { theWinGuiNormalLabelFont() });
    v_positionInForm(widget, left, right, top, bottom);
    let mut form = parent.d_widget;
    let mut shell = form.shell;
    if flags & (GuiButton_DEFAULT | GuiButton_ATTRACTIVE) != 0 { form.defaultButton = widget; shell.defaultButton = widget }
    if flags & GuiButton_CANCEL != 0 { form.cancelButton = widget; shell.cancelButton = widget }
    if flags & GuiButton_INSENSITIVE != 0 { GuiThing_setSensitive(me, false) }
    me
}
pub fn GuiButton_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, buttonText: &str, activateCallback: Cb<GuiButtonEvent>, flags: u32) -> GuiButton {
    let me = GuiButton_create(parent, left, right, top, bottom, buttonText, activateCallback, flags);
    GuiThing_show(me);
    me
}
pub fn GuiButton_setText(mut me: GuiButton, text: &str) { me.d_widget.name = text.into(); _GuiNativeControl_setTitle(me.d_widget) }
