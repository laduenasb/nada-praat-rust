// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiOptionMenu.cpp. Copyright (C) 1993-2018,2020,2021 Paul Boersma, 2007 Stefan de Konink, 2013 Tom Naughton.
use crate::*;
use Arg::*;

clase! { structGuiOptionMenu as GuiOptionMenu : structGuiControl => structGuiThing, structGuiControl; { pub d_value: i32, pub d_options: Vec<GuiMenuItem>, pub d_xmMenuBar: GuiObject, pub d_xmCascadeButton: GuiObject } }

pub fn GuiOptionMenu_init(mut me: GuiOptionMenu, parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, flags: u32) {
    let parent = parent.into();
    me.clase = Virtual::OptionMenu;
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.d_xmMenuBar = XmCreateMenuBar(parent.d_widget, "UiOptionMenu");
    XtVaSetValues(me.d_xmMenuBar, &[XmNx(left - 4), XmNy(top - 4), XmNwidth(right - left + 8), XmNheight(bottom - top + 8)]);
    me.d_xmCascadeButton = XmCreateCascadeButton(me.d_xmMenuBar, "choice");
    me.d_widget = XmCreatePulldownMenu(me.d_xmMenuBar, "choice");
    if flags & GuiMenu_INSENSITIVE != 0 { XtSetSensitive(me.d_widget, false) } // todavía sin botón: no hace nada
    XtVaSetValues(me.d_xmCascadeButton, &[XmNsubMenuId(me.d_widget)]);
    XtManageChild(me.d_xmCascadeButton);
    XtVaSetValues(me.d_xmMenuBar, &[XmNwidth(right - left + 8)]); // BUG: twice?
    XtVaSetValues(me.d_xmCascadeButton, &[XmNx(4), XmNy(4), XmNwidth(right - left), XmNheight(bottom - top)]);
    XtAddCallback(me.d_widget, Llamada::XmNdestroyCallback, olvida, me.p());
}
pub fn GuiOptionMenu_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, flags: u32) -> GuiOptionMenu {
    let me = GuiOptionMenu::nuevo(Default::default());
    GuiOptionMenu_init(me, parent, left, right, top, bottom, flags);
    me
}
pub fn GuiOptionMenu_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, flags: u32) -> GuiOptionMenu {
    let me = GuiOptionMenu_create(parent, left, right, top, bottom, flags);
    GuiThing_show(me);
    me
}
fn cb_optionChanged(w: GuiObject, me: XtPointer, _call: XtPointer) {
    let me = GuiOptionMenu::de(me);
    for item in me.d_options.clone() {
        if item.d_widget == w { XtVaSetValues(me.d_xmCascadeButton, &[XmNlabelString(&w.name)]) }
        XmToggleButtonGadgetSetState(item.d_widget, item.d_widget == w, false);
    }
}
pub fn GuiOptionMenu_addOption(mut me: GuiOptionMenu, text: &str) {
    let mut menuItem = GuiMenuItem::nuevo(Default::default());
    menuItem.d_widget = XtVaCreateWidget(text, xmToggleButton, me.d_widget, &[], true);
    XtAddCallback(menuItem.d_widget, Llamada::XmNvalueChangedCallback, cb_optionChanged, me.p());
    me.d_options.push(menuItem);
}
/// La última opción marcada, contando desde 1; 0 si ninguna.
pub fn GuiOptionMenu_getValue(mut me: GuiOptionMenu) -> i32 {
    me.d_value = me.d_options.iter().rposition(|o| XmToggleButtonGadgetGetState(o.d_widget)).map_or(0, |i| i as i32 + 1);
    me.d_value
}
pub fn GuiOptionMenu_setValue(mut me: GuiOptionMenu, value: i32) {
    for (i, item) in me.d_options.clone().into_iter().enumerate() {
        let elegida = i as i32 + 1 == value;
        XmToggleButtonGadgetSetState(item.d_widget, elegida, false);
        if elegida { XtVaSetValues(me.d_xmCascadeButton, &[XmNlabelString(&item.d_widget.name)]) }
    }
    me.d_value = value;
}
