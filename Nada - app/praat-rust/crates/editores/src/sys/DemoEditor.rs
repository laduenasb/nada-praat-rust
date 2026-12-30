// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/DemoEditor.h y sys/DemoEditor.cpp: la ventana Demo de los guiones.
//! Copyright (C) 2009-2026 Paul Boersma
use crate::*;
use praat_graficos::Picture;
use praat_melder::Context;
use std::cell::Cell;
use std::rc::Rc;

editor! { structDemoEditor as DemoEditor : structEditor => structEditor, structDataGui ; {
    drawingArea: GuiDrawingArea = nulo(),
    graphics: GraphicsScreen = nulo(),
    /// Fuera de Demo_open y Demo_close, su dibujo; entre ellos, el de Praat Picture, que espera aquí.
    praatPicture: Option<Picture> = None,
    clicked: bool = false, keyPressed: bool = false, shiftKeyPressed: bool = false, commandKeyPressed: bool = false, optionKeyPressed: bool = false,
    x: i64 = 0, y: i64 = 0,
    key: char = '\0',
    waitingForInput: bool = false, peekingInput: bool = false, userWantsToClose: bool = false,
    interpreterReference: Option<Rc<dyn Pausable>> = None,
} }
thread_local! { static theReferenceToTheOnlyDemoEditor: Cell<DemoEditor> = const { Cell::new(Yo::NULO) }; }
pub(crate) fn instala_demo() {
    static DEMO: VentanaDemo = VentanaDemo {
        dibuja: |f| con_demo(f),
        titulo: Demo_windowTitle,
        muestra: || Demo_show().map(|_| ()),
        espera: Demo_waitForInput,
        sondea: Demo_peekInput,
        entrada: Demo_input,
        clic_en: Demo_clickedIn,
        clic: Demo_clicked,
        x: Demo_x,
        y: Demo_y,
        tecla_pulsada: Demo_keyPressed,
        tecla: Demo_key,
        mayusculas: Demo_shiftKeyPressed,
        comando: Demo_commandKeyPressed,
        opcion: Demo_optionKeyPressed,
    };
    pon_ventana_demo(&DEMO);
}
fn la_demo() -> Option<DemoEditor> { let me = theReferenceToTheOnlyDemoEditor.get(); if me.si() { Some(me) } else { None } }
/// El intérprete `es` se va.
pub fn Demo_interpreterGoesAway(es: impl Fn(&Rc<dyn Pausable>) -> bool) { if let Some(mut me) = la_demo() { if me.interpreterReference.as_ref().is_some_and(es) { me.interpreterReference = None } } }
pub fn Demo_hasGraphics(graphics: GraphicsScreen) -> bool { la_demo().is_some_and(|me| me.graphics == graphics) }

