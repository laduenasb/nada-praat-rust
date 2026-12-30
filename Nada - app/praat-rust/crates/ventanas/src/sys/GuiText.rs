// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiText.cpp. Copyright (C) 1993-2026 Paul Boersma, 2013 Tom Naughton.
//!
//! El foco: Windows solo guarda un foco para todo el escritorio; Praat apunta en cada ventana su campo de texto y se lo da al
//! activarla o al pulsar un botón. El historial (history_add…) no se usa en Windows: allí nadie apunta nada, así que
//! GuiText_undo, GuiText_redo, GuiText_setUndoItem y GuiText_setRedoItem no hacen nada.
use crate::*;
use std::cell::Cell;
use windows_sys::Win32::{Graphics::Gdi::*, UI::Controls::*, UI::Input::KeyboardAndMouse::SetFocus, UI::WindowsAndMessaging::*};

#[derive(Clone, Copy)]
pub struct GuiTextEvent { pub text: GuiText }
clase! { structGuiText as GuiText : structGuiControl => structGuiThing, structGuiControl; { pub d_changedCallback: Cb<GuiTextEvent>, pub flags: u32, pub d_editable: bool } }
pub const GuiText_SCROLLED: u32 = 1;
pub const GuiText_CHARWRAP: u32 = 2;
pub const GuiText_INKWRAP: u32 = 4;
pub const GuiText_ANYWRAP: u32 = GuiText_CHARWRAP | GuiText_INKWRAP;
pub const GuiText_NONEDITABLE: u32 = 8;
/// 10, 12, 14, 18 y 24 puntos.
const ALTURAS: [i32; 5] = [13, 16, 19, 24, 32];
thread_local!(static FUENTES: Cell<[HFONT; 5]> = const { Cell::new([std::ptr::null_mut(); 5]) });
fn fuentes() -> [HFONT; 5] {
    if FUENTES.get()[0].is_null() {
        let f = w("Courier New");
        FUENTES.set(ALTURAS.map(|h| unsafe { CreateFontW(h, 0, 0, 0, 0, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, 0, 0, f.as_ptr()) }));
    }
    FUENTES.get()
}

pub(crate) fn _GuiText_handleFocusReception(widget: GuiObject) {
    let mut shell = widget.shell;
    shell.textFocus = widget;
    let mut g = theGui();
    g.textFocus = widget;
}
pub(crate) fn _GuiText_handleFocusLoss(widget: GuiObject) { let mut g = theGui(); if widget == g.textFocus { g.textFocus = nulo() } }
/// SetFocus manda EN_SETFOCUS, que llama a _GuiText_handleFocusReception.
pub(crate) fn _GuiText_setTheTextFocus(widget: GuiObject) {
    if widget.nulo() || theGui().textFocus == widget || !widget.managed { return; } // perhaps not-yet-managed
    unsafe { SetFocus(widget.window); }
}
pub(crate) fn _GuiText_handleValueChanged(widget: GuiObject) {
    let me = GuiText::de(widget.userData);
    if let Some(f) = me.d_changedCallback.clone() { if let Err(e) = f(GuiTextEvent { text: me }) { Melder_flushError(&e, "") } }
}
pub(crate) fn _GuiText_unmanage(widget: GuiObject) { _GuiText_handleFocusLoss(widget); _GuiNativeControl_hide(widget) }
pub(crate) fn _GuiWinText_destroy(widget: GuiObject) {
    _GuiText_handleFocusLoss(widget);
    let mut shell = widget.shell;
    if widget == shell.textFocus { shell.textFocus = nulo() }
    unsafe { DestroyWindow(widget.window); }
}
pub(crate) fn _GuiWinText_map(widget: GuiObject) { _GuiNativeControl_show(widget) }
/// En unidades de 16 bits, y si hay algo elegido.
fn NativeText_getSelectionRange(me: GuiText) -> (usize, usize, bool) {
    let (mut left, mut right) = (0u32, 0u32);
    unsafe { SendMessageW(me.d_widget.window, EM_GETSEL, &mut left as *mut u32 as usize, &mut right as *mut u32 as isize); }
    (left as usize, right as usize, right > left)
}
fn todo(me: GuiText) -> Vec<u16> {
    unsafe {
        let n = GetWindowTextLengthW(me.d_widget.window);
        let mut b = vec![0u16; n as usize + 2];
        GetWindowTextW(me.d_widget.window, b.as_mut_ptr(), n + 1);
        b
    }
}
fn actualiza(me: GuiText) { unsafe { UpdateWindow(me.d_widget.window); } }

