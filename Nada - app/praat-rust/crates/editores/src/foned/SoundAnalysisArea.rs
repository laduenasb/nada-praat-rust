// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/SoundAnalysisArea.h y foned/SoundAnalysisArea.cpp: el espectrograma, el tono, la intensidad, los formantes y los pulsos de un Sound.
//! Copyright (C) 1992-2005,2007-2024,2026 Paul Boersma (SoundAnalysisArea.h), 1992-2026 Paul Boersma, 2026 yjzxkxdn (spectrogram colour schemes) (SoundAnalysisArea.cpp).
//!
use crate::*;
use praat_interprete::anfitrion::Anfitrion;
use praat_objetos::clases::{Formant, Intensity, Pitch, PointProcess, Sound, Spectrogram, SpectrogramList};
use praat_graficos::fon::{Formant_drawSpeckles, Formant_drawSpeckles_inside, Intensity_draw, Intensity_drawInside, Pitch_draw, Pitch_drawInside, SpectrogramList_paint, SpectrogramList_paintInside};
use praat_graficos::base::Function_getUnitText;
use praat_ordenes::fon::{Formant_getBandwidthAtTime, Formant_getMean, Formant_getValueAtTime, Function_convertStandardToSpecialUnit, Function_convertToNonlogarithmic, Function_intersectRangeWithDomain, Function_isUnitLogarithmic, Intensity_getAverage, Matrix_getValueAtXY, Pitch_getMaximum, Pitch_getMaximumAndTime, Pitch_getMean, Pitch_getMinimum, Pitch_getMinimumAndTime, Pitch_getValueAtTime, PointProcess_getHighIndex, PointProcess_getLowIndex, Sampled_getValueAtSample, Sampled_getWindowSamples, Sampled_indexToX, Sound_Pitch_PointProcess_voiceReport, Sound_Pitch_to_PointProcess_cc, Sound_extractChannel, Sound_extractPart, Sound_multiplyByWindow, Sound_to_Formant_any, Sound_to_Intensity, Sound_to_Pitch_filteredAc, Sound_to_Pitch_filteredCc, Sound_to_Pitch_rawAc, Sound_to_Pitch_rawCc, Sound_to_Spectrogram_e, Sound_to_Spectrum, Vector_getMaximum, Vector_getMinimum, Vector_getValueAtX, Function_UNIT_TEXT_MENU, Pitch_LEVEL_FREQUENCY, Vector_CHANNEL_1};
use praat_graficos::base::{Melder_graphicalHalf};
use praat_graficos::tiers::{PointProcess_draw};

