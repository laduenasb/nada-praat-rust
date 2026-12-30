// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Graphics_linesAndAreas.cpp, ramas gdi. Copyright (C) 1992-2005,2007-2022,2024,2025 Paul Boersma, 2013 Tom Naughton.
//! La rama de GDI+ de v_polyline está apagada en C++ (`&& 0`) y no está aquí.
use crate::*;
use std::f64::consts::PI;
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::{POINT, RECT}, Graphics::Gdi::*};

type G = GraphicsScreen;
fn grueso(me: G) -> f64 { if me.resolution > 192 { me.lineWidth * (me.resolution as f64 / 192.0) } else { me.lineWidth } }
/// ORDER_DC: x de menor a mayor, y1 abajo.
fn ordena(me: G, [mut x1, mut x2, mut y1, mut y2]: [f64; 4]) -> [f64; 4] {
    if x1 > x2 { std::mem::swap(&mut x1, &mut x2) }
    if me.yIsZeroAtTheTop == (y2 > y1) { std::mem::swap(&mut y1, &mut y2) }
    [x1, x2, y1, y2]
}
fn MY_BRUSH(me: G) { unsafe { SelectObject(me.d_gdiGraphicsContext, GetStockObject(NULL_PEN)); SelectObject(me.d_gdiGraphicsContext, me.d_winBrush); } }
pub(crate) fn DEFAULT(me: G) { unsafe { SelectObject(me.d_gdiGraphicsContext, GetStockObject(BLACK_PEN)); SelectObject(me.d_gdiGraphicsContext, GetStockObject(NULL_BRUSH)); } }
/// Las rayas de una línea, en píxeles: raya, hueco…
pub fn rayas(lineType: i32, lineWidth_pixels: i32, resolution: i32) -> Vec<u32> {
    let factor = if resolution > 192 { 3.0 } else { 1.0 };
    let l = lineWidth_pixels;
    let (punto, hueco, raya) = (1 + l / 2, 2 + l / 4, 4 + l);
    match lineType { Graphics_DRAWN => vec![], Graphics_DOTTED => vec![punto, hueco], Graphics_DASHED => vec![raya, hueco], _ => vec![raya, hueco, punto, hueco] }.into_iter().map(|x| (factor * x as f64) as u32).collect()
}
fn winPrepareLine(mut me: G) {
    let lineWidth_pixels = ((grueso(me) + 0.5) as i32).max(1);
    let brush = LOGBRUSH {
        lbStyle: BS_SOLID, lbColor: me.d_winForegroundColour,
        lbHatch: match me.lineType { Graphics_DRAWN => 0, Graphics_DOTTED => PS_DOT as usize, Graphics_DASHED => PS_DASH as usize, _ => PS_DASHDOT as usize },
    };
    let style = rayas(me.lineType, lineWidth_pixels, me.resolution);
    unsafe {
        let tipo = (PS_GEOMETRIC | PS_ENDCAP_FLAT | if style.is_empty() { 0 } else { PS_USERSTYLE }) as u32;
        let newPen = ExtCreatePen(tipo as _, lineWidth_pixels as u32, &brush, style.len() as u32, if style.is_empty() { std::ptr::null() } else { style.as_ptr() });
        SelectObject(me.d_gdiGraphicsContext, newPen);
        DeleteObject(me.d_winPen);
        me.d_winPen = newPen;
    }
}
fn punto(p: &[f64; 2]) -> POINT { POINT { x: p[0] as i32, y: p[1] as i32 } }
fn v_polyline(me: G, xyDC: &[[f64; 2]], close: bool) {
    if !me.screen { return; }
    winPrepareLine(me);
    let mut points: Vec<POINT> = xyDC.iter().map(punto).collect();
    if close { points.push(points[0]) }
    unsafe { Polyline(me.d_gdiGraphicsContext, points.as_ptr(), points.len() as i32); }
    DEFAULT(me)
}
fn v_fillArea(me: G, xyDC: &[[f64; 2]]) {
    if !me.screen { return; }
    MY_BRUSH(me);
    let dc = me.d_gdiGraphicsContext;
    unsafe {
        BeginPath(dc);
        for (i, p) in xyDC.iter().map(punto).enumerate() { if i == 0 { MoveToEx(dc, p.x, p.y, null_mut()); } else { LineTo(dc, p.x, p.y); } }
        EndPath(dc);
        FillPath(dc);
    }
    DEFAULT(me)
}
fn Rectangulo(me: G, x1: f64, x2: f64, y1: f64, y2: f64) { unsafe { Rectangle(me.d_gdiGraphicsContext, x1 as i32, y2 as i32, (x2 + 1.0) as i32, (y1 + 1.0) as i32); } }
fn v_rectangle(me: G, r: [f64; 4]) { if me.screen { let [a, b, c, d] = ordena(me, r); winPrepareLine(me); Rectangulo(me, a, b, c, d); DEFAULT(me) } }
fn v_fillRectangle(me: G, r: [f64; 4]) { if me.screen { let [a, b, c, d] = ordena(me, r); MY_BRUSH(me); Rectangulo(me, a, b, c, d); DEFAULT(me) } }
fn Circulo(me: G, x: f64, y: f64, r: f64) { unsafe { Ellipse(me.d_gdiGraphicsContext, (x - r) as i32, (y - r) as i32, (x + r) as i32, (y + r) as i32); } }
fn v_circle(me: G, x: f64, y: f64, r: f64) { if me.screen { winPrepareLine(me); Circulo(me, x, y, r); DEFAULT(me) } }
/// NT cannot fill circles that span less than five pixels...
fn v_fillCircle(me: G, x: f64, y: f64, r: f64) { if me.screen { MY_BRUSH(me); Circulo(me, x, y, r); DEFAULT(me) } }
fn Elipse(me: G, [x1, x2, y1, y2]: [f64; 4]) { unsafe { Ellipse(me.d_gdiGraphicsContext, x1 as i32, y2 as i32, (x2 + 1.0) as i32, (y1 + 1.0) as i32); } }
fn v_ellipse(me: G, r: [f64; 4]) { if me.screen { let r = ordena(me, r); winPrepareLine(me); Elipse(me, r); DEFAULT(me) } }
fn v_fillEllipse(me: G, r: [f64; 4]) { if me.screen { let r = ordena(me, r); MY_BRUSH(me); Elipse(me, r); DEFAULT(me) } }
fn v_arc(me: G, xDC: f64, yDC: f64, rDC: f64, fromAngle: f64, toAngle: f64) {
    if !me.screen { return; }
    let mut arcAngle = toAngle as i32 - fromAngle as i32;
    if arcAngle < 0 { arcAngle += 360 }
    winPrepareLine(me);
    let (s, c) = (PI / 180.0 * fromAngle).sin_cos();
    unsafe {
        MoveToEx(me.d_gdiGraphicsContext, rDC.mul_add(c, xDC) as i32, (-rDC).mul_add(s, yDC) as i32, null_mut());
        AngleArc(me.d_gdiGraphicsContext, xDC as i32, yDC as i32, rDC as i32 as u32, fromAngle as f32, arcAngle as f32);
    }
    DEFAULT(me)
}
fn v_button(me: G, r: [f64; 4]) {
    if !me.screen { return; }
    let [x1, x2, y1, y2] = ordena(me, r);
    let dc = me.d_gdiGraphicsContext;
    thread_local!(static brush: HBRUSH = unsafe { CreateSolidBrush(RGB(191, 191, 165)) }); // 0.75, 0.75, 0.65
    unsafe {
        let mut rect = RECT { left: x1 as i32, right: x2 as i32, top: y2 as i32, bottom: y1 as i32 };
        DrawEdge(dc, &mut rect, EDGE_RAISED, BF_RECT);
        SelectObject(dc, GetStockObject(NULL_PEN));
        SelectObject(dc, brush.with(|b| *b));
        Rectangle(dc, (x1 + 1.0) as i32, (y2 + 1.0) as i32, (x2 - 1.0) as i32, (y1 - 1.0) as i32);
    }
    DEFAULT(me)
}
fn v_roundedRectangle(me: G, r: [f64; 4], radio: f64) {
    if !me.screen { return; }
    let [x1, x2, y1, y2] = ordena(me, r);
    winPrepareLine(me);
    unsafe { RoundRect(me.d_gdiGraphicsContext, x1 as i32, y2 as i32, (x2 + 1.0) as i32, (y1 + 1.0) as i32, (radio + radio) as i32, (radio + radio) as i32); }
    DEFAULT(me)
}
fn v_fillRoundedRectangle(me: G, c: [f64; 4], r: f64) {
    let dy = if me.yIsZeroAtTheTop { -r } else { r };
    let [x1, x2, y1, y2] = ordena(me, c);
    v_fillCircle(me, x2 - r, y1 + dy, r);
    v_fillCircle(me, x2 - r, y2 - dy, r);
    v_fillCircle(me, x1 + r, y2 - dy, r);
    v_fillCircle(me, x1 + r, y1 + dy, r);
    v_fillRectangle(me, [x1, x2, y1 + dy, y2 - dy]);
    v_fillRectangle(me, [x1 + r, x2 - r, y1, y2]);
}
fn wd(me: G, [x1, x2, y1, y2]: [f64; 4]) -> [f64; 4] { [me.wdx(x1), me.wdx(x2), me.wdy(y1), me.wdy(y2)] }
fn puntos(me: G, xWC: &[f64], yWC: &[f64]) -> Vec<[f64; 2]> { xWC.iter().zip(yWC).map(|(x, y)| [me.wdx(*x), me.wdy(*y)]).collect() }
fn graba_puntos(me: G, opcode: i32, x: &[f64], y: &[f64]) -> bool { me.recording && graba(me, opcode, &[&[x.len() as f64], x, y].concat()) }
pub fn Graphics_polyline(me: G, xWC: &[f64], yWC: &[f64]) { if !graba_puntos(me, POLYLINE, xWC, yWC) && xWC.len() >= 2 { v_polyline(me, &puntos(me, xWC, yWC), false) } }
pub fn Graphics_polyline_closed(me: G, xWC: &[f64], yWC: &[f64]) { if !graba_puntos(me, POLYLINE_CLOSED, xWC, yWC) && !xWC.is_empty() { v_polyline(me, &puntos(me, xWC, yWC), true) } }
pub fn Graphics_fillArea(me: G, xWC: &[f64], yWC: &[f64]) { if !graba_puntos(me, FILL_AREA, xWC, yWC) && xWC.len() >= 3 { v_fillArea(me, &puntos(me, xWC, yWC)) } }
pub fn Graphics_line(me: G, x1WC: f64, y1WC: f64, x2WC: f64, y2WC: f64) { if !graba(me, LINE, &[x1WC, y1WC, x2WC, y2WC]) { v_polyline(me, &puntos(me, &[x1WC, x2WC], &[y1WC, y2WC]), false) } }

