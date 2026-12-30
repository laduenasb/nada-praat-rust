// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/FormantPathEditor (.h y .cpp): elegir en cada tramo el techo de los formantes entre varios candidatos.
//! Copyright (C) 2020-2025 David Weenink, 2022,2024 Paul Boersma. Traducido de Praat 7.0.04.
use crate::*;
use praat_algoritmos::lpc::{FormantPath::{FormantPath_extractFormant, FormantPath_getNumberOfFormantTracks, FormantPath_getStressOfCandidates, FormantPath_getUniqueCandidateInInterval}, Formant_extensions::Formant_extractPart, LPC_and_Formant::Formant_to_LPC, Sound_and_LPC::LPC_Sound_filter};
use praat_graficos::{base::MelderColour_fromColourName, dwsys::getGridLayout, lpc::FormantPath_drawAsGrid_inside};
use praat_melder::Context;
use praat_numeros::vec::splitByWhitespaceWithRanges_INTVEC;
use praat_objetos::clases::{Formant, FormantPath, Pitch, PitchTier, PointProcess, Sound};
use praat_ordenes::{dw, fon::*};
use std::cell::Cell;

editor! { structFormantPathEditor as FormantPathEditor : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; { selectedCandidate: i64 = 0 } }
impl structFormantPathEditor {
    pub fn formantPath(&self) -> Yo<FormantPath> { self.data().como() }
    pub fn formantPathArea(&self) -> FormantPathArea { self.functionAreas[1].como() }
    fn analisis(&self) -> SoundAnalysisArea { self.functionAreas[1].como() }
    /// Puede faltar.
    pub fn soundArea(&self) -> SoundArea { let a = self.functionAreas[2]; if a.si() { a.como() } else { Yo::NULO } }
    pub fn textGridArea(&self) -> TextGridArea { let a = self.functionAreas[3]; if a.si() { a.como() } else { Yo::NULO } }
}
const markedCandidatesColour: [f64; 3] = [0.984, 0.984, 0.7];
const PURPLE: [f64; 3] = [0.5, 0.0, 0.5];
/// Maximum interval between two voice pulses (otherwise voiceless).
const MAX_T: f64 = 0.02000000001;

fn Pitch_to_PitchTier_part(me: &Pitch, startTime: f64, endTime: f64) -> R<PitchTier> {
    let mut thee = PitchTier_create(startTime, endTime)?;
    for i in 1..=me.nx {
        let time = Sampled_indexToX(me, i);
        if time < startTime { continue }
        if time > endTime { break }
        let frequency = me.frames[i as usize - 1].candidates[0].frequency;
        if Pitch_util_frequencyIsVoiced(frequency, me.ceiling) { RealTier_addPoint(&mut thee, time, frequency)? }
    }
    Ok(thee)
}
fn PointProcess_extractPart(me: &PointProcess, startTime: f64, endTime: f64) -> R<PointProcess> {
    (|| {
        let t: Vec<f64> = me.t.iter().copied().take(me.nt as usize).skip_while(|&t| t < startTime).collect();
        let nt = t.iter().rposition(|&t| !(t > endTime)).map_or(0, |i| i + 1);
        if nt == 0 { return throw("There must be at least one point in the interval.") }
        let mut thee = PointProcess_create(startTime, endTime, nt as i64)?;
        thee.nt = nt as i64;
        thee.t = t[..nt].to_vec();
        Ok(thee)
    })().context(|| cat!(praat_ordenes::comun::messageName(me), ": could not extract part."))
}
fn FormantPathEditor_getResynthesis(me: FormantPathEditor, startTime: f64, endTime: f64) -> R<Sound> {
    (|| {
        let area = me.analisis();
        SoundAnalysisArea_haveVisiblePitch(area)?;
        let pitchtierPart = Pitch_to_PitchTier_part(&area.d_pitch, startTime, endTime)?;
        SoundAnalysisArea_haveVisiblePulses(area)?;
        let pulsesPart = PointProcess_extractPart(&area.d_pulses, startTime, endTime)?;
        let pulses2 = PitchTier_Point_to_PointProcess(&pitchtierPart, &pulsesPart, MAX_T)?;
        let samplingFrequency = 22050.0;
        let train = PointProcess_to_Sound_pulseTrain(&pulses2, samplingFrequency, 0.7, 0.05, 30)?;
        let formantPart = Formant_extractPart(&area.d_formant, startTime, endTime)?;
        let lpc = Formant_to_LPC(&formantPart, 1.0 / samplingFrequency)?;
        let mut sound = LPC_Sound_filter(&lpc, &train, false)?;
        Vector_scale(&mut sound, 0.99)?;
        let fadeTime = 0.005;
        let (xmin, xmax) = (sound.xmin, sound.xmax);
        dw::Sound_fade(&mut sound, 0, xmin, fadeTime, false, true)?;
        dw::Sound_fade(&mut sound, 0, xmax, -fadeTime, true, true)?;
        Ok(sound)
    })().context(|| "Could not synthesize.".into())
}
/// (startTime, endTime, xCursor, yCursor)
fn FormantPathEditor_getDrawingData(me: FormantPathEditor) -> (f64, f64, f64, f64) {
    let area = me.analisis();
    let c = area.d_spectrogram_cursor;
    let yCursor = if c > area.iR("spectrogram_viewFrom") && c < area.iR("spectrogram_viewTo") { c } else { -1000.0 };
    if me.startSelection == me.endSelection { (me.startWindow, me.endWindow, me.startSelection, yCursor) } else { (me.startSelection, me.endSelection, me.tmin - 1.0, yCursor) }
}
fn seleccion_o_ventana(me: FormantPathEditor) -> (f64, f64) { let d = FormantPathEditor_getDrawingData(me); (d.0, d.1) }
fn parametros(me: FormantPathEditor) -> R<Vec<i64>> { splitByWhitespaceWithRanges_INTVEC(&me.iS("modeler_numberOfParametersPerTrack")) }

