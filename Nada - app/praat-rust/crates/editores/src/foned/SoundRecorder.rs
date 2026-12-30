// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/SoundRecorder.h y foned/SoundRecorder.cpp, la parte de Windows: la ventana para grabar.
//! Copyright (C) 1992-2026 Paul Boersma (SoundRecorder.cpp), 1992-2005,2008-2013,2015-2017,2020,2022,2023,2025 Paul Boersma (SoundRecorder.h). GTK conversion includes work by Franz Brauße.
//! Praat graba en Windows con PortAudio, que no está traducido: aquí la entrada es el rasgo `Microfono`, que pone la aplicación. Sin él la
//! ventana se abre y «Record» dice que no hay entrada. La grabación real está sin probar.
use crate::*;
use praat_melder::Context;
use praat_objetos::clases::Sound;
use crate::ordenes::publica_y_abre;
use praat_ordenes::fon::*;
use praat_ordenes::guarda::{Sound_saveAsAudioFile, Tipo};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// La entrada de sonido de 16 bits.
pub trait Microfono {
    /// Espera del flujo de duración fija de fon/Sound_audio.cpp. Un proveedor
    /// asíncrono debe esperar aquí hasta completar el bloque o devolver error.
    fn espera_bloque(&self, _n: i64) -> R<()> { throw("Fixed-time input is not available.") }
    /// Empieza a grabar, hasta `nmax` muestras por canal.
    fn graba(&self, canales: i64, sampleRate: f64, nmax: i64) -> R<()>;
    /// Lo grabado hasta ahora, con los canales alternados.
    fn grabado(&self) -> Vec<i16>;
    fn para(&self) -> R<()>;
}
thread_local! {
    static MICROFONO: RefCell<Option<Rc<dyn Microfono>>> = RefCell::default();
    /// preferences.bufferSizeInMegabytes
    static BUFFER_MB: Cell<i64> = const { Cell::new(60) };
    /// theControlPanel.sampleRate: the settings are saved only here, so that they are remembered across subsequent creations of a SoundRecorder.
    static SAMPLE_RATE: Cell<f64> = const { Cell::new(44100.0) };
    static theReferenceToTheOnlySoundRecorder: Cell<SoundRecorder> = const { Cell::new(Yo::NULO) };
    static thePreviousNumberOfChannels: Cell<i64> = const { Cell::new(0) };
}
pub fn pon_microfono(m: Option<Rc<dyn Microfono>>) { MICROFONO.with(|x| *x.borrow_mut() = m) }
fn microfono() -> R<Rc<dyn Microfono>> { MICROFONO.with(|m| m.borrow().clone()).map_or_else(|| throw("No input devices available."), Ok) }
pub fn SoundRecorder_getBufferSizePref_MB() -> i64 { BUFFER_MB.get() }
pub fn SoundRecorder_setBufferSizePref_MB(size: i64) { BUFFER_MB.set(size.clamp(1, 1000)) }
/// Las que se ofrecen: 9800 era solo de SGI y 22254 de los Mac antiguos.
const FSAMPS: [f64; 12] = [8000.0, 11025.0, 12000.0, 16000.0, 22050.0, 24000.0, 32000.0, 44100.0, 48000.0, 64000.0, 96000.0, 192000.0];

