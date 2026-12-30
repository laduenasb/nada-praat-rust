// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Graphics.cpp y sys/Graphics_record.cpp: el estado y la grabación. Copyright (C) 1992-2008,2010-2025 Paul Boersma.
//!
//! La grabación es la de C++: una lista de números con el código, cuántos argumentos y los argumentos; los textos van en
//! UTF-8 dentro de los números. Así la mezcla de grabar y dibujar es la misma. Los dibujos de los datos los graba
//! praat-graficos; `anade_grabacion` los trae aquí.
use crate::*;
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::{Gdi::*, GdiPlus::GpBitmap};
use windows_sys::Win32::Foundation::HWND;

pub const Graphics_NOCHANGE: i32 = -1;
pub const Graphics_LEFT: i32 = 0;
pub const Graphics_CENTRE: i32 = 1;
pub const Graphics_RIGHT: i32 = 2;
pub const Graphics_BOTTOM: i32 = 0;
pub const Graphics_HALF: i32 = 1;
pub const Graphics_TOP: i32 = 2;
pub const Graphics_BASELINE: i32 = 3;
pub const Graphics_NORMAL: i32 = 0;
pub const Graphics_BOLD: i32 = 1;
pub const Graphics_ITALIC: i32 = 2;
pub const Graphics_BOLD_ITALIC: i32 = 3;
pub const Graphics_CODE: i32 = 4;
pub const Graphics_DRAWN: i32 = 0;
pub const Graphics_DOTTED: i32 = 1;
pub const Graphics_DASHED: i32 = 2;
pub const Graphics_DASHED_DOTTED: i32 = 3;
pub const kGraphics_font_HELVETICA: i32 = 0;
pub const kGraphics_font_TIMES: i32 = 1;
pub const kGraphics_font_COURIER: i32 = 2;
pub const kGraphics_font_PALATINO: i32 = 3;

/// MelderColour: rojo, verde y azul de 0 a 1.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct MelderColour { pub red: f64, pub green: f64, pub blue: f64 }
pub const fn colour(red: f64, green: f64, blue: f64) -> MelderColour { MelderColour { red, green, blue } }
pub const Melder_BLACK: MelderColour = colour(0.0, 0.0, 0.0);
pub const Melder_WHITE: MelderColour = colour(1.0, 1.0, 1.0);
pub const Melder_RED: MelderColour = colour(0.865, 0.034, 0.026);
pub const Melder_GREEN: MelderColour = colour(0.000, 0.500, 0.069);
pub const Melder_BLUE: MelderColour = colour(0.000, 0.000, 0.828);
pub const Melder_CYAN: MelderColour = colour(0.009, 0.669, 0.918);
pub const Melder_MAGENTA: MelderColour = colour(0.949, 0.033, 0.519);
pub const Melder_YELLOW: MelderColour = colour(0.984, 0.951, 0.020);
pub const Melder_SILVER: MelderColour = colour(0.75, 0.75, 0.75);
pub const Melder_GREY: MelderColour = colour(0.5, 0.5, 0.5);

