// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/RealTierArea.h y foned/RealTierArea.cpp: la zona de los puntos de un RealTier, que se añaden, se quitan y se arrastran.
//! Copyright (C) 1992-2005,2007-2012,2015-2018,2020-2022 Paul Boersma (RealTierArea.h), 1992-2022,2026 Paul Boersma (RealTierArea.cpp).
use crate::*;
use praat_graficos::base::Melder_graphicalHalf;
use praat_objetos::clases::RealTier;
use praat_ordenes::fon::{AnyTier_getWindowPoints, AnyTier_removePointNear, AnyTier_removePointsBetween, AnyTier_timeToHighIndex, AnyTier_timeToLowIndex, AnyTier_timeToNearestIndexInTimeWindow, RealTier_addPoint, RealTier_getMaximumValue, RealTier_getMinimumValue, RealTier_getValueAtTime};

editor! { structRealTierArea as RealTierArea : structFunctionArea => structFunctionArea, structDataGui ; {
    ymin: f64 = 0.0, ymax: f64 = 0.0, ycursor: f64 = 1.0,
    anchorTime: f64 = undefined, anchorY: f64 = 0.0,
    /// Solo mientras se pincha.
    anchorIsInFreePart: bool = false, anchorIsNearPoint: bool = false, draggingSelection: bool = false,
    dt: f64 = 0.0, dy: f64 = 0.0, firstSelected: i64 = 0, lastSelected: i64 = 0,
} }
impl structRealTierArea {
    /// También los PitchTier, DurationTier…, que son sus hijos.
    pub fn realTier(&self) -> Yo<RealTier> { self.data().hijo() }
    pub fn viewRealTierAsWorldByWorld(&self) {
        let g = self.graphics();
        Graphics_setViewport(g, self.left_pxlt(), self.right_pxlt(), self.bottom_pxlt(), self.top_pxlt());
        Graphics_setWindow(g, self.startWindow(), self.endWindow(), self.ymin, self.ymax);
    }
}
pub fn RealTierArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> RealTierArea { SoundArea_create_de(&cRealTierArea, structRealTierArea::default(), editable, optionalToCopy, boss) }
/// La segunda mitad de v_updateScaling, igual en RealTierArea y en sus hijas.
pub(crate) fn RealTierArea_ajusta(mut me: RealTierArea) {
    if me.realTier().si() && me.realTier().points.at.len() > 0 {
        let (a, b) = (me.v_minimumLegalY(), me.v_maximumLegalY());
        Melder_assert(!(b < a)); // vale con NaN
        let minimumValue = Melder_clipped(a, RealTier_getMinimumValue(&me.realTier()), b);
        let maximumValue = Melder_clipped(a, RealTier_getMaximumValue(&me.realTier()), b);
        Melder_clipRight!(me.ymin, minimumValue);
        Melder_clipLeft!(maximumValue, me.ymax);
    }
    if me.ycursor <= me.ymin || me.ycursor >= me.ymax { me.ycursor = 0.382 * me.ymin + 0.618 * me.ymax }
}
pub fn RealTierArea_addPointAt(mut me: RealTierArea, mut time: f64, mut desiredY: f64) -> R<()> {
    if isdefined(me.v_minimumLegalY()) && desiredY < me.v_minimumLegalY() {
        return throw(cat!("Cannot add a point below ", me.v_minimumLegalY(), me.v_rightTickUnits(), "."));
    }
    if isdefined(me.v_maximumLegalY()) && desiredY > me.v_maximumLegalY() {
        return throw(cat!("Cannot add a point above ", me.v_maximumLegalY(), me.v_rightTickUnits(), "."));
    }
    RealTier_addPoint(&mut *me.realTier(), time, desiredY)?;
    Ok(())
}
pub fn RealTierArea_removePoints(mut me: RealTierArea) {
    if me.startSelection() == me.endSelection() {
        AnyTier_removePointNear(&mut *me.realTier(), me.startSelection());
    } else {
        AnyTier_removePointsBetween(&mut *me.realTier(), me.startSelection(), me.endSelection());
    }
}
pub fn RealTierArea_addPointAtCursor(mut me: RealTierArea) -> R<()> {
    let cursorTime: f64 = 0.5 * (me.startSelection() + me.endSelection());
    RealTierArea_addPointAt(me, cursorTime, me.ycursor)?;
    Ok(())
}
fn RealTierArea_drawWhileDragging(mut me: RealTierArea) {
    Graphics_xorOn(me.graphics(), Melder_MAROON);
    for ipoint in me.firstSelected..=me.lastSelected {
        let point = me.realTier().points.at[ipoint as usize - 1].clone();
        let t: f64 = point.number + me.dt;
        let y: f64 = point.value + me.dy;
        if t >= me.startWindow() && t <= me.endWindow() { Graphics_circle_mm(me.graphics(), t, y, 3.0); }
    }
    if me.lastSelected == me.firstSelected {
        let point = me.realTier().points.at[me.firstSelected as usize - 1].clone();
        let t: f64 = point.number + me.dt;
        let y: f64 = point.value + me.dy;
        Graphics_line(me.graphics(), t, me.ymin, t, me.ymax - Graphics_dyMMtoWC(me.graphics(), 4.0));
        Graphics_setTextAlignment(me.graphics(), kGraphics_horizontalAlignment::CENTRE, Graphics_TOP);
        Graphics_text(me.graphics(), t, me.ymax, &cat!(Melder_fixed(t, 6)));
        Graphics_line(me.graphics(), me.startWindow(), y, me.endWindow(), y);
        Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_BOTTOM);
        Graphics_text(me.graphics(), me.startWindow(), y, &cat!(Melder_fixed(y, 6)));
    }
    Graphics_xorOff(me.graphics());
}
fn menu_cb_removePoints(mut me: RealTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    FunctionArea_save(me, "Remove point(s)");
    RealTierArea_removePoints(me);
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_addPointAtCursor(mut me: RealTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    FunctionArea_save(me, "Add point");
    RealTierArea_addPointAtCursor(me)?;
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_addPointAt(mut me: RealTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add point", None)? {
        cmd.REAL("time", "Time (s)", "0.0")?;
        cmd.REAL("desiredY", me.v_quantityText(), "0.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("time", 0.5 * (me.startSelection() + me.endSelection()));
        cmd.SET_REAL("desiredY", me.ycursor);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut time = v.real("time");
    let mut desiredY = v.real("desiredY");
    FunctionArea_save(me, "Add point");
    RealTierArea_addPointAt(me, time, desiredY)?;
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_setRange(mut me: RealTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM(&me.v_setRangeTitle(), None)? {
        cmd.REAL("ymin", me.v_minimumLabelText(), me.dS("dataFreeMinimum"))?;
        cmd.REAL("ymax", me.v_maximumLabelText(), me.dS("dataFreeMaximum"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("ymin", me.iR("dataFreeMinimum"));
        cmd.SET_REAL("ymax", me.iR("dataFreeMaximum"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut ymin = v.real("ymin");
    let mut ymax = v.real("ymax");
    me.setInstancePref("dataFreeMinimum", ymin);
    me.setInstancePref("dataFreeMaximum", ymax);
    me.v_updateScaling();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
pub struct claseRealTierArea; pub const cRealTierArea: claseRealTierArea = claseRealTierArea;
impl Clase for claseRealTierArea {
    fn nombre(&self) -> &'static str { "RealTierArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v_drawInside(&self, dg: DataGui) { let mut me: RealTierArea = dg.como();
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), me.ymin, me.ymax);
        Graphics_setColour(me.graphics(), Melder_RED);
        Graphics_line(me.graphics(), me.startWindow(), me.ycursor, me.endWindow(), me.ycursor);
        Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
        Graphics_text(me.graphics(), me.startWindow(), me.ycursor, &cat!(Melder_graphicalHalf(me.ycursor), me.v_rightTickUnits()));
        Graphics_setColour(me.graphics(), DataGuiColour_EDITABLE);
        Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
        Graphics_text(me.graphics(), me.endWindow(), me.ymax, &cat!(Melder_graphicalHalf(me.ymax), me.v_rightTickUnits()));
        Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
        Graphics_text(me.graphics(), me.endWindow(), me.ymin, &cat!(Melder_graphicalHalf(me.ymin), me.v_rightTickUnits()));
        let ifirstSelected: i64 = AnyTier_timeToHighIndex(&*me.realTier(), me.startSelection());
        let ilastSelected: i64 = AnyTier_timeToLowIndex(&*me.realTier(), me.endSelection());
        let imin: i64 = AnyTier_timeToHighIndex(&*me.realTier(), me.startWindow());
        let imax: i64 = AnyTier_timeToLowIndex(&*me.realTier(), me.endWindow());
        Graphics_setLineWidth(me.graphics(), 2.0);
        if me.realTier().points.at.len() as i64 == 0 {
            Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_HALF);
            Graphics_text(me.graphics(), 0.5 * (me.startWindow() + me.endWindow()), 0.5 * (me.ymin + me.ymax), "(no points)");
        } else if imax < imin {
            let yleft: f64 = RealTier_getValueAtTime(&me.realTier(), me.startWindow());
            let yright: f64 = RealTier_getValueAtTime(&me.realTier(), me.endWindow());
            Graphics_line(me.graphics(), me.startWindow(), yleft, me.endWindow(), yright);
        } else {
            for ipoint in imin..=imax {
                let point = me.realTier().points.at[ipoint as usize - 1].clone();
                let t: f64 = point.number;
                let y: f64 = point.value;
                if ipoint == 1 {
                    Graphics_line(me.graphics(), me.startWindow(), y, t, y);
                } else if ipoint == imin {
                    Graphics_line(me.graphics(), t, y, me.startWindow(), RealTier_getValueAtTime(&me.realTier(), me.startWindow()));
                }
                if ipoint == me.realTier().points.at.len() as i64 {
                    Graphics_line(me.graphics(), t, y, me.endWindow(), y);
                } else if ipoint == imax {
                    Graphics_line(me.graphics(), t, y, me.endWindow(), RealTier_getValueAtTime(&me.realTier(), me.endWindow()));
                } else {
                    let pointRight = me.realTier().points.at[(ipoint + 1) as usize - 1].clone();
                    Graphics_line(me.graphics(), t, y, pointRight.number, pointRight.value);
                }
            }
            for ipoint in imin..=imax {
                let point = me.realTier().points.at[ipoint as usize - 1].clone();
                let t: f64 = point.number;
                let y: f64 = point.value;
                let pointIsSelected: bool = (ipoint >= ifirstSelected && ipoint <= ilastSelected);
                Graphics_setColour(me.graphics(), DataGui_defaultForegroundColour(me, pointIsSelected));
                Graphics_fillCircle_mm(me.graphics(), t, y, 3.0);
            }
        }
        Graphics_setLineWidth(me.graphics(), 1.0);
        Graphics_setColour(me.graphics(), Melder_BLACK);
        if isdefined(me.anchorTime) { RealTierArea_drawWhileDragging(me); }
    }
    fn v_mouse(&self, dg: DataGui, event: &GuiDrawingArea_MouseEvent, x_world: f64, localY_fraction: f64) -> R<bool> { let mut me: RealTierArea = dg.como();
        if event.isClick() {
            me.anchorIsInFreePart = false;
            me.anchorIsNearPoint = false;
        }
        let y_world: f64 = (1.0 - localY_fraction) * me.ymin + localY_fraction * me.ymax;
        me.viewRealTierAsWorldByWorld();
        if event.isClick() {
            if isdefined(me.anchorTime) { return Ok(false); }
            let mut clickedPoint = None;
            let inearestPoint: i64 = AnyTier_timeToNearestIndexInTimeWindow(&*me.realTier(), x_world, me.startWindow(), me.endWindow());
            if inearestPoint != 0 {
                let nearestPoint = me.realTier().points.at[inearestPoint as usize - 1].clone();
                if Graphics_distanceWCtoMM(me.graphics(), x_world, y_world, nearestPoint.number, nearestPoint.value) < 1.5 { clickedPoint = Some(nearestPoint); }
            }
            let Some(clickedPoint) = clickedPoint else {
                me.anchorIsInFreePart = true;
                me.ycursor = y_world;
                return Ok(true);
            };
            me.anchorIsNearPoint = true;
            me.draggingSelection = event.shiftKeyPressed && clickedPoint.number >= me.startSelection() && clickedPoint.number <= me.endSelection();
            if me.draggingSelection {
                let (mut first, mut last) = (me.firstSelected, me.lastSelected);
                AnyTier_getWindowPoints(&*me.realTier(), me.startSelection(), me.endSelection(), &mut first, &mut last);
                (me.firstSelected, me.lastSelected) = (first, last);
            } else {
                me.lastSelected = inearestPoint;
                me.firstSelected = me.lastSelected;
            }
            me.anchorTime = x_world;
            me.anchorY = y_world;
            me.dt = 0.0;
            me.dy = 0.0;
            return Ok(FunctionEditor_UPDATE_NEEDED);
        } else if event.isDrag() || event.isDrop() {
            if me.anchorIsInFreePart {
                me.ycursor = y_world;
                return Ok(true);
            }
            Melder_assert(me.anchorIsNearPoint);
            me.dt = if event.optionKeyPressed { 0.0 } else { x_world - me.anchorTime };
            me.dy = if event.commandKeyPressed { 0.0 } else { y_world - me.anchorY };
            if event.isDrop() {
                me.anchorTime = undefined;
                let somethingHasMoved: bool = (me.dt != 0.0 || me.dy != 0.0);
                if somethingHasMoved {
                    if me.draggingSelection {
                        FunctionArea_save(me, "Drag points");
                    } else {
                        FunctionArea_save(me, "Drag point");
                    }
                    let leftNewTime: f64 = me.realTier().points.at[me.firstSelected as usize - 1].number + me.dt;
                    let rightNewTime: f64 = me.realTier().points.at[me.lastSelected as usize - 1].number + me.dt;
                    let offLeft: bool = (leftNewTime < me.tmin());
                    let offRight: bool = (rightNewTime > me.tmax());
                    let draggedPastLeftNeighbour: bool = (me.firstSelected > 1 && leftNewTime <= me.realTier().points.at[(me.firstSelected - 1) as usize - 1].number);
                    let draggedPastRightNeighbour: bool = (me.lastSelected < me.realTier().points.at.len() as i64 && rightNewTime >= me.realTier().points.at[(me.lastSelected + 1) as usize - 1].number);
                    if offLeft || offRight || draggedPastLeftNeighbour || draggedPastRightNeighbour {
                        Melder_beep();
                        return Ok(FunctionEditor_UPDATE_NEEDED);
                    }
                    for i in me.firstSelected..=me.lastSelected {
                        let mut tier = me.realTier();
                        let point = &mut tier.points.at[i as usize - 1];
                        point.number += me.dt;
                        let mut pointY: f64 = point.value;
                        pointY += me.dy;
                        Melder_clip!(me.v_minimumLegalY(), pointY, me.v_maximumLegalY());
                        point.value = pointY;
                    }
                    if me.draggingSelection { me.setSelection(me.startSelection() + me.dt, me.endSelection() + me.dt); }
                }
                if me.firstSelected == me.lastSelected {
                    let point = me.realTier().points.at[me.firstSelected as usize - 1].clone();
                    me.setSelection(point.number, point.number);
                    me.ycursor = point.value;
                } else {
                    me.ycursor += me.dy;
                    Melder_clip!(me.v_minimumLegalY(), me.ycursor, me.v_maximumLegalY());
                }
                FunctionArea_broadcastDataChanged(me);
            }
        }
        Ok(FunctionEditor_UPDATE_NEEDED)
    }
    fn v_createMenus(&self, dg: DataGui) { let mut me: RealTierArea = dg.como();
        cFunctionArea.v_createMenus(me.into());
        let mut menu = Editor_addMenu(me.functionEditor(), &me.v_menuTitle(), 0);
        FunctionAreaMenu_addCommand(menu, "-- view/realtier --", 0, None, me);
        FunctionAreaMenu_addCommand(menu, me.v_setRangeTitle(), 0, cb!(menu_cb_setRange), me);
        FunctionAreaMenu_addCommand(menu, "Add point at cursor", 'T' as u32, cb!(menu_cb_addPointAtCursor), me);
        FunctionAreaMenu_addCommand(menu, "Add point at...", 0, cb!(menu_cb_addPointAt), me);
        FunctionAreaMenu_addCommand(menu, "-- remove point --", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Remove point(s)", GuiMenu_COMMAND_EXTRA | 'T' as u32, cb!(menu_cb_removePoints), me);
    }
    fn v_computeAuxiliaryData(&self, dg: DataGui) { cFunctionArea.v_computeAuxiliaryData(dg); dg.v_updateScaling() }
    fn v_minimumLegalY(&self, _: DataGui) -> f64 { undefined }
    fn v_maximumLegalY(&self, _: DataGui) -> f64 { undefined }
    /// Calcula ymin, ymax y ycursor con los datos.
    fn v_updateScaling(&self, dg: DataGui) {
        let mut me: RealTierArea = dg.como();
        Melder_assert(isdefined(me.iR("dataFreeMinimum")));
        Melder_assert(isdefined(me.iR("dataFreeMaximum")));
        me.ymin = me.iR("dataFreeMinimum");
        me.ymax = me.iR("dataFreeMaximum");
        RealTierArea_ajusta(me);
    }
    fn v_rightTickUnits(&self, _: DataGui) -> &'static str { "" }
    fn v_menuTitle(&self, _: DataGui) -> &'static str { "RealTier" }
    fn v_quantityText(&self, _: DataGui) -> &'static str { "Y" }
    fn v_setRangeTitle(&self, _: DataGui) -> &'static str { "Set range..." }
    fn v_minimumLabelText(&self, _: DataGui) -> &'static str { "Minimum" }
    fn v_maximumLabelText(&self, _: DataGui) -> &'static str { "Maximum" }
}