editor! { structSoundRecorder as SoundRecorder : structEditor => structEditor, structDataGui ; {
    numberOfChannels: i64 = 0,
    nsamp: i64 = 0, nmax: i64 = 0,
    recording: bool = false,
    lastLeftMaximum: i64 = 0, lastRightMaximum: i64 = 0,
    recordBuffer: Vec<i16> = vec![],
    fsamps: [GuiRadioButton; 12] = [nulo(); 12],
    meter: GuiDrawingArea = nulo(),
    progressScale: GuiScale = nulo(),
    recordButton: GuiButton = nulo(), stopButton: GuiButton = nulo(), playButton: GuiButton = nulo(),
    soundName: GuiText = nulo(),
    applyButton: GuiButton = nulo(), okButton: GuiButton = nulo(),
    meterIntensityButton: GuiMenuItem = nulo(), meterCentreOfGravityVersusIntensityButton: GuiMenuItem = nulo(),
    graphics: GraphicsScreen = nulo(),
    workProcId: Option<usize> = None,
} }
fn stopRecording(mut me: SoundRecorder) {
    if !me.recording { return; }
    me.recording = false;
    let r = microfono().and_then(|m| { m.para()?; Ok(m.grabado()) });
    match r {
        Ok(x) => { me.nsamp = (x.len() as i64 / me.numberOfChannels).min(me.nmax); me.recordBuffer = x }
        Err(e) => Melder_flushError(&e, "Cannot stop recording."),
    }
}
fn showMaximum(me: SoundRecorder, channel: i64, maximum: i64) {
    let maximum = maximum as f64 / 32768.0;
    let g = me.graphics;
    Graphics_setWindow(g, if me.numberOfChannels == 1 || channel == 1 { 0.0 } else { -1.0 }, if me.numberOfChannels == 1 || channel == 2 { 1.0 } else { 2.0 }, -0.1, 1.1);
    Graphics_setGrey(g, 0.9);
    Graphics_fillRectangle(g, 0.0, 1.0, maximum, 1.0);
    Graphics_setColour(g, Melder_GREEN);
    if maximum < 0.75 { return Graphics_fillRectangle(g, 0.0, 1.0, 0.0, maximum); }
    Graphics_fillRectangle(g, 0.0, 1.0, 0.0, 0.75);
    Graphics_setColour(g, Melder_YELLOW);
    if maximum < 0.92 { return Graphics_fillRectangle(g, 0.0, 1.0, 0.75, maximum); }
    Graphics_fillRectangle(g, 0.0, 1.0, 0.75, 0.92);
    Graphics_setColour(g, Melder_RED);
    Graphics_fillRectangle(g, 0.0, 1.0, 0.92, maximum)
}
/// `x`: lo último grabado, con los canales alternados.
fn showMeter(mut me: SoundRecorder, x: &[i16]) -> R<()> {
    let g = me.graphics;
    let canales = me.numberOfChannels as usize;
    Graphics_clearWs(g);
    if x.len() < canales {
        Graphics_setWindow(g, 0.0, 1.0, 0.0, 1.0);
        Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_HALF);
        Graphics_setColour(g, Melder_BLACK);
        Graphics_text(g, 0.5, 0.5, "Not recording.");
        return Ok(());
    }
    if me.iE("meter_which") == kSoundRecorder_meter::INTENSITY {
        let maximo = |c: usize| x.iter().skip(c).step_by(canales).map(|v| (*v as i64).abs()).max().unwrap_or(0);
        let escape = |antes: i64, ahora: i64| if antes > 30000 { ahora.max(antes - (2000000.0 / SAMPLE_RATE.get()).floor() as i64) } else { ahora };
        let izquierdo = escape(me.lastLeftMaximum, maximo(0));
        showMaximum(me, 1, izquierdo);
        me.lastLeftMaximum = izquierdo;
        if canales == 2 {
            let derecho = escape(me.lastRightMaximum, maximo(1));
            showMaximum(me, 2, derecho);
            me.lastRightMaximum = derecho
        }
        return Ok(());
    }
    let (fs, nsamp) = (SAMPLE_RATE.get(), (x.len() / canales) as i64);
    let mut sound = Sound_create(me.numberOfChannels, 0.0, nsamp as f64 / fs, nsamp, 1.0 / fs, 0.5 / fs)?;
    llena(&mut sound, x);
    Sound_multiplyByWindow(&mut sound, praat_objetos::enums::kSound_windowShape::KAISER_2);
    let intensity = Sound_getIntensity_dB(&sound)?;
    let centreOfGravity = Spectrum_getCentreOfGravity(&Sound_to_Spectrum(&sound, true)?, 1.0);
    let [a, b, c, d] = ["meter_centreOfGravity_minimum", "meter_centreOfGravity_maximum", "meter_intensity_minimum", "meter_intensity_maximum"].map(|n| me.iR(n));
    Graphics_setWindow(g, a, b, c, d);
    Graphics_setColour(g, Melder_WHITE);
    Graphics_fillRectangle(g, a, b, c, d);
    Graphics_setColour(g, Melder_BLACK);
    Graphics_fillCircle_mm(g, centreOfGravity, intensity, 3.0);
    Ok(())
}
fn llena(sound: &mut Sound, x: &[i16]) {
    let n = sound.ny as usize;
    for (i, v) in x.iter().enumerate().take(n * sound.nx as usize) { sound.z[(i % n + 1, i / n + 1)] = *v as f64 * (1.0 / 32768.0) }
}
/// fon/Sound_audio.cpp:88, rama de Windows. La fuente, ganancia y balance
/// se aceptan en el formulario pero Windows no los aplica en esta función.
pub fn Sound_record_fixedTime(sampleRate: f64, duration: f64) -> R<Sound> {
    (|| {
        let n = Melder_iround(sampleRate * duration)?;
        if n < 1 { return throw("Duration too short."); }
        let entrada = microfono()?;
        entrada.graba(1, sampleRate, n)?;
        let espera = entrada.espera_bloque(n);
        let fin = entrada.para();
        espera?;
        fin?;
        let pcm = entrada.grabado();
        if (pcm.len() as i64) < n { return throw("Recording ended before the requested duration."); }
        let mut s = Sound_createSimple(1, n as f64 / sampleRate, sampleRate)?;
        llena(&mut s, &pcm);
        Ok(s)
    })().context(|| "Sound not recorded.".to_string())
}
fn workProc(me: SoundRecorder) -> bool {
    let listo = !me.recording && me.nsamp > 0;
    // Set the buttons according to the audio parameters.
    for (b, si) in [(me.recordButton, !me.recording), (me.stopButton, me.recording), (me.playButton, listo), (me.applyButton, listo), (me.okButton, listo)] { if b.si() { GuiThing_setSensitive(b, si) } }
    for (b, f) in me.fsamps.into_iter().zip(FSAMPS) { if b.si() && f == SAMPLE_RATE.get() { GuiRadioButton_set(b) } }
    for b in me.fsamps { if b.si() { GuiThing_setSensitive(b, !me.recording) } }
    if me.recording {
        let lastSample = microfono().map_or(0, |m| m.grabado().len() as i64 / me.numberOfChannels);
        GuiScale_setValue(me.progressScale, (1000.0 * (lastSample as f64 / me.nmax as f64)) as i32);
        Graphics_updateWs(me.graphics)
    }
    std::thread::sleep(std::time::Duration::from_millis(10)); // Pa_Sleep (10)
    false
}
fn gui_button_cb_record(mut me: SoundRecorder) -> R<()> {
    if me.recording { return Ok(()); }
    me.nsamp = 0;
    me.recording = true;
    (me.lastLeftMaximum, me.lastRightMaximum) = (0, 0);
    let r = microfono().and_then(|m| m.graba(me.numberOfChannels, SAMPLE_RATE.get(), me.nmax));
    if r.is_err() { me.recording = false }
    Graphics_updateWs(me.graphics);
    if let Err(e) = r { Melder_flushError(&e, "The recording was not started.") }
    Ok(())
}
fn sonido(me: SoundRecorder) -> R<Sound> {
    let fs = if SAMPLE_RATE.get() <= 0.0 { 44100.0 } else { SAMPLE_RATE.get() }; // safe
    let mut sound = Sound_createSimple(me.numberOfChannels, me.nsamp as f64 / fs, fs)?;
    llena(&mut sound, &me.recordBuffer);
    Ok(sound)
}
fn gui_button_cb_play(me: SoundRecorder) -> R<()> {
    if me.recording || me.nsamp == 0 { return Ok(()); }
    let s = sonido(me)?;
    Sound_playPart(&s, s.xmin, s.xmax, None);
    Ok(())
}
fn publish(me: SoundRecorder) -> R<()> {
    if me.nsamp == 0 { return Ok(()); }
    match sonido(me) {
        Ok(mut s) => { s.thing_mut().name = Some(GuiText_getString(me.soundName)); Editor_broadcastPublication(me, Box::new(s)) }
        Err(e) => { Melder_flushError(&e, "You can still save to file."); Ok(()) }
    }
}
fn gui_radiobutton_cb_fsamp(me: SoundRecorder, fsamp: f64) {
    if me.recording { return; }
    praat_ordenes::comun::Melder_casual(&cat!("SoundRecorder: setting the sample rate from ", SAMPLE_RATE.get() as i64, " to ", fsamp as i64, " Hz."));
    SAMPLE_RATE.set(fsamp)
}
fn gui_drawingarea_cb_expose(me: SoundRecorder) -> R<()> {
    if me.graphics.nulo() { return Ok(()); }
    if !me.recording { return showMeter(me, &[]); }
    let x = microfono()?.grabado();
    let desde = x.len().saturating_sub(3000 * me.numberOfChannels as usize);
    showMeter(me, &x[desde..])
}
fn gui_drawingarea_cb_resize(me: SoundRecorder, width: i32, height: i32) {
    if me.graphics.nulo() { return; }
    Graphics_setWsViewport(me.graphics, 0, width as i64, 0, height as i64);
    Graphics_setWsWindow(me.graphics, 0.0, width as f64, 0.0, height as f64);
    Graphics_setViewport(me.graphics, 0.0, width as f64, 0.0, height as f64);
    Graphics_updateWs(me.graphics)
}
fn guarda(me: SoundRecorder, cmd: EditorCommand, e: Envio, titulo: &str, extension: &str, tipo: Tipo) -> R<()> {
    let Some(file) = cmd.EDITOR_SAVE(e, titulo, None, || GuiText_getString(me.soundName) + extension)? else { return Ok(()) };
    use praat_interprete::anfitrion::Anfitrion;
    let f = file.to_string_lossy();
    sonido(me).and_then(|s| Sound_saveAsAudioFile(&s, &f, tipo, 16)).and_then(|d| Disco.escribe_bytes(&f, &d)).context(|| "Audio file not written.".into())
}
fn updateMenus(me: SoundRecorder) {
    let que = me.iE("meter_which");
    GuiMenuItem_check(me.meterIntensityButton, que == kSoundRecorder_meter::INTENSITY);
    GuiMenuItem_check(me.meterCentreOfGravityVersusIntensityButton, que == kSoundRecorder_meter::CENTRE_OF_GRAVITY_VERSUS_INTENSITY)
}
pub fn SoundRecorder_create(numberOfChannels: i64) -> R<SoundRecorder> {
    let mut me = SoundRecorder::nuevo(Default::default());
    me.classInfo = &cSoundRecorder;
    me.numberOfChannels = numberOfChannels;
    me.nmax = SoundRecorder_getBufferSizePref_MB() * 1000000 / (2 * numberOfChannels);
    let title = cat!("SoundRecorder (", if numberOfChannels == 1 { "mono" } else { "stereo" }, ")");
    Editor_init(me, 100, 100, 800, 600, &title, None).context(|| "SoundRecorder not created.".into())?;
    me.graphics = Graphics_create_xmdrawingarea(me.meter);
    gui_drawingarea_cb_resize(me, GuiControl_getWidth(me.meter), GuiControl_getHeight(me.meter));
    me.workProcId = Some(XtAddWorkProc(move || workProc(me)));
    updateMenus(me);
    Ok(me)
}
/// do_Sound_record, de fon/praat_Sound.cpp
pub fn do_Sound_record(numberOfChannels: i64) -> R<()> {
    let unico = theReferenceToTheOnlySoundRecorder.get();
    if unico.si() {
        if numberOfChannels == thePreviousNumberOfChannels.get() { Editor_raise(unico); return Ok(()); }
        forget(unico)
    }
    let recorder = SoundRecorder_create(numberOfChannels)?;
    Editor_setDestructionCallback(recorder, Some(Rc::new(|_| theReferenceToTheOnlySoundRecorder.set(Yo::NULO))));
    Editor_setPublicationCallback(recorder, Some(Rc::new(|_, x| { publica_y_abre(x, |_| false); Ok(()) })));
    theReferenceToTheOnlySoundRecorder.set(recorder);
    thePreviousNumberOfChannels.set(numberOfChannels);
    Ok(())
}