/// structGraphics y structGraphicsScreen juntos.
pub struct structGraphicsScreen {
    pub screen: bool, pub printer: bool, pub metafile: bool, pub yIsZeroAtTheTop: bool,
    pub d_drawingArea: GuiDrawingArea,
    pub resolution: i32,
    pub d_x1DCmin: i64, pub d_x2DCmax: i64, pub d_y1DCmin: i64, pub d_y2DCmax: i64,
    pub d_x1DC: i64, pub d_x2DC: i64, pub d_y1DC: i64, pub d_y2DC: i64,
    /// x1, x2, y1, y2, como en todas las órdenes.
    pub wNDC: [f64; 4], pub NDC: [f64; 4], pub WC: [f64; 4],
    pub deltaX: f64, pub deltaY: f64, pub scaleX: f64, pub scaleY: f64,
    pub lineType: i32, pub colour: MelderColour, pub lineWidth: f64, pub arrowSize: f64, pub speckleSize: f64, pub colourScale: i32,
    pub horizontalTextAlignment: i32, pub verticalTextAlignment: i32,
    pub textRotation: f64, pub wrapWidth: f64, pub secondIndent: f64, pub textX: f64, pub textY: f64,
    pub font: i32, pub fontSize: f64, pub fontStyle: i32,
    pub percentSignIsItalic: bool, pub numberSignIsBold: bool, pub circumflexIsSuperscript: bool, pub underscoreIsSubscript: bool,
    pub dollarSignIsCode: bool, pub backquoteIsVerbatim: bool, pub atSignIsLink: bool,
    pub recording: bool, pub duringXor: bool, pub record: Vec<f64>,
    pub outerViewport: [f64; 4], pub horTick: f64, pub vertTick: f64,
    pub d_isPng: bool, pub d_file: std::path::PathBuf,
    pub d_winWindow: HWND, pub d_gdiGraphicsContext: HDC, pub d_winForegroundColour: u32, pub d_winPen: HPEN, pub d_winBrush: HBRUSH,
    pub d_useGdiplus: bool, pub d_gdiBitmap: HBITMAP, pub d_gdiplusBitmap: *mut GpBitmap,
}
pub type GraphicsScreen = Ref<structGraphicsScreen>;
impl structGraphicsScreen {
    pub(crate) fn wdx(&self, x: f64) -> f64 { x.mul_add(self.scaleX, self.deltaX) }
    pub(crate) fn wdy(&self, y: f64) -> f64 { y.mul_add(self.scaleY, self.deltaY) }
}
pub(crate) fn computeTrafo(mut me: GraphicsScreen) {
    let [x1NDC, x2NDC, y1NDC, y2NDC] = me.NDC;
    let [x1WC, x2WC, y1WC, y2WC] = me.WC;
    let [x1w, x2w, y1w, y2w] = me.wNDC;
    let worldScaleX = (x2NDC - x1NDC) / (x2WC - x1WC);
    let worldScaleY = (y2NDC - y1NDC) / (y2WC - y1WC);
    me.deltaX = (-x1WC).mul_add(worldScaleX, x1NDC);
    me.deltaY = (-y1WC).mul_add(worldScaleY, y1NDC);
    let workScaleX = (me.d_x2DC - me.d_x1DC) as f64 / (x2w - x1w);
    me.deltaX = (me.deltaX - x1w).mul_add(workScaleX, me.d_x1DC as f64);
    let (a, b) = if me.yIsZeroAtTheTop { (me.d_y2DC, me.d_y1DC) } else { (me.d_y1DC, me.d_y2DC) };
    let workScaleY = (b as i32).wrapping_sub(a as i32) as f64 / (y2w - y1w);
    me.deltaY = (me.deltaY - y1w).mul_add(workScaleY, a as f64);
    me.scaleX = worldScaleX * workScaleX;
    me.scaleY = worldScaleY * workScaleY;
}
/// Graphics_init. Una resolución que Praat no admite es un fallo del programa, como en C++.
pub(crate) fn Graphics_init(resolution: i32) -> GraphicsScreen {
    assert!([90, 96, 100, 119, 120, 150, 180, 200, 204, 300, 360, 600, 690, 720, 900, 1200].contains(&resolution), "Unsupported resolution {resolution} dpi.");
    const UNO: [f64; 4] = [0.0, 1.0, 0.0, 1.0];
    let me = GraphicsScreen::nuevo(structGraphicsScreen {
        screen: false, printer: false, metafile: false, yIsZeroAtTheTop: false, d_drawingArea: nulo(), resolution,
        d_x1DCmin: 0, d_x2DCmax: 324000, d_y1DCmin: 0, d_y2DCmax: 324000, d_x1DC: 0, d_x2DC: 324000, d_y1DC: 0, d_y2DC: 324000, // enough for 60-inch wide canvases at 5400 dpi
        wNDC: UNO, NDC: UNO, WC: UNO, deltaX: 0.0, deltaY: 0.0, scaleX: 0.0, scaleY: 0.0,
        lineType: 0, colour: Melder_BLACK, lineWidth: 1.0, arrowSize: 1.0, speckleSize: 1.0, colourScale: 0, horizontalTextAlignment: 0, verticalTextAlignment: 0,
        textRotation: 0.0, wrapWidth: 0.0, secondIndent: 0.0, textX: 0.0, textY: 0.0, font: kGraphics_font_HELVETICA, fontSize: 10.0, fontStyle: Graphics_NORMAL,
        percentSignIsItalic: true, numberSignIsBold: true, circumflexIsSuperscript: true, underscoreIsSubscript: true, dollarSignIsCode: false, backquoteIsVerbatim: false, atSignIsLink: false,
        recording: false, duringXor: false, record: vec![], outerViewport: [0.0; 4], horTick: 0.0, vertTick: 0.0, d_isPng: false, d_file: Default::default(),
        d_winWindow: null_mut(), d_gdiGraphicsContext: null_mut(), d_winForegroundColour: 0, d_winPen: null_mut(), d_winBrush: null_mut(), d_useGdiplus: false, d_gdiBitmap: null_mut(), d_gdiplusBitmap: null_mut(),
    });
    computeTrafo(me);
    me
}
/// Sin pantalla: guarda el estado y la grabación.
pub fn Graphics_create(resolution: i32) -> GraphicsScreen { Graphics_init(resolution) }
pub fn Graphics_getResolution(me: GraphicsScreen) -> i32 { me.resolution }
pub fn Graphics_setWsViewport(me: GraphicsScreen, mut x1DC: i64, mut x2DC: i64, mut y1DC: i64, mut y2DC: i64) {
    if x1DC < me.d_x1DCmin || x2DC > me.d_x2DCmax || y1DC < me.d_y1DCmin || y2DC > me.d_y2DCmax {
        Melder_warning(&format!("Graphics_setWsViewport: coordinates too large:\n{x1DC}..{x2DC} x {y1DC}..{y2DC} goes outside {}..{} x {}..{}.", me.d_x1DCmin, me.d_x2DCmax, me.d_y1DCmin, me.d_y2DCmax));
        (x1DC, x2DC, y1DC, y2DC) = (me.d_x1DCmin, me.d_x2DCmax, me.d_y1DCmin, me.d_y2DCmax);
    }
    if me.screen && me.printer {
        // Map page coordinates to paper coordinates.
        let (x, y) = unsafe { (GetDeviceCaps(me.d_gdiGraphicsContext, PHYSICALOFFSETX as i32) as i64, GetDeviceCaps(me.d_gdiGraphicsContext, PHYSICALOFFSETY as i32) as i64) };
        (x1DC, x2DC, y1DC, y2DC) = (x1DC - x, x2DC - x, y1DC - y, y2DC - y);
    }
    Graphics_resetWsViewport(me, x1DC, x2DC, y1DC, y2DC)
}
pub fn Graphics_resetWsViewport(mut me: GraphicsScreen, x1DC: i64, x2DC: i64, y1DC: i64, y2DC: i64) {
    (me.d_x1DC, me.d_x2DC, me.d_y1DC, me.d_y2DC) = (x1DC, x2DC, y1DC, y2DC);
    computeTrafo(me)
}
pub fn Graphics_inqWsViewport(me: GraphicsScreen) -> [i64; 4] { [me.d_x1DC, me.d_x2DC, me.d_y1DC, me.d_y2DC] }
pub fn Graphics_setWsWindow(mut me: GraphicsScreen, x1NDC: f64, x2NDC: f64, y1NDC: f64, y2NDC: f64) { me.wNDC = [x1NDC, x2NDC, y1NDC, y2NDC]; computeTrafo(me); graba(me, SET_WS_WINDOW, &[x1NDC, x2NDC, y1NDC, y2NDC]); }
pub fn Graphics_inqWsWindow(me: GraphicsScreen) -> [f64; 4] { me.wNDC }
pub fn Graphics_DCtoWC(me: GraphicsScreen, xDC: i64, yDC: i64) -> (f64, f64) {
    ((xDC as f64 + 0.5 - me.deltaX) / me.scaleX, (yDC as f64 + if me.yIsZeroAtTheTop { -0.5 } else { 0.5 } - me.deltaY) / me.scaleY)
}
pub fn Graphics_WCtoDC(me: GraphicsScreen, xWC: f64, yWC: f64) -> (i64, i64) { (me.wdx(xWC) as i64, me.wdy(yWC) as i64) }
pub fn Graphics_setViewport(mut me: GraphicsScreen, x1NDC: f64, x2NDC: f64, y1NDC: f64, y2NDC: f64) { me.NDC = [x1NDC, x2NDC, y1NDC, y2NDC]; computeTrafo(me); graba(me, SET_VIEWPORT, &[x1NDC, x2NDC, y1NDC, y2NDC]); }
pub fn Graphics_setInner(mut me: GraphicsScreen) {
    let margin = 2.8 * me.fontSize * me.resolution as f64 / 72.0;
    let [x1, x2, y1, y2] = me.NDC;
    let wDC = (me.d_x2DC - me.d_x1DC) as f64 / (me.wNDC[1] - me.wNDC[0]) * (x2 - x1);
    let hDC = (me.d_y2DC - me.d_y1DC).abs() as f64 / (me.wNDC[3] - me.wNDC[2]) * (y2 - y1);
    let (mut dx, mut dy) = (1.5 * margin / wDC, margin / hDC);
    me.horTick = 0.06 * dx;
    me.vertTick = 0.09 * dy;
    if dx > 0.4 { dx = 0.4 }
    if dy > 0.4 { dy = 0.4 }
    me.horTick /= 1.0 - 2.0 * dx;
    me.vertTick /= 1.0 - 2.0 * dy;
    me.outerViewport = me.NDC;
    let mezcla = |d: f64, a: f64, b: f64| (1.0 - d).mul_add(a, d * b);
    me.NDC = [mezcla(dx, x1, x2), mezcla(dx, x2, x1), mezcla(dy, y1, y2), mezcla(dy, y2, y1)];
    computeTrafo(me);
    graba(me, SET_INNER, &[]);
}
pub fn Graphics_unsetInner(mut me: GraphicsScreen) { me.NDC = me.outerViewport; computeTrafo(me); graba(me, UNSET_INNER, &[]); }
pub fn Graphics_setWindow(mut me: GraphicsScreen, x1WC: f64, x2WC: f64, y1WC: f64, y2WC: f64) { me.WC = [x1WC, x2WC, y1WC, y2WC]; computeTrafo(me); graba(me, SET_WINDOW, &[x1WC, x2WC, y1WC, y2WC]); }
pub fn Graphics_inqViewport(me: GraphicsScreen) -> [f64; 4] { me.NDC }
pub fn Graphics_inqWindow(me: GraphicsScreen) -> [f64; 4] { me.WC }
pub fn Graphics_insetViewport(me: GraphicsScreen, x1rel: f64, x2rel: f64, y1rel: f64, y2rel: f64) -> [f64; 4] {
    let previous @ [a, b, c, d] = me.NDC;
    Graphics_setViewport(me, (1.0 - x1rel).mul_add(a, x1rel * b), x2rel.mul_add(b, (1.0 - x2rel) * a), (1.0 - y1rel).mul_add(c, y1rel * d), y2rel.mul_add(d, (1.0 - y2rel) * c));
    previous
}
pub fn Graphics_resetViewport(me: GraphicsScreen, v: [f64; 4]) { Graphics_setViewport(me, v[0], v[1], v[2], v[3]) }
fn arriba(me: GraphicsScreen) -> f64 { if me.yIsZeroAtTheTop { -25.4 } else { 25.4 } }
pub fn Graphics_dxMMtoWC(me: GraphicsScreen, dx_mm: f64) -> f64 { dx_mm * me.resolution as f64 / (25.4 * me.scaleX) }
pub fn Graphics_dyMMtoWC(me: GraphicsScreen, dy_mm: f64) -> f64 { dy_mm * me.resolution as f64 / (arriba(me) * me.scaleY) }
pub fn Graphics_dxWCtoMM(me: GraphicsScreen, dxWC: f64) -> f64 { dxWC * me.scaleX * 25.4 / me.resolution as f64 }
pub fn Graphics_dyWCtoMM(me: GraphicsScreen, dyWC: f64) -> f64 { dyWC * me.scaleY * arriba(me) / me.resolution as f64 }
pub fn Graphics_distanceWCtoMM(me: GraphicsScreen, x1WC: f64, y1WC: f64, x2WC: f64, y2WC: f64) -> f64 { ((x1WC - x2WC) * me.scaleX).hypot((y1WC - y2WC) * me.scaleY) * 25.4 / me.resolution as f64 }

