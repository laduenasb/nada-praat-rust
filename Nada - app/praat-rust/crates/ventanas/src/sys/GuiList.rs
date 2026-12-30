// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiList.cpp. Copyright (C) 1993-2020,2022,2024,2025 Paul Boersma, 2013 Tom Naughton.
//! Las llamadas de doble pulsación y de desplazamiento se guardan, pero en Windows nadie las usa.
use crate::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy)]
pub struct GuiListEvent { pub list: GuiList }
clase! { structGuiList as GuiList : structGuiControl => structGuiThing, structGuiControl; { pub d_allowMultipleSelection: bool, pub d_selectionChangedCallback: Cb<GuiListEvent>, pub d_doubleClickCallback: Cb<GuiListEvent>, pub d_scrollCallback: Cb<GuiListEvent> } }

pub(crate) fn _GuiWinList_destroy(widget: GuiObject) { unsafe { DestroyWindow(widget.window); } }
pub(crate) fn _GuiWinList_map(widget: GuiObject) { _GuiNativeControl_show(widget) }
pub(crate) fn _GuiWinList_handleClick(widget: GuiObject) {
    let me = GuiList::de(widget.userData);
    if let Some(f) = me.d_selectionChangedCallback.clone() { if let Err(e) = f(GuiListEvent { list: me }) { Melder_flushError(&e, "") } }
}
/// `header` solo se usa en otros sistemas.
pub fn GuiList_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, allowMultipleSelection: bool, _header: Option<&str>) -> GuiList {
    let parent = parent.into();
    let mut me = GuiList::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.d_allowMultipleSelection = allowMultipleSelection;
    let widget = _Gui_initializeWidget(xmList, parent.d_widget, "list");
    me.d_widget = widget;
    _GuiObject_setUserData(widget, me);
    crea_ventana(widget, 0, &w("listbox"), "list", WS_CHILD | WS_BORDER | WS_VSCROLL | LBS_NOTIFY as u32 | WS_CLIPSIBLINGS | if allowMultipleSelection { LBS_EXTENDEDSEL as u32 } else { 0 }, 0);
    SetWindowFont(widget.window, theWinGuiNormalLabelFont());
    v_positionInForm(widget, left, right, top, bottom);
    me
}
pub fn GuiList_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, allowMultipleSelection: bool, header: Option<&str>) -> GuiList {
    let me = GuiList_create(parent, left, right, top, bottom, allowMultipleSelection, header);
    GuiThing_show(me);
    me
}
fn envia(me: GuiList, m: u32, a: isize, b: isize) -> i64 { unsafe { SendMessageW(me.d_widget.window, m, a as usize, b) as i32 as i64 } }
pub fn GuiList_deleteAllItems(me: GuiList) { envia(me, LB_RESETCONTENT, 0, 0); }
pub fn GuiList_deleteItem(me: GuiList, position: i64) { envia(me, LB_DELETESTRING, position as isize - 1, 0); }
pub fn GuiList_deselectAllItems(me: GuiList) { envia(me, LB_SETSEL, 0, -1); }
pub fn GuiList_deselectItem(me: GuiList, position: i64) { envia(me, LB_SETSEL, 0, position as isize - 1); }
pub fn GuiList_getSelectedPositions(me: GuiList) -> Vec<i64> {
    let n = envia(me, LB_GETSELCOUNT, 0, 0);
    if n == 0 { return vec![]; }
    if n == -1 { // single selection
        let selection = envia(me, LB_GETCURSEL, 0, 0);
        return if selection == -1 { vec![] } else { vec![selection + 1] };
    }
    let mut v = vec![0i32; n as usize];
    envia(me, LB_GETSELITEMS, n as isize, v.as_mut_ptr() as isize);
    v.into_iter().map(|i| i as i64 + 1).collect()
}
pub fn GuiList_getBottomPosition(me: GuiList) -> i64 { (envia(me, LB_GETTOPINDEX, 0, 0) + me.d_widget.height as i64 / envia(me, LB_GETITEMHEIGHT, 0, 0)).max(1).min(GuiList_getNumberOfItems(me)) }
pub fn GuiList_getNumberOfItems(me: GuiList) -> i64 { envia(me, LB_GETCOUNT, 0, 0) }
/// En C++ es el índice de Windows, que cuenta desde 0, sin sumarle uno.
pub fn GuiList_getTopPosition(me: GuiList) -> i64 {
    let top = envia(me, LB_GETTOPINDEX, 0, 0).max(1);
    if top > GuiList_getNumberOfItems(me) { 0 } else { top }
}
/// Con posición 0 o negativa, al final.
pub fn GuiList_insertItem(me: GuiList, itemText: &str, position: i64) {
    let t = w(itemText);
    if position <= 0 { envia(me, LB_ADDSTRING, 0, t.as_ptr() as isize); } else { envia(me, LB_INSERTSTRING, position as isize - 1, t.as_ptr() as isize); }
}
/// Pierde la selección de ese elemento.
pub fn GuiList_replaceItem(me: GuiList, itemText: &str, position: i64) {
    envia(me, LB_DELETESTRING, position as isize - 1, 0);
    envia(me, LB_INSERTSTRING, position as isize - 1, w(itemText).as_ptr() as isize);
}
pub fn GuiList_selectItem(me: GuiList, position: i64) {
    if me.d_allowMultipleSelection { envia(me, LB_SETSEL, 1, position as isize - 1); } else { envia(me, LB_SETCURSEL, position as isize - 1, 0); }
}
pub fn GuiList_setTopPosition(me: GuiList, topPosition: i64) { envia(me, LB_SETTOPINDEX, topPosition as isize - 1, 0); }
pub fn GuiList_setSelectionChangedCallback(mut me: GuiList, callback: Cb<GuiListEvent>) { me.d_selectionChangedCallback = callback }
pub fn GuiList_setDoubleClickCallback(mut me: GuiList, callback: Cb<GuiListEvent>) { me.d_doubleClickCallback = callback }
pub fn GuiList_setScrollCallback(mut me: GuiList, callback: Cb<GuiListEvent>) { me.d_scrollCallback = callback }
