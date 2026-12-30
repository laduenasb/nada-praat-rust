// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Gui.cpp. Copyright (C) 1992-2008,2010-2017,2019-2021,2024-2026 Paul Boersma.
use std::cell::Cell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Siempre 100, aunque la pantalla tenga otra: así las letras miden lo mismo en la ventana Demo.
pub fn Gui_getResolution() -> i32 { 100 }
/// x, y, ancho y alto útiles de la pantalla principal.
pub fn Gui_getWindowPositioningBounds() -> [f64; 4] {
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut r as *mut RECT).cast(), 0); // BUG: use GetMonitorInfo instead
        let m = |i| GetSystemMetrics(i);
        [r.left as f64, r.top as f64, (r.right - r.left - 2 * m(SM_CXSIZEFRAME)) as f64, (r.bottom - r.top - m(SM_CYCAPTION) - 2 * m(SM_CYSIZEFRAME)) as f64]
    }
}
fn una_vez(c: &'static std::thread::LocalKey<Cell<HGDIOBJ>>, f: impl Fn() -> HGDIOBJ) -> HGDIOBJ { c.with(|c| { if c.get().is_null() { c.set(f()) } c.get() }) }
thread_local! {
    static NORMAL: Cell<HGDIOBJ> = const { Cell::new(null_mut()) };
    static NEGRITA: Cell<HGDIOBJ> = const { Cell::new(null_mut()) };
    static FONDO: Cell<HGDIOBJ> = const { Cell::new(null_mut()) };
}
pub fn theWinGuiNormalLabelFont() -> HFONT { una_vez(&NORMAL, || unsafe { CreateFontW(15, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, 0, 0, null()) }) }
pub fn theWinGuiBoldLabelFont() -> HFONT { una_vez(&NEGRITA, || unsafe { CreateFontW(15, 0, 0, 0, FW_HEAVY as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, 0, 0, null()) }) }
pub const fn RGB(r: u8, g: u8, b: u8) -> u32 { r as u32 | (g as u32) << 8 | (b as u32) << 16 }
pub fn theWinGuiBackgroundBrush() -> HBRUSH { una_vez(&FONDO, || unsafe { CreateSolidBrush(RGB(224, 224, 224)) }) }