// Los códigos de GraphicsP.h.
macro_rules! codigos { ($($n:ident = $v:literal),* $(,)?) => { $(pub(crate) const $n: i32 = $v;)* } }
codigos! {
    SET_VIEWPORT = 101, SET_INNER = 102, UNSET_INNER = 103, SET_WINDOW = 104, TEXT = 105, POLYLINE = 106, LINE = 107, ARROW = 108, FILL_AREA = 109, FUNCTION = 110, RECTANGLE = 111, FILL_RECTANGLE = 112,
    CIRCLE = 113, FILL_CIRCLE = 114, ARC = 115, ARC_ARROW = 116, HIGHLIGHT = 117, CELL_ARRAY = 118, SET_FONT = 119, SET_FONT_SIZE = 120, SET_FONT_STYLE = 121, SET_TEXT_ALIGNMENT = 122, SET_TEXT_ROTATION = 123,
    SET_LINE_TYPE = 124, SET_LINE_WIDTH = 125, SET_STANDARD_COLOUR = 126, SET_GREY = 127, MARK_GROUP = 128, ELLIPSE = 129, FILL_ELLIPSE = 130, CIRCLE_MM = 131, FILL_CIRCLE_MM = 132, IMAGE8 = 133,
    UNHIGHLIGHT = 134, XOR_ON = 135, XOR_OFF = 136, RECTANGLE_MM = 137, FILL_RECTANGLE_MM = 138, SET_WS_WINDOW = 139, SET_WRAP_WIDTH = 140, SET_SECOND_INDENT = 141, SET_PERCENT_SIGN_IS_ITALIC = 142,
    SET_NUMBER_SIGN_IS_BOLD = 143, SET_CIRCUMFLEX_IS_SUPERSCRIPT = 144, SET_UNDERSCORE_IS_SUBSCRIPT = 145, SET_DOLLAR_SIGN_IS_CODE = 146, SET_AT_SIGN_IS_LINK = 147, BUTTON = 148, ROUNDED_RECTANGLE = 149,
    FILL_ROUNDED_RECTANGLE = 150, FILL_ARC = 151, INNER_RECTANGLE = 152, CELL_ARRAY8 = 153, IMAGE = 154, HIGHLIGHT2 = 155, UNHIGHLIGHT2 = 156, SET_ARROW_SIZE = 157, DOUBLE_ARROW = 158, SET_RGB_COLOUR = 159,
    IMAGE_FROM_FILE = 160, POLYLINE_CLOSED = 161, CELL_ARRAY_COLOUR = 162, IMAGE_COLOUR = 163, SET_COLOUR_SCALE = 164, SET_SPECKLE_SIZE = 165, SPECKLE = 166, CLEAR_WS = 167, SET_BACKQUOTE_IS_VERBATIM = 168,
    RECTANGLE_TEXT_WRAP_AND_TRUNCATE = 169, RECTANGLE_TEXT_MAXIMAL_FIT = 170,
}
/// Si se está grabando, apunta la orden y dice que sí.
pub(crate) fn graba(mut me: GraphicsScreen, opcode: i32, args: &[f64]) -> bool {
    if me.recording { me.record.extend([opcode as f64, args.len() as f64]); me.record.extend_from_slice(args) }
    me.recording
}
/// sput: el texto en UTF-8 con su cero final, de ocho en ocho bytes. Lo que sobra va a cero.
pub(crate) fn graba_texto(me: GraphicsScreen, opcode: i32, args: &[f64], texto: &str) -> bool {
    if !me.recording { return false; }
    let mut b = texto.split('\0').next().unwrap().as_bytes().to_vec();
    b.resize((b.len() / 8 + 1) * 8, 0);
    let mut v = args.to_vec();
    v.push((b.len() / 8) as f64);
    v.extend(b.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())));
    graba(me, opcode, &v)
}
fn lee_texto(v: &[f64]) -> String {
    let b: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
    String::from_utf8_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]).into_owned()
}
pub fn Graphics_startRecording(mut me: GraphicsScreen) -> bool { std::mem::replace(&mut me.recording, true) }
pub fn Graphics_stopRecording(mut me: GraphicsScreen) -> bool { std::mem::replace(&mut me.recording, false) }
pub fn Graphics_clearRecording(mut me: GraphicsScreen) { me.record = vec![] }
pub fn Graphics_markGroup(me: GraphicsScreen) { graba(me, MARK_GROUP, &[]); }
pub fn Graphics_undoGroup(mut me: GraphicsScreen) {
    let (mut i, mut lastMark) = (0, None);
    while i + 1 < me.record.len() {
        if me.record[i] as i32 == MARK_GROUP { lastMark = Some(i) }
        i += 2 + me.record[i + 1] as usize;
    }
    if i != me.record.len() { Melder_flushError(&MelderError(format!("jrecord != my irecord: {i}, {}", me.record.len())), "") }
    if let Some(m) = lastMark { me.record.truncate(m) }
}
/// Repite en `thee` lo grabado en `me`, que puede ser el mismo.
pub fn Graphics_play(mut me: GraphicsScreen, thee: GraphicsScreen) {
    if me.record.is_empty() { return; }
    let wasRecording = std::mem::replace(&mut me.recording, false); // temporarily, in case me == thee
    let record = me.record.clone(); // si `thee` repinta mientras tanto, la lista no puede moverse
    let mut i = 0;
    while i + 1 < record.len() {
        let (opcode, n) = (record[i] as i32, record[i + 1] as usize);
        let Some(v) = record.get(i + 2..i + 2 + n) else { break };
        i += 2 + n;
        if !ejecuta(thee, opcode, v) {
            me.recording = wasRecording;
            return Melder_flushError(&MelderError(format!("Graphics_play: unknown opcode ({opcode}).\n{} {}", v.len(), v.first().copied().unwrap_or(0.0))), "");
        }
    }
    me.recording = wasRecording;
}
fn matriz(v: &[f64]) -> Option<([f64; 4], f64, f64, usize, usize, &[f64])> { Some((v.get(..4)?.try_into().ok()?, v[4], v[5], *v.get(6)? as usize, *v.get(7)? as usize, &v[8..])) }
fn ejecuta(g: GraphicsScreen, opcode: i32, v: &[f64]) -> bool {
    match (opcode, v) {
        (SET_VIEWPORT, &[a, b, c, d]) => Graphics_setViewport(g, a, b, c, d),
        (SET_INNER, _) => Graphics_setInner(g),
        (UNSET_INNER, _) => Graphics_unsetInner(g),
        (SET_WINDOW, &[a, b, c, d]) => Graphics_setWindow(g, a, b, c, d),
        (TEXT, [x, y, _, t @ ..]) => Graphics_text(g, *x, *y, &lee_texto(t)),
        (POLYLINE | POLYLINE_CLOSED | FILL_AREA, [n, xy @ ..]) if xy.len() == 2 * *n as usize => {
            let (x, y) = xy.split_at(*n as usize);
            match opcode { POLYLINE => Graphics_polyline(g, x, y), FILL_AREA => Graphics_fillArea(g, x, y), _ => Graphics_polyline_closed(g, x, y) }
        }
        (LINE, &[a, b, c, d]) => Graphics_line(g, a, b, c, d),
        (ARROW, &[a, b, c, d]) => Graphics_arrow(g, a, b, c, d),
        (FUNCTION, [_, x1, x2, y @ ..]) => Graphics_function(g, y, *x1, *x2),
        (RECTANGLE, &[a, b, c, d]) => Graphics_rectangle(g, a, b, c, d),
        (FILL_RECTANGLE, &[a, b, c, d]) => Graphics_fillRectangle(g, a, b, c, d),
        (CIRCLE, &[x, y, r]) => Graphics_circle(g, x, y, r),
        (FILL_CIRCLE, &[x, y, r]) => Graphics_fillCircle(g, x, y, r),
        (ARC, &[x, y, r, a, b]) => Graphics_arc(g, x, y, r, a, b),
        (ARC_ARROW, &[x, y, r, a, b, s, e]) => Graphics_arcArrow(g, x, y, r, a, b, s as i64 != 0, e as i64 != 0),
        (HIGHLIGHT, &[a, b, c, d]) => Graphics_highlight(g, a, b, c, d),
        (CELL_ARRAY | IMAGE | CELL_ARRAY8 | IMAGE8 | CELL_ARRAY_COLOUR | IMAGE_COLOUR, v) => match matriz(v) { Some((r, min, max, nrow, ncol, z)) => _celdas(g, opcode, z, nrow, ncol, r, min, max), None => return false },
        (SET_FONT, &[f]) => Graphics_setFont(g, f as i32),
        (SET_FONT_SIZE, &[s]) => Graphics_setFontSize(g, s),
        (SET_FONT_STYLE, &[s]) => Graphics_setFontStyle(g, s as i32),
        (SET_TEXT_ALIGNMENT, &[h, v]) => Graphics_setTextAlignment(g, h as i32, v as i32),
        (SET_TEXT_ROTATION, &[a]) => Graphics_setTextRotation(g, a),
        (SET_LINE_TYPE, &[t]) => Graphics_setLineType(g, t as i32),
        (SET_LINE_WIDTH, &[w]) => Graphics_setLineWidth(g, w),
        (SET_STANDARD_COLOUR, &[c]) => Graphics_setColour(g, *ESTANDAR.get(c as usize).filter(|_| c >= 0.0).unwrap_or(&Melder_GREY)), // only used in old Praat picture files
        (SET_GREY, &[x]) => Graphics_setGrey(g, x),
        (MARK_GROUP, _) => Graphics_markGroup(g),
        (ELLIPSE, &[a, b, c, d]) => Graphics_ellipse(g, a, b, c, d),
        (FILL_ELLIPSE, &[a, b, c, d]) => Graphics_fillEllipse(g, a, b, c, d),
        (CIRCLE_MM, &[x, y, d]) => Graphics_circle_mm(g, x, y, d),
        (FILL_CIRCLE_MM, &[x, y, d]) => Graphics_fillCircle_mm(g, x, y, d),
        (UNHIGHLIGHT | UNHIGHLIGHT2, _) => (), // obsolete since the demise of XOR mode drawing
        (XOR_ON, &[r, gr, b]) => Graphics_xorOn(g, colour(r, gr, b)),
        (XOR_OFF, _) => Graphics_xorOff(g),
        (RECTANGLE_MM, &[x, y, h, v]) => Graphics_rectangle_mm(g, x, y, h, v),
        (FILL_RECTANGLE_MM, &[x, y, h, v]) => Graphics_fillRectangle_mm(g, x, y, h, v),
        (SET_WS_WINDOW, &[a, b, c, d]) => Graphics_setWsWindow(g, a, b, c, d),
        (SET_WRAP_WIDTH, &[w]) => Graphics_setWrapWidth(g, w),
        (SET_SECOND_INDENT, &[w]) => Graphics_setSecondIndent(g, w),
        (SET_PERCENT_SIGN_IS_ITALIC, &[b]) => Graphics_setPercentSignIsItalic(g, b != 0.0),
        (SET_NUMBER_SIGN_IS_BOLD, &[b]) => Graphics_setNumberSignIsBold(g, b != 0.0),
        (SET_CIRCUMFLEX_IS_SUPERSCRIPT, &[b]) => Graphics_setCircumflexIsSuperscript(g, b != 0.0),
        (SET_UNDERSCORE_IS_SUBSCRIPT, &[b]) => Graphics_setUnderscoreIsSubscript(g, b != 0.0),
        (SET_DOLLAR_SIGN_IS_CODE, &[b]) => Graphics_setDollarSignIsCode(g, b != 0.0),
        (SET_AT_SIGN_IS_LINK, &[b]) => Graphics_setAtSignIsLink(g, b != 0.0),
        (SET_BACKQUOTE_IS_VERBATIM, &[b]) => Graphics_setBackquoteIsVerbatim(g, b != 0.0),
        (BUTTON, &[a, b, c, d]) => Graphics_button(g, a, b, c, d),
        (ROUNDED_RECTANGLE, &[a, b, c, d, r]) => Graphics_roundedRectangle(g, a, b, c, d, r),
        (FILL_ROUNDED_RECTANGLE, &[a, b, c, d, r]) => Graphics_fillRoundedRectangle(g, a, b, c, d, r),
        (FILL_ARC, &[x, y, r, a, b]) => Graphics_fillArc(g, x, y, r, a, b),
        (INNER_RECTANGLE, &[a, b, c, d]) => Graphics_innerRectangle(g, a, b, c, d),
        (HIGHLIGHT2, &[a, b, c, d, e, f, h, i]) => Graphics_highlight2(g, [a, b, c, d], [e, f, h, i]),
        (SET_ARROW_SIZE, &[s]) => Graphics_setArrowSize(g, s),
        (DOUBLE_ARROW, &[a, b, c, d]) => Graphics_doubleArrow(g, a, b, c, d),
        (SET_RGB_COLOUR, &[r, gr, b]) => Graphics_setColour(g, colour(r, gr, b)),
        (IMAGE_FROM_FILE, [a, b, c, d, _, t @ ..]) => Graphics_imageFromFile(g, &lee_texto(t), *a, *b, *c, *d),
        (SET_COLOUR_SCALE, &[c]) => Graphics_setColourScale(g, c as i32),
        (SET_SPECKLE_SIZE, &[s]) => Graphics_setSpeckleSize(g, s),
        (SPECKLE, &[x, y]) => Graphics_speckle(g, x, y),
        (CLEAR_WS, _) => Graphics_clearWs(g),
        (RECTANGLE_TEXT_WRAP_AND_TRUNCATE, [a, b, c, d, _, t @ ..]) => Graphics_rectangleText_wrapAndTruncate(g, *a, *b, *c, *d, &lee_texto(t)),
        (RECTANGLE_TEXT_MAXIMAL_FIT, [a, b, c, d, e, f, h, i, _, t @ ..]) => Graphics_rectangleText_maximalFit(g, [*a, *b, *c, *d, *e, *f, *h, *i], &lee_texto(t)),
        _ => return false,
    }
    true
}
/// Los colores 0 a 15 de los dibujos viejos (melder/melder_colour.cpp).
const ESTANDAR: [MelderColour; 16] = [
    Melder_BLACK, Melder_WHITE, Melder_RED, Melder_GREEN, Melder_BLUE, Melder_CYAN, Melder_MAGENTA, Melder_YELLOW,
    colour(0.5, 0.0, 0.0), colour(0.0, 1.0, 0.0), colour(0.0, 0.0, 0.5), colour(0.0, 0.5, 0.5), colour(0.5, 0.0, 0.5), colour(0.5, 0.5, 0.0), colour(1.0, 0.75, 0.75), Melder_SILVER,
];