fn sigue(mut me: DemoEditor, que: &str) -> R<()> {
    if !me.waitingForInput { return Ok(()); }
    me.waitingForInput = false;
    let (entrada, hecho) = if que == "clicked" { ("your mouse click", "you clicked in the Demo window") } else { ("your key press", "you pressed a key in the Demo window") };
    let Some(i) = me.interpreterReference.take() else { return throw(cat!("The script that was waiting for input (e.g. ", entrada, ") no longer exists.")) };
    i.resumeFromTop().context(|| cat!("This happened after ", hecho, "."))
}
fn gui_drawingarea_cb_expose(me: DemoEditor) { if me.graphics.si() { Graphics_play(me.graphics, me.graphics) } }
fn gui_drawingarea_cb_mouse(mut me: DemoEditor, event: &GuiDrawingArea_MouseEvent) -> R<()> {
    if me.graphics.nulo() || !event.isClick() { return Ok(()); }
    (me.clicked, me.keyPressed) = (true, false);
    (me.x, me.y) = (event.x as i64, event.y as i64);
    me.key = '•'; // UNICODE_BULLET
    (me.shiftKeyPressed, me.commandKeyPressed, me.optionKeyPressed) = (event.shiftKeyPressed, event.commandKeyPressed, event.optionKeyPressed);
    sigue(me, "clicked")
}
fn gui_drawingarea_cb_key(mut me: DemoEditor, event: &GuiDrawingArea_KeyEvent) -> R<()> {
    if me.graphics.nulo() { return Ok(()); }
    (me.clicked, me.keyPressed) = (false, true);
    (me.x, me.y) = (0, 0);
    me.key = char::from_u32(event.key).unwrap_or('\0');
    (me.shiftKeyPressed, me.commandKeyPressed, me.optionKeyPressed) = (event.shiftKeyPressed, event.commandKeyPressed, event.optionKeyPressed);
    sigue(me, "pressed")
}
fn gui_drawingarea_cb_resize(mut me: DemoEditor, width: i32, height: i32) {
    if me.graphics.nulo() { return; }
    Graphics_setWsViewport(me.graphics, 0, width as i64, 0, height as i64);
    Graphics_setWsWindow(me.graphics, 0.0, 100.0, 0.0, 100.0);
    if let Some(p) = &mut me.praatPicture { let _ = medidas(p, width as i64, height as i64); }
    Graphics_updateWs(me.graphics)
}
fn medidas(p: &mut Picture, ancho: i64, alto: i64) -> R<()> {
    p.graphics.Graphics_setWsViewport([0, ancho, 0, alto]);
    p.graphics.Graphics_setWsWindow(0.0, 100.0, 0.0, 100.0)
}
/// El dibujo de la ventana: lo mismo que `graphics` en C++, con la grabación que luego se copia allí.
fn dibujo_nuevo(me: DemoEditor) -> R<Picture> {
    let mut p = Picture::delManual(100.0, 100.0)?; // a 100 puntos por pulgada y con la y hacia abajo, como la ventana
    p.Picture_erase();
    medidas(&mut p, GuiControl_getWidth(me.drawingArea) as i64, GuiControl_getHeight(me.drawingArea) as i64)?;
    let g = &mut p.graphics;
    g.Graphics_setViewport(0.0, 100.0, 0.0, 100.0);
    g.Graphics_setColour([1.0; 3]);
    g.Graphics_setWindow(0.0, 1.0, 0.0, 1.0)?;
    g.Graphics_fillRectangle(0.0, 1.0, 0.0, 1.0);
    g.Graphics_setColour([0.0; 3]);
    p.Picture_setSelection(0.0, 100.0, 0.0, 100.0);
    p.GRAPHICS_NONE__Helvetica();
    p.GRAPHICS_Font_size(10.0);
    Ok(p)
}
fn refleja(mut me: DemoEditor) {
    let Some(p) = me.praatPicture.take() else { return };
    me.graphics.record.clear();
    anade_grabacion(me.graphics, &p.graphics);
    me.praatPicture = Some(p);
    Graphics_play(me.graphics, me.graphics); // C++ dibuja al momento, y deja puesta la última ventana
    Graphics_updateWs(me.graphics)
}
pub fn DemoEditor_init(mut me: DemoEditor) -> R<()> {
    Editor_init(me, 0, 0, 1344, 756, "", None)?; // 70 percent of the standard 1920x1080 screen
    me.graphics = Graphics_create_xmdrawingarea(me.drawingArea);
    Graphics_setWsWindow(me.graphics, 0.0, 100.0, 0.0, 100.0);
    Graphics_setWsViewport(me.graphics, 0, GuiControl_getWidth(me.drawingArea) as i64, 0, GuiControl_getHeight(me.drawingArea) as i64);
    Graphics_startRecording(me.graphics);
    me.praatPicture = Some(dibujo_nuevo(me)?);
    refleja(me);
    Ok(())
}
pub fn DemoEditor_create() -> R<DemoEditor> {
    let mut me = DemoEditor::nuevo(Default::default());
    me.classInfo = &cDemoEditor;
    DemoEditor_init(me).context(|| "Demo window not created.".into())?;
    Ok(me)
}
/// MelderColour_name
pub(crate) fn MelderColour_name(c: [f64; 3]) -> String {
    COLORES.iter().find(|n| n.1 == c && n.0 != "Pink").map_or_else(|| cat!("{", Melder_fixed(c[0], 6), ",", Melder_fixed(c[1], 6), ",", Melder_fixed(c[2], 6), "}"), |n| n.0.to_lowercase())
}
/// theCurrentPraatPicture pasa de una ventana a la otra.
fn cambia(mut me: DemoEditor) { if let Some(d) = &mut me.praatPicture { programa().con_dibujo(&mut |p| std::mem::swap(p, d)) } }
/// autoDemoOpen: con `f`, lo que se dibuje va a la ventana Demo.
pub fn con_demo<T>(f: impl FnOnce() -> R<T>) -> R<T> {
    if la_demo().is_none() { let me = DemoEditor_create()?; theReferenceToTheOnlyDemoEditor.set(me) }
    let me = theReferenceToTheOnlyDemoEditor.get();
    cambia(me);
    let r = f();
    if let Some(me) = la_demo() { cambia(me); refleja(me) }
    r
}
pub fn Demo_windowTitle(title: &str) -> R<()> { con_demo(|| { Thing_setName(theReferenceToTheOnlyDemoEditor.get(), title); Ok(()) }) }
pub fn Demo_show() -> R<i32> {
    let Some(me) = la_demo() else { return Ok(0) };
    con_demo(|| Ok(()))?;
    GuiThing_show(me.windowForm);
    Graphics_updateWs(me.graphics);
    GuiShell_drain(me.windowForm, true, false);
    Ok(1)
}
pub fn Demo_timer(_duration: f64) {} // solo hace algo en Mac
pub fn Demo_waitForInput(interpreter: &Rc<dyn Pausable>) -> R<()> {
    if interpreter.isInSecondPass() { interpreter.pon_isInSecondPass(false); return Ok(()); }
    let Some(mut me) = la_demo() else { return throw("Cannot do demoWaitForInput() if the Demo window isn’t visible.") };
    (me.clicked, me.keyPressed, me.waitingForInput) = (false, false, true);
    interpreter.haltAll();
    me.interpreterReference = Some(interpreter.clone());
    Ok(())
}
pub fn Demo_peekInput(interpreter: &Rc<dyn Pausable>) -> R<()> {
    let Some(mut me) = la_demo() else { return Ok(()) };
    (me.clicked, me.keyPressed) = (false, false);
    (me.x, me.y, me.key) = (0, 0, '\0');
    (me.shiftKeyPressed, me.commandKeyPressed, me.optionKeyPressed) = (false, false, false);
    let sondeaba = std::mem::replace(&mut me.peekingInput, true);
    atiende_lo_pendiente();
    let Some(mut me) = la_demo() else { return Ok(()) };
    me.peekingInput = sondeaba;
    if me.userWantsToClose {
        interpreter.Interpreter_stop();
        if let Some(i) = me.interpreterReference.take() { i.Interpreter_stop() }
        cEditor.v_goAway(me.into());
        return throw("You interrupted the script.");
    }
    Ok(())
}
fn atiende_lo_pendiente() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{PeekMessageW, MSG, PM_REMOVE};
    let mut m: MSG = unsafe { std::mem::zeroed() };
    while unsafe { PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 { XtDispatchEvent(&m) }
}
pub fn Demo_clicked() -> bool { la_demo().is_some_and(|me| me.clicked) }
fn Demo_xy() -> Option<(f64, f64)> {
    let me = la_demo()?;
    let mut g = me.graphics;
    let grababa = std::mem::replace(&mut g.recording, false);
    Graphics_setInner(g);
    let p = Graphics_DCtoWC(g, me.x, me.y);
    Graphics_unsetInner(g);
    g.recording = grababa;
    Some(p)
}
pub fn Demo_x() -> f64 { Demo_xy().map_or(f64::NAN, |p| p.0) }
pub fn Demo_y() -> f64 { Demo_xy().map_or(f64::NAN, |p| p.1) }
pub fn Demo_keyPressed() -> bool { la_demo().is_some_and(|me| me.keyPressed) }
pub fn Demo_key() -> char { la_demo().map_or('\0', |me| me.key) }
pub fn Demo_shiftKeyPressed() -> bool { la_demo().is_some_and(|me| me.shiftKeyPressed) }
pub fn Demo_commandKeyPressed() -> bool { la_demo().is_some_and(|me| me.commandKeyPressed) }
pub fn Demo_optionKeyPressed() -> bool { la_demo().is_some_and(|me| me.optionKeyPressed) }
/// Como str32chr, encuentra también el nulo del final: sin tecla da verdadero.
pub fn Demo_input(keys: &str) -> bool { la_demo().is_some_and(|me| me.key == '\0' || keys.contains(me.key)) }
pub fn Demo_clickedIn(left: f64, right: f64, bottom: f64, top: f64) -> bool {
    if !Demo_clicked() { return false; }
    let (x, y) = (Demo_x(), Demo_y());
    x >= left && x < right && y >= bottom && y < top
}

