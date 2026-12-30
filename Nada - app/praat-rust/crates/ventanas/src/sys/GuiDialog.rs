// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiDialog.cpp. Copyright (C) 1993-2018,2020,2021,2024,2025 Paul Boersma, 2013 Tom Naughton.
use crate::*;
use std::ptr::null_mut;
use windows_sys::core::BOOL;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::UpdateWindow, System::Threading::GetCurrentThreadId, UI::Input::KeyboardAndMouse::*, UI::WindowsAndMessaging::*};
use Arg::*;

clase! { structGuiDialog as GuiDialog : structGuiShell => structGuiThing, structGuiControl, structGuiForm, structGuiShell; {
    pub d_defaultCallback: Cb<()>, pub latestCreatedButtonId: i64, pub clickedButtonId: i64, pub defaultButtonId: i64, pub defaultButton: GuiButton,
} }
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum GuiDialog_Modality { MODELESS, MODAL, BLOCKING }

/// Como en C++, `parent` no llega a Windows: el cuadro no pertenece a ninguna ventana.
pub fn GuiDialog_create(parent: GuiWindow, x: i32, y: i32, width: i32, height: i32, title: &str, goAwayCallback: Cb<()>, modality: GuiDialog_Modality) -> GuiDialog {
    let mut me = GuiDialog::nuevo(Default::default());
    me.d_parent = if parent.si() { parent.into() } else { nulo() };
    me.d_goAwayCallback = if modality == GuiDialog_Modality::BLOCKING { cb(move |()| { let mut me = me; me.clickedButtonId = 0; Ok(()) }) } else { goAwayCallback };
    let conCallback = me.d_goAwayCallback.is_some();
    me.d_xmShell = XmCreateDialogShell(nulo(), "dialogShell");
    XtVaSetValues(me.d_xmShell, &[XmNdeleteResponse(if conCallback { XmDO_NOTHING } else { XmUNMAP }), XmNx(x), XmNy(y)]);
    if conCallback { XmAddWMProtocolCallback(me.d_xmShell, goAway, me.p()) }
    GuiShell_setTitle(me, title);
    me.d_widget = XmCreateForm(me.d_xmShell, "dialog");
    XtVaSetValues(me.d_widget, &[XmNwidth(width), XmNheight(height)]);
    _GuiObject_setUserData(me.d_widget, me);
    XtAddCallback(me.d_widget, Llamada::XmNdestroyCallback, olvida, me.p());
    XtVaSetValues(me.d_widget, &[XmNdialogStyle(if modality >= GuiDialog_Modality::MODAL { XmDIALOG_FULL_APPLICATION_MODAL } else { XmDIALOG_MODELESS }), XmNautoUnmanage(false)]);
    me.d_shell = me.into();
    me
}
/// En Windows nadie llama a esta función: del botón por omisión se encargan los eventos.
pub fn GuiDialog_setDefaultCallback(mut me: GuiDialog, callback: Cb<()>) { me.d_defaultCallback = callback }

unsafe extern "system" fn enumWindowsProc(window: HWND, l: LPARAM) -> BOOL { (*(l as *mut Vec<HWND>)).push(window); 1 }
/// Las demás ventanas del hilo, visibles o no.
pub(crate) fn otras_ventanas(modal: HWND) -> Vec<HWND> {
    let mut v: Vec<HWND> = vec![];
    unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(enumWindowsProc), &mut v as *mut _ as LPARAM); }
    v.retain(|x| *x != modal);
    v
}
/// Espera a que se pulse un botón: 1, 2, 3… según el orden en que se crearon, o 0 si se cerró el cuadro.
pub fn GuiDialog_run(mut me: GuiDialog) -> i64 {
    GuiDialog_setDefaultCallback(me, cb(move |()| { let mut me = me; me.clickedButtonId = me.defaultButtonId; Ok(()) }));
    me.clickedButtonId = -1;
    let modal = me.d_xmShell.window;
    let theOtherWindows = otras_ventanas(modal);
    unsafe {
        for v in &theOtherWindows { EnableWindow(*v, 0); }
        UpdateWindow(modal); // the only way to actually show the contents of the dialog
        if me.defaultButton.si() { SetFocus(me.defaultButton.d_widget.window); } // otherwise, no key-down messages will be received by this window
        loop {
            let mut event: MSG = std::mem::zeroed();
            GetMessageW(&mut event, null_mut(), 0, 0);
            if !event.hwnd.is_null() {
                // Si la ventana pierde el foco y lo recupera, IsDialogMessage ya no atiende la vuelta de carro. This is a HACK.
                if event.message == WM_KEYDOWN && event.wParam as u16 == VK_RETURN && me.defaultButton.si() { me.clickedButtonId = me.defaultButtonId; break; }
                // Los mensajes de otras ventanas se tiran, también los de pintar.
                IsDialogMessageW(modal, &event); // not my d_widget -> window, because that would prevent closing
            }
            if me.clickedButtonId != -1 { break; }
        }
        // Se habilitan todas, también las que ya estaban deshabilitadas.
        for v in &theOtherWindows { EnableWindow(*v, 1); }
    }
    me.clickedButtonId
}