/// Añade a la grabación de `me` lo grabado con praat-graficos, sin perder cifras.
pub fn anade_grabacion(mut me: GraphicsScreen, origen: &praat_graficos::Graphics) {
    use praat_graficos::{Op, Shape::*};
    let era = std::mem::replace(&mut me.recording, true);
    let n = |c: i32, v: &[f64]| { graba(me, c, v); };
    let b = |x: bool, si: i32, no: i32| if x { si } else { no };
    for op in origen.recording() {
        match op {
            Op::Pending(c, v) => n(*c, v),
            Op::ImageFromFile(r, s) => { graba_texto(me, IMAGE_FROM_FILE, r, s); }
            Op::Style(s) => n(SET_FONT_STYLE, &[*s as f64]),
            Op::ArrowSize(s) => n(SET_ARROW_SIZE, &[*s]),
            Op::Rotation(a) => n(SET_TEXT_ROTATION, &[*a]),
            Op::Ws(r) => n(SET_WS_WINDOW, r),
            Op::Viewport(r) => n(SET_VIEWPORT, r),
            Op::Window(r) => n(SET_WINDOW, r),
            Op::Inner => n(SET_INNER, &[]),
            Op::Outer => n(UNSET_INNER, &[]),
            Op::Mark => n(MARK_GROUP, &[]),
            Op::Size(s) => n(SET_FONT_SIZE, &[*s]),
            Op::Font(f) => n(SET_FONT, &[*f as i32 as f64]),
            Op::Grey(g) => n(SET_GREY, &[*g]),
            Op::Colour(c) => n(SET_RGB_COLOUR, c),
            Op::Width(w) => n(SET_LINE_WIDTH, &[*w]),
            Op::LineType(t) => n(SET_LINE_TYPE, &[*t as f64]),
            Op::Speckle(s) => n(SET_SPECKLE_SIZE, &[*s]),
            Op::Align(h, v) => n(SET_TEXT_ALIGNMENT, &[*h as i32 as f64, *v as i32 as f64]),
            Op::Draw(s) => match s {
                Wrap(r, s) => { graba_texto(me, RECTANGLE_TEXT_WRAP_AND_TRUNCATE, r, s); }
                Fit(r, s) => { graba_texto(me, RECTANGLE_TEXT_MAXIMAL_FIT, r, s); }
                Text(p, s) => { graba_texto(me, TEXT, p, s); }
                Arc(a, relleno, None) => n(b(*relleno, FILL_ARC, ARC), a),
                Arc(a, _, Some([s, e])) => n(ARC_ARROW, &[a.as_slice(), &[*s as f64, *e as f64]].concat()),
                Rounded(r, d, relleno) => n(b(*relleno, FILL_ROUNDED_RECTANGLE, ROUNDED_RECTANGLE), &[r.as_slice(), &[*d]].concat()),
                BoxMM(r, relleno) => n(b(*relleno, FILL_RECTANGLE_MM, RECTANGLE_MM), r),
                Arrow(r, doble) => n(b(*doble, DOUBLE_ARROW, ARROW), r),
                Line(r) => n(LINE, r),
                Function(y, x1, x2) => n(FUNCTION, &[&[y.len() as f64, *x1, *x2], y.as_slice()].concat()),
                Path(p, cerrado, relleno) => {
                    let v: Vec<f64> = std::iter::once(p.len() as f64).chain(p.iter().map(|q| q[0])).chain(p.iter().map(|q| q[1])).collect();
                    n(if *relleno { FILL_AREA } else { b(*cerrado, POLYLINE_CLOSED, POLYLINE) }, &v)
                }
                Box(r, relleno, dentro) => n(if *dentro { INNER_RECTANGLE } else { b(*relleno, FILL_RECTANGLE, RECTANGLE) }, r),
                Oval(r, relleno) => n(b(*relleno, FILL_ELLIPSE, ELLIPSE), r),
                Circle([x, y], r, mm, relleno) => n(b(*mm, CIRCLE_MM, CIRCLE) + *relleno as i32, &[*x, *y, *r]),
                Dot(p) => n(SPECKLE, p),
                // Los campos de Grid no son públicos: se leen de su Debug, que escribe todas las cifras.
                Grid(g) => { let v = numeros_de(&format!("{g:?}")); n(v[0] as i32, &[&v[1..7], &[v[8], v[7]], &v[9..]].concat()) }
            },
        }
    }
    me.recording = era;
}
/// Todos los números de un texto de Debug, en orden: código, x1, x2, y1, y2, mínimo, máximo, columnas, filas y celdas.
fn numeros_de(s: &str) -> Vec<f64> { s.split(|c: char| ",[]{}: ".contains(c)).filter_map(|t| t.parse().ok()).collect() }
