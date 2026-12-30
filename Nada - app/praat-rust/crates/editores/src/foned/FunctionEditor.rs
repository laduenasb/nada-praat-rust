// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/FunctionEditor.h y foned/FunctionEditor.cpp: la ventana de un objeto que depende del tiempo o de la frecuencia.
//! Copyright (C) 1992-2023,2025,2026 Paul Boersma (FunctionEditor.h), 1992-2026 Paul Boersma (FunctionEditor.cpp).
use crate::*;
use praat_objetos::clases::Function;
use std::cell::UnsafeCell;

pub const FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS: i64 = 5;
pub const FunctionEditor_UPDATE_NEEDED: bool = true;
pub const FunctionEditor_NO_UPDATE_NEEDED: bool = false;
#[derive(Clone, Copy, Default)]
pub struct Rect { pub left: f64, pub right: f64, pub bottom: f64, pub top: f64 }
editor! { structFunctionEditor as FunctionEditor : structEditor => structEditor, structDataGui ; {
    functionAreas: [FunctionArea; 6] = Default::default(), tmin: f64 = 0.0, tmax: f64 = 0.0, startWindow: f64 = 0.0, endWindow: f64 = 0.0, startSelection: f64 = 0.0, endSelection: f64 = 0.0, graphics: GraphicsScreen = nulo(),
    /// Tamaño de la zona de dibujo en «pixelettes», algo menores que un píxel.
    width_pxlt: f64 = 0.0, height_pxlt: f64 = 0.0, _functionViewerLeft: f64 = 0.0, _functionViewerRight: f64 = 0.0, _selectionViewerLeft: f64 = 0.0, _selectionViewerRight: f64 = 0.0,
    textArea: GuiText = nulo(), clickWasModifiedByShiftKey: bool = false, clickWasModifiedByOptionKey: bool = false, clickWasModifiedByCommandKey: bool = false, duringPlay: bool = false, backgroundIsUpToDate: bool = false,
    anchorIsInSelectionViewer: bool = false, anchorIsInWideDataView: bool = false, drawingArea: GuiDrawingArea = nulo(), scrollBar: GuiScrollBar = nulo(), groupButton: GuiCheckButton = nulo(), group: bool = false, enableUpdates: bool = false,
    rect: [Rect; 8] = Default::default(), marker: [f64; 4] = [0.0; 4], playCursor: f64 = 0.0, startZoomHistory: f64 = 0.0, endZoomHistory: f64 = 0.0, numberOfMarkers: i32 = 0,
    anchorTime: f64 = undefined, hasBeenDraggedBeyondVicinityRadiusAtLeastOnce: bool = false,
} }
const space: f64 = 30.0;
const MARGIN: f64 = 107.0;
const BOTTOM_MARGIN: f64 = 2.0;
const TOP_MARGIN: f64 = 3.0;
const SELECTION_VIEWER_MARGIN: f64 = 0.0;
impl structFunctionEditor {
    pub fn function(&self) -> &Function { praat_ordenes::comun::funcion(unsafe { &*(&*self.data() as *const dyn Data) }) }
    pub fn isInSelectionViewer(&self, x_pxlt: f64) -> bool { x_pxlt > self._selectionViewerLeft }
    pub fn viewAllAsPixelettes(&self) { Graphics_setViewport(self.graphics, 0.0, self.width_pxlt, 0.0, self.height_pxlt); Graphics_setWindow(self.graphics, 0.0, self.width_pxlt, 0.0, self.height_pxlt) }
    pub fn viewFunctionViewerAsPixelettes(&self) {
        Graphics_setViewport(self.graphics, self._functionViewerLeft, self._functionViewerRight, 0.0, self.height_pxlt);
        Graphics_setWindow(self.graphics, self._functionViewerLeft, self._functionViewerRight, 0.0, self.height_pxlt)
    }
    pub fn viewSelectionViewerAsPixelettes(&self) {
        Graphics_setViewport(self.graphics, self._selectionViewerLeft, self._selectionViewerRight, 0.0, self.height_pxlt);
        Graphics_setWindow(self.graphics, self._selectionViewerLeft, self._selectionViewerRight, 0.0, self.height_pxlt)
    }
    pub fn dataLeft_pxlt(&self) -> f64 { self._functionViewerLeft + MARGIN }
    pub fn dataRight_pxlt(&self) -> f64 { self._functionViewerRight - MARGIN }
    pub fn dataBottom_pxlt(&self) -> f64 { BOTTOM_MARGIN + space * 3.0 }
    pub fn dataTop_pxlt(&self) -> f64 { self.height_pxlt - (TOP_MARGIN + space) }
    pub fn viewDataAsWorldByFraction(&self) {
        Graphics_setViewport(self.graphics, self.dataLeft_pxlt(), self.dataRight_pxlt(), self.dataBottom_pxlt(), self.dataTop_pxlt());
        Graphics_setWindow(self.graphics, self.startWindow, self.endWindow, 0.0, 1.0)
    }
    pub fn viewTallDataAsWorldByPixelettes(&self) {
        Graphics_setViewport(self.graphics, self.dataLeft_pxlt(), self.dataRight_pxlt(), 0.0, self.height_pxlt);
        Graphics_setWindow(self.graphics, self.startWindow, self.endWindow, 0.0, self.height_pxlt)
    }
    pub fn viewInnerSelectionViewerAsFractionByFraction(&self) {
        let m = SELECTION_VIEWER_MARGIN;
        Graphics_setViewport(self.graphics, self._selectionViewerLeft + MARGIN, self._selectionViewerRight - MARGIN, BOTTOM_MARGIN + space * 3.0, self.height_pxlt - (TOP_MARGIN + space));
        Graphics_setViewport(self.graphics, self._selectionViewerLeft + m, self._selectionViewerRight - m, m, self.height_pxlt - space - m);
        Graphics_setWindow(self.graphics, 0.0, 1.0, 0.0, 1.0)
    }
    pub fn functionViewerLeft_WC(&self) -> f64 { self.startWindow - MARGIN * (self.endWindow - self.startWindow) / (self.dataRight_pxlt() - self.dataLeft_pxlt()) }
    pub fn functionViewerRight_WC(&self) -> f64 { self.endWindow + MARGIN * (self.endWindow - self.startWindow) / (self.dataRight_pxlt() - self.dataLeft_pxlt()) }
}
impl FunctionEditor {
    pub fn updateGeometry(mut self, width_pixels: i32, height_pixels: i32) {
        Graphics_setWsViewport(self.graphics, 0, width_pixels as i64, 0, height_pixels as i64);
        self.width_pxlt = (width_pixels + 21) as f64;   // the horizontal margin becomes a tiny bit larger when the window grows
        self.height_pxlt = (height_pixels + 111) as f64;   // the vertical margins become a bit larger when the window grows
        Graphics_setWsWindow(self.graphics, 0.0, self.width_pxlt, 0.0, self.height_pxlt);
        // Put the function viewer at the left and the selection viewer at the right.
        self._functionViewerLeft = 0.0;
        self._functionViewerRight = if self.iB("showSelectionViewer") { self.width_pxlt * (2.0 / 3.0) } else { self.width_pxlt };
        self._selectionViewerLeft = self._functionViewerRight;
        self._selectionViewerRight = self.width_pxlt;
    }
    fn marca(mut self, x: f64) { self.numberOfMarkers += 1; let i = self.numberOfMarkers as usize; self.marker[i] = x }
}

const maximumScrollBarValue: f64 = 2_000_000_000.0;
const RELATIVE_PAGE_INCREMENT: f64 = 0.8;
const SCROLL_INCREMENT_FRACTION: f64 = 20.0;
const TEXT_HEIGHT: i32 = 50;
const BUTTON_X: i32 = 3;
const BUTTON_WIDTH: i32 = 40;
const BUTTON_SPACING: i32 = 8;
pub const THE_MAXIMUM_GROUP_SIZE: i64 = 100;
/// Las variables globales del grupo. Las ventanas son de un solo hilo.
struct Grupo(UnsafeCell<(i64, [FunctionEditor; 101])>);
unsafe impl Sync for Grupo {}
static GRUPO: Grupo = Grupo(UnsafeCell::new((0, [Yo::NULO; 101])));
fn theGroupSize() -> &'static mut i64 { unsafe { &mut (*GRUPO.0.get()).0 } }
pub fn theGroupMembers() -> &'static mut [FunctionEditor; 101] { unsafe { &mut (*GRUPO.0.get()).1 } }
/// snprintf con uno de los v_format_…: solo llevan %f y %.3f.
fn formato(format: &str, value: f64, inverseValue: f64) -> String {
    let (mut s, mut valores) = (format.to_string(), [value, inverseValue].into_iter());
    while let Some(i) = s.find('%') {
        let (cifras, largo) = if s[i..].starts_with("%f") { (6, 2) } else { let f = s[i..].find('f').expect("%.nf"); (s[i + 2..i + f].parse().expect("%.nf"), f + 1) };
        let x = valores.next().unwrap_or(0.0);
        s.replace_range(i..i + largo, &if x.is_infinite() { if x > 0.0 { "inf".into() } else { "-inf".into() } } else { format!("{x:.cifras$}") });
    }
    s
}

