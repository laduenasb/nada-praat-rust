// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Printer.cpp. Copyright (C) 1998-2017,2021,2023,2025,2026 Paul Boersma.
use crate::*;
use std::cell::{Cell, RefCell};
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Storage::Xps::*;
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug)]
pub struct Printer { pub allowDirectPostScript: bool, pub resolution: i32, pub paperWidth: i32, pub paperHeight: i32 }
thread_local! {
    pub static thePrinter: Cell<Printer> = const { Cell::new(Printer { allowDirectPostScript: true, resolution: 600, paperWidth: 5100, paperHeight: 6600 }) };
    static theWinPrint: RefCell<Option<PRINTDLGW>> = const { RefCell::new(None) };
    static theWinDC: Cell<HDC> = const { Cell::new(null_mut()) };
}
unsafe extern "system" fn AbortFunc(_hdc: HDC, _nCode: i32) -> i32 {
    let mut msg: MSG = zeroed();
    while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
    1
}
// Printer_postScript_printf: el controlador recibe una longitud de 16 bits
// seguida de los bytes de la línea, con fin de línea de Windows.
fn Printer_postScript_printf(dc: HDC, texto: &[u8]) -> R<()> {
    let mut bloque = Vec::with_capacity(3002);
    for linea in texto.split_inclusive(|&b| b == b'\n') {
        for parte in linea.chunks(2998) {
            bloque.clear();
            bloque.extend_from_slice(&[0, 0]);
            if let Some(cuerpo) = parte.strip_suffix(b"\n") {
                bloque.extend_from_slice(cuerpo);
                bloque.extend_from_slice(b"\r\n");
            } else {
                bloque.extend_from_slice(parte);
            }
            let longitud = (bloque.len() - 2) as u16;
            bloque[..2].copy_from_slice(&longitud.to_le_bytes());
            if unsafe { Escape(dc, POSTSCRIPT_PASSTHROUGH as i32, bloque.len() as i32, bloque.as_ptr(), null_mut()) } <= 0 {
                return throw("Cannot send PostScript to printer.");
            }
        }
    }
    Ok(())
}

fn initPostScriptPage(dc: HDC) -> R<()> {
    Printer_postScript_printf(dc, b"/PraatPictureSaveObject save def\ninitmatrix initclip\n")
}

fn exitPostScriptPage(dc: HDC) -> R<()> {
    Printer_postScript_printf(dc, b"PraatPictureSaveObject restore\n")
}

pub fn Printer_nextPage() { unsafe { EndPage(theWinDC.get()); StartPage(theWinDC.get()); SetBkMode(theWinDC.get(), TRANSPARENT as _); SetTextAlign(theWinDC.get(), TA_LEFT | TA_BASELINE | TA_NOUPDATECP); } }
/// En Windows no hace nada.
pub fn Printer_pageSetup() {}

/// Resolución y papel, en puntos de impresora, de lo que cuenta el controlador.
pub fn papel_de(d: &DEVMODEW) -> (i32, i32, i32) {
    let hay = |c: DEVMODE_FIELD_FLAGS| d.dmFields & c != 0;
    let u = unsafe { d.Anonymous1.Anonymous1 };
    let resolution = if hay(DM_YRESOLUTION) { d.dmYResolution as i32 } else if hay(DM_PRINTQUALITY) && u.dmPrintQuality > 0 { u.dmPrintQuality as i32 } else { 300 };
    let (w, h) = if hay(DM_PAPERWIDTH) { (u.dmPaperWidth as i32 * resolution / 254, u.dmPaperLength as i32 * resolution / 254) } else if hay(DM_PAPERSIZE) {
        // El 1, carta, vale también para los tamaños que no están.
        const M: f64 = 25.4;
        const SIZES: [(f64, f64); 22] = [(0.0, 0.0), (8.5, 11.0), (8.5, 11.0), (11.0, 17.0), (17.0, 11.0), (8.5, 14.0), (5.5, 8.5), (7.25, 10.5), (297.0 / M, 420.0 / M), (210.0 / M, 297.0 / M), (210.0 / M, 297.0 / M), (148.5 / M, 210.0 / M),
            (250.0 / M, 354.0 / M), (182.0 / M, 257.0 / M), (8.5, 13.0), (215.0 / M, 275.0 / M), (10.0, 14.0), (11.0, 17.0), (8.5, 11.0), (3.875, 8.875), (4.125, 9.5), (4.5, 10.375)];
        let i = u.dmPaperSize as i32;
        let (a, b) = SIZES[if i <= 0 || i > 21 { 1 } else { i as usize }];
        let (a, b) = ((a as f32 * resolution as f32) as i32, (b as f32 * resolution as f32) as i32);
        if u.dmOrientation as i32 == DMORIENT_LANDSCAPE as i32 { (b, a) } else { (a, b) }
    } else { (1000, 1000) };
    (resolution, w, h)
}
/// Pregunta la impresora, salvo si manda un guion, y dibuja una página.
pub fn Printer_print(draw: impl FnOnce(GraphicsScreen)) -> R<()> {
    imprime(draw, None)
}

