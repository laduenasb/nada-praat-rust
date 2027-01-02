// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Picture.cpp. Copyright (C) 1992-2022,2024,2025 Paul Boersma, 2008 Stefan de Konink, 2010 Franz Brauße.
//! EPS, PDF y los archivos de dibujo (.prapic) los hace praat-graficos con la misma grabación.
use crate::*;
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::UI::Controls::Dialogs::*;

pub const Picture_WIDTH: f64 = 60.0;
pub const Picture_HEIGHT: f64 = 60.0;
/// The selection grid has a resolution of 1/2 inch.
const NUMBER_OF_HORIZONTAL_SQUARES: i64 = 120;
const NUMBER_OF_VERTICAL_SQUARES: i64 = 120;
#[derive(Default)]
pub struct structPicture {
    pub drawingArea: GuiDrawingArea, pub graphics: GraphicsScreen, pub selectionGraphics: GraphicsScreen, pub sensitive: bool,
    /// x1, x2, y1, y2 en pulgadas, con la y hacia arriba.
    pub sel: [f64; 4],
    pub selectionChangedCallback: Option<Rc<dyn Fn([f64; 4])>>, pub mouseSelectsInnerViewport: bool,
}
pub type Picture = Ref<structPicture>;

/// Vertical and horizontal lines every 3 inches, and red ticks and numbers for feedback on viewport measurement.
fn drawMarkers(g: GraphicsScreen) {
    let (ancho, alto) = (Picture_WIDTH, Picture_HEIGHT);
    Graphics_setColour(g, Melder_WHITE);
    Graphics_fillRectangle(g, 0.0, ancho, 0.0, alto);
    Graphics_setColour(g, Melder_YELLOW);
    for i in (3..alto as i32).step_by(3) { Graphics_line(g, 0.0, i as f64, ancho, i as f64) }
    for i in (3..ancho as i32).step_by(3) { Graphics_line(g, i as f64, 0.0, i as f64, alto) }
    Graphics_setColour(g, Melder_RED);
    let numero = |x, y, h, v, i: i32| { Graphics_setTextAlignment(g, h, v); Graphics_text(g, x, y, &i.to_string()) };
    for i in 1..ancho as i32 { numero(i as f64, alto, Graphics_CENTRE, Graphics_TOP, i); numero(i as f64, 0.0, Graphics_CENTRE, Graphics_BOTTOM, i) }
    for i in 1..NUMBER_OF_HORIZONTAL_SQUARES { let x = 0.5 * i as f64; Graphics_line(g, x, alto - 0.04, x, alto); Graphics_line(g, x, 0.0, x, 0.04) }
    for i in 1..alto as i32 { let y = alto - i as f64; numero(0.04, y, Graphics_LEFT, Graphics_HALF, i); numero(ancho - 0.03, y, Graphics_RIGHT, Graphics_HALF, i) }
    for i in 1..NUMBER_OF_VERTICAL_SQUARES { let y = alto - 0.5 * i as f64; Graphics_line(g, ancho - 0.04, y, ancho, y); Graphics_line(g, 0.0, y, 0.04, y) }
    Graphics_setColour(g, Melder_BLACK)
}
/// El marco de la selección: por dentro llega hasta donde empezaría el dibujo sin sus márgenes.
pub fn marco(me: Picture) -> ([f64; 4], [f64; 4]) {
    let [x1, x2, y1, y2] = me.sel;
    let dy = (2.8 * Graphics_inqFontSize(me.graphics) / 72.0).min(0.4 * (y2 - y1));
    let dx = (1.5 * dy).min(0.4 * (x2 - x1));
    (me.sel, [x1 + dx, x2 - dx, y1 + dy, y2 - dy])
}
fn gui_drawingarea_cb_expose(me: Picture) {
    drawMarkers(me.selectionGraphics);
    Graphics_play(me.graphics, me.graphics);
    let (a, b) = marco(me);
    Graphics_highlight2(me.selectionGraphics, a, b)
}
thread_local! { static anchorBlock: Cell<(i64, i64)> = const { Cell::new((0, 0)) }; static previousBlock: Cell<(i64, i64)> = const { Cell::new((0, 0)) } }
/// Dragging the mouse selects an integer number of "blocks".
fn gui_drawingarea_cb_mouse(me: Picture, event: GuiDrawingArea_MouseEvent) {
    const H: i64 = NUMBER_OF_HORIZONTAL_SQUARES;
    const V: i64 = NUMBER_OF_VERTICAL_SQUARES;
    let (xWC, yWC) = Graphics_DCtoWC(me.selectionGraphics, event.x as i64, event.y as i64);
    let bh = |x: f64| (x * H as f64 / Picture_WIDTH).floor() as i64;
    let bv = |y: f64| (y * V as f64 / Picture_HEIGHT).floor() as i64;
    let current = ((1 + bh(xWC)).clamp(1, H), (V - bv(yWC)).clamp(1, V));
    // optimization: don't redraw if we stay in the same block
    if event.isClick() {
        anchorBlock.set(if event.shiftKeyPressed {
            // Desde la esquina más lejana. BUG not compatible with mouseSelectsInnerViewport
            let [x1, x2, y1, y2] = me.sel;
            let (ix1, ix2) = ((1 + bh(x1)).clamp(1, H), bh(x2).clamp(1, H));
            let (iy1, iy2) = ((V + 1 - bv(y2)).clamp(1, V), (V - bv(y1)).clamp(1, V));
            (if current.0 < (ix1 + ix2) / 2 { ix2 } else { ix1 }, if current.1 < (iy1 + iy2) / 2 { iy2 } else { iy1 })
        } else { current })
    }
    if event.isClick() || current != previousBlock.get() {
        previousBlock.set(current);
        let ancla = anchorBlock.get();
        let (ix1, ix2) = (current.0.min(ancla.0), current.0.max(ancla.0));
        let (iy1, iy2) = (current.1.min(ancla.1), current.1.max(ancla.1));
        let (mut xmargin, mut ymargin) = (0.0, 0.0);
        if me.mouseSelectsInnerViewport {
            let fontSize = Graphics_inqFontSize(me.graphics);
            xmargin = (fontSize * 4.2 / 72.0).min((ix2 - ix1 + 1) as f64);
            ymargin = (fontSize * 2.8 / 72.0).min((iy2 - iy1 + 1) as f64);
        }
        Picture_setSelection(me, [0.5 * (ix1 - 1) as f64 - xmargin, 0.5 * ix2 as f64 + xmargin, 0.5 * (V - iy2) as f64 - ymargin, 0.5 * (V + 1 - iy1) as f64 + ymargin]);
        Graphics_updateWs(me.selectionGraphics)
    }
    if event.isDrop() { if let Some(f) = me.selectionChangedCallback.clone() { f(me.sel) } }
}
/// Sin `drawingArea` hace falta igual una pantalla, porque Graphics_textWidth() pregunta a Windows.
pub fn Picture_create(drawingArea: GuiDrawingArea, sensitive: bool) -> Picture {
    let mut me = Picture::nuevo(structPicture { drawingArea, sel: [0.0, 6.0, Picture_HEIGHT - 4.0, Picture_HEIGHT], sensitive: sensitive && drawingArea.si(), ..Default::default() });
    if drawingArea.si() {
        me.graphics = Graphics_create_xmdrawingarea(drawingArea);
        GuiDrawingArea_setExposeCallback(drawingArea, cb(move |_| { gui_drawingarea_cb_expose(me); Ok(()) }))
    } else {
        me.graphics = Graphics_create_screen(std::ptr::null_mut(), std::ptr::null_mut(), 600);
        Graphics_setWsViewport(me.graphics, 0, 36000, 0, 36000)
    }
    Graphics_setWsWindow(me.graphics, 0.0, Picture_WIDTH, 0.0, Picture_HEIGHT);
    Graphics_resetViewport(me.graphics, me.sel);
    if me.sensitive {
        me.selectionGraphics = Graphics_create_xmdrawingarea(drawingArea);
        Graphics_setWindow(me.selectionGraphics, 0.0, Picture_WIDTH, 0.0, Picture_HEIGHT);
        GuiDrawingArea_setMouseCallback(drawingArea, cb(move |e| { gui_drawingarea_cb_mouse(me, e); Ok(()) }))
    }
    Graphics_startRecording(me.graphics);
    me
}
pub fn Picture_setSelectionChangedCallback(mut me: Picture, f: impl Fn([f64; 4]) + 'static) { me.selectionChangedCallback = Some(Rc::new(f)) }
pub fn Picture_setMouseSelectsInnerViewport(mut me: Picture, si: bool) { me.mouseSelectsInnerViewport = si }
pub fn Picture_peekGraphics(me: Picture) -> GraphicsScreen { me.graphics }
pub fn Picture_erase(me: Picture) { Graphics_clearRecording(me.graphics); Graphics_updateWs(me.graphics) }
pub fn Picture_setSelection(mut me: Picture, sel: [f64; 4]) { me.sel = sel }

/// Un metarchivo de Windows con las medidas de la impresora que haya por omisión.
fn copyToMetafile(me: Picture) -> R<HENHMETAFILE> {
    const WIN_WIDTH: f64 = 7.5;
    const WIN_HEIGHT: f64 = 11.0;
    unsafe {
        let mut p: PRINTDLGW = std::mem::zeroed();
        p.lStructSize = std::mem::size_of::<PRINTDLGW>() as u32;
        p.Flags = PD_RETURNDEFAULT | PD_RETURNDC;
        PrintDlgW(&mut p);
        let [x1, x2, y1, y2] = me.sel;
        let c = |x: f64| (x * 2540.0) as i32;
        let rect = windows_sys::Win32::Foundation::RECT { left: c(x1), top: c(Picture_HEIGHT - y2), right: c(x2), bottom: c(Picture_HEIGHT - y1) };
        let dc = CreateEnhMetaFileW(p.hDC, std::ptr::null(), &rect, w("Praat").as_ptr());
        if dc.is_null() { return throw("Cannot create Windows metafile."); }
        let resolution = GetDeviceCaps(dc, LOGPIXELSX as _);
        let g = Graphics_create_screen(dc, std::ptr::null_mut(), resolution);
        Graphics_setWsViewport(g, 0, (WIN_WIDTH * resolution as f64) as i64, 0, (WIN_HEIGHT * resolution as f64) as i64);
        Graphics_setWsWindow(g, 0.0, WIN_WIDTH, Picture_HEIGHT - WIN_HEIGHT, Picture_HEIGHT);
        Graphics_play(me.graphics, g);
        let m = CloseEnhMetaFile(dc);
        Graphics_destroy(g);
        Ok(m)
    }
}
/// El portapapeles se queda con el metarchivo.
pub fn Picture_copyToClipboard(me: Picture) -> R<()> {
    let m = copyToMetafile(me).or_else(|e| throw(format!("{}\nPicture not copied to clipboard.", e.0)))?;
    unsafe { OpenClipboard(me.graphics.d_winWindow); EmptyClipboard(); SetClipboardData(14, m as _); CloseClipboard(); } // CF_ENHMETAFILE
    Ok(())
}
pub fn Picture_writeToWindowsMetafile(me: Picture, file: &Path) -> R<()> {
    let m = copyToMetafile(me).or_else(|e| throw(format!("{}\nPicture not written to Windows metafile “{}”.", e.0, file.display())))?;
    let _ = std::fs::remove_file(file);
    unsafe { DeleteEnhMetaFile(CopyEnhMetaFileW(m, w(&file.display().to_string()).as_ptr())); DeleteEnhMetaFile(m); }
    Ok(())
}
/// Picture_writeToPngFile_300 y _600
pub fn Picture_writeToPngFile(me: Picture, file: &Path, resolution: i32) {
    let [x1, x2, y1, y2] = me.sel;
    let g = Graphics_create_pngfile(file, resolution, x1, x2, y1, y2);
    Graphics_play(me.graphics, g);
    Graphics_destroy(g)
}
pub fn Picture_print(me: Picture) {
    let resultado = Printer_printPicture(|g| Graphics_play(me.graphics, g), &|printer| {
        let (_, gris, fuente) = AJUSTES_POSTSCRIPT.get();
        let mut bytes = None;
        programa().con_dibujo(&mut |p| {
            bytes = Some(p.graphics.Graphics_create_postscriptprinter(
                printer.resolution, printer.paperWidth, printer.paperHeight, gris == 1, fuente,
            ));
        });
        bytes.unwrap_or_else(|| throw("Picture not available."))
    });
    if let Err(e) = resultado { Melder_flushError(&e, "Picture not printed.") }
}
