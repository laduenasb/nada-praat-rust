// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/RunnerMFC.h y foned/RunnerMFC.cpp: la ventana en que se hacen los experimentos de escucha. También ExperimentMFC_start y los sonidos de
//! fon/ExperimentMFC.cpp, que solo hacen falta aquí. Los textos de C++ que faltan (nullptr) son aquí vacíos.
//! Copyright (C) 2001-2025 Paul Boersma (RunnerMFC.cpp), 2001-2011,2012,2015-2018,2022,2023 Paul Boersma (RunnerMFC.h), 2001-2009,2011-2013,2015-2024 Paul Boersma (ExperimentMFC.cpp).
use crate::*;
use praat_melder::Context;
use praat_numeros::numrandom::NUMrandomInteger;
use praat_objetos::clases::{ExperimentMFC, Sound, SoundMFC};
use praat_objetos::enums::kExperiment_randomize as Orden_de_estimulos;
use praat_ordenes::fon::{Sound_create, Sounds_append};

editor! { structRunnerMFC as RunnerMFC : structEditor => structEditor, structDataGui ; {
    experiment: Yo<ExperimentMFC> = Yo::NULO,
    d_drawingArea: GuiDrawingArea = nulo(),
    experiments: Vec<Obj> = vec![],
    iexperiment: usize = 0,
    graphics: GraphicsScreen = nulo(),
    numberOfReplays: i64 = 0,
    blanked: bool = false,
} }