pub(crate) fn Printer_printPicture(draw: impl FnOnce(GraphicsScreen), render: &dyn Fn(Printer) -> R<Vec<u8>>) -> R<()> {
    imprime(draw, Some(render))
}

fn imprime(draw: impl FnOnce(GraphicsScreen), render: Option<&dyn Fn(Printer) -> R<Vec<u8>>>) -> R<()> {
    unsafe {
        let mut p = theWinPrint.with(|t| *t.borrow()).unwrap_or(zeroed());
        let falla = |s: &str| throw(format!("{s}\nNot printed."));
        if p.hDevMode.is_null() {
            p = zeroed();
            p.lStructSize = size_of::<PRINTDLGW>() as u32;
            p.Flags = PD_RETURNDEFAULT;
            if PrintDlgW(&mut p) == 0 { return falla("Cannot initialize printer."); }
        }
        let guarda = |p: PRINTDLGW| theWinPrint.with(|t| *t.borrow_mut() = Some(p));
        if Melder_backgrounding() {
            p.Flags = PD_RETURNDEFAULT | PD_RETURNDC;
            // Con hDevMode puesto, PD_RETURNDEFAULT falla: la segunda impresión de un guion no sale, como en C++.
            if PrintDlgW(&mut p) == 0 || p.hDC.is_null() { guarda(p); return falla("Cannot print from a script on this computer."); }
        } else {
            p.Flags = p.Flags & !PD_RETURNDEFAULT | PD_RETURNDC;
            if PrintDlgW(&mut p) == 0 { guarda(p); return Ok(()); }
        }
        guarda(p);
        let dc = p.hDC;
        theWinDC.set(dc);
        let (resolution, paperWidth, paperHeight) = papel_de(&**(p.hDevMode as *const *const DEVMODEW));
        let printer = Printer { allowDirectPostScript: AJUSTES_POSTSCRIPT.get().0, resolution, paperWidth, paperHeight };
        thePrinter.set(printer);
        let codigo = POSTSCRIPT_PASSTHROUGH.to_ne_bytes();
        let directo = render.filter(|_| printer.allowDirectPostScript &&
            Escape(dc, QUERYESCSUPPORT as i32, codigo.len() as i32, codigo.as_ptr(), null_mut()) > 0);
        let pagina = match directo.map(|f| f(printer)).transpose() {
            Ok(pagina) => pagina,
            Err(e) => {
                DeleteDC(dc);
                theWinDC.set(null_mut());
                return Err(e);
            }
        };
        let ventana = topShell().d_xmShell.window;
        EnableWindow(ventana, 0);
        SetAbortProc(dc, Some(AbortFunc));
        let nombre = w("Praatjes");
        let info = DOCINFOW { cbSize: size_of::<DOCINFOW>() as i32, lpszDocName: nombre.as_ptr(), lpszOutput: std::ptr::null(), lpszDatatype: std::ptr::null(), fwType: 0 };
        StartDocW(dc, &info);
        StartPage(dc);
        let resultado = if let Some(datos) = pagina {
            initPostScriptPage(dc)
                .and_then(|_| Printer_postScript_printf(dc, &datos))
                .and_then(|_| exitPostScriptPage(dc))
        } else {
            let g = Graphics_create_screenPrinter(dc, resolution, paperWidth, paperHeight);
            draw(g);
            Graphics_destroy(g);
            Ok(())
        };
        let resultado = resultado.and_then(|_| {
            if EndPage(dc) < 0 { falla("Cannot print page.") } else { Ok(()) }
        });
        if resultado.is_ok() { EndDoc(dc); } else { AbortDoc(dc); }
        EnableWindow(ventana, 1);
        DeleteDC(dc);
        theWinDC.set(null_mut());
        resultado
    }
}