pub fn GuiText_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, flags: u32) -> GuiText {
    let parent = parent.into();
    let mut me = GuiText::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_parent = parent.into();
    me.flags = flags;
    let widget = _Gui_initializeWidget(xmText, parent.d_widget, if flags & GuiText_SCROLLED != 0 { "scrolledText" } else { "text" });
    me.d_widget = widget;
    _GuiObject_setUserData(widget, me);
    me.d_editable = flags & GuiText_NONEDITABLE == 0; // solo lo miran cortar, pegar y borrar: Windows deja escribir
    let parte = flags & GuiText_ANYWRAP != 0;
    let style = WS_CHILD | WS_BORDER | if parte { ES_AUTOVSCROLL } else { ES_AUTOHSCROLL } as u32 | ES_MULTILINE as u32 | WS_CLIPSIBLINGS
        | if flags & GuiText_SCROLLED != 0 { WS_VSCROLL | if parte { 0 } else { WS_HSCROLL } } else { 0 };
    crea_ventana(widget, 0, &w("edit"), "", style, 1);
    SetWindowFont(widget.window, fuentes()[1]);
    unsafe { SendMessageW(widget.window, EM_LIMITTEXT, 0, 0); }
    v_positionInForm(widget, left, right, top, bottom);
    // The first created text widget shall attract the input focus.
    let mut shell = widget.shell;
    if shell.textFocus.nulo() { shell.textFocus = widget }
    me
}
pub fn GuiText_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, flags: u32) -> GuiText {
    let me = GuiText_create(parent, left, right, top, bottom, flags);
    GuiThing_show(me);
    me
}
fn edita(me: GuiText, m: u32) {
    unsafe { SendMessageW(me.d_widget.window, m, 0, 0); } // this will send the EN_CHANGE message
    actualiza(me)
}
pub fn GuiText_copy(me: GuiText) { if NativeText_getSelectionRange(me).2 { unsafe { SendMessageW(me.d_widget.window, WM_COPY, 0, 0); } } }
pub fn GuiText_cut(me: GuiText) { if me.d_editable && NativeText_getSelectionRange(me).2 { edita(me, WM_CUT) } }
pub fn GuiText_paste(me: GuiText) { if me.d_editable { edita(me, WM_PASTE) } }
pub fn GuiText_remove(me: GuiText) { if me.d_editable && NativeText_getSelectionRange(me).2 { edita(me, WM_CLEAR) } }
pub fn GuiText_getSelection(me: GuiText) -> Option<String> {
    let (start, end, hay) = NativeText_getSelectionRange(me);
    hay.then(|| Melder_killReturns(&de_w(&todo(me)[start..end])))
}
pub fn GuiText_getString(me: GuiText) -> String { GuiText_getStringAndSelectionPosition(me).0 }
/// Las posiciones, en letras y con un solo carácter por salto de línea.
pub fn GuiText_getStringAndSelectionPosition(me: GuiText) -> (String, i64, i64) {
    let b = todo(me);
    let (firstW, lastW, _) = NativeText_getSelectionRange(me);
    let sobran = |i: usize, j: usize| (i..j).map(|i| (b[i] == 13 && matches!(b[i + 1], 10 | 0x85)) as i64 + (0xDC00..=0xDFFF).contains(&b[i]) as i64).sum::<i64>();
    let differenceFirst = sobran(0, firstW);
    let differenceLast = differenceFirst + sobran(firstW, lastW);
    (Melder_killReturns(&de_w(&b)), firstW as i64 - differenceFirst, lastW as i64 - differenceLast)
}
pub fn GuiText_replace(me: GuiText, from_pos: i64, to_pos: i64, text: &str) {
    GuiText_setSelection(me, from_pos, to_pos);
    unsafe { SendMessageW(me.d_widget.window, EM_REPLACESEL, 0, w(&con_retornos(text)).as_ptr() as isize); }
    actualiza(me)
}
pub fn GuiText_scrollToSelection(me: GuiText) { unsafe { SendMessageW(me.d_widget.window, EM_SCROLLCARET, 0, 0); } }
pub fn GuiText_setChangedCallback(mut me: GuiText, changedCallback: Cb<GuiTextEvent>) { me.d_changedCallback = changedCallback }
pub fn GuiText_setFontSize(me: GuiText, size: f64) {
    // a trick to update the window. BUG: why doesn't UpdateWindow seem to suffice?
    let (text, first, last) = GuiText_getStringAndSelectionPosition(me);
    GuiText_setString(me, "");
    SetWindowFont(me.d_widget.window, fuentes()[if size <= 10.0 { 0 } else if size <= 12.0 { 1 } else if size <= 14.0 { 2 } else if size <= 18.0 { 3 } else { 4 }]);
    GuiText_setString(me, &text);
    GuiText_setSelection(me, first, last);
}
pub fn GuiText_setSelection(me: GuiText, first: i64, last: i64) {
    if me.d_widget.nulo() { return; }
    let text: Vec<char> = GuiText_getString(me).chars().collect();
    let recorta = |x: i64| x.clamp(0, text.len() as i64) as usize;
    let (first, last) = (recorta(first), recorta(last));
    // De letras y LF a unidades de 16 bits y CR/LF.
    let sobran = |i: usize, j: usize| (i..j).filter(|i| text[*i] == '\n').count() + (i..j).filter(|i| text[*i] as u32 > 0xFFFF).count();
    let delante = sobran(0, first);
    unsafe { SendMessageW(me.d_widget.window, EM_SETSEL, first + delante, (last + delante + sobran(first, last)) as isize); }
    actualiza(me)
}
pub fn GuiText_setString(me: GuiText, text: &str) { unsafe { SetWindowTextW(me.d_widget.window, w(&con_retornos(text)).as_ptr()); } actualiza(me) }
pub fn GuiText_undo(_me: GuiText) {}
pub fn GuiText_redo(_me: GuiText) {}
pub fn GuiText_setUndoItem(_me: GuiText, _item: GuiMenuItem) {}
pub fn GuiText_setRedoItem(_me: GuiText, _item: GuiMenuItem) {}
