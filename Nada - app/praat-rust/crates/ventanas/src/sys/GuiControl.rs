// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiControl.cpp y sys/GuiForm.cpp. Copyright (C) 1993-2012,2013,2015,2017,2020,2021,2023 Paul Boersma, 2008 Stefan de Koninck, 2010 Franz Brausse, 2013 Tom Naughton.
use crate::*;
use Arg::*;

clase! { structGuiControl as GuiControl : structGuiThing => structGuiThing; { pub d_blockValueChangedCallbacks: bool } }
clase! { structGuiForm as GuiForm : structGuiControl => structGuiThing, structGuiControl; {} }

/// Posiciones negativas o nulas a la derecha y abajo: se cuentan desde el borde contrario y se estiran con él.
pub fn v_positionInForm(widget: GuiObject, left: i32, right: i32, top: i32, bottom: i32) {
    if left >= 0 {
        if right > 0 { XtVaSetValues(widget, &[XmNx(left), XmNwidth(right - left)]) }
        else { XtVaSetValues(widget, &[XmNleftAttachment(XmATTACH_FORM), XmNleftOffset(left), XmNrightAttachment(XmATTACH_FORM), XmNrightOffset(-right)]) }
    } else { XtVaSetValues(widget, &[XmNrightAttachment(XmATTACH_FORM), XmNrightOffset(-right), XmNwidth(right - left)]) }
    if top >= 0 {
        if bottom > 0 { XtVaSetValues(widget, &[XmNy(top), XmNheight(bottom - top)]) }
        else { XtVaSetValues(widget, &[XmNtopAttachment(XmATTACH_FORM), XmNtopOffset(top), XmNbottomAttachment(XmATTACH_FORM), XmNbottomOffset(-bottom)]) }
    } else { XtVaSetValues(widget, &[XmNbottomAttachment(XmATTACH_FORM), XmNbottomOffset(-bottom), XmNheight(bottom - top)]) }
}
pub fn v_positionInScrolledWindow(widget: GuiObject, width: i32, height: i32) { XtVaSetValues(widget, &[XmNwidth(width), XmNheight(height)]) }
pub fn GuiControl_getX(me: impl Into<GuiControl>) -> i32 { me.into().d_widget.x }
pub fn GuiControl_getY(me: impl Into<GuiControl>) -> i32 { me.into().d_widget.y }
pub fn GuiControl_getWidth(me: impl Into<GuiControl>) -> i32 { me.into().d_widget.width }
pub fn GuiControl_getHeight(me: impl Into<GuiControl>) -> i32 { me.into().d_widget.height }
pub fn GuiControl_move(me: impl Into<GuiControl>, x: i32, y: i32) { XtVaSetValues(me.into().d_widget, &[XmNx(x), XmNy(y)]) }
pub fn GuiControl_setSize(me: impl Into<GuiControl>, width: i32, height: i32) { XtVaSetValues(me.into().d_widget, &[XmNwidth(width), XmNheight(height)]) }

/// `forget (me)`: aquí no hay nada que devolver.
pub(crate) fn olvida(_widget: GuiObject, _me: XtPointer, _call: XtPointer) {}
pub fn GuiForm_createInScrolledWindow(parent: GuiScrolledWindow) -> GuiForm {
    let mut me = GuiForm::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.d_widget = XmCreateForm(parent.d_widget, "menu");
    GuiThing_show(me);
    XtAddCallback(me.d_widget, Llamada::XmNdestroyCallback, olvida, me.p());
    me
}