/// Los puntos de una curva, en píxeles y recortados a la ventana. Con muchas muestras, una raya vertical por píxel.
/// `y(i)` da la muestra i, contando desde 1 hasta `n`.
pub fn puntos_de_funcion<T: Copy + PartialOrd + Into<f64>>(me: G, y: impl Fn(i64) -> T, ix1: i64, ix2: i64, x1WC: f64, x2WC: f64) -> Vec<[f64; 2]> {
    let (clipy1, clipy2) = (me.wdy(me.WC[2]) as i64, me.wdy(me.WC[3]) as i64);
    let n = ix2 - ix1 + 1;
    if n <= 1 || me.scaleX == 0.0 { return vec![]; }
    let dx = (x2WC - x1WC) / (n - 1) as f64;
    let offsetX = (-ix1 as f64).mul_add(dx, x1WC);
    let translation = me.wdx(offsetX);
    let scale = dx * me.scaleX;
    let x1DC = (ix1 as f64).mul_add(scale, translation) as i64;
    let x2DC = (ix2 as f64).mul_add(scale, translation) as i64;
    let recorta = |v: i64| if me.yIsZeroAtTheTop { let v = if v > clipy1 { clipy1 } else { v }; if v < clipy2 { clipy2 } else { v } } else { let v = if v < clipy1 { clipy1 } else { v }; if v > clipy2 { clipy2 } else { v } };
    if n > (x2DC - x1DC + 1) * 2 {
        let numberOfPixels = x2DC - x1DC + 1;
        let mut p: Vec<[f64; 2]> = vec![];
        let mut lastMini: Option<T> = None;
        for i in 0..numberOfPixels {
            let jmin = ((i as f64 / scale + ix1 as f64) as i64).min(ix2);
            let jmax = (((i + 1) as f64 / scale + ix1 as f64) as i64).min(ix2);
            let mut mini = y(jmin);
            let mut maxi = mini;
            for j in jmin + 1..=jmax { let value = y(j); if value > maxi { maxi = value } else if value < mini { mini = value } } // one point overlap
            let minDC = recorta(me.wdy(mini.into()) as i64) as f64;
            let maxDC = recorta(me.wdy(maxi.into()) as i64) as f64;
            let x = (x1DC + i) as f64;
            let ultimo = p.last().map(|q| q[1]);
            if i == 0 { if y(jmin) < y(jmax) { p.extend([[x, minDC], [x, maxDC]]) } else { p.extend([[x, maxDC], [x, minDC]]) } }
            else if ultimo == Some(minDC) { p.push([x, maxDC]) }
            else if ultimo == Some(maxDC) { p.push([x, minDC]) }
            else if lastMini.is_some_and(|l| mini > l) { p.extend([[x, minDC], [x, maxDC]]) }
            else { p.extend([[x, maxDC], [x, minDC]]) }
            lastMini = Some(mini);
        }
        p
    } else { (ix1..=ix2).map(|ix| [(ix as f64).mul_add(scale, translation), recorta(me.wdy(y(ix).into()) as i64) as f64]).collect() }
}
/// yWC [ix1..ix2] de C++ es aquí el trozo entero.
pub fn Graphics_function(me: G, yWC: &[f64], x1WC: f64, x2WC: f64) {
    if me.recording { if yWC.len() >= 2 { graba(me, FUNCTION, &[&[yWC.len() as f64, x1WC, x2WC], yWC].concat()); } return; }
    let p = puntos_de_funcion(me, |i| yWC[i as usize - 1], 1, yWC.len() as i64, x1WC, x2WC);
    if !p.is_empty() { v_polyline(me, &p, false) }
}
/// Una muestra de cada `stride`. No se puede grabar.
pub fn Graphics_function16(me: G, yWC: &[i16], stride: usize, x1WC: f64, x2WC: f64) {
    assert!(!me.recording, "Graphics_function16: cannot be used during graphics recording.");
    let p = puntos_de_funcion(me, |i| yWC[(i as usize - 1) * stride], 1, yWC.len().div_ceil(stride) as i64, x1WC, x2WC);
    if !p.is_empty() { v_polyline(me, &p, false) }
}
fn mm(me: G, x: f64) -> f64 { x * me.resolution as f64 / 25.4 }
pub fn Graphics_rectangle(me: G, a: f64, b: f64, c: f64, d: f64) { if !graba(me, RECTANGLE, &[a, b, c, d]) { v_rectangle(me, wd(me, [a, b, c, d])) } }
pub fn Graphics_fillRectangle(me: G, a: f64, b: f64, c: f64, d: f64) { if !graba(me, FILL_RECTANGLE, &[a, b, c, d]) { v_fillRectangle(me, wd(me, [a, b, c, d])) } }
pub fn Graphics_roundedRectangle(me: G, a: f64, b: f64, c: f64, d: f64, r_mm: f64) { if !graba(me, ROUNDED_RECTANGLE, &[a, b, c, d, r_mm]) { v_roundedRectangle(me, wd(me, [a, b, c, d]), mm(me, r_mm)) } }
pub fn Graphics_fillRoundedRectangle(me: G, a: f64, b: f64, c: f64, d: f64, r_mm: f64) { if !graba(me, FILL_ROUNDED_RECTANGLE, &[a, b, c, d, r_mm]) { v_fillRoundedRectangle(me, wd(me, [a, b, c, d]), mm(me, r_mm)) } }
pub fn Graphics_button(me: G, a: f64, b: f64, c: f64, d: f64) { if !graba(me, BUTTON, &[a, b, c, d]) { v_button(me, wd(me, [a, b, c, d])) } }
pub fn Graphics_innerRectangle(me: G, a: f64, b: f64, c: f64, d: f64) {
    if graba(me, INNER_RECTANGLE, &[a, b, c, d]) { return; }
    let dy = if me.yIsZeroAtTheTop { -1.0 } else { 1.0 };
    let [x1, x2, y1, y2] = wd(me, [a, b, c, d]);
    v_rectangle(me, [x1 + 1.0, x2 - 1.0, y1 + dy, y2 - dy])
}
pub fn Graphics_circle(me: G, x: f64, y: f64, r: f64) { if !graba(me, CIRCLE, &[x, y, r]) { v_circle(me, me.wdx(x), me.wdy(y), me.scaleX * r) } }
pub fn Graphics_circle_mm(me: G, x: f64, y: f64, diameter: f64) { if !graba(me, CIRCLE_MM, &[x, y, diameter]) { v_circle(me, me.wdx(x), me.wdy(y), mm(me, 0.5 * diameter)) } }
pub fn Graphics_fillCircle(me: G, x: f64, y: f64, r: f64) { if !graba(me, FILL_CIRCLE, &[x, y, r]) { v_fillCircle(me, me.wdx(x), me.wdy(y), me.scaleX * r) } }
pub fn Graphics_fillCircle_mm(me: G, x: f64, y: f64, diameter: f64) { if !graba(me, FILL_CIRCLE_MM, &[x, y, diameter]) { v_fillCircle(me, me.wdx(x), me.wdy(y), mm(me, 0.5 * diameter)) } }
pub fn Graphics_speckle(me: G, x: f64, y: f64) { if !graba(me, SPECKLE, &[x, y]) { v_fillCircle(me, me.wdx(x), me.wdy(y), mm(me, 0.5 * me.speckleSize)) } }
fn caja_mm(me: G, x: f64, y: f64, horSide: f64, vertSide: f64) -> [f64; 4] {
    let (x, y, h, v) = (me.wdx(x), me.wdy(y), mm(me, 0.5 * horSide), mm(me, 0.5 * vertSide));
    if me.yIsZeroAtTheTop { [x - h, x + h, y + v, y - v] } else { [x - h, x + h, y - v, y + v] }
}
pub fn Graphics_rectangle_mm(me: G, x: f64, y: f64, horSide: f64, vertSide: f64) { if !graba(me, RECTANGLE_MM, &[x, y, horSide, vertSide]) { v_rectangle(me, caja_mm(me, x, y, horSide, vertSide)) } }
pub fn Graphics_fillRectangle_mm(me: G, x: f64, y: f64, horSide: f64, vertSide: f64) { if !graba(me, FILL_RECTANGLE_MM, &[x, y, horSide, vertSide]) { v_fillRectangle(me, caja_mm(me, x, y, horSide, vertSide)) } }
pub fn Graphics_ellipse(me: G, a: f64, b: f64, c: f64, d: f64) { if !graba(me, ELLIPSE, &[a, b, c, d]) { v_ellipse(me, wd(me, [a, b, c, d])) } }
pub fn Graphics_fillEllipse(me: G, a: f64, b: f64, c: f64, d: f64) { if !graba(me, FILL_ELLIPSE, &[a, b, c, d]) { v_fillEllipse(me, wd(me, [a, b, c, d])) } }
pub fn Graphics_arc(me: G, x: f64, y: f64, r: f64, from: f64, to: f64) { if !graba(me, ARC, &[x, y, r, from, to]) { v_arc(me, me.wdx(x), me.wdy(y), me.scaleX * r, from, to) } }
/// NYI v_fillArc: solo dibuja el borde.
pub fn Graphics_fillArc(me: G, x: f64, y: f64, r: f64, from: f64, to: f64) { if !graba(me, FILL_ARC, &[x, y, r, from, to]) { v_arc(me, me.wdx(x), me.wdy(y), me.scaleX * r, from, to) } }
fn v_arrowHead(me: G, x: f64, y: f64, angle: f64) {
    let size = 10.0 * me.resolution as f64 * me.arrowSize / 72.0;
    let p = |a: f64| { let (s, c) = (a * PI / 180.0).sin_cos(); [c.mul_add(size, x), (-s).mul_add(size, y)] };
    v_fillArea(me, &[p(angle + 160.0), [x, y], p(angle - 160.0)])
}
/// (ángulo, tamaño de la punta, signo de y, factor)
fn flecha(me: G, p: &[[f64; 2]]) -> (f64, f64, f64, f64) {
    let signo = if me.yIsZeroAtTheTop { -1.0 } else { 1.0 };
    ((180.0 / PI) * ((p[1][1] - p[0][1]) * signo).atan2(p[1][0] - p[0][0]), if me.screen { 10.0 * me.resolution as f64 * me.arrowSize / 72.0 } else { me.resolution as f64 * me.arrowSize / 10.0 }, signo, if me.screen { 0.7 } else { 0.6 })
}
pub fn Graphics_arrow(me: G, x1WC: f64, y1WC: f64, x2WC: f64, y2WC: f64) {
    if graba(me, ARROW, &[x1WC, y1WC, x2WC, y2WC]) { return; }
    let p = puntos(me, &[x1WC, x2WC], &[y1WC, y2WC]);
    let (angle, size, signo, f) = flecha(me, &p);
    let (s, c) = ((angle - 180.0) * PI / 180.0).sin_cos();
    v_polyline(me, &[p[0], [(f * c).mul_add(size, p[1][0]), (signo * f * s).mul_add(size, p[1][1])]], false);
    v_arrowHead(me, p[1][0], p[1][1], angle)
}
pub fn Graphics_doubleArrow(me: G, x1WC: f64, y1WC: f64, x2WC: f64, y2WC: f64) {
    if graba(me, DOUBLE_ARROW, &[x1WC, y1WC, x2WC, y2WC]) { return; }
    let p = puntos(me, &[x1WC, x2WC], &[y1WC, y2WC]);
    let (angle, size, signo, f) = flecha(me, &p);
    let corre = |q: [f64; 2], a: f64| { let (s, c) = (a * PI / 180.0).sin_cos(); [(f * c).mul_add(size, q[0]), (signo * f * s).mul_add(size, q[1])] };
    v_polyline(me, &[corre(p[0], angle), corre(p[1], angle - 180.0)], false);
    v_arrowHead(me, p[0][0], p[0][1], angle + 180.0);
    v_arrowHead(me, p[1][0], p[1][1], angle)
}
pub fn Graphics_arcArrow(me: G, x: f64, y: f64, r: f64, from: f64, to: f64, arrowAtStart: bool, arrowAtEnd: bool) {
    if graba(me, ARC_ARROW, &[x, y, r, from, to, arrowAtStart as i32 as f64, arrowAtEnd as i32 as f64]) { return; }
    v_arc(me, me.wdx(x), me.wdy(y), me.scaleX * r, from, to);
    let punta = |a: f64, giro: f64| { let (s, c) = (a * (PI / 180.0)).sin_cos(); v_arrowHead(me, me.wdx(r.mul_add(c, x)), me.wdy(r.mul_add(s, y)), a + giro) };
    if arrowAtStart { punta(from, -90.0) }
    if arrowAtEnd { punta(to, 90.0) }
}
pub fn Graphics_setLineType(mut me: G, lineType: i32) { me.lineType = lineType; graba(me, SET_LINE_TYPE, &[lineType as f64]); }
pub fn Graphics_setLineWidth(mut me: G, lineWidth: f64) { me.lineWidth = lineWidth; graba(me, SET_LINE_WIDTH, &[lineWidth]); }
pub fn Graphics_setArrowSize(mut me: G, arrowSize: f64) { me.arrowSize = arrowSize; graba(me, SET_ARROW_SIZE, &[arrowSize]); }
pub fn Graphics_setSpeckleSize(mut me: G, speckleSize: f64) { me.speckleSize = speckleSize; graba(me, SET_SPECKLE_SIZE, &[speckleSize]); }
pub fn Graphics_inqLineType(me: G) -> i32 { me.lineType }
pub fn Graphics_inqLineWidth(me: G) -> f64 { me.lineWidth }
pub fn Graphics_inqArrowSize(me: G) -> f64 { me.arrowSize }
pub fn Graphics_inqSpeckleSize(me: G) -> f64 { me.speckleSize }