fn group_equalDomain(mut tmin: f64, mut tmax: f64) -> bool {
    if *theGroupSize() == 0 { return true; }
    for i in 1..=THE_MAXIMUM_GROUP_SIZE {
        if theGroupMembers()[i as usize].si() {
            return (tmin == theGroupMembers()[i as usize].tmin && tmax == theGroupMembers()[i as usize].tmax);
        }
    }
    false
}
fn updateScrollBar(mut me: FunctionEditor) {
    if me.endWindow - me.startWindow > me.tmax - me.tmin {
        panic!("{}", &cat!("updateScrollBar: the window runs from ", me.startWindow, " to ", me.endWindow, " ", me.v_format_units_long(), ", but the whole domain runs only from ", me.tmin, " to ", me.tmax, " ", me.v_format_units_long(), "."));
    }
    let slider_size: f64 = Melder_clippedLeft(1.0, (me.endWindow - me.startWindow) / (me.tmax - me.tmin) * maximumScrollBarValue - 1.0);
    Melder_assert(maximumScrollBarValue - slider_size >= 1.0);
    let value: f64 = Melder_clipped(1.0, (me.startWindow - me.tmin) / (me.tmax - me.tmin) * maximumScrollBarValue + 1.0, maximumScrollBarValue - slider_size);
    let increment: f64 = slider_size / SCROLL_INCREMENT_FRACTION + 1.0;
    let page_increment: f64 = RELATIVE_PAGE_INCREMENT * slider_size + 1.0;
    GuiScrollBar_set(me.scrollBar, undefined, maximumScrollBarValue, value, slider_size, increment, page_increment);
}
fn updateGroup(mut me: FunctionEditor, mut windowMarkersChanged: bool, mut selectionMarkersChanged: bool) {
    if !me.group { return; }
    for i in 1..=THE_MAXIMUM_GROUP_SIZE {
        if theGroupMembers()[i as usize].si() && theGroupMembers()[i as usize] != me {
            let mut thee = theGroupMembers()[i as usize];
            if me.cB("synchronizedZoomAndScroll") && windowMarkersChanged {
                thee.startWindow = me.startWindow;
                thee.endWindow = me.endWindow;
                thee.v_windowChanged();
            }
            if selectionMarkersChanged {
                thee.startSelection = me.startSelection;
                thee.endSelection = me.endSelection;
            }
            Melder_assert(isdefined(thee.startSelection));
            FunctionEditor_updateText(thee);
            updateScrollBar(thee);
            FunctionEditor_redraw(thee);
        }
    }
}
fn drawBackgroundAndData(mut me: FunctionEditor) {
    let leftFromWindow: bool = (me.startWindow > me.tmin);
    let rightFromWindow: bool = (me.endWindow < me.tmax);
    let cursorIsVisible: bool = (me.startSelection == me.endSelection && me.startSelection >= me.startWindow && me.startSelection <= me.endWindow);
    let selectionIsNonempty: bool = (me.endSelection > me.startSelection);
    let startIsVisible: bool = (me.startSelection > me.startWindow && me.startSelection < me.endWindow);
    let endIsVisible: bool = (me.endSelection > me.startWindow && me.endSelection < me.endWindow);
    me.numberOfMarkers = 0;
    if startIsVisible { me.marca(me.startSelection) }
    if endIsVisible && me.endSelection != me.startSelection { me.marca(me.endSelection) }
    me.marca(me.endWindow);
    let n = me.numberOfMarkers as usize;
    me.marker[1..=n].sort_by(f64::total_cmp);
    for i in 0..8 {
        me.rect[i as usize].right = 0.0;
        me.rect[i as usize].left = me.rect[i as usize].right;
    }
    me.rect[0].left = me._functionViewerLeft + (if leftFromWindow { 0.0 } else { MARGIN });
    me.rect[0].right = me._functionViewerRight - (if rightFromWindow { 0.0 } else { MARGIN });
    me.rect[0].bottom = BOTTOM_MARGIN;
    me.rect[0].top = BOTTOM_MARGIN + space;
    me.rect[1].left = me._functionViewerLeft + MARGIN;
    me.rect[1].right = me._functionViewerRight - MARGIN;
    me.rect[1].bottom = BOTTOM_MARGIN + space;
    me.rect[1].top = BOTTOM_MARGIN + space * (if me.numberOfMarkers > 1 { 2.0 } else { 3.0 });
    if leftFromWindow {
        me.rect[2].left = me._functionViewerLeft;
        me.rect[2].right = me._functionViewerLeft + MARGIN;
        me.rect[2].bottom = BOTTOM_MARGIN + space;
        me.rect[2].top = BOTTOM_MARGIN + space * 2.0;
    }
    if rightFromWindow {
        me.rect[3].left = me._functionViewerRight - MARGIN;
        me.rect[3].right = me._functionViewerRight;
        me.rect[3].bottom = BOTTOM_MARGIN + space;
        me.rect[3].top = BOTTOM_MARGIN + space * 2.0;
    }
    if me.numberOfMarkers > 1 {
        let window: f64 = me.endWindow - me.startWindow;
        for i in 1..=me.numberOfMarkers as i64 {
            me.rect[(3 + i) as usize].left = if i == 1 { me._functionViewerLeft + MARGIN } else { me._functionViewerLeft + MARGIN + (me._functionViewerRight - me._functionViewerLeft - MARGIN * 2.0) * (me.marker[(i - 1) as usize] - me.startWindow) / window };
            me.rect[(3 + i) as usize].right = me._functionViewerLeft + MARGIN + (me._functionViewerRight - me._functionViewerLeft - MARGIN * 2.0) * (me.marker[i as usize] - me.startWindow) / window;
            me.rect[(3 + i) as usize].bottom = BOTTOM_MARGIN + space * 2.0;
            me.rect[(3 + i) as usize].top = BOTTOM_MARGIN + space * 3.0;
        }
    }
    if selectionIsNonempty {
        let window: f64 = me.endWindow - me.startWindow;
        let left: f64 = if me.startSelection == me.startWindow { me._functionViewerLeft + MARGIN } else if me.startSelection == me.tmin { me._functionViewerLeft } else if me.startSelection < me.startWindow { me._functionViewerLeft + MARGIN * 0.3 } else if me.startSelection < me.endWindow { me._functionViewerLeft + MARGIN + (me._functionViewerRight - me._functionViewerLeft - MARGIN * 2.0) * (me.startSelection - me.startWindow) / window } else if me.startSelection == me.endWindow { me._functionViewerRight - MARGIN } else { me._functionViewerRight - MARGIN * 0.7 };
        let right: f64 = if me.endSelection < me.startWindow { me._functionViewerLeft + MARGIN * 0.7 } else if me.endSelection == me.startWindow { me._functionViewerLeft + MARGIN } else if me.endSelection < me.endWindow { me._functionViewerLeft + MARGIN + (me._functionViewerRight - me._functionViewerLeft - MARGIN * 2.0) * (me.endSelection - me.startWindow) / window } else if me.endSelection == me.endWindow { me._functionViewerRight - MARGIN } else if me.endSelection < me.tmax { me._functionViewerRight - MARGIN * 0.3 } else { me._functionViewerRight };
        me.rect[7].left = left;
        me.rect[7].right = right;
        me.rect[7].bottom = me.height_pxlt - space - TOP_MARGIN;
        me.rect[7].top = me.height_pxlt - TOP_MARGIN;
    }
    me.viewAllAsPixelettes();
    Graphics_setColour(me.graphics, DataGuiColour_WINDOW_BACKGROUND);
    Graphics_fillRectangle(me.graphics, me._functionViewerLeft, me._selectionViewerRight, BOTTOM_MARGIN, me.height_pxlt);
    Graphics_setColour(me.graphics, Melder_BLACK);
    me.viewFunctionViewerAsPixelettes();
    Graphics_setFont(me.graphics, kGraphics_font_HELVETICA);
    Graphics_setFontSize(me.graphics, 12.0);
    Graphics_setTextAlignment(me.graphics, Graphics_CENTRE, Graphics_HALF);
    for i in 0..8 {
        let left: f64 = me.rect[i as usize].left;
        let right: f64 = me.rect[i as usize].right;
        if left < right {
            Graphics_button(me.graphics, left, right, me.rect[i as usize].bottom, me.rect[i as usize].top);
        }
    }
    if me.v_hasSelectionViewer() && !me.iB("showSelectionViewer") {
        let weHaveToDrawOverSelectionRectangleWithText: bool = (selectionIsNonempty && me.endSelection == me.tmax && me.endWindow != me.tmax);
        Graphics_setLineWidth(me.graphics, 1.0);
        let left: f64 = me._functionViewerRight - space + 9.0;
        let right: f64 = me._functionViewerRight - 3.0;
        let bottom: f64 = me.height_pxlt - space - TOP_MARGIN + 3.0;
        let top: f64 = me.height_pxlt - TOP_MARGIN - 3.0;
        Graphics_setColour(me.graphics, Melder_PINK);
        let x = [left, right, left];
        let y = [bottom, 0.5 * (bottom + top), top];
        Graphics_fillArea(me.graphics, &x, &y);
        if !weHaveToDrawOverSelectionRectangleWithText {
            Graphics_setColour(me.graphics, Melder_GREY);
            Graphics_polyline_closed(me.graphics, &x, &y);
        }
        Graphics_setColour(me.graphics, Melder_BLACK);
    }
    let verticalCorrection: f64 = me.height_pxlt / (me.height_pxlt - 111.0 + 11.0) * 1.5;
    for i in 0..8 {
        let left: f64 = me.rect[i as usize].left;
        let right: f64 = me.rect[i as usize].right;
        let bottom: f64 = me.rect[i as usize].bottom;
        let top: f64 = me.rect[i as usize].top;
        if left < right {
            let mut format = me.v_format_long();
            let mut value: f64 = undefined;
            let mut inverseValue: f64 = 0.0;
            match i {
                0 => {
                    format = me.v_format_totalDuration();
                    value = me.tmax - me.tmin;
                }
                1 => {
                    format = me.v_format_window();
                    value = me.endWindow - me.startWindow;
                    Graphics_setColour(me.graphics, Melder_BLUE);
                    Graphics_setTextAlignment(me.graphics, Graphics_LEFT, Graphics_HALF);
                    Graphics_text(me.graphics, left, 0.5 * (bottom + top) - verticalCorrection, &cat!(Melder_fixed(me.startWindow, me.v_fixedPrecision_long())));
                    Graphics_setTextAlignment(me.graphics, Graphics_RIGHT, Graphics_HALF);
                    Graphics_text(me.graphics, right, 0.5 * (bottom + top) - verticalCorrection, &cat!(Melder_fixed(me.endWindow, me.v_fixedPrecision_long())));
                    Graphics_setColour(me.graphics, Melder_BLACK);
                    Graphics_setTextAlignment(me.graphics, Graphics_CENTRE, Graphics_HALF);
                }
                2 => {
                    value = me.startWindow - me.tmin;
                }
                3 => {
                    value = me.tmax - me.endWindow;
                }
                4 => {
                    value = me.marker[1] - me.startWindow;
                }
                5 => {
                    value = me.marker[2] - me.marker[1];
                }
                6 => {
                    value = me.marker[3] - me.marker[2];
                }
                7 => {
                    format = me.v_format_selection();
                    value = me.endSelection - me.startSelection;
                    inverseValue = 1.0 / value;
                }
                _ => {}
            }
            let mut text8;
            text8 = formato(format, value, inverseValue);
            let mut text = text8;
            if Graphics_textWidth(me.graphics, &text) < right - left {
                Graphics_text(me.graphics, 0.5 * (left + right), 0.5 * (bottom + top) - verticalCorrection, &cat!(text));
            } else if format == me.v_format_long() {
                text8 = formato(me.v_format_short(), value, 0.0);
                text = text8;
                if Graphics_textWidth(me.graphics, &text) < right - left {
                    Graphics_text(me.graphics, 0.5 * (left + right), 0.5 * (bottom + top) - verticalCorrection, &cat!(text));
                }
            } else {
                text8 = formato(me.v_format_long(), value, 0.0);
                text = text8;
                if Graphics_textWidth(me.graphics, &text) < right - left {
                    Graphics_text(me.graphics, 0.5 * (left + right), 0.5 * (bottom + top) - verticalCorrection, &cat!(text));
                } else {
                    text8 = formato(me.v_format_short(), me.endSelection - me.startSelection, 0.0);
                    text = text8;
                    if Graphics_textWidth(me.graphics, &text) < right - left {
                        Graphics_text(me.graphics, 0.5 * (left + right), 0.5 * (bottom + top) - verticalCorrection, &cat!(text));
                    }
                }
            }
        }
    }
    me.viewTallDataAsWorldByPixelettes();
    Graphics_setColour(me.graphics, Melder_RED);
    if cursorIsVisible {
        Graphics_setTextAlignment(me.graphics, Graphics_CENTRE, Graphics_BOTTOM);
        Graphics_text(me.graphics, me.startSelection, me.height_pxlt - (TOP_MARGIN + space * 0.9) - verticalCorrection * 7.0, &cat!(Melder_fixed(me.startSelection, me.v_fixedPrecision_long())));
    }
    if startIsVisible && selectionIsNonempty {
        Graphics_setTextAlignment(me.graphics, Graphics_RIGHT, Graphics_HALF);
        Graphics_text(me.graphics, me.startSelection, me.height_pxlt - (TOP_MARGIN + space / 2.0) - verticalCorrection, &cat!(Melder_fixed(me.startSelection, me.v_fixedPrecision_long())));
    }
    if endIsVisible && selectionIsNonempty {
        Graphics_setTextAlignment(me.graphics, Graphics_LEFT, Graphics_HALF);
        Graphics_text(me.graphics, me.endSelection, me.height_pxlt - (TOP_MARGIN + space / 2.0) - verticalCorrection, &cat!(Melder_fixed(me.endSelection, me.v_fixedPrecision_long())));
    }
    Graphics_setColour(me.graphics, Melder_BLACK);
    me.v_distributeAreas();
    me.v_draw();
    me.v_drawLegends();
    me.viewDataAsWorldByFraction();
    Graphics_setColour(me.graphics, Melder_RED);
    Graphics_setLineType(me.graphics, Graphics_DOTTED);
    if cursorIsVisible { Graphics_line(me.graphics, me.startSelection, 0.0, me.startSelection, 1.0); }
    if startIsVisible { Graphics_line(me.graphics, me.startSelection, 0.0, me.startSelection, 1.0); }
    if endIsVisible { Graphics_line(me.graphics, me.endSelection, 0.0, me.endSelection, 1.0); }
    Graphics_setColour(me.graphics, Melder_BLACK);
    Graphics_setLineType(me.graphics, Graphics_DRAWN);
}
fn gui_drawingarea_cb_resize(mut me: FunctionEditor, mut event: GuiDrawingArea_ResizeEvent) {
    if me.graphics.nulo() { return; }
    me.updateGeometry(event.width, event.height);
    FunctionEditor_redraw(me);
    me.setClassPref("shellWidth", GuiShell_getShellWidth(me.windowForm) as i64);
    me.setClassPref("shellHeight", GuiShell_getShellHeight(me.windowForm) as i64);
}
fn zoom_fromTo(mut me: FunctionEditor, mut from: f64, mut to: f64) -> R<()> {
    if from < me.tmin + 1e-12 { from = me.tmin; }
    if to > me.tmax - 1e-12 { to = me.tmax; }
    if !(to > from) { return throw("“to” should be greater than “from”.") }
    me.startWindow = from;
    me.endWindow = to;
    if me.endWindow <= me.startWindow {
        me.startWindow = me.tmin;
        me.endWindow = me.tmax;
    }
    me.v_windowChanged();
    FunctionEditor_windowMarksChanged(me, false);
    Ok(())
}
fn shift_by(mut me: FunctionEditor, mut shift: f64, mut selectionChanged: bool) {
    let windowLength: f64 = me.endWindow - me.startWindow;
    MelderAudio_stopPlaying(MelderAudio_IMPLICIT);
    if shift < 0.0 {
        me.startWindow += shift;
        if me.startWindow < me.tmin + 1e-12 { me.startWindow = me.tmin; }
        me.endWindow = me.startWindow + windowLength;
        if me.endWindow > me.tmax - 1e-12 { me.endWindow = me.tmax; }
    } else {
        me.endWindow += shift;
        if me.endWindow > me.tmax - 1e-12 { me.endWindow = me.tmax; }
        me.startWindow = me.endWindow - windowLength;
        if me.startWindow < me.tmin + 1e-12 { me.startWindow = me.tmin; }
    }
    me.v_windowChanged();
    FunctionEditor_windowMarksChanged(me, selectionChanged);
}
fn zoom_by(mut me: FunctionEditor, mut factor: f64) -> R<()> {
    let currentSize: f64 = me.endWindow - me.startWindow;
    let newSize: f64 = currentSize * factor;
    let increase: f64 = newSize - currentSize;
    let shift: f64 = 0.5 * increase;
    zoom_fromTo(me, me.startWindow - shift, me.endWindow + shift)?;
    Ok(())
}
fn gui_drawingarea_cb_zoom(mut me: FunctionEditor, mut event: GuiDrawingArea_ZoomEvent) -> R<()> {
    if me.graphics.nulo() { return Ok(()); }
    let enlargement: f64 = exp(-0.02 * (if event.delta > 0.0 { 1.0 } else { -1.0 }) * sqrt(fabs(event.delta)));
    zoom_by(me, enlargement)?;
    Ok(())
}
fn menu_cb_editorSettings(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Editor settings", None)? {
        cmd.BOOLEAN("showSelectionViewer", &cat!("Show ", me.v_selectionViewerName()), me.dB("showSelectionViewer"))?;
    me.v_prefs_addFields(cmd)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_BOOLEAN("showSelectionViewer", me.iB("showSelectionViewer"));
    me.v_prefs_setValues(cmd);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut showSelectionViewer = v.logico("showSelectionViewer");
    let oldShowSelectionViewer: bool = me.iB("showSelectionViewer");
    me.setInstancePref("showSelectionViewer", showSelectionViewer);
    if me.iB("showSelectionViewer") != oldShowSelectionViewer {
        me.updateGeometry(GuiControl_getWidth(me.drawingArea), GuiControl_getHeight(me.drawingArea));
    }
    me.v_prefs_getValues(cmd, &v)?;
    FunctionEditor_redraw(me);
    Ok(())
}
fn QUERY_EDITOR_FOR_REAL__getStartOfSelection(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result: f64 = me.startSelection;
    cmd.FOR_REAL(result, &cat!(" ", me.v_format_units_long()));
    Ok(())
}
fn QUERY_EDITOR_FOR_REAL__getCursor(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result: f64 = 0.5 * (me.startSelection + me.endSelection);
    cmd.FOR_REAL(result, &cat!(" ", me.v_format_units_long()));
    Ok(())
}
fn QUERY_EDITOR_FOR_REAL__getEndOfSelection(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result: f64 = me.endSelection;
    cmd.FOR_REAL(result, &cat!(" ", me.v_format_units_long()));
    Ok(())
}
fn QUERY_EDITOR_FOR_REAL__getLengthOfSelection(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result: f64 = me.endSelection - me.startSelection;
    cmd.FOR_REAL(result, &cat!(" ", me.v_format_units_long()));
    Ok(())
}
fn menu_cb_select(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Select", None)? {
        cmd.REAL("startOfSelection", &cat!("Start of selection (", me.v_format_units_short(), ")"), "0.0")?;
        cmd.REAL("endOfSelection", &cat!("End of selection (", me.v_format_units_short(), ")"), "1.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("startOfSelection", me.startSelection);
        cmd.SET_REAL("endOfSelection", me.endSelection);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut startOfSelection = v.real("startOfSelection");
    let mut endOfSelection = v.real("endOfSelection");
    me.startSelection = startOfSelection;
    if me.startSelection < me.tmin + 1e-12 { me.startSelection = me.tmin; }
    me.endSelection = endOfSelection;
    if me.endSelection > me.tmax - 1e-12 { me.endSelection = me.tmax; }
    if me.startSelection > me.endSelection { swap!(me.startSelection, me.endSelection); }
    Melder_clip!(me.tmin, me.startSelection, me.tmax);
    Melder_clip!(me.tmin, me.endSelection, me.tmax);
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_selectionMarksChanged(me);
    Ok(())
}
fn menu_cb_widenOrShrinkSelection(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Widen or shrink selection", None)? {
        cmd.POSITIVE("newWidthOfSelection", &cat!("New width of selection (", me.v_format_units_short(), ")"), "0.3")?;
        cmd.CHOICE_ENUM(&kGraphics_horizontalAlignment::E, "alignmentWithCurrentSelection", "Alignment with current selection", kGraphics_horizontalAlignment::CENTRE)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut newWidthOfSelection = v.real("newWidthOfSelection");
    let mut alignmentWithCurrentSelection = v.opcion("alignmentWithCurrentSelection");
    let currentWidthOfSelection: f64 = me.endSelection - me.startSelection;
    let degreeOfWidening: f64 = newWidthOfSelection - currentWidthOfSelection;
    let mut newStartOfSelection: f64 = 0.0;
    match alignmentWithCurrentSelection {
        kGraphics_horizontalAlignment::LEFT => {
            newStartOfSelection = me.startSelection;
        }
        kGraphics_horizontalAlignment::CENTRE => {
            newStartOfSelection = me.startSelection - 0.5 * degreeOfWidening;
        }
        kGraphics_horizontalAlignment::RIGHT => {
            newStartOfSelection = me.startSelection - degreeOfWidening;
        }
        _ => {
            return throw("Undefined alignment.");
        }
    }
    let newEndOfSelection: f64 = newStartOfSelection + newWidthOfSelection;
    if !(newStartOfSelection >= me.tmin) { return throw(cat!("Widening the selection to ", newWidthOfSelection, " ", me.v_format_units_long(), " would move the start of the selection to ", newStartOfSelection, " ", me.v_format_units_long(), ", which lies before the start of the editor’s ", me.v_domainName(), " domain, which is at ", me.tmin, " ", me.v_format_units_long(), ".")) }
    if !(newEndOfSelection <= me.tmax) { return throw(cat!("Widening the selection to ", newWidthOfSelection, " ", me.v_format_units_long(), " would move the end of the selection to ", newEndOfSelection, " ", me.v_format_units_long(), ", which lies past the end of the editor’s ", me.v_domainName(), " domain, which is at ", me.tmax, " ", me.v_format_units_long(), ".")) }
    me.startSelection = newStartOfSelection;
    me.endSelection = newEndOfSelection;
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_selectionMarksChanged(me);
    Ok(())
}
fn menu_cb_moveCursorToStartOfSelection(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    me.endSelection = me.startSelection;
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_selectionMarksChanged(me);
    Ok(())
}
fn menu_cb_moveCursorToEndOfSelection(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    me.startSelection = me.endSelection;
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_selectionMarksChanged(me);
    Ok(())
}
fn menu_cb_moveCursorTo(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Move cursor to", None)? {
        cmd.REAL("position", &cat!("Position (", me.v_format_units_short(), ")"), "0.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("position", 0.5 * (me.startSelection + me.endSelection));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut position = v.real("position");
    if position < me.tmin + 1e-12 { position = me.tmin; }
    if position > me.tmax - 1e-12 { position = me.tmax; }
    me.endSelection = position;
    me.startSelection = me.endSelection;
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_selectionMarksChanged(me);
    Ok(())
}
fn menu_cb_moveCursorBy(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Move cursor by", None)? {
        cmd.REAL("distance", &cat!("Distance (", me.v_format_units_short(), ")"), "0.05")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut distance = v.real("distance");
    Melder_assert(me.tmax >= me.tmin);
    let position: f64 = Melder_clipped(me.tmin, 0.5 * (me.startSelection + me.endSelection) + distance, me.tmax);
    me.endSelection = position;
    me.startSelection = me.endSelection;
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_selectionMarksChanged(me);
    Ok(())
}
fn menu_cb_moveStartOfSelectionBy(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Move start of selection by", None)? {
        cmd.REAL("distance", &cat!("Distance (", me.v_format_units_short(), ")"), "0.05")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut distance = v.real("distance");
    Melder_assert(me.tmax >= me.tmin);
    me.startSelection = Melder_clipped(me.tmin, me.startSelection + distance, me.tmax);
    Melder_sort!(me.startSelection, me.endSelection);
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_selectionMarksChanged(me);
    Ok(())
}
fn menu_cb_moveEndOfSelectionBy(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Move end of selection by", None)? {
        cmd.REAL("distance", &cat!("Distance (", me.v_format_units_short(), ")"), "0.05")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut distance = v.real("distance");
    Melder_assert(me.tmax >= me.tmin);
    me.endSelection = Melder_clipped(me.tmin, me.endSelection + distance, me.tmax);
    Melder_sort!(me.startSelection, me.endSelection);
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_selectionMarksChanged(me);
    Ok(())
}
pub fn FunctionEditor_scrollToNewSelection(mut me: FunctionEditor, mut t: f64) {
    if t <= me.startWindow {
        Melder_assert(isdefined(me.startSelection));
        shift_by(me, t - me.startWindow - 0.618 * (me.endWindow - me.startWindow), true);
    } else if t >= me.endWindow {
        Melder_assert(isdefined(me.startSelection));
        shift_by(me, t - me.endWindow + 0.618 * (me.endWindow - me.startWindow), true);
    } else {
        FunctionEditor_selectionMarksChanged(me);
    }
}
fn menu_cb_selectionStepSettings(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Selection step settings", None)? {
        cmd.POSITIVE("arrowScrollStep", &cat!("Arrow scroll step (", me.v_format_units_short(), ")"), me.dS("arrowScrollStep"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("arrowScrollStep", me.iR("arrowScrollStep"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut arrowScrollStep = v.real("arrowScrollStep");
    me.setInstancePref("arrowScrollStep", arrowScrollStep);
    Ok(())
}
fn menu_cb_selectEarlier(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    me.startSelection -= me.iR("arrowScrollStep");
    if me.startSelection < me.tmin + 1e-12 { me.startSelection = me.tmin; }
    me.endSelection -= me.iR("arrowScrollStep");
    if me.endSelection < me.tmin + 1e-12 { me.endSelection = me.tmin; }
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_scrollToNewSelection(me, 0.5 * (me.startSelection + me.endSelection));
    Ok(())
}
fn menu_cb_selectLater(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    me.startSelection += me.iR("arrowScrollStep");
    if me.startSelection > me.tmax - 1e-12 { me.startSelection = me.tmax; }
    me.endSelection += me.iR("arrowScrollStep");
    if me.endSelection > me.tmax - 1e-12 { me.endSelection = me.tmax; }
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_scrollToNewSelection(me, 0.5 * (me.startSelection + me.endSelection));
    Ok(())
}
fn menu_cb_moveStartOfSelectionLeft(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    me.startSelection -= me.iR("arrowScrollStep");
    if me.startSelection < me.tmin + 1e-12 { me.startSelection = me.tmin; }
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_scrollToNewSelection(me, 0.5 * (me.startSelection + me.endSelection));
    Ok(())
}
fn menu_cb_moveStartOfSelectionRight(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    me.startSelection += me.iR("arrowScrollStep");
    if me.startSelection > me.tmax - 1e-12 { me.startSelection = me.tmax; }
    Melder_sort!(me.startSelection, me.endSelection);
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_scrollToNewSelection(me, 0.5 * (me.startSelection + me.endSelection));
    Ok(())
}
fn menu_cb_moveEndOfSelectionLeft(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    me.endSelection -= me.iR("arrowScrollStep");
    if me.endSelection < me.tmin + 1e-12 { me.endSelection = me.tmin; }
    Melder_sort!(me.startSelection, me.endSelection);
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_scrollToNewSelection(me, 0.5 * (me.startSelection + me.endSelection));
    Ok(())
}
fn menu_cb_moveEndOfSelectionRight(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    me.endSelection += me.iR("arrowScrollStep");
    if me.endSelection > me.tmax - 1e-12 { me.endSelection = me.tmax; }
    Melder_assert(isdefined(me.startSelection));
    FunctionEditor_scrollToNewSelection(me, 0.5 * (me.startSelection + me.endSelection));
    Ok(())
}
fn QUERY_EDITOR_FOR_REAL__getStartOfVisiblePart(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result: f64 = me.startWindow;
    cmd.FOR_REAL(result, &cat!(" ", me.v_format_units_long()));
    Ok(())
}
fn QUERY_EDITOR_FOR_REAL__getEndOfVisiblePart(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result: f64 = me.endWindow;
    cmd.FOR_REAL(result, &cat!(" ", me.v_format_units_long()));
    Ok(())
}
fn QUERY_EDITOR_FOR_REAL__getLengthOfVisiblePart(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result: f64 = me.endWindow - me.startWindow;
    cmd.FOR_REAL(result, &cat!(" ", me.v_format_units_long()));
    Ok(())
}
fn menu_cb_zoomAndScrollSettings(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Zoom and scroll settings", None)? {
        cmd.BOOLEAN("synchronizeZoomAndScroll", "Synchronize zoom and scroll", me.dB("synchronizedZoomAndScroll"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_BOOLEAN("synchronizeZoomAndScroll", me.cB("synchronizedZoomAndScroll"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut synchronizeZoomAndScroll = v.logico("synchronizeZoomAndScroll");
    let oldSynchronizedZoomAndScroll: bool = me.cB("synchronizedZoomAndScroll");
    me.setClassPref("synchronizedZoomAndScroll", synchronizeZoomAndScroll);
    if !oldSynchronizedZoomAndScroll && me.cB("synchronizedZoomAndScroll") { updateGroup(me, true, false); }
    FunctionEditor_redraw(me);
    Ok(())
}
fn menu_cb_zoom(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Zoom", None)? {
        cmd.REAL("from", &cat!("From (", me.v_format_units_short(), ")"), "0.0")?;
        cmd.REAL("to", &cat!("To (", me.v_format_units_short(), ")"), "1.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("from", me.startWindow);
        cmd.SET_REAL("to", me.endWindow);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut from = v.real("from");
    let mut to = v.real("to");
    if !(to > from) { return throw("“to” should be greater than “from”.") }
    zoom_fromTo(me, from, to)?;
    Ok(())
}
fn do_showAll(mut me: FunctionEditor) -> R<()> {
    zoom_fromTo(me, me.tmin, me.tmax)?;
    Ok(())
}
fn do_zoomIn(mut me: FunctionEditor) -> R<()> {
    zoom_by(me, 0.5)?;
    Ok(())
}
fn do_zoomOut(mut me: FunctionEditor) -> R<()> {
    zoom_by(me, 2.0)?;
    Ok(())
}
fn do_zoomToSelection(mut me: FunctionEditor) -> R<()> {
    if me.endSelection > me.startSelection {
        me.startZoomHistory = me.startWindow;
        me.endZoomHistory = me.endWindow;
        zoom_fromTo(me, me.startSelection, me.endSelection)?;
    }
    Ok(())
}
fn do_zoomBack(mut me: FunctionEditor) -> R<()> {
    Melder_clip!(me.tmin, me.startZoomHistory, me.tmax);
    Melder_clip!(me.tmin, me.endZoomHistory, me.tmax);
    if me.endZoomHistory > me.startZoomHistory { zoom_fromTo(me, me.startZoomHistory, me.endZoomHistory)?; }
    Ok(())
}
fn menu_cb_showAll(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    do_showAll(me)?;
    Ok(())
}
fn menu_cb_zoomIn(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    do_zoomIn(me)?;
    Ok(())
}
fn menu_cb_zoomOut(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    do_zoomOut(me)?;
    Ok(())
}
fn menu_cb_zoomToSelection(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    do_zoomToSelection(me)?;
    Ok(())
}
fn menu_cb_zoomBack(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    do_zoomBack(me)?;
    Ok(())
}
fn menu_cb_pageUp(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    Melder_assert(isdefined(me.startSelection));
    shift_by(me, -RELATIVE_PAGE_INCREMENT * (me.endWindow - me.startWindow), false);
    Ok(())
}
fn menu_cb_pageDown(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    Melder_assert(isdefined(me.startSelection));
    shift_by(me, RELATIVE_PAGE_INCREMENT * (me.endWindow - me.startWindow), false);
    Ok(())
}
fn PLAY_DATA__play(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Play", None)? {
        cmd.REAL("from", &cat!("From (", me.v_format_units_short(), ")"), "0.0")?;
        cmd.REAL("to", &cat!("To (", me.v_format_units_short(), ")"), "1.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("from", me.startWindow);
        cmd.SET_REAL("to", me.endWindow);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut from = v.real("from");
    let mut to = v.real("to");
    MelderAudio_stopPlaying(MelderAudio_IMPLICIT);
    me.v_play(from, to)?;
    Ok(())
}
fn PLAY_DATA__playOrStop(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if MelderAudio_isPlaying() {
        MelderAudio_stopPlaying(MelderAudio_EXPLICIT);
    } else if me.startSelection < me.endSelection {
        me.v_play(me.startSelection, me.endSelection)?;
    } else {
        if me.startSelection == me.endSelection && me.startSelection > me.startWindow && me.startSelection < me.endWindow {
            me.v_play(me.startSelection, me.endWindow)?;
        } else {
            me.v_play(me.startWindow, me.endWindow)?;
        }
    }
    Ok(())
}
fn PLAY_DATA__playWindow(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    MelderAudio_stopPlaying(MelderAudio_IMPLICIT);
    me.v_play(me.startWindow, me.endWindow)?;
    Ok(())
}
fn PLAY_DATA__interruptPlaying(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    MelderAudio_stopPlaying(MelderAudio_IMPLICIT);
    Ok(())
}
fn gui_cb_scroll(mut me: FunctionEditor, mut event: GuiScrollBarEvent) {
    if me.graphics.nulo() { return; }
    let value: f64 = GuiScrollBar_getValue(event.scrollBar);
    let shift: f64 = me.tmin + (value - 1.0) * (me.tmax - me.tmin) / maximumScrollBarValue - me.startWindow;
    let shifted: bool = (shift != 0.0);
    let oldSliderSize: f64 = (me.endWindow - me.startWindow) / (me.tmax - me.tmin) * maximumScrollBarValue - 1.0;
    let newSliderSize: f64 = GuiScrollBar_getSliderSize(event.scrollBar);
    let mut zoomed: bool = (newSliderSize != oldSliderSize);
    zoomed = false;
    if shifted {
        me.startWindow += shift;
        if me.startWindow < me.tmin + 1e-12 { me.startWindow = me.tmin; }
        me.endWindow += shift;
        if me.endWindow > me.tmax - 1e-12 { me.endWindow = me.tmax; }
    }
    if zoomed {
        let zoom: f64 = (newSliderSize + 1.0) * (me.tmax - me.tmin) / maximumScrollBarValue;
        me.endWindow = me.startWindow + zoom;
        if me.endWindow > me.tmax - 1e-12 { me.endWindow = me.tmax; }
    }
    if shifted || zoomed {
        me.v_windowChanged();
        Melder_assert(isdefined(me.startSelection));
        me.v_updateText();
        FunctionEditor_redraw(me);
        if !me.group || !me.cB("synchronizedZoomAndScroll") { return; }
        for i in 1..=THE_MAXIMUM_GROUP_SIZE {
            if theGroupMembers()[i as usize].si() && theGroupMembers()[i as usize] != me {
                theGroupMembers()[i as usize].startWindow = me.startWindow;
                theGroupMembers()[i as usize].endWindow = me.endWindow;
                theGroupMembers()[i as usize].v_windowChanged();
                Melder_assert(isdefined(theGroupMembers()[i as usize].startSelection));
                FunctionEditor_updateText(theGroupMembers()[i as usize]);
                updateScrollBar(theGroupMembers()[i as usize]);
                FunctionEditor_redraw(theGroupMembers()[i as usize]);
            }
        }
    }
}
fn findEmptySpotInGroup() -> i64 {
    let mut emptySpot: i64 = 1;
    while theGroupMembers()[emptySpot as usize].si() {
        emptySpot += 1;
    }
    emptySpot
}
fn findMeInGroup(mut me: FunctionEditor) -> i64 {
    let mut positionInGroup: i64 = 1;
    while theGroupMembers()[positionInGroup as usize] != me {
        positionInGroup += 1;
    }
    positionInGroup
}
fn findOtherGroupMember(mut me: FunctionEditor) -> i64 {
    let mut otherGroupMember: i64 = 1;
    while theGroupMembers()[otherGroupMember as usize].nulo() || theGroupMembers()[otherGroupMember as usize] == me {
        otherGroupMember += 1;
    }
    otherGroupMember
}
fn gui_checkbutton_cb_group(mut me: FunctionEditor) {
    me.group = !me.group;
    if me.group {
        let emptySpot: i64 = findEmptySpotInGroup();
        theGroupMembers()[emptySpot as usize] = me;
        *theGroupSize() += 1;
        if *theGroupSize() == 1 {
            FunctionEditor_redraw(me);
            return;
        }
        let otherGroupMember: i64 = findOtherGroupMember(me);
        let she = theGroupMembers()[otherGroupMember as usize];
        Melder_clipRight!(me.tmin, she.tmin);
        Melder_clipLeft!(she.tmax, me.tmax);
        if me.cB("synchronizedZoomAndScroll") {
            me.startWindow = she.startWindow;
            me.endWindow = she.endWindow;
            me.v_windowChanged();
        }
        me.startSelection = she.startSelection;
        me.endSelection = she.endSelection;
        Melder_assert(isdefined(me.startSelection));
        me.v_updateText();
        updateScrollBar(me);
        FunctionEditor_redraw(me);
        if me.tmin < she.tmin || me.tmax > she.tmax {
            for imember in 1..=THE_MAXIMUM_GROUP_SIZE {
                let mut you = theGroupMembers()[imember as usize];
                if you.si() && you != me {
                    Melder_clipRight!(you.tmin, me.tmin);
                    Melder_clipLeft!(me.tmax, you.tmax);
                    if me.cB("synchronizedZoomAndScroll") {
                        you.startWindow = me.startWindow;
                        you.endWindow = me.endWindow;
                        you.v_windowChanged();
                    }
                    you.startSelection = me.startSelection;
                    you.endSelection = me.endSelection;
                    Melder_assert(isdefined(you.startSelection));
                    FunctionEditor_updateText(you);
                    updateScrollBar(you);
                    FunctionEditor_redraw(you);
                }
            }
        }
    } else {
        let myLocationInGroup: i64 = findMeInGroup(me);
        theGroupMembers()[myLocationInGroup as usize] = Yo::default();
        *theGroupSize() -= 1;
        Melder_assert(isdefined(me.startSelection));
        me.v_updateText();
        FunctionEditor_redraw(me);
        updateGroup(me, true, true);
    }
}
fn HELP__intro(mut me: FunctionEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    Melder_help("Intro");
    Ok(())
}
fn gui_drawingarea_cb_expose(mut me: FunctionEditor) {
    if me.graphics.nulo() { return; }
    if !me.enableUpdates { return; }
    if me.duringPlay {
        // Mientras suena, el fondo se dibuja una vez en un mapa de bits y se copia.
        use windows_sys::Win32::Graphics::Gdi::*;
        thread_local! { static FONDO: std::cell::Cell<(HDC, HBITMAP)> = const { std::cell::Cell::new((std::ptr::null_mut(), std::ptr::null_mut())) }; }
        let (dc, w) = (me.graphics.d_gdiGraphicsContext, me.drawingArea.d_widget);
        unsafe {
            if !me.backgroundIsUpToDate {
                let (antes, bitmap) = FONDO.get();
                if !bitmap.is_null() { DeleteObject(bitmap); }
                if !antes.is_null() { DeleteDC(antes); }
                let fondo = CreateCompatibleDC(dc);
                let bitmap = CreateCompatibleBitmap(dc, w.width, w.height);
                FONDO.set((fondo, bitmap));
                SelectObject(fondo, bitmap);
                SetBkMode(fondo, TRANSPARENT as i32);
                SelectObject(fondo, GetStockObject(BLACK_PEN));
                SelectObject(fondo, GetStockObject(BLACK_BRUSH));
                SetTextAlign(fondo, TA_LEFT | TA_BASELINE | TA_NOUPDATECP);
                me.graphics.d_gdiGraphicsContext = fondo;
                drawBackgroundAndData(me);
                me.graphics.d_gdiGraphicsContext = dc;
                me.backgroundIsUpToDate = true;
            }
            BitBlt(dc, 0, 0, w.width, w.height, FONDO.get().0, 0, 0, SRCCOPY);
        }
    } else {
        me.backgroundIsUpToDate = false;
        drawBackgroundAndData(me);
    }
    if me.duringPlay {
        me.viewDataAsWorldByFraction();
        Graphics_setColour(me.graphics, Melder_BLACK);
        Graphics_setLineWidth(me.graphics, 3.0);
        Graphics_xorOn(me.graphics, Melder_BLACK);
        Graphics_line(me.graphics, me.playCursor, 0.0, me.playCursor, 1.0);
        Graphics_xorOff(me.graphics);
        Graphics_setLineWidth(me.graphics, 1.0);
    }
    if me.iB("showSelectionViewer") {
        me.viewAllAsPixelettes();
        Graphics_setLineWidth(me.graphics, 1.0);
        let left: f64 = me.width_pxlt - space + 9.0;
        let right: f64 = me.width_pxlt - 3.0;
        let bottom: f64 = me.height_pxlt - space + 5.0;
        let top: f64 = me.height_pxlt - 5.0;
        Graphics_setColour(me.graphics, Melder_PINK);
        Graphics_fillRectangle(me.graphics, left, right, bottom, top);
        Graphics_setColour(me.graphics, Melder_GREY);
        Graphics_line(me.graphics, left + 2.0, bottom + 2.0, right - 2.0, top - 2.0);
        Graphics_line(me.graphics, left + 2.0, top - 2.0, right - 2.0, bottom + 2.0);
        Graphics_setColour(me.graphics, Melder_BLACK);
        me.viewInnerSelectionViewerAsFractionByFraction();
        if me.duringPlay {
            me.v_drawRealTimeSelectionViewer(me.playCursor);
        } else {
            me.v_drawSelectionViewer();
        }
    }
    me.v_updateMenuItems();
}
pub fn FunctionEditor_defaultMouseInWideDataView(mut me: FunctionEditor, event: &GuiDrawingArea_MouseEvent, mut mouseTime: f64) -> bool {
    me.viewDataAsWorldByFraction();
    Melder_assert(isdefined(mouseTime));
    Melder_assert(me.startSelection <= me.endSelection);
    Melder_clip!(me.startWindow, mouseTime, me.endWindow);
    if event.isClick() {
        if isdefined(me.anchorTime) { return false; }
        let selectedMiddleTime: f64 = 0.5 * (me.startSelection + me.endSelection);
        let theyWantToExtendTheCurrentSelectionAtTheLeft: bool = (event.shiftKeyPressed && mouseTime < selectedMiddleTime) || event.isLeftBottomFunctionKeyPressed();
        let theyWantToExtendTheCurrentSelectionAtTheRight: bool = (event.shiftKeyPressed && mouseTime >= selectedMiddleTime) || event.isRightBottomFunctionKeyPressed();
        if theyWantToExtendTheCurrentSelectionAtTheLeft {
            me.startSelection = mouseTime;
            me.anchorTime = me.endSelection;
        } else if theyWantToExtendTheCurrentSelectionAtTheRight {
            me.endSelection = mouseTime;
            me.anchorTime = me.startSelection;
        } else {
            me.startSelection = mouseTime;
            me.endSelection = mouseTime;
            me.anchorTime = mouseTime;
        }
        Melder_sort!(me.startSelection, me.endSelection);
        Melder_assert(isdefined(me.anchorTime));
    } else if event.isDrag() || event.isDrop() {
        if isundef(me.anchorTime) { return false; }
        if !me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce {
            let distanceToAnchor_mm: f64 = fabs(Graphics_dxWCtoMM(me.graphics, mouseTime - me.anchorTime));
            let vicinityRadius_mm: f64 = 1.0;
            if distanceToAnchor_mm > vicinityRadius_mm { me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce = true; }
        }
        if me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce {
            me.startSelection = min(me.anchorTime, mouseTime);
            me.endSelection = max(me.anchorTime, mouseTime);
        }
        if event.isDrop() {
            me.anchorTime = undefined;
            me.hasBeenDraggedBeyondVicinityRadiusAtLeastOnce = false;
        }
    }
    true
}
fn gui_drawingarea_cb_mouse(mut me: FunctionEditor, mut event: GuiDrawingArea_MouseEvent) -> R<()> {
    if me.graphics.nulo() { return Ok(()); }
    me.viewAllAsPixelettes();
    let mut x_pxlt: f64 = 0.0;
    let mut y_pxlt: f64 = 0.0;
    (x_pxlt, y_pxlt) = Graphics_DCtoWC(me.graphics, event.x as i64, event.y as i64);
    if event.isClick() {
        if me.v_hasSelectionViewer() || me.iB("showSelectionViewer") {
            let left: f64 = me.width_pxlt - space + 9.0;
            let right: f64 = me.width_pxlt - 3.0;
            let bottom: f64 = me.height_pxlt - space + 5.0;
            let top: f64 = me.height_pxlt - 5.0;
            if x_pxlt > left && x_pxlt < right && y_pxlt > bottom && y_pxlt < top {
                me.setInstancePref("showSelectionViewer", !me.iB("showSelectionViewer"));
                me.updateGeometry(GuiControl_getWidth(me.drawingArea), GuiControl_getHeight(me.drawingArea));
                FunctionEditor_redraw(me);
                return Ok(());
            }
        }
        me.clickWasModifiedByShiftKey = event.shiftKeyPressed;
        me.clickWasModifiedByOptionKey = event.optionKeyPressed;
        me.clickWasModifiedByCommandKey = event.commandKeyPressed;
        me.anchorIsInSelectionViewer = me.isInSelectionViewer(x_pxlt);
        me.anchorIsInWideDataView = (y_pxlt > me.dataBottom_pxlt() && y_pxlt < me.dataTop_pxlt());
    }
    if me.anchorIsInSelectionViewer {
        me.viewInnerSelectionViewerAsFractionByFraction();
        let mut x_fraction: f64 = 0.0;
        let mut y_fraction: f64 = 0.0;
        (x_fraction, y_fraction) = Graphics_DCtoWC(me.graphics, event.x as i64, event.y as i64);
        if event.isClick() {
            me.v_clickSelectionViewer(x_fraction, y_fraction);
            FunctionEditor_redraw(me);
            updateGroup(me, false, false);
        } else {
        }
    } else if me.anchorIsInWideDataView {
        me.viewDataAsWorldByFraction();
        let mut x_world: f64 = 0.0;
        let mut y_fraction: f64 = 0.0;
        (x_world, y_fraction) = Graphics_DCtoWC(me.graphics, event.x as i64, event.y as i64);
        me.v_distributeAreas();
        me.v_mouseInWideDataView(&event, x_world, y_fraction)?;
        Melder_assert(isdefined(me.startSelection));
        FunctionEditor_selectionMarksChanged(me);
    } else {
        let r = (|| -> R<()> {
            if event.isClick() {
                for i in 0..8 {
                    if x_pxlt > me.rect[i as usize].left && x_pxlt < me.rect[i as usize].right && y_pxlt > me.rect[i as usize].bottom && y_pxlt < me.rect[i as usize].top {
                        match i {
                            0 => {
                                me.v_play(me.tmin, me.tmax)?;
                            }
                            1 => {
                                me.v_play(me.startWindow, me.endWindow)?;
                            }
                            2 => {
                                me.v_play(me.tmin, me.startWindow)?;
                            }
                            3 => {
                                me.v_play(me.endWindow, me.tmax)?;
                            }
                            4 => {
                                me.v_play(me.startWindow, me.marker[1])?;
                            }
                            5 => {
                                me.v_play(me.marker[1], me.marker[2])?;
                            }
                            6 => {
                                me.v_play(me.marker[2], me.marker[3])?;
                            }
                            7 => {
                                me.v_play(me.startSelection, me.endSelection)?;
                            }
                            _ => {}
                        }
                    }
                }
            } else {
            }
            Ok(())
        })();
        if let Err(e) = r {
            Melder_flushError(&e, "");
        }
    }
    Ok(())
}
/// Lo que C++ pasa a Sound_playPart: theFunctionEditor_playCallback y el editor.
pub fn avisa(me: impl Into<FunctionEditor>) -> Option<Aviso> { let me: FunctionEditor = me.into(); Some(std::rc::Rc::new(move |phase, a, b, t| theFunctionEditor_playCallback(me, phase, a, b, t))) }
pub fn theFunctionEditor_playCallback(mut me: FunctionEditor, mut phase: i32, mut startTime: f64, mut endTime: f64, mut currentTime: f64) -> i32 {
    me.v_playCallback(phase, startTime, endTime, currentTime)
}
pub fn FunctionEditor_init(me: impl Into<FunctionEditor>, title: &str, data: impl Into<Dato>) -> R<()> {
    let (mut me, data): (FunctionEditor, Dato) = (me.into(), data.into());
    (me.tmin, me.tmax) = { let d = data.data(); let f = praat_ordenes::comun::funcion(&*d); (f.xmin, f.xmax) };
    let data = data.pon(me);
    Editor_init(me, 0, 0, me.cI("shellWidth") as i32, me.cI("shellHeight") as i32, title, data)?;
    me.startWindow = me.tmin;
    me.endWindow = me.tmax;
    me.endSelection = 0.5 * (me.tmin + me.tmax);
    me.startSelection = me.endSelection;
    let mut maximumInitialLengthOfWindow: f64 = undefined;
    for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
        let mut area = me.functionAreas[iarea as usize];
        if area.si() {
            let areaMaximumInitialLengthOfWindow: f64 = area.maximumInitialLengthOfWindow();
            if isdefined(areaMaximumInitialLengthOfWindow) && !(areaMaximumInitialLengthOfWindow >= maximumInitialLengthOfWindow) { maximumInitialLengthOfWindow = areaMaximumInitialLengthOfWindow; }
        }
    }
    if isdefined(maximumInitialLengthOfWindow) {
        if me.endWindow - me.startWindow > maximumInitialLengthOfWindow {
            me.endWindow = me.startWindow + maximumInitialLengthOfWindow;
            if me.startWindow == me.tmin {
                me.endSelection = 0.5 * (me.startWindow + me.endWindow);
                me.startSelection = me.endSelection;
            }
        }
    }
    me.graphics = Graphics_create_xmdrawingarea(me.drawingArea);
    Graphics_setFontSize(me.graphics, 12.0);
    me.updateGeometry(GuiControl_getWidth(me.drawingArea), GuiControl_getHeight(me.drawingArea));
    Melder_assert(isdefined(me.startSelection));
    if group_equalDomain(me.tmin, me.tmax) { gui_checkbutton_cb_group(me); }
    me.enableUpdates = true;
    Editor_dataChanged(me, me);
    Ok(())
}
pub fn FunctionEditor_windowMarksChanged(mut me: FunctionEditor, mut selectionChanged: bool) {
    if selectionChanged {
        Melder_assert(isdefined(me.startSelection));
        me.v_updateText();
    }
    updateScrollBar(me);
    FunctionEditor_redraw(me);
    updateGroup(me, true, selectionChanged);
}
pub fn FunctionEditor_selectionMarksChanged(mut me: FunctionEditor) {
    Melder_assert(isdefined(me.startSelection));
    me.v_updateText();
    FunctionEditor_redraw(me);
    updateGroup(me, false, true);
}
pub fn FunctionEditor_updateText(mut me: FunctionEditor) {
    Melder_assert(isdefined(me.startSelection));
    me.v_updateText();
}
pub fn FunctionEditor_redraw(mut me: FunctionEditor) {
    me.backgroundIsUpToDate = false;
    Graphics_updateWs(me.graphics);
}
pub fn FunctionEditor_enableUpdates(mut me: FunctionEditor, mut enable: bool) {
    me.enableUpdates = enable;
}
pub fn FunctionEditor_ungroup(mut data: Daata) {
    for ieditor in 1..=THE_MAXIMUM_GROUP_SIZE {
        let mut me = theGroupMembers()[ieditor as usize];
        if me.si() && me.group && me.data() == data {
            me.group = false;
            GuiCheckButton_setValue(me.groupButton, false);
            theGroupMembers()[ieditor as usize] = Yo::default();
            *theGroupSize() -= 1;
            Melder_assert(isdefined(me.startSelection));
            me.v_updateText();
            FunctionEditor_redraw(me);
        }
    }
}
pub fn FunctionEditor_drawRangeMark(mut me: FunctionEditor, mut yWC: f64, mut yWC_string: &str, mut units: &str, mut verticalAlignment: i32) {
    let text = cat!(yWC_string, units);
    let mut textWidth: f64 = Graphics_textWidth(me.graphics, &text) + Graphics_dxMMtoWC(me.graphics, 0.5);
    Graphics_setColour(me.graphics, Melder_BLUE);
    Graphics_line(me.graphics, me.endWindow, yWC, me.endWindow + textWidth, yWC);
    Graphics_setTextAlignment(me.graphics, Graphics_LEFT, verticalAlignment);
    if verticalAlignment == Graphics_BOTTOM { yWC -= Graphics_dyMMtoWC(me.graphics, 0.5); }
    Graphics_text(me.graphics, me.endWindow, yWC, &cat!(text));
}
pub fn FunctionEditor_insertCursorFunctionValue(mut me: FunctionEditor, mut yWC: f64, mut yWC_string: &str, mut units: &str, mut minimum: f64, mut maximum: f64) {
    let mut textX: f64 = me.endWindow;
    let mut textY: f64 = yWC;
    let tooHigh: bool = (Graphics_dyWCtoMM(me.graphics, maximum - textY) < 5.0);
    let tooLow: bool = (Graphics_dyWCtoMM(me.graphics, textY - minimum) < 5.0);
    if yWC < minimum || yWC > maximum { return; }
    Graphics_setColour(me.graphics, Melder_CYAN);
    Graphics_line(me.graphics, 0.99 * me.endWindow + 0.01 * me.startWindow, yWC, me.endWindow, yWC);
    Graphics_fillCircle_mm(me.graphics, 0.5 * (me.startSelection + me.endSelection), yWC, 1.5);
    if tooHigh {
        if tooLow {
            textY = 0.5 * (minimum + maximum);
        } else {
            textY = maximum - Graphics_dyMMtoWC(me.graphics, 5.0);
        }
    } else if tooLow { textY = minimum + Graphics_dyMMtoWC(me.graphics, 5.0); }
    let text = cat!(yWC_string, units);
    let mut textWidth: f64 = Graphics_textWidth(me.graphics, &text);
    Graphics_fillCircle_mm(me.graphics, me.endWindow + textWidth + Graphics_dxMMtoWC(me.graphics, 1.5), textY, 1.5);
    Graphics_setColour(me.graphics, Melder_RED);
    Graphics_setTextAlignment(me.graphics, Graphics_LEFT, Graphics_HALF);
    Graphics_text(me.graphics, textX, textY, &cat!(text));
}
pub fn FunctionEditor_drawHorizontalHair(mut me: FunctionEditor, mut yWC: f64, mut yWC_string: &str, mut units: &str) {
    Graphics_setColour(me.graphics, Melder_RED);
    Graphics_line(me.graphics, me.startWindow, yWC, me.endWindow, yWC);
    Graphics_setTextAlignment(me.graphics, Graphics_RIGHT, Graphics_HALF);
    Graphics_text(me.graphics, me.startWindow, yWC, &cat!(yWC_string, units));
}
pub fn FunctionEditor_drawGridLine(mut me: FunctionEditor, mut yWC: f64) {
    Graphics_setColour(me.graphics, Melder_CYAN);
    Graphics_setLineType(me.graphics, Graphics_DOTTED);
    Graphics_line(me.graphics, me.startWindow, yWC, me.endWindow, yWC);
    Graphics_setLineType(me.graphics, Graphics_DRAWN);
}
pub struct claseFunctionEditor; pub const cFunctionEditor: claseFunctionEditor = claseFunctionEditor;
impl Clase for claseFunctionEditor {
    fn nombre(&self) -> &'static str { "FunctionEditor" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v_hasPlayMenu(&self, _: DataGui) -> bool { true }
    fn v9_destroy(&self, dg: DataGui) { let mut me: FunctionEditor = dg.como();
        MelderAudio_stopPlaying(MelderAudio_IMPLICIT);
        if me.group {
            let mut i: i64 = 1;
            while theGroupMembers()[i as usize] != me {
                Melder_assert(i < THE_MAXIMUM_GROUP_SIZE);
                i += 1;
            }
            theGroupMembers()[i as usize] = Yo::default();
            *theGroupSize() -= 1;
        }
        cEditor.v9_destroy(me.into());
    }
    fn v1_info(&self, dg: DataGui) { let mut me: FunctionEditor = dg.como();
        cEditor.v1_info(me.into());
        MelderInfo_writeLine(&cat!("Editor start: ", me.tmin, " ", me.v_format_units_long()));
        MelderInfo_writeLine(&cat!("Editor end: ", me.tmax, " ", me.v_format_units_long()));
        MelderInfo_writeLine(&cat!("Window start: ", me.startWindow, " ", me.v_format_units_long()));
        MelderInfo_writeLine(&cat!("Window end: ", me.endWindow, " ", me.v_format_units_long()));
        MelderInfo_writeLine(&cat!("Selection start: ", me.startSelection, " ", me.v_format_units_long()));
        MelderInfo_writeLine(&cat!("Selection end: ", me.endSelection, " ", me.v_format_units_long()));
        MelderInfo_writeLine(&cat!("Arrow scroll step: ", me.iR("arrowScrollStep"), " ", me.v_format_units_long()));
        MelderInfo_writeLine(&cat!("Group: ", if me.group { "yes" } else { "no" }));
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v1_info(); }
        }
    }
    fn v_windowChanged(&self, dg: DataGui) { let mut me: FunctionEditor = dg.como();
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_windowChanged(); }
        }
    }
    fn v_prefs_addFields(&self, dg: DataGui, cmd: EditorCommand) -> R<()> { let mut me: FunctionEditor = dg.como();
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_prefs_addFields(cmd)?; }
        }
        Ok(())
    }
    fn v_prefs_setValues(&self, dg: DataGui, cmd: EditorCommand) { let mut me: FunctionEditor = dg.como();
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_prefs_setValues(cmd); }
        }
    }
    fn v_prefs_getValues(&self, dg: DataGui, cmd: EditorCommand, v: &Valores) -> R<()> { let mut me: FunctionEditor = dg.como();
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_prefs_getValues(cmd, v)?; }
        }
        Ok(())
    }
    fn v_createMenuItems_play(&self, dg: DataGui, menu: EditorMenu) { let mut me: FunctionEditor = dg.como();
        EditorMenu_addCommand(menu, "Audio:", 0, None);
        EditorMenu_addCommand(menu, "Play...", 1, cb!(PLAY_DATA__play));
        EditorMenu_addCommand(menu, "Play or stop", GuiMenu_DEPTH_1 | GuiMenu_TAB, cb!(PLAY_DATA__playOrStop));
        EditorMenu_addCommand(menu, "Play window", GuiMenu_DEPTH_1 | GuiMenu_SHIFT | GuiMenu_TAB, cb!(PLAY_DATA__playWindow));
        EditorMenu_addCommand(menu, "Interrupt playing", GuiMenu_DEPTH_1 | GuiMenu_ESCAPE, cb!(PLAY_DATA__interruptPlaying));
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_createMenuItems_play(menu); }
        }
    }
    fn v_updateText(&self, dg: DataGui) { let mut me: FunctionEditor = dg.como();
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_updateText(); }
        }
    }
    fn v_createMenuItems_prefs(&self, dg: DataGui, menu: EditorMenu) { let mut me: FunctionEditor = dg.como();
        cEditor.v_createMenuItems_prefs(me.into(), menu);
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_createMenuItems_prefs(menu); }
        }
    }
    fn v_createMenuItems_save(&self, dg: DataGui, menu: EditorMenu) { let mut me: FunctionEditor = dg.como();
        cEditor.v_createMenuItems_save(me.into(), menu);
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_createMenuItems_save(menu); }
        }
    }
    fn v_createMenuItems_edit(&self, dg: DataGui, menu: EditorMenu) { let mut me: FunctionEditor = dg.como();
        cEditor.v_createMenuItems_edit(me.into(), menu);
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_createMenuItems_edit(menu); }
        }
    }
    fn v_createMenus(&self, dg: DataGui) { let mut me: FunctionEditor = dg.como();
        cEditor.v_createMenus(me.into());
        let mut domainMenu = Editor_addMenu(me, me.v_format_domain(), 0);
        EditorMenu_addCommand(domainMenu, "Query visible part:", 0, None);
        EditorMenu_addCommand(domainMenu, "Get start of visible part", 1, cb!(QUERY_EDITOR_FOR_REAL__getStartOfVisiblePart));
        EditorMenu_addCommand(domainMenu, "Get end of visible part", 1, cb!(QUERY_EDITOR_FOR_REAL__getEndOfVisiblePart));
        EditorMenu_addCommand(domainMenu, "Get length of visible part", 1, cb!(QUERY_EDITOR_FOR_REAL__getLengthOfVisiblePart));
        EditorMenu_addCommand(domainMenu, "- Set visible part:", 0, None);
        EditorMenu_addCommand(domainMenu, "Zoom and scroll settings...", 1, cb!(menu_cb_zoomAndScrollSettings));
        EditorMenu_addCommand(domainMenu, "Zoom...", 1, cb!(menu_cb_zoom));
        EditorMenu_addCommand(domainMenu, "Show all", 'A' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_showAll));
        EditorMenu_addCommand(domainMenu, "Zoom in", 'I' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_zoomIn));
        EditorMenu_addCommand(domainMenu, "Zoom out", 'O' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_zoomOut));
        EditorMenu_addCommand(domainMenu, "Zoom to selection", 'N' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_zoomToSelection));
        EditorMenu_addCommand(domainMenu, "Zoom back", 'B' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_zoomBack));
        EditorMenu_addCommand(domainMenu, "Scroll page back", GuiMenu_PAGE_UP | GuiMenu_DEPTH_1, cb!(menu_cb_pageUp));
        EditorMenu_addCommand(domainMenu, "Scroll page forward", GuiMenu_PAGE_DOWN | GuiMenu_DEPTH_1, cb!(menu_cb_pageDown));
        EditorMenu_addCommand(domainMenu, "- Query selection:", 0, None);
        EditorMenu_addCommand(domainMenu, "Get start of selection || Get begin of selection", 1, cb!(QUERY_EDITOR_FOR_REAL__getStartOfSelection));
        EditorMenu_addCommand(domainMenu, "Get cursor", GuiMenu_F6 | GuiMenu_DEPTH_1, cb!(QUERY_EDITOR_FOR_REAL__getCursor));
        EditorMenu_addCommand(domainMenu, "Get end of selection", 1, cb!(QUERY_EDITOR_FOR_REAL__getEndOfSelection));
        EditorMenu_addCommand(domainMenu, "Get length of selection || Get selection length", 1, cb!(QUERY_EDITOR_FOR_REAL__getLengthOfSelection));
        EditorMenu_addCommand(domainMenu, "- Set selection:", 0, None);
        EditorMenu_addCommand(domainMenu, "Select...", 1, cb!(menu_cb_select));
        EditorMenu_addCommand(domainMenu, "Widen or shrink selection...", 1, cb!(menu_cb_widenOrShrinkSelection));
        EditorMenu_addCommand(domainMenu, "Move cursor to start of selection || Move cursor to begin of selection", 1, cb!(menu_cb_moveCursorToStartOfSelection));
        EditorMenu_addCommand(domainMenu, "Move cursor to end of selection", 1, cb!(menu_cb_moveCursorToEndOfSelection));
        EditorMenu_addCommand(domainMenu, "Move cursor to...", 1, cb!(menu_cb_moveCursorTo));
        EditorMenu_addCommand(domainMenu, "Move cursor by...", 1, cb!(menu_cb_moveCursorBy));
        EditorMenu_addCommand(domainMenu, "Move start of selection by... || Move begin of selection by...", 1, cb!(menu_cb_moveStartOfSelectionBy));
        EditorMenu_addCommand(domainMenu, "Move end of selection by...", 1, cb!(menu_cb_moveEndOfSelectionBy));
        EditorMenu_addCommand(domainMenu, "Selection step settings...", 1, cb!(menu_cb_selectionStepSettings));
        EditorMenu_addCommand(domainMenu, "Select earlier", GuiMenu_DEPTH_1 | GuiMenu_UP_ARROW, cb!(menu_cb_selectEarlier));
        EditorMenu_addCommand(domainMenu, "Select later", GuiMenu_DEPTH_1 | GuiMenu_DOWN_ARROW, cb!(menu_cb_selectLater));
        EditorMenu_addCommand(domainMenu, "Move start of selection left || Move begin of selection left", GuiMenu_DEPTH_1 | GuiMenu_SHIFT | GuiMenu_UP_ARROW, cb!(menu_cb_moveStartOfSelectionLeft));
        EditorMenu_addCommand(domainMenu, "Move start of selection right || Move begin of selection right", GuiMenu_DEPTH_1 | GuiMenu_SHIFT | GuiMenu_DOWN_ARROW, cb!(menu_cb_moveStartOfSelectionRight));
        EditorMenu_addCommand(domainMenu, "Move end of selection left", GuiMenu_DEPTH_1 | GuiMenu_COMMAND | GuiMenu_UP_ARROW, cb!(menu_cb_moveEndOfSelectionLeft));
        EditorMenu_addCommand(domainMenu, "Move end of selection right", GuiMenu_DEPTH_1 | GuiMenu_COMMAND | GuiMenu_DOWN_ARROW, cb!(menu_cb_moveEndOfSelectionRight));
        if me.v_hasPlayMenu() {
            me.playMenu = Editor_addMenu(me, "Play", 0);
            me.v_createMenuItems_play(me.playMenu);
        }
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_createMenus(); }
        }
    }
    fn v_updateMenuItems(&self, dg: DataGui) { let mut me: FunctionEditor = dg.como();
        cEditor.v_updateMenuItems(me.into());
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { area.v_updateMenuItems(); }
        }
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) { let mut me: FunctionEditor = dg.como();
        cEditor.v_createMenuItems_help(me.into(), menu);
        EditorMenu_addCommand(menu, "Praat Intro", 0, cb!(HELP__intro));
    }
    fn v_draw(&self, dg: DataGui) { let mut me: FunctionEditor = dg.como();
        for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
            let mut area = me.functionAreas[iarea as usize];
            if area.si() { FunctionArea_drawOne(area); }
        }
    }
    fn v_mouseInWideDataView(&self, dg: DataGui, event: &GuiDrawingArea_MouseEvent, x_world: f64, globalY_fraction: f64) -> R<bool> { let mut me: FunctionEditor = dg.como();
        let mut result: bool = false;
        if event.isClick() {
            for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
                let mut area = me.functionAreas[iarea as usize];
                if area.si() { area.isClickAnchor = area.y_fraction_globalIsInside(globalY_fraction); }
            }
        }
        {
            let area = (1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS).map(|i| me.functionAreas[i as usize]).find(|a| a.si() && a.isClickAnchor);
            result = match area {
                Some(area) => { FunctionArea_setViewport(area); area.v_mouse(event, x_world, area.y_fraction_globalToLocal(globalY_fraction))? }
                None => FunctionEditor_defaultMouseInWideDataView(me, event, x_world),
            };
        }
        if event.isDrop() {
            for iarea in 1..=FunctionEditor_MAXIMUM_NUMBER_OF_FUNCTION_AREAS {
                let mut area = me.functionAreas[iarea as usize];
                if area.si() { area.isClickAnchor = false; }
            }
        }
        Ok(result)
    }
    fn v_clickSelectionViewer(&self, dg: DataGui, x_fraction: f64, y_fraction: f64) { let mut me: FunctionEditor = dg.como();
    
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: FunctionEditor = dg.como();
        let mut x = BUTTON_X;
        // Create zoom buttons.
        let botones: [(&str, fn(FunctionEditor) -> R<()>); 5] = [("all", do_showAll), ("in", do_zoomIn), ("out", do_zoomOut), ("sel", do_zoomToSelection), ("bak", do_zoomBack)];
        for (texto, f) in botones {
            GuiButton_createShown(me.windowForm, x, x + BUTTON_WIDTH, -4 - Gui_PUSHBUTTON_HEIGHT, -4, texto, cb(move |_| f(me)), 0);
            x += BUTTON_WIDTH + BUTTON_SPACING;
        }
        // Create scroll bar.
        me.scrollBar = GuiScrollBar_createShown(me.windowForm, x, -80 - BUTTON_SPACING, -4 - Gui_PUSHBUTTON_HEIGHT, 0, [1.0, maximumScrollBarValue, 1.0, maximumScrollBarValue - 1.0, 1.0, 1.0], cb(move |e| { gui_cb_scroll(me, e); Ok(()) }), GuiScrollBar_HORIZONTAL);
        // Create Group button.
        me.groupButton = GuiCheckButton_createShown(me.windowForm, -80, 0, -4 - Gui_PUSHBUTTON_HEIGHT, -4, "Group", cb(move |_| { gui_checkbutton_cb_group(me); Ok(()) }), if group_equalDomain(me.tmin, me.tmax) { GuiCheckButton_SET } else { 0 });
        // Create optional text field.
        if me.v_hasText() { me.textArea = GuiText_createShown(me.windowForm, 0, 0, Machine_getMenuBarBottom(), Machine_getMenuBarBottom() + TEXT_HEIGHT, GuiText_INKWRAP | GuiText_SCROLLED) }
        // Create drawing area.
        me.drawingArea = GuiDrawingArea_createShown(me.windowForm, 0, 0, Machine_getMenuBarBottom() + if me.v_hasText() { TEXT_HEIGHT } else { 0 }, -8 - Gui_PUSHBUTTON_HEIGHT, Avisos {
            expose: cb(move |_| { gui_drawingarea_cb_expose(me); Ok(()) }), mouse: cb(move |e| gui_drawingarea_cb_mouse(me, e)), key: None, resize: cb(move |e| { gui_drawingarea_cb_resize(me, e); Ok(()) }), zoom: cb(move |e| gui_drawingarea_cb_zoom(me, e)),
        }, 0);
        GuiDrawingArea_setSwipable(me.drawingArea, me.scrollBar, nulo());
    }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) { let mut me: FunctionEditor = dg.como();
        if !me.group {
            me.tmin = me.function().xmin;
            me.tmax = me.function().xmax;
        }
        if me.startWindow < me.tmin || me.startWindow > me.tmax {
            me.startWindow = me.tmin;
            me.v_windowChanged();
        }
        if me.endWindow < me.tmin || me.endWindow > me.tmax {
            me.endWindow = me.tmax;
            me.v_windowChanged();
        }
        if me.startWindow >= me.endWindow {
            me.startWindow = me.tmin;
            me.endWindow = me.tmax;
            me.v_windowChanged();
        }
        Melder_clip!(me.tmin, me.startSelection, me.tmax);
        Melder_clip!(me.tmin, me.endSelection, me.tmax);
        Melder_assert(isdefined(me.startSelection));
        me.v_updateText();
        updateScrollBar(me);
        FunctionEditor_redraw(me);
    }
    fn v_playCallback(&self, dg: DataGui, phase: i32, startTime: f64, endTime: f64, currentTime: f64) -> i32 { let mut me: FunctionEditor = dg.como();
        Melder_assert(isdefined(currentTime));
        me.playCursor = currentTime;
        if phase == 1 {
            me.duringPlay = true;
            return 1;
        }
        if phase == 3 {
            me.duringPlay = false;
            if currentTime < endTime && MelderAudio_stopWasExplicit() {
                if currentTime > me.startSelection && currentTime < me.endSelection {
                    me.startSelection = currentTime;
                } else {
                    me.endSelection = currentTime;
                    me.startSelection = me.endSelection;
                }
                Melder_assert(isdefined(me.startSelection));
                me.v_updateText();
                updateGroup(me, false, true);
            }
        }
        Graphics_updateWs(me.graphics);
        GuiShell_drain(me.windowForm, false, true);
        1
    }
}
