// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/ManipulationEditor.h y foned/ManipulationEditor.cpp: la ventana de un Manipulation: sonido y pulsos, tono y duración.
//! Copyright (C) 1992-2005,2007,2009-2013,2015,2016,2018,2020-2023 Paul Boersma (ManipulationEditor.h), 1992-2024,2026 Paul Boersma (ManipulationEditor.cpp).
use crate::*;
use praat_ordenes::fon::{AnyTier_removePointNear, AnyTier_removePointsBetween, Manipulation_to_Sound, PitchTier_multiplyFrequencies, PitchTier_shiftFrequencies, PitchTier_stylize, PointProcess_addPoint, PointProcess_getLowIndex, PointProcess_removePointNear, PointProcess_removePointsBetween, RealTier_addPoint, RealTier_interpolateQuadratically, Manipulation_OVERLAPADD, Manipulation_PITCH, Manipulation_PITCH_HUM, Manipulation_PITCH_LPC, Manipulation_PULSES, Manipulation_PULSES_HUM, Manipulation_PULSES_LPC, Manipulation_PULSES_PITCH, Manipulation_PULSES_PITCH_HUM};
use praat_ordenes::fon::{DurationTier_create, RealTier_getValueAtTime, Sampled_xToHighIndex, Sampled_xToLowIndex};
use praat_ordenes::comun::p;
use praat_objetos::clases::{DurationTier, Manipulation, PitchTier, PointProcess};

