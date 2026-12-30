// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiScale.cpp y sys/GuiProgressBar.cpp. Copyright (C) 1993-2011,2012,2015,2016,2017,2026 Paul Boersma, 2020 David Weenink.
use crate::*;
use Arg::*;
use windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow;

clase! { structGuiScale as GuiScale : structGuiControl => structGuiThing, structGuiControl; {} }
clase! { structGuiProgressBar as GuiProgressBar : structGuiControl => structGuiThing, structGuiControl; {} }
pub(crate) fn _GuiWinScale_destroy(widget: GuiObject) { unsafe { DestroyWindow(widget.window); } }
fn escala<T>(me: Ref<T>, parent: GuiForm, left: i32, right: i32, top: i32, bottom: i32, minimum: i32, maximum: i32, value: i32) -> GuiObject {
    let widget = XmCreateScale(parent.d_widget, "scale");
    _GuiObject_setUserData(widget, me);
    v_positionInForm(widget, left, right, top, bottom);
    XtVaSetValues(widget, &[XmNorientation(XmHORIZONTAL), XmNminimum(minimum), XmNmaximum(maximum), XmNvalue(value)]);
    widget
}
/// La barra nativa va siempre de 0 a 10000, sea cual sea el máximo.
pub fn GuiScale_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, minimum: i32, maximum: i32, value: i32, _flags: u32) -> GuiScale {
    let parent = parent.into();
    let mut me = GuiScale::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.d_widget = escala(me, parent, left, right, top, bottom, minimum, maximum, value);
    me
}
pub fn GuiScale_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, minimum: i32, maximum: i32, value: i32, flags: u32) -> GuiScale {
    let me = GuiScale_create(parent, left, right, top, bottom, minimum, maximum, value, flags);
    GuiThing_show(me);
    me
}
pub fn GuiScale_setValue(me: GuiScale, value: i32) { XmScaleSetValue(me.d_widget, value) }
pub fn GuiProgressBar_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, _flags: u32) -> GuiProgressBar {
    let parent = parent.into();
    let mut me = GuiProgressBar::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.d_widget = escala(me, parent, left, right, top, bottom, 0, 10000, 0);
    me
}
pub fn GuiProgressBar_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, flags: u32) -> GuiProgressBar {
    let me = GuiProgressBar_create(parent, left, right, top, bottom, flags);
    GuiThing_show(me);
    me
}
/// Melder_iround es floor (x + 0.5).
pub fn GuiProgressBar_setValue(me: GuiProgressBar, value: f64) { XmScaleSetValue(me.d_widget, (value * 10000.0 + 0.5).floor() as i32) }
