// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Graphics_colour.cpp, ramas gdi. Copyright (C) 1992-2005,2007-2020,2022 Paul Boersma, 2013 Tom Naughton.
use crate::*;
use windows_sys::Win32::Graphics::Gdi::*;

type G = GraphicsScreen;
/// La macro RGB corta cada número a un byte: 255.
fn byte(x: f64) -> u8 { (x * 255.0) as i32 as u8 }
fn pinta_con(mut me: G, c: u32) {
    if !me.screen { return; }
    me.d_winForegroundColour = c;
    unsafe {
        SelectObject(me.d_gdiGraphicsContext, GetStockObject(BLACK_PEN));
        DeleteObject(me.d_winPen);
        me.d_winPen = CreatePen(PS_SOLID, 0, c);
        SelectObject(me.d_gdiGraphicsContext, GetStockObject(NULL_BRUSH));
        DeleteObject(me.d_winBrush);
        me.d_winBrush = CreateSolidBrush(c);
    }
}
pub(crate) fn _Graphics_setColour(me: G, c: MelderColour) { pinta_con(me, RGB(byte(c.red), byte(c.green), byte(c.blue))) }
pub fn Graphics_setColour(mut me: G, c: MelderColour) { me.colour = c; _Graphics_setColour(me, c); graba(me, SET_RGB_COLOUR, &[c.red, c.green, c.blue]); }
pub fn Graphics_setColourScale(mut me: G, colourScale: i32) { me.colourScale = colourScale; graba(me, SET_COLOUR_SCALE, &[colourScale as f64]); }
pub fn Graphics_setGrey(mut me: G, grey: f64) {
    me.colour = colour(grey, grey, grey);
    let l = byte(if grey < 0.0 { 0.0 } else if grey > 1.0 { 1.0 } else { grey });
    pinta_con(me, RGB(l, l, l));
    graba(me, SET_GREY, &[grey]);
}
/// Rectángulos [x1, y arriba, x2, y abajo], multiplicados sobre lo que hay.
fn resalta(me: G, cajas: &[[i64; 4]]) {
    if !me.screen { return; }
    thread_local!(static highlightBrush: HBRUSH = unsafe { CreateSolidBrush(RGB(255, 210, 210)) });
    let dc = me.d_gdiGraphicsContext;
    unsafe {
        SelectObject(dc, GetStockObject(NULL_PEN));
        SelectObject(dc, highlightBrush.with(|b| *b));
        SetROP2(dc, R2_MASKPEN); // using a built-in pixel-combination formula; both R2_NOTXORPEN and R2_MASKPEN make some sense
        for [a, b, c, d] in cajas { Rectangle(dc, *a as i32, *b as i32, *c as i32 + 1, *d as i32 + 1); }
        SetROP2(dc, R2_COPYPEN);
    }
    DEFAULT(me)
}
fn dc(me: G, [a, b, c, d]: [f64; 4]) -> [i64; 4] { [me.wdx(a) as i64, me.wdx(b) as i64, me.wdy(c) as i64, me.wdy(d) as i64] }
pub fn Graphics_highlight(me: G, a: f64, b: f64, c: f64, d: f64) {
    if graba(me, HIGHLIGHT, &[a, b, c, d]) { return; }
    let [x1, x2, y1, y2] = dc(me, [a, b, c, d]);
    resalta(me, &[[x1, y2, x2, y1]])
}
/// Un marco: el rectángulo de fuera menos el de dentro.
pub fn Graphics_highlight2(me: G, fuera: [f64; 4], dentro: [f64; 4]) {
    if graba(me, HIGHLIGHT2, &[fuera, dentro].concat()) { return; }
    let ([x1, x2, y1, y2], [a1, a2, b1, b2]) = (dc(me, fuera), dc(me, dentro));
    resalta(me, &[[x1, y2, x2, b2], [x1, b2, a1, b1], [a2, b2, x2, b1], [x1, b1, x2, y1]])
}
pub fn Graphics_xorOn(mut me: G, c: MelderColour) {
    if !me.screen || graba(me, XOR_ON, &[c.red, c.green, c.blue]) { return; }
    me.colour = colour(1.0 - c.red, 1.0 - c.green, 1.0 - c.blue);
    unsafe { SetROP2(me.d_gdiGraphicsContext, R2_XORPEN); }
    _Graphics_setColour(me, me.colour);
    me.duringXor = true;
}
/// El color se queda como lo dejó xorOn: el contrario del pedido.
pub fn Graphics_xorOff(mut me: G) {
    if !me.screen || graba(me, XOR_OFF, &[]) { return; }
    unsafe { SetROP2(me.d_gdiGraphicsContext, R2_COPYPEN); }
    _Graphics_setColour(me, me.colour);
    me.duringXor = false;
}
pub fn Graphics_inqColour(me: G) -> MelderColour { me.colour }
pub fn Graphics_inqColourScale(me: G) -> i32 { me.colourScale }