/********** fon/ExperimentMFC.cpp **********/
fn s(x: &Option<String>) -> &str { x.as_deref().unwrap_or("") }
fn readSound(me: &mut ExperimentMFC, fileNameHead: &str, fileNameTail: &str, medialSilenceDuration: f64, name: &str) -> R<Box<Sound>> {
    let mut sound: Option<Sound> = None;
    // The separate files should be concatenated.
    for fileName in name.replace('/', "\\").split(',') {
        let pathName = cat!(fileNameHead, fileName, fileNameTail);
        let file = if me.rootDirectory.as_os_str().is_empty() { std::path::PathBuf::from(pathName) } else { me.rootDirectory.join(pathName) };
        let ruta = file.to_string_lossy().into_owned();
        let datos = std::fs::read(&file).or_else(|_| throw(cat!("Cannot open file ", MelderFile_messageName(&file), ".")))?;
        let substimulus = en_el_interprete(Yo::NULO, None, |p| praat_ordenes::audio::Sound_readFromSoundFile(p, &ruta, &datos))?;
        let que = |q: &str| cat!("The sound in file ", MelderFile_messageName(&file), " has a different ", q, " than some other sound.");
        if me.numberOfChannels == 0 { me.numberOfChannels = substimulus.ny } else if substimulus.ny != me.numberOfChannels { return throw(que("number of channels")); }
        if me.samplePeriod == 0.0 { me.samplePeriod = substimulus.dx } else if substimulus.dx != me.samplePeriod { return throw(que("sampling frequency")); }
        sound = Some(match sound { Some(s) => Sounds_append(&s, medialSilenceDuration, &substimulus)?, None => substimulus });
    }
    Ok(Box::new(sound.expect("sonido")))
}
/// `stimuli[first..=last]`, desde 1.
fn permuteRandomly(me: &mut ExperimentMFC, first: i64, last: i64) {
    for itrial in first..last { let jtrial = NUMrandomInteger(itrial, last); me.stimuli.swap(itrial as usize - 1, jtrial as usize - 1) }
}
pub fn ExperimentMFC_start(me: &mut ExperimentMFC) -> R<()> {
    let nombre = praat_interprete::ejecucion_objetos::messageName(me);
    empieza(me).map_err(|e| { me.numberOfTrials = 0; me.stimuli.clear(); e }).context(|| cat!(nombre, ": not started."))
}
/// Los sonidos de los estímulos o de las respuestas. Da las muestras de las dos frases portadoras y del más largo.
fn lee_sonidos(me: &mut ExperimentMFC, estimulos: bool) -> R<i64> {
    let (head, tail, medial, n) = if estimulos { (me.stimulusFileNameHead.clone(), me.stimulusFileNameTail.clone(), me.stimulusMedialSilenceDuration, me.numberOfDifferentStimuli) }
        else { (me.responseFileNameHead.clone(), me.responseFileNameTail.clone(), me.responseMedialSilenceDuration, me.numberOfDifferentResponses) };
    let mut total = 0;
    for antes in [true, false] {
        fn portadora(me: &mut ExperimentMFC, estimulos: bool, antes: bool) -> &mut SoundMFC { match (estimulos, antes) { (true, true) => &mut me.stimulusCarrierBefore, (true, _) => &mut me.stimulusCarrierAfter, (_, true) => &mut me.responseCarrierBefore, _ => &mut me.responseCarrierAfter } }
        let name = s(&portadora(me, estimulos, antes).name).to_string();
        if name.is_empty() { continue; }
        let x = readSound(me, s(&head), s(&tail), medial, &name)?;
        total += x.nx;
        portadora(me, estimulos, antes).sound = Some(x);
    }
    let mut mayor = 0;
    for i in 0..n as usize {
        let name = s(if estimulos { &me.stimulus[i].name } else { &me.response[i].name }).to_string();
        let x = readSound(me, s(&head), s(&tail), medial, &name)?;
        mayor = mayor.max(x.nx);
        if estimulos { me.stimulus[i].sound = Some(x) } else { me.response[i].sound = Some(x) }
    }
    Ok(total + mayor)
}
fn empieza(me: &mut ExperimentMFC) -> R<()> {
    me.trial = 0;
    me.playBuffer = None;
    me.pausing = false;
    me.numberOfTrials = me.numberOfDifferentStimuli * me.numberOfReplicationsPerStimulus;
    let n = me.numberOfTrials.max(0) as usize;
    (me.stimuli, me.responses, me.goodnesses, me.reactionTimes) = (vec![0; n], vec![0; n], vec![0.0; n], vec![0.0; n]);
    me.startingTime = f64::NAN; // not zero, in order that reaction times are never the duration that the computer has been running
    // Read all the sounds. They must all have the same sampling frequency and number of channels.
    (me.samplePeriod, me.numberOfChannels) = (0.0, 0);
    let deEstimulos = if me.stimuliAreSounds { lee_sonidos(me, true)? } else { 0 };
    let deRespuestas = if me.responsesAreSounds { lee_sonidos(me, false)? } else { 0 };
    // Create the play buffer.
    let muestras = |inicial: f64, final_: f64, sonidos: i64| -> R<i64> { Ok(Melder_iround(inicial / me.samplePeriod)? + Melder_iround(final_ / me.samplePeriod)? + sonidos + 2) };
    let maximumPlaySamples = muestras(me.stimulusInitialSilenceDuration, me.stimulusFinalSilenceDuration, deEstimulos)?.max(muestras(me.responseInitialSilenceDuration, me.responseFinalSilenceDuration, deRespuestas)?);
    me.playBuffer = Some(Box::new(Sound_create(me.numberOfChannels, 0.0, maximumPlaySamples as f64 * me.samplePeriod, maximumPlaySamples, me.samplePeriod, 0.5 * me.samplePeriod)?));
    // Determine the order in which the stimuli will be presented to the subject.
    let k = me.numberOfDifferentStimuli;
    match me.randomize {
        Orden_de_estimulos::CYCLIC_NON_RANDOM | Orden_de_estimulos::PERMUTE_ALL => {
            for itrial in 0..n { me.stimuli[itrial] = itrial as i64 % k + 1 }
            if me.randomize == Orden_de_estimulos::PERMUTE_ALL { permuteRandomly(me, 1, n as i64) }
        }
        Orden_de_estimulos::PERMUTE_BALANCED | Orden_de_estimulos::PERMUTE_BALANCED_NO_DOUBLETS => for ireplica in 0..me.numberOfReplicationsPerStimulus {
            let offset = ireplica * k;
            for istim in 1..=k { me.stimuli[(offset + istim) as usize - 1] = istim }
            loop {
                permuteRandomly(me, offset + 1, offset + k);
                if !(me.randomize == Orden_de_estimulos::PERMUTE_BALANCED_NO_DOUBLETS && ireplica != 0 && me.stimuli[offset as usize] == me.stimuli[offset as usize - 1] && k > 1) { break; }
            }
        },
        Orden_de_estimulos::WITH_REPLACEMENT => for itrial in 0..n { me.stimuli[itrial] = NUMrandomInteger(1, k) },
        _ => (),
    }
    Ok(())
}
fn playSound(mut me: Yo<ExperimentMFC>, trozos: [Option<&Sound>; 3], initialSilenceDuration: f64, finalSilenceDuration: f64) -> R<()> {
    let yo = me;
    let periodo = me.samplePeriod;
    let Some(b) = me.playBuffer.as_mut() else { return Ok(()) };
    let pon = |b: &mut Sound, desde: i64, cuantas: i64, x: Option<&Sound>| for ichan in 1..=b.ny { for i in 1..=cuantas { b.z[(ichan as usize, (desde + i) as usize)] = x.map_or(0.0, |x| x.z[(ichan as usize, i as usize)]) } };
    let mut numberOfSamplesWritten = Melder_iround(initialSilenceDuration / periodo)?;
    pon(b, 0, numberOfSamplesWritten, None);
    for x in trozos.into_iter().flatten() { pon(b, numberOfSamplesWritten, x.nx, Some(x)); numberOfSamplesWritten += x.nx }
    let finalSilenceSamples = Melder_iround(finalSilenceDuration / periodo)?;
    pon(b, numberOfSamplesWritten, finalSilenceSamples, None);
    numberOfSamplesWritten += finalSilenceSamples;
    if yo.stimuliAreSounds && !yo.blankWhilePlaying { me.startingTime = Melder_clock() }
    Sound_playPart(me.playBuffer.as_ref().unwrap(), 0.0, numberOfSamplesWritten as f64 * periodo, None);
    if yo.stimuliAreSounds && yo.blankWhilePlaying { me.startingTime = Melder_clock() }
    Ok(())
}
pub fn ExperimentMFC_playStimulus(me: Yo<ExperimentMFC>, istim: i64) -> R<()> {
    let yo = &*Yo::de(&mut *{ me });
    playSound(me, [yo.stimulusCarrierBefore.sound.as_deref(), yo.stimulus[istim as usize - 1].sound.as_deref(), yo.stimulusCarrierAfter.sound.as_deref()], yo.stimulusInitialSilenceDuration, yo.stimulusFinalSilenceDuration)
}
pub fn ExperimentMFC_playResponse(me: Yo<ExperimentMFC>, iresp: i64) -> R<()> {
    let yo = &*Yo::de(&mut *{ me });
    playSound(me, [yo.responseCarrierBefore.sound.as_deref(), yo.response[iresp as usize - 1].sound.as_deref(), yo.responseCarrierAfter.sound.as_deref()], yo.responseInitialSilenceDuration, yo.responseFinalSilenceDuration)
}