pub struct claseDemoEditor; pub const cDemoEditor: claseDemoEditor = claseDemoEditor;
impl Clase for claseDemoEditor {
    fn nombre(&self) -> &'static str { "DemoEditor" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v_hasMenuBar(&self, _: DataGui) -> bool { false }
    fn v_canFullScreen(&self, _: DataGui) -> bool { true }
    fn v_scriptable(&self, _: DataGui) -> bool { false }
    fn v9_destroy(&self, dg: DataGui) {
        let mut me: DemoEditor = dg.como();
        if me.graphics.si() { Graphics_destroy(std::mem::replace(&mut me.graphics, nulo())) }
        theReferenceToTheOnlyDemoEditor.set(Yo::NULO);
        cEditor.v9_destroy(dg)
    }
    fn v1_info(&self, dg: DataGui) {
        let me: DemoEditor = dg.como();
        cEditor.v1_info(dg);
        let Some(p) = &me.praatPicture else { return };
        let a = p.ajustes();
        MelderInfo_writeLine(&cat!("Colour: ", &MelderColour_name(a.colour)));
        MelderInfo_writeLine(&cat!("Font: ", ["Helvetica", "Times", "Courier", "Palatino"][a.font as usize]));
        MelderInfo_writeLine(&cat!("Font size: ", a.fontSize));
    }
    fn v_goAway(&self, dg: DataGui) {
        let mut me: DemoEditor = dg.como();
        if me.peekingInput { me.userWantsToClose = true; return; }
        if me.waitingForInput { if let Some(i) = &me.interpreterReference { i.Interpreter_stop() } }
        cEditor.v_goAway(dg)
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: DemoEditor = dg.como();
        me.drawingArea = GuiDrawingArea_createShown(me.windowForm, 0, 0, 0, 0, Avisos {
            expose: cb(move |_| { gui_drawingarea_cb_expose(me); Ok(()) }),
            mouse: cb(move |e: GuiDrawingArea_MouseEvent| gui_drawingarea_cb_mouse(me, &e)),
            key: cb(move |e: GuiDrawingArea_KeyEvent| gui_drawingarea_cb_key(me, &e)),
            resize: cb(move |e: GuiDrawingArea_ResizeEvent| { gui_drawingarea_cb_resize(me, e.width, e.height); Ok(()) }),
            zoom: None,
        }, 0);
    }
}
