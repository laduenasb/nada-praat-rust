// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/SpectrumArea.h y foned/SpectrumArea.cpp: la zona de un Spectrum, su filtrado y su extracción.
//! Copyright (C) 1992-2005,2007-2013,2015,2016,2018-2020,2022 Paul Boersma (SpectrumArea.h), 1992-2023 Paul Boersma (SpectrumArea.cpp).
use crate::*;
use praat_graficos::fon::{Spectrum_drawInside};
use praat_ordenes::fon::{Spectrum_getNearestMaximum, Spectrum_passHannBand, Spectrum_stopHannBand};
use praat_objetos::clases::Spectrum;
use praat_ordenes::{comun::p, fon::{Sampled_xToHighIndex, Sampled_xToLowIndex}};
use praat_ordenes::fon::{Sampled_getWindowSamples, Spectrum_getPowerDensityRange, Spectrum_to_Sound};

editor! { structSpectrumArea as SpectrumArea : structFunctionArea => structFunctionArea, structDataGui ; {
    cursorHeight: f64 = -1000.0, publishBandButton: GuiMenuItem = nulo(), publishSoundButton: GuiMenuItem = nulo(),
    _minimum: f64 = 0.0, _maximum: f64 = 0.0,
} }
impl structSpectrumArea {
    pub fn spectrum(&self) -> Yo<Spectrum> { self.data().como() }
    pub fn minimum(&self) -> f64 { self._minimum }
    pub fn maximum(&self) -> f64 { self._maximum }
}
pub fn SpectrumArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> SpectrumArea { SoundArea_create_de(&cSpectrumArea, structSpectrumArea::default(), editable, optionalToCopy, boss) }
fn Spectrum_band(me: &Spectrum, fmin: f64, fmax: f64) -> R<Spectrum> {
    let mut band = me.clone();
    let imin = Sampled_xToLowIndex(&band, fmin)?;
    let imax = Sampled_xToHighIndex(&band, fmax)?;
    for i in (1..=imin.min(band.nx)).chain(imax.max(1)..=band.nx) { band.z[p(1, i)] = 0.0; band.z[p(2, i)] = 0.0 }
    Ok(band)
}
fn Spectrum_to_Sound_part(me: &Spectrum, fmin: f64, fmax: f64) -> R<praat_objetos::clases::Sound> { Spectrum_to_Sound(&Spectrum_band(me, fmin, fmax)?) }
fn updateRange(mut me: SpectrumArea) {
    let (mut minimum, mut maximum) = (0.0, 0.0);
    if Spectrum_getPowerDensityRange(&me.spectrum(), &mut minimum, &mut maximum) != 0 {
        me._maximum = maximum;
        me._minimum = maximum - me.iR("dynamicRange");
    } else {
        me._minimum = -1000.0;
        me._maximum = 1000.0;
    }
}
fn menu_cb_setDynamicRange(mut me: SpectrumArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Set dynamic range", None)? {
        cmd.POSITIVE("dynamicRange", "Dynamic range (dB)", me.dS("dynamicRange"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("dynamicRange", me.iR("dynamicRange"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let dynamicRange = v.real("dynamicRange");
    me.setInstancePref("dynamicRange", dynamicRange);
    updateRange(me);
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_passBand(mut me: SpectrumArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Filter (pass Hann band)", Some("Spectrum: Filter (pass Hann band)..."))? {
        cmd.REAL("bandSmoothing", "Band smoothing (Hz)", me.dS("bandSmoothing"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("bandSmoothing", me.iR("bandSmoothing"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let bandSmoothing = v.real("bandSmoothing");
    me.setInstancePref("bandSmoothing", bandSmoothing);
    if !(me.endSelection() > me.startSelection()) { return throw("To apply a band-pass filter, first make a selection.") }
    FunctionArea_save(me, "Pass band");
    Spectrum_passHannBand(&mut *me.spectrum(), me.startSelection(), me.endSelection(), me.iR("bandSmoothing"));
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_stopBand(mut me: SpectrumArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Filter (stop Hann band)", None)? {
        cmd.REAL("bandSmoothing", "Band smoothing (Hz)", me.dS("bandSmoothing"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("bandSmoothing", me.iR("bandSmoothing"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let bandSmoothing = v.real("bandSmoothing");
    me.setInstancePref("bandSmoothing", bandSmoothing);
    if !(me.endSelection() > me.startSelection()) { return throw("To apply a band-stop filter, first make a selection.") }
    FunctionArea_save(me, "Stop band");
    Spectrum_stopHannBand(&mut *me.spectrum(), me.startSelection(), me.endSelection(), me.iR("bandSmoothing"));
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_moveCursorToPeak(mut me: SpectrumArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut peak = Spectrum_getNearestMaximum(&me.spectrum(), 0.5 * (me.startSelection() + me.endSelection()))?;
    me.setSelection(peak.x, peak.x);
    me.cursorHeight = peak.y;
    Melder_assert(isdefined(me.startSelection()));
    FunctionEditor_selectionMarksChanged(me.functionEditor());
    Ok(())
}
fn CONVERT_DATA_TO_ONE__PublishBand(mut me: SpectrumArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let result = Spectrum_band(&me.spectrum(), me.startSelection(), me.endSelection())?;
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
fn CONVERT_DATA_TO_ONE__PublishSound(mut me: SpectrumArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let result = Spectrum_to_Sound_part(&me.spectrum(), me.startSelection(), me.endSelection())?;
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
pub fn SpectrumArea_play(me: SpectrumArea, fromFrequency: f64, toFrequency: f64) -> R<()> {
    let sound = Spectrum_to_Sound_part(&me.spectrum(), fromFrequency, toFrequency)?;
    Sound_playPart(&sound, sound.xmin, sound.xmax, None);
    Ok(())
}
pub struct claseSpectrumArea; pub const cSpectrumArea: claseSpectrumArea = claseSpectrumArea;
impl Clase for claseSpectrumArea {
    fn nombre(&self) -> &'static str { "SpectrumArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v1_info(&self, dg: DataGui) { let mut me: SpectrumArea = dg.como();
        MelderInfo_writeLine(&cat!("Dynamic range: ", me.iR("dynamicRange"), " dB"));
        MelderInfo_writeLine(&cat!("Cursor height: ", me.cursorHeight, " dB"));
        MelderInfo_writeLine(&cat!("Minimum: ", me.minimum(), " dB"));
        MelderInfo_writeLine(&cat!("Maximum: ", me.maximum(), " dB"));
    }
    fn v_drawInside(&self, dg: DataGui) { let mut me: SpectrumArea = dg.como();
        let _ = con_graficos(me.graphics(), |g| Spectrum_drawInside(&me.spectrum(), g, me.startWindow(), me.endWindow(), me.minimum(), me.maximum()));
        Graphics_setColour(me.graphics(), Melder_BLUE);
        FunctionArea_drawRightMark(me, me.maximum(), &Melder_fixed(me.maximum(), 1), " dB", Graphics_HALF);
        FunctionArea_drawRightMark(me, me.minimum(), &Melder_fixed(me.minimum(), 1), " dB", Graphics_HALF);
        if me.cursorHeight > me.minimum() && me.cursorHeight < me.maximum() {
            FunctionEditor_drawHorizontalHair(me.functionEditor(), me.cursorHeight, &Melder_fixed(me.cursorHeight, 1), " dB");
        }
    }
    fn v_mouse(&self, dg: DataGui, event: &GuiDrawingArea_MouseEvent, x_world: f64, localY_fraction: f64) -> R<bool> { let mut me: SpectrumArea = dg.como();
        me.cursorHeight = me.minimum() + localY_fraction * (me.maximum() - me.minimum());
        Ok(true)
    }
    fn v_createMenus(&self, dg: DataGui) { let mut me: SpectrumArea = dg.como();
        let mut menu = Editor_addMenu(me.functionEditor(), "Spectrum", 0);
        FunctionAreaMenu_addCommand(menu, "Power density range:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Set dynamic range...", 1, cb!(menu_cb_setDynamicRange), me);
        FunctionAreaMenu_addCommand(menu, "- Modify spectrum:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Pass band...", 1, cb!(menu_cb_passBand), me);
        FunctionAreaMenu_addCommand(menu, "Stop band...", 1, cb!(menu_cb_stopBand), me);
        FunctionAreaMenu_addCommand(menu, "- Select by spectrum:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Move cursor to nearest peak", 'K' as u32 | GuiMenu_DEPTH_1, cb!(menu_cb_moveCursorToPeak), me);
        FunctionAreaMenu_addCommand(menu, "- Extract spectrum:", 0, None, me);
        me.publishBandButton = FunctionAreaMenu_addCommand(menu, "Publish band", 1, cb!(CONVERT_DATA_TO_ONE__PublishBand), me);
        me.publishSoundButton = FunctionAreaMenu_addCommand(menu, "Publish band-filtered sound", 1, cb!(CONVERT_DATA_TO_ONE__PublishSound), me);
    }
    fn v_computeAuxiliaryData(&self, dg: DataGui) { updateRange(dg.como()) }
    fn v_updateMenuItems(&self, dg: DataGui) {
        let me: SpectrumArea = dg.como();
        let (mut first, mut last) = (0, 0);
        let selectedSamples = Sampled_getWindowSamples(&me.spectrum(), me.startSelection(), me.endSelection(), &mut first, &mut last);
        GuiThing_setSensitive(me.publishBandButton, selectedSamples != 0);
        GuiThing_setSensitive(me.publishSoundButton, selectedSamples != 0);
    }
}
