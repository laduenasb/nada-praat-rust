// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GraphicsScreen.cpp, ramas gdi. Copyright (C) 1992-2025 Paul Boersma, 2013 Tom Naughton.
//! Graphics_create_pdffile y Graphics_create_pdf no hacen nada en Windows.
use crate::*;
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::{Gdi::*, GdiPlus::*};

type G = GraphicsScreen;
/// En C++ se inicia otra vez con cada dibujo; con una basta.
fn _GraphicsWindows_tryToInitializeGdiPlus() -> bool {
    thread_local!(static INICIADO: () = unsafe {
        let mut token = 0usize;
        let entrada = GdiplusStartupInput { GdiplusVersion: 1, DebugEventCallback: 0, SuppressBackgroundThread: 0, SuppressExternalCodecs: 0 };
        GdiplusStartup(&mut token, &entrada, null_mut());
    });
    INICIADO.with(|_| true)
}
fn plumas(mut me: G) { unsafe { me.d_winPen = CreatePen(PS_SOLID, 0, 0); me.d_winBrush = CreateSolidBrush(0); } }
/// `destroy`: aquí se guarda el PNG. Quien tenga este dibujo ya no debe usarlo.
pub fn Graphics_destroy(mut me: G) {
    unsafe {
        if !me.d_gdiGraphicsContext.is_null() { DEFAULT(me) }
        DeleteObject(me.d_winPen);
        DeleteObject(me.d_winBrush);
        (me.d_winPen, me.d_winBrush) = (null_mut(), null_mut());
        if me.d_isPng && !me.d_gdiBitmap.is_null() {
            guarda_png(me);
            DeleteObject(me.d_gdiBitmap);
            DeleteDC(me.d_gdiGraphicsContext);
            me.d_gdiBitmap = null_mut();
        }
        me.d_gdiGraphicsContext = null_mut();
    }
    let area = me.d_drawingArea;
    if area.si() { let mut area = area; area.graphicses.retain(|g| *g != me) } // en C++ el área se queda con el puntero
    me.screen = false;
    me.record = vec![];
}
/// Los píxeles de una imagen, de abajo arriba, en azul, verde, rojo y cero.
pub fn pixeles_de(bitmap: HBITMAP) -> (i32, i32, Vec<u8>) {
    unsafe {
        let mut b: BITMAP = std::mem::zeroed();
        GetObjectW(bitmap, size_of::<BITMAP>() as i32, (&mut b as *mut BITMAP).cast());
        let mut info = cabecera(b.bmWidth, b.bmHeight);
        let mut bits = vec![0u8; 4 * b.bmWidth as usize * b.bmHeight as usize];
        let dc = GetDC(null_mut());
        GetDIBits(dc, bitmap, 0, b.bmHeight as u32, bits.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS);
        ReleaseDC(null_mut(), dc);
        (b.bmWidth, b.bmHeight, bits)
    }
}
unsafe fn guarda_png(me: G) {
    let (width, height, bits) = pixeles_de(me.d_gdiBitmap);
    let info = cabecera(width, height);
    let mut bitmap: *mut GpBitmap = null_mut();
    GdipCreateBitmapFromGdiDib(&info, bits.as_ptr().cast_mut().cast(), &mut bitmap);
    GdipBitmapSetResolution(bitmap, me.resolution as f32, me.resolution as f32);
    let (mut n, mut size) = (0, 0);
    GdipGetImageEncodersSize(&mut n, &mut size);
    let mut b = vec![0u64; size as usize / 8 + 1];
    GdipGetImageEncoders(n, size, b.as_mut_ptr().cast());
    let ruta = w(&me.d_file.to_string_lossy());
    for e in std::slice::from_raw_parts(b.as_ptr().cast::<ImageCodecInfo>(), n as usize) {
        let mut m = vec![];
        let mut p = e.MimeType;
        while *p != 0 { m.push(*p); p = p.add(1) }
        if String::from_utf16_lossy(&m) == "image/png" { GdipSaveImageToFile(bitmap.cast(), ruta.as_ptr(), &e.Clsid, null()); }
    }
    GdipDisposeImage(bitmap.cast());
}
pub fn Graphics_clearWs(me: G) {
    if graba(me, CLEAR_WS, &[]) || !me.screen { return; }
    let rect = RECT { left: 0, top: 0, right: (me.d_x2DC - me.d_x1DC) as i32, bottom: (me.d_y2DC - me.d_y1DC) as i32 };
    unsafe { FillRect(me.d_gdiGraphicsContext, &rect, GetStockObject(WHITE_BRUSH)); }
}
/// Hace que el área de dibujo se repinte con los datos nuevos.
pub fn Graphics_updateWs(me: G) { if me.si() && me.d_drawingArea.si() && !me.d_winWindow.is_null() { unsafe { InvalidateRect(me.d_winWindow, null(), 1); } } }
/// Melder_sleep y el repintado los hace endMovieFrame.
pub fn Graphics_beginMovieFrame(me: G, p_colour: Option<MelderColour>) {
    Graphics_startRecording(me);
    if let Some(c) = p_colour {
        Graphics_clearRecording(me);
        Graphics_setViewport(me, 0.0, 1.0, 0.0, 1.0);
        Graphics_setColour(me, c);
        Graphics_setWindow(me, 0.0, 1.0, 0.0, 1.0);
        Graphics_fillRectangle(me, 0.0, 1.0, 0.0, 1.0);
        Graphics_setColour(me, Melder_BLACK);
    }
}
pub fn Graphics_endMovieFrame(me: G, frameDuration: f64) {
    Graphics_stopRecording(me);
    Graphics_updateWs(me);
    if frameDuration > 0.0 { std::thread::sleep(std::time::Duration::from_secs_f64(frameDuration)) }
    GuiShell_drain(me.d_drawingArea.d_shell, false, true);
}
fn GraphicsScreen_init(mut me: G, display: HDC, window: HWND) {
    unsafe {
        if me.printer { me.d_gdiGraphicsContext = window.cast() }
        else if !display.is_null() { me.d_gdiGraphicsContext = display; me.metafile = true }
        else { me.d_winWindow = window; me.d_gdiGraphicsContext = GetDC(window) } // window must have a constant display context; see XtInitialize ()
        SetBkMode(me.d_gdiGraphicsContext, TRANSPARENT as i32); // not the default! text should not be drawn against a white background
        plumas(me);
        SelectObject(me.d_gdiGraphicsContext, GetStockObject(NULL_BRUSH));
        SetTextAlign(me.d_gdiGraphicsContext, TA_LEFT | TA_BASELINE | TA_NOUPDATECP); // baseline is not the default!
    }
}
fn pantalla(resolution: i32) -> G {
    let mut me = Graphics_init(resolution);
    me.screen = true;
    me.d_useGdiplus = _GraphicsWindows_tryToInitializeGdiPlus();
    me.yIsZeroAtTheTop = true;
    computeTrafo(me);
    me
}
/// Con `display`, un metaarchivo u otro contexto; si no, una ventana.
pub fn Graphics_create_screen(display: HDC, window: HWND, resolution: i32) -> G {
    let me = pantalla(resolution);
    Graphics_setWsViewport(me, 0, 100, 0, 100);
    GraphicsScreen_init(me, display, window);
    me
}
/// El papel, en puntos de la impresora; en C++ sale de `thePrinter`. `dc` es su contexto.
pub fn Graphics_create_screenPrinter(dc: HDC, resolution: i32, paperWidth: i32, paperHeight: i32) -> G {
    let mut me = pantalla(resolution);
    me.printer = true;
    let (r, ancho, alto) = (resolution as f64, paperWidth as f64 / resolution as f64, paperHeight as f64 / resolution as f64);
    (me.d_x1DCmin, me.d_x2DCmax, me.d_y1DCmin, me.d_y2DCmax) = ((resolution / 2) as i64, ((ancho - 0.5) * r) as i64, (resolution / 2) as i64, ((alto - 0.5) * r) as i64);
    let (x, y) = unsafe { (GetDeviceCaps(dc, PHYSICALOFFSETX as i32) as i64, GetDeviceCaps(dc, PHYSICALOFFSETY as i32) as i64) };
    (me.d_x1DC, me.d_x2DC, me.d_y1DC, me.d_y2DC) = (me.d_x1DCmin - x, me.d_x2DCmax - x, me.d_y1DCmin - y, me.d_y2DCmax - y);
    Graphics_setWsWindow(me, 0.0, ancho - 1.0, 12.0 - (alto - 1.0), 12.0);
    GraphicsScreen_init(me, null_mut(), dc.cast());
    me
}
pub fn Graphics_create_xmdrawingarea(area: GuiDrawingArea) -> G {
    let mut me = pantalla(Gui_getResolution());
    me.d_drawingArea = area;
    GraphicsScreen_init(me, null_mut(), area.d_widget.window);
    let mut a = area;
    assert!(a.graphicses.len() < MAXIMUM_NUMBER_OF_GRAPHICSES);
    a.graphicses.push(me); // refer back
    Graphics_setWsViewport(me, 0, area.d_widget.width as i64, 0, area.d_widget.height as i64);
    me
}
/// Se guarda al destruirlo.
pub fn Graphics_create_pngfile(file: &Path, resolution: i32, x1inches: f64, x2inches: f64, y1inches: f64, y2inches: f64) -> G {
    let mut me = pantalla(resolution);
    me.d_isPng = true;
    me.d_file = std::path::absolute(file).unwrap_or(file.into());
    let r = resolution as f64;
    (me.d_x2DC, me.d_y2DC) = (((x2inches - x1inches) * r) as i64, ((y2inches - y1inches) * r) as i64);
    (me.d_x2DCmax, me.d_y2DCmax) = (me.d_x2DC, me.d_y2DC);
    Graphics_setWsWindow(me, x1inches, x2inches, y1inches, y2inches);
    me.metafile = true;
    unsafe {
        let screenDC = GetDC(null_mut());
        let dc = CreateCompatibleDC(screenDC);
        me.d_gdiGraphicsContext = dc;
        me.d_gdiBitmap = CreateCompatibleBitmap(screenDC, ((x2inches - x1inches) * r) as i32, ((y2inches - y1inches) * r) as i32);
        ReleaseDC(null_mut(), screenDC);
        SelectObject(dc, me.d_gdiBitmap);
        SetBkMode(dc, TRANSPARENT as i32);
        plumas(me);
        SetTextAlign(dc, TA_LEFT | TA_BASELINE | TA_NOUPDATECP);
        // Fill in the whole area with a white background.
        SelectObject(dc, GetStockObject(NULL_PEN));
        SelectObject(dc, GetStockObject(WHITE_BRUSH));
        Rectangle(dc, 0, 0, me.d_x2DC as i32 + 1, me.d_y2DC as i32 + 1); // plus 1, in order to prevent two black edges
    }
    DEFAULT(me);
    me
}
