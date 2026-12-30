// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/PointArea.h y foned/PointArea.cpp: la zona de un PointProcess y sus medidas de jitter y shimmer.
//! Copyright (C) 1992-2011,2012,2015,2016,2018,2022,2023 Paul Boersma (PointArea.h), 1992-2024,2026 Paul Boersma (PointArea.cpp).
use crate::*;
use praat_ordenes::fon::{PointProcess_Sound_getShimmer_apq11, PointProcess_Sound_getShimmer_apq3, PointProcess_Sound_getShimmer_apq5, PointProcess_Sound_getShimmer_dda, PointProcess_Sound_getShimmer_local, PointProcess_Sound_getShimmer_local_dB, PointProcess_addPoint, PointProcess_getJitter_ddp, PointProcess_getJitter_local, PointProcess_getJitter_local_absolute, PointProcess_getJitter_ppq5, PointProcess_getJitter_rap, PointProcess_removePointNear, PointProcess_removePointsBetween};
use praat_objetos::clases::PointProcess;

editor! { structPointArea as PointArea : structFunctionArea => structFunctionArea, structDataGui ; { borrowedSoundArea: SoundArea = Yo::NULO } }
impl structPointArea {
    pub fn pointProcess(&self) -> Yo<PointProcess> { self.data().como() }
}
pub fn PointArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> PointArea { SoundArea_create_de(&cPointArea, structPointArea::default(), editable, optionalToCopy, boss) }
fn menu_cb_pulsesSettings(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Pulses settings", Some("Pulses settings..."))? {
        cmd.COMMENT("Settings that influence both jitter and shimmer:")?;
        cmd.POSITIVE("periodFloor", "Period floor (s)", me.dS("periodFloor"))?;
        cmd.POSITIVE("periodCeiling", "Period ceiling (s)", me.dS("periodCeiling"))?;
        cmd.POSITIVE("maximumPeriodFactor", "Maximum period factor", me.dS("maximumPeriodFactor"))?;
        cmd.COMMENT("A setting that influences shimmer only:")?;
        cmd.POSITIVE("maximumAmplitudeFactor", "Maximum amplitude factor", me.dS("maximumAmplitudeFactor"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("periodFloor", me.iR("periodFloor"));
        cmd.SET_REAL("periodCeiling", me.iR("periodCeiling"));
        cmd.SET_REAL("maximumPeriodFactor", me.iR("maximumPeriodFactor"));
        cmd.SET_REAL("maximumAmplitudeFactor", me.iR("maximumAmplitudeFactor"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let periodFloor = v.real("periodFloor");
    let periodCeiling = v.real("periodCeiling");
    let maximumPeriodFactor = v.real("maximumPeriodFactor");
    let maximumAmplitudeFactor = v.real("maximumAmplitudeFactor");
    if !(periodCeiling > periodFloor) { return throw("The period ceiling should be greater than the period floor.") }
    if !(maximumPeriodFactor > 1.0) { return throw("The maximmum period factor should be greater than 1.0.") }
    if !(maximumAmplitudeFactor > 1.0) { return throw("The maximmum amplitude factor should be greater than 1.0.") }
    me.setInstancePref("periodFloor", periodFloor);
    me.setInstancePref("periodCeiling", periodCeiling);
    me.setInstancePref("maximumPeriodFactor", maximumPeriodFactor);
    me.setInstancePref("maximumAmplitudeFactor", maximumAmplitudeFactor);
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getJitter_local(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure jitter, make a selection first.") }
    let result: f64 = PointProcess_getJitter_local(&me.pointProcess(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"));
    cmd.FOR_REAL(result, "");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getJitter_local_absolute(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure jitter, make a selection first.") }
    let result: f64 = PointProcess_getJitter_local_absolute(&me.pointProcess(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"));
    cmd.FOR_REAL(result, " seconds");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getJitter_rap(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure jitter, make a selection first.") }
    let result: f64 = PointProcess_getJitter_rap(&me.pointProcess(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"));
    cmd.FOR_REAL(result, "");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getJitter_ppq5(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure jitter, make a selection first.") }
    let result: f64 = PointProcess_getJitter_ppq5(&me.pointProcess(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"));
    cmd.FOR_REAL(result, "");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getJitter_ddp(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure jitter, make a selection first.") }
    let result: f64 = PointProcess_getJitter_ddp(&me.pointProcess(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"));
    cmd.FOR_REAL(result, "");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getShimmer_local(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure shimmer, make a selection first.") }
    let result: f64 = PointProcess_Sound_getShimmer_local(&me.pointProcess(), &me.borrowedSoundArea.sound(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"), me.iR("maximumAmplitudeFactor"))?;
    cmd.FOR_REAL(result, "");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getShimmer_local_dB(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure shimmer, make a selection first.") }
    let result: f64 = PointProcess_Sound_getShimmer_local_dB(&me.pointProcess(), &me.borrowedSoundArea.sound(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"), me.iR("maximumAmplitudeFactor"))?;
    cmd.FOR_REAL(result, " dB");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getShimmer_apq3(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure shimmer, make a selection first.") }
    let result: f64 = PointProcess_Sound_getShimmer_apq3(&me.pointProcess(), &me.borrowedSoundArea.sound(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"), me.iR("maximumAmplitudeFactor"))?;
    cmd.FOR_REAL(result, "");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getShimmer_apq5(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure shimmer, make a selection first.") }
    let result: f64 = PointProcess_Sound_getShimmer_apq5(&me.pointProcess(), &me.borrowedSoundArea.sound(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"), me.iR("maximumAmplitudeFactor"))?;
    cmd.FOR_REAL(result, "");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getShimmer_apq11(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure shimmer, make a selection first.") }
    let result: f64 = PointProcess_Sound_getShimmer_apq11(&me.pointProcess(), &me.borrowedSoundArea.sound(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"), me.iR("maximumAmplitudeFactor"))?;
    cmd.FOR_REAL(result, "");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getShimmer_dda(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !(me.startSelection() != me.endSelection()) { return throw("To measure shimmer, make a selection first.") }
    let result: f64 = PointProcess_Sound_getShimmer_dda(&me.pointProcess(), &me.borrowedSoundArea.sound(), me.startSelection(), me.endSelection(), me.iR("periodFloor"), me.iR("periodCeiling"), me.iR("maximumPeriodFactor"), me.iR("maximumAmplitudeFactor"))?;
    cmd.FOR_REAL(result, "");
    Ok(())
}
fn MODIFY_DATA__removePoints(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Editor_save(me.boss(), "Remove point(s)");
    if me.startSelection() == me.endSelection() {
        PointProcess_removePointNear(&mut *me.pointProcess(), me.startSelection());
    } else {
        PointProcess_removePointsBetween(&mut *me.pointProcess(), me.startSelection(), me.endSelection());
    }
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn MODIFY_DATA__addPointAtCursor(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Editor_save(me.boss(), "Add point");
    PointProcess_addPoint(&mut *me.pointProcess(), 0.5 * (me.startSelection() + me.endSelection()))?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn MODIFY_DATA__addPointAt(mut me: PointArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add point", None)? {
        cmd.REAL("position", "Position", "0.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("position", 0.5 * (me.startSelection() + me.endSelection()));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let position = v.real("position");
    Editor_save(me.boss(), "Add point");
    PointProcess_addPoint(&mut *me.pointProcess(), position)?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
pub struct clasePointArea; pub const cPointArea: clasePointArea = clasePointArea;
impl Clase for clasePointArea {
    fn nombre(&self) -> &'static str { "PointArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v_drawInside(&self, dg: DataGui) { let mut me: PointArea = dg.como();
        Graphics_setColour(me.graphics(), if me.editable() { DataGuiColour_EDITABLE } else { Melder_SILVER });
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), -1.0, 1.0);
        Graphics_setLineWidth(me.graphics(), 2.0);
        for i in 1..=me.pointProcess().nt {
            let t: f64 = me.pointProcess().t[i as usize - 1];
            if t >= me.startWindow() && t <= me.endWindow() { Graphics_line(me.graphics(), t, -0.9, t, 0.9); }
        }
        Graphics_setColour(me.graphics(), Melder_BLACK);
        Graphics_setLineWidth(me.graphics(), 1.0);
    }
    fn v_createMenus(&self, dg: DataGui) { let mut me: PointArea = dg.como();
        cFunctionArea.v_createMenus(me.into());
        let mut menu = Editor_addMenu(me.functionEditor(), "Pulses", 0);
        FunctionAreaMenu_addCommand(menu, "- Pulses settings:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Pulses settings...", 0, cb!(menu_cb_pulsesSettings), me);
        FunctionAreaMenu_addCommand(menu, "- Modify pulses:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Add point at cursor", 'P' as u32, cb!(MODIFY_DATA__addPointAtCursor), me);
        FunctionAreaMenu_addCommand(menu, "Add point at...", 0, cb!(MODIFY_DATA__addPointAt), me);
        FunctionAreaMenu_addCommand(menu, "-- remove point --", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Remove point(s)", GuiMenu_COMMAND_EXTRA | 'P' as u32, cb!(MODIFY_DATA__removePoints), me);
        FunctionAreaMenu_addCommand(menu, "- Query selected pulses:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Get jitter (local)", 0, cb!(QUERY_DATA_FOR_REAL__getJitter_local), me);
        FunctionAreaMenu_addCommand(menu, "Get jitter (local, absolute)", 0, cb!(QUERY_DATA_FOR_REAL__getJitter_local_absolute), me);
        FunctionAreaMenu_addCommand(menu, "Get jitter (rap)", 0, cb!(QUERY_DATA_FOR_REAL__getJitter_rap), me);
        FunctionAreaMenu_addCommand(menu, "Get jitter (ppq5)", 0, cb!(QUERY_DATA_FOR_REAL__getJitter_ppq5), me);
        FunctionAreaMenu_addCommand(menu, "Get jitter (ddp)", 0, cb!(QUERY_DATA_FOR_REAL__getJitter_ddp), me);
        if me.borrowedSoundArea.si() {
            FunctionAreaMenu_addCommand(menu, "- Query selected pulses and sound:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Get shimmer (local)", 0, cb!(QUERY_DATA_FOR_REAL__getShimmer_local), me);
            FunctionAreaMenu_addCommand(menu, "Get shimmer (local, dB)", 0, cb!(QUERY_DATA_FOR_REAL__getShimmer_local_dB), me);
            FunctionAreaMenu_addCommand(menu, "Get shimmer (apq3)", 0, cb!(QUERY_DATA_FOR_REAL__getShimmer_apq3), me);
            FunctionAreaMenu_addCommand(menu, "Get shimmer (apq5)", 0, cb!(QUERY_DATA_FOR_REAL__getShimmer_apq5), me);
            FunctionAreaMenu_addCommand(menu, "Get shimmer (apq11)", 0, cb!(QUERY_DATA_FOR_REAL__getShimmer_apq11), me);
            FunctionAreaMenu_addCommand(menu, "Get shimmer (dda)", 0, cb!(QUERY_DATA_FOR_REAL__getShimmer_dda), me);
        }
    }
}
