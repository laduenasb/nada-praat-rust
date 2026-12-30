// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiDrawingArea.cpp. Copyright (C) 1993-2018,2020-2023,2025,2026 Paul Boersma, 2008 Stefan de Konink, 2010 Franz Brausse, 2013 Tom Naughton.
use crate::*;
use windows_sys::Win32::{Graphics::Gdi::*, UI::Input::KeyboardAndMouse::*, UI::WindowsAndMessaging::*};

/// x, y, width y height se quedan a cero en Windows.
#[derive(Clone, Copy)]
pub struct GuiDrawingArea_ExposeEvent { pub widget: GuiDrawingArea, pub x: i32, pub y: i32, pub width: i32, pub height: i32 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { CLICK, DRAG, DROP }
#[derive(Clone, Copy)]
pub struct GuiDrawingArea_MouseEvent { pub widget: GuiDrawingArea, pub x: i32, pub y: i32, pub phase: Phase, pub shiftKeyPressed: bool, pub commandKeyPressed: bool, pub optionKeyPressed: bool }
impl GuiDrawingArea_MouseEvent {
    pub fn isClick(&self) -> bool { self.phase == Phase::CLICK }
    pub fn isDrag(&self) -> bool { self.phase == Phase::DRAG }
    pub fn isDrop(&self) -> bool { self.phase == Phase::DROP }
    pub fn isLeftBottomFunctionKeyPressed(&self) -> bool { if theCommandKeyIsToTheLeftOfTheOptionKey { self.commandKeyPressed } else { self.optionKeyPressed } }
    pub fn isRightBottomFunctionKeyPressed(&self) -> bool { if theCommandKeyIsToTheLeftOfTheOptionKey { self.optionKeyPressed } else { self.commandKeyPressed } }
}
#[derive(Clone, Copy)]
pub struct GuiDrawingArea_KeyEvent { pub widget: GuiDrawingArea, pub key: u32, pub shiftKeyPressed: bool, pub commandKeyPressed: bool, pub optionKeyPressed: bool }
#[derive(Clone, Copy)]
pub struct GuiDrawingArea_ResizeEvent { pub widget: GuiDrawingArea, pub width: i32, pub height: i32 }
/// delta positivo acerca, negativo aleja.
#[derive(Clone, Copy)]
pub struct GuiDrawingArea_ZoomEvent { pub widget: GuiDrawingArea, pub delta: f64 }
pub const MAXIMUM_NUMBER_OF_GRAPHICSES: usize = 10;
clase! { structGuiDrawingArea as GuiDrawingArea : structGuiControl => structGuiThing, structGuiControl; {
    pub d_horizontalScrollBar: GuiScrollBar, pub d_verticalScrollBar: GuiScrollBar, // for swiping
    pub d_exposeCallback: Cb<GuiDrawingArea_ExposeEvent>, pub mouseCallback: Cb<GuiDrawingArea_MouseEvent>, pub d_keyCallback: Cb<GuiDrawingArea_KeyEvent>,
    pub d_resizeCallback: Cb<GuiDrawingArea_ResizeEvent>, pub d_zoomCallback: Cb<GuiDrawingArea_ZoomEvent>,
    /// En C++, graphicses [1..numberOfGraphicses].
    pub graphicses: Vec<GraphicsScreen>,
} }
fn llama<E>(f: Cb<E>, event: E, mensaje: &str) { if let Some(f) = f { if let Err(e) = f(event) { Melder_flushError(&e, mensaje) } } }

pub(crate) fn _GuiWinDrawingArea_destroy(widget: GuiObject) { unsafe { DestroyWindow(widget.window); } }
/// Dibuja en una imagen y la copia de una vez. Todos los Graphics del área pintan en la misma.
pub(crate) fn _GuiWinDrawingArea_update(widget: GuiObject) {
    let me = GuiDrawingArea::de(widget.userData);
    let Some(&graphics) = me.graphicses.first() else {
        // En C++, un área sin Graphics se cierra aquí con un puntero nulo.
        unsafe { ValidateRect(widget.window, std::ptr::null()); }
        return;
    };
    unsafe {
        let saveContext = graphics.d_gdiGraphicsContext;
        let memoryDC = CreateCompatibleDC(saveContext);
        let memoryBitmap = CreateCompatibleBitmap(saveContext, widget.width, widget.height);
        let antes = SelectObject(memoryDC, memoryBitmap);
        SetBkMode(memoryDC, TRANSPARENT as i32); // not the default!
        SelectObject(memoryDC, GetStockObject(BLACK_PEN));
        SelectObject(memoryDC, GetStockObject(BLACK_BRUSH));
        SetTextAlign(memoryDC, TA_LEFT | TA_BASELINE | TA_NOUPDATECP); // baseline is not the default!
        for mut g in me.graphicses.iter().copied() { g.d_gdiGraphicsContext = memoryDC }
        llama(me.d_exposeCallback.clone(), GuiDrawingArea_ExposeEvent { widget: me, x: 0, y: 0, width: 0, height: 0 }, "Redrawing not completed");
        for mut g in me.graphicses.iter().copied() { g.d_gdiGraphicsContext = saveContext }
        BitBlt(graphics.d_gdiGraphicsContext, 0, 0, widget.width, widget.height, memoryDC, 0, 0, SRCCOPY);
        SelectObject(memoryDC, antes); // en C++ se borra la imagen aún elegida, y no se devuelve hasta borrar el DC
        DeleteObject(memoryBitmap);
        DeleteDC(memoryDC);
        ValidateRect(widget.window, std::ptr::null());
    }
}
pub(crate) fn _GuiWinDrawingArea_handleMouse(widget: GuiObject, phase: Phase, x: i32, y: i32) {
    let me = GuiDrawingArea::de(widget.userData);
    let event = GuiDrawingArea_MouseEvent { widget: me, x, y, phase, shiftKeyPressed: pulsada(VK_SHIFT), optionKeyPressed: pulsada(VK_MENU), commandKeyPressed: pulsada(VK_CONTROL) };
    llama(me.mouseCallback.clone(), event, match phase {
        Phase::CLICK => "Mouse click not completely handled.",
        Phase::DRAG => "Mouse drag not completely handled.",
        Phase::DROP => "Mouse drop not completely handled.",
    })
}
/// `kar` es una unidad de 16 bits: fuera del plano básico llegan dos.
pub(crate) fn _GuiWinDrawingArea_handleKey(widget: GuiObject, kar: u16) {
    let me = GuiDrawingArea::de(widget.userData);
    let event = GuiDrawingArea_KeyEvent { widget: me, key: kar as u32, shiftKeyPressed: pulsada(VK_SHIFT), optionKeyPressed: pulsada(VK_MENU), commandKeyPressed: pulsada(VK_CONTROL) };
    llama(me.d_keyCallback.clone(), event, "Key press not completely handled.")
}
pub(crate) fn _GuiWinDrawingArea_shellResize(widget: GuiObject) {
    let me = GuiDrawingArea::de(widget.userData);
    llama(me.d_resizeCallback.clone(), GuiDrawingArea_ResizeEvent { widget: me, width: widget.width, height: widget.height }, "Window resizing not completely handled.")
}
pub(crate) fn _GuiWinDrawingArea_handleZoom(widget: GuiObject, delta: f64) {
    let me = GuiDrawingArea::de(widget.userData);
    llama(me.d_zoomCallback.clone(), GuiDrawingArea_ZoomEvent { widget: me, delta }, "Zoom not completely handled.")
}

/// Los cinco avisos de un área de dibujo.
#[derive(Clone, Default)]
pub struct Avisos { pub expose: Cb<GuiDrawingArea_ExposeEvent>, pub mouse: Cb<GuiDrawingArea_MouseEvent>, pub key: Cb<GuiDrawingArea_KeyEvent>, pub resize: Cb<GuiDrawingArea_ResizeEvent>, pub zoom: Cb<GuiDrawingArea_ZoomEvent> }
fn nueva(parent: GuiControl, a: Avisos) -> GuiDrawingArea {
    let mut me = GuiDrawingArea::nuevo(Default::default());
    me.d_shell = parent.d_shell;
    me.d_shell.drawingArea = me;
    me.d_parent = parent.into();
    (me.d_exposeCallback, me.mouseCallback, me.d_keyCallback, me.d_resizeCallback, me.d_zoomCallback) = (a.expose, a.mouse, a.key, a.resize, a.zoom);
    me.d_widget = _Gui_initializeWidget(xmDrawingArea, parent.d_widget, "drawingArea");
    _GuiObject_setUserData(me.d_widget, me);
    crea_ventana(me.d_widget, 0, &_GuiWin_getDrawingAreaClassName(), "drawingArea", WS_CHILD | WS_BORDER | WS_CLIPSIBLINGS, 0);
    me
}
fn atrae_foco(me: GuiDrawingArea) {
    let mut shell = me.d_widget.shell;
    if shell.textFocus.nulo() { shell.textFocus = me.d_widget } // even if not-yet-managed. But in that case it will not receive global focus
}
pub fn GuiDrawingArea_create(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, avisos: Avisos, _flags: u32) -> GuiDrawingArea {
    let me = nueva(parent.into().into(), avisos);
    v_positionInForm(me.d_widget, left, right, top, bottom);
    atrae_foco(me);
    me
}
pub fn GuiDrawingArea_createShown(parent: impl Into<GuiForm>, left: i32, right: i32, top: i32, bottom: i32, avisos: Avisos, flags: u32) -> GuiDrawingArea {
    let me = GuiDrawingArea_create(parent, left, right, top, bottom, avisos, flags);
    GuiThing_show(me);
    me
}
pub fn GuiDrawingArea_createInScrolledWindow(parent: GuiScrolledWindow, width: i32, height: i32, avisos: Avisos, _flags: u32) -> GuiDrawingArea {
    let me = nueva(parent.into(), avisos);
    v_positionInScrolledWindow(me.d_widget, width, height);
    atrae_foco(me);
    me
}
pub fn GuiDrawingArea_createShownInScrolledWindow(parent: GuiScrolledWindow, width: i32, height: i32, avisos: Avisos, flags: u32) -> GuiDrawingArea {
    let me = GuiDrawingArea_createInScrolledWindow(parent, width, height, avisos, flags);
    GuiThing_show(me);
    me
}
/// En Windows las dos barras se guardan, pero nadie las lee.
pub fn GuiDrawingArea_setSwipable(mut me: GuiDrawingArea, horizontalScrollBar: GuiScrollBar, verticalScrollBar: GuiScrollBar) { me.d_horizontalScrollBar = horizontalScrollBar; me.d_verticalScrollBar = verticalScrollBar }
pub fn GuiDrawingArea_setExposeCallback(mut me: GuiDrawingArea, callback: Cb<GuiDrawingArea_ExposeEvent>) { me.d_exposeCallback = callback }
pub fn GuiDrawingArea_setMouseCallback(mut me: GuiDrawingArea, callback: Cb<GuiDrawingArea_MouseEvent>) { me.mouseCallback = callback }
pub fn GuiDrawingArea_setResizeCallback(mut me: GuiDrawingArea, callback: Cb<GuiDrawingArea_ResizeEvent>) { me.d_resizeCallback = callback }
pub fn GuiDrawingArea_setZoomCallback(mut me: GuiDrawingArea, callback: Cb<GuiDrawingArea_ZoomEvent>) { me.d_zoomCallback = callback }