/********** RunnerMFC **********/
fn RunnerMFC_startExperiment(mut me: RunnerMFC) -> R<()> {
    me.experiment = Daata::de_obj(&me.experiments[me.iexperiment - 1]).como();
    let mut e = me.experiment;
    ExperimentMFC_start(&mut e)?;
    let nombre = e.thing().name.clone().unwrap_or_default();
    Thing_setName(me, &nombre);
    cambiado(me);
    Ok(())
}
fn cambiado(me: RunnerMFC) { Editor_broadcastDataChanged(me); Graphics_updateWs(me.graphics) }
type Caja = [f64; 4];
fn dentro(x: f64, y: f64, c: Caja) -> bool { x > c[0] && x < c[1] && y > c[2] && y < c[3] }
fn ok(e: &ExperimentMFC) -> Caja { [e.ok_left, e.ok_right, e.ok_bottom, e.ok_top] }
fn oops(e: &ExperimentMFC) -> Caja { [e.oops_left, e.oops_right, e.oops_bottom, e.oops_top] }
fn replay(e: &ExperimentMFC) -> Caja { [e.replay_left, e.replay_right, e.replay_bottom, e.replay_top] }
fn actual(e: &ExperimentMFC) -> usize { e.trial as usize - 1 }
/// Se ha contestado, y también la calidad si se pide.
fn contestado(e: &ExperimentMFC) -> bool { e.responses[actual(e)] != 0 && (e.numberOfGoodnessCategories == 0 || e.goodnesses[actual(e)] != 0.0) }

