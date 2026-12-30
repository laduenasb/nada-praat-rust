// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Graphics_text.cpp, ramas gdi, y la búsqueda de kar/longchar.cpp. Copyright (C) 1992-2026 Paul Boersma, 2013 Tom Naughton, 2017 David Weenink.
//! Lo de PostScript (charSize, charDraw, psTextWidth, ligaduras y letras voladas) está en praat-graficos.
use crate::*;
use praat_numeros::kar::Melder_isWordCharacter;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*};

type G = GraphicsScreen;
pub struct Info { pub pair: [u32; 2], pub u: u32, pub alphabet: u8, pub w: [u16; 10], pub win: u16, pub code: u16, pub ps: &'static str }
include!("longchar_tabla.rs");
const Longchar_SYMBOL: u8 = 1;
const Longchar_PHONETIC: u8 = 2;
const Longchar_DINGBATS: u8 = 3;
pub const kGraphics_font_SYMBOL: i32 = 4;
pub const kGraphics_font_IPATIMES: i32 = 5;
pub const kGraphics_font_IPAPALATINO: i32 = 6;
pub const kGraphics_font_DINGBATS: i32 = 8;
pub const kGraphics_font_CHINESE: i32 = 9;
pub const kGraphics_font_JAPANESE: i32 = 10;
const SCREEN_SLANT_CORRECTION: f64 = 0.05;
const MAX_LINK_LENGTH: usize = 300;
const TAB: u32 = 9;

thread_local! {
    static PARES: HashMap<[u32; 2], &'static Info> = DATA.iter().map(|i| (i.pair, i)).collect();
    static LETRAS: HashMap<u32, &'static Info> = DATA.iter().map(|i| (i.u, i)).collect();
    static fonts: RefCell<HashMap<(i32, i32, i32, i32), HFONT>> = RefCell::default();
    static LINKS: RefCell<Vec<Graphics_Link>> = const { RefCell::new(vec![]) };
    static numberOfLinks: Cell<usize> = const { Cell::new(0) };
    /// Graphics.cjkFontStyle: 0 chino, 1 japonés.
    static theGraphicsCjkFontStyle: Cell<i32> = const { Cell::new(0) };
    /// hasCharis, hasCharis7, hasDoulos
    static IPA: Cell<Option<(bool, bool, bool)>> = const { Cell::new(None) };
}
pub fn pon_cjkFontStyle(estilo: i32) { theGraphicsCjkFontStyle.set(estilo) }
pub fn cjkFontStyle() -> i32 { theGraphicsCjkFontStyle.get() }
/// Longchar_getInfo: lo que no se conoce es un espacio.
pub fn Longchar_getInfo(kar1: u32, kar2: u32) -> &'static Info { PARES.with(|p| p.get(&[kar1, kar2]).copied().unwrap_or(&DATA[0])) }
pub fn Longchar_getInfoFromNative(kar: u32) -> &'static Info { LETRAS.with(|p| p.get(&kar).copied().unwrap_or(&DATA[0])) }

/// Un enlace dibujado: su rectángulo en píxeles y a dónde lleva.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graphics_Link { pub x1: f64, pub x2: f64, pub y1: f64, pub y2: f64, pub name: String }
fn enlace(i: usize, f: impl FnOnce(&mut Graphics_Link)) { LINKS.with(|l| { let mut l = l.borrow_mut(); if l.len() < i { l.resize(i, Default::default()) } f(&mut l[i - 1]) }) }
fn otro_enlace() -> usize { numberOfLinks.set(numberOfLinks.get() + 1); numberOfLinks.get() }
/// Los enlaces del último texto dibujado.
pub fn Graphics_getLinks() -> Vec<Graphics_Link> { LINKS.with(|l| l.borrow()[..numberOfLinks.get().min(l.borrow().len())].to_vec()) }

/// _Graphics_widechar. `size` y `baseline` son enteros cortos: al pasar a píxeles se cortan.
#[derive(Clone, Copy)]
pub struct Letra { pub kar: u32, pub karInfo: &'static Info, pub link: bool, pub rightToLeft: bool, pub style: i32, pub size: i32, pub baseline: i16, pub code: u32, pub width: f64, pub font: i32 }
fn letra(kar: u32) -> Letra { Letra { kar, karInfo: Longchar_getInfoFromNative(kar), link: false, rightToLeft: false, style: 0, size: 100, baseline: 0, code: 0, width: 0.0, font: 0 } }

unsafe extern "system" fn hay_letra(_: *const LOGFONTW, _: *const TEXTMETRICW, _: u32, l: LPARAM) -> i32 { *(l as *mut bool) = true; 1 }
fn existe(dc: HDC, nombre: &str) -> bool {
    unsafe {
        let mut logFont: LOGFONTW = std::mem::zeroed();
        logFont.lfCharSet = DEFAULT_CHARSET;
        for (a, b) in logFont.lfFaceName.iter_mut().zip(nombre.encode_utf16()) { *a = b }
        let mut hay = false;
        EnumFontFamiliesExW(dc, &logFont, Some(hay_letra), &mut hay as *mut bool as LPARAM, 0);
        hay
    }
}
/// El nombre de la letra que se pide a Windows.
pub fn nombre_de_letra(dc: HDC, font: i32, style: i32) -> &'static str {
    match font {
        kGraphics_font_HELVETICA => "Arial",
        kGraphics_font_TIMES => "Times New Roman",
        kGraphics_font_COURIER => "Courier New",
        kGraphics_font_PALATINO => "Book Antiqua",
        kGraphics_font_SYMBOL => "Symbol",
        kGraphics_font_IPATIMES => {
            let (hasCharis, hasCharis7, hasDoulos) = IPA.get().unwrap_or_else(|| {
                let siete = existe(dc, "Charis"); // try Charis 7
                let r = (siete || existe(dc, "Charis SIL"), siete, existe(dc, "Doulos SIL"));
                IPA.set(Some(r));
                r
            });
            if hasDoulos && style == 0 { "Doulos SIL" } else if hasCharis { if hasCharis7 { "Charis" } else { "Charis SIL" } } else { "Times New Roman" }
        }
        kGraphics_font_DINGBATS => "Wingdings",
        kGraphics_font_CHINESE => "SimSun",
        kGraphics_font_JAPANESE => "MS UI Gothic",
        _ => "",
    }
}
fn loadFont(me: G, font: i32, size: i32, style: i32) -> HFONT {
    unsafe {
        let mut spec: LOGFONTW = std::mem::zeroed();
        spec.lfHeight = (-size as f64 * me.resolution as f64 / 72.0) as i32;
        spec.lfWeight = if style & Graphics_BOLD != 0 { FW_BOLD as i32 } else { 0 };
        spec.lfItalic = (style & Graphics_ITALIC != 0) as u8;
        spec.lfCharSet = if font == kGraphics_font_SYMBOL { SYMBOL_CHARSET } else if font >= kGraphics_font_IPATIMES { DEFAULT_CHARSET } else { ANSI_CHARSET };
        spec.lfPitchAndFamily = match font { kGraphics_font_COURIER => FIXED_PITCH, kGraphics_font_IPATIMES => DEFAULT_PITCH, _ => VARIABLE_PITCH }
            | match font { kGraphics_font_HELVETICA => FF_SWISS, kGraphics_font_COURIER => FF_MODERN, f if f >= kGraphics_font_IPATIMES => FF_DONTCARE, _ => FF_ROMAN };
        for (a, b) in spec.lfFaceName.iter_mut().zip(nombre_de_letra(me.d_gdiGraphicsContext, font, style).encode_utf16()) { *a = b }
        CreateFontIndirectW(&spec)
    }
}
/// La tabla `fonts`. 100 y 119 puntos por pulgada tienen el mismo número en Graphics_enums.h y comparten letras.
fn fuente(me: G, font: i32, size: i32, style: i32) -> HFONT {
    let clave = (if me.resolution == 119 { 100 } else { me.resolution }, font, size, style);
    if let Some(f) = fonts.with(|t| t.borrow().get(&clave).copied()) { return f; }
    let f = loadFont(me, font, size, style);
    if !f.is_null() { fonts.with(|t| t.borrow_mut().insert(clave, f)); }
    f
}
fn charSize(me: G, s: &mut Vec<Letra>, i: usize) {
    let lc = &mut s[i];
    let info = lc.karInfo;
    let normalSize = if me.fontSize as i32 > 500 { 500 } else { me.fontSize as i32 };
    let smallSize = (3 * normalSize + 2) / 4;
    let mut font = match info.alphabet { Longchar_SYMBOL => kGraphics_font_SYMBOL, Longchar_PHONETIC => kGraphics_font_IPATIMES, Longchar_DINGBATS => kGraphics_font_DINGBATS, _ => lc.font };
    if (0x2E80..=0x9FFF).contains(&lc.kar) { font = if theGraphicsCjkFontStyle.get() == 0 { kGraphics_font_CHINESE } else { kGraphics_font_JAPANESE } }
    let size = if lc.size < 100 { smallSize } else { normalSize };
    let style = lc.style & (Graphics_ITALIC | Graphics_BOLD); // take out Graphics_CODE
    let fontInfo = fuente(me, font, size, style);
    if fontInfo.is_null() { return; }
    lc.code = if matches!(font, kGraphics_font_SYMBOL | kGraphics_font_DINGBATS | kGraphics_font_PALATINO) { info.win as u32 } else { lc.kar };
    let mut partida = None;
    if lc.code == 0 {
        // ɚ y ɫ, en dos letras.
        let p = match lc.kar { 0x25A => Some((Longchar_getInfo('s' as u32, 'w' as u32), 0x2DE)), 0x26B => Some((Longchar_getInfo('l' as u32, ' ' as u32), 0x334)), _ => None };
        if let Some((info, segunda)) = p { lc.kar = info.u; lc.code = info.win as u32; partida = Some(Letra { kar: segunda, ..*lc }) }
    }
    let mut extent = SIZE { cx: 0, cy: 0 };
    let codigo = unidades(&[lc.code]);
    unsafe {
        SelectObject(me.d_gdiGraphicsContext, fontInfo);
        GetTextExtentPoint32W(me.d_gdiGraphicsContext, codigo.as_ptr(), codigo.len() as i32, &mut extent);
    }
    lc.width = extent.cx as f64;
    lc.baseline = (lc.baseline as f64 * (me.fontSize * 0.01 * me.resolution as f64 / 72.0)) as i16;
    (lc.font, lc.size, lc.style) = (font, size, style);
    if let Some(p) = partida { s.insert(i + 1, p) }
}
/// Melder_peek32toW
fn unidades(codes: &[u32]) -> Vec<u16> { codes.iter().flat_map(|c| char::from_u32(*c).unwrap_or('?').encode_utf16(&mut [0; 2]).to_vec()).collect() }
fn charDraw(me: G, xDC: i32, yDC: i32, lc: &Letra, codes: &[u32], width: i32) {
    if !me.screen { return; }
    let codesW = unidades(codes);
    let (dc, n) = (me.d_gdiGraphicsContext, codesW.len() as i32);
    let hfont = fuente(me, lc.font, lc.size, lc.style);
    unsafe {
        if me.duringXor {
            // On GDI, SetROP2 does not influence text drawing, so we have to create a bitmap in the background and use BitBlt with SRCINVERT as its ROP.
            let descent = ((1.0 / 216.0) * me.fontSize * me.resolution as f64) as i32;
            let ascent = ((1.0 / 72.0) * me.fontSize * me.resolution as f64) as i32;
            const maxWidth: i32 = 800;
            const maxHeight: i32 = 200;
            const baseline: i32 = 100;
            let (top, bottom) = (baseline - ascent - 1, baseline + descent + 1);
            thread_local!(static FONDO: Cell<HDC> = const { Cell::new(std::ptr::null_mut()) });
            if FONDO.get().is_null() {
                let d = CreateCompatibleDC(dc);
                SelectObject(d, CreateCompatibleBitmap(dc, maxWidth, maxHeight));
                SetBkMode(d, TRANSPARENT as i32);
                SelectObject(d, GetStockObject(BLACK_PEN));
                SelectObject(d, GetStockObject(BLACK_BRUSH));
                SetTextAlign(d, TA_LEFT | TA_BASELINE | TA_NOUPDATECP);
                FONDO.set(d);
            }
            let (d, width) = (FONDO.get(), width + 4); // for slant
            Rectangle(d, 0, top, width, bottom);
            SelectObject(d, hfont);
            SetTextColor(d, me.d_winForegroundColour);
            TextOutW(d, 0, baseline, codesW.as_ptr(), n);
            BitBlt(dc, xDC, yDC - ascent, width, bottom - top, d, 0, top, SRCINVERT);
            return;
        }
        SelectObject(dc, me.d_winPen);
        SelectObject(dc, me.d_winBrush);
        SetTextColor(dc, if lc.link { RGB(0, 0, 255) } else { me.d_winForegroundColour });
        SelectObject(dc, hfont);
        if me.textRotation == 0.0 { TextOutW(dc, xDC, yDC, codesW.as_ptr(), n); } else {
            let restore = SaveDC(dc);
            SetGraphicsMode(dc, GM_ADVANCED);
            let (sina, cosa) = (me.textRotation * std::f64::consts::PI / 180.0).sin_cos();
            let rotate = XFORM { eM11: cosa as f32, eM12: -sina as f32, eM21: sina as f32, eM22: cosa as f32, eDx: 0.0, eDy: 0.0 };
            ModifyWorldTransform(dc, &rotate, MWT_RIGHTMULTIPLY);
            let translate = XFORM { eM11: 1.0, eM12: 0.0, eM21: 0.0, eM22: 1.0, eDx: xDC as f32, eDy: yDC as f32 };
            ModifyWorldTransform(dc, &translate, MWT_RIGHTMULTIPLY);
            TextOutW(dc, 0, 0, codesW.as_ptr(), n);
            RestoreDC(dc, restore);
        }
        if lc.link { SetTextColor(dc, me.d_winForegroundColour); }
    }
    DEFAULT(me)
}
/// Mide las letras desde `desde` hasta el tabulador o el final. `s` acaba siempre en una letra 0.
fn charSizes(me: G, s: &mut Vec<Letra>, desde: usize) {
    if !me.screen { return; } // sin pantalla, C++ no mide: lo hace praat-graficos
    let mut i = desde;
    while s[i].kar > TAB { charSize(me, s, i); i += 1 }
    // Las letras inclinadas se salen por la derecha.
    let mut i = desde;
    while s[i].kar > TAB {
        let (a, b) = (s[i], s[i + 1]);
        if a.style & Graphics_ITALIC != 0 {
            let r = me.resolution as f64;
            if b.kar <= TAB { s[i].width = (SCREEN_SLANT_CORRECTION / 72.0 * me.fontSize).mul_add(r, a.width) }
            else if (b.style & Graphics_ITALIC == 0 && b.baseline >= a.baseline) || (a.baseline == 0 && b.baseline > 0) {
                let d = if b.kar == '.' as u32 || b.kar == ',' as u32 { 144.0 } else { 72.0 };
                s[i].width = (SCREEN_SLANT_CORRECTION / d * me.fontSize).mul_add(r, a.width)
            }
        }
        i += 1
    }
}
fn textWidth(s: &[Letra]) -> f64 { s.iter().take_while(|c| c.kar > TAB).map(|c| c.width).sum() }
/// ¿Se acaba aquí el trozo que se puede dibujar de una vez?
fn corta(a: &Letra, b: &Letra) -> bool { b.kar < 32 || b.style != a.style || b.baseline != a.baseline || b.size != a.size || b.font != a.font || b.rightToLeft != a.rightToLeft }
fn drawOneCell(mut me: G, xDC: i32, yDC: i32, lc: &mut [Letra]) {
    let em = |k: f64| k * me.fontSize * me.resolution as f64;
    let width = textWidth(lc);
    let dx = match me.horizontalTextAlignment {
        Graphics_CENTRE => -width / 2.0,
        Graphics_RIGHT => if width != 0.0 { -width - em(0.1 / 72.0) } else { 0.0 }, // if width is zero, do not step left
        _ => 1.0 + em(0.1 / 72.0),
    };
    let dy = match me.verticalTextAlignment { Graphics_BOTTOM => em(0.4 / 72.0), Graphics_HALF => em(-0.3 / 72.0), Graphics_TOP => em(-1.0 / 72.0), _ => 0.0 };
    let signo = if me.yIsZeroAtTheTop { -1.0 } else { 1.0 };
    let mut codigos: Vec<u32> = vec![];
    if me.textRotation != 0.0 {
        let (sina, cosa) = if me.textRotation == 90.0 { (1.0, 0.0) } else if me.textRotation == 270.0 { (-1.0, 0.0) } else { (me.textRotation * std::f64::consts::PI / 180.0).sin_cos() };
        let (mut xbegin, mut x) = (dx, dx);
        let mut i = 0;
        while lc[i].kar > TAB {
            let (a, b) = (lc[i], lc[i + 1]);
            codigos.push(a.code);
            x += a.width;
            if corta(&a, &b) || (me.screen && me.resolution > 150) { // we cannot rotate multiple characters on bitmap printers
                let dy2 = dy + a.baseline as f64;
                let xr = cosa.mul_add(xbegin, -(sina * dy2));
                let yr = sina.mul_add(xbegin, cosa * dy2);
                charDraw(me, (xDC as f64 + xr) as i32, (yDC as f64 + signo * yr) as i32, &a, &codigos, (x - xbegin) as i32);
                codigos.clear();
                xbegin = x;
            }
            i += 1;
        }
        return; // el cursor de texto no cambia
    }
    let inicio = xDC as f64 + dx;
    let segunda = me.secondIndent.mul_add(me.scaleX, inicio);
    let (mut x, mut y) = (inicio, yDC as f64 + signo * dy);
    if me.wrapWidth != 0.0 {
        // Replace some spaces with new-line symbols.
        let xmax = me.wrapWidth.mul_add(me.scaleX, xDC as f64) as i32 as f64;
        let (mut i, mut lastlc) = (0i64, 0i64);
        while lc[i as usize].kar >= 32 {
            x += lc[i as usize].width;
            if x > xmax { // wrap (if wrapWidth is too small, each word will be on a separate line)
                while i >= lastlc && !(lc[i as usize].kar == 32 && !lc[i as usize].link) { i -= 1 } // keep links contiguous
                if i <= lastlc { break; } // hopeless situation: no spaces; get over it
                lastlc = i;
                lc[i as usize].kar = 10; // replace space with newline
                x = segunda;
            }
            i += 1;
        }
        x = inicio; // re-initialize for second pass
    }
    let mut xbegin = x;
    let mut inLink = false;
    let mut i = 0;
    while lc[i].kar > TAB {
        let (a, b) = (lc[i], lc[i + 1]);
        if a.link {
            if !inLink {
                let descent = signo * em(0.3 / 72.0);
                enlace(otro_enlace(), |l| { l.x1 = x; l.y1 = y - descent; l.y2 = 3.0f64.mul_add(descent, y) });
                inLink = true;
            }
        } else if inLink { enlace(numberOfLinks.get(), |l| l.x2 = x); inLink = false }
        if a.kar == 10 {
            x = segunda;
            xbegin = x;
            y -= signo * em(1.2 / 72.0);
        } else {
            codigos.push(a.code);
            x += a.width;
            if corta(&a, &b) || a.link != b.link {
                charDraw(me, xbegin as i32, (y + signo * a.baseline as f64) as i32, &a, &codigos, (x - xbegin) as i32);
                codigos.clear();
                xbegin = x;
            }
        }
        i += 1;
    }
    if inLink { enlace(numberOfLinks.get(), |l| l.x2 = x) }
    me.textX = (x - me.deltaX) / me.scaleX;
    me.textY = (y - signo * dy - me.deltaY) / me.scaleY;
}
/// The function `drawCells` handles table and layout.
fn drawCells(mut me: G, mut xWC: f64, yWC: f64, mut lc: Vec<Letra>) {
    let mut tabWidth = 0.0; // only for first tab
    let (saveTextAlignment, saveWrapWidth) = (me.horizontalTextAlignment, me.wrapWidth);
    numberOfLinks.set(0);
    let mut i = 0;
    loop {
        charSizes(me, &mut lc, i);
        drawOneCell(me, me.wdx(xWC) as i32, me.wdy(yWC) as i32, &mut lc[i..]);
        while lc[i].kar != 0 && lc[i].kar != TAB { i += 1 } // find end of cell
        if lc[i].kar == 0 { break; } // end of text?
        // go to next cell
        xWC += 0.5 * tabWidth * me.fontSize / 12.0;
        tabWidth = 1.0;
        xWC += 0.5 * tabWidth * me.fontSize / 12.0;
        me.horizontalTextAlignment = Graphics_CENTRE;
        me.wrapWidth = tabWidth * me.fontSize / 12.0;
        i += 1;
    }
    me.horizontalTextAlignment = saveTextAlignment;
    me.wrapWidth = saveWrapWidth;
}
const fn k(c: char) -> u32 { c as u32 }
/// Lo que va en un enlace largo, hasta `fin`: (texto, cuánto se salta en la entrada).
/// Con más de 300 letras C++ no sale nunca del bucle; aquí se corta.
fn nombre_largo(s: &[u32], mut from: usize, fin: u32, prefijo: usize) -> (Vec<u32>, usize) {
    let (mut to, mut salta) = (vec![], 0);
    while s[from] != 0 && s[from] != fin && to.len() + prefijo < MAX_LINK_LENGTH {
        if s[from] == k('|') {
            if s[from + 1] == k('|') && s[from + 2] != 0 && s[from + 2] != fin {
                from += 2; // Include the stuff after "||" into the link info.
                salta += to.len() + prefijo + 2;
            } else { salta += to.len() + prefijo + 1; break } // skip link info as well as "|"
        }
        to.push(s[from]);
        from += 1;
    }
    (to, salta)
}
fn cadena(v: &[u32]) -> String { v.iter().filter_map(|c| char::from_u32(*c)).collect() }
/// Las letras de un texto con sus estilos. Acaba con una letra 0. Guarda los nombres de los enlaces.
pub fn parseTextIntoCellsLinesRuns(me: G, txt: &str) -> Vec<Letra> {
    let s: Vec<u32> = txt.split('\0').next().unwrap().chars().map(k).chain([0; 4]).collect();
    let mut i = 0; // `in`: s [i] es la letra que sigue a `kar`
    let mut nquote = 0;
    let mut out: Vec<Letra> = vec![];
    let (mut charSuperscript, mut charSubscript, mut charItalic, mut charBold) = (false, false, false, false);
    let (mut wordItalic, mut wordBold, mut wordCode, mut wordLink) = (false, false, false, false);
    let (mut globalSuperscript, mut globalSubscript, mut globalItalic, mut globalBold) = (false, false, false, false);
    let (mut globalCode, mut globalLink, mut verbatimLink, mut globalSmall) = (false, false, false, false);
    numberOfLinks.set(0);
    let weAreInManual = me.dollarSignIsCode;
    let weAreInNotebook = me.backquoteIsVerbatim;
    let topDownVerbatim = me.font == kGraphics_font_COURIER && weAreInNotebook;
    let mut globalVerbatim = topDownVerbatim;
    let mut thinLink = false;
    macro_rules! acaba_palabra { () => { wordItalic = false; wordBold = false; wordCode = false } }
    loop {
        let mut kar = s[i];
        if kar == 0 { break; }
        i += 1;
        let sigue = s[i];
        let codigo = me.font == kGraphics_font_COURIER || me.fontStyle == Graphics_CODE || wordCode || globalCode;
        if kar == k('^') && me.circumflexIsSuperscript {
            if globalVerbatim || verbatimLink {} else {
                if globalSuperscript { globalSuperscript = false } else if sigue == k('^') { globalSuperscript = true; i += 1 } else { charSuperscript = true }
                acaba_palabra!();
                continue;
            }
        } else if kar == k('_') && me.underscoreIsSubscript {
            if globalVerbatim || verbatimLink {} else if globalSubscript { globalSubscript = false; acaba_palabra!(); continue }
            else if sigue == k('_') { globalSubscript = true; i += 1; acaba_palabra!(); continue }
            else if !weAreInManual || weAreInNotebook { charSubscript = true; acaba_palabra!(); continue }
        } else if kar == k('%') && me.percentSignIsItalic {
            if globalVerbatim || verbatimLink {} else {
                if globalItalic { globalItalic = false } else if sigue == k('%') { globalItalic = true; i += 1 }
                else if weAreInManual { if sigue == k('`') && me.backquoteIsVerbatim { globalItalic = true } else { wordItalic = true } }
                else { charItalic = true }
                continue;
            }
        } else if kar == k('#') && me.numberSignIsBold {
            if globalVerbatim || verbatimLink {} else {
                if globalBold { globalBold = false } else if sigue == k('#') { globalBold = true; i += 1 }
                else if weAreInManual { if sigue == k('`') && me.backquoteIsVerbatim { globalBold = true } else { wordBold = true } }
                else { charBold = true }
                continue;
            }
        } else if kar == k('`') && me.backquoteIsVerbatim && !topDownVerbatim {
            if verbatimLink { verbatimLink = false; continue }
            else if globalVerbatim {
                if sigue == k('`') { i += 1 } // a double backquote means a backquote
                else { globalVerbatim = false; globalItalic = false; globalBold = false; globalLink = false; continue }
            } else { globalVerbatim = true; continue }
        } else if kar == k('$') && me.dollarSignIsCode {
            if globalVerbatim || verbatimLink {} else {
                if globalCode { globalCode = false } else if sigue == k('$') { globalCode = true; i += 1 } else { wordCode = true }
                continue;
            }
        } else if kar == k('@') && me.atSignIsLink && me.textRotation == 0.0 { // no links allowed in rotated text, because links are identified by 2-point rectangles
            if globalVerbatim {} else if globalLink { if !topDownVerbatim { globalLink = false; continue } }
            else if sigue == k('@') { // "@@Link with spaces@", "@@Page linked to|Text shown in blue@", "@@PointProcess: ||Draw...@"
                let (nombre, salta) = nombre_largo(&s, i + 1, k('@'), 0);
                enlace(otro_enlace(), |l| l.name = cadena(&nombre));
                globalLink = true;
                i += salta + 1; // skip second '@'
                continue;
            } else if sigue == k('`') && me.backquoteIsVerbatim {
                let mut nombre = vec![sigue];
                let mut from = i + 1;
                while s[from] != 0 && s[from] != k('`') && nombre.len() < MAX_LINK_LENGTH { nombre.push(s[from]); from += 1 }
                nombre.push(k('`'));
                enlace(otro_enlace(), |l| l.name = cadena(&nombre));
                i += 1; // skip the opening backquote
                verbatimLink = true;
                continue;
            } else { // "this is a @Link that consists of one word"
                let nombre: Vec<u32> = s[i..].iter().copied().take_while(|c| *c != 0 && (Melder_isWordCharacter(*c) || *c == k('_'))).take(MAX_LINK_LENGTH).collect();
                enlace(otro_enlace(), |l| l.name = cadena(&nombre));
                wordLink = true;
                continue;
            }
        } else if kar == k('\\') {
            let (kar1, kar2) = (s[i], if s[i] == 0 { 0 } else { s[i + 1] });
            let llave = k('{');
            if kar1 == 0 || kar2 == 0 {} // normal backslash symbol
            else if topDownVerbatim && ((kar1 == k('@') || kar1 == k('`')) && kar2 == llave || kar1 == k('#') && (kar2 == k('@') || kar2 == k('`')) && s[i + 2] == llave) {
                let isVerbatimLink = kar1 == k('`') || kar2 == k('`');
                thinLink = kar1 != k('#');
                let entrada = 3 - thinLink as usize;
                let (mut nombre, salta) = nombre_largo(&s, i + entrada, k('}'), isVerbatimLink as usize);
                if isVerbatimLink { nombre.insert(0, k('`')) }
                i += salta;
                if nombre.last() == Some(&k(':')) { // Replace final colon with three dots.
                    nombre.pop();
                    nombre.push(k('.'));
                    for _ in 0..2 { if nombre.len() < MAX_LINK_LENGTH { nombre.push(k('.')) } }
                }
                if isVerbatimLink && nombre.len() < MAX_LINK_LENGTH { nombre.push(k('`')) }
                enlace(otro_enlace(), |l| l.name = cadena(&nombre));
                globalLink = true;
                i += entrada;
                continue;
            }
            else if topDownVerbatim && kar1 == k('#') && kar2 == llave { globalBold = true; i += 2; continue }
            else if topDownVerbatim && kar1 == k('%') && kar2 == llave { globalItalic = true; i += 2; continue }
            else if globalVerbatim {} // normal backslash symbol
            else if kar1 == k('s') && kar2 == llave { globalSmall = true; i += 2; continue } // "\s{": small characters until corresponding '}'
            else { kar = Longchar_getInfo(kar1, kar2).u; i += 2 }
        } else if kar == k('"') { if !codigo { nquote += 1; kar = if nquote & 1 != 0 { 0x201C } else { 0x201D } } }
        else if kar == k('\'') && !me.backquoteIsVerbatim { kar = 0x2019 }
        else if kar == k('`') && !me.backquoteIsVerbatim { kar = 0x2018 }
        else if kar == k('}') {
            if globalSmall { globalSmall = false; continue }
            else if globalBold && topDownVerbatim { globalBold = false; continue }
            else if globalItalic && topDownVerbatim { globalItalic = false; continue }
            else if globalLink && topDownVerbatim { globalLink = false; continue }
        } else if kar == TAB {
            out.push(letra(TAB));
            acaba_palabra!();
            wordLink = false;
            (globalSubscript, globalSuperscript, globalItalic, globalBold, globalCode, globalLink, verbatimLink, globalSmall) = (false, false, false, false, false, false, false, false);
            (charItalic, charBold, charSuperscript, charSubscript) = (false, false, false, false);
            continue;
        } else if kar == 10 { kar = 32 }
        if (wordItalic || wordBold || wordCode || wordLink) && !Melder_isWordCharacter(kar) && kar != k('_') { acaba_palabra!(); wordLink = false }
        let link = wordLink || globalLink || verbatimLink;
        let baseline = if charSuperscript || globalSuperscript { 34 } else if charSubscript || globalSubscript { -25 } else { 0 };
        out.push(Letra {
            kar, karInfo: Longchar_getInfoFromNative(kar), link, code: k('?'), width: 0.0, baseline,
            style: if link && me.fontStyle != Graphics_CODE { if thinLink { 0 } else { Graphics_BOLD } } else {
                (if me.fontStyle & Graphics_ITALIC != 0 || charItalic || wordItalic || globalItalic { Graphics_ITALIC } else { 0 }) + if me.fontStyle & Graphics_BOLD != 0 || charBold || wordBold || globalBold { Graphics_BOLD } else { 0 }
            },
            font: if me.fontStyle == Graphics_CODE || wordCode || globalCode || globalVerbatim || verbatimLink || kar == k('/') && me.font != kGraphics_font_PALATINO { kGraphics_font_COURIER } else { me.font },
            size: if globalSmall || baseline != 0 { 80 } else { 100 },
            rightToLeft: (0x0590..=0x06FF).contains(&kar) || (0xFE70..=0xFEFF).contains(&kar) || (0xFB1E..=0xFDFF).contains(&kar),
        });
        (charItalic, charBold, charSuperscript, charSubscript) = (false, false, false, false);
    }
    out.push(letra(0));
    out
}
pub fn Graphics_textWidth(me: G, txt: &str) -> f64 {
    let mut s = parseTextIntoCellsLinesRuns(me, txt);
    charSizes(me, &mut s, 0);
    textWidth(&s) / me.scaleX
}
pub fn Graphics_rectangleText_wrapAndTruncate(me: G, x1: f64, x2: f64, y1: f64, y2: f64, text: &str) {
    if graba_texto(me, RECTANGLE_TEXT_WRAP_AND_TRUNCATE, &[x1, x2, y1, y2], text) { return; }
    let lineHeight = (1.1 / 72.0) * me.fontSize * me.resolution as f64;
    let (x1DC, x2DC) = ((me.wdx(x1) + 2.0) as i64, (me.wdx(x2) - 2.0) as i64);
    let (y1DC, y2DC) = (me.wdy(y1) as i64, me.wdy(y2) as i64);
    let direction = if me.yIsZeroAtTheTop { -1.0 } else { 1.0 };
    let availableHeight = ((y2DC - y1DC) as f64 * direction) as i32;
    let availableWidth = (x2DC - x1DC) as f64;
    let linesAvailable = ((availableHeight as f64 / lineHeight) as i32).max(1);
    if availableWidth <= 0.0 { return; }
    let mut s = parseTextIntoCellsLinesRuns(me, text);
    charSizes(me, &mut s, 0);
    let (mut width, mut linesNeeded) = (0.0, 1);
    for c in s.iter().take_while(|c| c.kar > TAB) {
        width += c.width;
        if width > availableWidth { linesNeeded += 1; if linesNeeded > linesAvailable { break; } width = 0.0 }
    }
    let lines = linesNeeded.min(linesAvailable);
    let mut startOfLine = 0;
    for iline in 1..=lines {
        width = 0.0;
        let mut p = startOfLine;
        while s[p].kar > TAB {
            width += s[p].width;
            let mut flush = width > availableWidth;
            if !flush && s[p + 1].kar <= TAB { p += 1; flush = true } // Trick for incorporating end-of-text.
            if flush {
                let x = match me.horizontalTextAlignment { Graphics_LEFT => x1DC as i32, Graphics_RIGHT => x2DC as i32, _ => me.wdx(0.5 * (x1 + x2)) as i32 };
                let y = match me.verticalTextAlignment {
                    Graphics_BOTTOM => (direction * (lines - iline) as f64).mul_add(lineHeight, y1DC as f64) as i32,
                    Graphics_TOP => (-direction * (iline - 1) as f64).mul_add(lineHeight, y2DC as f64) as i32,
                    _ => (0.5 * direction * (lines - iline * 2 + 1) as f64).mul_add(lineHeight, me.wdy(0.5 * (y1 + y2))) as i32,
                };
                let saveKar = std::mem::replace(&mut s[p].kar, 0);
                drawOneCell(me, x, y, &mut s[startOfLine..]);
                s[p].kar = saveKar;
                startOfLine = p;
                break;
            }
            p += 1;
        }
    }
}
fn nonrecorded_Graphics_text(me: G, xWC: f64, mut yWC: f64, text: &str) {
    if me.wrapWidth == 0.0 && text.contains('\n') && me.textRotation == 0.0 {
        let lineSpacingWC = (1.2 / 72.0) * me.fontSize * me.resolution as f64 / me.scaleY.abs();
        let saltos = text.matches('\n').count() as f64;
        yWC += match me.verticalTextAlignment { Graphics_TOP => 0.0, Graphics_HALF => 0.5 * saltos * lineSpacingWC, _ => saltos * lineSpacingWC };
        for linea in text.split('\n') { nonrecorded_Graphics_text(me, xWC, yWC, linea); yWC -= lineSpacingWC }
        return;
    }
    drawCells(me, xWC, yWC, parseTextIntoCellsLinesRuns(me, text))
}
pub fn Graphics_text(me: G, xWC: f64, yWC: f64, text: &str) { if !graba_texto(me, TEXT, &[xWC, yWC], text) { nonrecorded_Graphics_text(me, xWC, yWC, text) } }
/// `c`: x1, x2, margen horizontal en alturas de texto y en mm, y1, y2, margen vertical en alturas y en mm.
pub fn Graphics_rectangleText_maximalFit(mut me: G, c @ [x1, x2, mh, mh_mm, y1, y2, mv, mv_mm]: [f64; 8], text: &str) {
    if graba_texto(me, RECTANGLE_TEXT_MAXIMAL_FIT, &c, text) { return; }
    let save_fontSize = me.fontSize;
    me.fontSize = 100.0;
    let mut textWidth_wc = Graphics_textWidth(me, text);
    let mut textHeight_mm = me.fontSize * (25.4 / 72.0);
    let mut textHeight_wc = Graphics_dyMMtoWC(me, textHeight_mm);
    let (mut dx, mut dy);
    let mut vez = 0;
    loop {
        dx = Graphics_dxMMtoWC(me, (mh * textHeight_mm).max(mh_mm));
        dy = Graphics_dyMMtoWC(me, (mv * textHeight_mm).max(mv_mm));
        // The number of 0.95 guards against rounding errors in font sizes (they may always be integers).
        let maximumHorizontalScaling = 0.001f64.max(0.95 * (x2 - x1 - 2.0 * dx) / textWidth_wc);
        let maximumVerticalScaling = 0.001f64.max((y2 - y1 - 2.0 * dy) / textHeight_wc);
        let scaling = maximumHorizontalScaling.min(maximumVerticalScaling);
        if vez > 0 && scaling == 1.0 { break; } // we have converged
        me.fontSize *= scaling;
        if vez == 10 { break; }
        vez += 1;
        textWidth_wc *= scaling;
        textHeight_mm *= scaling;
        textHeight_wc *= scaling;
    }
    let xWC = match me.horizontalTextAlignment { Graphics_LEFT => x1 + dx, Graphics_RIGHT => x2 - dx, _ => 0.5 * (x1 + x2) };
    let yWC = match me.verticalTextAlignment { Graphics_BOTTOM => y1 + dy, Graphics_TOP => y2 - dy, _ => 0.5 * (y1 + y2) };
    nonrecorded_Graphics_text(me, xWC, yWC, text);
    me.fontSize = save_fontSize;
}
pub fn Graphics_inqTextX(me: G) -> f64 { me.textX }
pub fn Graphics_inqTextY(me: G) -> f64 { me.textY }
pub fn Graphics_setTextAlignment(mut me: G, hor: i32, vert: i32) {
    if hor != Graphics_NOCHANGE { me.horizontalTextAlignment = hor }
    if vert != Graphics_NOCHANGE { me.verticalTextAlignment = vert }
    graba(me, SET_TEXT_ALIGNMENT, &[hor as f64, vert as f64]);
}
pub fn Graphics_setFont(mut me: G, font: i32) { me.font = font; graba(me, SET_FONT, &[font as f64]); }
pub fn Graphics_setFontSize(mut me: G, size: f64) { me.fontSize = size; graba(me, SET_FONT_SIZE, &[size]); }
pub fn Graphics_setFontStyle(mut me: G, style: i32) { me.fontStyle = style; graba(me, SET_FONT_STYLE, &[style as f64]); }
fn estilo(me: G, bit: i32, onoff: bool) { Graphics_setFontStyle(me, if onoff { me.fontStyle | bit } else { me.fontStyle & !bit }) }
pub fn Graphics_setItalic(me: G, onoff: bool) { estilo(me, Graphics_ITALIC, onoff) }
pub fn Graphics_setBold(me: G, onoff: bool) { estilo(me, Graphics_BOLD, onoff) }
pub fn Graphics_setCode(me: G, onoff: bool) { estilo(me, Graphics_CODE, onoff) }
pub fn Graphics_setTextRotation(mut me: G, angle: f64) { me.textRotation = angle; graba(me, SET_TEXT_ROTATION, &[angle]); }
pub fn Graphics_setWrapWidth(mut me: G, wrapWidth: f64) { me.wrapWidth = wrapWidth; graba(me, SET_WRAP_WIDTH, &[wrapWidth]); }
pub fn Graphics_setSecondIndent(mut me: G, indent: f64) { me.secondIndent = indent; graba(me, SET_SECOND_INDENT, &[indent]); }
macro_rules! signos { ($($f:ident $campo:ident $op:ident),*) => { $(pub fn $f(mut me: G, si: bool) { me.$campo = si; graba(me, $op, &[si as i32 as f64]); })* } }
signos! {
    Graphics_setPercentSignIsItalic percentSignIsItalic SET_PERCENT_SIGN_IS_ITALIC, Graphics_setNumberSignIsBold numberSignIsBold SET_NUMBER_SIGN_IS_BOLD,
    Graphics_setCircumflexIsSuperscript circumflexIsSuperscript SET_CIRCUMFLEX_IS_SUPERSCRIPT, Graphics_setUnderscoreIsSubscript underscoreIsSubscript SET_UNDERSCORE_IS_SUBSCRIPT,
    Graphics_setDollarSignIsCode dollarSignIsCode SET_DOLLAR_SIGN_IS_CODE, Graphics_setBackquoteIsVerbatim backquoteIsVerbatim SET_BACKQUOTE_IS_VERBATIM, Graphics_setAtSignIsLink atSignIsLink SET_AT_SIGN_IS_LINK
}
pub fn Graphics_inqFont(me: G) -> i32 { me.font }
pub fn Graphics_inqFontSize(me: G) -> f64 { me.fontSize }
pub fn Graphics_inqFontStyle(me: G) -> i32 { me.fontStyle }