editor! { structManipulationSoundArea as ManipulationSoundArea : structSoundArea => structSoundArea, structFunctionArea, structDataGui ; {} }
pub fn ManipulationSoundArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> ManipulationSoundArea { SoundArea_create_de(&cManipulationSoundArea, structManipulationSoundArea::default(), editable, optionalToCopy, boss) }
editor! { structManipulationPulsesArea as ManipulationPulsesArea : structPointArea => structPointArea, structFunctionArea, structDataGui ; {} }
pub fn ManipulationPulsesArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> ManipulationPulsesArea { SoundArea_create_de(&cManipulationPulsesArea, structManipulationPulsesArea::default(), editable, optionalToCopy, boss) }
editor! { structManipulationPitchTierArea as ManipulationPitchTierArea : structPitchTierArea => structPitchTierArea, structRealTierArea, structFunctionArea, structDataGui ; { borrowedPulsesArea: ManipulationPulsesArea = Yo::NULO } }
pub fn ManipulationPitchTierArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> ManipulationPitchTierArea { SoundArea_create_de(&cManipulationPitchTierArea, structManipulationPitchTierArea::default(), editable, optionalToCopy, boss) }
editor! { structManipulationDurationTierArea as ManipulationDurationTierArea : structDurationTierArea => structDurationTierArea, structRealTierArea, structFunctionArea, structDataGui ; {} }
pub fn ManipulationDurationTierArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> ManipulationDurationTierArea { SoundArea_create_de(&cManipulationDurationTierArea, structManipulationDurationTierArea::default(), editable, optionalToCopy, boss) }
editor! { structManipulationEditor as ManipulationEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {
    synthesisMethod: i64 = 0, synthPulsesButton: GuiMenuItem = nulo(), synthPulsesHumButton: GuiMenuItem = nulo(), synthPulsesLpcButton: GuiMenuItem = nulo(), synthPitchButton: GuiMenuItem = nulo(), synthPitchHumButton: GuiMenuItem = nulo(), synthPulsesPitchButton: GuiMenuItem = nulo(), synthPulsesPitchHumButton: GuiMenuItem = nulo(), synthOverlapAddButton: GuiMenuItem = nulo(), synthPitchLpcButton: GuiMenuItem = nulo(),
} }
impl structManipulationPulsesArea { pub fn pulses(&self) -> Yo<PointProcess> { self.data().como() } }
impl structManipulationPitchTierArea { pub fn pitch(&self) -> Yo<PitchTier> { self.data().como() } }
impl structManipulationDurationTierArea { pub fn duration(&self) -> Yo<DurationTier> { self.data().como() } }
impl structManipulationEditor {
    pub fn soundArea(&self) -> ManipulationSoundArea { self.functionAreas[1].como() }
    pub fn pitchTierArea(&self) -> ManipulationPitchTierArea { self.functionAreas[2].como() }
    pub fn durationTierArea(&self) -> ManipulationDurationTierArea { self.functionAreas[3].como() }
    pub fn pulsesArea(&self) -> ManipulationPulsesArea { self.functionAreas[4].como() }
    pub fn manipulation(&self) -> Yo<Manipulation> { self.data().como() }
}
fn menu_cb_removePulses(mut me: ManipulationPulsesArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Editor_save(me.boss(), "Remove pulse(s)");
    if me.startSelection() == me.endSelection() {
        PointProcess_removePointNear(&mut *me.pulses(), me.startSelection());
    } else {
        PointProcess_removePointsBetween(&mut *me.pulses(), me.startSelection(), me.endSelection());
    }
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_addPulseAtCursor(mut me: ManipulationPulsesArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Editor_save(me.boss(), "Add pulse");
    PointProcess_addPoint(&mut *me.pulses(), 0.5 * (me.startSelection() + me.endSelection()))?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_addPulseAt(mut me: ManipulationPulsesArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add pulse", None)? {
        cmd.REAL("position", "Position (s)", "0.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("position", 0.5 * (me.startSelection() + me.endSelection()));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let position = v.real("position");
    Editor_save(me.boss(), "Add pulse");
    PointProcess_addPoint(&mut *me.pulses(), position)?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_removePitchPoints(mut me: ManipulationPitchTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.pitch().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Remove pitch point(s)");
    if me.startSelection() == me.endSelection() {
        AnyTier_removePointNear(&mut *me.pitch(), me.startSelection());
    } else {
        AnyTier_removePointsBetween(&mut *me.pitch(), me.startSelection(), me.endSelection());
    }
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_addPitchPointAtCursor(mut me: ManipulationPitchTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.pitch().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Add pitch point");
    RealTier_addPoint(&mut *me.pitch(), 0.5 * (me.startSelection() + me.endSelection()), me.ycursor)?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_addPitchPointAtSlice(mut me: ManipulationPitchTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.borrowedPulsesArea.nulo() || me.borrowedPulsesArea.pulses().nulo() { return throw("There are no pulses."); }
    if me.pitch().nulo() { return Ok(()); }
    let ileft: i64 = PointProcess_getLowIndex(&me.borrowedPulsesArea.pulses(), 0.5 * (me.startSelection() + me.endSelection()));
    let iright: i64 = ileft + 1;
    let nt: i64 = me.borrowedPulsesArea.pulses().nt;
    let pulses = me.borrowedPulsesArea.pulses();
    let t = &pulses.t;
    let mut desiredY: f64 = me.ycursor;
    Editor_save(me.boss(), "Add pitch point");
    if nt <= 1 {
    } else if ileft <= 0 {
        let mut tright: f64 = t[1] - t[0];
        if tright > 0.0 && tright <= 0.02 { desiredY = 1.0 / tright; }
    } else if iright > nt {
        let mut tleft: f64 = t[nt as usize - 1] - t[(nt - 1) as usize - 1];
        if tleft > 0.0 && tleft <= 0.02 { desiredY = 1.0 / tleft; }
    } else {
        let mut tmid: f64 = t[iright as usize - 1] - t[ileft as usize - 1];
        let mut tleft: f64 = 0.0;
        let mut tright: f64 = 0.0;
        if ileft > 1 { tleft = t[ileft as usize - 1] - t[(ileft - 1) as usize - 1]; }
        if iright < nt { tright = t[(iright + 1) as usize - 1] - t[iright as usize - 1]; }
        if tleft > 0.02 { tleft = 0.0; }
        if tmid > 0.02 { tmid = 0.0; }
        if tright > 0.02 { tright = 0.0; }
        Melder_sort!(tleft, tmid);
        Melder_sort!(tleft, tright);
        Melder_sort!(tmid, tright);
        if tleft != 0.0 {
            desiredY = 1.0 / tmid;
        } else if tmid != 0.0 {
            desiredY = 2.0 / (tmid + tright);
        } else if tright != 0.0 { desiredY = 1.0 / tright; }
    }
    RealTierArea_addPointAt(me.into(), 0.5 * (me.startSelection() + me.endSelection()), desiredY)?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_addPitchPointAt(mut me: ManipulationPitchTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add pitch point", None)? {
        cmd.REAL("time", "Time (s)", "0.0")?;
        cmd.REAL("frequency", "Frequency (Hz or st)", "100.0")?;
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
    if me.pitch().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Add pitch point");
    RealTierArea_addPointAt(me.into(), time, frequency)?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_stylizePitch(mut me: ManipulationPitchTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Stylize pitch", Some("PitchTier: Stylize..."))? {
        cmd.REAL("frequencyResolution", "Frequency resolution", me.dS("pitch_stylize_frequencyResolution"))?;
        cmd.CHOICE("units", "Units", me.dB("pitch_stylize_useSemitones") as i64 + 1)?;
        cmd.OPTION("Hertz");
        cmd.OPTION("semitones");
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("frequencyResolution", me.iR("pitch_stylize_frequencyResolution"));
        cmd.SET_OPTION("units", me.iB("pitch_stylize_useSemitones") as i32 + 1);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let frequencyResolution = v.real("frequencyResolution");
    let units = v.opcion("units");
    if me.pitch().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Stylize pitch");
    me.setInstancePref("pitch_stylize_frequencyResolution", frequencyResolution);
    me.setInstancePref("pitch_stylize_useSemitones", units - 1 != 0);
    PitchTier_stylize(&mut *me.pitch(), frequencyResolution, me.iB("pitch_stylize_useSemitones"));
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_stylizePitch_2st(mut me: ManipulationPitchTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.pitch().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Stylize pitch");
    PitchTier_stylize(&mut *me.pitch(), 2.0, true);
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_interpolateQuadratically(mut me: ManipulationPitchTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Interpolate quadratically", None)? {
        cmd.NATURAL("numberOfPointsPerParabola", "Number of points per parabola", me.dS("pitch_interpolateQuadratically_numberOfPointsPerParabola"))?;
        cmd.CHOICE("units", "Units", me.dB("pitch_stylize_useSemitones") as i64 + 1)?;
        cmd.OPTION("Hertz");
        cmd.OPTION("semitones");
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_INTEGER("numberOfPointsPerParabola", me.iI("pitch_interpolateQuadratically_numberOfPointsPerParabola"));
        cmd.SET_OPTION("units", me.iB("pitch_stylize_useSemitones") as i32 + 1);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let numberOfPointsPerParabola = v.entero("numberOfPointsPerParabola");
    let units = v.opcion("units");
    if me.pitch().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Interpolate quadratically");
    me.setInstancePref("pitch_interpolateQuadratically_numberOfPointsPerParabola", numberOfPointsPerParabola);
    me.setInstancePref("pitch_stylize_useSemitones", units - 1 != 0);
    RealTier_interpolateQuadratically(&mut *me.pitch(), numberOfPointsPerParabola, me.iB("pitch_stylize_useSemitones"))?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_shiftPitchFrequencies(mut me: ManipulationPitchTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Shift pitch frequencies", None)? {
        cmd.REAL("frequencyShift", "Frequency shift", "-20.0")?;
        cmd.OPTIONMENU("unit_i", "Unit", 1)?;
        cmd.OPTION("Hertz");
        cmd.OPTION("mel");
        cmd.OPTION("logHertz");
        cmd.OPTION("semitones");
        cmd.OPTION("ERB");
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let frequencyShift = v.real("frequencyShift");
    let unit_i = v.opcion("unit_i");
    let mut unit = if unit_i == 1 { kPitch_unit::HERTZ } else if unit_i == 2 { kPitch_unit::MEL } else if unit_i == 3 { kPitch_unit::LOG_HERTZ } else if unit_i == 4 { kPitch_unit::SEMITONES_1 } else { kPitch_unit::ERB };
    if me.pitch().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Shift pitch frequencies");
    let r = (|| -> R<()> {
        PitchTier_shiftFrequencies(&mut *me.pitch(), me.startSelection(), me.endSelection(), frequencyShift, ek::kPitch_unit(unit))?;
        Editor_broadcastDataChanged(me.boss());
        Ok(())
    })();
    if let Err(e) = r {
        Editor_broadcastDataChanged(me.boss()); // the data might have partially changed
        return Err(e);
    }
    Ok(())
}
fn menu_cb_multiplyPitchFrequencies(mut me: ManipulationPitchTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Multiply pitch frequencies", None)? {
        cmd.POSITIVE("factor", "Factor", "1.2")?;
        cmd.COMMENT("The multiplication is always done in hertz.")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let factor = v.real("factor");
    if me.pitch().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Multiply pitch frequencies");
    PitchTier_multiplyFrequencies(&mut *me.pitch(), me.startSelection(), me.endSelection(), factor);
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_setPitchRange(mut me: ManipulationPitchTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Set pitch range", None)? {
        cmd.REAL("dataFreeMinimum", "Data-free minimum (Hz)", me.dS("dataFreeMinimum"))?;
        cmd.REAL("dataFreeMaximum", "Data-free maximum (Hz)", me.dS("dataFreeMaximum"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("dataFreeMinimum", me.iR("dataFreeMinimum"));
        cmd.SET_REAL("dataFreeMaximum", me.iR("dataFreeMaximum"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let dataFreeMinimum = v.real("dataFreeMinimum");
    let dataFreeMaximum = v.real("dataFreeMaximum");
    me.setInstancePref("dataFreeMinimum", dataFreeMinimum);
    me.setInstancePref("dataFreeMaximum", dataFreeMaximum);
    me.v_updateScaling();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_setDurationRange(mut me: ManipulationDurationTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Set duration range", None)? {
        cmd.REAL("dataFreeMinimum", "Data-free minimum", me.dS("dataFreeMinimum"))?;
        cmd.REAL("dataFreeMaximum", "Data-free maximum", me.dS("dataFreeMaximum"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("dataFreeMinimum", me.iR("dataFreeMinimum"));
        cmd.SET_REAL("dataFreeMaximum", me.iR("dataFreeMaximum"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let dataFreeMinimum = v.real("dataFreeMinimum");
    let dataFreeMaximum = v.real("dataFreeMaximum");
    if dataFreeMinimum > 1.0 { return throw("Minimum relative duration should not be greater than 1."); }
    if dataFreeMaximum < 1.0 { return throw("Maximum relative duration should not be less than 1."); }
    if dataFreeMinimum >= dataFreeMaximum { return throw("Maximum relative duration should be greater than minimum."); }
    me.setInstancePref("dataFreeMinimum", dataFreeMinimum);
    me.setInstancePref("dataFreeMaximum", dataFreeMaximum);
    me.v_updateScaling();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_removeDurationPoints(mut me: ManipulationDurationTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.duration().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Remove duration point(s)");
    if me.startSelection() == me.endSelection() {
        AnyTier_removePointNear(&mut *me.duration(), 0.5 * (me.startSelection() + me.endSelection()));
    } else {
        AnyTier_removePointsBetween(&mut *me.duration(), me.startSelection(), me.endSelection());
    }
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_addDurationPointAtCursor(mut me: ManipulationDurationTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if me.duration().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Add duration point");
    RealTier_addPoint(&mut *me.duration(), 0.5 * (me.startSelection() + me.endSelection()), me.ycursor)?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_addDurationPointAt(mut me: ManipulationDurationTierArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add duration point", None)? {
        cmd.REAL("time", "Time (s)", "0.0")?;
        cmd.REAL("relativeDuration", "Relative duration", "1.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("time", 0.5 * (me.startSelection() + me.endSelection()));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let time = v.real("time");
    let relativeDuration = v.real("relativeDuration");
    if me.duration().nulo() { return Ok(()); }
    Editor_save(me.boss(), "Add duration point");
    RealTierArea_addPointAt(me.into(), time, relativeDuration)?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractOriginalSound(mut me: ManipulationEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result = (*me.soundArea().sound()).clone();
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractPulses(mut me: ManipulationEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result = (*me.pulsesArea().pulses()).clone();
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractPitchTier(mut me: ManipulationEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result = (*me.pitchTierArea().pitch()).clone();
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractDurationTier(mut me: ManipulationEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result = (*me.durationTierArea().duration()).clone();
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractManipulatedSound(mut me: ManipulationEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let result = Manipulation_to_Sound(&mut *me.manipulation(), me.synthesisMethod)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
fn menu_cb_ManipulationEditorHelp(mut me: ManipulationEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    Melder_help("ManipulationEditor");
    Ok(())
}
fn menu_cb_ManipulationHelp(mut me: ManipulationEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    Melder_help("Manipulation");
    Ok(())
}
thread_local! { static prefs_synthesisMethod: std::cell::Cell<i64> = const { std::cell::Cell::new(Manipulation_OVERLAPADD) }; } // se recuerda entre ventanas, pero no entre sesiones
fn menu_cb_Synth_common(mut me: ManipulationEditor, metodo: i64) -> R<()> {
    me.synthesisMethod = metodo;
    prefs_synthesisMethod.set(metodo);
    me.v_updateMenuItems();
    Ok(())
}
fn menu_cb_Synth_Pulses(me: ManipulationEditor, _: EditorCommand, _: Envio) -> R<()> { menu_cb_Synth_common(me, Manipulation_PULSES) }
fn menu_cb_Synth_Pulses_hum(me: ManipulationEditor, _: EditorCommand, _: Envio) -> R<()> { menu_cb_Synth_common(me, Manipulation_PULSES_HUM) }
fn menu_cb_Synth_Pulses_Lpc(me: ManipulationEditor, _: EditorCommand, _: Envio) -> R<()> { menu_cb_Synth_common(me, Manipulation_PULSES_LPC) }
fn menu_cb_Synth_Pitch(me: ManipulationEditor, _: EditorCommand, _: Envio) -> R<()> { menu_cb_Synth_common(me, Manipulation_PITCH) }
fn menu_cb_Synth_Pitch_hum(me: ManipulationEditor, _: EditorCommand, _: Envio) -> R<()> { menu_cb_Synth_common(me, Manipulation_PITCH_HUM) }
fn menu_cb_Synth_Pulses_Pitch(me: ManipulationEditor, _: EditorCommand, _: Envio) -> R<()> { menu_cb_Synth_common(me, Manipulation_PULSES_PITCH) }
fn menu_cb_Synth_Pulses_Pitch_hum(me: ManipulationEditor, _: EditorCommand, _: Envio) -> R<()> { menu_cb_Synth_common(me, Manipulation_PULSES_PITCH_HUM) }
fn menu_cb_Synth_OverlapAdd(me: ManipulationEditor, _: EditorCommand, _: Envio) -> R<()> { menu_cb_Synth_common(me, Manipulation_OVERLAPADD) }
fn menu_cb_Synth_Pitch_Lpc(me: ManipulationEditor, _: EditorCommand, _: Envio) -> R<()> { menu_cb_Synth_common(me, Manipulation_PITCH_LPC) }
/// Manipulation_playPart, de fon/Manipulation.cpp
fn Manipulation_playPart(mut me: Yo<Manipulation>, tmin: f64, tmax: f64, method: i64) -> R<()> {
    if method == Manipulation_OVERLAPADD {
        if me.sound.is_none() { return throw("Cannot synthesize overlap-add without a sound."); }
        let mut part = me.sound.clone().unwrap();
        let (imin, imax) = (Sampled_xToLowIndex(&*part, tmin)?, Sampled_xToHighIndex(&*part, tmax)?);
        for i in (1..=imin.min(part.nx)).chain(imax.max(1)..=part.nx) { part.z[p(1, i)] = 0.0 }
        let saved = std::mem::replace(&mut me.sound, Some(part));
        let played = Manipulation_to_Sound(&mut me, Manipulation_OVERLAPADD);
        me.sound = saved;
        let played = played?;
        let amp = |i: &i64| played.z[p(1, *i)] != 0.0;
        let imin = (1..=played.nx).find(amp).unwrap_or(played.nx + 1);
        let imax = (1..=played.nx).rev().find(amp).unwrap_or(0);
        Sound_playPart(&played, played.x1 + (imin as f64 - 1.5) * played.dx, played.x1 + (imax as f64 - 0.5) * played.dx, None);
    } else {
        let sound = Manipulation_to_Sound(&mut me, method)?;
        Sound_playPart(&sound, tmin, tmax, None);
    }
    Ok(())
}
pub fn ManipulationEditor_create(title: &str, manipulation: Obj) -> R<ManipulationEditor> {
    (|| -> R<ManipulationEditor> {
        let mut me = ManipulationEditor::nuevo(Default::default());
        me.classInfo = &cManipulationEditor;
        me.functionAreas[1] = ManipulationSoundArea_create(false, None, me).into();
        me.functionAreas[4] = ManipulationPulsesArea_create(true, None, me).into();
        me.functionAreas[2] = ManipulationPitchTierArea_create(true, None, me).into();
        me.pitchTierArea().borrowedPulsesArea = me.pulsesArea();
        me.functionAreas[3] = ManipulationDurationTierArea_create(true, None, me).into();
        FunctionEditor_init(me, title, manipulation)?;
        me.synthesisMethod = prefs_synthesisMethod.get(); // BUG: should be in v1_dataChanged()
        Ok(me)
    })().context(|| "Manipulation window not created.".into())
}
pub struct claseManipulationSoundArea; pub const cManipulationSoundArea: claseManipulationSoundArea = claseManipulationSoundArea;
impl Clase for claseManipulationSoundArea {
    fn nombre(&self) -> &'static str { "ManipulationSoundArea" }
    fn madre(&self) -> &'static dyn Clase { &cSoundArea }
}
pub struct claseManipulationPulsesArea; pub const cManipulationPulsesArea: claseManipulationPulsesArea = claseManipulationPulsesArea;
impl Clase for claseManipulationPulsesArea {
    fn nombre(&self) -> &'static str { "ManipulationPulsesArea" }
    fn madre(&self) -> &'static dyn Clase { &cPointArea }
    fn v_createMenus(&self, dg: DataGui) { let mut me: ManipulationPulsesArea = dg.como();
        let mut menu = Editor_addMenu(me.functionEditor(), "Pulse", 0);
        FunctionAreaMenu_addCommand(menu, "Add pulse at cursor", 'P' as u32, cb!(menu_cb_addPulseAtCursor), me);
        FunctionAreaMenu_addCommand(menu, "Add pulse at...", 0, cb!(menu_cb_addPulseAt), me);
        FunctionAreaMenu_addCommand(menu, "-- remove pulses --", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Remove pulse(s)", GuiMenu_COMMAND_EXTRA | 'P' as u32, cb!(menu_cb_removePulses), me);
    }
}
pub struct claseManipulationPitchTierArea; pub const cManipulationPitchTierArea: claseManipulationPitchTierArea = claseManipulationPitchTierArea;
impl Clase for claseManipulationPitchTierArea {
    fn nombre(&self) -> &'static str { "ManipulationPitchTierArea" }
    fn madre(&self) -> &'static dyn Clase { &cPitchTierArea }
    fn v_createMenus(&self, dg: DataGui) { let mut me: ManipulationPitchTierArea = dg.como();
        let mut menu = Editor_addMenu(me.functionEditor(), "Pitch", 0);
        FunctionAreaMenu_addCommand(menu, "Set pitch range...", 0, cb!(menu_cb_setPitchRange), me);
        FunctionAreaMenu_addCommand(menu, "- Edit pitch:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Add pitch point at cursor", 'T' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_addPitchPointAtCursor), me);
        FunctionAreaMenu_addCommand(menu, "Add pitch point at time slice", 1, cb!(menu_cb_addPitchPointAtSlice), me);
        FunctionAreaMenu_addCommand(menu, "Add pitch point at...", 1, cb!(menu_cb_addPitchPointAt), me);
        FunctionAreaMenu_addCommand(menu, "Remove pitch point(s)", GuiMenu_COMMAND_EXTRA | 'T' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_removePitchPoints), me);
        FunctionAreaMenu_addCommand(menu, "- Modify selected pitch:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Shift pitch frequencies...", 1, cb!(menu_cb_shiftPitchFrequencies), me);
        FunctionAreaMenu_addCommand(menu, "Multiply pitch frequencies...", 1, cb!(menu_cb_multiplyPitchFrequencies), me);
        FunctionAreaMenu_addCommand(menu, "- Modify whole pitch:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Stylize pitch...", 1, cb!(menu_cb_stylizePitch), me);
        FunctionAreaMenu_addCommand(menu, "Stylize pitch (2 st)", '2' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_stylizePitch_2st), me);
        FunctionAreaMenu_addCommand(menu, "Interpolate quadratically...", 1, cb!(menu_cb_interpolateQuadratically), me);
    }
    fn v_drawInside(&self, dg: DataGui) { let mut me: ManipulationPitchTierArea = dg.como();
        let cursorVisible = me.startSelection() == me.endSelection() && me.startSelection() >= me.startWindow() && me.startSelection() <= me.endWindow();
        let g = me.graphics();
        Graphics_setWindow(g, me.startWindow(), me.endWindow(), me.ymin, me.ymax);
        // El tono que sale de los pulsos.
        Graphics_setGrey(g, 0.7);
        let pulses = me.functionEditor().data().como::<Manipulation>().pulses.clone();
        if let Some(pulses) = pulses {
            for i in 1..pulses.nt {
                let (tleft, tright) = (pulses.t[i as usize - 1], pulses.t[i as usize]);
                let t = 0.5 * (tleft + tright);
                if t >= me.startWindow() && t <= me.endWindow() && tleft != tright {
                    let y = 1.0 / (tright - tleft);
                    if y >= me.ymin && y <= me.ymax { Graphics_fillCircle_mm(g, t, y, 1.0) }
                }
            }
        }
        Graphics_setGrey(g, 0.0);
        FunctionEditor_drawGridLine(me.functionEditor(), 50.0);
        if cursorVisible && me.pitch().si() && me.pitch().points.at.len() > 0 {
            let y = RealTier_getValueAtTime(&me.pitch(), me.startSelection());
            FunctionEditor_insertCursorFunctionValue(me.functionEditor(), y, &Melder_fixed(y, 1), " Hz", me.ymin, me.ymax);
        }
        cPitchTierArea.v_drawInside(dg);
    }
}
pub struct claseManipulationDurationTierArea; pub const cManipulationDurationTierArea: claseManipulationDurationTierArea = claseManipulationDurationTierArea;
impl Clase for claseManipulationDurationTierArea {
    fn nombre(&self) -> &'static str { "ManipulationDurationTierArea" }
    fn madre(&self) -> &'static dyn Clase { &cDurationTierArea }
    fn v_createMenus(&self, dg: DataGui) { let mut me: ManipulationDurationTierArea = dg.como();
        let mut menu = Editor_addMenu(me.functionEditor(), "Dur", 0);
        FunctionAreaMenu_addCommand(menu, "Set duration range...", 0, cb!(menu_cb_setDurationRange), me);
        FunctionAreaMenu_addCommand(menu, "- Edit duration:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Add duration point at cursor", 'D' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_addDurationPointAtCursor), me);
        FunctionAreaMenu_addCommand(menu, "Add duration point at...", 1, cb!(menu_cb_addDurationPointAt), me);
        FunctionAreaMenu_addCommand(menu, "Remove duration point(s)", GuiMenu_COMMAND_EXTRA | 'D' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_removeDurationPoints), me);
    }
    fn v_drawInside(&self, dg: DataGui) { let mut me: ManipulationDurationTierArea = dg.como();
        let cursorVisible = me.startSelection() == me.endSelection() && me.startSelection() >= me.startWindow() && me.startSelection() <= me.endWindow();
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), me.ymin, me.ymax);
        FunctionEditor_drawGridLine(me.functionEditor(), 1.0);
        if cursorVisible && me.duration().points.at.len() > 0 {
            let y = RealTier_getValueAtTime(&me.duration(), me.startSelection());
            FunctionEditor_insertCursorFunctionValue(me.functionEditor(), y, &Melder_fixed(y, 3), "", me.ymin, me.ymax);
        }
        cDurationTierArea.v_drawInside(dg);
    }
}
pub struct claseManipulationEditor; pub const cManipulationEditor: claseManipulationEditor = claseManipulationEditor;
impl Clase for claseManipulationEditor {
    fn nombre(&self) -> &'static str { "ManipulationEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v_updateMenuItems(&self, dg: DataGui) { let mut me: ManipulationEditor = dg.como();
        cFunctionEditor.v_updateMenuItems(me.into());
        Melder_assert(me.synthPulsesButton.si());
        GuiMenuItem_check(me.synthPulsesButton, me.synthesisMethod == Manipulation_PULSES);
        Melder_assert(me.synthPulsesHumButton.si());
        GuiMenuItem_check(me.synthPulsesHumButton, me.synthesisMethod == Manipulation_PULSES_HUM);
        Melder_assert(me.synthPulsesLpcButton.si());
        GuiMenuItem_check(me.synthPulsesLpcButton, me.synthesisMethod == Manipulation_PULSES_LPC);
        Melder_assert(me.synthPitchButton.si());
        GuiMenuItem_check(me.synthPitchButton, me.synthesisMethod == Manipulation_PITCH);
        Melder_assert(me.synthPitchHumButton.si());
        GuiMenuItem_check(me.synthPitchHumButton, me.synthesisMethod == Manipulation_PITCH_HUM);
        Melder_assert(me.synthPulsesPitchButton.si());
        GuiMenuItem_check(me.synthPulsesPitchButton, me.synthesisMethod == Manipulation_PULSES_PITCH);
        Melder_assert(me.synthPulsesPitchHumButton.si());
        GuiMenuItem_check(me.synthPulsesPitchHumButton, me.synthesisMethod == Manipulation_PULSES_PITCH_HUM);
        Melder_assert(me.synthOverlapAddButton.si());
        GuiMenuItem_check(me.synthOverlapAddButton, me.synthesisMethod == Manipulation_OVERLAPADD);
        Melder_assert(me.synthPitchLpcButton.si());
        GuiMenuItem_check(me.synthPitchLpcButton, me.synthesisMethod == Manipulation_PITCH_LPC);
    }
    fn v_createMenus(&self, dg: DataGui) { let mut me: ManipulationEditor = dg.como();
        cFunctionEditor.v_createMenus(dg);
        let yo = me;
        let pon = |menu: &str, item: &str, flags: u32, f: Option<Orden>| Editor_addCommand(yo, menu, item, flags, f).expect("menú");
        pon("File", "Extract original sound", 0, cb!(CONVERT_DATA_TO_ONE__ExtractOriginalSound));
        pon("File", "Extract pulses", 0, cb!(CONVERT_DATA_TO_ONE__ExtractPulses));
        pon("File", "Extract pitch tier", 0, cb!(CONVERT_DATA_TO_ONE__ExtractPitchTier));
        pon("File", "Extract duration tier", 0, cb!(CONVERT_DATA_TO_ONE__ExtractDurationTier));
        pon("File", "Publish resynthesis", 0, cb!(CONVERT_DATA_TO_ONE__ExtractManipulatedSound));
        pon("File", "-- close --", 0, None);
        Editor_addMenu(me, "Synth", 0);
        me.synthPulsesButton = pon("Synth", "Pulses --", GuiMenu_RADIO_FIRST, cb!(menu_cb_Synth_Pulses));
        me.synthPulsesHumButton = pon("Synth", "Pulses (hum) --", GuiMenu_RADIO_NEXT, cb!(menu_cb_Synth_Pulses_hum));
        me.synthPulsesLpcButton = pon("Synth", "Pulses & LPC -- (\"LPC resynthesis\")", GuiMenu_RADIO_NEXT, cb!(menu_cb_Synth_Pulses_Lpc));
        pon("Synth", "-- pitch resynth --", 0, None);
        me.synthPitchButton = pon("Synth", " -- Pitch", GuiMenu_RADIO_NEXT, cb!(menu_cb_Synth_Pitch));
        me.synthPitchHumButton = pon("Synth", " -- Pitch (hum)", GuiMenu_RADIO_NEXT, cb!(menu_cb_Synth_Pitch_hum));
        me.synthPulsesPitchButton = pon("Synth", "Pulses -- Pitch", GuiMenu_RADIO_NEXT, cb!(menu_cb_Synth_Pulses_Pitch));
        me.synthPulsesPitchHumButton = pon("Synth", "Pulses -- Pitch (hum)", GuiMenu_RADIO_NEXT, cb!(menu_cb_Synth_Pulses_Pitch_hum));
        pon("Synth", "-- full resynth --", 0, None);
        me.synthOverlapAddButton = pon("Synth", "Sound & Pulses -- Pitch & Duration  (\"Overlap-add manipulation\")", GuiMenu_RADIO_NEXT | GuiMenu_TOGGLE_ON, cb!(menu_cb_Synth_OverlapAdd));
        me.synthPitchLpcButton = pon("Synth", "LPC -- Pitch  (\"LPC pitch manipulation\")", GuiMenu_RADIO_NEXT, cb!(menu_cb_Synth_Pitch_Lpc));
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) { let mut me: ManipulationEditor = dg.como();
        cFunctionEditor.v_createMenuItems_help(me.into(), menu);
        EditorMenu_addCommand(menu, "ManipulationEditor help", '?' as u32, cb!(menu_cb_ManipulationEditorHelp));
        EditorMenu_addCommand(menu, "Manipulation help", 0, cb!(menu_cb_ManipulationHelp));
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> { let mut me: ManipulationEditor = dg.como();
        if me.clickWasModifiedByShiftKey {
            Sound_playPart(&me.soundArea().sound(), startTime, endTime, avisa(me));
        } else {
            Manipulation_playPart(me.manipulation(), startTime, endTime, me.synthesisMethod)?;
        }
        Ok(())
    }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: ManipulationEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        let mut m = me.manipulation();
        me.soundArea().functionChanged(parte(&mut m.sound));
        me.pitchTierArea().functionChanged(parte(&mut m.pitch));
        if m.duration.is_none() { m.duration = DurationTier_create(m.xmin, m.xmax).ok().map(Box::new) } // repair an old-fashioned Manipulation that has a PitchTier only
        me.durationTierArea().functionChanged(parte(&mut m.duration));
        me.pulsesArea().functionChanged(parte(&mut m.pulses));
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: ManipulationEditor = dg.como();
        me.pulsesArea().setGlobalYRange_fraction(0.67, 1.00);
        me.soundArea().setGlobalYRange_fraction(0.67, 1.00);
        me.pitchTierArea().setGlobalYRange_fraction(0.17, 0.67);
        me.durationTierArea().setGlobalYRange_fraction(0.0, 0.17);
    }
    fn v_draw(&self, dg: DataGui) {
        let me: ManipulationEditor = dg.como();
        FunctionArea_drawTwo(me.pulsesArea(), me.soundArea());
        FunctionArea_drawOne(me.pitchTierArea());
        FunctionArea_drawOne(me.durationTierArea());
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: ManipulationEditor = dg.como();
        let color = |a: FunctionArea| DataGui_defaultForegroundColour(a, false);
        FunctionArea_drawLegend(me.soundArea(), &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable mono copy of sound"), color(me.soundArea().into())), (&cat!(FunctionArea_legend_POLES, " ##modifiable pulses"), color(me.pulsesArea().into()))]);
        FunctionArea_drawLegend(me.pitchTierArea(), &[(&cat!(FunctionArea_legend_SPECKLES, " %%pitch derived from pulses"), Melder_GREY), (&cat!(FunctionArea_legend_LINES_SPECKLES, " ##manipulatable pitch"), color(me.pitchTierArea().into()))]);
        FunctionArea_drawLegend(me.durationTierArea(), &[(&cat!(FunctionArea_legend_LINES_SPECKLES, " ##manipulatable duration"), color(me.durationTierArea().into()))]);
    }
}
/// Un objeto de dentro del Manipulation, que puede faltar.
fn parte<T: Data>(x: &mut Option<Box<T>>) -> Daata { x.as_mut().map_or(Daata::default(), |x| Daata::de(&mut **x)) }