editor! { structSoundAnalysisArea as SoundAnalysisArea : structFunctionArea => structFunctionArea, structDataGui ; {
    d_spectrogramList: Auto<SpectrogramList> = Default::default(), d_spectrogram_cursor: f64 = 0.0, d_pitch: Auto<Pitch> = Default::default(), d_intensity: Auto<Intensity> = Default::default(), d_formant: Auto<Formant> = Default::default(), d_pulses: Auto<PointProcess> = Default::default(),
    spectrogramToggle: GuiMenuItem = nulo(), pitchToggle: GuiMenuItem = nulo(), intensityToggle: GuiMenuItem = nulo(), formantToggle: GuiMenuItem = nulo(), pulsesToggle: GuiMenuItem = nulo(),
    pitchFilteredAutocorrelationToggle: GuiMenuItem = nulo(), pitchRawCrossCorrelationToggle: GuiMenuItem = nulo(), pitchRawAutocorrelationToggle: GuiMenuItem = nulo(), pitchFilteredCrossCorrelationToggle: GuiMenuItem = nulo(),
} }
impl structSoundAnalysisArea {
    pub fn sound(&self) -> Yo<Sound> { let d = self.data(); if d.es::<Sound>() { d.como() } else { Yo::NULO } }
    pub fn longSound(&self) -> Yo<praat_objetos::longsound::LongSound> { let d = self.data(); if d.es::<praat_objetos::longsound::LongSound>() { d.como() } else { Yo::NULO } }
}
impl SoundAnalysisArea {
    pub fn hasContentToShow(self) -> bool { self.iB("spectrogram_show") || self.iB("pitch_show") || self.iB("intensity_show") || self.iB("formant_show") }
    pub fn hasPulsesToShow(self) -> bool { self.iB("pulses_show") && self.endWindow() - self.startWindow() <= self.iR("longestAnalysis") && self.d_pulses.si() }
    /// DEFINE_dynamic_instancePref_pitch: el nombre de la preferencia según el método elegido.
    fn dinamica(self, setting: &str) -> String {
        use kSoundAnalysisArea_pitch_analysisMethod::*;
        let m = match self.iE("pitch_method") { FILTERED_AUTOCORRELATION => "filteredAC", RAW_CROSS_CORRELATION => "rawCC", RAW_AUTOCORRELATION => "rawAC", FILTERED_CROSS_CORRELATION => "filteredCC", x => panic!("Unknown pitch analysis method {x}.") };
        cat!("pitch_", m, "_", setting)
    }
    pub fn dynamic_instancePref_pitch_floor(self) -> f64 { self.iR(&self.dinamica("floor")) }
    pub fn dynamic_instancePref_pitch_unit(self) -> i32 { self.iE(&self.dinamica("unit")) }
    pub fn dynamic_instancePref_pitch_drawingMethod(self) -> i32 { self.iE(&self.dinamica("drawingMethod")) }
    pub fn dynamic_instancePref_pitch_viewFrom(self) -> f64 { self.iR(&self.dinamica("viewFrom")) }
    pub fn dynamic_instancePref_pitch_viewTo(self) -> f64 { self.iR(&self.dinamica("viewTo")) }
    pub fn dynamic_instancePref_pitch_veryAccurate(self) -> bool { self.iB(&self.dinamica("veryAccurate")) }
    pub fn dynamic_instancePref_pitch_maximumNumberOfCandidates(self) -> i64 { self.iI(&self.dinamica("maximumNumberOfCandidates")) }
    pub fn dynamic_instancePref_pitch_silenceThreshold(self) -> f64 { self.iR(&self.dinamica("silenceThreshold")) }
    pub fn dynamic_instancePref_pitch_voicingThreshold(self) -> f64 { self.iR(&self.dinamica("voicingThreshold")) }
    pub fn dynamic_instancePref_pitch_ceilingOrTop(self) -> f64 {
        use kSoundAnalysisArea_pitch_analysisMethod::*;
        self.iR(&self.dinamica(if matches!(self.iE("pitch_method"), FILTERED_AUTOCORRELATION | FILTERED_CROSS_CORRELATION) { "top" } else { "ceiling" }))
    }
}
pub fn SoundAnalysisArea_create(editable: bool, optionalSoundToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> SoundAnalysisArea { SoundArea_create_de(&cSoundAnalysisArea, structSoundAnalysisArea::default(), editable, optionalSoundToCopy, boss) }
/// Los espectrogramas de la lista, desde 1.
pub fn SpectrogramList_at(me: &SpectrogramList, i: usize) -> &Spectrogram { me.items[i - 1].as_any().downcast_ref().expect("Spectrogram") }
pub fn SoundAnalysisArea_drawDefaultLegends(me: SoundAnalysisArea) {
    if me.hasContentToShow() && me.endWindow() - me.startWindow() <= me.iR("longestAnalysis") {
        let si = |p: &str, x: String| if me.iB(p) { x } else { String::new() };
        FunctionArea_drawLegend(me, &[
            (&si("spectrogram_show", cat!(FunctionArea_legend_GREYS, " %%derived spectrogram")), por(1.2, Melder_BLACK)),
            (&si("formant_show", cat!(FunctionArea_legend_SPECKLES, " %%derived formants")), por(1.2, Melder_RED)),
            (&si("intensity_show", cat!(FunctionArea_legend_LINES, " %%derived intensity")), por(1.2, Melder_GREEN)),
            (&si("pitch_show", cat!(FunctionArea_legend_LINES_SPECKLES, " %%derived pitch")), por(1.2, Melder_BLUE)),
        ])
    }
}
const SoundAnalysisArea_PART_CURSOR: i32 = 1;
const SoundAnalysisArea_PART_SELECTION: i32 = 2;
fn SoundAnalysisArea_partString(part: i32) -> &'static str { ["", "CURSOR", "SELECTION"][part as usize] }
fn SoundAnalysisArea_partString_locative(part: i32) -> &'static str { ["", "at CURSOR", "in SELECTION"][part as usize] }

fn periodsPerAnalysisWindow(mut me: SoundAnalysisArea) -> f64 {
    match me.iE("pitch_method") {
        kSoundAnalysisArea_pitch_analysisMethod::FILTERED_AUTOCORRELATION => {
            return 3.0;
        }
        kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION => {
            return 1.0;
        }
        kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION => {
            return 3.0;
        }
        kSoundAnalysisArea_pitch_analysisMethod::FILTERED_CROSS_CORRELATION => {
            return 1.0;
        }
        _ => {
            panic!("{}", &cat!("Unknown pitch analysis method ", (me.iE("pitch_method") as i32), "."));
        }
    }
}
fn extractSoundOrNull(mut me: SoundAnalysisArea, mut tmin: f64, mut tmax: f64) -> R<Auto<Sound>> {
    let mut sound = Auto::<Sound>::default();
    if me.longSound().si() {
        if Function_intersectRangeWithDomain(&me.longSound(), &mut tmin, &mut tmax) { sound = praat_ordenes::fon::LongSound_extractPart(&me.longSound(), tmin, tmax, true)?.into(); }
    } else if me.sound().si() {
        if Function_intersectRangeWithDomain(&me.sound(), &mut tmin, &mut tmax) {
            sound = Sound_extractPart(&me.sound(), tmin, tmax, ek::kSound_windowShape(kSound_windowShape::RECTANGULAR), 1.0, true)?.into();
        }
    }
    Ok(sound)
}
fn tryToComputeSpectrogram(mut me: SoundAnalysisArea) {
    let margin: f64 = if me.iE("spectrogram_windowShape") == kSound_to_Spectrogram_windowShape::GAUSSIAN { me.iR("spectrogram_windowLength") } else { 0.5 * me.iR("spectrogram_windowLength") };
    let r = praat_melder::progreso::sin_progreso(|| -> R<()> {
        let mut sound = extractSoundOrNull(me, me.startWindow() - margin, me.endWindow() + margin)?;
        if sound.nulo() { return Ok(()); }
        me.d_spectrogramList = SpectrogramList::default().into();
        if sound.ny == 3 && me.iB("spectrogram_threeChannelsIsRGB") {
            for ichan in 1..=3 {
                let mut channel = Sound_extractChannel(&sound.get(), ichan)?;
                let mut spectrogram = Sound_to_Spectrogram_e(&channel, me.iR("spectrogram_windowLength"), me.iR("spectrogram_viewTo"), (me.endWindow() - me.startWindow()) / me.iI("spectrogram_timeSteps") as f64, me.iR("spectrogram_viewTo") / me.iI("spectrogram_frequencySteps") as f64, ek::kSound_to_Spectrogram_windowShape(me.iE("spectrogram_windowShape")), 8.0, 8.0)?;
                spectrogram.xmin = me.startWindow();
                spectrogram.xmax = me.endWindow();
                me.d_spectrogramList.items.push(Box::new(spectrogram));
            }
        } else {
            let mut spectrogram = Sound_to_Spectrogram_e(&sound.get(), me.iR("spectrogram_windowLength"), me.iR("spectrogram_viewTo"), (me.endWindow() - me.startWindow()) / me.iI("spectrogram_timeSteps") as f64, me.iR("spectrogram_viewTo") / me.iI("spectrogram_frequencySteps") as f64, ek::kSound_to_Spectrogram_windowShape(me.iE("spectrogram_windowShape")), 8.0, 8.0)?;
            me.d_spectrogramList.items.push(Box::new(spectrogram));
        }
        Ok(())
    });
    if let Err(e) = r {
        me.d_spectrogramList.reset();
    }
}
fn tryToComputePitch(mut me: SoundAnalysisArea) {
    let margin: f64 = (if me.dynamic_instancePref_pitch_veryAccurate() { 3.0 } else { 1.5 }) / me.dynamic_instancePref_pitch_floor();
    let r = praat_melder::progreso::sin_progreso(|| -> R<()> {
        let mut sound = extractSoundOrNull(me, me.startWindow() - margin, me.endWindow() + margin)?;
        if sound.nulo() { return Ok(()); }
        let pitchTimeStep: f64 = if me.iE("timeStepStrategy") == kSoundAnalysisArea_timeStepStrategy::FIXED_ { me.iR("fixedTimeStep") } else if me.iE("timeStepStrategy") == kSoundAnalysisArea_timeStepStrategy::VIEW_DEPENDENT { (me.endWindow() - me.startWindow()) / me.iI("numberOfTimeStepsPerView") as f64 } else { 0.0 };
        if me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::FILTERED_AUTOCORRELATION {
            me.d_pitch = Sound_to_Pitch_filteredAc(&sound.get(), pitchTimeStep, me.iR("pitch_filteredAC_floor"), me.iR("pitch_filteredAC_top"), me.iI("pitch_filteredAC_maximumNumberOfCandidates"), me.iB("pitch_filteredAC_veryAccurate"), me.iR("pitch_filteredAC_attenuationAtTop"), me.iR("pitch_filteredAC_silenceThreshold"), me.iR("pitch_filteredAC_voicingThreshold"), me.iR("pitch_filteredAC_octaveCost"), me.iR("pitch_filteredAC_octaveJumpCost"), me.iR("pitch_filteredAC_voicedUnvoicedCost"))?.into();
        } else if me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION {
            me.d_pitch = Sound_to_Pitch_rawCc(&sound.get(), pitchTimeStep, me.iR("pitch_rawCC_floor"), me.iR("pitch_rawCC_ceiling"), me.iI("pitch_rawCC_maximumNumberOfCandidates"), me.iB("pitch_rawCC_veryAccurate"), me.iR("pitch_rawCC_silenceThreshold"), me.iR("pitch_rawCC_voicingThreshold"), me.iR("pitch_rawCC_octaveCost"), me.iR("pitch_rawCC_octaveJumpCost"), me.iR("pitch_rawCC_voicedUnvoicedCost"))?.into();
        } else if me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION {
            me.d_pitch = Sound_to_Pitch_rawAc(&sound.get(), pitchTimeStep, me.iR("pitch_rawAC_floor"), me.iR("pitch_rawAC_ceiling"), me.iI("pitch_rawAC_maximumNumberOfCandidates"), me.iB("pitch_rawAC_veryAccurate"), me.iR("pitch_rawAC_silenceThreshold"), me.iR("pitch_rawAC_voicingThreshold"), me.iR("pitch_rawAC_octaveCost"), me.iR("pitch_rawAC_octaveJumpCost"), me.iR("pitch_rawAC_voicedUnvoicedCost"))?.into();
        } else if me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::FILTERED_CROSS_CORRELATION {
            me.d_pitch = Sound_to_Pitch_filteredCc(&sound.get(), pitchTimeStep, me.iR("pitch_filteredCC_floor"), me.iR("pitch_filteredCC_top"), me.iI("pitch_filteredCC_maximumNumberOfCandidates"), me.iB("pitch_filteredCC_veryAccurate"), me.iR("pitch_filteredCC_attenuationAtTop"), me.iR("pitch_filteredCC_silenceThreshold"), me.iR("pitch_filteredCC_voicingThreshold"), me.iR("pitch_filteredCC_octaveCost"), me.iR("pitch_filteredCC_octaveJumpCost"), me.iR("pitch_filteredCC_voicedUnvoicedCost"))?.into();
        } else {
            panic!("{}", &cat!("Unknown pitch method ", (me.iE("pitch_method") as i32), "."));
        }
        me.d_pitch.xmin = me.startWindow();
        me.d_pitch.xmax = me.endWindow();
        Ok(())
    });
    if let Err(e) = r {
        me.d_pitch.reset();
    }
}
fn tryToComputeIntensity(mut me: SoundAnalysisArea) {
    let margin: f64 = 3.2 / me.dynamic_instancePref_pitch_floor();
    let r = praat_melder::progreso::sin_progreso(|| -> R<()> {
        let mut sound = extractSoundOrNull(me, me.startWindow() - margin, me.endWindow() + margin)?;
        if sound.nulo() { return Ok(()); }
        me.d_intensity = Sound_to_Intensity(&sound.get(), me.dynamic_instancePref_pitch_floor(), if me.endWindow() - me.startWindow() > me.iR("longestAnalysis") { (me.endWindow() - me.startWindow()) / 100.0 } else { 0.0 }, me.iB("intensity_subtractMeanPressure"))?.into();
        me.d_intensity.xmin = me.startWindow();
        me.d_intensity.xmax = me.endWindow();
        Ok(())
    });
    if let Err(e) = r {
        me.d_intensity.reset();
    }
}
fn tryToComputeFormants(mut me: SoundAnalysisArea) {
    let margin: f64 = me.iR("formant_windowLength");
    let r = praat_melder::progreso::sin_progreso(|| -> R<()> {
        let mut sound = if me.endWindow() - me.startWindow() > me.iR("longestAnalysis") { extractSoundOrNull(me, 0.5 * (me.startWindow() + me.endWindow() - me.iR("longestAnalysis")) - margin, 0.5 * (me.startWindow() + me.endWindow() + me.iR("longestAnalysis")) + margin)? } else { extractSoundOrNull(me, me.startWindow() - margin, me.endWindow() + margin)? };
        if sound.nulo() { return Ok(()); }
        let formantTimeStep: f64 = if me.iE("timeStepStrategy") == kSoundAnalysisArea_timeStepStrategy::FIXED_ { me.iR("fixedTimeStep") } else if me.iE("timeStepStrategy") == kSoundAnalysisArea_timeStepStrategy::VIEW_DEPENDENT { (me.endWindow() - me.startWindow()) / me.iI("numberOfTimeStepsPerView") as f64 } else { 0.0 };
        me.d_formant = Sound_to_Formant_any(&sound.get(), formantTimeStep, Melder_iround(me.iR("formant_numberOfFormants") * 2.0)?, me.iR("formant_ceiling"), me.iR("formant_windowLength"), (me.iE("formant_method") as i64), me.iR("formant_preemphasisFrom"), 50.0)?.into();
        me.d_formant.xmin = me.startWindow();
        me.d_formant.xmax = me.endWindow();
        Ok(())
    });
    if let Err(e) = r {
        me.d_formant.reset();
    }
}
fn tryToComputePulses(mut me: SoundAnalysisArea) {
    if me.d_pitch.nulo() { tryToComputePitch(me); }
    if me.d_pitch.si() {
        let r = praat_melder::progreso::sin_progreso(|| -> R<()> {
            let mut sound = extractSoundOrNull(me, me.startWindow(), me.endWindow())?;
            if sound.nulo() { return Ok(()); }
            me.d_pulses = Sound_Pitch_to_PointProcess_cc(&sound.get(), &me.d_pitch.get())?.into();
            Ok(())
        });
        if let Err(e) = r {
            me.d_pulses.reset();
        }
    }
}
fn tryToHaveSpectrogram(mut me: SoundAnalysisArea) {
    if me.d_spectrogramList.nulo() && me.endWindow() - me.startWindow() <= me.iR("longestAnalysis") { tryToComputeSpectrogram(me); }
}
fn tryToHavePitch(mut me: SoundAnalysisArea) {
    if me.d_pitch.nulo() && me.endWindow() - me.startWindow() <= me.iR("longestAnalysis") { tryToComputePitch(me); }
}
fn tryToHaveIntensity(mut me: SoundAnalysisArea) {
    if me.d_intensity.nulo() && me.endWindow() - me.startWindow() <= me.iR("longestAnalysis") { tryToComputeIntensity(me); }
}
fn tryToHaveFormants(mut me: SoundAnalysisArea) {
    if me.d_formant.nulo() && me.endWindow() - me.startWindow() <= me.iR("longestAnalysis") { tryToComputeFormants(me); }
}
fn tryToHavePulses(mut me: SoundAnalysisArea) {
    if me.d_pulses.nulo() && me.endWindow() - me.startWindow() <= me.iR("longestAnalysis") { tryToComputePulses(me); }
}
pub fn SoundAnalysisArea_haveVisibleSpectrogram(mut me: SoundAnalysisArea) -> R<()> {
    if !me.iB("spectrogram_show") {
        return throw("No spectrogram is visible.\nFirst choose \"Show spectrogram\" from the Spectrogram menu.");
    }
    tryToHaveSpectrogram(me);
    if me.d_spectrogramList.nulo() { return throw("The spectrogram is not defined at the edge of the sound."); }
    Ok(())
}
pub fn SoundAnalysisArea_haveVisiblePitch(mut me: SoundAnalysisArea) -> R<()> {
    if !me.iB("pitch_show") {
        return throw("No pitch contour is visible.\nFirst choose \"Show pitch\" from the Pitch menu.");
    }
    tryToHavePitch(me);
    if me.d_pitch.nulo() { return throw("The pitch contour is not defined at the edge of the sound."); }
    Ok(())
}
pub fn SoundAnalysisArea_haveVisibleIntensity(mut me: SoundAnalysisArea) -> R<()> {
    if !me.iB("intensity_show") {
        return throw("No intensity contour is visible.\nFirst choose \"Show intensity\" from the Intensity menu.");
    }
    tryToHaveIntensity(me);
    if me.d_intensity.nulo() { return throw("The intensity curve is not defined at the edge of the sound."); }
    Ok(())
}
pub fn SoundAnalysisArea_haveVisibleFormants(mut me: SoundAnalysisArea) -> R<()> {
    if !me.iB("formant_show") {
        return throw("No formant contour is visible.\nFirst choose \"Show formants\" from the Formants menu.");
    }
    tryToHaveFormants(me);
    if me.d_formant.nulo() { return throw("The formants are not defined at the edge of the sound."); }
    Ok(())
}
pub fn SoundAnalysisArea_haveVisiblePulses(mut me: SoundAnalysisArea) -> R<()> {
    if !me.iB("pulses_show") {
        return throw("No pulses are visible.\nFirst choose \"Show pulses\" from the Pulses menu.");
    }
    tryToHavePulses(me);
    if me.d_pulses.nulo() { return throw("The pulses are not defined at the edge of the sound."); }
    Ok(())
}
pub fn SoundAnalysisArea_mouse(mut me: SoundAnalysisArea, event: &GuiDrawingArea_MouseEvent, mut x_world: f64, mut globalY_fraction: f64) -> R<bool> {
    let localY_fraction: f64 = me.y_fraction_globalToLocal(globalY_fraction);
    Ok(me.v_mouse(event, x_world, localY_fraction)?)
}
fn menu_cb_showAnalyses(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Show analyses", None)? {
        cmd.BOOLEAN("showSpectrogram", "Show spectrogram", me.dB("spectrogram_show"))?;
        cmd.BOOLEAN("showPitch", "Show pitch", me.dB("pitch_show"))?;
        cmd.BOOLEAN("showIntensity", "Show intensity", me.dB("intensity_show"))?;
        cmd.BOOLEAN("showFormants", "Show formants", me.dB("formant_show"))?;
        cmd.BOOLEAN("showPulses", "Show pulses", me.dB("pulses_show"))?;
        cmd.POSITIVE("longestAnalysis", "Longest analysis (s)", me.dS("longestAnalysis"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_BOOLEAN("showSpectrogram", me.iB("spectrogram_show"));
        cmd.SET_BOOLEAN("showPitch", me.iB("pitch_show"));
        cmd.SET_BOOLEAN("showIntensity", me.iB("intensity_show"));
        cmd.SET_BOOLEAN("showFormants", me.iB("formant_show"));
        cmd.SET_BOOLEAN("showPulses", me.iB("pulses_show"));
        cmd.SET_REAL("longestAnalysis", me.iR("longestAnalysis"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut showSpectrogram = v.logico("showSpectrogram");
    let mut showPitch = v.logico("showPitch");
    let mut showIntensity = v.logico("showIntensity");
    let mut showFormants = v.logico("showFormants");
    let mut showPulses = v.logico("showPulses");
    let mut longestAnalysis = v.real("longestAnalysis");
    me.setInstancePref("spectrogram_show", showSpectrogram);
    me.setInstancePref("pitch_show", showPitch);
    me.setInstancePref("intensity_show", showIntensity);
    me.setInstancePref("formant_show", showFormants);
    me.setInstancePref("pulses_show", showPulses);
    GuiMenuItem_check(me.spectrogramToggle, showSpectrogram);
    GuiMenuItem_check(me.pitchToggle, showPitch);
    GuiMenuItem_check(me.intensityToggle, showIntensity);
    GuiMenuItem_check(me.formantToggle, showFormants);
    GuiMenuItem_check(me.pulsesToggle, showPulses);
    me.setInstancePref("longestAnalysis", longestAnalysis);
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_timeStepSettings(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Time step settings", Some("Time step settings..."))? {
        cmd.OPTIONMENU_ENUM(&kSoundAnalysisArea_timeStepStrategy::E, "timeStepStrategy", "Time step strategy", me.dE("timeStepStrategy"))?;
        cmd.COMMENT("")?;
        cmd.COMMENT("If the time step strategy is \"fixed\":")?;
        cmd.POSITIVE("fixedTimeStep", "Fixed time step (s)", me.dS("fixedTimeStep"))?;
        cmd.COMMENT("")?;
        cmd.COMMENT("If the time step strategy is \"view-dependent\":")?;
        cmd.NATURAL("numberOfTimeStepsPerView", "Number of time steps per view", me.dS("numberOfTimeStepsPerView"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_ENUM("timeStepStrategy", &kSoundAnalysisArea_timeStepStrategy::E, me.iE("timeStepStrategy"));
        cmd.SET_REAL("fixedTimeStep", me.iR("fixedTimeStep"));
        cmd.SET_INTEGER("numberOfTimeStepsPerView", me.iI("numberOfTimeStepsPerView"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut timeStepStrategy = v.opcion("timeStepStrategy");
    let mut fixedTimeStep = v.real("fixedTimeStep");
    let mut numberOfTimeStepsPerView = v.entero("numberOfTimeStepsPerView");
    me.setInstancePref("timeStepStrategy", timeStepStrategy);
    me.setInstancePref("fixedTimeStep", fixedTimeStep);
    me.setInstancePref("numberOfTimeStepsPerView", numberOfTimeStepsPerView);
    me.d_pitch.reset();
    me.d_formant.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn makeQueriable(mut me: SoundAnalysisArea, mut allowCursor: bool, tmin: &mut f64, tmax: &mut f64) -> R<i32> {
    if me.endWindow() - me.startWindow() > me.iR("longestAnalysis") {
        return throw(cat!("Window too long to show analyses. Zoom in to at most ", Melder_half(me.iR("longestAnalysis")), " seconds or set the \"longest analysis\" to at least ", Melder_half(me.endWindow() - me.startWindow()), " seconds (with \"Show analyses\" in the Analysis menu)."));
    }
    if me.startSelection() == me.endSelection() {
        if allowCursor {
            *tmax = me.startSelection();
            *tmin = *tmax;
            return Ok(SoundAnalysisArea_PART_CURSOR);
        } else {
            return throw("Make a selection first.");
        }
    } else if me.startSelection() < me.startWindow() || me.endSelection() > me.endWindow() {
        return throw(cat!("Command ambiguous: a part of the selection (", me.startSelection(), ", ", me.endSelection(), ") is outside of the window (", me.startWindow(), ", ", me.endWindow(), "). Either zoom or re-select."));
    }
    *tmin = me.startSelection();
    *tmax = me.endSelection();
    Ok(SoundAnalysisArea_PART_SELECTION)
}
fn menu_cb_logSettings(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Log settings", Some("Log files"))? {
        cmd.OPTIONMENU("writeLog1To", "Write log 1 to", 3)?;
        cmd.OPTION("log file only");
        cmd.OPTION("Info window only");
        cmd.OPTION("log file and Info window");
        cmd.OUTFILE("logFile1", "Log file 1:", me.dS("log1_fileName"))?;
        cmd.TEXTFIELD("log1format", "Log 1 format:", me.dS("log1_format"), 3)?;
        cmd.OPTIONMENU("writeLog2To", "Write log 2 to", 3)?;
        cmd.OPTION("log file only");
        cmd.OPTION("Info window only");
        cmd.OPTION("log file and Info window");
        cmd.OUTFILE("logFile2", "Log file 2:", me.dS("log2_fileName"))?;
        cmd.TEXTFIELD("log2format", "Log 2 format:", me.dS("log2_format"), 3)?;
        cmd.OUTFILE("logScript3", "Log script 3:", me.dS("logScript3"))?;
        cmd.OUTFILE("logScript4", "Log script 4:", me.dS("logScript4"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_OPTION("writeLog1To", me.iB("log1_toLogFile") as i32 + 2 * me.iB("log1_toInfoWindow") as i32);
        cmd.SET_STRING("logFile1", &me.iS("log1_fileName"));
        cmd.SET_STRING("log1format", &me.iS("log1_format"));
        cmd.SET_OPTION("writeLog2To", me.iB("log2_toLogFile") as i32 + 2 * me.iB("log2_toInfoWindow") as i32);
        cmd.SET_STRING("logFile2", &me.iS("log2_fileName"));
        cmd.SET_STRING("log2format", &me.iS("log2_format"));
        cmd.SET_STRING("logScript3", &&me.iS("logScript3"));
        cmd.SET_STRING("logScript4", &&me.iS("logScript4"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut writeLog1To = v.opcion("writeLog1To");
    let mut logFile1 = v.texto("logFile1");
    let mut log1format = v.texto("log1format");
    let mut writeLog2To = v.opcion("writeLog2To");
    let mut logFile2 = v.texto("logFile2");
    let mut log2format = v.texto("log2format");
    let mut logScript3 = v.texto("logScript3");
    let mut logScript4 = v.texto("logScript4");
    me.setInstancePref("log1_toLogFile", (writeLog1To & 1) != 0);
    me.setInstancePref("log1_toInfoWindow", (writeLog1To & 2) != 0);
    me.setInstancePref("log1_fileName", logFile1);
    me.setInstancePref("log1_format", log1format);
    me.setInstancePref("log2_toLogFile", (writeLog2To & 1) != 0);
    me.setInstancePref("log2_toInfoWindow", (writeLog2To & 2) != 0);
    me.setInstancePref("log2_fileName", logFile2);
    me.setInstancePref("log2_format", log2format);
    me.setInstancePref("logScript3", logScript3);
    me.setInstancePref("logScript4", logScript4);
    Ok(())
}
fn menu_cb_deleteLogFile1(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Disco.borra_archivo(&rutaCompleta(&me.iS("log1_fileName")))?;
    Ok(())
}
fn menu_cb_deleteLogFile2(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Disco.borra_archivo(&rutaCompleta(&me.iS("log2_fileName")))?;
    Ok(())
}
fn do_log(me: SoundAnalysisArea, which: i32) -> R<()> {
    let (mut tmin, mut tmax) = (0.0, 0.0);
    let part = makeQueriable(me, true, &mut tmin, &mut tmax)?;
    let cursor = part == SoundAnalysisArea_PART_CURSOR;
    let mut format: Vec<char> = me.iS(if which == 1 { "log1_format" } else { "log2_format" }).chars().collect();
    let mut p = 0;
    while p < format.len() {
        if format[p] == '\'' {
            // Found a left quote. Search for a matching right quote.
            let Some(q) = (p + 1..format.len()).find(|q| format[*q] == '\'') else { break }; // no matching right quote: done with this line
            if q - p == 1 { p += 1; continue; } // ignore empty variable names
            // Found a right quote. Get potential variable name.
            let varName: String = format[p + 1..q].iter().collect();
            let (varName, precision) = match varName.split_once(':') { Some((n, c)) => (n.to_string(), Melder_atof(c) as i64), None => (varName, -1) };
            let mut value = undefined;
            let mut stringValue = None;
            let letra: Vec<char> = varName.chars().collect();
            let formante = letra.len() == 2 && ('1'..='5').contains(&letra[1]);
            match varName.as_str() {
                "time" => value = 0.5 * (tmin + tmax),
                "t1" => value = tmin,
                "t2" => value = tmax,
                "dur" => value = tmax - tmin,
                "freq" => value = me.d_spectrogram_cursor,
                "tab$" => stringValue = Some("\t".to_string()),
                "editor$" => stringValue = Some(me.boss().name.clone()),
                "f0" => {
                    SoundAnalysisArea_haveVisiblePitch(me)?;
                    let unit = me.dynamic_instancePref_pitch_unit();
                    value = if cursor { Pitch_getValueAtTime(&me.d_pitch, tmin, ek::kPitch_unit(unit), true)? } else { Pitch_getMean(&me.d_pitch, tmin, tmax, ek::kPitch_unit(unit))? };
                    value = Function_convertToNonlogarithmic(&*me.d_pitch, value, Pitch_LEVEL_FREQUENCY, unit as i64);
                }
                _ if formante && letra[0] == 'f' => {
                    SoundAnalysisArea_haveVisibleFormants(me)?;
                    let n = letra[1] as i64 - '0' as i64;
                    value = if cursor { Formant_getValueAtTime(&me.d_formant, n, tmin, ek::kFormant_unit::HERTZ)? } else { Formant_getMean(&me.d_formant, n, tmin, tmax, ek::kFormant_unit::HERTZ)? };
                }
                _ if formante && letra[0] == 'b' => {
                    SoundAnalysisArea_haveVisibleFormants(me)?;
                    value = Formant_getBandwidthAtTime(&me.d_formant, letra[1] as i64 - '0' as i64, 0.5 * (tmin + tmax), ek::kFormant_unit::HERTZ)?;
                }
                "intensity" => {
                    SoundAnalysisArea_haveVisibleIntensity(me)?;
                    value = if cursor { Vector_getValueAtX(&me.d_intensity, tmin, Vector_CHANNEL_1, ek::kVector_valueInterpolation::LINEAR) } else { Intensity_getAverage(&me.d_intensity, tmin, tmax, me.iE("intensity_averagingMethod") as i64)? };
                }
                "power" => {
                    SoundAnalysisArea_haveVisibleSpectrogram(me)?;
                    if !cursor { return throw("Click inside the spectrogram first."); }
                    if me.d_spectrogramList.items.len() == 1 { value = Matrix_getValueAtXY(SpectrogramList_at(&me.d_spectrogramList, 1), tmin, me.d_spectrogram_cursor)? }
                }
                _ => {}
            }
            if isdefined(value) { stringValue = Some(if precision >= 0 { Melder_fixed(value, precision) } else { cat!(value) }) }
            if let Some(s) = stringValue {
                let arglen = s.chars().count();
                format.splice(p..=q, s.chars());
                p += arglen; // continue substitution after the value
                continue;
            }
            p = q - 1; // try from the right quote: it may be a left one
        }
        p += 1;
    }
    let format: String = format.into_iter().collect();
    if which == 1 && me.iB("log1_toInfoWindow") || which == 2 && me.iB("log2_toInfoWindow") {
        MelderInfo_write(&format);
        MelderInfo_close();
    }
    if which == 1 && me.iB("log1_toLogFile") || which == 2 && me.iB("log2_toLogFile") {
        Disco.anexa_texto(&rutaCompleta(&me.iS(if which == 1 { "log1_fileName" } else { "log2_fileName" })), &(format + "\n"))?;
    }
    Ok(())
}
fn menu_cb_log1(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_log(me, 1)?;
    Ok(())
}
fn menu_cb_log2(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_log(me, 2)?;
    Ok(())
}
fn menu_cb_logScript3(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    praat_executeScriptFromEditorCommand(me.functionEditor(), cmd, &me.iS("logScript3"))?;
    Ok(())
}
fn menu_cb_logScript4(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    praat_executeScriptFromEditorCommand(me.functionEditor(), cmd, &me.iS("logScript4"))?;
    Ok(())
}
fn menu_cb_showSpectrogram(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    me.setInstancePref("spectrogram_show", !me.iB("spectrogram_show"));
    GuiMenuItem_check(me.spectrogramToggle, me.iB("spectrogram_show"));
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_spectrogramSettings(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Spectrogram settings", Some("Intro 3.2. Configuring the spectrogram"))? {
        cmd.REAL("viewFrom", "left View range (Hz)", me.dS("spectrogram_viewFrom"))?;
        cmd.POSITIVE("viewTo", "right View range (Hz)", me.dS("spectrogram_viewTo"))?;
        cmd.POSITIVE("windowLength", "Window length (s)", me.dS("spectrogram_windowLength"))?;
        cmd.POSITIVE("dynamicRange", "Dynamic range (dB)", me.dS("spectrogram_dynamicRange"))?;
        cmd.MUTABLE_COMMENT("note1", "")?;
        cmd.MUTABLE_COMMENT("note2", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("viewFrom", me.iR("spectrogram_viewFrom"));
        cmd.SET_REAL("viewTo", me.iR("spectrogram_viewTo"));
        cmd.SET_REAL("windowLength", me.iR("spectrogram_windowLength"));
        cmd.SET_REAL("dynamicRange", me.iR("spectrogram_dynamicRange"));
    if me.iI("spectrogram_timeSteps") as f64 != Melder_atof(&me.dS("spectrogram_timeSteps")) || me.iI("spectrogram_frequencySteps") as f64 != Melder_atof(&me.dS("spectrogram_frequencySteps")) || me.iE("spectrogram_method") != me.dE("spectrogram_method") || me.iE("spectrogram_windowShape") != me.dE("spectrogram_windowShape") || me.iR("spectrogram_maximum") != Melder_atof(&me.dS("spectrogram_maximum")) || me.iB("spectrogram_autoscaling") != me.dB("spectrogram_autoscaling") || me.iR("spectrogram_preemphasis") != Melder_atof(&me.dS("spectrogram_preemphasis")) || me.iR("spectrogram_dynamicCompression") != Melder_atof(&me.dS("spectrogram_dynamicCompression")) {
            cmd.SET_STRING("note1", "Warning: you have non-standard \"advanced settings\".");
    } else {
            cmd.SET_STRING("note1", "(all of your \"advanced settings\" have their standard values)");
    }
    if me.iE("timeStepStrategy") != me.dE("timeStepStrategy") {
            cmd.SET_STRING("note2", "Warning: you have a non-standard \"time step strategy\".");
    } else {
            cmd.SET_STRING("note2", "(your \"time step strategy\" has its standard value: automatic)");
    }
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut viewFrom = v.real("viewFrom");
    let mut viewTo = v.real("viewTo");
    let mut windowLength = v.real("windowLength");
    let mut dynamicRange = v.real("dynamicRange");
    if !(viewFrom < viewTo) { return throw("The ceiling of the spectrogram view range should be greater than the floor.") }
    me.setInstancePref("spectrogram_viewFrom", viewFrom);
    me.setInstancePref("spectrogram_viewTo", viewTo);
    me.setInstancePref("spectrogram_windowLength", windowLength);
    me.setInstancePref("spectrogram_dynamicRange", dynamicRange);
    me.d_spectrogramList.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_spectrogramColourSettings(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Spectrogram colour settings", Some("Intro 3.2. Configuring the spectrogram"))? {
        cmd.OPTIONMENU_ENUM(&kSpectrogram_colourMap::E, "colourMap", "Colour map", me.dE("spectrogram_colourMap"))?;
        cmd.BOOLEAN("invertColours", "Invert colours", me.dB("spectrogram_invertColours"))?;
        cmd.BOOLEAN("threeChannelsIsRGB", "Three channels is RGB", me.dB("spectrogram_threeChannelsIsRGB"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_ENUM("colourMap", &kSpectrogram_colourMap::E, me.iE("spectrogram_colourMap"));
        cmd.SET_BOOLEAN("invertColours", me.iB("spectrogram_invertColours"));
        cmd.SET_BOOLEAN("threeChannelsIsRGB", me.iB("spectrogram_threeChannelsIsRGB"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut colourMap = v.opcion("colourMap");
    let mut invertColours = v.logico("invertColours");
    let mut threeChannelsIsRGB = v.logico("threeChannelsIsRGB");
    me.setInstancePref("spectrogram_colourMap", colourMap);
    me.setInstancePref("spectrogram_invertColours", invertColours);
    me.setInstancePref("spectrogram_threeChannelsIsRGB", threeChannelsIsRGB);
    me.d_spectrogramList.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_advancedSpectrogramSettings(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Advanced spectrogram settings", Some("Advanced spectrogram settings..."))? {
        cmd.COMMENT("Time and frequency resolutions:")?;
        cmd.NATURAL("numberOfTimeSteps", "Number of time steps", me.dS("spectrogram_timeSteps"))?;
        cmd.NATURAL("numberOfFrequencySteps", "Number of frequency steps", me.dS("spectrogram_frequencySteps"))?;
        cmd.COMMENT("Spectrogram analysis settings:")?;
        cmd.OPTIONMENU_ENUM(&kSound_to_Spectrogram_method::E, "method", "Method", me.dE("spectrogram_method"))?;
        cmd.OPTIONMENU_ENUM(&kSound_to_Spectrogram_windowShape::E, "windowShape", "Window shape", me.dE("spectrogram_windowShape"))?;
        cmd.COMMENT("Spectrogram view settings:")?;
        cmd.BOOLEAN("autoscaling", "Autoscaling", me.dB("spectrogram_autoscaling"))?;
        cmd.REAL("maximum", "Maximum (dB/Hz)", me.dS("spectrogram_maximum"))?;
        cmd.REAL("preemphasis", "Pre-emphasis (dB/oct)", me.dS("spectrogram_preemphasis"))?;
        cmd.REAL("dynamicCompression", "Dynamic compression (0 – 1)", me.dS("spectrogram_dynamicCompression"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_INTEGER("numberOfTimeSteps", me.iI("spectrogram_timeSteps"));
        cmd.SET_INTEGER("numberOfFrequencySteps", me.iI("spectrogram_frequencySteps"));
        cmd.SET_ENUM("method", &kSound_to_Spectrogram_method::E, me.iE("spectrogram_method"));
        cmd.SET_ENUM("windowShape", &kSound_to_Spectrogram_windowShape::E, me.iE("spectrogram_windowShape"));
        cmd.SET_BOOLEAN("autoscaling", me.iB("spectrogram_autoscaling"));
        cmd.SET_REAL("maximum", me.iR("spectrogram_maximum"));
        cmd.SET_REAL("preemphasis", me.iR("spectrogram_preemphasis"));
        cmd.SET_REAL("dynamicCompression", me.iR("spectrogram_dynamicCompression"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut numberOfTimeSteps = v.entero("numberOfTimeSteps");
    let mut numberOfFrequencySteps = v.entero("numberOfFrequencySteps");
    let mut method = v.opcion("method");
    let mut windowShape = v.opcion("windowShape");
    let mut autoscaling = v.logico("autoscaling");
    let mut maximum = v.real("maximum");
    let mut preemphasis = v.real("preemphasis");
    let mut dynamicCompression = v.real("dynamicCompression");
    me.setInstancePref("spectrogram_timeSteps", numberOfTimeSteps);
    me.setInstancePref("spectrogram_frequencySteps", numberOfFrequencySteps);
    me.setInstancePref("spectrogram_method", method);
    me.setInstancePref("spectrogram_windowShape", windowShape);
    me.setInstancePref("spectrogram_autoscaling", autoscaling);
    me.setInstancePref("spectrogram_maximum", maximum);
    me.setInstancePref("spectrogram_preemphasis", preemphasis);
    me.setInstancePref("spectrogram_dynamicCompression", dynamicCompression);
    me.d_spectrogramList.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn QUERY_EDITOR_FOR_REAL__getFrequency(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let result: f64 = me.d_spectrogram_cursor;
    cmd.FOR_REAL(result, " Hz");
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getSpectralPowerAtCursorCross(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, true, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisibleSpectrogram(me)?;
    if part != SoundAnalysisArea_PART_CURSOR { return throw("Click inside the spectrogram first."); }
    let mut result: f64 = undefined;
    if me.d_spectrogramList.si() {
        result = Matrix_getValueAtXY(SpectrogramList_at(&me.d_spectrogramList, 1), tmin, me.d_spectrogram_cursor)?;
    }
    cmd.FOR_REAL(result, &cat!(" Pa2/Hz (at time = ", tmin, " seconds and frequency = ", me.d_spectrogram_cursor, " Hz)"));
    Ok(())
}
fn menu_cb_moveFrequencyCursorTo(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if !me.iB("spectrogram_show") {
        return throw("No spectrogram is visible.\nFirst choose \"Show spectrogram\" from the Spectrogram menu.");
    }
    if cmd.EDITOR_FORM("Move frequency cursor to", None)? {
        cmd.REAL("frequency", "Frequency (Hz)", "0.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("frequency", me.d_spectrogram_cursor);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut frequency = v.real("frequency");
    me.d_spectrogram_cursor = frequency;
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractVisibleSpectrogram(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    SoundAnalysisArea_haveVisibleSpectrogram(me)?;
    // Praat publica un objeto nulo si hay tres espectrogramas; aquí no se publica nada.
    if me.d_spectrogramList.items.len() == 1 { cmd.publica(SpectrogramList_at(&me.d_spectrogramList, 1).data_copy(), "untitled")? }
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ViewSpectralSlice(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let start: f64 = if me.startSelection() == me.endSelection() { if me.iE("spectrogram_windowShape") == kSound_to_Spectrogram_windowShape::GAUSSIAN { me.startSelection() - me.iR("spectrogram_windowLength") } else { me.startSelection() - me.iR("spectrogram_windowLength") / 2.0 } } else { me.startSelection() };
    let finish: f64 = if me.startSelection() == me.endSelection() { if me.iE("spectrogram_windowShape") == kSound_to_Spectrogram_windowShape::GAUSSIAN { me.endSelection() + me.iR("spectrogram_windowLength") } else { me.endSelection() + me.iR("spectrogram_windowLength") / 2.0 } } else { me.endSelection() };
    let mut sound = extractSoundOrNull(me, start, finish)?;
    if sound.nulo() { return Ok(()); }
    Sound_multiplyByWindow(&mut sound, ek::kSound_windowShape(if me.iE("spectrogram_windowShape") == kSound_to_Spectrogram_windowShape::SQUARE { kSound_windowShape::RECTANGULAR } else if me.iE("spectrogram_windowShape") == kSound_to_Spectrogram_windowShape::HAMMING { kSound_windowShape::HAMMING } else if me.iE("spectrogram_windowShape") == kSound_to_Spectrogram_windowShape::BARTLETT { kSound_windowShape::TRIANGULAR } else if me.iE("spectrogram_windowShape") == kSound_to_Spectrogram_windowShape::WELCH { kSound_windowShape::PARABOLIC } else if me.iE("spectrogram_windowShape") == kSound_to_Spectrogram_windowShape::HANNING { kSound_windowShape::HANNING } else if me.iE("spectrogram_windowShape") == kSound_to_Spectrogram_windowShape::GAUSSIAN { kSound_windowShape::GAUSSIAN_2 } else { kSound_windowShape::RECTANGULAR }));
    let mut result = Sound_to_Spectrum(&sound.get(), true)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, &cat!(cat!(if me.data().si() { me.data().name() } else { "untitled".into() }, "_", Melder_fixed(0.5 * (me.startSelection() + me.endSelection()), 3))))?;
    Ok(())
}
fn menu_cb_paintVisibleSpectrogram(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Paint visible spectrogram", None)? {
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
        cmd.SET_BOOLEAN("garnish", me.iB("spectrogram_picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.v_do_pictureMargins(cmd, &v);
    me.v_do_pictureSelection(cmd, &v);
    me.setInstancePref("spectrogram_picture_garnish", garnish);
    SoundAnalysisArea_haveVisibleSpectrogram(me)?;
    DataGui_pinta(me, |g| {
        SpectrogramList_paint(&me.d_spectrogramList.get(), g, me.startWindow(), me.endWindow(), me.iR("spectrogram_viewFrom"), me.iR("spectrogram_viewTo"), me.iR("spectrogram_maximum"), me.iB("spectrogram_autoscaling"), me.iR("spectrogram_dynamicRange"), me.iR("spectrogram_preemphasis"), me.iR("spectrogram_dynamicCompression"), ek::kSpectrogram_colourMap(me.iE("spectrogram_colourMap")), me.iB("spectrogram_invertColours"), garnish)?;
        FunctionArea_garnishPicture(me, g);
        Ok(())
    })?;
    Ok(())
}
fn menu_cb_showPitch(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    me.setInstancePref("pitch_show", !me.iB("pitch_show"));
    GuiMenuItem_check(me.pitchToggle, me.iB("pitch_show"));
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_pitchSettings_BEFORE_6400(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Pitch settings", Some("Intro 4.2. Configuring the pitch contour"))? {
        cmd.COMMENT("YOU SHOULD NEVER SEE THIS OBSOLETE SETTINGS WINDOW;")?;
        cmd.COMMENT("IT IS HERE ONLY FOR COMPATIBILITY WITH OLD SCRIPTS.")?;
        cmd.POSITIVE("pitchFloor", "left Pitch range (Hz)", me.dS("pitch_rawAC_floor"))?;
        cmd.POSITIVE("pitchCeiling", "right Pitch range (Hz)", me.dS("pitch_rawAC_ceiling"))?;
        cmd.OPTIONMENU_ENUM(&kPitch_unit::E, "unit", "Unit", me.dE("pitch_rawAC_unit"))?;
        cmd.CHOICE_ENUM(&kSoundAnalysisArea_pitch_analysisMethod::E, "analysisMethod", "Analysis method", me.dE("pitch_method"))?;
        cmd.OPTIONMENU_ENUM(&kSoundAnalysisArea_pitch_drawingMethod::E, "drawingMethod", "Drawing method", me.dE("pitch_rawAC_drawingMethod"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut pitchFloor = v.real("pitchFloor");
    let mut pitchCeiling = v.real("pitchCeiling");
    let mut unit = v.opcion("unit");
    let mut analysisMethod = v.opcion("analysisMethod");
    let mut drawingMethod = v.opcion("drawingMethod");
    if !(analysisMethod == kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION || analysisMethod == kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION) { return throw("Obsolete pitch settings command can handle only raw AC and CC methods.Use one of the modern pitch setting commands instead.") }
    if !(pitchCeiling > pitchFloor) { return throw(cat!("The pitch ceiling has to be greater than the pitch floor, so they cannot be ", pitchCeiling, " and ", pitchFloor, " ", kPitch_unit::E.texto(unit), ", respectively.")) }
    me.setInstancePref("pitch_method", analysisMethod);
    me.setInstancePref("pitch_rawAC_floor", pitchFloor);
    me.setInstancePref("pitch_rawCC_floor", pitchFloor);
    me.setInstancePref("pitch_rawAC_ceiling", pitchCeiling);
    me.setInstancePref("pitch_rawCC_ceiling", pitchCeiling);
    me.setInstancePref("pitch_rawAC_unit", unit);
    me.setInstancePref("pitch_rawCC_unit", unit);
    me.setInstancePref("pitch_rawAC_drawingMethod", drawingMethod);
    me.setInstancePref("pitch_rawCC_drawingMethod", drawingMethod);
    me.d_pitch.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_pitchSettings_BEFORE_6414(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Pitch settings", Some("Intro 4.2. Configuring the pitch contour"))? {
        cmd.COMMENT("YOU SHOULD NEVER SEE THIS OBSOLETE SETTINGS WINDOW;")?;
        cmd.COMMENT("IT IS HERE ONLY FOR COMPATIBILITY WITH OLD SCRIPTS.")?;
        cmd.POSITIVE("pitchFloor", "left Pitch range (Hz)", me.dS("pitch_rawAC_floor"))?;
        cmd.POSITIVE("pitchCeiling", "right Pitch range (Hz)", me.dS("pitch_rawAC_ceiling"))?;
        cmd.OPTIONMENU_ENUM(&kPitch_unit::E, "unit", "Unit", me.dE("pitch_rawAC_unit"))?;
        cmd.CHOICE_ENUM(&kSoundAnalysisArea_pitch_analysisMethod::E, "analysisMethod", "Analysis method", me.dE("pitch_method"))?;
        cmd.OPTIONMENU_ENUM(&kSoundAnalysisArea_pitch_drawingMethod::E, "drawingMethod", "Drawing method", me.dE("pitch_rawAC_drawingMethod"))?;
        cmd.REAL("viewFrom", "left View range (units)", me.dS("pitch_rawAC_viewFrom"))?;
        cmd.REAL("viewTo", "right View range (units)", me.dS("pitch_rawAC_viewTo"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let Some(v) = cmd.EDITOR_LEE_O(e, cb!(menu_cb_pitchSettings_BEFORE_6400))? else { return Ok(()) };
    let mut pitchFloor = v.real("pitchFloor");
    let mut pitchCeiling = v.real("pitchCeiling");
    let mut unit = v.opcion("unit");
    let mut analysisMethod = v.opcion("analysisMethod");
    let mut drawingMethod = v.opcion("drawingMethod");
    let mut viewFrom = v.real("viewFrom");
    let mut viewTo = v.real("viewTo");
    if !(analysisMethod == kSoundAnalysisArea_pitch_analysisMethod::FILTERED_AUTOCORRELATION || analysisMethod == kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION || analysisMethod == kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION || analysisMethod == kSoundAnalysisArea_pitch_analysisMethod::FILTERED_CROSS_CORRELATION) { return throw("Obsolete pitch settings command can handle only filtered or raw AC and CC methods.Use one of the modern pitch setting commands instead.") }
    if !(pitchCeiling > pitchFloor) { return throw(cat!("The pitch ceiling has to be greater than the pitch floor, so they cannot be ", pitchCeiling, " and ", pitchFloor, " ", kPitch_unit::E.texto(unit), ", respectively.")) }
    me.setInstancePref("pitch_method", analysisMethod);
    me.setInstancePref("pitch_filteredAC_floor", pitchFloor);
    me.setInstancePref("pitch_filteredAC_top", pitchCeiling);
    me.setInstancePref("pitch_filteredAC_unit", unit);
    me.setInstancePref("pitch_filteredAC_drawingMethod", drawingMethod);
    me.setInstancePref("pitch_filteredAC_viewFrom", viewFrom);
    me.setInstancePref("pitch_filteredAC_viewTo", viewTo);
    me.setInstancePref("pitch_rawCC_floor", pitchFloor);
    me.setInstancePref("pitch_rawCC_ceiling", pitchCeiling);
    me.setInstancePref("pitch_rawCC_unit", unit);
    me.setInstancePref("pitch_rawCC_drawingMethod", drawingMethod);
    me.setInstancePref("pitch_rawCC_viewFrom", viewFrom);
    me.setInstancePref("pitch_rawCC_viewTo", viewTo);
    me.setInstancePref("pitch_rawAC_floor", pitchFloor);
    me.setInstancePref("pitch_rawAC_ceiling", pitchCeiling);
    me.setInstancePref("pitch_rawAC_unit", unit);
    me.setInstancePref("pitch_rawAC_drawingMethod", drawingMethod);
    me.setInstancePref("pitch_rawAC_viewFrom", viewFrom);
    me.setInstancePref("pitch_rawAC_viewTo", viewTo);
    me.setInstancePref("pitch_filteredCC_floor", pitchFloor);
    me.setInstancePref("pitch_filteredCC_top", pitchCeiling);
    me.setInstancePref("pitch_filteredCC_unit", unit);
    me.setInstancePref("pitch_filteredCC_drawingMethod", drawingMethod);
    me.setInstancePref("pitch_filteredCC_viewFrom", viewFrom);
    me.setInstancePref("pitch_filteredCC_viewTo", viewTo);
    me.d_pitch.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_advancedPitchSettings_BEFORE_6400(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Advanced pitch settings", Some("Advanced pitch settings..."))? {
        cmd.COMMENT("YOU SHOULD NEVER SEE THIS OBSOLETE SETTINGS WINDOW;")?;
        cmd.COMMENT("IT IS HERE ONLY FOR COMPATIBILITY WITH OLD SCRIPTS.")?;
        cmd.REAL("viewFrom", "left View range (units)", me.dS("pitch_rawAC_viewFrom"))?;
        cmd.REAL("viewTo", "right View range (units)", me.dS("pitch_rawAC_viewTo"))?;
        cmd.BOOLEAN("veryAccurate", "Very accurate", false)?;
        cmd.NATURAL("maximumNumberOfCandidates", "Max. number of candidates", me.dS("pitch_rawAC_maximumNumberOfCandidates"))?;
        cmd.REAL("silenceThreshold", "Silence threshold", me.dS("pitch_rawAC_silenceThreshold"))?;
        cmd.REAL("voicingThreshold", "Voicing threshold", me.dS("pitch_rawAC_voicingThreshold"))?;
        cmd.REAL("octaveCost", "Octave cost", me.dS("pitch_rawAC_octaveCost"))?;
        cmd.REAL("octaveJumpCost", "Octave-jump cost", me.dS("pitch_rawAC_octaveJumpCost"))?;
        cmd.REAL("voicedUnvoicedCost", "Voiced / unvoiced cost", me.dS("pitch_rawAC_voicedUnvoicedCost"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut viewFrom = v.real("viewFrom");
    let mut viewTo = v.real("viewTo");
    let mut veryAccurate = v.logico("veryAccurate");
    let mut maximumNumberOfCandidates = v.entero("maximumNumberOfCandidates");
    let mut silenceThreshold = v.real("silenceThreshold");
    let mut voicingThreshold = v.real("voicingThreshold");
    let mut octaveCost = v.real("octaveCost");
    let mut octaveJumpCost = v.real("octaveJumpCost");
    let mut voicedUnvoicedCost = v.real("voicedUnvoicedCost");
    if maximumNumberOfCandidates < 2 { return throw("Your maximum number of candidates should be greater than 1."); }
    let mut analysisMethod = me.iE("pitch_method");
    if !(analysisMethod == kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION || analysisMethod == kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION) { return throw("Obsolete advanced pitch settings command can handle only raw AC and CC methods.Use one of the modern pitch setting commands instead.") }
    me.setInstancePref("pitch_rawAC_viewFrom", viewFrom);
    me.setInstancePref("pitch_rawCC_viewFrom", viewFrom);
    me.setInstancePref("pitch_rawAC_viewTo", viewTo);
    me.setInstancePref("pitch_rawCC_viewTo", viewTo);
    me.setInstancePref("pitch_rawAC_veryAccurate", veryAccurate);
    me.setInstancePref("pitch_rawCC_veryAccurate", veryAccurate);
    me.setInstancePref("pitch_rawAC_maximumNumberOfCandidates", maximumNumberOfCandidates);
    me.setInstancePref("pitch_rawCC_maximumNumberOfCandidates", maximumNumberOfCandidates);
    me.setInstancePref("pitch_rawAC_silenceThreshold", silenceThreshold);
    me.setInstancePref("pitch_rawCC_silenceThreshold", silenceThreshold);
    me.setInstancePref("pitch_rawAC_voicingThreshold", voicingThreshold);
    me.setInstancePref("pitch_rawCC_voicingThreshold", voicingThreshold);
    me.setInstancePref("pitch_rawAC_octaveCost", octaveCost);
    me.setInstancePref("pitch_rawCC_octaveCost", octaveCost);
    me.setInstancePref("pitch_rawAC_octaveJumpCost", octaveJumpCost);
    me.setInstancePref("pitch_rawCC_octaveJumpCost", octaveJumpCost);
    me.setInstancePref("pitch_rawAC_voicedUnvoicedCost", voicedUnvoicedCost);
    me.setInstancePref("pitch_rawCC_voicedUnvoicedCost", voicedUnvoicedCost);
    me.d_pitch.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_advancedPitchSettings_rawAcCc_BEFORE_6414(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Advanced pitch settings (raw AC and CC)", Some("Advanced pitch settings (raw AC and CC)..."))? {
        cmd.COMMENT("YOU SHOULD NEVER SEE THIS OBSOLETE SETTINGS WINDOW;")?;
        cmd.COMMENT("IT IS HERE ONLY FOR COMPATIBILITY WITH OLD SCRIPTS.")?;
        cmd.NATURAL("maximumNumberOfCandidates", "Max. number of candidates", me.dS("pitch_rawAC_maximumNumberOfCandidates"))?;
        cmd.BOOLEAN("veryAccurate", "Very accurate", false)?;
        cmd.REAL("silenceThreshold", "Silence threshold", me.dS("pitch_rawAC_silenceThreshold"))?;
        cmd.REAL("voicingThreshold", "Voicing threshold", me.dS("pitch_rawAC_voicingThreshold"))?;
        cmd.REAL("octaveCost", "Octave cost", me.dS("pitch_rawAC_octaveCost"))?;
        cmd.REAL("octaveJumpCost", "Octave-jump cost", me.dS("pitch_rawAC_octaveJumpCost"))?;
        cmd.REAL("voicedUnvoicedCost", "Voiced / unvoiced cost", me.dS("pitch_rawAC_voicedUnvoicedCost"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut maximumNumberOfCandidates = v.entero("maximumNumberOfCandidates");
    let mut veryAccurate = v.logico("veryAccurate");
    let mut silenceThreshold = v.real("silenceThreshold");
    let mut voicingThreshold = v.real("voicingThreshold");
    let mut octaveCost = v.real("octaveCost");
    let mut octaveJumpCost = v.real("octaveJumpCost");
    let mut voicedUnvoicedCost = v.real("voicedUnvoicedCost");
    if maximumNumberOfCandidates < 2 { return throw("Your maximum number of candidates should be greater than 1."); }
    me.setInstancePref("pitch_rawAC_maximumNumberOfCandidates", maximumNumberOfCandidates);
    me.setInstancePref("pitch_rawCC_maximumNumberOfCandidates", maximumNumberOfCandidates);
    me.setInstancePref("pitch_rawAC_veryAccurate", veryAccurate);
    me.setInstancePref("pitch_rawCC_veryAccurate", veryAccurate);
    me.setInstancePref("pitch_rawAC_silenceThreshold", silenceThreshold);
    me.setInstancePref("pitch_rawCC_silenceThreshold", silenceThreshold);
    me.setInstancePref("pitch_rawAC_voicingThreshold", voicingThreshold);
    me.setInstancePref("pitch_rawCC_voicingThreshold", voicingThreshold);
    me.setInstancePref("pitch_rawAC_octaveCost", octaveCost);
    me.setInstancePref("pitch_rawCC_octaveCost", octaveCost);
    me.setInstancePref("pitch_rawAC_octaveJumpCost", octaveJumpCost);
    me.setInstancePref("pitch_rawCC_octaveJumpCost", octaveJumpCost);
    me.setInstancePref("pitch_rawAC_voicedUnvoicedCost", voicedUnvoicedCost);
    me.setInstancePref("pitch_rawCC_voicedUnvoicedCost", voicedUnvoicedCost);
    me.d_pitch.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_advancedPitchSettings_filteredAcCc_BEFORE_6414(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Advanced pitch settings (filtered AC and CC)", Some("Advanced pitch settings (filtered AC and CC)..."))? {
        cmd.COMMENT("YOU SHOULD NEVER SEE THIS OBSOLETE SETTINGS WINDOW;")?;
        cmd.COMMENT("IT IS HERE ONLY FOR COMPATIBILITY WITH OLD SCRIPTS.")?;
        cmd.NATURAL("maximumNumberOfCandidates", "Max. number of candidates", me.dS("pitch_filteredAC_maximumNumberOfCandidates"))?;
        cmd.BOOLEAN("veryAccurate", "Very accurate", me.dB("pitch_filteredAC_veryAccurate"))?;
        cmd.POSITIVE("attenuationAtTop", "Attenuation at top", me.dS("pitch_filteredAC_attenuationAtTop"))?;
        cmd.REAL("silenceThreshold", "Silence threshold", me.dS("pitch_filteredAC_silenceThreshold"))?;
        cmd.REAL("voicingThreshold", "Voicing threshold", me.dS("pitch_filteredAC_voicingThreshold"))?;
        cmd.REAL("octaveCost", "Octave cost", me.dS("pitch_filteredAC_octaveCost"))?;
        cmd.REAL("octaveJumpCost", "Octave-jump cost", me.dS("pitch_filteredAC_octaveJumpCost"))?;
        cmd.REAL("voicedUnvoicedCost", "Voiced / unvoiced cost", me.dS("pitch_filteredAC_voicedUnvoicedCost"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut maximumNumberOfCandidates = v.entero("maximumNumberOfCandidates");
    let mut veryAccurate = v.logico("veryAccurate");
    let mut attenuationAtTop = v.real("attenuationAtTop");
    let mut silenceThreshold = v.real("silenceThreshold");
    let mut voicingThreshold = v.real("voicingThreshold");
    let mut octaveCost = v.real("octaveCost");
    let mut octaveJumpCost = v.real("octaveJumpCost");
    let mut voicedUnvoicedCost = v.real("voicedUnvoicedCost");
    if maximumNumberOfCandidates < 2 { return throw("Your maximum number of candidates should be greater than 1."); }
    me.setInstancePref("pitch_filteredAC_maximumNumberOfCandidates", maximumNumberOfCandidates);
    me.setInstancePref("pitch_filteredCC_maximumNumberOfCandidates", maximumNumberOfCandidates);
    me.setInstancePref("pitch_filteredAC_veryAccurate", veryAccurate);
    me.setInstancePref("pitch_filteredCC_veryAccurate", veryAccurate);
    me.setInstancePref("pitch_filteredAC_attenuationAtTop", attenuationAtTop);
    me.setInstancePref("pitch_filteredCC_attenuationAtTop", attenuationAtTop);
    me.setInstancePref("pitch_filteredAC_silenceThreshold", silenceThreshold);
    me.setInstancePref("pitch_filteredCC_silenceThreshold", silenceThreshold);
    me.setInstancePref("pitch_filteredAC_voicingThreshold", voicingThreshold);
    me.setInstancePref("pitch_filteredCC_voicingThreshold", voicingThreshold);
    me.setInstancePref("pitch_filteredAC_octaveCost", octaveCost);
    me.setInstancePref("pitch_filteredCC_octaveCost", octaveCost);
    me.setInstancePref("pitch_filteredAC_octaveJumpCost", octaveJumpCost);
    me.setInstancePref("pitch_filteredCC_octaveJumpCost", octaveJumpCost);
    me.setInstancePref("pitch_filteredAC_voicedUnvoicedCost", voicedUnvoicedCost);
    me.setInstancePref("pitch_filteredCC_voicedUnvoicedCost", voicedUnvoicedCost);
    me.d_pitch.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_pitchSettings_filteredAC(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Pitch settings for the filtered autocorrelation method", Some("Intro 4.2. Configuring the pitch contour"))? {
        cmd.MUTABLE_COMMENT("methodMatchWarning", "")?;
        cmd.HEADING("Where to search...")?;
        cmd.MUTABLE_CAPTION("note", "")?;
        cmd.POSITIVE("pitchFloor", "left Pitch floor and top (Hz)", me.dS("pitch_filteredAC_floor"))?;
        cmd.POSITIVE("pitchTop", "right Pitch floor and top (Hz)", me.dS("pitch_filteredAC_top"))?;
        cmd.HEADING("How to view...")?;
        cmd.OPTIONMENU_ENUM(&kPitch_unit::E, "unit", "Unit", me.dE("pitch_filteredAC_unit"))?;
        cmd.REAL("viewFrom", "left View range (units)", me.dS("pitch_filteredAC_viewFrom"))?;
        cmd.REAL("viewTo", "right View range (units)", me.dS("pitch_filteredAC_viewTo"))?;
        cmd.CAPTION("(“auto” means ‘same as pitch floor and top’)")?;
        cmd.OPTIONMENU_ENUM(&kSoundAnalysisArea_pitch_drawingMethod::E, "drawingMethod", "Drawing method", me.dE("pitch_filteredAC_drawingMethod"))?;
        cmd.HEADING("How to find the candidates...")?;
        cmd.NATURAL("maximumNumberOfCandidates", "Max. number of candidates", me.dS("pitch_filteredAC_maximumNumberOfCandidates"))?;
        cmd.BOOLEAN("veryAccurate", "Very accurate", me.dB("pitch_filteredAC_veryAccurate"))?;
        cmd.HEADING("How to preprocess the sound...")?;
        cmd.POSITIVE("attenuationAtTop", "Attenuation at top", me.dS("pitch_filteredAC_attenuationAtTop"))?;
        cmd.HEADING("How to find a path through the candidates...")?;
        cmd.REAL("silenceThreshold", "Silence threshold", me.dS("pitch_filteredAC_silenceThreshold"))?;
        cmd.REAL("voicingThreshold", "Voicing threshold", me.dS("pitch_filteredAC_voicingThreshold"))?;
        cmd.REAL("octaveCost", "Octave cost", me.dS("pitch_filteredAC_octaveCost"))?;
        cmd.REAL("octaveJumpCost", "Octave-jump cost", me.dS("pitch_filteredAC_octaveJumpCost"))?;
        cmd.REAL("voicedUnvoicedCost", "Voiced / unvoiced cost", me.dS("pitch_filteredAC_voicedUnvoicedCost"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    let methodMatch: bool = (me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::FILTERED_AUTOCORRELATION);
    let currentMethodText = kSoundAnalysisArea_pitch_analysisMethod::E.texto(me.iE("pitch_method"));
        cmd.SET_STRING("methodMatchWarning", &if methodMatch { cat!("(your current pitch analysis method is indeed ", currentMethodText, ")") } else { cat!("WARNING: your current pitch analysis method is ", currentMethodText, "!") });
    if me.iE("timeStepStrategy") != me.dE("timeStepStrategy") {
            cmd.SET_STRING("note", "(Warning: your time step settings are non-standard; see Analysis menu)");
    } else {
            cmd.SET_STRING("note", "(you have standard time step settings; see Analysis menu)");
    }
        cmd.SET_REAL("pitchFloor", me.iR("pitch_filteredAC_floor"));
        cmd.SET_REAL("pitchTop", me.iR("pitch_filteredAC_top"));
        cmd.SET_ENUM("unit", &kPitch_unit::E, me.iE("pitch_filteredAC_unit"));
        cmd.SET_REAL("viewFrom", me.iR("pitch_filteredAC_viewFrom"));
        cmd.SET_REAL("viewTo", me.iR("pitch_filteredAC_viewTo"));
        cmd.SET_ENUM("drawingMethod", &kSoundAnalysisArea_pitch_drawingMethod::E, me.iE("pitch_filteredAC_drawingMethod"));
        cmd.SET_INTEGER("maximumNumberOfCandidates", me.iI("pitch_filteredAC_maximumNumberOfCandidates"));
        cmd.SET_BOOLEAN("veryAccurate", me.iB("pitch_filteredAC_veryAccurate"));
        cmd.SET_REAL("attenuationAtTop", me.iR("pitch_filteredAC_attenuationAtTop"));
        cmd.SET_REAL("silenceThreshold", me.iR("pitch_filteredAC_silenceThreshold"));
        cmd.SET_REAL("voicingThreshold", me.iR("pitch_filteredAC_voicingThreshold"));
        cmd.SET_REAL("octaveCost", me.iR("pitch_filteredAC_octaveCost"));
        cmd.SET_REAL("octaveJumpCost", me.iR("pitch_filteredAC_octaveJumpCost"));
        cmd.SET_REAL("voicedUnvoicedCost", me.iR("pitch_filteredAC_voicedUnvoicedCost"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut pitchFloor = v.real("pitchFloor");
    let mut pitchTop = v.real("pitchTop");
    let mut unit = v.opcion("unit");
    let mut viewFrom = v.real("viewFrom");
    let mut viewTo = v.real("viewTo");
    let mut drawingMethod = v.opcion("drawingMethod");
    let mut maximumNumberOfCandidates = v.entero("maximumNumberOfCandidates");
    let mut veryAccurate = v.logico("veryAccurate");
    let mut attenuationAtTop = v.real("attenuationAtTop");
    let mut silenceThreshold = v.real("silenceThreshold");
    let mut voicingThreshold = v.real("voicingThreshold");
    let mut octaveCost = v.real("octaveCost");
    let mut octaveJumpCost = v.real("octaveJumpCost");
    let mut voicedUnvoicedCost = v.real("voicedUnvoicedCost");
    if !(pitchTop > pitchFloor) { return throw(cat!("The pitch top has to be greater than the pitch floor, so they cannot be ", pitchTop, " and ", pitchFloor, " ", kPitch_unit::E.texto(unit), ", respectively.")) }
    if maximumNumberOfCandidates < 2 { return throw("Your maximum number of candidates should be greater than 1."); }
    me.setInstancePref("pitch_filteredAC_floor", pitchFloor);
    me.setInstancePref("pitch_filteredAC_top", pitchTop);
    me.setInstancePref("pitch_filteredAC_unit", unit);
    me.setInstancePref("pitch_filteredAC_viewFrom", viewFrom);
    me.setInstancePref("pitch_filteredAC_viewTo", viewTo);
    me.setInstancePref("pitch_filteredAC_drawingMethod", drawingMethod);
    me.setInstancePref("pitch_filteredAC_maximumNumberOfCandidates", maximumNumberOfCandidates);
    me.setInstancePref("pitch_filteredAC_veryAccurate", veryAccurate);
    me.setInstancePref("pitch_filteredAC_attenuationAtTop", attenuationAtTop);
    me.setInstancePref("pitch_filteredAC_silenceThreshold", silenceThreshold);
    me.setInstancePref("pitch_filteredAC_voicingThreshold", voicingThreshold);
    me.setInstancePref("pitch_filteredAC_octaveCost", octaveCost);
    me.setInstancePref("pitch_filteredAC_octaveJumpCost", octaveJumpCost);
    me.setInstancePref("pitch_filteredAC_voicedUnvoicedCost", voicedUnvoicedCost);
    me.d_pitch.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_pitchSettings_rawCC(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Pitch settings for the raw cross-correlation method", Some("Intro 4.2. Configuring the pitch contour"))? {
        cmd.MUTABLE_COMMENT("methodMatchWarning", "")?;
        cmd.HEADING("Where to search...")?;
        cmd.MUTABLE_CAPTION("note", "")?;
        cmd.POSITIVE("pitchFloor", "left Pitch floor and ceiling (Hz)", me.dS("pitch_rawCC_floor"))?;
        cmd.POSITIVE("pitchCeiling", "right Pitch floor and ceiling (Hz)", me.dS("pitch_rawCC_ceiling"))?;
        cmd.HEADING("How to view...")?;
        cmd.OPTIONMENU_ENUM(&kPitch_unit::E, "unit", "Unit", me.dE("pitch_rawCC_unit"))?;
        cmd.REAL("viewFrom", "left View range (units)", me.dS("pitch_rawCC_viewFrom"))?;
        cmd.REAL("viewTo", "right View range (units)", me.dS("pitch_rawCC_viewTo"))?;
        cmd.CAPTION("(“auto” means ‘same as pitch floor and ceiling’)")?;
        cmd.OPTIONMENU_ENUM(&kSoundAnalysisArea_pitch_drawingMethod::E, "drawingMethod", "Drawing method", me.dE("pitch_rawCC_drawingMethod"))?;
        cmd.HEADING("How to find the candidates...")?;
        cmd.NATURAL("maximumNumberOfCandidates", "Max. number of candidates", me.dS("pitch_rawCC_maximumNumberOfCandidates"))?;
        cmd.BOOLEAN("veryAccurate", "Very accurate", me.dB("pitch_rawCC_veryAccurate"))?;
        cmd.HEADING("How to find a path through the candidates...")?;
        cmd.REAL("silenceThreshold", "Silence threshold", me.dS("pitch_rawCC_silenceThreshold"))?;
        cmd.REAL("voicingThreshold", "Voicing threshold", me.dS("pitch_rawCC_voicingThreshold"))?;
        cmd.REAL("octaveCost", "Octave cost", me.dS("pitch_rawCC_octaveCost"))?;
        cmd.REAL("octaveJumpCost", "Octave-jump cost", me.dS("pitch_rawCC_octaveJumpCost"))?;
        cmd.REAL("voicedUnvoicedCost", "Voiced / unvoiced cost", me.dS("pitch_rawCC_voicedUnvoicedCost"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    let methodMatch: bool = (me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION);
    let currentMethodText = kSoundAnalysisArea_pitch_analysisMethod::E.texto(me.iE("pitch_method"));
        cmd.SET_STRING("methodMatchWarning", &if methodMatch { cat!("(your current pitch analysis method is indeed ", currentMethodText, ")") } else { cat!("WARNING: your current pitch analysis method is ", currentMethodText, "!") });
    if me.iE("timeStepStrategy") != me.dE("timeStepStrategy") {
            cmd.SET_STRING("note", "(Warning: your time step settings are non-standard; see Analysis menu)");
    } else {
            cmd.SET_STRING("note", "(you have standard time step settings; see Analysis menu)");
    }
        cmd.SET_REAL("pitchFloor", me.iR("pitch_rawCC_floor"));
        cmd.SET_REAL("pitchCeiling", me.iR("pitch_rawCC_ceiling"));
        cmd.SET_ENUM("unit", &kPitch_unit::E, me.iE("pitch_rawCC_unit"));
        cmd.SET_REAL("viewFrom", me.iR("pitch_rawCC_viewFrom"));
        cmd.SET_REAL("viewTo", me.iR("pitch_rawCC_viewTo"));
        cmd.SET_ENUM("drawingMethod", &kSoundAnalysisArea_pitch_drawingMethod::E, me.iE("pitch_rawCC_drawingMethod"));
        cmd.SET_INTEGER("maximumNumberOfCandidates", me.iI("pitch_rawCC_maximumNumberOfCandidates"));
        cmd.SET_BOOLEAN("veryAccurate", me.iB("pitch_rawCC_veryAccurate"));
        cmd.SET_REAL("silenceThreshold", me.iR("pitch_rawCC_silenceThreshold"));
        cmd.SET_REAL("voicingThreshold", me.iR("pitch_rawCC_voicingThreshold"));
        cmd.SET_REAL("octaveCost", me.iR("pitch_rawCC_octaveCost"));
        cmd.SET_REAL("octaveJumpCost", me.iR("pitch_rawCC_octaveJumpCost"));
        cmd.SET_REAL("voicedUnvoicedCost", me.iR("pitch_rawCC_voicedUnvoicedCost"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut pitchFloor = v.real("pitchFloor");
    let mut pitchCeiling = v.real("pitchCeiling");
    let mut unit = v.opcion("unit");
    let mut viewFrom = v.real("viewFrom");
    let mut viewTo = v.real("viewTo");
    let mut drawingMethod = v.opcion("drawingMethod");
    let mut maximumNumberOfCandidates = v.entero("maximumNumberOfCandidates");
    let mut veryAccurate = v.logico("veryAccurate");
    let mut silenceThreshold = v.real("silenceThreshold");
    let mut voicingThreshold = v.real("voicingThreshold");
    let mut octaveCost = v.real("octaveCost");
    let mut octaveJumpCost = v.real("octaveJumpCost");
    let mut voicedUnvoicedCost = v.real("voicedUnvoicedCost");
    if !(pitchCeiling > pitchFloor) { return throw(cat!("The pitch ceiling has to be greater than the pitch floor, so they cannot be ", pitchCeiling, " and ", pitchFloor, " ", kPitch_unit::E.texto(unit), ", respectively.")) }
    if maximumNumberOfCandidates < 2 { return throw("Your maximum number of candidates should be greater than 1."); }
    me.setInstancePref("pitch_rawCC_floor", pitchFloor);
    me.setInstancePref("pitch_rawCC_ceiling", pitchCeiling);
    me.setInstancePref("pitch_rawCC_unit", unit);
    me.setInstancePref("pitch_rawCC_viewFrom", viewFrom);
    me.setInstancePref("pitch_rawCC_viewTo", viewTo);
    me.setInstancePref("pitch_rawCC_drawingMethod", drawingMethod);
    me.setInstancePref("pitch_rawCC_maximumNumberOfCandidates", maximumNumberOfCandidates);
    me.setInstancePref("pitch_rawCC_veryAccurate", veryAccurate);
    me.setInstancePref("pitch_rawCC_silenceThreshold", silenceThreshold);
    me.setInstancePref("pitch_rawCC_voicingThreshold", voicingThreshold);
    me.setInstancePref("pitch_rawCC_octaveCost", octaveCost);
    me.setInstancePref("pitch_rawCC_octaveJumpCost", octaveJumpCost);
    me.setInstancePref("pitch_rawCC_voicedUnvoicedCost", voicedUnvoicedCost);
    me.d_pitch.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_pitchSettings_rawAC(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Pitch settings for the raw autocorrelation method", Some("Intro 4.2. Configuring the pitch contour"))? {
        cmd.MUTABLE_COMMENT("methodMatchWarning", "")?;
        cmd.HEADING("Where to search...")?;
        cmd.MUTABLE_CAPTION("note", "")?;
        cmd.POSITIVE("pitchFloor", "left Pitch floor and ceiling (Hz)", me.dS("pitch_rawAC_floor"))?;
        cmd.POSITIVE("pitchCeiling", "right Pitch floor and ceiling (Hz)", me.dS("pitch_rawAC_ceiling"))?;
        cmd.HEADING("How to view...")?;
        cmd.OPTIONMENU_ENUM(&kPitch_unit::E, "unit", "Unit", me.dE("pitch_rawAC_unit"))?;
        cmd.REAL("viewFrom", "left View range (units)", me.dS("pitch_rawAC_viewFrom"))?;
        cmd.REAL("viewTo", "right View range (units)", me.dS("pitch_rawAC_viewTo"))?;
        cmd.CAPTION("(“auto” means ‘same as pitch floor and ceiling’)")?;
        cmd.OPTIONMENU_ENUM(&kSoundAnalysisArea_pitch_drawingMethod::E, "drawingMethod", "Drawing method", me.dE("pitch_rawAC_drawingMethod"))?;
        cmd.HEADING("How to find the candidates...")?;
        cmd.NATURAL("maximumNumberOfCandidates", "Max. number of candidates", me.dS("pitch_rawAC_maximumNumberOfCandidates"))?;
        cmd.BOOLEAN("veryAccurate", "Very accurate", me.dB("pitch_rawAC_veryAccurate"))?;
        cmd.HEADING("How to find a path through the candidates...")?;
        cmd.REAL("silenceThreshold", "Silence threshold", me.dS("pitch_rawAC_silenceThreshold"))?;
        cmd.REAL("voicingThreshold", "Voicing threshold", me.dS("pitch_rawAC_voicingThreshold"))?;
        cmd.REAL("octaveCost", "Octave cost", me.dS("pitch_rawAC_octaveCost"))?;
        cmd.REAL("octaveJumpCost", "Octave-jump cost", me.dS("pitch_rawAC_octaveJumpCost"))?;
        cmd.REAL("voicedUnvoicedCost", "Voiced / unvoiced cost", me.dS("pitch_rawAC_voicedUnvoicedCost"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    let methodMatch: bool = (me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION);
    let currentMethodText = kSoundAnalysisArea_pitch_analysisMethod::E.texto(me.iE("pitch_method"));
        cmd.SET_STRING("methodMatchWarning", &if methodMatch { cat!("(your current pitch analysis method is indeed ", currentMethodText, ")") } else { cat!("WARNING: your current pitch analysis method is ", currentMethodText, "!") });
    if me.iE("timeStepStrategy") != me.dE("timeStepStrategy") {
            cmd.SET_STRING("note", "(Warning: your time step settings are non-standard; see Analysis menu)");
    } else {
            cmd.SET_STRING("note", "(you have standard time step settings; see Analysis menu)");
    }
        cmd.SET_REAL("pitchFloor", me.iR("pitch_rawAC_floor"));
        cmd.SET_REAL("pitchCeiling", me.iR("pitch_rawAC_ceiling"));
        cmd.SET_ENUM("unit", &kPitch_unit::E, me.iE("pitch_rawAC_unit"));
        cmd.SET_REAL("viewFrom", me.iR("pitch_rawAC_viewFrom"));
        cmd.SET_REAL("viewTo", me.iR("pitch_rawAC_viewTo"));
        cmd.SET_ENUM("drawingMethod", &kSoundAnalysisArea_pitch_drawingMethod::E, me.iE("pitch_rawAC_drawingMethod"));
        cmd.SET_INTEGER("maximumNumberOfCandidates", me.iI("pitch_rawAC_maximumNumberOfCandidates"));
        cmd.SET_BOOLEAN("veryAccurate", me.iB("pitch_rawAC_veryAccurate"));
        cmd.SET_REAL("silenceThreshold", me.iR("pitch_rawAC_silenceThreshold"));
        cmd.SET_REAL("voicingThreshold", me.iR("pitch_rawAC_voicingThreshold"));
        cmd.SET_REAL("octaveCost", me.iR("pitch_rawAC_octaveCost"));
        cmd.SET_REAL("octaveJumpCost", me.iR("pitch_rawAC_octaveJumpCost"));
        cmd.SET_REAL("voicedUnvoicedCost", me.iR("pitch_rawAC_voicedUnvoicedCost"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut pitchFloor = v.real("pitchFloor");
    let mut pitchCeiling = v.real("pitchCeiling");
    let mut unit = v.opcion("unit");
    let mut viewFrom = v.real("viewFrom");
    let mut viewTo = v.real("viewTo");
    let mut drawingMethod = v.opcion("drawingMethod");
    let mut maximumNumberOfCandidates = v.entero("maximumNumberOfCandidates");
    let mut veryAccurate = v.logico("veryAccurate");
    let mut silenceThreshold = v.real("silenceThreshold");
    let mut voicingThreshold = v.real("voicingThreshold");
    let mut octaveCost = v.real("octaveCost");
    let mut octaveJumpCost = v.real("octaveJumpCost");
    let mut voicedUnvoicedCost = v.real("voicedUnvoicedCost");
    if !(pitchCeiling > pitchFloor) { return throw(cat!("The pitch ceiling has to be greater than the pitch floor, so they cannot be ", pitchCeiling, " and ", pitchFloor, " ", kPitch_unit::E.texto(unit), ", respectively.")) }
    if maximumNumberOfCandidates < 2 { return throw("Your maximum number of candidates should be greater than 1."); }
    me.setInstancePref("pitch_rawAC_floor", pitchFloor);
    me.setInstancePref("pitch_rawAC_ceiling", pitchCeiling);
    me.setInstancePref("pitch_rawAC_unit", unit);
    me.setInstancePref("pitch_rawAC_viewFrom", viewFrom);
    me.setInstancePref("pitch_rawAC_viewTo", viewTo);
    me.setInstancePref("pitch_rawAC_drawingMethod", drawingMethod);
    me.setInstancePref("pitch_rawAC_maximumNumberOfCandidates", maximumNumberOfCandidates);
    me.setInstancePref("pitch_rawAC_veryAccurate", veryAccurate);
    me.setInstancePref("pitch_rawAC_silenceThreshold", silenceThreshold);
    me.setInstancePref("pitch_rawAC_voicingThreshold", voicingThreshold);
    me.setInstancePref("pitch_rawAC_octaveCost", octaveCost);
    me.setInstancePref("pitch_rawAC_octaveJumpCost", octaveJumpCost);
    me.setInstancePref("pitch_rawAC_voicedUnvoicedCost", voicedUnvoicedCost);
    me.d_pitch.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_pitchSettings_filteredCC(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Pitch settings for the filtered cross-correlation method", Some("Intro 4.2. Configuring the pitch contour"))? {
        cmd.MUTABLE_COMMENT("methodMatchWarning", "")?;
        cmd.HEADING("Where to search...")?;
        cmd.MUTABLE_CAPTION("note", "")?;
        cmd.POSITIVE("pitchFloor", "left Pitch floor and top (Hz)", me.dS("pitch_filteredCC_floor"))?;
        cmd.POSITIVE("pitchTop", "right Pitch floor and top (Hz)", me.dS("pitch_filteredCC_top"))?;
        cmd.HEADING("How to view...")?;
        cmd.OPTIONMENU_ENUM(&kPitch_unit::E, "unit", "Unit", me.dE("pitch_filteredCC_unit"))?;
        cmd.REAL("viewFrom", "left View range (units)", me.dS("pitch_filteredCC_viewFrom"))?;
        cmd.REAL("viewTo", "right View range (units)", me.dS("pitch_filteredCC_viewTo"))?;
        cmd.CAPTION("(“auto” means ‘same as pitch floor and top’)")?;
        cmd.OPTIONMENU_ENUM(&kSoundAnalysisArea_pitch_drawingMethod::E, "drawingMethod", "Drawing method", me.dE("pitch_filteredCC_drawingMethod"))?;
        cmd.HEADING("How to find the candidates...")?;
        cmd.NATURAL("maximumNumberOfCandidates", "Max. number of candidates", me.dS("pitch_filteredCC_maximumNumberOfCandidates"))?;
        cmd.BOOLEAN("veryAccurate", "Very accurate", me.dB("pitch_filteredCC_veryAccurate"))?;
        cmd.HEADING("How to preprocess the sound...")?;
        cmd.POSITIVE("attenuationAtTop", "Attenuation at top", me.dS("pitch_filteredCC_attenuationAtTop"))?;
        cmd.HEADING("How to find a path through the candidates...")?;
        cmd.REAL("silenceThreshold", "Silence threshold", me.dS("pitch_filteredCC_silenceThreshold"))?;
        cmd.REAL("voicingThreshold", "Voicing threshold", me.dS("pitch_filteredCC_voicingThreshold"))?;
        cmd.REAL("octaveCost", "Octave cost", me.dS("pitch_filteredCC_octaveCost"))?;
        cmd.REAL("octaveJumpCost", "Octave-jump cost", me.dS("pitch_filteredCC_octaveJumpCost"))?;
        cmd.REAL("voicedUnvoicedCost", "Voiced / unvoiced cost", me.dS("pitch_filteredCC_voicedUnvoicedCost"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    let methodMatch: bool = (me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::FILTERED_CROSS_CORRELATION);
    let currentMethodText = kSoundAnalysisArea_pitch_analysisMethod::E.texto(me.iE("pitch_method"));
        cmd.SET_STRING("methodMatchWarning", &if methodMatch { cat!("(your current pitch analysis method is indeed ", currentMethodText, ")") } else { cat!("WARNING: your current pitch analysis method is ", currentMethodText, "!") });
    if me.iE("timeStepStrategy") != me.dE("timeStepStrategy") {
            cmd.SET_STRING("note", "(Warning: your time step settings are non-standard; see Analysis menu)");
    } else {
            cmd.SET_STRING("note", "(you have standard time step settings; see Analysis menu)");
    }
        cmd.SET_REAL("pitchFloor", me.iR("pitch_filteredCC_floor"));
        cmd.SET_REAL("pitchTop", me.iR("pitch_filteredCC_top"));
        cmd.SET_ENUM("unit", &kPitch_unit::E, me.iE("pitch_filteredCC_unit"));
        cmd.SET_REAL("viewFrom", me.iR("pitch_filteredCC_viewFrom"));
        cmd.SET_REAL("viewTo", me.iR("pitch_filteredCC_viewTo"));
        cmd.SET_ENUM("drawingMethod", &kSoundAnalysisArea_pitch_drawingMethod::E, me.iE("pitch_filteredCC_drawingMethod"));
        cmd.SET_INTEGER("maximumNumberOfCandidates", me.iI("pitch_filteredCC_maximumNumberOfCandidates"));
        cmd.SET_BOOLEAN("veryAccurate", me.iB("pitch_filteredCC_veryAccurate"));
        cmd.SET_REAL("attenuationAtTop", me.iR("pitch_filteredCC_attenuationAtTop"));
        cmd.SET_REAL("silenceThreshold", me.iR("pitch_filteredCC_silenceThreshold"));
        cmd.SET_REAL("voicingThreshold", me.iR("pitch_filteredCC_voicingThreshold"));
        cmd.SET_REAL("octaveCost", me.iR("pitch_filteredCC_octaveCost"));
        cmd.SET_REAL("octaveJumpCost", me.iR("pitch_filteredCC_octaveJumpCost"));
        cmd.SET_REAL("voicedUnvoicedCost", me.iR("pitch_filteredCC_voicedUnvoicedCost"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut pitchFloor = v.real("pitchFloor");
    let mut pitchTop = v.real("pitchTop");
    let mut unit = v.opcion("unit");
    let mut viewFrom = v.real("viewFrom");
    let mut viewTo = v.real("viewTo");
    let mut drawingMethod = v.opcion("drawingMethod");
    let mut maximumNumberOfCandidates = v.entero("maximumNumberOfCandidates");
    let mut veryAccurate = v.logico("veryAccurate");
    let mut attenuationAtTop = v.real("attenuationAtTop");
    let mut silenceThreshold = v.real("silenceThreshold");
    let mut voicingThreshold = v.real("voicingThreshold");
    let mut octaveCost = v.real("octaveCost");
    let mut octaveJumpCost = v.real("octaveJumpCost");
    let mut voicedUnvoicedCost = v.real("voicedUnvoicedCost");
    if !(pitchTop > pitchFloor) { return throw(cat!("The pitch top has to be greater than the pitch floor, so they cannot be ", pitchTop, " and ", pitchFloor, " ", kPitch_unit::E.texto(unit), ", respectively.")) }
    if maximumNumberOfCandidates < 2 { return throw("Your maximum number of candidates should be greater than 1."); }
    me.setInstancePref("pitch_filteredCC_floor", pitchFloor);
    me.setInstancePref("pitch_filteredCC_top", pitchTop);
    me.setInstancePref("pitch_filteredCC_unit", unit);
    me.setInstancePref("pitch_filteredCC_viewFrom", viewFrom);
    me.setInstancePref("pitch_filteredCC_viewTo", viewTo);
    me.setInstancePref("pitch_filteredCC_drawingMethod", drawingMethod);
    me.setInstancePref("pitch_filteredCC_maximumNumberOfCandidates", maximumNumberOfCandidates);
    me.setInstancePref("pitch_filteredCC_veryAccurate", veryAccurate);
    me.setInstancePref("pitch_filteredCC_attenuationAtTop", attenuationAtTop);
    me.setInstancePref("pitch_filteredCC_silenceThreshold", silenceThreshold);
    me.setInstancePref("pitch_filteredCC_voicingThreshold", voicingThreshold);
    me.setInstancePref("pitch_filteredCC_octaveCost", octaveCost);
    me.setInstancePref("pitch_filteredCC_octaveJumpCost", octaveJumpCost);
    me.setInstancePref("pitch_filteredCC_voicedUnvoicedCost", voicedUnvoicedCost);
    me.d_pitch.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_howToChooseAPitchAnalysisMethod(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Melder_help("how to choose a pitch analysis method");
    Ok(())
}
fn shared_menu_cb_pitchMethodIsXXX(mut me: SoundAnalysisArea, mut method: i32) {
    me.setInstancePref("pitch_method", method);
    me.d_pitch.reset();
    me.d_intensity.reset();
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
}
fn menu_cb_pitchMethodIsFilteredAutocorrelation(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    shared_menu_cb_pitchMethodIsXXX(me, kSoundAnalysisArea_pitch_analysisMethod::FILTERED_AUTOCORRELATION);
    Ok(())
}
fn menu_cb_pitchMethodIsRawCrossCorrelation(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    shared_menu_cb_pitchMethodIsXXX(me, kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION);
    Ok(())
}
fn menu_cb_pitchMethodIsRawAutocorrelation(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    shared_menu_cb_pitchMethodIsXXX(me, kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION);
    Ok(())
}
fn menu_cb_pitchMethodIsFilteredCrossCorrelation(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    shared_menu_cb_pitchMethodIsXXX(me, kSoundAnalysisArea_pitch_analysisMethod::FILTERED_CROSS_CORRELATION);
    Ok(())
}
fn INFO_DATA__pitchListing(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, true, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisiblePitch(me)?;
    MelderInfo_open();
    let unit = me.dynamic_instancePref_pitch_unit();
    MelderInfo_writeLine(&cat!("Time_s   F0_", Function_getUnitText(&*me.d_pitch.get(), Pitch_LEVEL_FREQUENCY, (unit as i64), Function_UNIT_TEXT_SHORT)));
    if part == SoundAnalysisArea_PART_CURSOR {
        let mut f0: f64 = Pitch_getValueAtTime(&me.d_pitch.get(), tmin, ek::kPitch_unit(unit), true)?;
        f0 = Function_convertToNonlogarithmic(&*me.d_pitch.get(), f0, Pitch_LEVEL_FREQUENCY, (unit as i64));
        MelderInfo_writeLine(&cat!(Melder_fixed(tmin, 6), "   ", Melder_fixed(f0, 6)));
    } else {
        let mut i1: i64 = 0;
        let mut i2: i64 = 0;
        Sampled_getWindowSamples(&me.d_pitch.get(), tmin, tmax, &mut i1, &mut i2);
        for i in i1..=i2 {
            let t: f64 = Sampled_indexToX(&me.d_pitch.get(), i);
            let mut f0: f64 = Sampled_getValueAtSample(&*me.d_pitch.get(), i, Pitch_LEVEL_FREQUENCY, (unit as i64));
            f0 = Function_convertToNonlogarithmic(&*me.d_pitch.get(), f0, Pitch_LEVEL_FREQUENCY, (unit as i64));
            MelderInfo_writeLine(&cat!(Melder_fixed(t, 6), "   ", Melder_fixed(f0, 6)));
        }
    }
    MelderInfo_close();
    cmd.INFO_END();
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getPitch(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, true, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisiblePitch(me)?;
    let unit = me.dynamic_instancePref_pitch_unit();
    let mut result: f64 = if part == SoundAnalysisArea_PART_CURSOR { Pitch_getValueAtTime(&me.d_pitch.get(), tmin, ek::kPitch_unit(unit), true)? } else { Pitch_getMean(&me.d_pitch.get(), tmin, tmax, ek::kPitch_unit(unit))? };
    result = Function_convertToNonlogarithmic(&*me.d_pitch.get(), result, Pitch_LEVEL_FREQUENCY, (unit as i64));
    cmd.FOR_REAL(result, &cat!(" ", Function_getUnitText(&*me.d_pitch.get(), Pitch_LEVEL_FREQUENCY, (unit as i64), 0), if part == SoundAnalysisArea_PART_CURSOR { " (interpolated pitch at CURSOR)".to_string() } else { cat!(" (mean pitch ", SoundAnalysisArea_partString_locative(part), ")") }));
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getMinimumPitch(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, false, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisiblePitch(me)?;
    let unit = me.dynamic_instancePref_pitch_unit();
    let mut result: f64 = Pitch_getMinimum(&me.d_pitch.get(), tmin, tmax, ek::kPitch_unit(unit), true)?;
    result = Function_convertToNonlogarithmic(&*me.d_pitch.get(), result, Pitch_LEVEL_FREQUENCY, (unit as i64));
    cmd.FOR_REAL(result, &cat!(" ", Function_getUnitText(&*me.d_pitch.get(), Pitch_LEVEL_FREQUENCY, (unit as i64), 0), " (minimum pitch ", SoundAnalysisArea_partString_locative(part), ")"));
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getMaximumPitch(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, false, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisiblePitch(me)?;
    let unit = me.dynamic_instancePref_pitch_unit();
    let mut result: f64 = Pitch_getMaximum(&me.d_pitch.get(), tmin, tmax, ek::kPitch_unit(unit), true)?;
    result = Function_convertToNonlogarithmic(&*me.d_pitch.get(), result, Pitch_LEVEL_FREQUENCY, (unit as i64));
    cmd.FOR_REAL(result, &cat!(" ", Function_getUnitText(&*me.d_pitch.get(), Pitch_LEVEL_FREQUENCY, (unit as i64), 0), " (maximum pitch ", SoundAnalysisArea_partString_locative(part), ")"));
    Ok(())
}
fn menu_cb_moveCursorToMinimumPitch(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    SoundAnalysisArea_haveVisiblePitch(me)?;
    if me.startSelection() == me.endSelection() {
        return throw("Empty selection.");
    } else {
        let mut time: f64 = 0.0;
        Pitch_getMinimumAndTime(&me.d_pitch.get(), me.startSelection(), me.endSelection(), ek::kPitch_unit(me.dynamic_instancePref_pitch_unit()), true, None, &mut time)?;
        if isundef(time) { return throw("Selection is voiceless."); }
        me.setSelection(time, time);
        Melder_assert(isdefined(me.startSelection()));
        FunctionEditor_selectionMarksChanged(me.functionEditor());
    }
    Ok(())
}
fn menu_cb_moveCursorToMaximumPitch(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    SoundAnalysisArea_haveVisiblePitch(me)?;
    if me.startSelection() == me.endSelection() {
        return throw("Empty selection.");
    } else {
        let mut time: f64 = 0.0;
        Pitch_getMaximumAndTime(&me.d_pitch.get(), me.startSelection(), me.endSelection(), ek::kPitch_unit(me.dynamic_instancePref_pitch_unit()), true, None, &mut time)?;
        if isundef(time) { return throw("Selection is voiceless."); }
        me.setSelection(time, time);
        Melder_assert(isdefined(me.startSelection()));
        FunctionEditor_selectionMarksChanged(me.functionEditor());
    }
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractVisiblePitchContour(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    SoundAnalysisArea_haveVisiblePitch(me)?;
    cmd.publica(me.d_pitch.data_copy(), "untitled")?;
    Ok(())
}
fn menu_cb_drawVisiblePitchContour(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Draw visible pitch contour", None)? {
    me.v_form_pictureWindow(cmd)?;
        cmd.COMMENT("Pitch:")?;
        cmd.BOOLEAN("speckle", "Speckle", false)?;
    me.v_form_pictureMargins(cmd)?;
    me.v_form_pictureSelection(cmd)?;
        cmd.BOOLEAN("garnish", "Garnish", true)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    me.v_ok_pictureWindow(cmd);
        cmd.SET_BOOLEAN("speckle", me.iB("pitch_picture_speckle"));
    me.v_ok_pictureMargins(cmd);
    me.v_ok_pictureSelection(cmd);
        cmd.SET_BOOLEAN("garnish", me.iB("pitch_picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut speckle = v.logico("speckle");
    let mut garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.setInstancePref("pitch_picture_speckle", speckle);
    me.v_do_pictureMargins(cmd, &v);
    me.v_do_pictureSelection(cmd, &v);
    me.setInstancePref("pitch_picture_garnish", garnish);
    SoundAnalysisArea_haveVisiblePitch(me)?;
    DataGui_pinta(me, |g| {
        let pitchUnit = me.dynamic_instancePref_pitch_unit();
        let pitchFloor_hidden: f64 = Function_convertStandardToSpecialUnit(&*me.d_pitch.get(), me.dynamic_instancePref_pitch_floor(), Pitch_LEVEL_FREQUENCY, (pitchUnit as i64));
        let pitchCeiling_hidden: f64 = Function_convertStandardToSpecialUnit(&*me.d_pitch.get(), me.dynamic_instancePref_pitch_ceilingOrTop(), Pitch_LEVEL_FREQUENCY, (pitchUnit as i64));
        let pitchFloor_overt: f64 = Function_convertToNonlogarithmic(&*me.d_pitch.get(), pitchFloor_hidden, Pitch_LEVEL_FREQUENCY, (pitchUnit as i64));
        let pitchCeiling_overt: f64 = Function_convertToNonlogarithmic(&*me.d_pitch.get(), pitchCeiling_hidden, Pitch_LEVEL_FREQUENCY, (pitchUnit as i64));
        let pitchViewFrom: f64 = me.dynamic_instancePref_pitch_viewFrom();
        let pitchViewTo: f64 = me.dynamic_instancePref_pitch_viewTo();
        let pitchViewFrom_overt: f64 = if pitchViewFrom < pitchViewTo { pitchViewFrom } else { pitchFloor_overt };
        let pitchViewTo_overt: f64 = if pitchViewFrom < pitchViewTo { pitchViewTo } else { pitchCeiling_overt };
        Pitch_draw(&me.d_pitch.get(), g, me.startWindow(), me.endWindow(), pitchViewFrom_overt, pitchViewTo_overt, garnish, speckle, ek::kPitch_unit(pitchUnit))?;
        FunctionArea_garnishPicture(me, g);
        Ok(())
    })?;
    Ok(())
}
fn menu_cb_showIntensity(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    me.setInstancePref("intensity_show", !me.iB("intensity_show"));
    GuiMenuItem_check(me.intensityToggle, me.iB("intensity_show"));
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_intensitySettings(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Intensity settings", Some("Intro 6.2. Configuring the intensity contour"))? {
        cmd.REAL("viewFrom", "left View range (dB)", me.dS("intensity_viewFrom"))?;
        cmd.REAL("viewTo", "right View range (dB)", me.dS("intensity_viewTo"))?;
        cmd.CHOICE_ENUM(&kSoundAnalysisArea_intensity_averagingMethod::E, "averagingMethod", "Averaging method", me.dE("intensity_averagingMethod"))?;
        cmd.BOOLEAN("subtractMeanPressure", "Subtract mean pressure", me.dB("intensity_subtractMeanPressure"))?;
        cmd.COMMENT("Note: the pitch floor is taken from the pitch settings.")?;
        cmd.MUTABLE_COMMENT("note2", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("viewFrom", me.iR("intensity_viewFrom"));
        cmd.SET_REAL("viewTo", me.iR("intensity_viewTo"));
        cmd.SET_ENUM("averagingMethod", &kSoundAnalysisArea_intensity_averagingMethod::E, me.iE("intensity_averagingMethod"));
        cmd.SET_BOOLEAN("subtractMeanPressure", me.iB("intensity_subtractMeanPressure"));
    if me.iE("timeStepStrategy") != me.dE("timeStepStrategy") {
            cmd.SET_STRING("note2", "Warning: you have a non-standard \"time step strategy\".");
    } else {
            cmd.SET_STRING("note2", "(your \"time step strategy\" has its standard value: automatic)");
    }
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut viewFrom = v.real("viewFrom");
    let mut viewTo = v.real("viewTo");
    let mut averagingMethod = v.opcion("averagingMethod");
    let mut subtractMeanPressure = v.logico("subtractMeanPressure");
    if !(viewTo > viewFrom) { return throw("The ceiling of the view range should be greater than the floor.") }
    me.setInstancePref("intensity_viewFrom", viewFrom);
    me.setInstancePref("intensity_viewTo", viewTo);
    me.setInstancePref("intensity_averagingMethod", averagingMethod);
    me.setInstancePref("intensity_subtractMeanPressure", subtractMeanPressure);
    me.d_intensity.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractVisibleIntensityContour(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    SoundAnalysisArea_haveVisibleIntensity(me)?;
    cmd.publica(me.d_intensity.data_copy(), "untitled")?;
    Ok(())
}
fn menu_cb_drawVisibleIntensityContour(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Draw visible intensity contour", None)? {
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
        cmd.SET_BOOLEAN("garnish", me.iB("intensity_picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.v_do_pictureMargins(cmd, &v);
    me.v_do_pictureSelection(cmd, &v);
    me.setInstancePref("intensity_picture_garnish", garnish);
    SoundAnalysisArea_haveVisibleIntensity(me)?;
    DataGui_pinta(me, |g| {
        Intensity_draw(&mut *me.d_intensity.get(), g, me.startWindow(), me.endWindow(), me.iR("intensity_viewFrom"), me.iR("intensity_viewTo"), garnish)?;
        FunctionArea_garnishPicture(me, g);
        Ok(())
    })?;
    Ok(())
}
fn INFO_DATA__intensityListing(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, true, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisibleIntensity(me)?;
    MelderInfo_open();
    MelderInfo_writeLine("Time_s   Intensity_dB");
    if part == SoundAnalysisArea_PART_CURSOR {
        let intensity: f64 = Vector_getValueAtX(&me.d_intensity.get(), tmin, Vector_CHANNEL_1, ek::kVector_valueInterpolation(kVector_valueInterpolation::LINEAR));
        MelderInfo_writeLine(&cat!(Melder_fixed(tmin, 6), "   ", Melder_fixed(intensity, 6)));
    } else {
        let mut i1: i64 = 0;
        let mut i2: i64 = 0;
        Sampled_getWindowSamples(&me.d_intensity.get(), tmin, tmax, &mut i1, &mut i2);
        for i in i1..=i2 {
            let time: f64 = Sampled_indexToX(&me.d_intensity.get(), i);
            let intensity: f64 = Vector_getValueAtX(&me.d_intensity.get(), time, Vector_CHANNEL_1, ek::kVector_valueInterpolation(kVector_valueInterpolation::NEAREST));
            MelderInfo_writeLine(&cat!(Melder_fixed(time, 6), "   ", Melder_fixed(intensity, 6)));
        }
    }
    MelderInfo_close();
    cmd.INFO_END();
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getIntensity(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, true, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisibleIntensity(me)?;
    let result: f64 = if part == SoundAnalysisArea_PART_CURSOR { Vector_getValueAtX(&me.d_intensity.get(), tmin, Vector_CHANNEL_1, ek::kVector_valueInterpolation(kVector_valueInterpolation::LINEAR)) } else { Intensity_getAverage(&me.d_intensity.get(), tmin, tmax, (me.iE("intensity_averagingMethod") as i64))? };
    let methodString = ["median", "mean-energy", "mean-sones", "mean-dB"];
    cmd.FOR_REAL(result, &cat!(if part == SoundAnalysisArea_PART_CURSOR { " dB (intensity at CURSOR)".to_string() } else { cat!(" dB (", methodString[(me.iE("intensity_averagingMethod") as i32) as usize], " intensity ", SoundAnalysisArea_partString_locative(part), ")") }));
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getMinimumIntensity(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, false, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisibleIntensity(me)?;
    let result: f64 = Vector_getMinimum(&me.d_intensity.get(), tmin, tmax, ek::kVector_peakInterpolation(kVector_peakInterpolation::PARABOLIC));
    cmd.FOR_REAL(result, &cat!(" dB (minimum intensity ", SoundAnalysisArea_partString_locative(part), ")"));
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getMaximumIntensity(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, false, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisibleIntensity(me)?;
    let result: f64 = Vector_getMaximum(&me.d_intensity.get(), tmin, tmax, ek::kVector_peakInterpolation(kVector_peakInterpolation::PARABOLIC));
    cmd.FOR_REAL(result, &cat!(" dB (maximum intensity ", SoundAnalysisArea_partString_locative(part), ")"));
    Ok(())
}
fn menu_cb_showFormants(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    me.setInstancePref("formant_show", !me.iB("formant_show"));
    GuiMenuItem_check(me.formantToggle, me.iB("formant_show"));
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_formantSettings(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Formant settings", Some("Intro 5.2. Configuring the formant contours"))? {
        cmd.POSITIVE("formantCeiling", "Formant ceiling (Hz)", me.dS("formant_ceiling"))?;
        cmd.POSITIVE("numberOfFormants", "Number of formants", me.dS("formant_numberOfFormants"))?;
        cmd.POSITIVE("windowLength", "Window length (s)", me.dS("formant_windowLength"))?;
        cmd.REAL("dynamicRange", "Dynamic range (dB)", me.dS("formant_dynamicRange"))?;
        cmd.POSITIVE("dotSize", "Dot size (mm)", me.dS("formant_dotSize"))?;
        cmd.MUTABLE_COMMENT("note1", "")?;
        cmd.MUTABLE_COMMENT("note2", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("formantCeiling", me.iR("formant_ceiling"));
        cmd.SET_REAL("numberOfFormants", me.iR("formant_numberOfFormants"));
        cmd.SET_REAL("windowLength", me.iR("formant_windowLength"));
        cmd.SET_REAL("dynamicRange", me.iR("formant_dynamicRange"));
        cmd.SET_REAL("dotSize", me.iR("formant_dotSize"));
    if me.iE("formant_method") != me.dE("formant_method") || me.iR("formant_preemphasisFrom") != Melder_atof(&me.dS("formant_preemphasisFrom")) {
            cmd.SET_STRING("note1", "Warning: you have non-standard \"advanced settings\".");
    } else {
            cmd.SET_STRING("note1", "(all of your \"advanced settings\" have their standard values)");
    }
    if me.iE("timeStepStrategy") != me.dE("timeStepStrategy") {
            cmd.SET_STRING("note2", "Warning: you have a non-standard \"time step strategy\".");
    } else {
            cmd.SET_STRING("note2", "(your \"time step strategy\" has its standard value: automatic)");
    }
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut formantCeiling = v.real("formantCeiling");
    let mut numberOfFormants = v.real("numberOfFormants");
    let mut windowLength = v.real("windowLength");
    let mut dynamicRange = v.real("dynamicRange");
    let mut dotSize = v.real("dotSize");
    me.setInstancePref("formant_ceiling", formantCeiling);
    me.setInstancePref("formant_numberOfFormants", numberOfFormants);
    me.setInstancePref("formant_windowLength", windowLength);
    me.setInstancePref("formant_dynamicRange", dynamicRange);
    me.setInstancePref("formant_dotSize", dotSize);
    me.d_formant.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_advancedFormantSettings(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Advanced formant settings", Some("Advanced formant settings..."))? {
        cmd.CHOICE_ENUM(&kSoundAnalysisArea_formant_analysisMethod::E, "method", "Method", me.dE("formant_method"))?;
        cmd.POSITIVE("preemphasisFrom", "Pre-emphasis from (Hz)", me.dS("formant_preemphasisFrom"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_ENUM("method", &kSoundAnalysisArea_formant_analysisMethod::E, me.iE("formant_method"));
        cmd.SET_REAL("preemphasisFrom", me.iR("formant_preemphasisFrom"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut method = v.opcion("method");
    let mut preemphasisFrom = v.real("preemphasisFrom");
    me.setInstancePref("formant_method", method);
    me.setInstancePref("formant_preemphasisFrom", preemphasisFrom);
    me.d_formant.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractVisibleFormantContour(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    SoundAnalysisArea_haveVisibleFormants(me)?;
    cmd.publica(me.d_formant.data_copy(), "untitled")?;
    Ok(())
}
fn menu_cb_drawVisibleFormantContour(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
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
    let mut garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.v_do_pictureMargins(cmd, &v);
    me.v_do_pictureSelection(cmd, &v);
    me.setInstancePref("formant_picture_garnish", garnish);
    SoundAnalysisArea_haveVisibleFormants(me)?;
    DataGui_pinta(me, |g| {
        Formant_drawSpeckles(&me.d_formant.get(), g, me.startWindow(), me.endWindow(), me.iR("spectrogram_viewTo"), me.iR("formant_dynamicRange"), garnish)?;
        FunctionArea_garnishPicture(me, g);
        Ok(())
    })?;
    Ok(())
}
fn INFO_DATA__formantListing(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, true, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisibleFormants(me)?;
    MelderInfo_open();
    MelderInfo_writeLine("Time_s   F1_Hz   F2_Hz   F3_Hz   F4_Hz");
    if part == SoundAnalysisArea_PART_CURSOR {
        let f1: f64 = Formant_getValueAtTime(&me.d_formant.get(), 1, tmin, ek::kFormant_unit(kFormant_unit::HERTZ))?;
        let f2: f64 = Formant_getValueAtTime(&me.d_formant.get(), 2, tmin, ek::kFormant_unit(kFormant_unit::HERTZ))?;
        let f3: f64 = Formant_getValueAtTime(&me.d_formant.get(), 3, tmin, ek::kFormant_unit(kFormant_unit::HERTZ))?;
        let f4: f64 = Formant_getValueAtTime(&me.d_formant.get(), 4, tmin, ek::kFormant_unit(kFormant_unit::HERTZ))?;
        MelderInfo_writeLine(&cat!(Melder_fixed(tmin, 6), "   ", Melder_fixed(f1, 6), "   ", Melder_fixed(f2, 6), "   ", Melder_fixed(f3, 6), "   ", Melder_fixed(f4, 6)));
    } else {
        let mut i1: i64 = 0;
        let mut i2: i64 = 0;
        Sampled_getWindowSamples(&me.d_formant.get(), tmin, tmax, &mut i1, &mut i2);
        for i in i1..=i2 {
            let t: f64 = Sampled_indexToX(&me.d_formant.get(), i);
            let f1: f64 = Formant_getValueAtTime(&me.d_formant.get(), 1, t, ek::kFormant_unit(kFormant_unit::HERTZ))?;
            let f2: f64 = Formant_getValueAtTime(&me.d_formant.get(), 2, t, ek::kFormant_unit(kFormant_unit::HERTZ))?;
            let f3: f64 = Formant_getValueAtTime(&me.d_formant.get(), 3, t, ek::kFormant_unit(kFormant_unit::HERTZ))?;
            let f4: f64 = Formant_getValueAtTime(&me.d_formant.get(), 4, t, ek::kFormant_unit(kFormant_unit::HERTZ))?;
            MelderInfo_writeLine(&cat!(Melder_fixed(t, 6), "   ", Melder_fixed(f1, 6), "   ", Melder_fixed(f2, 6), "   ", Melder_fixed(f3, 6), "   ", Melder_fixed(f4, 6)));
        }
    }
    MelderInfo_close();
    cmd.INFO_END();
    Ok(())
}
fn do_getFormant(mut me: SoundAnalysisArea, mut iformant: i64, cmd: EditorCommand) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, true, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisibleFormants(me)?;
    let result: f64 = if part == SoundAnalysisArea_PART_CURSOR { Formant_getValueAtTime(&me.d_formant.get(), iformant, tmin, ek::kFormant_unit(kFormant_unit::HERTZ))? } else { Formant_getMean(&me.d_formant.get(), iformant, tmin, tmax, ek::kFormant_unit(kFormant_unit::HERTZ))? };
    cmd.FOR_REAL(result, &cat!(if part == SoundAnalysisArea_PART_CURSOR { cat!(" Hz (nearest F", iformant, " to CURSOR)") } else { cat!(" Hz (mean F", iformant, " ", SoundAnalysisArea_partString_locative(part), ")") }));
    Ok(())
}
fn do_getBandwidth(mut me: SoundAnalysisArea, mut iformant: i64, cmd: EditorCommand) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, true, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisibleFormants(me)?;
    let result: f64 = if part == SoundAnalysisArea_PART_CURSOR { Formant_getBandwidthAtTime(&me.d_formant.get(), iformant, tmin, ek::kFormant_unit(kFormant_unit::HERTZ))? } else { Formant_getBandwidthAtTime(&me.d_formant.get(), iformant, 0.5 * (tmin + tmax), ek::kFormant_unit(kFormant_unit::HERTZ))? };
    cmd.FOR_REAL(result, &cat!(if part == SoundAnalysisArea_PART_CURSOR { cat!(" Hz (nearest B", iformant, " to CURSOR)") } else { cat!(" Hz (B", iformant, " in centre of ", SoundAnalysisArea_partString(part), ")") }));
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getFirstFormant(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_getFormant(me, 1, cmd)?;
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getFirstBandwidth(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_getBandwidth(me, 1, cmd)?;
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getSecondFormant(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_getFormant(me, 2, cmd)?;
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getSecondBandwidth(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_getBandwidth(me, 2, cmd)?;
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getThirdFormant(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_getFormant(me, 3, cmd)?;
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getThirdBandwidth(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_getBandwidth(me, 3, cmd)?;
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getFourthFormant(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_getFormant(me, 4, cmd)?;
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getFourthBandwidth(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    do_getBandwidth(me, 4, cmd)?;
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getFormant(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Get formant", None)? {
        cmd.NATURAL("formantNumber", "Formant number", "5")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut formantNumber = v.entero("formantNumber");
    do_getFormant(me, formantNumber, cmd)?;
    Ok(())
}
fn QUERY_DATA_FOR_REAL__getBandwidth(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Get bandwidth", None)? {
        cmd.NATURAL("formantNumber", "Formant number", "5")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut formantNumber = v.entero("formantNumber");
    do_getBandwidth(me, formantNumber, cmd)?;
    Ok(())
}
fn menu_cb_showPulses(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    me.setInstancePref("pulses_show", !me.iB("pulses_show"));
    GuiMenuItem_check(me.pulsesToggle, me.iB("pulses_show"));
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_advancedPulsesSettings(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Advanced pulses settings", Some("Advanced pulses settings..."))? {
        cmd.POSITIVE("maximumPeriodFactor", "Maximum period factor", me.dS("pulses_maximumPeriodFactor"))?;
        cmd.POSITIVE("maximumAmplitudeFactor", "Maximum amplitude factor", me.dS("pulses_maximumAmplitudeFactor"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("maximumPeriodFactor", me.iR("pulses_maximumPeriodFactor"));
        cmd.SET_REAL("maximumAmplitudeFactor", me.iR("pulses_maximumAmplitudeFactor"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut maximumPeriodFactor = v.real("maximumPeriodFactor");
    let mut maximumAmplitudeFactor = v.real("maximumAmplitudeFactor");
    me.setInstancePref("pulses_maximumPeriodFactor", maximumPeriodFactor);
    me.setInstancePref("pulses_maximumAmplitudeFactor", maximumAmplitudeFactor);
    me.d_pulses.reset();
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractVisiblePulses(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    SoundAnalysisArea_haveVisiblePulses(me)?;
    cmd.publica(me.d_pulses.data_copy(), "untitled")?;
    Ok(())
}
fn menu_cb_drawVisiblePulses(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Draw visible pulses", None)? {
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
        cmd.SET_BOOLEAN("garnish", me.iB("pulses_picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.v_do_pictureMargins(cmd, &v);
    me.v_do_pictureSelection(cmd, &v);
    me.setInstancePref("pulses_picture_garnish", garnish);
    SoundAnalysisArea_haveVisiblePulses(me)?;
    DataGui_pinta(me, |g| {
        PointProcess_draw(&me.d_pulses.get(), g, me.startWindow(), me.endWindow(), garnish)?;
        FunctionArea_garnishPicture(me, g);
        Ok(())
    })?;
    Ok(())
}
fn INFO_DATA__voiceReport(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, false, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisiblePulses(me)?;
    let mut sound = extractSoundOrNull(me, tmin, tmax)?;
    if sound.nulo() { return Ok(()); }
    MelderInfo_open();
    MelderInfo_writeLine(&cat!("-- Voice report for ", me.name, " --\nDate: ", praat_ordenes::a_mano::sistema::fecha(), "\n"));
    if me.iE("pitch_method") != kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION {
        if me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION {
            MelderInfo_writeLine("WARNING: some of the following measurements may be imprecise.\nFor more precision, go to “Pitch settings” and choose\nthe raw cross-correlation analysis method to optimize for voice research.\n");
        } else {
            MelderInfo_writeLine("WARNING: several of the following measurements, especially those on harmonicity, will be incorrect,\nbecause they are based on a sound from which higher frequencies have been filtered out.\nFor more correctness, go to “Pitch settings” and choose\nthe raw cross-correlation analysis method to optimize for voice research.\n");
        }
    }
    MelderInfo_writeLine(&cat!("Time range of ", SoundAnalysisArea_partString(part)));
    Sound_Pitch_PointProcess_voiceReport(&sound.get(), &me.d_pitch.get(), &me.d_pulses.get(), tmin, tmax, me.dynamic_instancePref_pitch_floor(), me.dynamic_instancePref_pitch_ceilingOrTop(), me.iR("pulses_maximumPeriodFactor"), me.iR("pulses_maximumAmplitudeFactor"), me.dynamic_instancePref_pitch_silenceThreshold(), me.dynamic_instancePref_pitch_voicingThreshold())?;
    if me.iE("pitch_method") != kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION {
        if me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION {
            MelderInfo_writeLine("\nWARNING: some of the above measurements may be imprecise.\nFor more precision, go to “Pitch settings” and choose\nthe raw cross-correlation analysis method to optimize for voice research.\n");
        } else {
            MelderInfo_writeLine("WARNING: several of the above measurements, especially those on harmonicity, will be incorrect,\nbecause they are based on a sound from which higher frequencies have been filtered out.\nFor more correctness, go to “Pitch settings” and choose\nthe raw cross-correlation analysis method to optimize for voice research.\n");
        }
    }
    MelderInfo_close();
    cmd.INFO_END();
    Ok(())
}
fn INFO_DATA__pulseListing(mut me: SoundAnalysisArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    makeQueriable(me, false, &mut tmin, &mut tmax)?;
    SoundAnalysisArea_haveVisiblePulses(me)?;
    MelderInfo_open();
    MelderInfo_writeLine("Time_s");
    let i1: i64 = PointProcess_getHighIndex(&me.d_pulses.get(), tmin);
    let i2: i64 = PointProcess_getLowIndex(&me.d_pulses.get(), tmax);
    for i in i1..=i2 {
        let t: f64 = me.d_pulses.t[i as usize - 1];
        MelderInfo_writeLine(&cat!(Melder_fixed(t, 12)));
    }
    MelderInfo_close();
    cmd.INFO_END();
    Ok(())
}
fn SoundAnalysisArea_v_draw_analysis(mut me: SoundAnalysisArea) -> R<()> {
    let pitchUnit = me.dynamic_instancePref_pitch_unit();
    let pitchFloor_hidden: f64 = Function_convertStandardToSpecialUnit(&Pitch::default(), me.dynamic_instancePref_pitch_floor(), Pitch_LEVEL_FREQUENCY, (pitchUnit as i64));
    let pitchCeiling_hidden: f64 = Function_convertStandardToSpecialUnit(&Pitch::default(), me.dynamic_instancePref_pitch_ceilingOrTop(), Pitch_LEVEL_FREQUENCY, (pitchUnit as i64));
    let pitchFloor_overt: f64 = Function_convertToNonlogarithmic(&Pitch::default(), pitchFloor_hidden, Pitch_LEVEL_FREQUENCY, (pitchUnit as i64));
    let pitchCeiling_overt: f64 = Function_convertToNonlogarithmic(&Pitch::default(), pitchCeiling_hidden, Pitch_LEVEL_FREQUENCY, (pitchUnit as i64));
    let pitchViewFrom: f64 = me.dynamic_instancePref_pitch_viewFrom();
    let pitchViewTo: f64 = me.dynamic_instancePref_pitch_viewTo();
    let verticalScaleIsLogarithmic: bool = Function_isUnitLogarithmic(&Pitch::default(), Pitch_LEVEL_FREQUENCY, (pitchUnit as i64));
    let pitchViewFrom_overt: f64 = if pitchViewFrom >= pitchViewTo { pitchFloor_overt } else if pitchViewFrom == 0.0 && verticalScaleIsLogarithmic { pitchViewTo / 1000.0 } else { pitchViewFrom };
    let pitchViewTo_overt: f64 = if pitchViewFrom < pitchViewTo { pitchViewTo } else { pitchCeiling_overt };
    let pitchViewFrom_hidden: f64 = if verticalScaleIsLogarithmic { log10(pitchViewFrom_overt) } else { pitchViewFrom_overt };
    let pitchViewTo_hidden: f64 = if verticalScaleIsLogarithmic { log10(pitchViewTo_overt) } else { pitchViewTo_overt };
    if me.endWindow() - me.startWindow() > me.iR("longestAnalysis") {
        Graphics_setWindow(me.graphics(), 0.0, 1.0, 0.0, 1.0);
        Graphics_setFont(me.graphics(), kGraphics_font_HELVETICA);
        Graphics_setFontSize(me.graphics(), 10.0);
        Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_HALF);
        Graphics_text(me.graphics(), 0.5, 0.67, &cat!("(To see the analyses, zoom in to at most ", Melder_half(me.iR("longestAnalysis")), " seconds,"));
        Graphics_text(me.graphics(), 0.5, 0.33, "or raise the “longest analysis” setting with “Show analyses” in the Analyses menu.)");
        Graphics_setFontSize(me.graphics(), 12.0);
        return Ok(());
    }
    if me.iB("spectrogram_show") { tryToHaveSpectrogram(me); }
    if me.iB("spectrogram_show") && me.d_spectrogramList.si() {
        let _ = con_graficos(me.graphics(), |g| SpectrogramList_paintInside(&me.d_spectrogramList.get(), g, me.startWindow(), me.endWindow(), me.iR("spectrogram_viewFrom"), me.iR("spectrogram_viewTo"), me.iR("spectrogram_maximum"), me.iB("spectrogram_autoscaling"), me.iR("spectrogram_dynamicRange"), me.iR("spectrogram_preemphasis"), me.iR("spectrogram_dynamicCompression"), ek::kSpectrogram_colourMap(me.iE("spectrogram_colourMap")), me.iB("spectrogram_invertColours")));
        if me.d_spectrogramList.items.len() == 3 && me.sound().si() && fabs(log(Graphics_dyWCtoMM(me.graphics(), SpectrogramList_at(&me.d_spectrogramList, 1).ymax - SpectrogramList_at(&me.d_spectrogramList, 1).ymin) / Graphics_dxWCtoMM(me.graphics(), SpectrogramList_at(&me.d_spectrogramList, 1).xmax - SpectrogramList_at(&me.d_spectrogramList, 1).xmin)) + 0.0934) < 0.02 {
            Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_TOP);
            Graphics_setFont(me.graphics(), kGraphics_font_TIMES);
            let s = me.sound();
            let mat = &s.z;
            let keys = praat_numeros::blake3::blake3_VEC_MAT(mat);
            if mat.ncol > 1_000_000 && keys[0] == 298_785_828.0 && keys[keys.len() - 1] == 769_191_326.0 {
                Graphics_setFontSize(me.graphics(), 24.0);
                let letra = |x: f64| char::from_u32(Melder_iround(x).unwrap_or(0) as u32).unwrap_or(' ');
                let delimiter = char::from_u32(letra(1e6 * mat[(3, 911_500)]) as u32 - 396).unwrap_or(' ');
                let annotation: String = std::iter::once(delimiter)
                    .chain([(1, 696_453), (1, 104_515), (2, 893_496), (3, 471_536), (2, 501_480), (1, 632_489), (2, 934_496), (1, 451_514), (1, 287_495), (3, 938_368), (3, 727_606), (2, 273_490)].map(|p| letra(1e4 * mat[p])))
                    .chain([delimiter]).collect();
                Graphics_text(me.graphics(), 0.5 * (me.startWindow() + me.endWindow()), me.iR("spectrogram_viewTo"), &annotation);
                Graphics_setFontSize(me.graphics(), 12.0);
            }
            Graphics_setFont(me.graphics(), kGraphics_font_HELVETICA);
        }
    }
    if me.iB("pitch_show") { tryToHavePitch(me); }
    if me.iB("pitch_show") && me.d_pitch.si() {
        let greatestNonUndersamplingTimeStep: f64 = 0.5 * periodsPerAnalysisWindow(me) / me.dynamic_instancePref_pitch_floor();
        let defaultTimeStep: f64 = 0.5 * greatestNonUndersamplingTimeStep;
        let timeStep: f64 = if me.iE("timeStepStrategy") == kSoundAnalysisArea_timeStepStrategy::FIXED_ { me.iR("fixedTimeStep") } else if me.iE("timeStepStrategy") == kSoundAnalysisArea_timeStepStrategy::VIEW_DEPENDENT { (me.endWindow() - me.startWindow()) / me.iI("numberOfTimeStepsPerView") as f64 } else { defaultTimeStep };
        let undersampled: bool = (timeStep > greatestNonUndersamplingTimeStep);
        let numberOfVisiblePitchPoints: i64 = (((me.endWindow() - me.startWindow()) / timeStep) as i64);
        Graphics_setColour(me.graphics(), Melder_CYAN);
        Graphics_setLineWidth(me.graphics(), 3.0);
        let drawingMethod = me.dynamic_instancePref_pitch_drawingMethod();
        if (drawingMethod == kSoundAnalysisArea_pitch_drawingMethod::AUTOMATIC && (undersampled || numberOfVisiblePitchPoints < 101)) || drawingMethod == kSoundAnalysisArea_pitch_drawingMethod::SPECKLE {
            let _ = con_graficos(me.graphics(), |g| Pitch_drawInside(&me.d_pitch.get(), g, me.startWindow(), me.endWindow(), pitchViewFrom_overt, pitchViewTo_overt, true, ek::kPitch_unit(pitchUnit)));
        }
        if (drawingMethod == kSoundAnalysisArea_pitch_drawingMethod::AUTOMATIC && !undersampled) || drawingMethod == kSoundAnalysisArea_pitch_drawingMethod::CURVE {
            let _ = con_graficos(me.graphics(), |g| Pitch_drawInside(&me.d_pitch.get(), g, me.startWindow(), me.endWindow(), pitchViewFrom_overt, pitchViewTo_overt, false, ek::kPitch_unit(pitchUnit)));
        }
        Graphics_setColour(me.graphics(), Melder_BLUE);
        Graphics_setLineWidth(me.graphics(), 1.0);
        if (drawingMethod == kSoundAnalysisArea_pitch_drawingMethod::AUTOMATIC && (undersampled || numberOfVisiblePitchPoints < 101)) || drawingMethod == kSoundAnalysisArea_pitch_drawingMethod::SPECKLE {
            let _ = con_graficos(me.graphics(), |g| Pitch_drawInside(&me.d_pitch.get(), g, me.startWindow(), me.endWindow(), pitchViewFrom_overt, pitchViewTo_overt, true, ek::kPitch_unit(pitchUnit)));
        }
        if (drawingMethod == kSoundAnalysisArea_pitch_drawingMethod::AUTOMATIC && !undersampled) || drawingMethod == kSoundAnalysisArea_pitch_drawingMethod::CURVE {
            let _ = con_graficos(me.graphics(), |g| Pitch_drawInside(&me.d_pitch.get(), g, me.startWindow(), me.endWindow(), pitchViewFrom_overt, pitchViewTo_overt, false, ek::kPitch_unit(pitchUnit)));
        }
        Graphics_setColour(me.graphics(), Melder_BLACK);
    }
    if me.iB("intensity_show") { tryToHaveIntensity(me); }
    if me.iB("intensity_show") && me.d_intensity.si() {
        Graphics_setColour(me.graphics(), Melder_LIME);
        Graphics_setLineWidth(me.graphics(), 3.0);
        let _ = con_graficos(me.graphics(), |g| Intensity_drawInside(&mut *me.d_intensity.get(), g, me.startWindow(), me.endWindow(), me.iR("intensity_viewFrom"), me.iR("intensity_viewTo")));
        Graphics_setColour(me.graphics(), Melder_GREEN);
        Graphics_setLineWidth(me.graphics(), 1.0);
        let _ = con_graficos(me.graphics(), |g| Intensity_drawInside(&mut *me.d_intensity.get(), g, me.startWindow(), me.endWindow(), me.iR("intensity_viewFrom"), me.iR("intensity_viewTo")));
        Graphics_setColour(me.graphics(), Melder_BLACK);
    }
    me.v_draw_analysis_formants();
    if me.iB("pitch_show") {
        let mut pitchCursor_overt: f64 = undefined;
        let mut pitchCursor_hidden: f64 = undefined;
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), pitchViewFrom_hidden, pitchViewTo_hidden);
        Graphics_setColour(me.graphics(), por(1.2, Melder_BLUE));
        if me.d_pitch.si() {
            if me.startSelection() == me.endSelection() {
                pitchCursor_hidden = Pitch_getValueAtTime(&me.d_pitch.get(), me.startSelection(), ek::kPitch_unit(pitchUnit), true)?;
            } else {
                pitchCursor_hidden = Pitch_getMean(&me.d_pitch.get(), me.startSelection(), me.endSelection(), ek::kPitch_unit(pitchUnit))?;
            }
            pitchCursor_overt = Function_convertToNonlogarithmic(&*me.d_pitch.get(), pitchCursor_hidden, Pitch_LEVEL_FREQUENCY, (pitchUnit as i64));
            if isdefined(pitchCursor_hidden) {
                Graphics_setColour(me.graphics(), colour(0.6, 0.0, 0.4));
                Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
                Graphics_text(me.graphics(), me.endWindow(), pitchCursor_hidden, &cat!(Melder_graphicalHalf(pitchCursor_overt), " ", Function_getUnitText(&*me.d_pitch.get(), Pitch_LEVEL_FREQUENCY, (pitchUnit as i64), Function_UNIT_TEXT_SHORT | Function_UNIT_TEXT_GRAPHICAL)));
                Graphics_setColour(me.graphics(), por(1.2, Melder_BLUE));
            }
            if isundef(pitchCursor_hidden) || Graphics_dyWCtoMM(me.graphics(), pitchCursor_hidden - pitchViewFrom_hidden) > 4.0 {
                Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
                Graphics_text(me.graphics(), me.endWindow(), pitchViewFrom_hidden - Graphics_dyMMtoWC(me.graphics(), 0.5), &cat!(Melder_graphicalHalf(pitchViewFrom_overt), " ", Function_getUnitText(&*me.d_pitch.get(), Pitch_LEVEL_FREQUENCY, (pitchUnit as i64), Function_UNIT_TEXT_SHORT | Function_UNIT_TEXT_GRAPHICAL)));
            }
            if isundef(pitchCursor_hidden) || Graphics_dyWCtoMM(me.graphics(), pitchViewTo_hidden - pitchCursor_hidden) > 4.0 {
                Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
                Graphics_text(me.graphics(), me.endWindow(), pitchViewTo_hidden, &cat!(Melder_graphicalHalf(pitchViewTo_overt), " ", Function_getUnitText(&*me.d_pitch.get(), Pitch_LEVEL_FREQUENCY, (pitchUnit as i64), Function_UNIT_TEXT_SHORT | Function_UNIT_TEXT_GRAPHICAL)));
            }
        } else {
            Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_HALF);
            Graphics_setFontSize(me.graphics(), 10.0);
            Graphics_text(me.graphics(), 0.5 * (me.startWindow() + me.endWindow()), 0.5 * (pitchViewFrom_hidden + pitchViewTo_hidden), "(Cannot show pitch contour. Zoom out or change bottom of pitch range in pitch settings.)");
            Graphics_setFontSize(me.graphics(), 12.0);
        }
        Graphics_setColour(me.graphics(), Melder_BLACK);
    }
    if me.iB("intensity_show") {
        let mut intensityCursor: f64 = undefined;
        let textColour;
        let hor;
        let mut vert: i32 = 0;
        let mut y: f64 = 0.0;
        if !me.iB("pitch_show") {
            textColour = por(1.2, Melder_GREEN);
            hor = Graphics_LEFT;
            vert = Graphics_HALF;
            y = me.endWindow();
        } else if !me.iB("spectrogram_show") && !me.iB("formant_show") {
            textColour = por(1.2, Melder_GREEN);
            hor = Graphics_RIGHT;
            vert = Graphics_HALF;
            y = me.startWindow();
        } else {
            textColour = if me.iB("spectrogram_show") { Melder_LIME } else { por(1.2, Melder_GREEN) };
            hor = Graphics_RIGHT;
            vert = -1;
            y = me.endWindow();
        }
        if me.iR("intensity_viewTo") > me.iR("intensity_viewFrom") {
            Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), me.iR("intensity_viewFrom"), me.iR("intensity_viewTo"));
            if me.d_intensity.si() {
                if me.startSelection() == me.endSelection() {
                    intensityCursor = Vector_getValueAtX(&me.d_intensity.get(), me.startSelection(), Vector_CHANNEL_1, ek::kVector_valueInterpolation(kVector_valueInterpolation::LINEAR));
                } else {
                    intensityCursor = Intensity_getAverage(&me.d_intensity.get(), me.startSelection(), me.endSelection(), (me.iE("intensity_averagingMethod") as i64))?;
                }
            }
            Graphics_setColour(me.graphics(), textColour);
            let intensityCursorVisible: bool = (isdefined(intensityCursor) && intensityCursor > me.iR("intensity_viewFrom") && intensityCursor < me.iR("intensity_viewTo"));
            if intensityCursorVisible {
                let methodString = [" (.5)", " (μE)", " (μS)", " (μ)"];
                Graphics_setTextAlignment(me.graphics(), hor, Graphics_HALF);
                Graphics_text(me.graphics(), y, intensityCursor, &cat!(Melder_graphicalHalf(intensityCursor), " dB", if me.startSelection() == me.endSelection() { "" } else { methodString[(me.iE("intensity_averagingMethod") as i32) as usize] }));
            }
            if !intensityCursorVisible || Graphics_dyWCtoMM(me.graphics(), intensityCursor - me.iR("intensity_viewFrom")) > 5.0 {
                Graphics_setTextAlignment(me.graphics(), hor, if vert == -1 { Graphics_BOTTOM } else { Graphics_HALF });
                Graphics_text(me.graphics(), y, me.iR("intensity_viewFrom") - Graphics_dyMMtoWC(me.graphics(), 0.5), &cat!(Melder_graphicalHalf(me.iR("intensity_viewFrom")), " dB"));
            }
            if !intensityCursorVisible || Graphics_dyWCtoMM(me.graphics(), me.iR("intensity_viewTo") - intensityCursor) > 5.0 {
                Graphics_setTextAlignment(me.graphics(), hor, if vert == -1 { Graphics_TOP } else { Graphics_HALF });
                Graphics_text(me.graphics(), y, me.iR("intensity_viewTo"), &cat!(Melder_graphicalHalf(me.iR("intensity_viewTo")), " dB"));
            }
            Graphics_setColour(me.graphics(), Melder_BLACK);
        }
    }
    if me.iB("spectrogram_show") || me.iB("formant_show") {
        let frequencyCursorVisible: bool = (me.d_spectrogram_cursor > me.iR("spectrogram_viewFrom") && me.d_spectrogram_cursor < me.iR("spectrogram_viewTo"));
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), me.iR("spectrogram_viewFrom"), me.iR("spectrogram_viewTo"));
        Graphics_setLineType(me.graphics(), Graphics_DRAWN);
        Graphics_setColour(me.graphics(), DataGuiColour_NONEDITABLE);
        if !frequencyCursorVisible || Graphics_dyWCtoMM(me.graphics(), me.d_spectrogram_cursor - me.iR("spectrogram_viewFrom")) > 5.0 {
            Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
            Graphics_text(me.graphics(), me.startWindow(), me.iR("spectrogram_viewFrom") - Graphics_dyMMtoWC(me.graphics(), 0.5), &cat!(Melder_graphicalHalf(me.iR("spectrogram_viewFrom")), " Hz"));
        }
        if !frequencyCursorVisible || Graphics_dyWCtoMM(me.graphics(), me.iR("spectrogram_viewTo") - me.d_spectrogram_cursor) > 5.0 {
            Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
            Graphics_text(me.graphics(), me.startWindow(), me.iR("spectrogram_viewTo"), &cat!(Melder_graphicalHalf(me.iR("spectrogram_viewTo")), " Hz"));
        }
        Graphics_setLineType(me.graphics(), Graphics_DOTTED);
        Graphics_setColour(me.graphics(), DataGuiColour_NONEDITABLE_SELECTED);
        if frequencyCursorVisible {
            let x: f64 = me.startWindow();
            let y: f64 = me.d_spectrogram_cursor;
            Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
            Graphics_text(me.graphics(), x, y, &cat!(Melder_graphicalHalf(y), " Hz"));
            Graphics_line(me.graphics(), x, y, me.endWindow(), y);
        }
        Graphics_setLineType(me.graphics(), Graphics_DRAWN);
    }
    Ok(())
}
pub struct claseSoundAnalysisArea; pub const cSoundAnalysisArea: claseSoundAnalysisArea = claseSoundAnalysisArea;
impl Clase for claseSoundAnalysisArea {
    fn nombre(&self) -> &'static str { "SoundAnalysisArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v_computeAuxiliaryData(&self, dg: DataGui) { dg.v_reset_analysis() }
    fn v_windowChanged(&self, dg: DataGui) { dg.v_reset_analysis() }
    fn v_hasSpectrogram(&self, _: DataGui) -> bool { true }
    fn v_hasPitch(&self, _: DataGui) -> bool { true }
    fn v_hasIntensity(&self, _: DataGui) -> bool { true }
    fn v_hasFormants(&self, _: DataGui) -> bool { true }
    fn v_hasPulses(&self, _: DataGui) -> bool { true }
    fn v_reset_analysis(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        me.d_spectrogramList.reset();
        me.d_pitch.reset();
        me.d_intensity.reset();
        me.d_formant.reset();
        me.d_pulses.reset();
    }
    fn v_mouse(&self, dg: DataGui, event: &GuiDrawingArea_MouseEvent, x_world: f64, localY_fraction: f64) -> R<bool> { let mut me: SoundAnalysisArea = dg.como();
        if x_world > me.startWindow() && x_world < me.endWindow() {
            me.d_spectrogram_cursor = localY_fraction * me.iR("spectrogram_viewTo") + (1.0 - localY_fraction) * me.iR("spectrogram_viewFrom");
        }
        Ok(FunctionEditor_defaultMouseInWideDataView(me.functionEditor(), &event, x_world))
    }
    fn v_spectrogramInfo(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        MelderInfo_writeLine(&cat!("Spectrogram show: ", me.iB("spectrogram_show")));
        MelderInfo_writeLine(&cat!("Spectrogram view from: ", me.iR("spectrogram_viewFrom"), " Hz"));
        MelderInfo_writeLine(&cat!("Spectrogram view to: ", me.iR("spectrogram_viewTo"), " Hz"));
        MelderInfo_writeLine(&cat!("Spectrogram window length: ", me.iR("spectrogram_windowLength"), " seconds"));
        MelderInfo_writeLine(&cat!("Spectrogram dynamic range: ", me.iR("spectrogram_dynamicRange"), " dB"));
        MelderInfo_writeLine(&cat!("Spectrogram number of time steps: ", me.iI("spectrogram_timeSteps")));
        MelderInfo_writeLine(&cat!("Spectrogram number of frequency steps: ", me.iI("spectrogram_frequencySteps")));
        MelderInfo_writeLine(&cat!("Spectrogram method: ", "Fourier"));
        MelderInfo_writeLine(&cat!("Spectrogram window shape: ", kSound_to_Spectrogram_windowShape::E.texto(me.iE("spectrogram_windowShape"))));
        MelderInfo_writeLine(&cat!("Spectrogram autoscaling: ", me.iB("spectrogram_autoscaling")));
        MelderInfo_writeLine(&cat!("Spectrogram maximum: ", me.iR("spectrogram_maximum"), " dB/Hz"));
        MelderInfo_writeLine(&cat!("Spectrogram pre-emphasis: ", me.iR("spectrogram_preemphasis"), " dB/octave"));
        MelderInfo_writeLine(&cat!("Spectrogram dynamicCompression: ", me.iR("spectrogram_dynamicCompression")));
        MelderInfo_writeLine(&cat!("Spectrogram cursor frequency: ", me.d_spectrogram_cursor, " Hz"));
    }
    fn v_pitchInfo(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        MelderInfo_writeLine(&cat!("Pitch show: ", me.iB("pitch_show")));
        MelderInfo_writeLine(&cat!("Pitch method: ", kSoundAnalysisArea_pitch_analysisMethod::E.texto(me.iE("pitch_method"))));
        let mut unitText = Function_getUnitText(&Pitch::default(), Pitch_LEVEL_FREQUENCY, (me.iE("pitch_filteredAC_unit") as i64), Function_UNIT_TEXT_MENU);
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) floor: ", me.iR("pitch_filteredAC_floor"), " Hz"));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) top: ", me.iR("pitch_filteredAC_top"), " Hz"));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) unit: ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) drawing method: ", kSoundAnalysisArea_pitch_drawingMethod::E.texto(me.iE("pitch_filteredAC_drawingMethod"))));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) view from: ", me.iR("pitch_filteredAC_viewFrom"), " ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) view to: ", me.iR("pitch_filteredAC_viewTo"), " ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) max. number of candidates: ", me.iI("pitch_filteredAC_maximumNumberOfCandidates")));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) very accurate: ", me.iB("pitch_filteredAC_veryAccurate")));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) attenuation at top: ", me.iR("pitch_filteredAC_attenuationAtTop")));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) silence threshold: ", me.iR("pitch_filteredAC_silenceThreshold"), " of global peak"));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) voicing threshold: ", me.iR("pitch_filteredAC_voicingThreshold"), " (periodic power / total power)"));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) octave cost: ", me.iR("pitch_filteredAC_octaveCost"), " per octave"));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) octave jump cost: ", me.iR("pitch_filteredAC_octaveJumpCost"), " per octave"));
        MelderInfo_writeLine(&cat!("Pitch (filtered autocorrelation) voiced/unvoiced cost: ", me.iR("pitch_filteredAC_voicedUnvoicedCost")));
        unitText = Function_getUnitText(&Pitch::default(), Pitch_LEVEL_FREQUENCY, (me.iE("pitch_rawCC_unit") as i64), Function_UNIT_TEXT_MENU);
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) floor: ", me.iR("pitch_rawCC_floor"), " Hz"));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) ceiling: ", me.iR("pitch_rawCC_ceiling"), " Hz"));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) unit: ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) drawing method: ", kSoundAnalysisArea_pitch_drawingMethod::E.texto(me.iE("pitch_rawCC_drawingMethod"))));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) view from: ", me.iR("pitch_rawCC_viewFrom"), " ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) view to: ", me.iR("pitch_rawCC_viewTo"), " ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) max. number of candidates: ", me.iI("pitch_rawCC_maximumNumberOfCandidates")));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) very accurate: ", me.iB("pitch_rawCC_veryAccurate")));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) silence threshold: ", me.iR("pitch_rawCC_silenceThreshold"), " of global peak"));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) voicing threshold: ", me.iR("pitch_rawCC_voicingThreshold"), " (periodic power / total power)"));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) octave cost: ", me.iR("pitch_rawCC_octaveCost"), " per octave"));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) octave jump cost: ", me.iR("pitch_rawCC_octaveJumpCost"), " per octave"));
        MelderInfo_writeLine(&cat!("Pitch (raw cross-correlation) voiced/unvoiced cost: ", me.iR("pitch_rawCC_voicedUnvoicedCost")));
        unitText = Function_getUnitText(&Pitch::default(), Pitch_LEVEL_FREQUENCY, (me.iE("pitch_rawAC_unit") as i64), Function_UNIT_TEXT_MENU);
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) floor: ", me.iR("pitch_rawAC_floor"), " Hz"));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) ceiling: ", me.iR("pitch_rawAC_ceiling"), " Hz"));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) unit: ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) drawing method: ", kSoundAnalysisArea_pitch_drawingMethod::E.texto(me.iE("pitch_rawAC_drawingMethod"))));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) view from: ", me.iR("pitch_rawAC_viewFrom"), " ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) view to: ", me.iR("pitch_rawAC_viewTo"), " ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) max. number of candidates: ", me.iI("pitch_rawAC_maximumNumberOfCandidates")));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) very accurate: ", me.iB("pitch_rawAC_veryAccurate")));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) silence threshold: ", me.iR("pitch_rawAC_silenceThreshold"), " of global peak"));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) voicing threshold: ", me.iR("pitch_rawAC_voicingThreshold"), " (periodic power / total power)"));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) octave cost: ", me.iR("pitch_rawAC_octaveCost"), " per octave"));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) octave jump cost: ", me.iR("pitch_rawAC_octaveJumpCost"), " per octave"));
        MelderInfo_writeLine(&cat!("Pitch (raw autocorrelation) voiced/unvoiced cost: ", me.iR("pitch_rawAC_voicedUnvoicedCost")));
        unitText = Function_getUnitText(&Pitch::default(), Pitch_LEVEL_FREQUENCY, (me.iE("pitch_filteredCC_unit") as i64), Function_UNIT_TEXT_MENU);
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) floor: ", me.iR("pitch_filteredCC_floor"), " Hz"));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) top: ", me.iR("pitch_filteredCC_top"), " Hz"));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) unit: ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) drawing method: ", kSoundAnalysisArea_pitch_drawingMethod::E.texto(me.iE("pitch_filteredCC_drawingMethod"))));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) view from: ", me.iR("pitch_filteredCC_viewFrom"), " ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) view to: ", me.iR("pitch_filteredCC_viewTo"), " ", unitText));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) max. number of candidates: ", me.iI("pitch_filteredCC_maximumNumberOfCandidates")));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) very accurate: ", me.iB("pitch_filteredCC_veryAccurate")));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) attenuation at top: ", me.iR("pitch_filteredCC_attenuationAtTop")));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) silence threshold: ", me.iR("pitch_filteredCC_silenceThreshold"), " of global peak"));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) voicing threshold: ", me.iR("pitch_filteredCC_voicingThreshold"), " (periodic power / total power)"));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) octave cost: ", me.iR("pitch_filteredCC_octaveCost"), " per octave"));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) octave jump cost: ", me.iR("pitch_filteredCC_octaveJumpCost"), " per octave"));
        MelderInfo_writeLine(&cat!("Pitch (filtered cross-correlation) voiced/unvoiced cost: ", me.iR("pitch_filteredCC_voicedUnvoicedCost")));
    }
    fn v_intensityInfo(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        MelderInfo_writeLine(&cat!("Intensity show: ", me.iB("intensity_show")));
        MelderInfo_writeLine(&cat!("Intensity view from: ", me.iR("intensity_viewFrom"), " dB"));
        MelderInfo_writeLine(&cat!("Intensity view to: ", me.iR("intensity_viewTo"), " dB"));
        MelderInfo_writeLine(&cat!("Intensity averaging method: ", kSoundAnalysisArea_intensity_averagingMethod::E.texto(me.iE("intensity_averagingMethod"))));
        MelderInfo_writeLine(&cat!("Intensity subtract mean pressure: ", me.iB("intensity_subtractMeanPressure")));
    }
    fn v_formantsInfo(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        MelderInfo_writeLine(&cat!("Formant show: ", me.iB("formant_show")));
        MelderInfo_writeLine(&cat!("Formant ceiling: ", me.iR("formant_ceiling"), " Hz"));
        MelderInfo_writeLine(&cat!("Formant number of poles: ", Melder_iround(2.0 * me.iR("formant_numberOfFormants")).unwrap_or(0)));
        MelderInfo_writeLine(&cat!("Formant window length: ", me.iR("formant_windowLength"), " seconds"));
        MelderInfo_writeLine(&cat!("Formant dynamic range: ", me.iR("formant_dynamicRange"), " dB"));
        MelderInfo_writeLine(&cat!("Formant dot size: ", me.iR("formant_dotSize"), " mm"));
        MelderInfo_writeLine(&cat!("Formant method: ", kSoundAnalysisArea_formant_analysisMethod::E.texto(me.iE("formant_method"))));
        MelderInfo_writeLine(&cat!("Formant pre-emphasis from: ", me.iR("formant_preemphasisFrom"), " Hz"));
    }
    fn v_pulsesInfo(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        MelderInfo_writeLine(&cat!("Pulses show: ", me.iB("pulses_show")));
        MelderInfo_writeLine(&cat!("Pulses maximum period factor: ", me.iR("pulses_maximumPeriodFactor")));
        MelderInfo_writeLine(&cat!("Pulses maximum amplitude factor: ", me.iR("pulses_maximumAmplitudeFactor")));
    }
    fn v1_info(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        MelderInfo_writeLine(&cat!("Longest analysis: ", me.iR("longestAnalysis"), " seconds"));
        if me.v_hasSpectrogram() { me.v_spectrogramInfo(); }
        if me.v_hasPitch() { me.v_pitchInfo(); }
        if me.v_hasIntensity() { me.v_intensityInfo(); }
        if me.v_hasFormants() { me.v_formantsInfo(); }
        if me.v_hasPulses() { me.v_pulsesInfo(); }
        let logTargetTexts = ["log file only", "Info window only", "log file and Info window"];
        let log1TargetText = logTargetTexts[(me.iB("log1_toLogFile") as i32 + 2 * me.iB("log1_toInfoWindow") as i32 - 1) as usize - 1];
        MelderInfo_writeLine(&cat!("Log 1 target: ", log1TargetText));
        MelderInfo_writeLine(&cat!("Log 1 file: ", me.iS("log1_fileName")));
        MelderInfo_writeLine(&cat!("Log 1 format: ", me.iS("log1_format")));
        let log2TargetText = logTargetTexts[(me.iB("log2_toLogFile") as i32 + 2 * me.iB("log2_toInfoWindow") as i32 - 1) as usize - 1];
        MelderInfo_writeLine(&cat!("Log 2 target: ", log2TargetText));
        MelderInfo_writeLine(&cat!("Log 2 file: ", me.iS("log2_fileName")));
        MelderInfo_writeLine(&cat!("Log 2 format: ", me.iS("log2_format")));
        MelderInfo_writeLine(&cat!("Log 3 script: ", me.iS("logScript3")));
        MelderInfo_writeLine(&cat!("Log 4 script: ", me.iS("logScript4")));
        if me.v_hasPitch() {
            let mut pitchMethod = me.iE("pitch_method");
            if pitchMethod == kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION {
                MelderInfo_writeLine("\nCOMPATIBILITY (obsolete settings for the benefit of old scripts):");
                MelderInfo_writeLine(&cat!("Pitch max. number of candidates: ", me.iI("pitch_rawAC_maximumNumberOfCandidates")));
                MelderInfo_writeLine(&cat!("Pitch very accurate: ", me.iB("pitch_rawAC_veryAccurate")));
                MelderInfo_writeLine(&cat!("Pitch silence threshold: ", me.iR("pitch_rawAC_silenceThreshold"), " of global peak"));
                MelderInfo_writeLine(&cat!("Pitch voicing threshold: ", me.iR("pitch_rawAC_voicingThreshold"), " (periodic power / total power)"));
                MelderInfo_writeLine(&cat!("Pitch octave cost: ", me.iR("pitch_rawAC_octaveCost"), " per octave"));
                MelderInfo_writeLine(&cat!("Pitch octave jump cost: ", me.iR("pitch_rawAC_octaveJumpCost"), " per octave"));
                MelderInfo_writeLine(&cat!("Pitch voiced/unvoiced cost: ", me.iR("pitch_rawAC_voicedUnvoicedCost")));
            } else if pitchMethod == kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION {
                MelderInfo_writeLine("\nCOMPATIBILITY (obsolete settings for the benefit of old scripts):");
                MelderInfo_writeLine(&cat!("Pitch max. number of candidates: ", me.iI("pitch_rawCC_maximumNumberOfCandidates")));
                MelderInfo_writeLine(&cat!("Pitch very accurate: ", me.iB("pitch_rawCC_veryAccurate")));
                MelderInfo_writeLine(&cat!("Pitch silence threshold: ", me.iR("pitch_rawCC_silenceThreshold"), " of global peak"));
                MelderInfo_writeLine(&cat!("Pitch voicing threshold: ", me.iR("pitch_rawCC_voicingThreshold"), " (periodic power / total power)"));
                MelderInfo_writeLine(&cat!("Pitch octave cost: ", me.iR("pitch_rawCC_octaveCost"), " per octave"));
                MelderInfo_writeLine(&cat!("Pitch octave jump cost: ", me.iR("pitch_rawCC_octaveJumpCost"), " per octave"));
                MelderInfo_writeLine(&cat!("Pitch voiced/unvoiced cost: ", me.iR("pitch_rawCC_voicedUnvoicedCost")));
            }
        }
    }
    fn v_createMenuItems_formant(&self, dg: DataGui, menu: EditorMenu) { let mut me: SoundAnalysisArea = dg.como();
        me.formantToggle = FunctionAreaMenu_addCommand(menu, "Show formants", GuiMenu_CHECKBUTTON | (if me.iB("formant_show") { GuiMenu_TOGGLE_ON } else { 0 }), cb!(menu_cb_showFormants), me);
        FunctionAreaMenu_addCommand(menu, "Formant settings...", 0, cb!(menu_cb_formantSettings), me);
        FunctionAreaMenu_addCommand(menu, "Advanced formant settings...", 0, cb!(menu_cb_advancedFormantSettings), me);
        FunctionAreaMenu_addCommand(menu, "- Query formants:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Formant listing", GuiMenu_F1 | GuiMenu_COMMAND | GuiMenu_DEPTH_1, cb!(INFO_DATA__formantListing), me);
        FunctionAreaMenu_addCommand(menu, "Get first formant", GuiMenu_F1 | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getFirstFormant), me);
        FunctionAreaMenu_addCommand(menu, "Get first bandwidth", 1, cb!(QUERY_DATA_FOR_REAL__getFirstBandwidth), me);
        FunctionAreaMenu_addCommand(menu, "Get second formant", GuiMenu_F2 | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getSecondFormant), me);
        FunctionAreaMenu_addCommand(menu, "Get second bandwidth", 1, cb!(QUERY_DATA_FOR_REAL__getSecondBandwidth), me);
        FunctionAreaMenu_addCommand(menu, "Get third formant", GuiMenu_F3 | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getThirdFormant), me);
        FunctionAreaMenu_addCommand(menu, "Get third bandwidth", 1, cb!(QUERY_DATA_FOR_REAL__getThirdBandwidth), me);
        FunctionAreaMenu_addCommand(menu, "Get fourth formant", GuiMenu_F4 | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getFourthFormant), me);
        FunctionAreaMenu_addCommand(menu, "Get fourth bandwidth", 1, cb!(QUERY_DATA_FOR_REAL__getFourthBandwidth), me);
        FunctionAreaMenu_addCommand(menu, "Get formant...", 1, cb!(QUERY_DATA_FOR_REAL__getFormant), me);
        FunctionAreaMenu_addCommand(menu, "Get bandwidth...", 1, cb!(QUERY_DATA_FOR_REAL__getBandwidth), me);
        FunctionAreaMenu_addCommand(menu, "- Draw formants to picture window:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Draw visible formant contour...", 1, cb!(menu_cb_drawVisibleFormantContour), me);
        FunctionAreaMenu_addCommand(menu, "- Extract formants to objects window:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Extract visible formant contour", 1, cb!(CONVERT_DATA_TO_ONE__ExtractVisibleFormantContour), me);
    }
    fn v_createMenus(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        if me.v_hasSpectrogram() && me.v_hasPitch() && me.v_hasIntensity() && me.v_hasPulses() {
            let mut menu = Editor_addMenu(me.functionEditor(), "Analyses", 0);
            FunctionAreaMenu_addCommand(menu, "Show analyses...", 0, cb!(menu_cb_showAnalyses), me);
            FunctionAreaMenu_addCommand(menu, "Time step settings...", 0, cb!(menu_cb_timeStepSettings), me);
            FunctionAreaMenu_addCommand(menu, "-- query log --", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Log settings...", 0, cb!(menu_cb_logSettings), me);
            FunctionAreaMenu_addCommand(menu, "Delete log file 1", 0, cb!(menu_cb_deleteLogFile1), me);
            FunctionAreaMenu_addCommand(menu, "Delete log file 2", 0, cb!(menu_cb_deleteLogFile2), me);
            FunctionAreaMenu_addCommand(menu, "Log 1", GuiMenu_F12, cb!(menu_cb_log1), me);
            FunctionAreaMenu_addCommand(menu, "Log 2", GuiMenu_F12 | GuiMenu_SHIFT, cb!(menu_cb_log2), me);
            FunctionAreaMenu_addCommand(menu, "Log script 3 (...)", GuiMenu_F12 | GuiMenu_OPTION, cb!(menu_cb_logScript3), me);
            FunctionAreaMenu_addCommand(menu, "Log script 4 (...)", GuiMenu_F12 | GuiMenu_COMMAND, cb!(menu_cb_logScript4), me);
        }
        if me.v_hasSpectrogram() {
            let mut menu = Editor_addMenu(me.functionEditor(), "Spectrogram", 0);
            me.spectrogramToggle = FunctionAreaMenu_addCommand(menu, "Show spectrogram", GuiMenu_CHECKBUTTON | (if me.iB("spectrogram_show") { GuiMenu_TOGGLE_ON } else { 0 }), cb!(menu_cb_showSpectrogram), me);
            FunctionAreaMenu_addCommand(menu, "Spectrogram settings...", 0, cb!(menu_cb_spectrogramSettings), me);
            FunctionAreaMenu_addCommand(menu, "Spectrogram colour settings...", 0, cb!(menu_cb_spectrogramColourSettings), me);
            FunctionAreaMenu_addCommand(menu, "Advanced spectrogram settings...", 0, cb!(menu_cb_advancedSpectrogramSettings), me);
            FunctionAreaMenu_addCommand(menu, "- Query spectrogram:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Get frequency at frequency cursor", 1, cb!(QUERY_EDITOR_FOR_REAL__getFrequency), me);
            FunctionAreaMenu_addCommand(menu, "Get spectral power at cursor cross", GuiMenu_F7 | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getSpectralPowerAtCursorCross), me);
            FunctionAreaMenu_addCommand(menu, "- Select frequency:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Move frequency cursor to...", 1, cb!(menu_cb_moveFrequencyCursorTo), me);
            FunctionAreaMenu_addCommand(menu, "- Draw spectogram to picture window:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Paint visible spectrogram...", 1, cb!(menu_cb_paintVisibleSpectrogram), me);
            FunctionAreaMenu_addCommand(menu, "- Extract to objects window:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Extract visible spectrogram", 1, cb!(CONVERT_DATA_TO_ONE__ExtractVisibleSpectrogram), me);
            FunctionAreaMenu_addCommand(menu, "View spectral slice", 'L' as u32 | GuiMenu_DEPTH_1, cb!(CONVERT_DATA_TO_ONE__ViewSpectralSlice), me);
        }
        if me.v_hasPitch() {
            let mut menu = Editor_addMenu(me.functionEditor(), "Pitch", 0);
            me.pitchToggle = FunctionAreaMenu_addCommand(menu, "Show pitch", GuiMenu_CHECKBUTTON | (if me.iB("pitch_show") { GuiMenu_TOGGLE_ON } else { 0 }), cb!(menu_cb_showPitch), me);
            FunctionAreaMenu_addCommand(menu, "- Pitch methods and settings:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "How to choose a pitch analysis method", GuiMenu_DEPTH_1, cb!(menu_cb_howToChooseAPitchAnalysisMethod), me);
            FunctionAreaMenu_addCommand(menu, "", 0, None, me);
            me.pitchFilteredAutocorrelationToggle = FunctionAreaMenu_addCommand(menu, "Pitch analysis method is filtered autocorrelation", GuiMenu_CHECKBUTTON | GuiMenu_DEPTH_1, cb!(menu_cb_pitchMethodIsFilteredAutocorrelation), me);
            FunctionAreaMenu_addCommand(menu, "Pitch settings (filtered autocorrelation)...", GuiMenu_DEPTH_1, cb!(menu_cb_pitchSettings_filteredAC), me);
            FunctionAreaMenu_addCommand(menu, "", 0, None, me);
            me.pitchRawCrossCorrelationToggle = FunctionAreaMenu_addCommand(menu, "Pitch analysis method is raw cross-correlation", GuiMenu_CHECKBUTTON | GuiMenu_DEPTH_1, cb!(menu_cb_pitchMethodIsRawCrossCorrelation), me);
            FunctionAreaMenu_addCommand(menu, "Pitch settings (raw cross-correlation)...", GuiMenu_DEPTH_1, cb!(menu_cb_pitchSettings_rawCC), me);
            FunctionAreaMenu_addCommand(menu, "", 0, None, me);
            me.pitchRawAutocorrelationToggle = FunctionAreaMenu_addCommand(menu, "Pitch analysis method is raw autocorrelation", GuiMenu_CHECKBUTTON | GuiMenu_DEPTH_1, cb!(menu_cb_pitchMethodIsRawAutocorrelation), me);
            FunctionAreaMenu_addCommand(menu, "Pitch settings (raw autocorrelation)...", GuiMenu_DEPTH_1, cb!(menu_cb_pitchSettings_rawAC), me);
            FunctionAreaMenu_addCommand(menu, "", 0, None, me);
            me.pitchFilteredCrossCorrelationToggle = FunctionAreaMenu_addCommand(menu, "Pitch analysis method is filtered cross-correlation", GuiMenu_CHECKBUTTON | GuiMenu_DEPTH_1, cb!(menu_cb_pitchMethodIsFilteredCrossCorrelation), me);
            FunctionAreaMenu_addCommand(menu, "Pitch settings (filtered cross-correlation)...", GuiMenu_DEPTH_1, cb!(menu_cb_pitchSettings_filteredCC), me);
            FunctionAreaMenu_addCommand(menu, "Pitch settings...", GuiMenu_HIDDEN, cb!(menu_cb_pitchSettings_BEFORE_6414), me);
            FunctionAreaMenu_addCommand(menu, "Advanced pitch settings...", GuiMenu_HIDDEN, cb!(menu_cb_advancedPitchSettings_BEFORE_6400), me);
            FunctionAreaMenu_addCommand(menu, "Advanced pitch settings (filtered AC and CC)...", GuiMenu_HIDDEN, cb!(menu_cb_advancedPitchSettings_filteredAcCc_BEFORE_6414), me);
            FunctionAreaMenu_addCommand(menu, "Advanced pitch settings (raw AC and CC)...", GuiMenu_HIDDEN, cb!(menu_cb_advancedPitchSettings_rawAcCc_BEFORE_6414), me);
            FunctionAreaMenu_addCommand(menu, "- Query pitch:", 0, None, me);
            let pitchFunctionKey: u32 = GuiMenu_F5;
            FunctionAreaMenu_addCommand(menu, "Pitch listing", pitchFunctionKey | GuiMenu_COMMAND | GuiMenu_DEPTH_1, cb!(INFO_DATA__pitchListing), me);
            FunctionAreaMenu_addCommand(menu, "Get pitch", pitchFunctionKey | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getPitch), me);
            FunctionAreaMenu_addCommand(menu, "Get minimum pitch", pitchFunctionKey | GuiMenu_OPTION | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getMinimumPitch), me);
            FunctionAreaMenu_addCommand(menu, "Get maximum pitch", pitchFunctionKey | GuiMenu_SHIFT | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getMaximumPitch), me);
            FunctionAreaMenu_addCommand(menu, "- Select by pitch:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Move cursor to minimum pitch", GuiMenu_COMMAND_EXTRA | 'L' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_moveCursorToMinimumPitch), me);
            FunctionAreaMenu_addCommand(menu, "Move cursor to maximum pitch", GuiMenu_COMMAND_EXTRA | 'H' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_moveCursorToMaximumPitch), me);
            FunctionAreaMenu_addCommand(menu, "- Draw pitch to picture window:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Draw visible pitch contour...", 1, cb!(menu_cb_drawVisiblePitchContour), me);
            FunctionAreaMenu_addCommand(menu, "- Extract pitch to objects window:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Extract visible pitch contour", 1, cb!(CONVERT_DATA_TO_ONE__ExtractVisiblePitchContour), me);
        }
        if me.v_hasIntensity() {
            let mut menu = Editor_addMenu(me.functionEditor(), "Intensity", 0);
            me.intensityToggle = FunctionAreaMenu_addCommand(menu, "Show intensity", GuiMenu_CHECKBUTTON | (if me.iB("intensity_show") { GuiMenu_TOGGLE_ON } else { 0 }), cb!(menu_cb_showIntensity), me);
            FunctionAreaMenu_addCommand(menu, "Intensity settings...", 0, cb!(menu_cb_intensitySettings), me);
            FunctionAreaMenu_addCommand(menu, "- Query intensity:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Intensity listing", GuiMenu_F8 | GuiMenu_COMMAND | GuiMenu_DEPTH_1, cb!(INFO_DATA__intensityListing), me);
            FunctionAreaMenu_addCommand(menu, "Get intensity", GuiMenu_F8 | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getIntensity), me);
            FunctionAreaMenu_addCommand(menu, "Get minimum intensity", GuiMenu_F8 | GuiMenu_OPTION | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getMinimumIntensity), me);
            FunctionAreaMenu_addCommand(menu, "Get maximum intensity", GuiMenu_F8 | GuiMenu_SHIFT | GuiMenu_DEPTH_1, cb!(QUERY_DATA_FOR_REAL__getMaximumIntensity), me);
            FunctionAreaMenu_addCommand(menu, "- Draw intensity to picture window:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Draw visible intensity contour...", 1, cb!(menu_cb_drawVisibleIntensityContour), me);
            FunctionAreaMenu_addCommand(menu, "- Extract intensity to objects window:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Extract visible intensity contour", 1, cb!(CONVERT_DATA_TO_ONE__ExtractVisibleIntensityContour), me);
        }
        if me.v_hasFormants() {
            let mut menu = Editor_addMenu(me.functionEditor(), "Formants", 0);
            me.v_createMenuItems_formant(menu);
        }
        if me.v_hasPulses() {
            let mut menu = Editor_addMenu(me.functionEditor(), "Pulses", 0);
            me.pulsesToggle = FunctionAreaMenu_addCommand(menu, "Show pulses", GuiMenu_CHECKBUTTON | (if me.iB("pulses_show") { GuiMenu_TOGGLE_ON } else { 0 }), cb!(menu_cb_showPulses), me);
            FunctionAreaMenu_addCommand(menu, "Advanced pulses settings...", 0, cb!(menu_cb_advancedPulsesSettings), me);
            FunctionAreaMenu_addCommand(menu, "- Query pulses:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Voice report", GuiMenu_F9 | GuiMenu_DEPTH_1, cb!(INFO_DATA__voiceReport), me);
            FunctionAreaMenu_addCommand(menu, "Pulse listing", GuiMenu_F9 | GuiMenu_COMMAND | GuiMenu_DEPTH_1, cb!(INFO_DATA__pulseListing), me);
            FunctionAreaMenu_addCommand(menu, "- Draw pulses to picture window:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Draw visible pulses...", 1, cb!(menu_cb_drawVisiblePulses), me);
            FunctionAreaMenu_addCommand(menu, "- Extract pulses to objects window:", 0, None, me);
            FunctionAreaMenu_addCommand(menu, "Extract visible pulses", 1, cb!(CONVERT_DATA_TO_ONE__ExtractVisiblePulses), me);
        }
    }
    fn v_updateMenuItems(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        if me.pitchFilteredAutocorrelationToggle.si() {
            GuiMenuItem_check(me.pitchFilteredAutocorrelationToggle, me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::FILTERED_AUTOCORRELATION);
            GuiMenuItem_check(me.pitchRawCrossCorrelationToggle, me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::RAW_CROSS_CORRELATION);
            GuiMenuItem_check(me.pitchRawAutocorrelationToggle, me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::RAW_AUTOCORRELATION);
            GuiMenuItem_check(me.pitchFilteredCrossCorrelationToggle, me.iE("pitch_method") == kSoundAnalysisArea_pitch_analysisMethod::FILTERED_CROSS_CORRELATION);
        }
    }
    fn v_draw_analysis(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        let _ = SoundAnalysisArea_v_draw_analysis(me);
    }
    fn v_draw_analysis_formants(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        if me.iB("formant_show") { tryToHaveFormants(me); }
        if me.iB("formant_show") && me.d_formant.si() {
            Graphics_setSpeckleSize(me.graphics(), me.iR("formant_dotSize"));
            let _ = con_graficos(me.graphics(), |g| Formant_drawSpeckles_inside(&me.d_formant.get(), g, me.startWindow(), me.endWindow(), me.iR("spectrogram_viewFrom"), me.iR("spectrogram_viewTo"), me.iR("formant_dynamicRange"), rgb(Melder_RED), rgb(Melder_PINK), true));
            Graphics_setColour(me.graphics(), Melder_BLACK);
        }
    }
    fn v_draw_analysis_pulses(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        if me.iB("pulses_show") { tryToHavePulses(me); }
        if me.iB("pulses_show") && me.endWindow() - me.startWindow() <= me.iR("longestAnalysis") && me.d_pulses.si() {
            let point = &me.d_pulses;
            Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), -1.0, 1.0);
            Graphics_setColour(me.graphics(), if me.editable() { DataGuiColour_EDITABLE } else { Melder_SILVER });
            Graphics_setLineWidth(me.graphics(), 2.0);
            if point.nt < 2000 {
                for i in 1..=point.nt {
                    let t: f64 = point.t[i as usize - 1];
                    if t >= me.startWindow() && t <= me.endWindow() { Graphics_line(me.graphics(), t, -0.9, t, 0.9); }
                }
            }
            Graphics_setColour(me.graphics(), Melder_BLACK);
            Graphics_setLineWidth(me.graphics(), 1.0);
        }
    }
    fn v9_repairPreferences(&self, dg: DataGui) { let mut me: SoundAnalysisArea = dg.como();
        if !(me.iR("pitch_filteredAC_floor") < me.iR("pitch_filteredAC_top")) {
            me.setInstancePref("pitch_filteredAC_floor", Melder_atof(&me.dS("pitch_filteredAC_floor")));
            me.setInstancePref("pitch_filteredAC_top", Melder_atof(&me.dS("pitch_filteredAC_top")));
            me.setInstancePref("pitch_filteredAC_unit", kPitch_unit::HERTZ);
        }
        if !(me.iR("pitch_rawCC_floor") < me.iR("pitch_rawCC_ceiling")) {
            me.setInstancePref("pitch_rawCC_floor", Melder_atof(&me.dS("pitch_rawCC_floor")));
            me.setInstancePref("pitch_rawCC_ceiling", Melder_atof(&me.dS("pitch_rawCC_ceiling")));
            me.setInstancePref("pitch_rawCC_unit", kPitch_unit::HERTZ);
        }
        if !(me.iR("pitch_rawAC_floor") < me.iR("pitch_rawAC_ceiling")) {
            me.setInstancePref("pitch_rawAC_floor", Melder_atof(&me.dS("pitch_rawAC_floor")));
            me.setInstancePref("pitch_rawAC_ceiling", Melder_atof(&me.dS("pitch_rawAC_ceiling")));
            me.setInstancePref("pitch_rawAC_unit", kPitch_unit::HERTZ);
        }
        if !(me.iR("pitch_filteredCC_floor") < me.iR("pitch_filteredCC_top")) {
            me.setInstancePref("pitch_filteredCC_floor", Melder_atof(&me.dS("pitch_filteredCC_floor")));
            me.setInstancePref("pitch_filteredCC_top", Melder_atof(&me.dS("pitch_filteredCC_top")));
            me.setInstancePref("pitch_filteredCC_unit", kPitch_unit::HERTZ);
        }
        if !(me.iR("spectrogram_viewFrom") < me.iR("spectrogram_viewTo")) {
            me.setInstancePref("spectrogram_viewFrom", Melder_atof(&me.dS("spectrogram_viewFrom")));
            me.setInstancePref("spectrogram_viewTo", Melder_atof(&me.dS("spectrogram_viewTo")));
        }
        if !(me.iR("intensity_viewFrom") < me.iR("intensity_viewTo")) {
            me.setInstancePref("intensity_viewFrom", Melder_atof(&me.dS("intensity_viewFrom")));
            me.setInstancePref("intensity_viewTo", Melder_atof(&me.dS("intensity_viewTo")));
        }
        if me.iB("log1_toLogFile") == false && me.iB("log1_toInfoWindow") == false {
            me.setInstancePref("log1_toLogFile", true);
            me.setInstancePref("log1_toInfoWindow", true);
        }
        if me.iB("log2_toLogFile") == false && me.iB("log2_toInfoWindow") == false {
            me.setInstancePref("log2_toLogFile", true);
            me.setInstancePref("log2_toInfoWindow", true);
        }
        if !me.v_hasSpectrogram() { me.setInstancePref("spectrogram_show", false); }
        if !me.v_hasPitch() { me.setInstancePref("pitch_show", false); }
        if !me.v_hasIntensity() { me.setInstancePref("intensity_show", false); }
        if !me.v_hasFormants() { me.setInstancePref("formant_show", false); }
        if !me.v_hasPulses() { me.setInstancePref("pulses_show", false); }
        cFunctionArea.v9_repairPreferences(me.into());
    }
}
