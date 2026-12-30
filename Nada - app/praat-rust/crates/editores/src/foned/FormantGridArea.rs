// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/FormantGridArea.h y foned/FormantGridArea.cpp: la zona de un FormantGrid: un formante, o su ancho de banda, se edita y los demás se ven detrás.
//! Copyright (C) 2008-2018,2020,2022 Paul Boersma & David Weenink (FormantGridArea.h), 2008-2022,2024,2026 Paul Boersma & David Weenink (FormantGridArea.cpp).
use crate::*;
use praat_ordenes::fon::{AnyTier_timeToHighIndex, AnyTier_timeToLowIndex, RealTier_getValueAtTime};
use praat_objetos::clases::FormantGrid;
use praat_ordenes::fon::{FormantGrid_to_Sound, Vector_scale};

editor! { structFormantGridArea as FormantGridArea : structRealTierArea => structRealTierArea, structFunctionArea, structDataGui ; {
    /// Lo que edita RealTierArea es un formante; el FormantGrid entero está aquí.
    _formantGrid: Yo<FormantGrid> = Yo::NULO, editingBandwidths: bool = false, selectedFormant: i64 = 1, d_bandwidthsToggle: GuiMenuItem = nulo(),
} }
impl structFormantGridArea {
    pub fn formantGrid(&self) -> Yo<FormantGrid> { self._formantGrid }
}
pub fn FormantGridArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> FormantGridArea { SoundArea_create_de(&cFormantGridArea, structFormantGridArea::default(), editable, optionalToCopy, boss) }
fn menu_cb_removePoints(mut me: FormantGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    FunctionArea_save(me, "Remove point(s)");
    RealTierArea_removePoints(me.into());
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_addPointAtCursor(mut me: FormantGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    FunctionArea_save(me, "Add point");
    RealTierArea_addPointAtCursor(me.into())?;
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_addPointAt(mut me: FormantGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add point", None)? {
        cmd.REAL("time", "Time (s)", "0.0")?;
        cmd.POSITIVE("frequency", "Frequency (Hz)", "200.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("time", 0.5 * (me.startSelection() + me.endSelection()));
        cmd.SET_REAL("frequency", me.ycursor);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let time = v.real("time");
    let frequency = v.real("frequency");
    Editor_save(me.boss(), "Add point");
    RealTierArea_addPointAt(me.into(), time, frequency)?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_setFormantRange(mut me: FormantGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Set formant range", None)? {
        cmd.REAL("minimumFormant", "Minimum formant (Hz)", me.dS("formantFloor"))?;
        cmd.REAL("maximumFormant", "Maximum formant (Hz)", me.dS("formantCeiling"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("minimumFormant", me.iR("formantFloor"));
        cmd.SET_REAL("maximumFormant", me.iR("formantCeiling"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let minimumFormant = v.real("minimumFormant");
    let maximumFormant = v.real("maximumFormant");
    me.setInstancePref("formantFloor", minimumFormant);
    me.setInstancePref("formantCeiling", maximumFormant);
    me.v_updateScaling();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_setBandwidthRange(mut me: FormantGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Set bandwidth range", None)? {
        cmd.REAL("minimumBandwidth", "Minimum bandwidth (Hz)", me.dS("bandwidthFloor"))?;
        cmd.REAL("maximumBandwidth", "Maximum bandwidth (Hz)", me.dS("bandwidthCeiling"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("minimumBandwidth", me.iR("bandwidthFloor"));
        cmd.SET_REAL("maximumBandwidth", me.iR("bandwidthCeiling"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let minimumBandwidth = v.real("minimumBandwidth");
    let maximumBandwidth = v.real("maximumBandwidth");
    me.setInstancePref("bandwidthFloor", minimumBandwidth);
    me.setInstancePref("bandwidthCeiling", maximumBandwidth);
    me.v_updateScaling();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_showBandwidths(mut me: FormantGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    me.editingBandwidths = !me.editingBandwidths;
    GuiMenuItem_check(me.d_bandwidthsToggle, me.editingBandwidths);
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn selectFormantOrBandwidth(mut me: FormantGridArea, mut iformant: i64) -> R<()> {
    let numberOfFormants: i64 = me.formantGrid().formants.at.len() as i64;
    if iformant > numberOfFormants {
        return throw(cat!("Cannot select formant ", iformant, ", because the FormantGrid has only ", numberOfFormants, " formants."));
    }
    me.selectedFormant = iformant;
    Editor_dataChanged(me.boss(), me.boss());
    Ok(())
}
fn menu_cb_selectFirst(me: FormantGridArea, _: EditorCommand, _: Envio) -> R<()> { selectFormantOrBandwidth(me, 1) }
fn menu_cb_selectSecond(me: FormantGridArea, _: EditorCommand, _: Envio) -> R<()> { selectFormantOrBandwidth(me, 2) }
fn menu_cb_selectThird(me: FormantGridArea, _: EditorCommand, _: Envio) -> R<()> { selectFormantOrBandwidth(me, 3) }
fn menu_cb_selectFourth(me: FormantGridArea, _: EditorCommand, _: Envio) -> R<()> { selectFormantOrBandwidth(me, 4) }
fn menu_cb_selectFifth(me: FormantGridArea, _: EditorCommand, _: Envio) -> R<()> { selectFormantOrBandwidth(me, 5) }
fn menu_cb_selectSixth(me: FormantGridArea, _: EditorCommand, _: Envio) -> R<()> { selectFormantOrBandwidth(me, 6) }
fn menu_cb_selectSeventh(me: FormantGridArea, _: EditorCommand, _: Envio) -> R<()> { selectFormantOrBandwidth(me, 7) }
fn menu_cb_selectEighth(me: FormantGridArea, _: EditorCommand, _: Envio) -> R<()> { selectFormantOrBandwidth(me, 8) }
fn menu_cb_selectNinth(me: FormantGridArea, _: EditorCommand, _: Envio) -> R<()> { selectFormantOrBandwidth(me, 9) }
fn menu_cb_selectFormantOrBandwidth(mut me: FormantGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Select formant or bandwidth", None)? {
        cmd.NATURAL("formantNumber", "Formant number", "1")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_INTEGER("formantNumber", me.selectedFormant);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let formantNumber = v.entero("formantNumber");
    selectFormantOrBandwidth(me, formantNumber)?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_pitchSettings(mut me: FormantGridArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Source pitch settings", None)? {
        cmd.COMMENT("These settings apply to the pitch curve")?;
        cmd.COMMENT("that you hear when playing the FormantGrid.")?;
        cmd.REAL("startTime", "Start time", me.dS("source_pitch_tStart"))?;
        cmd.POSITIVE("startPitch", "Start pitch (Hz)", me.dS("source_pitch_f0Start"))?;
        cmd.REAL("midTime", "Mid time", me.dS("source_pitch_tMid"))?;
        cmd.POSITIVE("midPitch", "Mid pitch (Hz)", me.dS("source_pitch_f0Mid"))?;
        cmd.REAL("endTime", "End time", me.dS("source_pitch_tEnd"))?;
        cmd.POSITIVE("endPitch", "End pitch (Hz)", me.dS("source_pitch_f0End"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("startTime", me.iR("source_pitch_tStart"));
        cmd.SET_REAL("startPitch", me.iR("source_pitch_f0Start"));
        cmd.SET_REAL("midTime", me.iR("source_pitch_tMid"));
        cmd.SET_REAL("midPitch", me.iR("source_pitch_f0Mid"));
        cmd.SET_REAL("endTime", me.iR("source_pitch_tEnd"));
        cmd.SET_REAL("endPitch", me.iR("source_pitch_f0End"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let startTime = v.real("startTime");
    let startPitch = v.real("startPitch");
    let midTime = v.real("midTime");
    let midPitch = v.real("midPitch");
    let endTime = v.real("endTime");
    let endPitch = v.real("endPitch");
    me.setInstancePref("source_pitch_tStart", startTime);
    me.setInstancePref("source_pitch_f0Start", startPitch);
    me.setInstancePref("source_pitch_tMid", midTime);
    me.setInstancePref("source_pitch_f0Mid", midPitch);
    me.setInstancePref("source_pitch_tEnd", endTime);
    me.setInstancePref("source_pitch_f0End", endPitch);
    Ok(())
}
pub fn FormantGridArea_playPart(me: FormantGridArea, startTime: f64, endTime: f64, playCallback: Option<Aviso>) -> R<()> {
    // FormantGrid_playPart, de fon/FormantGrid.cpp
    let mut sound = FormantGrid_to_Sound(&me.formantGrid(), me.iR("play_samplingFrequency"), me.iR("source_pitch_tStart"), me.iR("source_pitch_f0Start"), me.iR("source_pitch_tMid"), me.iR("source_pitch_f0Mid"), me.iR("source_pitch_tEnd"), me.iR("source_pitch_f0End"), me.iR("source_phonation_adaptFactor"), me.iR("source_phonation_maximumPeriod"), me.iR("source_phonation_openPhase"), me.iR("source_phonation_collisionPhase"), me.iR("source_phonation_power1"), me.iR("source_phonation_power2"))?;
    Vector_scale(&mut sound, 0.99);
    Sound_playPart(&sound, startTime, endTime, playCallback);
    Ok(())
}
pub struct claseFormantGridArea; pub const cFormantGridArea: claseFormantGridArea = claseFormantGridArea;
impl Clase for claseFormantGridArea {
    fn nombre(&self) -> &'static str { "FormantGridArea" }
    fn madre(&self) -> &'static dyn Clase { &cRealTierArea }
    fn v_drawInside(&self, dg: DataGui) { let mut me: FormantGridArea = dg.como();
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), me.ymin, me.ymax);
        Graphics_setColour(me.graphics(), Melder_RED);
        Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
        Graphics_setLineWidth(me.graphics(), 1.0);
        Graphics_setColour(me.graphics(), Melder_GREY);
        let grid = me.formantGrid();
        let tiers = if me.editingBandwidths { &grid.bandwidths } else { &grid.formants };
        for iformant in 1..=me.formantGrid().formants.at.len() as i64 {
            if iformant != me.selectedFormant {
                let tier = &tiers.at[iformant as usize - 1];
                let imin: i64 = AnyTier_timeToHighIndex(tier, me.startWindow());
                let imax: i64 = AnyTier_timeToLowIndex(tier, me.endWindow());
                let n: i64 = tier.points.at.len() as i64;
                if n == 0 {
                } else if imax < imin {
                    let yleft: f64 = RealTier_getValueAtTime(&tier, me.startWindow());
                    let yright: f64 = RealTier_getValueAtTime(&tier, me.endWindow());
                    Graphics_line(me.graphics(), me.startWindow(), yleft, me.endWindow(), yright);
                } else {
                    for i in imin..=imax {
                        let point = &tier.points.at[i as usize - 1];
                        let t: f64 = point.number;
                        let y: f64 = point.value;
                        Graphics_fillCircle_mm(me.graphics(), t, y, 2.0);
                        if i == 1 {
                            Graphics_line(me.graphics(), me.startWindow(), y, t, y);
                        } else if i == imin {
                            Graphics_line(me.graphics(), t, y, me.startWindow(), RealTier_getValueAtTime(&tier, me.startWindow()));
                        }
                        if i == n {
                            Graphics_line(me.graphics(), t, y, me.endWindow(), y);
                        } else if i == imax {
                            Graphics_line(me.graphics(), t, y, me.endWindow(), RealTier_getValueAtTime(&tier, me.endWindow()));
                        } else {
                            let pointRight = &tier.points.at[(i + 1) as usize - 1];
                            Graphics_line(me.graphics(), t, y, pointRight.number, pointRight.value);
                        }
                    }
                }
            }
        }
        cRealTierArea.v_drawInside(dg);
    }
    fn v_createMenus(&self, dg: DataGui) { let mut me: FormantGridArea = dg.como();
        let mut menu = Editor_addMenu(me.functionEditor(), "Formant", 0);
        me.d_bandwidthsToggle = FunctionAreaMenu_addCommand(menu, "Show bandwidths", GuiMenu_CHECKBUTTON, cb!(menu_cb_showBandwidths), me);
        FunctionAreaMenu_addCommand(menu, "Set formant range...", 0, cb!(menu_cb_setFormantRange), me);
        FunctionAreaMenu_addCommand(menu, "Set bandwidth range...", 0, cb!(menu_cb_setBandwidthRange), me);
        FunctionAreaMenu_addCommand(menu, "-- select formant --", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Select first", '1' as u32, cb!(menu_cb_selectFirst), me);
        FunctionAreaMenu_addCommand(menu, "Select second", '2' as u32, cb!(menu_cb_selectSecond), me);
        FunctionAreaMenu_addCommand(menu, "Select third", '3' as u32, cb!(menu_cb_selectThird), me);
        FunctionAreaMenu_addCommand(menu, "Select fourth", '4' as u32, cb!(menu_cb_selectFourth), me);
        FunctionAreaMenu_addCommand(menu, "Select fifth", '5' as u32, cb!(menu_cb_selectFifth), me);
        FunctionAreaMenu_addCommand(menu, "Select sixth", '6' as u32, cb!(menu_cb_selectSixth), me);
        FunctionAreaMenu_addCommand(menu, "Select seventh", '7' as u32, cb!(menu_cb_selectSeventh), me);
        FunctionAreaMenu_addCommand(menu, "Select eighth", '8' as u32, cb!(menu_cb_selectEighth), me);
        FunctionAreaMenu_addCommand(menu, "Select ninth", '9' as u32, cb!(menu_cb_selectNinth), me);
        FunctionAreaMenu_addCommand(menu, "Select formant or bandwidth...", 0, cb!(menu_cb_selectFormantOrBandwidth), me);
        menu = Editor_addMenu(me.functionEditor(), "Point", 0);
        FunctionAreaMenu_addCommand(menu, "Add point at cursor", 'T' as u32, cb!(menu_cb_addPointAtCursor), me);
        FunctionAreaMenu_addCommand(menu, "Add point at...", 0, cb!(menu_cb_addPointAt), me);
        FunctionAreaMenu_addCommand(menu, "-- remove point --", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Remove point(s)", GuiMenu_COMMAND_EXTRA | 'T' as u32, cb!(menu_cb_removePoints), me);
        if me.v_hasSourceMenu() {
            menu = Editor_addMenu(me.functionEditor(), "Source", 0);
            FunctionAreaMenu_addCommand(menu, "Pitch settings...", 0, cb!(menu_cb_pitchSettings), me);
        }
    }
    fn v_updateScaling(&self, dg: DataGui) {
        let mut me: FormantGridArea = dg.como();
        let (floor, ceiling) = if me.editingBandwidths { ("bandwidthFloor", "bandwidthCeiling") } else { ("formantFloor", "formantCeiling") };
        Melder_assert(isdefined(me.iR(floor)));
        Melder_assert(isdefined(me.iR(ceiling)));
        me.ymin = me.iR(floor);
        me.ymax = me.iR(ceiling);
        RealTierArea_ajusta(me.into());
    }
    fn v_menuTitle(&self, _: DataGui) -> &'static str { "FormantGrid" }
    fn v_minimumLegalY(&self, _: DataGui) -> f64 { 0.0 }
    fn v_rightTickUnits(&self, _: DataGui) -> &'static str { " Hz" }
    fn v_hasSourceMenu(&self, _: DataGui) -> bool { true }
}