pub struct claseSoundRecorder; pub const cSoundRecorder: claseSoundRecorder = claseSoundRecorder;
impl Clase for claseSoundRecorder {
    fn nombre(&self) -> &'static str { "SoundRecorder" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v_hasEditMenu(&self, _: DataGui) -> bool { false }
    fn v_scriptable(&self, _: DataGui) -> bool { false }
    fn v9_destroy(&self, dg: DataGui) {
        let mut me: SoundRecorder = dg.como();
        stopRecording(me);
        MelderAudio_stopPlaying(false);
        if let Some(i) = me.workProcId.take() { XtRemoveWorkProc(i) }
        if me.graphics.si() { Graphics_destroy(std::mem::replace(&mut me.graphics, nulo())) }
        cEditor.v9_destroy(dg)
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: SoundRecorder = dg.como();
        let yo = me;
        let forma = me.windowForm;
        let arriba = Machine_getMenuBarBottom() + 20;
        // Input source.
        GuiLabel_createShown(forma, 10, 320, arriba, arriba + Gui_LABEL_HEIGHT, "(use Windows mixer", 0);
        let y = arriba + Gui_LABEL_HEIGHT + 10;
        GuiLabel_createShown(forma, 10, 320, y, y + Gui_LABEL_HEIGHT, "   without meters)", 0);
        // Meter box.
        GuiLabel_createShown(forma, 320, -170, arriba, arriba + Gui_LABEL_HEIGHT, "Meter", GuiLabel_CENTRE);
        me.meter = GuiDrawingArea_createShown(forma, 320, -170, arriba + Gui_LABEL_HEIGHT, -150, Avisos {
            expose: cb(move |_| gui_drawingarea_cb_expose(me)), mouse: None, key: None,
            resize: cb(move |e: GuiDrawingArea_ResizeEvent| { gui_drawingarea_cb_resize(me, e.width, e.height); Ok(()) }), zoom: None,
        }, GuiDrawingArea_BORDER);
        // Sampling frequency.
        let mut y = arriba;
        GuiLabel_createShown(forma, -160, -10, y, y + Gui_LABEL_HEIGHT, "Sampling frequency:", 0);
        GuiRadioGroup_begin();
        for (i, f) in FSAMPS.into_iter().enumerate() {
            y += Gui_RADIOBUTTON_HEIGHT + Gui_RADIOBUTTON_SPACING;
            me.fsamps[i] = GuiRadioButton_createShown(forma, -150, -10, y, y + Gui_RADIOBUTTON_HEIGHT, &cat!(f as i64, " Hz"), cb(move |_| { gui_radiobutton_cb_fsamp(me, f); Ok(()) }), if f == SAMPLE_RATE.get() { GuiRadioButton_SET } else { 0 });
        }
        GuiRadioGroup_end();
        me.progressScale = GuiScale_createShown(forma, 10, -10, -130, -90, 0, 1000, 0, 0);
        let boton = |x1: i32, x2: i32, y: i32, t: &str, f: fn(SoundRecorder) -> R<()>, flags: u32| GuiButton_createShown(forma, x1, x2, -y - Gui_PUSHBUTTON_HEIGHT, -y, t, cb(move |_| f(yo)), flags);
        me.recordButton = boton(20, 90, 60, "Record", gui_button_cb_record, 0);
        me.stopButton = boton(100, 170, 60, "Stop", |me| { stopRecording(me); Graphics_updateWs(me.graphics); Ok(()) }, 0);
        me.playButton = boton(180, 250, 60, "Play", gui_button_cb_play, 0);
        GuiLabel_createShown(forma, -200, -130, -62 - Gui_TEXTFIELD_HEIGHT, -62, "Name:", GuiLabel_RIGHT);
        me.soundName = GuiText_createShown(forma, -120, -20, -62 - Gui_TEXTFIELD_HEIGHT, -62, 0);
        GuiText_setString(me.soundName, "untitled");
        boton(-350, -280, 20, "Close", |me| { stopRecording(me); forget(me); Ok(()) }, 0);
        me.applyButton = boton(-270, -170, 20, "Save to list", |me| { stopRecording(me); publish(me) }, GuiButton_DEFAULT);
        me.okButton = boton(-160, -20, 20, "Save to list & Close", |me| { stopRecording(me); publish(me)?; forget(me); Ok(()) }, 0);
    }
    fn v_createMenus(&self, dg: DataGui) {
        let mut me: SoundRecorder = dg.como();
        cEditor.v_createMenus(dg);
        let yo = me;
        let pon = |menu: &str, titulo: &str, flags: u32, f: Option<Orden>| Editor_addCommand(yo, menu, titulo, flags, f).expect(titulo);
        pon("File", "Save as WAV file...", 0, cb!(|me: SoundRecorder, cmd, e| guarda(me, cmd, e, "Save as WAV file", ".wav", Tipo::Wav)));
        pon("File", "Save as AIFC file...", 0, cb!(|me: SoundRecorder, cmd, e| guarda(me, cmd, e, "Save as AIFC file", ".aifc", Tipo::Aifc)));
        pon("File", "Save as NeXT/Sun file...", 0, cb!(|me: SoundRecorder, cmd, e| guarda(me, cmd, e, "Save as NeXT/Sun file", ".au", Tipo::NextSun)));
        pon("File", "Save as NIST file...", 0, cb!(|me: SoundRecorder, cmd, e| guarda(me, cmd, e, "Save as NIST file", ".nist", Tipo::Nist)));
        pon("File", "-- write --", 0, None);
        Editor_addMenu(me, "Meter", 0);
        me.meterIntensityButton = pon("Meter", "Intensity", GuiMenu_RADIO_FIRST, cb!(|me: SoundRecorder, _, _| { me.setInstancePref("meter_which", kSoundRecorder_meter::INTENSITY); updateMenus(me); Ok(()) }));
        me.meterCentreOfGravityVersusIntensityButton = pon("Meter", "Centre of gravity ~ intensity", GuiMenu_RADIO_NEXT, cb!(|me: SoundRecorder, _, _| { me.setInstancePref("meter_which", kSoundRecorder_meter::CENTRE_OF_GRAVITY_VERSUS_INTENSITY); updateMenus(me); Ok(()) }));
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "SoundRecorder help", '?' as u32, cb!(|_: SoundRecorder, _, _| { Melder_help("SoundRecorder"); Ok(()) }));
    }
}