fn Formant_replaceFrames(target: &mut Formant, mut beginFrame: i64, mut endFrame: i64, source: &Formant) -> R<()> {
    if beginFrame == endFrame && beginFrame == 0 { (beginFrame, endFrame) = (1, target.nx) }
    if beginFrame > endFrame { return throw("The start frame should not be after the end frame.") }
    if beginFrame <= 0 { return throw("The begin frame should be larger than zero.") }
    if endFrame > target.nx { return throw(cat!("The end frame sould not be larger than ", target.nx)) }
    for i in beginFrame as usize - 1..endFrame as usize { target.frames[i] = source.frames[i].clone() }
    Ok(())
}
fn FormantPathEditor_effectuateCandidateSelection(mut me: FormantPathEditor, candidate: i64) -> R<()> {
    let mut formantPath = me.formantPath();
    if candidate <= 0 || candidate > formantPath.formantCandidates.at.len() as i64 { return Ok(()) }
    let (tmin, tmax) = if me.startSelection < me.endSelection { (me.startSelection, me.endSelection) } else { (me.startWindow, me.endWindow) };
    me.selectedCandidate = candidate;
    Editor_save(me, "Change ceiling");
    let (mut ifmin, mut ifmax) = (0, 0);
    Sampled_getWindowSamples(&formantPath, tmin, tmax, &mut ifmin, &mut ifmax);
    TextGrid_addInterval_force(formantPath.path.as_mut().expect("path"), tmin, tmax, 1, &candidate.to_string())?;
    let mut area = me.formantPathArea();
    Formant_replaceFrames(&mut area.d_formant, ifmin, ifmax, &formantPath.formantCandidates.at[candidate as usize - 1])
}
fn menu_cb_candidate_modellingSettings(me: FormantPathEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Candidate modelling settings", Some("Candidate modelling settings..."))? {
        cmd.SENTENCE("parameters", "Coefficients by track", me.dS("modeler_numberOfParametersPerTrack"))?;
        cmd.POSITIVE("varianceExponent", "Variance exponent", "1.25")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_STRING("parameters", &me.iS("modeler_numberOfParametersPerTrack"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    me.setInstancePref("modeler_numberOfParametersPerTrack", v.texto("parameters"));
    let parameters = parametros(me)?;
    if parameters.is_empty() { return throw("At least one coefficient should be given.") }
    let numberOfTracks = FormantPath_getNumberOfFormantTracks(&me.formantPath());
    if parameters.len() as i64 > numberOfTracks { return throw(cat!("The number of coefficients (", parameters.len(), ") should not exceed the number of tracks (", numberOfTracks, ").")) }
    if parameters.iter().any(|&p| p <= 0) { return throw("All coefficients should be larger than zero.") }
    me.setInstancePref("modeler_varianceExponent", v.real("varianceExponent"));
    FunctionEditor_redraw(me.into());
    Ok(())
}
fn FormantPath_getRoundedMaximumCeiling(me: &FormantPath) -> f64 { 100.0 * ((me.ceilings.last().copied().unwrap_or(0.0) + 100.1) / 100.0).floor() }
fn menu_cb_AdvancedCandidateDrawingSettings(me: FormantPathEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let area = me.formantPathArea();
    if cmd.EDITOR_FORM("Candidate drawing settings", None)? {
        cmd.BOOLEAN("drawEstimatedModels", "Draw estimated models", me.dB("candidate_draw_estimatedModels"))?;
        cmd.POSITIVE("yGridLineEvery_Hz", "Hor. grid lines every (Hz)", me.dS("candidate_draw_yGridLineEvery_Hz"))?;
        cmd.COMMENT("Set the maximum frequency for the display of the candidates...")?;
        cmd.POSITIVE("maximumFrequency", "Maximum frequency (Hz)", me.dS("candidate_draw_maximumFrequency"))?;
        cmd.COMMENT("...or, overrule this setting by using the maximum ceiling instead...")?;
        cmd.BOOLEAN("useMaximumCeiling", "Use maximum ceiling", me.dB("candidate_draw_useMaximumCeiling"))?;
        cmd.COMMENT("If you want the Spectrogram and the candidates to have the same maximum frequency.")?;
        cmd.BOOLEAN("adjustSpectrogramView", "Adjust spectrogram view", me.dB("candidate_draw_adjustSpectrogramView"))?;
        cmd.BOOLEAN("drawErrorBars", "Draw bandwidths", me.dB("candidate_draw_showBandwidths"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_BOOLEAN("drawEstimatedModels", me.iB("candidate_draw_estimatedModels"));
        cmd.SET_REAL("yGridLineEvery_Hz", me.iR("candidate_draw_yGridLineEvery_Hz"));
        cmd.SET_REAL("maximumFrequency", me.iR("candidate_draw_maximumFrequency"));
        cmd.SET_BOOLEAN("useMaximumCeiling", me.iB("candidate_draw_useMaximumCeiling"));
        cmd.SET_BOOLEAN("adjustSpectrogramView", me.iB("candidate_draw_adjustSpectrogramView"));
        cmd.SET_BOOLEAN("drawErrorBars", me.iB("candidate_draw_showBandwidths"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    me.setInstancePref("candidate_draw_estimatedModels", v.logico("drawEstimatedModels"));
    let maximumFrequency = if v.logico("useMaximumCeiling") { FormantPath_getRoundedMaximumCeiling(&me.formantPath()) } else { v.real("maximumFrequency") };
    me.setInstancePref("candidate_draw_maximumFrequency", maximumFrequency);
    me.setInstancePref("candidate_draw_yGridLineEvery_Hz", v.real("yGridLineEvery_Hz"));
    me.setInstancePref("candidate_draw_adjustSpectrogramView", v.logico("adjustSpectrogramView"));
    if v.logico("adjustSpectrogramView") { area.setInstancePref("spectrogram_viewTo", maximumFrequency) }
    me.setInstancePref("candidate_draw_showBandwidths", v.logico("drawErrorBars"));
    FunctionEditor_redraw(me.into());
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_candidates_FindPath(me: FormantPathEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Find path", None)? {
        cmd.COMMENT("Within frame:")?;
        cmd.REAL("qWeight", "F/B weight (0-1)", "1.0")?;
        cmd.COMMENT("Between frames:")?;
        cmd.REAL("frequencyChangeWeight", "Frequency change weight (0-1)", "1.0")?;
        cmd.REAL("stressWeight", "Stress weight (0-1)", "1.0")?;
        cmd.REAL("ceilingChangeWeight", "Ceiling change weight (0-1)", "1.0")?;
        cmd.POSITIVE("intensityModulationStepSize", "Intensity modulation step size (dB)", "5.0")?;
        cmd.COMMENT("Global stress parameters:")?;
        cmd.POSITIVE("windowLength", "Window length", "0.035")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO() }
    let v = cmd.EDITOR_LEE(e)?;
    let mut formantPath = me.formantPath();
    dw::FormantPath_pathFinder(&mut formantPath, v.real("qWeight"), v.real("frequencyChangeWeight"), v.real("stressWeight"), v.real("ceilingChangeWeight"), v.real("intensityModulationStepSize"), v.real("windowLength"), &parametros(me)?, me.iR("modeler_varianceExponent"))?;
    me.formantPathArea().d_formant = FormantPath_extractFormant(&formantPath)?.into();
    FunctionEditor_redraw(me.into());
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_selectCandidateWithlowestStress(me: FormantPathEditor, _: EditorCommand, _: Envio) -> R<()> {
    let (startTime, endTime) = seleccion_o_ventana(me);
    let stresses = FormantPath_getStressOfCandidates(&me.formantPath(), startTime, endTime, 0, 0, &parametros(me)?, me.iR("modeler_varianceExponent"))?;
    let minPos = praat_numeros::num2::NUMminPos(&stresses);
    Editor_save(me, "Change ceiling");
    FormantPathEditor_effectuateCandidateSelection(me, minPos)?;
    FunctionEditor_redraw(me.into());
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn rejilla(me: FormantPathEditor, g: &mut praat_graficos::Graphics, odd: [f64; 3], even: [f64; 3]) -> R<()> {
    let (startTime, endTime, xCursor, yCursor) = FormantPathEditor_getDrawingData(me);
    FormantPath_drawAsGrid_inside(&me.formantPath(), g, startTime, endTime, me.iR("candidate_draw_maximumFrequency"), 1, 5, me.iB("candidate_draw_showBandwidths"), odd, even, 0, 0, 0.1, 0.2,
        me.iR("candidate_draw_yGridLineEvery_Hz"), xCursor, yCursor, markedCandidatesColour, &parametros(me)?, true, true, me.iR("modeler_varianceExponent"), me.iB("candidate_draw_estimatedModels"), true)
}
fn menu_cb_DrawVisibleCandidates(me: FormantPathEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let area = me.formantPathArea();
    if cmd.EDITOR_FORM("Draw visible candidates", None)? {
        me.v_form_pictureWindow(cmd)?;
        me.v_form_pictureMargins(cmd)?;
        cmd.BOOLEAN("crossHairs", "Draw cross hairs", false)?;
        cmd.BOOLEAN("garnish", "Garnish", area.dB("picture_garnish"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        me.v_ok_pictureWindow(cmd);
        me.v_ok_pictureMargins(cmd);
        cmd.SET_BOOLEAN("garnish", area.cB("picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    me.v_do_pictureWindow(cmd, &v);
    me.v_do_pictureMargins(cmd, &v);
    area.setClassPref("picture_garnish", v.logico("garnish"));
    DataGui_pinta(me, |g| {
        g.Graphics_setInner();
        rejilla(me, g, rgb(Melder_RED), PURPLE)?;
        g.Graphics_unsetInner();
        Ok(())
    })
}
fn menu_cb_play_resynthesis(me: FormantPathEditor, _: EditorCommand, _: Envio) -> R<()> {
    MelderAudio_stopPlaying(MelderAudio_IMPLICIT);
    let (startTime, endTime) = seleccion_o_ventana(me);
    Sound_playPart(&FormantPathEditor_getResynthesis(me, startTime, endTime)?, startTime, endTime, avisa(me));
    Ok(())
}
fn menu_cb_extract_resynthesis(me: FormantPathEditor, cmd: EditorCommand, _: Envio) -> R<()> {
    let (startTime, endTime) = seleccion_o_ventana(me);
    cmd.CONVERT_DATA_TO_ONE_END(FormantPathEditor_getResynthesis(me, startTime, endTime)?, "untitled")
}
fn INFO_DATA__ceilingOfCandidate(me: FormantPathEditor, cmd: EditorCommand, _: Envio) -> R<()> {
    let formantPath = me.formantPath();
    if me.selectedCandidate > 0 && me.selectedCandidate <= formantPath.ceilings.len() as i64 { Melder_information(&Melder_double(formantPath.ceilings[me.selectedCandidate as usize - 1])) } else { Melder_information("--undefined--") }
    cmd.INFO_END();
    Ok(())
}
fn INFO_DATA__stressOfFitsListing(me: FormantPathEditor, cmd: EditorCommand, _: Envio) -> R<()> {
    let (startTime, endTime) = seleccion_o_ventana(me);
    let stressTable = dw::FormantPath_downTo_Table_stresses(&me.formantPath(), startTime, endTime, &parametros(me)?, me.iR("modeler_varianceExponent"), 2, true, 6)?;
    MelderInfo_open();
    praat_ordenes::stat::Table_list(&stressTable, false);
    MelderInfo_close();
    cmd.INFO_END();
    Ok(())
}
/// Implicit: rectangular grid; origin (0,0) is at left-bottom, top-right is at (1, 1).
fn getGridCellIndex(x: f64, y: f64, numberOfRows: i64, numberOfColumns: i64) -> i64 {
    let icol = 1 + (x * numberOfColumns as f64) as i32 as i64;
    if icol < 1 || icol > numberOfColumns { return 0 }
    let irow = 1 + ((1.0 - y) * numberOfRows as f64) as i32 as i64;
    if irow < 1 || irow > numberOfRows { return 0 }
    (irow - 1) * numberOfColumns + icol
}
/// `formantPath` es de la lista; el Sound y el TextGrid se copian y pueden faltar.
pub fn FormantPathEditor_create(title: &str, formantPath: Obj, soundToCopy: Option<&dyn Data>, textGridToCopy: Option<&dyn Data>) -> R<FormantPathEditor> {
    let mut me = FormantPathEditor::nuevo(Default::default());
    me.classInfo = &cFormantPathEditor;
    if soundToCopy.is_some() { me.functionAreas[2] = SoundArea_create(false, soundToCopy, me).into() }
    me.functionAreas[1] = FormantPathArea_create(true, soundToCopy, me).into();
    if textGridToCopy.is_some() { me.functionAreas[3] = TextGridArea_create(false, textGridToCopy, me).into() }
    (|| -> R<()> {
        FunctionEditor_init(me, title, formantPath)?;
        let mut area = me.formantPathArea();
        area.d_formant = FormantPath_extractFormant(&me.formantPath())?.into();
        if me.iS("modeler_numberOfParametersPerTrack").is_empty() { me.setInstancePref("modeler_numberOfParametersPerTrack", me.dS("modeler_numberOfParametersPerTrack")) }
        for n in ["formant_default_colour", "formant_path_oddColour", "formant_path_evenColour", "formant_selected_colour"] { if area.iS(n).is_empty() { area.setInstancePref(n, area.dS(n)) } }
        Ok(())
    })().context(|| "FormantPathEditor window not created.".into())?;
    Ok(me)
}
pub struct claseFormantPathEditor; pub const cFormantPathEditor: claseFormantPathEditor = claseFormantPathEditor;
impl Clase for claseFormantPathEditor {
    fn nombre(&self) -> &'static str { "FormantPathEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        cFunctionEditor.v1_dataChanged(dg, sender);
        let me: FormantPathEditor = dg.como();
        if me.soundArea().si() { me.soundArea().functionChanged(Daata::default()) }
        me.formantPathArea().functionChanged(Daata::default());
        match FormantPath_extractFormant(&me.formantPath()) { Ok(f) => me.formantPathArea().d_formant = f.into(), Err(e) => Melder_flushError(&e, "") }
        if me.textGridArea().si() { me.textGridArea().functionChanged(Daata::default()) }
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: FormantPathEditor = dg.como();
        let (mut onda, mut formantes, mut rejilla) = (me.soundArea(), me.formantPathArea(), me.textGridArea());
        match (onda.si(), rejilla.si()) {
            (true, true) => { onda.setGlobalYRange_fraction(0.7, 1.0); formantes.setGlobalYRange_fraction(0.2, 0.7); rejilla.setGlobalYRange_fraction(0.0, 0.2) }
            (true, false) => { onda.setGlobalYRange_fraction(0.6, 1.0); formantes.setGlobalYRange_fraction(0.0, 0.6) }
            (false, true) => { formantes.setGlobalYRange_fraction(0.3, 1.0); rejilla.setGlobalYRange_fraction(0.0, 0.3) }
            _ => formantes.setGlobalYRange_fraction(0.1, 1.0),
        }
    }
    fn v_draw(&self, dg: DataGui) {
        let me: FormantPathEditor = dg.como();
        if me.soundArea().si() { SoundEditor_dibuja(me.soundArea(), me.analisis()) } else {
            FunctionArea_prepareCanvas(me.formantPathArea());
            me.formantPathArea().v_draw_analysis_formants()
        }
        if me.textGridArea().si() { FunctionArea_drawOne(me.textGridArea()) }
    }
    fn v_hasSelectionViewer(&self, _: DataGui) -> bool { true }
    fn v_drawSelectionViewer(&self, dg: DataGui) {
        thread_local! { static PREVIA: Cell<(f64, f64)> = const { Cell::new((0.0, 0.0)) }; }
        let mut me: FormantPathEditor = dg.como();
        let g = me.graphics;
        Graphics_setColour(g, Melder_WHITE);
        Graphics_fillRectangle(g, 0.0, 1.0, 0.0, 1.0);
        Graphics_setColour(g, Melder_BLACK);
        Graphics_setFontSize(g, 10.0);
        Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_HALF);
        let (startTime, endTime) = seleccion_o_ventana(me);
        if (startTime, endTime) != PREVIA.get() { me.selectedCandidate = 0 }
        Graphics_setWindow(g, 0.0, 1.0, 0.0, 1.0);
        Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_BOTTOM);
        Graphics_text(g, 0.5, 1.0, &cat!("Coefficients by track: ", me.iS("modeler_numberOfParametersPerTrack")));
        let area = me.formantPathArea();
        let r = con_graficos(g, |g| {
            g.Graphics_setInner();
            rejilla(me, g, MelderColour_fromColourName(&area.iS("formant_path_oddColour")), MelderColour_fromColourName(&area.iS("formant_path_evenColour")))?;
            g.Graphics_unsetInner();
            Ok(())
        });
        if let Err(e) = r { Melder_flushError(&e, "") }
        if me.selectedCandidate == 0 { me.selectedCandidate = FormantPath_getUniqueCandidateInInterval(&me.formantPath(), startTime, endTime) }
        PREVIA.set((startTime, endTime))
    }
    fn v_drawRealTimeSelectionViewer(&self, dg: DataGui, _time: f64) { dg.v_drawSelectionViewer() }
    fn v_clickSelectionViewer(&self, dg: DataGui, xWC: f64, yWC: f64) {
        let me: FormantPathEditor = dg.como();
        let (mut numberOfRows, mut numberOfColumns) = (0, 0);
        getGridLayout(me.formantPath().formantCandidates.at.len() as i64, Some(&mut numberOfRows), Some(&mut numberOfColumns));
        if let Err(e) = FormantPathEditor_effectuateCandidateSelection(me, getGridCellIndex(xWC, yWC, numberOfRows, numberOfColumns)) { return Melder_flushError(&e, "") }
        FunctionEditor_redraw(me.into());
        Editor_broadcastDataChanged(me)
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let mut me: FormantPathEditor = dg.como();
        if me.soundArea().nulo() { return Ok(()) }
        if !me.clickWasModifiedByShiftKey { return SoundArea_play(me.soundArea(), startTime, endTime) }
        Sound_playPart(&FormantPathEditor_getResynthesis(me, startTime, endTime)?, startTime, endTime, avisa(me));
        me.clickWasModifiedByShiftKey = false;
        Ok(())
    }
    fn v_hasText(&self, _: DataGui) -> bool { false }
    fn v_updateText(&self, _: DataGui) {}
    fn v_selectionViewerName(&self, _: DataGui) -> &'static str { "Formant candidates" }
    fn v_drawLegends(&self, dg: DataGui) {
        let me: FormantPathEditor = dg.como();
        let (you, onda, tiers) = (me.formantPathArea(), me.soundArea(), me.textGridArea());
        if you.endWindow() - you.startWindow() <= you.iR("longestAnalysis") {
            let si = |p: &str, x: String| if you.iB(p) { x } else { String::new() };
            FunctionArea_drawLegend(you, &[
                (&si("spectrogram_show", cat!(FunctionArea_legend_GREYS, " %%derived spectrogram")), por(1.2, Melder_BLACK)),
                (&si("intensity_show", cat!(FunctionArea_legend_LINES, " %%derived intensity")), por(1.2, Melder_GREEN)),
                (&si("pitch_show", cat!(FunctionArea_legend_LINES_SPECKLES, " %%derived pitch")), por(1.2, Melder_BLUE)),
                (&cat!(FunctionArea_legend_SPECKLES, " ##modifiable FormantPath"), por(1.2, Melder_RED)),
            ])
        }
        if onda.si() { FunctionArea_drawLegend(onda, &[(&cat!(FunctionArea_legend_WAVEFORM, " %%non-modifiable copy of sound"), DataGui_defaultForegroundColour(onda, false))]) }
        if tiers.si() { FunctionArea_drawLegend(tiers, &[(&cat!(FunctionArea_legend_TEXTGRID, " %%non-modifiable copy of TextGrid"), DataGui_defaultForegroundColour(tiers, false))]) }
    }
    fn v_createMenus(&self, dg: DataGui) {
        let me: FormantPathEditor = dg.como();
        cFunctionEditor.v_createMenus(dg);
        let menu = Editor_addMenu(me, "Candidates", 0);
        EditorMenu_addCommand(menu, "Candidate modelling settings...", 0, cb!(menu_cb_candidate_modellingSettings));
        EditorMenu_addCommand(menu, "Advanced candidate drawing settings...", 0, cb!(menu_cb_AdvancedCandidateDrawingSettings));
        EditorMenu_addCommand(menu, "- Draw candidates to picture window:", 0, None);
        EditorMenu_addCommand(menu, "Draw visible candidates...", 1, cb!(menu_cb_DrawVisibleCandidates));
        EditorMenu_addCommand(menu, "- Select candidates:", 0, None);
        EditorMenu_addCommand(menu, "Select candidate with lowest stress", 1, cb!(menu_cb_selectCandidateWithlowestStress));
        EditorMenu_addCommand(menu, "Find path...", 1, cb!(menu_cb_candidates_FindPath));
        EditorMenu_addCommand(menu, "- Query candidates:", 0, None);
        EditorMenu_addCommand(menu, "Get ceiling of candidate", 1, cb!(INFO_DATA__ceilingOfCandidate));
        EditorMenu_addCommand(menu, "Stress of fits listing", 1, cb!(INFO_DATA__stressOfFitsListing));
        if me.soundArea().si() {
            EditorMenu_addCommand(menu, "- Candidate resynthesis:", 0, None);
            EditorMenu_addCommand(menu, "Play resynthesis", 1, cb!(menu_cb_play_resynthesis));
            EditorMenu_addCommand(menu, "Extract resynthesis", 1, cb!(menu_cb_extract_resynthesis));
        }
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cFunctionEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "FormantPathEditor help", '?' as u32, cb!(|_: FormantPathEditor, _, _| { Melder_help("FormantPathEditor"); Ok(()) }));
        EditorMenu_addCommand(menu, "About special symbols", 0, cb!(|_: FormantPathEditor, _, _| { Melder_help("Special symbols"); Ok(()) }));
        EditorMenu_addCommand(menu, "Phonetic symbols", 0, cb!(|_: FormantPathEditor, _, _| { Melder_help("Phonetic symbols"); Ok(()) }));
        EditorMenu_addCommand(menu, "About text styles", 0, cb!(|_: FormantPathEditor, _, _| { Melder_help("Text styles"); Ok(()) }));
    }
}
