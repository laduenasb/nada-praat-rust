// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Gui_messages.cpp y el reparto de mensajes de melder/melder_error.cpp. Copyright (C) 1992-2018,2020-2026 Paul Boersma, 2008 Stefan de Konink, 2010 Franz Brausse, 2013 Tom Naughton.
//! theMessageFund, 100 000 bytes que C libera si falta memoria para poder avisar, no está: Rust aborta al quedarse sin memoria.
#[path = "Gui_messages_minimizador.rs"]
mod monitor_minimizador;

use crate::*;
use std::cell::{Cell, RefCell};
use std::io::Write;
use std::rc::Rc;
use windows_sys::Win32::{Graphics::Gdi::GdiFlush, UI::Input::KeyboardAndMouse::VK_ESCAPE, UI::WindowsAndMessaging::*};

type Cuadro = Rc<dyn Fn(&str, &str, u32)>;
type Procs = Rc<dyn Fn(&str)>;
#[derive(Default, Clone, Copy)]
struct Progreso { lastTime: f64, dia: GuiDialog, scale: GuiProgressBar, label1: GuiLabel, label2: GuiLabel, cancelButton: GuiButton, drawingArea: GuiDrawingArea, graphics: GraphicsScreen }
thread_local! {
    static topShell: Cell<GuiWindow> = const { Cell::new(nulo()) };
    static ERROR: RefCell<Option<Procs>> = const { RefCell::new(None) };
    static AVISO: RefCell<Option<Procs>> = const { RefCell::new(None) };
    static CUADRO: RefCell<Option<Cuadro>> = const { RefCell::new(None) };
    static PROGRESO: Cell<Progreso> = Cell::default();
    static MONITOR: Cell<Progreso> = Cell::default();
}
fn casual(s: &str) { let _ = writeln!(std::io::stderr(), "{s}"); }
/// MessageBox. `pon_cuadro` lo cambia por otra cosa: en las pruebas no debe abrirse ninguno.
fn MessageBox(message: &str, title: &str, flags: u32) {
    match CUADRO.with(|c| c.borrow().clone()) {
        Some(f) => f(message, title, flags),
        None => unsafe { MessageBoxW(std::ptr::null_mut(), w(message).as_ptr(), w(title).as_ptr(), flags); },
    }
}
pub fn pon_cuadro(f: impl Fn(&str, &str, u32) + 'static) { CUADRO.with(|c| *c.borrow_mut() = Some(Rc::new(f))) }

/// Melder_flushError: el error y, si no está vacía, una línea más. Antes de Gui_injectMessageProcs sale por stderr.
pub fn Melder_flushError(e: &MelderError, linea: &str) {
    let mut s = e.0.clone();
    if !s.ends_with('\n') { s.push('\n') }
    if !linea.is_empty() { s += linea; s.push('\n') }
    match ERROR.with(|x| x.borrow().clone()) { Some(f) => f(&s), None => casual(&s) }
}
pub fn Melder_warning(message: &str) { match AVISO.with(|x| x.borrow().clone()) { Some(f) => f(message), None => casual(message) } }

/// Mientras se trabaja solo se atienden Escape, el botón y los mensajes que no son de teclado ni ratón.
fn waitWhileProgress(progress: f64, message: &str, p: Progreso) -> bool {
    unsafe {
        let mut event: MSG = std::mem::zeroed();
        while PeekMessageW(&mut event, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
            if event.message == WM_KEYDOWN {
                if event.wParam as u16 == VK_ESCAPE { XtUnmanageChild(p.dia.d_widget); return false; }
            } else if event.message == WM_LBUTTONDOWN {
                if widget_de(event.hwnd) == p.cancelButton.d_widget { XtUnmanageChild(p.dia.d_widget); return false; }
            } else if event.message != WM_SYSKEYDOWN { DispatchMessageW(&event); }
        }
    }
    if progress >= 1.0 { GuiThing_hide(p.dia) } else {
        GuiThing_show(p.dia); // TODO: prevent raising to the front
        let (a, b) = message.split_once('\n').unwrap_or((message, ""));
        GuiLabel_setText(p.label1, a);
        GuiLabel_setText(p.label2, b);
        GuiProgressBar_setValue(p.scale, if progress <= 0.0 { 0.0 } else { progress });
        unsafe { GdiFlush(); }
    }
    true
}
fn _Melder_dia_init(hasMonitor: bool) -> Progreso {
    let dia = GuiDialog_create(topShell.get(), 200, 100, 500, if hasMonitor { 530 } else { 200 }, "Work in progress", None, GuiDialog_Modality::MODELESS);
    Progreso {
        dia,
        label1: GuiLabel_createShown(dia, 3, 503, 0, Gui_LABEL_HEIGHT, "label1", 0),
        label2: GuiLabel_createShown(dia, 3, 503, 30, 30 + Gui_LABEL_HEIGHT, "label2", 0),
        scale: GuiProgressBar_createShown(dia, 3, -3, 70, 110, 0),
        // Sin función: sería un botón de cuadro que espera, y aquí no espera nadie. Lo atiende waitWhileProgress.
        cancelButton: GuiButton_createShown(dia, 0, 500, 170, 170 + Gui_PUSHBUTTON_HEIGHT, "Interrupt", None, 0),
        ..Default::default()
    }
}
fn toca(progress: f64, lastTime: f64) -> bool { progress <= 0.0 || progress >= 1.0 || Melder_clock() - lastTime > 0.25 } // this time step must be much longer than the null-event waiting time
/// Se cancela con error: «Interrupted!».
pub fn gui_progress(progress: f64, message: &str) -> R<()> {
    let mut p = PROGRESO.get();
    if toca(progress, p.lastTime) {
        let now = Melder_clock();
        if p.dia.nulo() { p = Progreso { lastTime: p.lastTime, .._Melder_dia_init(false) }; PROGRESO.set(p) }
        if !waitWhileProgress(progress, message, p) { return throw("Interrupted!"); }
        PROGRESO.set(Progreso { lastTime: now, ..p });
    }
    Ok(())
}
/// Como el anterior, con un dibujo debajo. Devuelve el dibujo solo cuando `progress` es 0.
pub fn gui_monitor(progress: f64, message: &str) -> R<GraphicsScreen> {
    let mut p = MONITOR.get();
    if toca(progress, p.lastTime) {
        let now = Melder_clock();
        if p.dia.nulo() {
            p = Progreso { lastTime: p.lastTime, .._Melder_dia_init(true) };
            p.drawingArea = GuiDrawingArea_createShown(p.dia, 0, 500, 230, 530, Avisos { expose: cb(|_| { let g = MONITOR.get().graphics; if g.si() { Graphics_play(g, g) } Ok(()) }), ..Default::default() }, 0);
            GuiThing_show(p.dia);
            p.graphics = Graphics_create_xmdrawingarea(p.drawingArea);
            MONITOR.set(p);
        }
        if progress <= 0.0 && p.graphics.si() {
            Graphics_clearRecording(p.graphics);
            Graphics_startRecording(p.graphics);
            Graphics_clearWs(p.graphics);
        }
        if !waitWhileProgress(progress, message, p) { return throw("Interrupted!"); }
        MONITOR.set(Progreso { lastTime: now, ..p });
        if progress == 0.0 { return Ok(p.graphics); }
    }
    Ok(nulo())
}
pub fn gui_crash(message: &str) {
    casual(&format!("PRAAT CRASH MESSAGE:\n{message}\n(END OF PRAAT CRASH MESSAGE)"));
    MessageBox(message, "Crashing bug", MB_OK | MB_TOPMOST | MB_ICONSTOP);
}
pub fn gui_error(message: &str) {
    casual(&format!("PRAAT ERROR MESSAGE:\n{message}(END OF PRAAT ERROR MESSAGE)"));
    MessageBox(message, "Message", MB_OK | MB_TOPMOST | MB_ICONWARNING);
}
pub fn gui_warning(message: &str) {
    casual(&format!("PRAAT WARNING MESSAGE:\n{message}\n(END OF PRAAT WARNING MESSAGE)"));
    MessageBox(message, "Warning", MB_OK | MB_TOPMOST | MB_ICONINFORMATION);
}
/// Quién pide permiso: `interpreter -> scriptReference` o `notebookReference`, con su ruta.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Peticionario<'a> { Script(&'a str), Notebook(&'a str), SinTitulo }
/// Los textos del cuadro: cuatro párrafos y tres botones.
pub fn textos_de_permiso(quien: Peticionario, action: &str) -> (Vec<String>, [&'static str; 3]) {
    use Peticionario::*;
    let mut paragraphs: Vec<String> = match quien {
        Script(s) => vec!["The script".into(), format!("“{s}”")],
        Notebook(s) => vec!["The notebook".into(), format!("“{s}”")],
        SinTitulo => vec!["Your untitled script or notebook".into()],
    };
    paragraphs.extend(["requests permission to:".into(), action.into()]);
    let option2 = match quien {
        Script(_) => "Yes, I allow this script to perform the action that it requests\n(and ask me again next time)",
        Notebook(_) => "Yes, I allow this notebook to perform the action that it requests\n(and ask me again next time)",
        SinTitulo => "Yes, I allow this script or notebook to perform the action that it requests\n(and ask me again next time)",
    };
    let option3 = match quien {
        Script(_) => "Yes, and I even allow this script to CONTROL MY COMPUTER from now on (i.e. to perform any action,\nincluding saving, deleting, calling system commands, and internetting), because I FULLY TRUST\nthe skills and intentions of the authors of the script AND of all the scripts called by it.",
        Notebook(_) => "Yes, and I even allow this notebook to CONTROL MY COMPUTER from now on (i.e. to perform any action,\nincluding saving, deleting, calling system commands, and internetting), because I FULLY TRUST\nthe skills and intentions of the authors of the notebook AND of all the scripts and notebooks called by it.",
        SinTitulo => "(The option to allow this script or notebook to control your computer will be available\nafter you save the script or notebook. Until then, clicking here will allow only this one action.)",
    };
    (paragraphs, ["CANCEL\n(because I don’t want the requested action to happen)", option2, option3])
}
/// Pregunta al usuario si deja hacer `action`. `Ok(true)`: fiarse de ahora en adelante; `Ok(false)`: solo esta vez.
/// Antes de llamar hay que mirar si ya se confía en él; con Praat 7 siempre se pregunta.
pub fn gui_trust(quien: Peticionario, action: &str) -> R<bool> {
    let (p, option) = textos_de_permiso(quien, action);
    let mut m = [None; 5];
    // Sin título, el segundo hueco queda vacío: el orden es el mismo.
    for (a, b) in m.iter_mut().zip(&p) { *a = Some(b.as_str()) }
    let boton = GuiTrust_get(nulo(), m, [Some(option[0]), Some(option[1]), Some(option[2]), None, None])?;
    Ok(boton != 2 && quien != Peticionario::SinTitulo)
}
/// Desde aquí, errores y avisos salen en cuadros. Progreso, monitor y permiso los llama quien los necesite.
// artsynth/Artword_Speaker_to_Sound.cpp, Paul Boersma. Los índices de
// los tubos del original empiezan en 1. Los rangos de Rust empiezan en 0.
fn dibuja_tracto(minimo: &[f64; 78], maximo: &[f64; 78], area: &[f64; 78]) {
    let g = MONITOR.get().graphics;
    if !g.si() { return }
    Graphics_beginMovieFrame(g, Some(Melder_WHITE));
    for (r, x, y, bajo, alto, inicio, fin) in [
        (0..35, 0.0, 0.5, 0.0, 0.05, 0.0, 0.9),
        (35..37, 0.0, 0.0, -0.000003, 0.00001, 0.2, 0.8),
        (37..64, 0.5, 0.5, 0.0, 0.001, 0.0, 1.0),
        (64..78, 0.5, 0.0, 0.001, 0.0, 0.5, 1.0),
    ] {
        let vp = Graphics_insetViewport(g, x, x + 0.5, y, y + 0.5);
        Graphics_setWindow(g, 0.0, 1.0, bajo, alto);
        Graphics_setColour(g, Melder_RED);
        Graphics_function(g, &minimo[r.clone()], inicio, fin);
        Graphics_function(g, &maximo[r.clone()], inicio, fin);
        Graphics_setColour(g, Melder_BLACK);
        Graphics_function(g, &area[r.clone()], inicio, fin);
        if r.end != 78 {
            Graphics_setLineType(g, Graphics_DOTTED);
            Graphics_line(g, 0.0, 0.0, 1.0, 0.0);
        }
        Graphics_setLineType(g, Graphics_DRAWN);
        Graphics_resetViewport(g, vp);
    }
    Graphics_endMovieFrame(g, 0.0);
}

// gram/OTGrammar.cpp, Paul Boersma. Cada fotograma añade puntos al anterior.
fn dibuja_rankings(dato: i64, total: i64, altura: f64, (ymin, ymax): (f64, f64), divisor_gris: f64, rankings: &[f64]) {
    let g = MONITOR.get().graphics;
    if !g.si() { return }
    Graphics_beginMovieFrame(g, None);
    traza_rankings(g, dato, total, altura, (ymin, ymax), divisor_gris, rankings);
    Graphics_endMovieFrame(g, 0.0);
}

fn traza_rankings(g: GraphicsScreen, dato: i64, total: i64, altura: f64, (ymin, ymax): (f64, f64), divisor_gris: f64, rankings: &[f64]) {
    Graphics_setWindow(g, 0.0, total as f64, ymin, ymax);
    for (i, &ranking) in rankings.iter().enumerate() {
        Graphics_setGrey(g, (i + 1) as f64 / divisor_gris);
        Graphics_line(g, dato as f64, ranking, dato as f64, ranking + altura);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sys::m_Graphics::{LINE, SET_GREY, SET_WINDOW};

    #[test]
    fn traza_dos_fotogramas_acumulados_de_otmulti() {
        let g = Graphics_create(96);
        Graphics_startRecording(g);
        traza_rankings(g, 1, 3, 1.0, (-45.0, 55.0), 2.0, &[10.0, 0.0]);
        traza_rankings(g, 2, 3, 1.0, (-45.25, 54.75), 2.0, &[9.0, 0.5]);
        assert_eq!(g.record.as_slice(), &[
            SET_WINDOW as f64, 4.0, 0.0, 3.0, -45.0, 55.0,
            SET_GREY as f64, 1.0, 0.5, LINE as f64, 4.0, 1.0, 10.0, 1.0, 11.0,
            SET_GREY as f64, 1.0, 1.0, LINE as f64, 4.0, 1.0, 0.0, 1.0, 1.0,
            SET_WINDOW as f64, 4.0, 0.0, 3.0, -45.25, 54.75,
            SET_GREY as f64, 1.0, 0.5, LINE as f64, 4.0, 2.0, 9.0, 2.0, 10.0,
            SET_GREY as f64, 1.0, 1.0, LINE as f64, 4.0, 2.0, 0.5, 2.0, 1.5,
        ]);
        g.borra();
    }
}

pub fn Gui_injectMessageProcs(parent: GuiWindow) {
    topShell.set(parent);
    praat_melder::progreso::instala(Some(gui_progress));
    praat_melder::progreso::instala_monitor(Some(|p, mensaje| gui_monitor(p, mensaje).map(|_| ())));
    praat_ordenes::alg::instala_dibujo_minimizador(Some(|me| monitor_minimizador::dibuja(MONITOR.get().graphics, me)));
    praat_ordenes::alg::instala_dibujo_tracto(Some(dibuja_tracto));
    praat_ordenes::alg::instala_dibujo_rankings(Some(dibuja_rankings));
    ERROR.with(|x| *x.borrow_mut() = Some(Rc::new(gui_error)));
    AVISO.with(|x| *x.borrow_mut() = Some(Rc::new(gui_warning)));
    praat_numeros::pon_salida_avisos(gui_warning);
}
