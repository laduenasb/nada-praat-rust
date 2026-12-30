// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiThing.cpp y sys/GuiObject.cpp. Copyright (C) 1993-2012,2013,2015,2017,2022,2025 Paul Boersma, 2008 Stefan de Konink, 2010 Franz Brausse.
use crate::*;

/// Qué redefine v_show, v_hide y v_setSensitive.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Virtual { #[default] Nada, Menu, OptionMenu }
#[derive(Default)]
pub struct structGuiThing { pub d_shell: GuiShell, pub d_parent: GuiThing, pub d_widget: GuiObject, pub(crate) clase: Virtual }
pub type GuiThing = Ref<structGuiThing>;

pub fn GuiThing_hide(me: impl Into<GuiThing>) {
    let me = me.into();
    match me.clase { Virtual::Menu => XtUnmanageChild(GuiMenu::de(me.p()).d_xmMenuTitle), _ => XtUnmanageChild(me.d_widget) }
}
pub fn GuiThing_setSensitive(me: impl Into<GuiThing>, sensitive: bool) {
    let me = me.into();
    match me.clase { Virtual::Menu => crate::sys::m_GuiMenu::v_setSensitive(GuiMenu::de(me.p()), sensitive), _ => XtSetSensitive(me.d_widget, sensitive) }
}
pub fn GuiThing_show(me: impl Into<GuiThing>) {
    let me = me.into();
    match me.clase {
        Virtual::Menu => return XtManageChild(GuiMenu::de(me.p()).d_xmMenuTitle),
        Virtual::OptionMenu => return XtManageChild(GuiOptionMenu::de(me.p()).d_xmMenuBar),
        Virtual::Nada => (),
    }
    XtManageChild(me.d_widget);
    let parent = me.d_widget.parent;
    if parent.widgetClass == xmShell { XMapRaised(parent.window) }
}
pub(crate) fn _GuiObject_setUserData<T>(mut widget: GuiObject, me: Ref<T>) { widget.userData = me.p() }
pub fn GuiObject_destroy(widget: GuiObject) { XtDestroyWidget(widget) }