fn drawControlButton(g: GraphicsScreen, c: Caja, visibleText: &str) {
    Graphics_setColour(g, Melder_MAROON);
    Graphics_setLineWidth(g, 3.0);
    Graphics_fillRectangle(g, c[0], c[1], c[2], c[3]);
    Graphics_setColour(g, Melder_YELLOW);
    Graphics_rectangle(g, c[0], c[1], c[2], c[3]);
    Graphics_text(g, 0.5 * (c[0] + c[1]), 0.5 * (c[2] + c[3]), visibleText);
}
fn drawNow(me: RunnerMFC) {
    let g = me.graphics;
    if g.nulo() || me.experiment.nulo() { return; }
    let e = &*me.experiment;
    Graphics_setGrey(g, 0.8);
    Graphics_fillRectangle(g, 0.0, 1.0, 0.0, 1.0);
    Graphics_setGrey(g, 0.0);
    if me.blanked { return; }
    let cartel = |t: &Option<String>| { Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_HALF); Graphics_setFontSize(g, 24.0); Graphics_text(g, 0.5, 0.5, s(t)) };
    let boton_oops = || if e.oops_right > e.oops_left && e.trial > 1 { drawControlButton(g, oops(e), s(&e.oops_label)) };
    if e.trial == 0 { return cartel(&e.startText); }
    if e.pausing { cartel(&e.pauseText); return boton_oops(); }
    if e.trial > e.numberOfTrials { cartel(&e.endText); return boton_oops(); }
    let t = actual(e);
    // El texto del estímulo puede cambiar el de la página y el de cada respuesta: «página|respuesta|respuesta…».
    let mut resto = s(&e.stimulus[e.stimuli[t] as usize - 1].visibleText);
    Graphics_setFont(g, kGraphics_font_TIMES);
    Graphics_setFontSize(g, 10.0);
    Graphics_setColour(g, Melder_BLACK);
    Graphics_setTextAlignment(g, Graphics_LEFT, Graphics_TOP);
    Graphics_text(g, 0.0, 1.0, &cat!(e.trial, " / ", e.numberOfTrials));
    Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_TOP);
    Graphics_setFontSize(g, 24.0);
    // The run text.
    let (deLaPagina, b) = resto.split_once('|').unwrap_or((resto, ""));
    resto = b;
    Graphics_text(g, 0.5, 1.0, if deLaPagina.is_empty() { s(&e.runText) } else { deLaPagina });
    Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_HALF);
    let caja = |c: Caja, colour, label: &str, fontSize: i16| {
        Graphics_setColour(g, colour);
        Graphics_setLineWidth(g, 3.0);
        Graphics_fillRectangle(g, c[0], c[1], c[2], c[3]);
        Graphics_setColour(g, Melder_MAROON);
        Graphics_rectangle(g, c[0], c[1], c[2], c[3]);
        Graphics_setFontSize(g, if fontSize != 0 { fontSize as f64 } else { 24.0 });
        Graphics_text(g, 0.5 * (c[0] + c[1]), 0.5 * (c[2] + c[3]), label);
    };
    for (i, r) in e.response.iter().enumerate().take(e.numberOfDifferentResponses as usize) {
        // Lo vacío entre dos barras deja la respuesta sin texto; cuando no queda nada, vale el suyo.
        let textToDraw = if resto.is_empty() { s(&r.label) } else { let (a, b) = resto.split_once('|').unwrap_or((resto, "")); resto = b; a };
        if let Some(f) = textToDraw.strip_prefix("\\FI") {
            Graphics_imageFromFile(g, &e.rootDirectory.join(f).to_string_lossy(), r.left, r.right, r.bottom, r.top)
        } else {
            let colour = if s(&r.name).is_empty() { Melder_SILVER } else if e.responses[t] == i as i64 + 1 { Melder_RED } else if e.ok_right > e.ok_left || e.responses[t] == 0 { Melder_YELLOW } else { Melder_SILVER };
            caja([r.left, r.right, r.bottom, r.top], colour, textToDraw, r.fontSize)
        }
        Graphics_setFontSize(g, 24.0)
    }
    for (i, r) in e.goodness.iter().enumerate().take(e.numberOfGoodnessCategories as usize) {
        caja([r.left, r.right, r.bottom, r.top], if e.responses[t] == 0 { Melder_SILVER } else if e.goodnesses[t] == i as f64 + 1.0 { Melder_RED } else { Melder_YELLOW }, s(&r.label), r.fontSize);
        Graphics_setFontSize(g, 24.0)
    }
    if e.replay_right > e.replay_left && me.numberOfReplays < e.maximumNumberOfReplays { drawControlButton(g, replay(e), s(&e.replay_label)) }
    if e.ok_right > e.ok_left && contestado(e) { drawControlButton(g, ok(e), s(&e.ok_label)) }
    boton_oops()
}
/// Toca el estímulo de esta prueba, con la ventana vacía si así se pide.
fn estimulo(mut me: RunnerMFC) -> R<()> {
    let e = me.experiment;
    Editor_broadcastDataChanged(me);
    if e.blankWhilePlaying {
        me.blanked = true;
        Graphics_updateWs(me.graphics);
        GuiShell_drain(me.windowForm, true, true)
    }
    if e.stimuliAreSounds { ExperimentMFC_playStimulus(e, e.stimuli[actual(&e)])? }
    Ok(())
}
fn ensena(mut me: RunnerMFC) { me.blanked = false; Graphics_updateWs(me.graphics) }
fn do_ok(mut me: RunnerMFC) -> R<()> {
    let mut e = me.experiment;
    me.numberOfReplays = 0;
    if e.trial == e.numberOfTrials { e.trial += 1; cambiado(me) }
    else if e.breakAfterEvery != 0 && e.trial % e.breakAfterEvery == 0 { e.pausing = true; cambiado(me) }
    else { e.trial += 1; estimulo(me)?; ensena(me) }
    Ok(())
}
fn do_oops(mut me: RunnerMFC) -> R<()> {
    let mut e = me.experiment;
    let mut borra = |e: &mut ExperimentMFC| { let t = actual(e); e.responses[t] = 0; e.goodnesses[t] = 0.0 };
    if e.trial <= e.numberOfTrials { borra(&mut e) }
    e.trial -= 1;
    borra(&mut e);
    e.pausing = false;
    me.numberOfReplays = 0;
    estimulo(me)?;
    ensena(me);
    Ok(())
}
fn do_replay(mut me: RunnerMFC) -> R<()> { me.numberOfReplays += 1; estimulo(me)?; ensena(me); Ok(()) }
fn reaccion(mut e: Yo<ExperimentMFC>) { let t = actual(&e); e.reactionTimes[t] = Melder_clock() - e.startingTime }
/// Se ha elegido la respuesta `iresponse`, desde 1.
fn responde(me: RunnerMFC, iresponse: usize) -> R<()> {
    let mut e = me.experiment;
    let t = actual(&e);
    e.responses[t] = iresponse as i64;
    reaccion(e);
    if !e.blankWhilePlaying { let d = e.stimulusInitialSilenceDuration; e.reactionTimes[t] -= d }
    if e.responsesAreSounds { ExperimentMFC_playResponse(e, iresponse as i64)? }
    if e.ok_right <= e.ok_left && e.numberOfGoodnessCategories == 0 { do_ok(me) } else { cambiado(me); Ok(()) }
}
/// Una respuesta y su calidad, con el ratón o con el teclado. `da(i)` y `de_calidad(i)`: si toca esa.
fn contesta(me: RunnerMFC, da: impl Fn(&ExperimentMFC, usize) -> bool, de_calidad: impl Fn(&ExperimentMFC, usize) -> bool) -> R<()> {
    let mut e = me.experiment;
    let n = |e: &ExperimentMFC| e.numberOfGoodnessCategories as usize;
    if e.responses[actual(&e)] == 0 || e.ok_right > e.ok_left {
        for i in 0..e.numberOfDifferentResponses as usize { if e.trial <= e.numberOfTrials && da(&e, i) { responde(me, i + 1)? } }
        // Tras la última respuesta C++ lee fuera de la lista; ahí ya no hay prueba.
        if e.trial <= e.numberOfTrials && e.responses[actual(&e)] != 0 && e.ok_right > e.ok_left {
            for i in 0..n(&e) { if de_calidad(&e, i) { let t = actual(&e); e.goodnesses[t] = i as f64 + 1.0; cambiado(me) } }
        }
    } else {
        for i in 0..n(&e) { if e.trial <= e.numberOfTrials && de_calidad(&e, i) { let t = actual(&e); e.goodnesses[t] = i as f64 + 1.0; do_ok(me)? } }
    }
    Ok(())
}
fn gui_drawingarea_cb_mouse(mut me: RunnerMFC, event: &GuiDrawingArea_MouseEvent) -> R<()> {
    if me.graphics.nulo() || me.experiment.nulo() || !event.isClick() { return Ok(()); }
    let (x, y) = Graphics_DCtoWC(me.graphics, event.x as i64, event.y as i64);
    let mut e = me.experiment;
    if e.trial == 0 { // the first click of the experiment
        e.trial += 1;
        if e.stimuliAreSounds && e.numberOfTrials < 1 {
            Editor_broadcastDataChanged(me);
            Melder_flushError(&MelderError("There are zero trials in this experiment.".into()), "");
            forget(me);
            return Ok(());
        }
        estimulo(me)?;
        if e.responsesAreSounds { e.startingTime = Melder_clock() }
        ensena(me)
    } else if e.pausing { // a click to leave the break
        if dentro(x, y, oops(&e)) && e.trial > 1 { return do_oops(me); }
        e.pausing = false;
        e.trial += 1;
        estimulo(me)?;
        if e.responsesAreSounds { e.startingTime = Melder_clock() }
        ensena(me)
    } else if e.trial <= e.numberOfTrials {
        if dentro(x, y, ok(&e)) && contestado(&e) { if e.responsesAreSounds { reaccion(e) } return do_ok(me); }
        if dentro(x, y, replay(&e)) && me.numberOfReplays < e.maximumNumberOfReplays { return do_replay(me); }
        if dentro(x, y, oops(&e)) { return if e.trial > 1 { do_oops(me) } else { Ok(()) }; }
        return contesta(me, |e, i| { let r = &e.response[i]; dentro(x, y, [r.left, r.right, r.bottom, r.top]) && !s(&r.name).is_empty() }, |e, i| { let r = &e.goodness[i]; dentro(x, y, [r.left, r.right, r.bottom, r.top]) });
    } else {
        if dentro(x, y, oops(&e)) { return do_oops(me); }
        if me.iexperiment < me.experiments.len() { me.iexperiment += 1; return RunnerMFC_startExperiment(me); }
    }
    Ok(())
}
fn gui_drawingarea_cb_key(me: RunnerMFC, event: &GuiDrawingArea_KeyEvent) -> R<()> {
    if me.graphics.nulo() || me.experiment.nulo() { return Ok(()); }
    let mut e = me.experiment;
    let key = event.key;
    let es = move |k: &Option<String>| k.as_ref().is_some_and(|k| k.chars().next().map_or(0, |c| c as u32) == key);
    if e.trial == 0 || e.pausing { if e.responsesAreSounds { e.startingTime = Melder_clock() } }
    else if e.trial <= e.numberOfTrials {
        if es(&e.ok_key) && contestado(&e) { if e.responsesAreSounds { reaccion(e) } return do_ok(me); }
        if es(&e.replay_key) && me.numberOfReplays < e.maximumNumberOfReplays { return do_replay(me); }
        if es(&e.oops_key) { return if e.trial > 1 { do_oops(me) } else { Ok(()) }; }
        return contesta(me, move |e, i| es(&e.response[i].key), move |e, i| es(&e.goodness[i].key));
    }
    Ok(())
}
fn gui_drawingarea_cb_resize(me: RunnerMFC, width: i32, height: i32) {
    if me.graphics.nulo() { return; }
    Graphics_setWsViewport(me.graphics, 0, width as i64, 0, height as i64);
    Graphics_setWsWindow(me.graphics, 0.0, width as f64, 0.0, height as f64);
    Graphics_setViewport(me.graphics, 0.0, width as f64, 0.0, height as f64);
    Graphics_updateWs(me.graphics)
}
pub fn RunnerMFC_create(title: &str, experiments: Vec<Obj>) -> R<RunnerMFC> {
    let mut me = RunnerMFC::nuevo(Default::default());
    me.classInfo = &cRunnerMFC;
    Editor_init(me, 0, 0, 2000, 2000, title, None).context(|| "Experiment window not created.".into())?;
    me.experiments = experiments;
    me.graphics = Graphics_create_xmdrawingarea(me.d_drawingArea);
    gui_drawingarea_cb_resize(me, GuiControl_getWidth(me.d_drawingArea), GuiControl_getHeight(me.d_drawingArea));
    me.iexperiment = 1;
    if let Err(e) = RunnerMFC_startExperiment(me) { forget(me); return Err(e).context(|| "Experiment window not created.".into()); }
    Ok(me)
}

