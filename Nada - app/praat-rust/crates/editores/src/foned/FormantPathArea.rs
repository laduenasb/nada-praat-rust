// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/FormantPathArea (.h y .cpp): los formantes de un FormantPath, con el techo elegido en cada intervalo.
//! Copyright (C) 2020-2025 David Weenink, 2022-2024 Paul Boersma. Traducido de Praat 7.0.04.
use crate::*;
use praat_algoritmos::lpc::FormantPath::{FormantPath_extractFormant, FormantPath_getCandidateAtTime};
use praat_graficos::base::MelderColour_fromColourName;
use praat_graficos::fon::{Formant_drawSpeckles, Formant_drawSpeckles_inside};
use praat_objetos::clases::{FormantPath, IntervalTier};
use praat_objetos::enums as ek;
use praat_ordenes::fon::{Formant_getValueAtTime, IntervalTier_timeToHighIndex, IntervalTier_timeToLowIndex, Sampled_getWindowSamples, Sampled_indexToX};

editor! { structFormantPathArea as FormantPathArea : structSoundAnalysisArea => structSoundAnalysisArea, structFunctionArea, structDataGui ; { formantPathAnalysisParametersKnown: bool = false } }
impl structFormantPathArea {
    /// _formantPath es el dato de la ventana.
    pub fn formantPath(&self) -> Yo<FormantPath> { self.functionEditor().data().como() }
}
pub fn FormantPathArea_create(editable: bool, sound: Option<&dyn Data>, boss: impl Into<Editor>) -> FormantPathArea {
    SoundArea_create_de(if sound.is_some() { &cFormantPathArea as &dyn Clase } else { &cFormantPathArea_without_Sound }, structFormantPathArea::default(), editable, sound, boss)
}
fn FormantPathArea_drawCeilings(me: FormantPathArea, tmin: f64, tmax: f64, fmin: f64, fmax: f64) {
    let (g, formantPath) = (me.graphics(), me.formantPath());
    let intervalTier: &IntervalTier = formantPath.path.as_ref().and_then(|p| p.tiers.as_ref()).and_then(|t| t.items[0].as_any().downcast_ref()).expect("IntervalTier");
    let (minIndex, maxIndex) = (IntervalTier_timeToLowIndex(intervalTier, tmin), IntervalTier_timeToHighIndex(intervalTier, tmax));
    Melder_assert(minIndex > 0 && maxIndex > 0);
    Graphics_setWindow(g, tmin, tmax, fmin, fmax);
    Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_BASELINE);
    Graphics_setColour(g, Melder_RED);
    Graphics_setLineWidth(g, 3.0);
    for iint in minIndex..=maxIndex {
        let textInterval = &intervalTier.intervals.at[iint as usize - 1];
        let Some(label) = textInterval.text.as_deref() else { continue };
        let index = praat_algoritmos::lpc::FormantPath::atoi(label);
        if index > 0 && index <= formantPath.ceilings.len() as i64 {
            let ceiling = formantPath.ceilings[index as usize - 1];
            let xfrom = if textInterval.xmin < tmin { tmin } else { textInterval.xmin };
            let xto = if tmax < textInterval.xmax { tmax } else { textInterval.xmax };
            if ceiling < fmax {
                Graphics_line(g, xfrom, ceiling, xto, ceiling);
                Graphics_text(g, 0.5 * (xfrom + xto), ceiling + 50.0, &Melder_fixed(ceiling, 0))
            } else {
                Graphics_line(g, xfrom, fmax, xto, fmax)
            }
        }
    }
    Graphics_setLineWidth(g, 1.0)
}
fn menu_cb_FormantSettings(mut me: FormantPathArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Formant analysis settings...", Some("Sound: To FormantPath (burg)..."))? {
        cmd.REAL("timeStep", "Time step (s)", me.dS("formant_path_timeStep"))?;
        cmd.POSITIVE("maximumNumberOfFormants", "Max. number of formants", me.dS("formant_path_maximumNumberOfFormants"))?;
        cmd.REAL("middleFormantCeiling", "Middle formant ceiling (Hz)", me.dS("formant_path_middleFormantCeiling"))?;
        cmd.POSITIVE("windowLength", "Window length (s)", me.dS("formant_path_windowLength"))?;
        cmd.POSITIVE("preEmphasisFrom", "Pre-emphasis from (Hz)", me.dS("formant_path_preEmpasisFrom"))?;
        cmd.COMMENT("The maximum and minimum ceiling frequencies are determined as:")?;
        cmd.COMMENT(" middleFormantCeiling * exp(+/- ceilingStepSize * numberOfStepsUpDown).")?;
        cmd.POSITIVE("ceilingStepSize", "Ceiling step size", me.dS("formant_path_ceilingStepSize"))?;
        cmd.NATURAL("numberOfStepsUpDown", "Number of steps up / down", me.dS("formant_path_numberOfStepsUpDown"))?;
        cmd.EDITOR_OK();
    }
    const CAMPOS: [(&str, &str); 6] = [("timeStep", "timeStep"), ("maximumNumberOfFormants", "maximumNumberOfFormants"), ("middleFormantCeiling", "middleFormantCeiling"), ("windowLength", "windowLength"), ("preEmphasisFrom", "preEmpasisFrom"), ("ceilingStepSize", "ceilingStepSize")];
    if e.menu() {
        for (campo, pref) in CAMPOS { cmd.SET_REAL(campo, me.iR(&cat!("formant_path_", pref))) }
        cmd.SET_INTEGER("numberOfStepsUpDown", me.iI("formant_path_numberOfStepsUpDown"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    if me.sound().nulo() { return throw("There is no sound to analyze.") }
    let [timeStep, maximumNumberOfFormants, middleFormantCeiling, windowLength, preEmphasisFrom, ceilingStepSize] = CAMPOS.map(|(campo, _)| v.real(campo));
    for (campo, pref) in CAMPOS { me.setInstancePref(&cat!("formant_path_", pref), v.real(campo)) }
    let numberOfStepsUpDown = v.entero("numberOfStepsUpDown");
    me.setInstancePref("formant_path_numberOfStepsUpDown", numberOfStepsUpDown);
    let result = praat_ordenes::dw::Sound_to_FormantPath_burg(&me.sound(), timeStep, maximumNumberOfFormants, middleFormantCeiling, windowLength, preEmphasisFrom, ceilingStepSize, numberOfStepsUpDown)?;
    let mut formantPath = me.formantPath();
    (formantPath.nx, formantPath.dx, formantPath.x1) = (result.nx, result.dx, result.x1);
    formantPath.formantCandidates = result.formantCandidates;
    formantPath.ceilings = result.ceilings;
    formantPath.path = result.path;
    me.formantPathAnalysisParametersKnown = true;
    me.d_formant = FormantPath_extractFormant(&formantPath)?.into();
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_FormantDisplaySettings(me: FormantPathArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Formant colour settings", None)? {
        cmd.REAL("dynamicRange", "Dynamic range (dB)", me.dS("formant_dynamicRange"))?;
        cmd.POSITIVE("dotSize", "Dot size (mm)", me.dS("formant_dotSize"))?;
        cmd.WORD("oddPathColour", "Dots in F1, F3, F5", me.dS("formant_path_oddColour"))?;
        cmd.WORD("evenPathColour", "Dots in F2, F4", me.dS("formant_path_evenColour"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("dynamicRange", me.iR("formant_dynamicRange"));
        cmd.SET_REAL("dotSize", me.iR("formant_dotSize"));
        cmd.SET_STRING("oddPathColour", &me.iS("formant_path_oddColour"));
        cmd.SET_STRING("evenPathColour", &me.iS("formant_path_evenColour"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    me.setInstancePref("formant_dynamicRange", v.real("dynamicRange"));
    me.setInstancePref("formant_dotSize", v.real("dotSize"));
    me.setInstancePref("formant_path_oddColour", v.texto("oddPathColour"));
    me.setInstancePref("formant_path_evenColour", v.texto("evenPathColour"));
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_DrawVisibleFormantContour(me: FormantPathArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Draw visible formant contour", None)? {
        me.v_form_pictureWindow(cmd)?;
        me.v_form_pictureMargins(cmd)?;
        me.v_form_pictureSelection(cmd)?;
        cmd.BOOLEAN("garnish", "Garnish", true)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        me.v_ok_pictureWindow(cmd);
        me.v_ok_pictureMargins(cmd);
        me.v_ok_pictureSelection(cmd);
        cmd.SET_BOOLEAN("garnish", me.iB("formant_picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.v_do_pictureMargins(cmd, &v);
    me.v_do_pictureSelection(cmd, &v);
    me.setInstancePref("formant_picture_garnish", garnish);
    if !me.iB("formant_show") { return throw("No formant contour is visible.\nFirst choose \"Show formants\" from the Formants menu.") }
    DataGui_pinta(me, |g| {
        Formant_drawSpeckles(&me.d_formant, g, me.startWindow(), me.endWindow(), me.iR("spectrogram_viewTo"), me.iR("formant_dynamicRange"), garnish)?;
        FunctionArea_garnishPicture(me, g);
        Ok(())
    })
}
fn menu_cb_showFormants(me: FormantPathArea, _: EditorCommand, _: Envio) -> R<()> {
    me.setInstancePref("formant_show", !me.iB("formant_show"));
    GuiMenuItem_check(me.formantToggle, me.iB("formant_show"));
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn INFO_EDITOR__formantListing(me: FormantPathArea, cmd: EditorCommand, _: Envio) -> R<()> {
    let (startTime, endTime) = (me.startSelection(), me.endSelection());
    let fila = |t: f64| -> R<()> {
        let mut linea = Melder_fixed(t, 6).to_string();
        for i in 1..=4 { linea += &cat!("   ", Melder_fixed(Formant_getValueAtTime(&me.d_formant, i, t, ek::kFormant_unit::HERTZ)?, 6)) }
        MelderInfo_writeLine(&linea);
        Ok(())
    };
    MelderInfo_open();
    MelderInfo_writeLine("Time_s   F1_Hz   F2_Hz   F3_Hz   F4_Hz");
    if startTime == endTime { fila(startTime)? } else {
        let (mut i1, mut i2) = (0, 0);
        Sampled_getWindowSamples(&me.d_formant, startTime, endTime, &mut i1, &mut i2);
        for i in i1..=i2 { fila(Sampled_indexToX(&me.d_formant, i))? }
    }
    MelderInfo_close();
    cmd.INFO_END();
    Ok(())
}
pub struct claseFormantPathArea; pub const cFormantPathArea: claseFormantPathArea = claseFormantPathArea;
impl Clase for claseFormantPathArea {
    fn nombre(&self) -> &'static str { "FormantPathArea" }
    fn madre(&self) -> &'static dyn Clase { &cSoundAnalysisArea }
    fn maximumInitialLengthOfWindow(&self, _: DataGui) -> f64 { 5.0 }
    fn v_formantsInfo(&self, dg: DataGui) {
        let me: FormantPathArea = dg.como();
        let di = |s: &str| MelderInfo_writeLine(s);
        let entero = |x: f64| Melder_iround(x).unwrap_or(0);
        let p = |n: &str| me.iR(&cat!("formant_path_", n));
        di(&cat!("Formant show: ", me.iB("formant_show")));
        if me.formantPathAnalysisParametersKnown {
            di("Formant analysis parameters are known from the last analysis within the editor");
            di(&cat!("Formant time step: ", p("timeStep"), " seconds"));
            di(&cat!("Formant window length: ", p("windowLength"), " seconds"));
            di(&cat!("Formant number of poles: ", entero(2.0 * p("maximumNumberOfFormants"))));
            di(&cat!("Formant middle ceiling: ", p("middleFormantCeiling"), " Hertz"));
            di(&cat!("Formant ceiling step size: ", p("ceilingStepSize")));
            di(&cat!("Formant number of steps up / down: ", me.iI("formant_path_numberOfStepsUpDown")));
            di(&cat!("Formant dynamic range: ", me.iR("formant_dynamicRange"), " dB"));
            di(&cat!("Formant dot size: ", me.iR("formant_dotSize"), " mm"));
            di(&cat!("Formant method: ", kSoundAnalysisArea_formant_analysisMethod::E.texto(me.iE("formant_path_method"))));
            di(&cat!("Formant pre-emphasis from: ", p("preEmpasisFrom"), " Hz"))
        } else {
            let formantPath = me.formantPath();
            let ceilings = &formantPath.ceilings;
            let formant = &formantPath.formantCandidates.at[0];
            di("Formant analysis parameters could only be approximated from the FormantPath");
            di(&cat!("Formant time step: ", formantPath.dx, " seconds"));
            let duration = formantPath.xmax - formantPath.xmin;
            let approximateWindowDuration = 0.5 * (-(formantPath.nx as f64)).mul_add(formantPath.dx, duration);
            di(&cat!("Formant window length: > ", approximateWindowDuration, " seconds"));
            let numberOfPoles = 2 * formant.maxnFormants as i64;
            di(&cat!("Formant number of poles: ", numberOfPoles, " or ", numberOfPoles + 1));
            let middleCeilingIndex = (ceilings.len() + 1) / 2;
            let middleCeiling = ceilings[middleCeilingIndex - 1];
            di(&cat!("Formant middle ceiling: ", middleCeiling, " Hertz"));
            di(&cat!("Formant ceiling step size: ", ceilings.get(middleCeilingIndex).map_or(undefined, |c| praat_numeros::cmath::log(c / middleCeiling))));
            di(&cat!("Formant number of steps up / down: ", middleCeilingIndex as i64 - 1));
            di(&cat!("Formant dynamic range: ", me.iR("formant_dynamicRange"), " dB"));
            di(&cat!("Formant dot size: ", me.iR("formant_dotSize"), " mm"));
            di("Formant method: unknown");
            di("Formant pre-emphasis from: unknown")
        }
    }
    /// Un clic junto a la línea de un techo elige todo su intervalo.
    fn v_mouse(&self, dg: DataGui, event: &GuiDrawingArea_MouseEvent, x_world: f64, localY_fraction: f64) -> R<bool> {
        let me: FormantPathArea = dg.como();
        let (fmin, fmax) = (me.iR("spectrogram_viewFrom"), me.iR("spectrogram_viewTo"));
        let frequencyAtClickPoint = localY_fraction.mul_add(fmax - fmin, fmin);
        let (tmin, tmax, candidate) = FormantPath_getCandidateAtTime(&me.formantPath(), x_world);
        if candidate > 0 {
            let ceilingFrequency = me.formantPath().ceilings[candidate as usize - 1];
            if ((ceilingFrequency - frequencyAtClickPoint) / (fmax - fmin)).abs() < 0.02 {
                me.setSelection(tmin, tmax);
                return Ok(true)
            }
        }
        Ok(FunctionEditor_defaultMouseInWideDataView(me.functionEditor(), event, x_world))
    }
    fn v_draw_analysis_formants(&self, dg: DataGui) {
        let me: FormantPathArea = dg.como();
        if !me.iB("formant_show") { return }
        let g = me.graphics();
        Graphics_setColour(g, Melder_RED);
        Graphics_setSpeckleSize(g, me.iR("formant_dotSize"));
        let (oddColour, evenColour) = (MelderColour_fromColourName(&me.iS("formant_path_oddColour")), MelderColour_fromColourName(&me.iS("formant_path_evenColour")));
        let (viewFrom, viewTo) = (me.iR("spectrogram_viewFrom"), me.iR("spectrogram_viewTo"));
        if me.d_formant.si() {
            let _ = con_graficos(g, |g| Formant_drawSpeckles_inside(&me.d_formant, g, me.startWindow(), me.endWindow(), viewFrom, viewTo, me.iR("formant_dynamicRange"), oddColour, evenColour, true));
        }
        Graphics_setColour(g, Melder_PINK);
        FormantPathArea_drawCeilings(me, me.startWindow(), me.endWindow(), viewFrom, viewTo);
        Graphics_setColour(g, Melder_BLACK)
    }
    fn v_createMenuItems_formant(&self, dg: DataGui, menu: EditorMenu) {
        let mut me: FormantPathArea = dg.como();
        me.formantToggle = FunctionAreaMenu_addCommand(menu, "Show formants", GuiMenu_CHECKBUTTON | (if me.iB("formant_show") { GuiMenu_TOGGLE_ON } else { 0 }), cb!(menu_cb_showFormants), me);
        FunctionAreaMenu_addCommand(menu, "Formant analysis settings...", 0, cb!(menu_cb_FormantSettings), me);
        FunctionAreaMenu_addCommand(menu, "Formant display settings...", 0, cb!(menu_cb_FormantDisplaySettings), me);
        FunctionAreaMenu_addCommand(menu, "Draw visible formant contour...", 0, cb!(menu_cb_DrawVisibleFormantContour), me);
        FunctionAreaMenu_addCommand(menu, "Formant listing", 0, cb!(INFO_EDITOR__formantListing), me);
    }
    /// Todo menos los formantes.
    fn v_reset_analysis(&self, dg: DataGui) {
        let mut me: FormantPathArea = dg.como();
        me.d_spectrogramList.reset();
        me.d_pitch.reset();
        me.d_intensity.reset();
        me.d_pulses.reset()
    }
}
pub struct claseFormantPathArea_without_Sound; pub const cFormantPathArea_without_Sound: claseFormantPathArea_without_Sound = claseFormantPathArea_without_Sound;
impl Clase for claseFormantPathArea_without_Sound {
    fn nombre(&self) -> &'static str { "FormantPathArea_without_Sound" }
    fn madre(&self) -> &'static dyn Clase { &cFormantPathArea }
    fn v_hasSpectrogram(&self, _: DataGui) -> bool { false }
    fn v_hasPitch(&self, _: DataGui) -> bool { false }
    fn v_hasIntensity(&self, _: DataGui) -> bool { false }
    fn v_hasPulses(&self, _: DataGui) -> bool { false }
}
