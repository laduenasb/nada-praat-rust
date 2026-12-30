// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/SoundArea.h y foned/SoundArea.cpp: la onda de un Sound, con su edición, su sonido y sus menús.
//! Copyright (C) 2022,2023 Paul Boersma (SoundArea.h), 2022-2026 Paul Boersma, 2007 Erez Volk (FLAC support) (SoundArea.cpp).
//!
//! También foned/LongSoundArea.h.
use crate::*;
use praat_objetos::clases::Sound;
use praat_objetos::longsound::LongSound;
use praat_ordenes::fon::{LongSound_extractPart, LongSound_getWindowExtrema, LongSound_haveWindow, LongSound_savePartAsAudioFile};
use praat_ordenes::guarda;
use std::cell::{Cell, RefCell};
use praat_ordenes::fon::{Matrix_getWindowExtrema, Sampled_getMean, Sampled_getWindowSamples, Sampled_indexToX, Sampled_xToLowIndex, Sound_create, Sound_extractPart, Sound_extractPartForOverlap, Sound_getNearestZeroCrossing, Sound_reverse, Vector_getValueAtX};
use praat_graficos::base::{Melder_graphicalHalf};
use praat_graficos::sound::{Sound_draw};

editor! { structSoundArea as SoundArea : structFunctionArea => structFunctionArea, structDataGui ; {
    /// SoundArea_GlobalExtremaCache
    _globalExtremaCache: Cell<Option<(f64, f64)>> = Cell::new(None),
    /// Con más de 8 canales se enseñan de 8 en 8: es siempre un múltiplo de 8.
    channelOffset: i64 = 0,
    muteChannels: Vec<bool> = vec![],
    writeAiffButton: GuiMenuItem = nulo(), saveAs24BitWavButton: GuiMenuItem = nulo(), saveAs32BitWavButton: GuiMenuItem = nulo(), writeAifcButton: GuiMenuItem = nulo(), writeWavButton: GuiMenuItem = nulo(),
    writeNextSunButton: GuiMenuItem = nulo(), writeNistButton: GuiMenuItem = nulo(), writeFlacButton: GuiMenuItem = nulo(),
    cutButton: GuiMenuItem = nulo(), copyButton: GuiMenuItem = nulo(), pasteBeforeButton: GuiMenuItem = nulo(), pasteOverButton: GuiMenuItem = nulo(), pasteAfterButton: GuiMenuItem = nulo(), zeroButton: GuiMenuItem = nulo(), reverseButton: GuiMenuItem = nulo(),
    drawButton: GuiMenuItem = nulo(),
    publishButton: GuiMenuItem = nulo(), publishPreserveButton: GuiMenuItem = nulo(), publishWindowButton: GuiMenuItem = nulo(), publishOverlapButton: GuiMenuItem = nulo(),
} }
impl structSoundArea {
    pub fn sound(&self) -> Yo<Sound> { self.data().hijo() }
    pub fn soundOrLongSound(&self) -> Yo<praat_objetos::clases::SampledXY> { self.data().hijo() }
    pub fn longSound(&self) -> Yo<LongSound> { let d = self.data(); if d.es::<LongSound>() { d.como() } else { Yo::NULO } }
    /// LongSound_extractPart, o Sound_extractPart con ventana rectangular.
    pub(crate) fn trozo(&self, tmin: f64, tmax: f64, preserveTimes: bool) -> R<Sound> {
        if self.longSound().si() { return LongSound_extractPart(&self.longSound(), tmin, tmax, preserveTimes) }
        Sound_extractPart(&self.sound(), tmin, tmax, ek::kSound_windowShape(kSound_windowShape::RECTANGULAR), 1.0, preserveTimes)
    }
    pub fn getGlobalExtrema(&self, minimum: &mut f64, maximum: &mut f64) {
        if self._globalExtremaCache.get().is_none() {
            if self.sound().si() {
                let s = self.sound();
                Matrix_getWindowExtrema(&s, 1, s.nx, 1, s.ny, minimum, maximum);
            } else {
                Melder_assert(self.longSound().si());
                (*minimum, *maximum) = (-1.0, 1.0);
            }
            self._globalExtremaCache.set(Some((*minimum, *maximum)));
        }
        (*minimum, *maximum) = self._globalExtremaCache.get().unwrap();
    }
}
pub fn SoundArea_create(editable: bool, optionalSoundToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> SoundArea { SoundArea_create_de(&cSoundArea, structSoundArea::default(), editable, optionalSoundToCopy, boss).como() }
pub fn LongSoundArea_create(editable: bool, optionalSoundToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> SoundArea { SoundArea_create_de(&cLongSoundArea, structSoundArea::default(), editable, optionalSoundToCopy, boss).como() }
/// Lo que hacen todos los DEFINE_FunctionArea_create.
pub fn SoundArea_create_de<T>(clase: &'static dyn Clase, x: T, editable: bool, optionalFunctionToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> Yo<T> where Yo<T>: Into<DataGui> + Into<FunctionArea> {
    let me = Yo::nuevo(x);
    let mut d: DataGui = me.into();
    d.classInfo = clase;
    FunctionArea_init(me, editable, optionalFunctionToCopy, boss);
    me
}
thread_local! {
    /// El portapapeles de sonidos es de Praat, no el del sistema, y lo comparten todas las ventanas.
    static Sound_clipboard: RefCell<Option<Sound>> = const { RefCell::new(None) };
}
const SoundArea_PART_CURSOR: i32 = 1;
const SoundArea_PART_SELECTION: i32 = 2;

fn SoundArea_drawCursorFunctionValue(mut me: SoundArea, mut yWC: f64, yWC_string: &str, units: &str) {
    Graphics_setColour(me.graphics(), DataGui_defaultForegroundColour(me, true));
    Graphics_line(me.graphics(), me.startWindow(), yWC, 0.99 * me.startWindow() + 0.01 * me.endWindow(), yWC);
    Graphics_fillCircle_mm(me.graphics(), 0.5 * (me.startSelection() + me.endSelection()), yWC, 1.5);
    Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
    Graphics_text(me.graphics(), me.startWindow(), yWC, &cat!(yWC_string, units));
}
fn SoundArea_draw(mut me: SoundArea) {
    Melder_assert(me.sound().si() != me.longSound().si());
    let mut largo = me.longSound();
    if largo.si() { let _ = LongSound_haveWindow(&mut largo, me.startWindow(), me.endWindow()); }
    let numberOfChannels: i64 = me.soundOrLongSound().ny;
    let cursorVisible: bool = (me.startSelection() == me.endSelection() && me.startSelection() >= me.startWindow() && me.startSelection() <= me.endWindow());
    Graphics_setColour(me.graphics(), Melder_BLACK);
    if largo.si() {
        if me.endWindow() - me.startWindow() > largo.bufferLength {
            Graphics_setWindow(me.graphics(), 0.0, 1.0, 0.0, 1.0);
            Graphics_setColour(me.graphics(), Melder_BLACK);
            Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_BOTTOM);
            Graphics_text(me.graphics(), 0.5, 0.5, &cat!("(window longer than ", praat_melder::ftoa::graphical_single(largo.bufferLength), " seconds)"));
            Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_TOP);
            Graphics_text(me.graphics(), 0.5, 0.5, "(zoom in to see the samples)");
            return;
        }
        let aviso = match LongSound_haveWindow(&mut largo, me.startWindow(), me.endWindow()) {
            Ok(true) => None,
            Ok(false) => Some("(window too large; zoom in to see the data)"),
            Err(e) => Some(if e.to_string().contains("memory") { "(out of memory)" } else { "(cannot read sound file)" }),
        };
        if let Some(aviso) = aviso {
            Graphics_setWindow(me.graphics(), 0.0, 1.0, 0.0, 1.0);
            Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_HALF);
            Graphics_text(me.graphics(), 0.5, 0.5, aviso);
            return;
        }
    }
    let extremos = |ichan: i64, first: i64, last: i64, minimum: &mut f64, maximum: &mut f64| {
        let mut largo = me.longSound();
        if largo.si() { (*minimum, *maximum) = LongSound_getWindowExtrema(&mut largo, me.startWindow(), me.endWindow(), ichan) }
        else { Matrix_getWindowExtrema(&me.sound(), first, last, ichan, ichan, minimum, maximum); }
    };
    let mut first: i64 = 0;
    let mut last: i64 = 0;
    if Sampled_getWindowSamples(&me.soundOrLongSound(), me.startWindow(), me.endWindow(), &mut first, &mut last) <= 1 {
        Graphics_setWindow(me.graphics(), 0.0, 1.0, 0.0, 1.0);
        Graphics_setTextAlignment(me.graphics(), Graphics_CENTRE, Graphics_HALF);
        Graphics_text(me.graphics(), 0.5, 0.5, "(zoom out to see the data)");
        return;
    }
    let numberOfVisibleChannels: i64 = Melder_clippedRight(numberOfChannels, 8);
    let firstVisibleChannel: i64 = me.channelOffset + 1;
    let lastVisibleChannel: i64 = Melder_clippedRight(me.channelOffset + numberOfVisibleChannels, numberOfChannels);
    let mut maximumExtent: f64 = 0.0;
    let mut visibleMinimum: f64 = 0.0;
    let mut visibleMaximum: f64 = 0.0;
    if me.iE("scalingStrategy") == kSoundArea_scalingStrategy::BY_WINDOW {
        extremos(firstVisibleChannel, first, last, &mut visibleMinimum, &mut visibleMaximum);
        for ichan in firstVisibleChannel + 1..=lastVisibleChannel {
            let mut visibleChannelMinimum: f64 = 0.0;
            let mut visibleChannelMaximum: f64 = 0.0;
            extremos(ichan, first, last, &mut visibleChannelMinimum, &mut visibleChannelMaximum);
            if visibleChannelMinimum < visibleMinimum { visibleMinimum = visibleChannelMinimum; }
            if visibleChannelMaximum > visibleMaximum { visibleMaximum = visibleChannelMaximum; }
        }
        maximumExtent = visibleMaximum - visibleMinimum;
    }
    for ichan in firstVisibleChannel..=lastVisibleChannel {
        let cursorFunctionValue: f64 = if largo.si() { 0.0 } else { Vector_getValueAtX(&me.sound(), 0.5 * (me.startSelection() + me.endSelection()), ichan, ek::kVector_valueInterpolation(kVector_valueInterpolation::SINC70)) };
        let ymin: f64 = ((numberOfVisibleChannels - ichan + me.channelOffset) as f64) / numberOfVisibleChannels as f64;
        let ymax: f64 = ((numberOfVisibleChannels + 1 - ichan + me.channelOffset) as f64) / numberOfVisibleChannels as f64 as f64;
        let mut vp = Graphics_insetViewport(me.graphics(), 0.0, 1.0, ymin, ymax);
        let mut horizontal: bool = false;
        let mut minimum: f64 = -1.0;
        let mut maximum: f64 = 1.0;
        if me.iE("scalingStrategy") == kSoundArea_scalingStrategy::BY_WHOLE {
            me.getGlobalExtrema(&mut minimum, &mut maximum);
        } else if me.iE("scalingStrategy") == kSoundArea_scalingStrategy::BY_WINDOW {
            if numberOfChannels > 2 {
                extremos(ichan, first, last, &mut minimum, &mut maximum);
                if maximumExtent > 0.0 {
                    let middle: f64 = 0.5 * (minimum + maximum);
                    minimum = middle - 0.5 * maximumExtent;
                    maximum = middle + 0.5 * maximumExtent;
                }
            } else {
                minimum = visibleMinimum;
                maximum = visibleMaximum;
            }
        } else if me.iE("scalingStrategy") == kSoundArea_scalingStrategy::BY_WINDOW_AND_CHANNEL {
            extremos(ichan, first, last, &mut minimum, &mut maximum);
        } else if me.iE("scalingStrategy") == kSoundArea_scalingStrategy::FIXED_HEIGHT {
            extremos(ichan, first, last, &mut minimum, &mut maximum);
            let channelExtent: f64 = me.iR("scaling_height");
            let middle: f64 = 0.5 * (minimum + maximum);
            minimum = middle - 0.5 * channelExtent;
            maximum = middle + 0.5 * channelExtent;
        } else if me.iE("scalingStrategy") == kSoundArea_scalingStrategy::FIXED_RANGE {
            minimum = me.iR("scaling_minimum");
            maximum = me.iR("scaling_maximum");
        }
        if minimum == maximum {
            horizontal = true;
            minimum -= 1.0;
            maximum += 1.0;
        }
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), minimum, maximum);
        Graphics_setColour(me.graphics(), DataGui_defaultForegroundColour(me, false));
        if horizontal {
            Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
            let mid: f64 = 0.5 * (minimum + maximum);
            Graphics_text(me.graphics(), me.startWindow(), mid, &cat!(Melder_graphicalHalf(mid)));
        } else {
            if !cursorVisible || isundef(cursorFunctionValue) || Graphics_dyWCtoMM(me.graphics(), cursorFunctionValue - minimum) > 4.0 {
                Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, if ichan == lastVisibleChannel { Graphics_HALF } else { Graphics_BOTTOM });
                Graphics_text(me.graphics(), me.startWindow(), minimum, &cat!(Melder_graphicalHalf(minimum)));
            }
            if !cursorVisible || isundef(cursorFunctionValue) || Graphics_dyWCtoMM(me.graphics(), maximum - cursorFunctionValue) > 4.0 {
                Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, if ichan == firstVisibleChannel { Graphics_HALF } else { Graphics_TOP });
                Graphics_text(me.graphics(), me.startWindow(), maximum, &cat!(Melder_graphicalHalf(maximum)));
            }
        }
        if minimum < 0.0 && maximum > 0.0 && !horizontal {
            Graphics_setWindow(me.graphics(), 0.0, 1.0, minimum, maximum);
            if !cursorVisible || isundef(cursorFunctionValue) || fabs(Graphics_dyWCtoMM(me.graphics(), cursorFunctionValue - 0.0)) > 3.5 {
                Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
                Graphics_text(me.graphics(), 0.0, 0.0, "0");
            }
            Graphics_setLineType(me.graphics(), Graphics_DOTTED);
            Graphics_line(me.graphics(), 0.0, 0.0, 1.0, 0.0);
            Graphics_setLineType(me.graphics(), Graphics_DRAWN);
        }
        Graphics_setColour(me.graphics(), Melder_BLACK);
        if numberOfChannels > 1 {
            Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
            let mut channelName = me.v_getChannelName(ichan);
            let mut channelLabel = cat!(if channelName.is_some() { "ch" } else { "Ch " }, ichan);
            if let Some(n) = channelName { channelLabel += &cat!(": ", n); }
            channelLabel += &cat!(" ", if me.muteChannels[ichan as usize - 1] { "\u{1F507}" } else { "\u{1F508}" });
            if ichan > 8 && ichan - me.channelOffset == 1 {
                channelLabel += "  ↑";
            } else if numberOfChannels >= 8 && ichan - me.channelOffset == 8 && ichan < numberOfChannels { channelLabel += "  ↓"; }
            Graphics_setWindow(me.graphics(), 0.0, 1.0, 0.0, 1.0);
            Graphics_text(me.graphics(), 1.0, 0.5, &cat!(channelLabel));
        }
        if ichan - me.channelOffset < 8 && ichan - me.channelOffset < numberOfVisibleChannels {
            Graphics_setWindow(me.graphics(), 0.0, 1.0, 0.0, 1.0);
            Graphics_setColour(me.graphics(), if me.editable() { DataGuiColour_EDITABLE_FRAME } else { DataGuiColour_NONEDITABLE_FRAME });
            Graphics_line(me.graphics(), 0.0, 0.0, 1.0, 0.0);
        }
        if me.sound().si() {
            Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), minimum, maximum);
            if cursorVisible && isdefined(cursorFunctionValue) {
                SoundArea_drawCursorFunctionValue(me, cursorFunctionValue, &Melder_graphicalHalf(cursorFunctionValue), "");
            }
            Graphics_setColour(me.graphics(), DataGui_defaultForegroundColour(me, false));
            Graphics_function(me.graphics(), &me.sound().z.row(ichan as usize)[first as usize - 1..last as usize], Sampled_indexToX(&me.sound(), first), Sampled_indexToX(&me.sound(), last));
        } else {
            Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), minimum * 32768.0, maximum * 32768.0);
            Graphics_setColour(me.graphics(), DataGui_defaultForegroundColour(me, false));
            let (a, b) = ((first - largo.imin) * numberOfChannels + ichan - 1, (last - largo.imin) * numberOfChannels + ichan);
            Graphics_function16(me.graphics(), &largo.buffer[a as usize..b as usize], numberOfChannels as usize, Sampled_indexToX(&largo, first), Sampled_indexToX(&largo, last));
        }
        Graphics_setColour(me.graphics(), Melder_BLACK);
        Graphics_resetViewport(me.graphics(), vp);
    }
}
pub fn SoundArea_mouse(mut me: SoundArea, event: &GuiDrawingArea_MouseEvent, mut x_world: f64, mut globalY_fraction: f64) -> R<bool> {
    let localY_fraction: f64 = me.y_fraction_globalToLocal(globalY_fraction);
    Ok(me.v_mouse(event, x_world, localY_fraction)?)
}
pub fn SoundArea_play(me: SoundArea, startTime: f64, endTime: f64) -> R<()> {
    let numberOfChannels = me.soundOrLongSound().ny;
    Melder_assert(me.muteChannels.len() as i64 == numberOfChannels);
    let numberOfMuteChannels = me.muteChannels.iter().filter(|x| **x).count() as i64;
    let numberOfChannelsToPlay = numberOfChannels - numberOfMuteChannels;
    if !(numberOfChannelsToPlay > 0) { return throw("Please select at least one channel to play.") }
    let e = me.functionEditor();
    let aviso: Option<Aviso> = Some(std::rc::Rc::new(move |phase, a, b, t| theFunctionEditor_playCallback(e, phase, a, b, t)));
    if numberOfMuteChannels > 0 {
        use praat_algoritmos::dwtools::MixingMatrix::*;
        let mut thee = MixingMatrix_create(numberOfChannelsToPlay, numberOfChannels)?;
        MixingMatrix_muteAndActivateChannels(&mut thee, &me.muteChannels)?;
        let parte = if me.longSound().si() { Some(me.trozo(startTime, endTime, true)?) } else { None };
        let entero = me.sound();
        Sound_playPart(&praat_ordenes::dw::Sound_MixingMatrix_mixPart(match &parte { Some(p) => p, None => &entero }, &thee, startTime, endTime)?, startTime, endTime, aviso);
    } else if me.longSound().si() {
        LongSound_playPart(&mut me.longSound(), startTime, endTime, aviso, false)?;
    } else {
        Sound_playPart(&me.sound(), startTime, endTime, aviso);
    }
    Ok(())
}
fn do_write(me: SoundArea, file: std::path::PathBuf, format: guarda::Tipo, numberOfBitsPerSamplePoint: i64) -> R<()> {
    if me.startSelection() >= me.endSelection() { return throw("No samples selected."); }
    if me.longSound().si() {
        let ruta = file.to_string_lossy();
        let bytes = LongSound_savePartAsAudioFile(&mut me.longSound(), format as i64, me.startSelection(), me.endSelection(), &ruta, numberOfBitsPerSamplePoint)?;
        if std::fs::write(&file, bytes).is_err() { return throw(cat!("Cannot create file “", ruta.to_string(), "”.")); }
        return Ok(());
    }
    let s = me.sound();
    let (mut first, mut last) = (0, 0);
    let numberOfSamples = Sampled_getWindowSamples(&s, me.startSelection(), me.endSelection(), &mut first, &mut last);
    if numberOfSamples != 0 {
        let mut save = Sound_create(s.ny, 0.0, numberOfSamples as f64 * s.dx, numberOfSamples, s.dx, 0.5 * s.dx)?;
        for channel in 1..=s.ny as usize { save.z.row_mut(channel).copy_from_slice(&s.z.row(channel)[first as usize - 1..last as usize]) }
        let ruta = file.to_string_lossy();
        let bytes = guarda::Sound_saveAsAudioFile(&save, &ruta, format, numberOfBitsPerSamplePoint)?;
        if std::fs::write(&file, bytes).is_err() { return throw(cat!("Cannot create file “", ruta.to_string(), "”.")); }
    }
    Ok(())
}
fn menu_cb_WriteWav(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let Some(file) = cmd.EDITOR_SAVE(e, "Save selected sound as WAV file", None, || cat!(me.data().name(), ".wav"))? else { return Ok(()) };
    do_write(me, file, guarda::Tipo::Wav, 16)?;
    Ok(())
}
fn menu_cb_SaveAs24BitWav(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Melder_assert(me.sound().si());
    let Some(file) = cmd.EDITOR_SAVE(e, "Save selected sound as 24-bit WAV file", None, || cat!(me.data().name(), ".wav"))? else { return Ok(()) };
    do_write(me, file, guarda::Tipo::Wav, 24)?;
    Ok(())
}
fn menu_cb_SaveAs32BitWav(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Melder_assert(me.sound().si());
    let Some(file) = cmd.EDITOR_SAVE(e, "Save selected sound as 32-bit WAV file", None, || cat!(me.data().name(), ".wav"))? else { return Ok(()) };
    do_write(me, file, guarda::Tipo::Wav, 32)?;
    Ok(())
}
fn menu_cb_WriteAiff(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let Some(file) = cmd.EDITOR_SAVE(e, "Save selected sound as AIFF file", None, || cat!(me.data().name(), ".aiff"))? else { return Ok(()) };
    do_write(me, file, guarda::Tipo::Aiff, 16)?;
    Ok(())
}
fn menu_cb_WriteAifc(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let Some(file) = cmd.EDITOR_SAVE(e, "Save selected sound as AIFC file", None, || cat!(me.data().name(), ".aifc"))? else { return Ok(()) };
    do_write(me, file, guarda::Tipo::Aifc, 16)?;
    Ok(())
}
fn menu_cb_WriteNextSun(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let Some(file) = cmd.EDITOR_SAVE(e, "Save selected sound as NeXT/Sun file", None, || cat!(me.data().name(), ".au"))? else { return Ok(()) };
    do_write(me, file, guarda::Tipo::NextSun, 16)?;
    Ok(())
}
fn menu_cb_WriteNist(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let Some(file) = cmd.EDITOR_SAVE(e, "Save selected sound as NIST file", None, || cat!(me.data().name(), ".nist"))? else { return Ok(()) };
    do_write(me, file, guarda::Tipo::Nist, 16)?;
    Ok(())
}
fn menu_cb_WriteFlac(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let Some(file) = cmd.EDITOR_SAVE(e, "Save selected sound as FLAC file", None, || cat!(me.data().name(), ".flac"))? else { return Ok(()) };
    do_write(me, file, guarda::Tipo::Flac, 16)?;
    Ok(())
}
fn menu_cb_Copy(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let r = (|| -> R<()> {
        let s = me.trozo(me.startSelection(), me.endSelection(), false)?;
        Sound_clipboard.set(Some(s));
        Ok(())
    })();
    r.context(|| "Sound selection not copied to clipboard.".into())
}
fn menu_cb_Cut(me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut s = me.sound();
    let mut fe = me.functionEditor();
    let mut corta = || -> R<()> {
        let (mut first, mut last) = (0, 0);
        let selectionNumberOfSamples = Sampled_getWindowSamples(&s, me.startSelection(), me.endSelection(), &mut first, &mut last);
        let oldNumberOfSamples = s.nx;
        let newNumberOfSamples = oldNumberOfSamples - selectionNumberOfSamples;
        if newNumberOfSamples < 1 { return throw("You cannot cut all of the signal away,\nbecause you cannot create a Sound with 0 samples.\nYou could consider using Copy instead."); }
        if selectionNumberOfSamples == 0 {
            Melder_warning("No samples selected.");
            return Ok(());
        }
        // Create without change.
        let mut publish = Sound_create(s.ny, 0.0, selectionNumberOfSamples as f64 * s.dx, selectionNumberOfSamples, s.dx, 0.5 * s.dx)?;
        let (a, b) = (first as usize - 1, last as usize);
        let mut newData = praat_melder::tensor::Mat::zero(s.ny as usize, newNumberOfSamples as usize);
        for channel in 1..=s.ny as usize {
            let fila = s.z.row(channel);
            publish.z.row_mut(channel).copy_from_slice(&fila[a..b]);
            newData.row_mut(channel).copy_from_slice(&[&fila[..a], &fila[b..]].concat());
        }
        FunctionArea_save(me, "Cut");
        // Change without error.
        s.xmin = 0.0;
        s.xmax = newNumberOfSamples as f64 * s.dx;
        s.nx = newNumberOfSamples;
        s.x1 = 0.5 * s.dx;
        s.z = newData;
        Sound_clipboard.set(Some(publish));
        // Start updating the markers of the FunctionEditor, respecting the invariants.
        fe.tmin = s.xmin;
        fe.tmax = s.xmax;
        // Collapse the selection, so that the Cut operation can immediately be undone by a Paste. The exact position will be half-way in between two samples.
        let cursor = s.xmin + (first - 1) as f64 * s.dx;
        me.setSelection(cursor, cursor);
        // Update the window.
        let t1 = (first - 1) as f64 * s.dx;
        let t2 = last as f64 * s.dx;
        let windowLength = me.endWindow() - me.startWindow(); // > 0
        if t1 > me.startWindow() {
            if t2 < me.endWindow() { fe.startWindow -= 0.5 * (t2 - t1) }
        } else if t2 < me.endWindow() {
            fe.startWindow -= t2 - t1
        } else { // Cut overlaps entire window: centre.
            fe.startWindow = fe.startSelection - 0.5 * windowLength
        }
        fe.endWindow = me.startWindow() + windowLength; // first try
        if me.endWindow() > me.tmax() {
            fe.startWindow -= me.endWindow() - me.tmax(); // second try
            Melder_clipLeft!(me.tmin(), fe.startWindow); // third try
            fe.endWindow = me.tmax(); // second try
        } else if me.startWindow() < me.tmin() {
            fe.endWindow -= me.startWindow() - me.tmin(); // second try
            Melder_clipRight!(fe.endWindow, me.tmax()); // third try
            fe.startWindow = me.tmin(); // second try
        }
        // Force FunctionEditor to show changes.
        FunctionEditor_ungroup(me.data());
        FunctionArea_broadcastDataChanged(me);
        Ok(())
    };
    corta().context(|| "Sound selection not cut to clipboard.".into())
}
/// `where`: 1 antes de la selección, 2 en su lugar y 3 después.
fn paste(me: SoundArea, donde: i32) -> R<()> {
    let mut s = me.sound();
    let mut fe = me.functionEditor();
    let Some(clipboard) = Sound_clipboard.with(|c| c.borrow().as_ref().map(|c| (c.nx, c.ny, c.dx, c.z.clone()))) else {
        Melder_warning("Clipboard is empty; nothing pasted.");
        return Ok(());
    };
    let (nx, ny, dx, z) = clipboard;
    if !(ny == s.ny) { return throw("Cannot paste, because\nthe number of channels of the clipboard is not equal to\nthe number of channels of the edited sound.") }
    if !(dx == s.dx) { return throw("Cannot paste, because\nthe sampling frequency of the clipboard is not equal to\nthe sampling frequency of the edited sound.") }
    let oldNumberOfSamples = s.nx;
    let leftSample = Melder_clipped(0, Sampled_xToLowIndex(&s, if donde == 3 { me.endSelection() } else { me.startSelection() })?, oldNumberOfSamples);
    let rightSample = Melder_clipped(0, Sampled_xToLowIndex(&s, if donde == 1 { me.startSelection() } else { me.endSelection() })?, oldNumberOfSamples);
    let newNumberOfSamples = oldNumberOfSamples + nx - (rightSample - leftSample);
    let mut newData = praat_melder::tensor::Mat::zero(s.ny as usize, newNumberOfSamples as usize);
    for channel in 1..=s.ny as usize {
        let fila = s.z.row(channel);
        newData.row_mut(channel).copy_from_slice(&[&fila[..leftSample as usize], z.row(channel), &fila[rightSample as usize..]].concat());
    }
    FunctionArea_save(me, if donde == 1 { "Paste before" } else if donde == 2 { "Paste over" } else { "Paste after" });
    // Change without error.
    s.xmin = 0.0;
    s.xmax = newNumberOfSamples as f64 * s.dx;
    s.nx = newNumberOfSamples;
    s.x1 = 0.5 * s.dx;
    s.z = newData;
    // Start updating the markers of the FunctionEditor, respecting the invariants.
    fe.tmin = s.xmin;
    fe.tmax = s.xmax;
    Melder_clipLeft!(me.tmin(), fe.startWindow);
    Melder_clipRight!(fe.endWindow, me.tmax());
    me.setSelection(leftSample as f64 * s.dx, (leftSample + nx) as f64 * s.dx);
    // Force FunctionEditor to show changes.
    FunctionEditor_ungroup(me.data());
    FunctionEditor_windowMarksChanged(fe, true);
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_PasteBefore(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    paste(me, 1)?;
    Ok(())
}
fn menu_cb_PasteOver(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    paste(me, 2)?;
    Ok(())
}
fn menu_cb_PasteAfter(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    paste(me, 3)?;
    Ok(())
}
fn menu_cb_SetSelectionToZero(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut first: i64 = 0;
    let mut last: i64 = 0;
    Sampled_getWindowSamples(&me.soundOrLongSound(), me.startSelection(), me.endSelection(), &mut first, &mut last);
    FunctionArea_save(me, "Set to zero");
    for channel in 1..=me.soundOrLongSound().ny as usize { me.sound().z.row_mut(channel)[first as usize - 1..last as usize].fill(0.0) }
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_ReverseSelection(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    FunctionArea_save(me, "Reverse selection");
    Sound_reverse(&mut *me.sound(), me.startSelection(), me.endSelection());
    FunctionArea_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_soundMuteChannels(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Mute channels", None)? {
        cmd.NATURAL1VECTOR("channels", "Channels to mute", kUi_integerVectorFormat::WHITESPACE_SEPARATED_, "2")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let numberOfChannels: i64 = me.soundOrLongSound().ny;
    Melder_assert(me.muteChannels.len() as i64 == numberOfChannels);
    for ichan in 1..=numberOfChannels {
        me.muteChannels[ichan as usize - 1] = false;
    }
    for ichan in v.vector("channels") {
        if ichan >= 1.0 && ichan <= numberOfChannels as f64 { me.muteChannels[ichan as usize - 1] = true; }
    }
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn INFO_DATA__SoundInfo(me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    Thing_info(me.data())?;
    cmd.INFO_END();
    Ok(())
}
fn makeQueriable(mut me: SoundArea, mut allowCursor: bool, tmin: &mut f64, tmax: &mut f64) -> R<i32> {
    if me.startSelection() == me.endSelection() {
        if allowCursor {
            *tmax = me.startSelection();
            *tmin = *tmax;
            return Ok(SoundArea_PART_CURSOR);
        } else {
            return throw("Make a selection first.");
        }
    } else if me.startSelection() < me.startWindow() || me.endSelection() > me.endWindow() {
        return throw(cat!("Command ambiguous: a part of the selection (", me.startSelection(), ", ", me.endSelection(), ") is outside of the window (", me.startWindow(), ", ", me.endWindow(), "). Either zoom or re-select."));
    }
    *tmin = me.startSelection();
    *tmax = me.endSelection();
    Ok(SoundArea_PART_SELECTION)
}
fn INFO_DATA__getAmplitudes(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut tmin: f64 = 0.0;
    let mut tmax: f64 = 0.0;
    let part: i32 = makeQueriable(me, true, &mut tmin, &mut tmax)?;
    if me.sound().nulo() { return throw("No Sound object is visible (a LongSound cannot be queried)."); }
    MelderInfo_open();
    if part == SoundArea_PART_CURSOR {
        for ichan in 1..=me.soundOrLongSound().ny {
            MelderInfo_writeLine(&cat!(Vector_getValueAtX(&me.sound(), 0.5 * (me.startSelection() + me.endSelection()), ichan, ek::kVector_valueInterpolation(kVector_valueInterpolation::SINC70)), " (interpolated amplitude at CURSOR in channel ", ichan, ")"));
        }
    } else {
        for ichan in 1..=me.soundOrLongSound().ny {
            MelderInfo_writeLine(&cat!(Sampled_getMean(&*me.sound(), me.startSelection(), me.endSelection(), ichan, 0, true)?, " (mean amplitude in SELECTION in channel ", ichan, ")"));
        }
    }
    MelderInfo_close();
    cmd.INFO_END();
    Ok(())
}
fn menu_cb_soundScaling(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Sound scaling", None)? {
        cmd.OPTIONMENU_ENUM(&kSoundArea_scalingStrategy::E, "scalingStrategy", "Scaling strategy", me.dE("scalingStrategy"))?;
        cmd.COMMENT("For \"fixed height\":")?;
        cmd.POSITIVE("height", "Height", me.dS("scaling_height"))?;
        cmd.COMMENT("For \"fixed range\":")?;
        cmd.REAL("minimum", "Minimum", me.dS("scaling_minimum"))?;
        cmd.REAL("maximum", "Maximum", me.dS("scaling_maximum"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_ENUM("scalingStrategy", &kSoundArea_scalingStrategy::E, me.iE("scalingStrategy"));
        cmd.SET_REAL("height", me.iR("scaling_height"));
        cmd.SET_REAL("minimum", me.iR("scaling_minimum"));
        cmd.SET_REAL("maximum", me.iR("scaling_maximum"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut scalingStrategy = v.opcion("scalingStrategy");
    let mut height = v.real("height");
    let mut minimum = v.real("minimum");
    let mut maximum = v.real("maximum");
    me.setInstancePref("scalingStrategy", scalingStrategy);
    me.setInstancePref("scaling_height", height);
    me.setInstancePref("scaling_minimum", minimum);
    me.setInstancePref("scaling_maximum", maximum);
    FunctionEditor_redraw(me.functionEditor());
    Ok(())
}
fn menu_cb_MoveStartOfSelectionToNearestZeroCrossing(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let zero: f64 = Sound_getNearestZeroCrossing(&me.sound(), me.startSelection(), 1)?;
    if isdefined(zero) {
        me.setSelection(zero, me.endSelection());
        Melder_assert(isdefined(me.startSelection()));
        FunctionEditor_selectionMarksChanged(me.functionEditor());
    }
    Ok(())
}
fn menu_cb_MoveCursorToNearestZeroCrossing(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let zero: f64 = Sound_getNearestZeroCrossing(&me.sound(), 0.5 * (me.startSelection() + me.endSelection()), 1)?;
    if isdefined(zero) {
        me.setSelection(zero, zero);
        Melder_assert(isdefined(me.startSelection()));
        FunctionEditor_selectionMarksChanged(me.functionEditor());
    }
    Ok(())
}
fn menu_cb_MoveEndOfSelectionToNearestZeroCrossing(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let zero: f64 = Sound_getNearestZeroCrossing(&me.sound(), me.endSelection(), 1)?;
    if isdefined(zero) {
        me.setSelection(me.startSelection(), zero);
        Melder_assert(isdefined(me.startSelection()));
        FunctionEditor_selectionMarksChanged(me.functionEditor());
    }
    Ok(())
}
fn menu_cb_DrawVisibleSound(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Draw visible sound", None)? {
    me.v_form_pictureWindow(cmd)?;
        cmd.COMMENT("Sound:")?;
        cmd.BOOLEAN("preserveTimes", "Preserve times", me.dB("picture_preserveTimes"))?;
        cmd.REAL("bottom", "left Vertical range", me.dS("picture_bottom"))?;
        cmd.REAL("top", "right Vertical range", me.dS("picture_top"))?;
    me.v_form_pictureMargins(cmd)?;
    me.v_form_pictureSelection(cmd)?;
        cmd.BOOLEAN("garnish", "Garnish", me.dB("picture_garnish"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    me.v_ok_pictureWindow(cmd);
        cmd.SET_BOOLEAN("preserveTimes", me.cB("picture_preserveTimes"));
        cmd.SET_REAL("bottom", me.cR("picture_bottom"));
        cmd.SET_REAL("top", me.cR("picture_top"));
    me.v_ok_pictureMargins(cmd);
    me.v_ok_pictureSelection(cmd);
        cmd.SET_BOOLEAN("garnish", me.cB("picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut preserveTimes = v.logico("preserveTimes");
    let mut bottom = v.real("bottom");
    let mut top = v.real("top");
    let mut garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.setClassPref("picture_preserveTimes", preserveTimes);
    me.setClassPref("picture_bottom", bottom);
    me.setClassPref("picture_top", top);
    me.v_do_pictureMargins(cmd, &v);
    me.v_do_pictureSelection(cmd, &v);
    me.setClassPref("picture_garnish", garnish);
    if me.soundOrLongSound().nulo() { return throw("There is no sound to draw."); }
    let mut publish = me.trozo(me.startWindow(), me.endWindow(), preserveTimes)?;
    DataGui_pinta(me, |g| {
        Sound_draw(&publish, g, 0.0, 0.0, bottom, top, garnish, "Curve")?;
        FunctionArea_garnishPicture(me, g);
        Ok(())
    })?;
    Ok(())
}
fn menu_cb_DrawSelectedSound(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Draw selected sound", None)? {
    me.v_form_pictureWindow(cmd)?;
        cmd.COMMENT("Sound:")?;
        cmd.BOOLEAN("preserveTimes", "Preserve times", me.dB("picture_preserveTimes"))?;
        cmd.REAL("bottom", "left Vertical range", me.dS("picture_bottom"))?;
        cmd.REAL("top", "right Vertical range", me.dS("picture_top"))?;
    me.v_form_pictureMargins(cmd)?;
        cmd.BOOLEAN("garnish", "Garnish", me.dB("picture_garnish"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
    me.v_ok_pictureWindow(cmd);
        cmd.SET_BOOLEAN("preserveTimes", me.cB("picture_preserveTimes"));
        cmd.SET_REAL("bottom", me.cR("picture_bottom"));
        cmd.SET_REAL("top", me.cR("picture_top"));
    me.v_ok_pictureMargins(cmd);
        cmd.SET_BOOLEAN("garnish", me.cB("picture_garnish"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut preserveTimes = v.logico("preserveTimes");
    let mut bottom = v.real("bottom");
    let mut top = v.real("top");
    let mut garnish = v.logico("garnish");
    me.v_do_pictureWindow(cmd, &v);
    me.setClassPref("picture_preserveTimes", preserveTimes);
    me.setClassPref("picture_bottom", bottom);
    me.setClassPref("picture_top", top);
    me.v_do_pictureMargins(cmd, &v);
    me.setClassPref("picture_garnish", garnish);
    if me.soundOrLongSound().nulo() { return throw("There is no sound to draw."); }
    let mut publish = me.trozo(me.startSelection(), me.endSelection(), preserveTimes)?;
    DataGui_pinta(me, |g| {
        Sound_draw(&publish, g, 0.0, 0.0, bottom, top, garnish, "Curve")?;
        Ok(())
    })?;
    Ok(())
}
fn do_ExtractSelectedSound(mut me: SoundArea, mut preserveTimes: bool) -> R<Sound> {
    if me.endSelection() <= me.startSelection() { return throw("No selection."); }
    if me.soundOrLongSound().si() { return me.trozo(me.startSelection(), me.endSelection(), preserveTimes) }
    panic!("{}", "No Sound or LongSound available.");
}
fn CONVERT_DATA_TO_ONE__ExtractSelectedSound_timeFromZero(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut result = do_ExtractSelectedSound(me, false)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractSelectedSound_preserveTimes(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    let mut result = do_ExtractSelectedSound(me, true)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")?;
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractSelectedSound_windowed(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Extract selected sound (windowed)", Some("Extract selected sound (windowed)..."))? {
        cmd.WORD("name", "Name", "slice")?;
        cmd.OPTIONMENU_ENUM(&kSound_windowShape::E, "windowShape", "Window shape", me.dE("extract_windowShape"))?;
        cmd.POSITIVE("relativeWidth", "Relative width", me.dS("extract_relativeWidth"))?;
        cmd.BOOLEAN("preserveTimes", "Preserve times", me.dB("extract_preserveTimes"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_ENUM("windowShape", &kSound_windowShape::E, me.cE("extract_windowShape"));
        cmd.SET_REAL("relativeWidth", me.cR("extract_relativeWidth"));
        cmd.SET_BOOLEAN("preserveTimes", me.cB("extract_preserveTimes"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut name = v.texto("name");
    let mut windowShape = v.opcion("windowShape");
    let mut relativeWidth = v.real("relativeWidth");
    let mut preserveTimes = v.logico("preserveTimes");
    me.setClassPref("extract_windowShape", windowShape);
    me.setClassPref("extract_relativeWidth", relativeWidth);
    me.setClassPref("extract_preserveTimes", preserveTimes);
    let mut result = Sound_extractPart(&me.sound(), me.startSelection(), me.endSelection(), ek::kSound_windowShape(windowShape), relativeWidth, preserveTimes)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, &cat!(name))?;
    Ok(())
}
fn CONVERT_DATA_TO_ONE__ExtractSelectedSoundForOverlap(mut me: SoundArea, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Extract selected sound for overlap)", None)? {
        cmd.WORD("name", "Name", "slice")?;
        cmd.POSITIVE("overlap", "Overlap (s)", me.dS("extract_overlap"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("overlap", me.cR("extract_overlap"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let mut name = v.texto("name");
    let mut overlap = v.real("overlap");
    me.setClassPref("extract_overlap", overlap);
    let mut result = Sound_extractPartForOverlap(&me.sound(), me.startSelection(), me.endSelection(), overlap)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, &cat!(name))?;
    Ok(())
}
/// Thing_isa (me, classLongSoundArea)
pub fn largo(me: SoundArea) -> bool { let d: DataGui = me.into(); d.classInfo.nombre() == "LongSoundArea" }
pub struct claseLongSoundArea; pub const cLongSoundArea: claseLongSoundArea = claseLongSoundArea;
impl Clase for claseLongSoundArea {
    fn nombre(&self) -> &'static str { "LongSoundArea" }
    fn madre(&self) -> &'static dyn Clase { &cSoundArea }
    fn maximumInitialLengthOfWindow(&self, _: DataGui) -> f64 { 30.0 }
}
pub struct claseSoundArea; pub const cSoundArea: claseSoundArea = claseSoundArea;
impl Clase for claseSoundArea {
    fn nombre(&self) -> &'static str { "SoundArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v_invalidateAllDerivedDataCaches(&self, dg: DataGui) {
        let me: SoundArea = dg.como();
        me._globalExtremaCache.set(None);
        cFunctionArea.v_invalidateAllDerivedDataCaches(dg);
    }
    fn v_computeAuxiliaryData(&self, dg: DataGui) {
        let mut me: SoundArea = dg.como();
        cFunctionArea.v_computeAuxiliaryData(dg);
        let ny = me.soundOrLongSound().ny;
        Melder_clip!(0, me.channelOffset, (ny - 1) / 8 * 8);
        if me.muteChannels.len() as i64 != ny { me.muteChannels = vec![false; ny as usize] }
    }
    fn v1_info(&self, dg: DataGui) { let mut me: SoundArea = dg.como();
        MelderInfo_writeLine(&cat!("Sound scaling strategy: ", kSoundArea_scalingStrategy::E.texto(me.iE("scalingStrategy"))));
    }
    fn v_drawInside(&self, dg: DataGui) { let mut me: SoundArea = dg.como();
        SoundArea_draw(me);
    }
    fn v_mouse(&self, dg: DataGui, event: &GuiDrawingArea_MouseEvent, x_world: f64, localY_fraction: f64) -> R<bool> { let mut me: SoundArea = dg.como();
        if event.isClick() {
            let numberOfChannels: i64 = me.soundOrLongSound().ny;
            if event.commandKeyPressed {
                if numberOfChannels > 1 {
                    let numberOfVisibleChannels: i64 = Melder_clippedRight(numberOfChannels, 8);
                    Melder_assert(numberOfVisibleChannels >= 1);
                    let clickedChannel: i64 = me.channelOffset + Melder_clipped(1, Melder_ifloor((1.0 - localY_fraction) * numberOfVisibleChannels as f64 + 1.0)?, numberOfVisibleChannels);
                    let firstVisibleChannel: i64 = me.channelOffset + 1;
                    let lastVisibleChannel: i64 = Melder_clippedRight(me.channelOffset + numberOfVisibleChannels, numberOfChannels);
                    if clickedChannel >= firstVisibleChannel && clickedChannel <= lastVisibleChannel {
                        me.muteChannels[clickedChannel as usize - 1] = !me.muteChannels[clickedChannel as usize - 1];
                        return Ok(FunctionEditor_UPDATE_NEEDED);
                    }
                }
            } else {
                if numberOfChannels > 8 {
                    if x_world >= me.endWindow() && localY_fraction > 0.875 && localY_fraction <= 1.000 && me.channelOffset > 0 {
                        me.channelOffset -= 8;
                        return Ok(FunctionEditor_UPDATE_NEEDED);
                    }
                    if x_world >= me.endWindow() && localY_fraction > 0.000 && localY_fraction <= 0.125 && me.channelOffset < numberOfChannels - 8 {
                        me.channelOffset += 8;
                        return Ok(FunctionEditor_UPDATE_NEEDED);
                    }
                }
            }
        }
        Ok(FunctionEditor_defaultMouseInWideDataView(me.functionEditor(), &event, x_world))
    }
    fn v_createMenuItems_save(&self, dg: DataGui, menu: EditorMenu) { let mut me: SoundArea = dg.como();
        FunctionAreaMenu_addCommand(menu, "- Save sound to disk:", 0, None, me);
        me.writeWavButton = FunctionAreaMenu_addCommand(menu, "Save selected sound as WAV file... || Write selected sound to WAV file... || Write sound selection to WAV file... || Write selection to WAV file...", 1, cb!(menu_cb_WriteWav), me);
        if !largo(me) { // BUG: why not for LongSound?
        me.saveAs24BitWavButton = FunctionAreaMenu_addCommand(menu, "Save selected sound as 24-bit WAV file...", 1, cb!(menu_cb_SaveAs24BitWav), me);
        me.saveAs32BitWavButton = FunctionAreaMenu_addCommand(menu, "Save selected sound as 32-bit WAV file...", 1, cb!(menu_cb_SaveAs32BitWav), me);
        }
        me.writeAiffButton = FunctionAreaMenu_addCommand(menu, "Save selected sound as AIFF file... || Write selected sound to AIFF file... || Write sound selection to AIFF file... || Write selection to AIFF file...", 1, cb!(menu_cb_WriteAiff), me);
        me.writeAifcButton = FunctionAreaMenu_addCommand(menu, "Save selected sound as AIFC file... || Write selected sound to AIFC file... || Write sound selection to AIFC file... || Write selection to AIFC file...", 1, cb!(menu_cb_WriteAifc), me);
        me.writeNextSunButton = FunctionAreaMenu_addCommand(menu, "Save selected sound as NeXT/Sun file... || Write selected sound to NeXT/Sun file... || Write sound selection to NeXT/Sun file... || Write selection to NeXT/Sun file...", 1, cb!(menu_cb_WriteNextSun), me);
        me.writeNistButton = FunctionAreaMenu_addCommand(menu, "Save selected sound as NIST file... || Write selected sound to NIST file... || Write sound selection to NIST file... || Write selection to NIST file...", 1, cb!(menu_cb_WriteNist), me);
        me.writeFlacButton = FunctionAreaMenu_addCommand(menu, "Save selected sound as FLAC file... || Write selected sound to FLAC file... || Write sound selection to FLAC file...", 1, cb!(menu_cb_WriteFlac), me);
    }
    fn v_createMenuItems_edit(&self, dg: DataGui, menu: EditorMenu) { let mut me: SoundArea = dg.como();
        FunctionAreaMenu_addCommand(menu, "-- cut copy paste --", 0, None, me);
        let weMayUseShortcuts: bool = me.functionEditor().textArea.nulo();
        if me.editable() {
            me.cutButton = FunctionAreaMenu_addCommand(menu, "Cut", 'X' as u32 * weMayUseShortcuts as u32, cb!(menu_cb_Cut), me);
        }
        me.copyButton = FunctionAreaMenu_addCommand(menu, "Copy selection to Sound clipboard", 'C' as u32 * weMayUseShortcuts as u32, cb!(menu_cb_Copy), me);
        if me.editable() {
            me.pasteBeforeButton = FunctionAreaMenu_addCommand(menu, "Paste before selection", 0, cb!(menu_cb_PasteBefore), me);
            me.pasteOverButton = FunctionAreaMenu_addCommand(menu, "Paste over selection", (GuiMenu_COMMAND_EXTRA | 'V' as u32) * weMayUseShortcuts as u32, cb!(menu_cb_PasteOver), me);
            me.pasteAfterButton = FunctionAreaMenu_addCommand(menu, "Paste after selection", 'V' as u32 * weMayUseShortcuts as u32, cb!(menu_cb_PasteAfter), me);
        }
    }
    fn v_createMenus(&self, dg: DataGui) { let mut me: SoundArea = dg.como();
        let mut menu = Editor_addMenu(me.functionEditor(), "Sound", 0);
        FunctionAreaMenu_addCommand(menu, "Sound scaling...", 0, cb!(menu_cb_soundScaling), me);
        FunctionAreaMenu_addCommand(menu, "Mute channels...", 0, cb!(menu_cb_soundMuteChannels), me);
        if me.editable() {
            FunctionAreaMenu_addCommand(menu, "- Modify sound:", 0, None, me);
            me.zeroButton = FunctionAreaMenu_addCommand(menu, "Set selection to zero", 1, cb!(menu_cb_SetSelectionToZero), me);
            me.reverseButton = FunctionAreaMenu_addCommand(menu, "Reverse selection", 'R' as u32 + GuiMenu_DEPTH_1, cb!(menu_cb_ReverseSelection), me);
        }
        FunctionAreaMenu_addCommand(menu, "- Query sound:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, if largo(me) { "Info on whole LongSound || LongSound info" } else { "Info on whole Sound || Sound info" }, 1, cb!(INFO_DATA__SoundInfo), me);
        if !largo(me) {
        FunctionAreaMenu_addCommand(menu, "Get amplitude(s)", 1, cb!(INFO_DATA__getAmplitudes), me);
        FunctionAreaMenu_addCommand(menu, "- Select by sound:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Move start of selection to nearest zero crossing || Move begin of selection to nearest zero crossing", ',' as u32 + GuiMenu_DEPTH_1, cb!(menu_cb_MoveStartOfSelectionToNearestZeroCrossing), me);
        FunctionAreaMenu_addCommand(menu, "Move cursor to nearest zero crossing", '0' as u32 + GuiMenu_DEPTH_1, cb!(menu_cb_MoveCursorToNearestZeroCrossing), me);
        FunctionAreaMenu_addCommand(menu, "Move end of selection to nearest zero crossing", '.' as u32 + GuiMenu_DEPTH_1, cb!(menu_cb_MoveEndOfSelectionToNearestZeroCrossing), me);
        }
        FunctionAreaMenu_addCommand(menu, "- Draw sound to picture window:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Draw visible sound...", 1, cb!(menu_cb_DrawVisibleSound), me);
        me.drawButton = FunctionAreaMenu_addCommand(menu, "Draw selected sound...", 1, cb!(menu_cb_DrawSelectedSound), me);
        FunctionAreaMenu_addCommand(menu, "- Extract sound to objects window:", 0, None, me);
        me.publishPreserveButton = FunctionAreaMenu_addCommand(menu, "Extract selected sound (preserve times) || Extract sound selection (preserve times) || Extract selection (preserve times)", 1, cb!(CONVERT_DATA_TO_ONE__ExtractSelectedSound_preserveTimes), me);
        me.publishButton = FunctionAreaMenu_addCommand(menu, "Extract selected sound (time from 0) || Extract sound selection (time from 0) || Extract selection (time from 0) || Extract selection", 1, cb!(CONVERT_DATA_TO_ONE__ExtractSelectedSound_timeFromZero), me);
        if !largo(me) {
        me.publishWindowButton = FunctionAreaMenu_addCommand(menu, "Extract selected sound (windowed)... || Extract windowed sound selection... || Extract windowed selection...", 1, cb!(CONVERT_DATA_TO_ONE__ExtractSelectedSound_windowed), me);
        me.publishOverlapButton = FunctionAreaMenu_addCommand(menu, "Extract selected sound for overlap...", 1, cb!(CONVERT_DATA_TO_ONE__ExtractSelectedSoundForOverlap), me);
        }
    }
    fn v_updateMenuItems(&self, dg: DataGui) { let mut me: SoundArea = dg.como();
        let mut first: i64 = 0;
        let mut last: i64 = 0;
        let selectedSamples: i64 = Sampled_getWindowSamples(&me.soundOrLongSound(), me.startSelection(), me.endSelection(), &mut first, &mut last);
        if me.drawButton.si() {
            GuiThing_setSensitive(me.drawButton, selectedSamples != 0);
            GuiThing_setSensitive(me.publishButton, selectedSamples != 0);
            GuiThing_setSensitive(me.publishPreserveButton, selectedSamples != 0);
            if me.publishWindowButton.si() { GuiThing_setSensitive(me.publishWindowButton, selectedSamples != 0); }
            if me.publishOverlapButton.si() { GuiThing_setSensitive(me.publishOverlapButton, selectedSamples != 0); }
        }
        GuiThing_setSensitive(me.writeWavButton, selectedSamples != 0);
        if me.saveAs24BitWavButton.si() { GuiThing_setSensitive(me.saveAs24BitWavButton, selectedSamples != 0); }
        if me.saveAs32BitWavButton.si() { GuiThing_setSensitive(me.saveAs32BitWavButton, selectedSamples != 0); }
        GuiThing_setSensitive(me.writeAiffButton, selectedSamples != 0);
        GuiThing_setSensitive(me.writeAifcButton, selectedSamples != 0);
        GuiThing_setSensitive(me.writeNextSunButton, selectedSamples != 0);
        GuiThing_setSensitive(me.writeNistButton, selectedSamples != 0);
        GuiThing_setSensitive(me.writeFlacButton, selectedSamples != 0);
        if me.sound().si() {
            if me.editable() {
                GuiThing_setSensitive(me.cutButton, selectedSamples != 0 && selectedSamples < me.sound().nx);
            }
            GuiThing_setSensitive(me.copyButton, selectedSamples != 0);
            if me.editable() {
                GuiThing_setSensitive(me.zeroButton, selectedSamples != 0);
                GuiThing_setSensitive(me.reverseButton, selectedSamples != 0);
            }
        }
    }
}