pub struct claseRunnerMFC; pub const cRunnerMFC: claseRunnerMFC = claseRunnerMFC;
impl Clase for claseRunnerMFC {
    fn nombre(&self) -> &'static str { "RunnerMFC" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v_hasEditMenu(&self, _: DataGui) -> bool { false }
    fn v_scriptable(&self, _: DataGui) -> bool { false }
    fn v1_dataChanged(&self, dg: DataGui, _: Editor) { Graphics_updateWs(dg.como::<structRunnerMFC>().graphics) }
    fn v9_destroy(&self, dg: DataGui) {
        let mut me: RunnerMFC = dg.como();
        if me.graphics.si() { Graphics_destroy(std::mem::replace(&mut me.graphics, nulo())) }
        cEditor.v9_destroy(dg)
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: RunnerMFC = dg.como();
        me.d_drawingArea = GuiDrawingArea_createShown(me.windowForm, 0, 0, Machine_getMenuBarBottom(), 0, Avisos {
            expose: cb(move |_| { drawNow(me); Ok(()) }),
            mouse: cb(move |e: GuiDrawingArea_MouseEvent| gui_drawingarea_cb_mouse(me, &e)),
            key: cb(move |e: GuiDrawingArea_KeyEvent| gui_drawingarea_cb_key(me, &e)),
            resize: cb(move |e: GuiDrawingArea_ResizeEvent| { gui_drawingarea_cb_resize(me, e.width, e.height); Ok(()) }),
            zoom: None,
        }, 0);
    }
}
