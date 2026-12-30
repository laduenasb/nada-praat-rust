// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiLabel.cpp. Copyright (C) 1993-2008,2010-2018,2020,2024 Paul Boersma, 2007 Stefan de Konink.
use crate::*;
use windows_sys::Win32::{System::SystemServices::*, UI::WindowsAndMessaging::*};

clase! { structGuiLabel as GuiLabel : structGuiControl => structGuiThing, structGuiControl; {} }
pub const GuiLabel_CENTRE: u32 = 1;
pub const GuiLabel_RIGHT: u32 = 2;
pub const GuiLabel_BOLD: u32 = 4;
pub const GuiLabel_MULTILINE: u32 = 8;

pub(crate) fn _GuiWinLabel_destroy(widget: GuiObject) { _GuiNativeControl_destroy(widget) }
pub fn GuiLabel_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, labelText: &str, flags: u32) -> GuiLabel {
    let parent = parent.into();
    let mut me = GuiLabel::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    let widget = _Gui_initializeWidget(xmLabel, parent.d_widget, labelText);
    me.d_widget = widget;
    _GuiObject_setUserData(widget, me);
    let style = WS_CHILD | if flags & GuiLabel_RIGHT != 0 { SS_RIGHT } else if flags & GuiLabel_CENTRE != 0 { SS_CENTER } else { SS_LEFT } | if flags & GuiLabel_MULTILINE != 0 { 0 } else { SS_CENTERIMAGE };
    crea_ventana(widget, 0, &w("static"), &_GuiWin_expandAmpersands(&widget.name), style, 1);
    SetWindowFont(widget.window, if flags & GuiLabel_BOLD != 0 { theWinGuiBoldLabelFont() } else { theWinGuiNormalLabelFont() });
    v_positionInForm(widget, left, right, top, bottom);
    me
}
pub fn GuiLabel_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, labelText: &str, flags: u32) -> GuiLabel {
    let me = GuiLabel_create(parent, left, right, top, bottom, labelText, flags);
    GuiThing_show(me);
    me
}
pub fn GuiLabel_setText(mut me: GuiLabel, text: &str) { me.d_widget.name = text.into(); _GuiNativeControl_setTitle(me.d_widget) }
