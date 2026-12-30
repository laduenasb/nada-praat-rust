// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiScrollBar.cpp. Copyright (C) 1993-2011,2012,2013,2014,2015,2016,2017,2020,2022 Paul Boersma, 2013 Tom Naughton.
use crate::*;
use Arg::*;

#[derive(Clone, Copy)]
pub struct GuiScrollBarEvent { pub scrollBar: GuiScrollBar }
clase! { structGuiScrollBar as GuiScrollBar : structGuiControl => structGuiThing, structGuiControl; { pub d_valueChangedCallback: Cb<GuiScrollBarEvent> } }
pub const GuiScrollBar_HORIZONTAL: u32 = 1;

pub(crate) fn _GuiWinScrollBar_destroy(widget: GuiObject) { _GuiNativeControl_destroy(widget) }
fn _GuiMotifScrollBar_valueChangedCallback(_widget: GuiObject, me: XtPointer, _call: XtPointer) {
    let me = GuiScrollBar::de(me);
    if let Some(f) = me.d_valueChangedCallback.clone() { if let Err(e) = f(GuiScrollBarEvent { scrollBar: me }) { Melder_flushError(&e, "Scroll not completely handled.") } }
}
/// `v`: mínimo, máximo, valor, tamaño del deslizador, paso y paso de página.
pub fn GuiScrollBar_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, v: [f64; 6], valueChangedCallback: Cb<GuiScrollBarEvent>, flags: u32) -> GuiScrollBar {
    let parent = parent.into();
    let mut me = GuiScrollBar::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.d_valueChangedCallback = valueChangedCallback;
    let h = flags & GuiScrollBar_HORIZONTAL != 0;
    let v = v.map(|x| x as i32);
    // the name is checked for deciding the orientation...
    me.d_widget = XtVaCreateWidget(if h { "horizontalScrollBar" } else { "verticalScrollBar" }, xmScrollBar, parent.d_widget, &[XmNorientation(if h { XmHORIZONTAL } else { XmVERTICAL }),
        XmNminimum(v[0]), XmNmaximum(v[1]), XmNvalue(v[2]), XmNsliderSize(v[3]), XmNincrement(v[4]), XmNpageIncrement(v[5])], false);
    _GuiObject_setUserData(me.d_widget, me);
    v_positionInForm(me.d_widget, left, right, top, bottom);
    for k in [Llamada::XmNvalueChangedCallback, Llamada::XmNdragCallback] { XtAddCallback(me.d_widget, k, _GuiMotifScrollBar_valueChangedCallback, me.p()) }
    me
}
pub fn GuiScrollBar_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, v: [f64; 6], valueChangedCallback: Cb<GuiScrollBarEvent>, flags: u32) -> GuiScrollBar {
    let me = GuiScrollBar_create(parent, left, right, top, bottom, v, valueChangedCallback, flags);
    GuiThing_show(me);
    me
}
/// Lo indefinido se queda como estaba. No llama a nadie.
pub fn GuiScrollBar_set(me: GuiScrollBar, minimum: f64, maximum: f64, value: f64, sliderSize: f64, increment: f64, pageIncrement: f64) {
    if minimum.is_finite() { XtVaSetValues(me.d_widget, &[XmNminimum(minimum as i32)]) }
    if maximum.is_finite() { XtVaSetValues(me.d_widget, &[XmNmaximum(maximum as i32)]) }
    let mut v = XmScrollBarGetValues(me.d_widget);
    for (i, x) in [value, sliderSize, increment, pageIncrement].into_iter().enumerate() { if x.is_finite() { v[i] = x as i32 } }
    XmScrollBarSetValues(me.d_widget, v, false)
}
pub fn GuiScrollBar_getValue(me: GuiScrollBar) -> f64 { XmScrollBarGetValues(me.d_widget)[0] as f64 }
pub fn GuiScrollBar_getSliderSize(me: GuiScrollBar) -> f64 { XmScrollBarGetValues(me.d_widget)[1] as f64 }
