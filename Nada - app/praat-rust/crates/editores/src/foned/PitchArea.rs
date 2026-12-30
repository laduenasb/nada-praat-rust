// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/PitchArea.h y foned/PitchArea.cpp: la zona de un Pitch con todos sus candidatos.
//! Copyright (C) 1992-2005,2007,2009-2012,2015,2016,2018,2020,2022 Paul Boersma (PitchArea.h), 1992-2012,2014-2022,2026 Paul Boersma (PitchArea.cpp).
use crate::*;
use praat_ordenes::fon::{Pitch_getMean, Pitch_getValueAtTime, Pitch_pathFinder, Pitch_setCeiling, Pitch_step, Pitch_util_frequencyIsVoiced, Sampled_getWindowSamples, Sampled_indexToX, Sampled_xToHighIndex, Sampled_xToLowIndex, Sampled_xToNearestIndex};
use praat_objetos::clases::Pitch;

editor! { structPitchArea as PitchArea : structFunctionArea => structFunctionArea, structDataGui ; {} }
impl structPitchArea {
    pub fn pitch(&self) -> Yo<Pitch> { self.data().como() }
}
pub fn PitchArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> PitchArea { SoundArea_create_de(&cPitchArea, structPitchArea::default(), editable, optionalToCopy, boss) }
const HEIGHT_UNV: f64 = 3.0;
const HEIGHT_INTENS: f64 = 6.0;
const RADIUS: f64 = 2.5;
fn QUERY_DATA_FOR_REAL__getPitch(mut me: PitchArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let result: f64 = if me.startSelection() == me.endSelection() { Pitch_getValueAtTime(&me.pitch(), me.startSelection(), ek::kPitch_unit(kPitch_unit::HERTZ), true)? } else { Pitch_getMean(&me.pitch(), me.startSelection(), me.endSelection(), ek::kPitch_unit(kPitch_unit::HERTZ))? };
    cmd.FOR_REAL(result, " Hz");
    Ok(())
}
fn menu_cb_setCeiling(mut me: PitchArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Change ceiling", None)? {
        cmd.POSITIVE("ceiling", "Ceiling (Hz)", "600.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("ceiling", me.pitch().ceiling);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let ceiling = v.real("ceiling");
    Editor_save(me.boss(), "Change ceiling");
    Pitch_setCeiling(&mut *me.pitch(), ceiling);
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_pathFinder(mut me: PitchArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Path finder", None)? {
        cmd.REAL("silenceThreshold", "Silence threshold", "0.03")?;
        cmd.REAL("voicingThreshold", "Voicing threshold", "0.45")?;
        cmd.REAL("octaveCost", "Octave cost", "0.01")?;
        cmd.REAL("octaveJumpCost", "Octave-jump cost", "0.35")?;
        cmd.REAL("voicedUnvoicedCost", "Voiced/unvoiced cost", "0.14")?;
        cmd.POSITIVE("ceiling", "Ceiling (Hz)", "600.0")?;
        cmd.BOOLEAN("pullFormants", "Pull formants", false)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("ceiling", me.pitch().ceiling);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let silenceThreshold = v.real("silenceThreshold");
    let voicingThreshold = v.real("voicingThreshold");
    let octaveCost = v.real("octaveCost");
    let octaveJumpCost = v.real("octaveJumpCost");
    let voicedUnvoicedCost = v.real("voicedUnvoicedCost");
    let ceiling = v.real("ceiling");
    let pullFormants = v.logico("pullFormants");
    Editor_save(me.boss(), "Path finder");
    Pitch_pathFinder(&mut *me.pitch(), silenceThreshold, voicingThreshold, octaveCost, octaveJumpCost, voicedUnvoicedCost, ceiling, pullFormants as i64)?;
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_octaveUp(mut me: PitchArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Editor_save(me.boss(), "Octave up");
    Pitch_step(&mut *me.pitch(), 2.0, 0.1, me.startSelection(), me.endSelection());
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_fifthUp(mut me: PitchArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Editor_save(me.boss(), "Fifth up");
    Pitch_step(&mut *me.pitch(), 1.5, 0.1, me.startSelection(), me.endSelection());
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_fifthDown(mut me: PitchArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Editor_save(me.boss(), "Fifth down");
    Pitch_step(&mut *me.pitch(), 1.0 / 1.5, 0.1, me.startSelection(), me.endSelection());
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_octaveDown(mut me: PitchArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Editor_save(me.boss(), "Octave down");
    Pitch_step(&mut *me.pitch(), 0.5, 0.1, me.startSelection(), me.endSelection());
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
fn menu_cb_voiceless(mut me: PitchArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let ileft: i64 = Melder_clippedLeft(1, Sampled_xToHighIndex(&me.pitch(), me.startSelection())?);
    let iright: i64 = Melder_clippedRight(Sampled_xToLowIndex(&me.pitch(), me.endSelection())?, me.pitch().nx);
    Editor_save(me.boss(), "Unvoice");
    for iframe in ileft..=iright {
        let mut pitch = me.pitch();
                let frame = &mut pitch.frames[iframe as usize - 1];
        for cand in 1..=frame.nCandidates {
            if frame.candidates[cand as usize - 1].frequency == 0.0 { frame.candidates.swap(0, cand as usize - 1); }
        }
    }
    Editor_broadcastDataChanged(me.boss());
    Ok(())
}
pub struct clasePitchArea; pub const cPitchArea: clasePitchArea = clasePitchArea;
impl Clase for clasePitchArea {
    fn nombre(&self) -> &'static str { "PitchArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v_createMenus(&self, dg: DataGui) { let mut me: PitchArea = dg.como();
        cFunctionArea.v_createMenus(me.into());
        let mut menu = Editor_addMenu(me.functionEditor(), "Pitch", 0);
        FunctionAreaMenu_addCommand(menu, "- Query selected part of pitch:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Get pitch", GuiMenu_F5, cb!(QUERY_DATA_FOR_REAL__getPitch), me);
        FunctionAreaMenu_addCommand(menu, "- Modify whole pitch:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Change ceiling...", 0, cb!(menu_cb_setCeiling), me);
        FunctionAreaMenu_addCommand(menu, "Path finder...", 0, cb!(menu_cb_pathFinder), me);
        FunctionAreaMenu_addCommand(menu, "- Modify selected part of pitch:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Unvoice", 0, cb!(menu_cb_voiceless), me);
        FunctionAreaMenu_addCommand(menu, "-- up and down --", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Octave up", 0, cb!(menu_cb_octaveUp), me);
        FunctionAreaMenu_addCommand(menu, "Fifth up", 0, cb!(menu_cb_fifthUp), me);
        FunctionAreaMenu_addCommand(menu, "Fifth down", 0, cb!(menu_cb_fifthDown), me);
        FunctionAreaMenu_addCommand(menu, "Octave down", 0, cb!(menu_cb_octaveDown), me);
    }
    fn v_drawInside(&self, dg: DataGui) { let mut me: PitchArea = dg.como();
        let dyUnv: f64 = Graphics_dyMMtoWC(me.graphics(), HEIGHT_UNV);
        let dyIntens: f64 = Graphics_dyMMtoWC(me.graphics(), HEIGHT_INTENS);
        let mut it1: i64 = 0;
        let mut it2: i64 = 0;
        Sampled_getWindowSamples(&me.pitch(), me.startWindow(), me.endWindow(), &mut it1, &mut it2);
        {
            let df: f64 = if me.pitch().ceiling > 10000.0 { 2000.0 } else if me.pitch().ceiling > 5000.0 { 1000.0 } else if me.pitch().ceiling > 2000.0 { 500.0 } else if me.pitch().ceiling > 800.0 { 200.0 } else if me.pitch().ceiling > 400.0 { 100.0 } else { 50.0 };
            let mut previous = Default::default();
            previous = Graphics_insetViewport(me.graphics(), 0.0, 1.0, dyUnv, 1.0 - dyIntens);
            Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), 0.0, me.pitch().ceiling);
            let radius: f64 = Graphics_dxMMtoWC(me.graphics(), RADIUS);
            if me.startSelection() == me.endSelection() && me.startSelection() >= me.startWindow() && me.startSelection() <= me.endWindow() {
                let frequency: f64 = Pitch_getValueAtTime(&me.pitch(), me.startSelection(), ek::kPitch_unit(kPitch_unit::HERTZ), true).unwrap_or(undefined);
                if isdefined(frequency) {
                    Graphics_setColour(me.graphics(), Melder_RED);
                    Graphics_line(me.graphics(), me.startWindow() - radius, frequency, me.endWindow(), frequency);
                    Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
                    Graphics_text(me.graphics(), me.startWindow() - radius, frequency, &cat!(Melder_fixed(frequency, 2)));
                }
            }
            Graphics_setColour(me.graphics(), Melder_BLUE);
            Graphics_setLineType(me.graphics(), Graphics_DOTTED);
            Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
            let mut frequency = df;
            while frequency <= me.pitch().ceiling {
                Graphics_line(me.graphics(), me.startWindow(), frequency, me.endWindow(), frequency);
                Graphics_text(me.graphics(), me.endWindow() + 0.5 * radius, frequency, &cat!(frequency, " Hz"));
                frequency += df;
            }
            Graphics_setLineType(me.graphics(), Graphics_DRAWN);
            for it in it1..=it2 {
                let mut pitch = me.pitch();
                let frame = &mut pitch.frames[it as usize - 1];
                let time: f64 = Sampled_indexToX(&me.pitch(), it);
                let mut frequency: f64 = frame.candidates[0].frequency;
                if Pitch_util_frequencyIsVoiced(frequency, me.pitch().ceiling) {
                    Graphics_setColour(me.graphics(), Melder_MAGENTA);
                    Graphics_fillCircle_mm(me.graphics(), time, frequency, RADIUS * 2.0);
                }
                Graphics_setColour(me.graphics(), Melder_BLACK);
                Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_HALF);
                for icand in 1..=frame.nCandidates {
                    frequency = frame.candidates[icand as usize - 1].frequency;
                    if Pitch_util_frequencyIsVoiced(frequency, me.pitch().ceiling) {
                        let strength: f64 = Melder_clippedRight((10.0 * frame.candidates[icand as usize - 1].strength + 0.5).floor(), 9.0);
                        Graphics_text(me.graphics(), time, frequency, &cat!(strength));
                    }
                }
            }
            Graphics_resetViewport(me.graphics(), previous);
        }
        {
            let mut previous = Graphics_insetViewport(me.graphics(), 0.0, 1.0, 1.0 - dyIntens, 1.0);
            Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), 0.0, 1.0);
            Graphics_setColour(me.graphics(), Melder_BLACK);
            Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
            Graphics_text(me.graphics(), me.startWindow(), 0.5, "intens");
            Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
            Graphics_text(me.graphics(), me.endWindow(), 0.5, "intens");
            Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_HALF);
            for it in it1..=it2 {
                let mut pitch = me.pitch();
                let frame = &mut pitch.frames[it as usize - 1];
                let time: f64 = Sampled_indexToX(&me.pitch(), it);
                let strength: i64 = Melder_clippedRight(Melder_iround(10.0 * frame.intensity + 0.5).unwrap_or(0), 9);
                Graphics_text(me.graphics(), time, 0.5, &cat!(strength));
            }
            Graphics_resetViewport(me.graphics(), previous);
        }
        if it1 > 1 { it1 -= 1; }
        if it2 < me.pitch().nx { it2 += 1; }
        {
            let mut previous = Graphics_insetViewport(me.graphics(), 0.0, 1.0, 0.0, dyUnv);
            Graphics_setColour(me.graphics(), Melder_BLUE);
            Graphics_line(me.graphics(), me.startWindow(), 1.0, me.endWindow(), 1.0);
            Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
            Graphics_text(me.graphics(), me.startWindow(), 0.5, "Unv");
            Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
            Graphics_text(me.graphics(), me.endWindow(), 0.5, "Unv");
            for it in it1..=it2 {
                let mut pitch = me.pitch();
                let frame = &mut pitch.frames[it as usize - 1];
                let time: f64 = Sampled_indexToX(&me.pitch(), it);
                let mut tleft: f64 = time - 0.5 * me.pitch().dx;
                let mut tright: f64 = time + 0.5 * me.pitch().dx;
                let mut frequency: f64 = frame.candidates[0].frequency;
                if Pitch_util_frequencyIsVoiced(frequency, me.pitch().ceiling) || tright <= me.startWindow() || tleft >= me.endWindow() { continue; }
                Melder_clipLeft!(me.startWindow(), tleft);
                Melder_clipRight!(tright, me.endWindow());
                Graphics_fillRectangle(me.graphics(), tleft, tright, 0.0, 1.0);
            }
            Graphics_setColour(me.graphics(), Melder_BLACK);
            Graphics_resetViewport(me.graphics(), previous);
        }
    }
    fn v_mouse(&self, dg: DataGui, event: &GuiDrawingArea_MouseEvent, x_world: f64, localY_fraction: f64) -> R<bool> { let mut me: PitchArea = dg.como();
        if !event.isClick() { return Ok(FunctionEditor_defaultMouseInWideDataView(me.functionEditor(), &event, x_world)); }
        let dyUnv: f64 = Graphics_dyMMtoWC(me.graphics(), HEIGHT_UNV);
        let dyIntens: f64 = Graphics_dyMMtoWC(me.graphics(), HEIGHT_INTENS);
        let clickedFrequency: f64 = (localY_fraction - dyUnv) / (1.0 - dyIntens - dyUnv) * me.pitch().ceiling;
        let mut minimumDf: f64 = 1e30;
        let mut bestCandidate: i64 = -1;
        let mut ibestFrame: i64 = Sampled_xToNearestIndex(&me.pitch(), x_world)?;
        Melder_clip!(1, ibestFrame, me.pitch().nx);
        let mut pitch = me.pitch();
        let bestFrame = &mut pitch.frames[ibestFrame as usize - 1];
        let tmid: f64 = Sampled_indexToX(&me.pitch(), ibestFrame);
        for icand in 1..=bestFrame.nCandidates {
            let candidate = &mut bestFrame.candidates[icand as usize - 1];
            let df: f64 = clickedFrequency - candidate.frequency;
            if fabs(df) < minimumDf {
                minimumDf = fabs(df);
                bestCandidate = icand;
            }
        }
        if bestCandidate != -1 {
            let bestFrequency: f64 = bestFrame.candidates[bestCandidate as usize - 1].frequency;
            let distanceWC: f64 = (clickedFrequency - bestFrequency) / me.pitch().ceiling * (1.0 - dyIntens - dyUnv);
            let dx_mm: f64 = Graphics_dxWCtoMM(me.graphics(), x_world - tmid);
            let dy_mm: f64 = Graphics_dyWCtoMM(me.graphics(), distanceWC);
            if bestFrequency < me.pitch().ceiling && ((bestFrequency <= 0.0 && fabs(x_world - tmid) <= 0.5 * me.pitch().dx && clickedFrequency <= 0.0) || (bestFrequency > 0.0 && dx_mm * dx_mm + dy_mm * dy_mm <= RADIUS * RADIUS)) {
                Editor_save(me.boss(), "Change path");
                bestFrame.candidates.swap(0, bestCandidate as usize - 1);
                Editor_broadcastDataChanged(me.boss());
                me.setSelection(tmid, tmid);
                return Ok(FunctionEditor_UPDATE_NEEDED);
            } else {
                return Ok(FunctionEditor_defaultMouseInWideDataView(me.functionEditor(), &event, x_world));
            }
        }
        Ok(FunctionEditor_defaultMouseInWideDataView(me.functionEditor(), &event, x_world))
    }
}
