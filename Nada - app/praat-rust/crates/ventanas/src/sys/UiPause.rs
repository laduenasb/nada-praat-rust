// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/UiPause.cpp. Copyright (C) 2009-2020,2022-2026 Paul Boersma.
//!
//! Al intérprete se le habla con el rasgo `Pausable`, que conector.rs une con praat_interprete::pausa.
//! En la segunda pasada el guion vuelve a la misma línea y endPause da el botón pulsado.
use crate::*;
use praat_interprete::ejecucion::Stackel;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub trait Pausable {
    fn contiene_interprete(&self, _i: &praat_interprete::IntRef) -> bool { false }
    fn isInSecondPass(&self) -> bool;
    fn pon_isInSecondPass(&self, si: bool);
    fn lineNumber(&self) -> i64;
    /// El editor desde el que se lanzó, si sigue abierto.
    fn optionalDynamicEnvironmentEditor(&self) -> Option<usize> { None }
    fn optionalDynamicEditorEnvironmentClassName(&self) -> String { String::new() }
    fn haltAll(&self);
    /// Con autoPraatBackground puesto.
    fn resumeFromTop(&self) -> R<()>;
    fn Interpreter_stop(&self);
    /// UiForm_Interpreter_addVariables
    fn addVariables(&self, v: Vec<(String, Stackel)>);
}
type Interprete = Rc<dyn Pausable>;
thread_local! {
    static thePauseForm: Cell<UiForm> = const { Cell::new(nulo()) };
    static thePauseForm_clicked: Cell<i32> = const { Cell::new(0) };
    static theCancelContinueButton: Cell<i32> = const { Cell::new(0) };
    static thePauseForm_interpreterReference: RefCell<Option<Interprete>> = const { RefCell::new(None) };
    static thePauseForm_savedEditorReference: Cell<Option<usize>> = const { Cell::new(None) };
}
/// El formulario de pausa abierto, o nulo.
pub fn UiPause_formulario() -> UiForm { thePauseForm.get() }
fn referencia() -> Option<Interprete> { thePauseForm_interpreterReference.with(|r| r.borrow().clone()) }
fn pon_referencia(i: Option<Interprete>) { thePauseForm_interpreterReference.with(|r| *r.borrow_mut() = i) }
fn esconde() { let f = thePauseForm.replace(nulo()); if f.d_dialogForm.si() { GuiThing_hide(f.d_dialogForm) } } // the form will be autodestroyed when unmanaged
pub fn UiPause_interpreterGoesAway(interpreter: &Interprete) { if referencia().is_some_and(|r| std::ptr::addr_eq(Rc::as_ptr(&r), Rc::as_ptr(interpreter))) { pon_referencia(None) } }
fn editorCerrado(i: &Interprete) {
    let lineNumber = i.lineNumber();
    i.Interpreter_stop();
    Melder_flushError(&MelderError(String::new()), &format!("Cannot continue after pause, because the {} has been closed.\nScript interrupted at line {lineNumber}.", i.optionalDynamicEditorEnvironmentClassName()));
}
fn thePauseFormOkCallback(_sendingForm: UiForm) -> R<()> {
    let f = thePauseForm.get();
    let Some(i) = referencia() else { if f.si() { esconde() } thePauseForm_savedEditorReference.set(None); return Ok(()) }; // interpreter was destroyed?
    if f.nulo() { return Ok(()); } // perhaps there was a mistake in the script
    if i.optionalDynamicEnvironmentEditor() != thePauseForm_savedEditorReference.get() { esconde(); editorCerrado(&i); return Ok(()); } // the environment can be lost but never added during pause
    thePauseForm_clicked.set(UiForm_getClickedContinueButton(f));
    let clicked = thePauseForm_clicked.get();
    if clicked != theCancelContinueButton.get() { i.addVariables(UiForm_variables(f)) }
    // Con Mayúsculas o Intro sin botón elegido no hay texto.
    let clickedText = f.continueTexts.get((clicked - 1) as usize).cloned().unwrap_or_default();
    esconde();
    i.resumeFromTop().or_else(|e| throw(format!("{}\n{}", e.0.trim_end_matches('\n'),
        if thePauseForm_clicked.get() == theCancelContinueButton.get() { "This happened after you cancelled the pause form.".into() } else { format!("This happened after you clicked “{clickedText}” in the pause form.") })))
}
/// La casilla de cerrar la ventana, o Stop.
fn thePauseFormCancelCallback(_dia: UiForm) {
    let f = thePauseForm.get();
    let Some(i) = referencia() else { if f.si() { esconde() } thePauseForm_savedEditorReference.set(None); return };
    if f.nulo() { return; }
    esconde();
    if theCancelContinueButton.get() != 0 {
        // Hay un botón que hace de «Cancel»: cerrar la ventana es pulsarlo, y el guion sabrá qué hacer.
        thePauseForm_clicked.set(theCancelContinueButton.get());
        if i.optionalDynamicEnvironmentEditor() != thePauseForm_savedEditorReference.get() { editorCerrado(&i) } // y sigue, como el original
        if let Err(e) = i.resumeFromTop() { Melder_flushError(&e, "This happened after you stopped the pause form.") }
    } else {
        let lineNumber = i.lineNumber();
        i.Interpreter_stop();
        Melder_flushError(&MelderError(String::new()), &format!("You interrupted the script at line {lineNumber}."))
    }
}
fn libre() -> R<()> { if thePauseForm.get().si() { throw("Praat cannot have more than one pause form at a time.") } else { Ok(()) } }
fn abierto(que: &str) -> R<UiForm> { let f = thePauseForm.get(); if f.nulo() { throw(format!("The function “{que}” should be between a “beginPause” and an “endPause”.")) } else { Ok(f) } }
pub fn UiPause_begin(topShell: GuiWindow, title: &str, interpreter: &Interprete) -> R<()> {
    if interpreter.isInSecondPass() { return Ok(()); }
    libre()?;
    thePauseForm.set(UiForm_create(topShell, &format!("Pause: {title}"), Rc::new(thePauseFormOkCallback), None, None));
    Ok(())
}
pub fn UiPause_real(label: &str, defaultValue: &str) -> R<()> { UiForm_addTexto(abierto("real")?, Tipo::REAL, "", label, defaultValue, 1)?; Ok(()) }
pub fn UiPause_positive(label: &str, defaultValue: &str) -> R<()> { UiForm_addTexto(abierto("positive")?, Tipo::POSITIVE, "", label, defaultValue, 1)?; Ok(()) }
pub fn UiPause_integer(label: &str, defaultValue: &str) -> R<()> { UiForm_addTexto(abierto("integer")?, Tipo::INTEGER, "", label, defaultValue, 1)?; Ok(()) }
pub fn UiPause_natural0(label: &str, defaultValue: &str) -> R<()> { UiForm_addTexto(abierto("natural0")?, Tipo::NATURAL0, "", label, defaultValue, 1)?; Ok(()) }
pub fn UiPause_natural1(label: &str, defaultValue: &str) -> R<()> { UiForm_addTexto(abierto("natural1")?, Tipo::NATURAL1, "", label, defaultValue, 1)?; Ok(()) }
pub fn UiPause_natural(label: &str, defaultValue: &str) -> R<()> { UiForm_addTexto(abierto("natural")?, Tipo::NATURAL1, "", label, defaultValue, 1)?; Ok(()) }
pub fn UiPause_word(label: &str, defaultValue: &str) -> R<()> { UiForm_addTexto(abierto("word")?, Tipo::WORD, "", label, defaultValue, 1)?; Ok(()) }
pub fn UiPause_sentence(label: &str, defaultValue: &str) -> R<()> { UiForm_addTexto(abierto("sentence")?, Tipo::SENTENCE, "", label, defaultValue, 1)?; Ok(()) }
pub fn UiPause_text(label: &str, defaultValue: &str, numberOfLines: i64) -> R<()> { UiForm_addTexto(abierto("text")?, Tipo::TEXT, "", label, defaultValue, numberOfLines)?; Ok(()) }
pub fn UiPause_infile(label: &str, defaultValue: &str, numberOfLines: i64) -> R<()> { UiForm_addTexto(abierto("infile")?, Tipo::INFILE, "", label, defaultValue, numberOfLines)?; Ok(()) }
pub fn UiPause_outfile(label: &str, defaultValue: &str, numberOfLines: i64) -> R<()> { UiForm_addTexto(abierto("outfile")?, Tipo::OUTFILE, "", label, defaultValue, numberOfLines)?; Ok(()) }
pub fn UiPause_folder(label: &str, defaultValue: &str, numberOfLines: i64) -> R<()> { UiForm_addTexto(abierto("folder")?, Tipo::FOLDER, "", label, defaultValue, numberOfLines)?; Ok(()) }
pub fn UiPause_boolean(label: &str, defaultValue: bool) -> R<()> { UiForm_addBoolean(abierto("boolean")?, "", label, defaultValue)?; Ok(()) }
// positivevector y naturalvector no comprueban el signo: el original pide campos realvector e integervector.
pub fn UiPause_realvector(label: &str, defaultFormat: i32, defaultValue: &str, numberOfLines: i64) -> R<()> { UiForm_addVector(abierto("realvector")?, Tipo::REALVECTOR, "", label, defaultFormat, defaultValue, numberOfLines)?; Ok(()) }
pub fn UiPause_positivevector(label: &str, defaultFormat: i32, defaultValue: &str, numberOfLines: i64) -> R<()> { UiForm_addVector(abierto("positivevector")?, Tipo::REALVECTOR, "", label, defaultFormat, defaultValue, numberOfLines)?; Ok(()) }
pub fn UiPause_integervector(label: &str, defaultFormat: i32, defaultValue: &str, numberOfLines: i64) -> R<()> { UiForm_addVector(abierto("integervector")?, Tipo::INTEGERVECTOR, "", label, defaultFormat, defaultValue, numberOfLines)?; Ok(()) }
pub fn UiPause_naturalvector(label: &str, defaultFormat: i32, defaultValue: &str, numberOfLines: i64) -> R<()> { UiForm_addVector(abierto("naturalvector")?, Tipo::INTEGERVECTOR, "", label, defaultFormat, defaultValue, numberOfLines)?; Ok(()) }
pub fn UiPause_choice(label: &str, defaultValue: i64) -> R<()> { UiForm_addOpciones(abierto("choice")?, Tipo::CHOICE, "", label, defaultValue, 1)?; Ok(()) }
pub fn UiPause_optionmenu(label: &str, defaultValue: i64) -> R<()> { UiForm_addOpciones(abierto("optionmenu")?, Tipo::OPTIONMENU, "", label, defaultValue, 1)?; Ok(()) }
pub fn UiPause_option(optionText: &str) -> R<()> {
    if UiForm_addOption(abierto("option")?, optionText) { return Ok(()); }
    thePauseForm.set(nulo());
    throw("Found the function “option” without a preceding “choice” or “optionmenu”.")
}
/// El error dice «comment», como en el original.
pub fn UiPause_heading(label: &str) -> R<()> { UiForm_addComentario(abierto("comment")?, Tipo::HEADING, "", label)?; Ok(()) }
pub fn UiPause_comment(label: &str) -> R<()> { UiForm_addComentario(abierto("comment")?, Tipo::COMMENT, "", label)?; Ok(()) }
pub fn UiPause_caption(label: &str) -> R<()> { UiForm_addComentario(abierto("caption")?, Tipo::CAPTION, "", label)?; Ok(()) }
fn enseña(interpreter: &Interprete, defaultContinueButton: i32, cancelContinueButton: i32, continueTexts: &[&str]) -> R<()> {
    let f = thePauseForm.get();
    pon_referencia(Some(interpreter.clone()));
    thePauseForm_savedEditorReference.set(interpreter.optionalDynamicEnvironmentEditor());
    UiForm_setPauseForm(f, defaultContinueButton, cancelContinueButton, continueTexts, thePauseFormCancelCallback);
    theCancelContinueButton.set(cancelContinueButton);
    UiForm_finish(f);
    thePauseForm_clicked.set(0);
    interpreter.haltAll();
    UiForm_destroyWhenUnmanaged(f);
    UiForm_do(f, false)
}
/// En la segunda pasada, el botón pulsado; en la primera enseña la ventana y da 0.
pub fn UiPause_end(defaultContinueButton: i32, cancelContinueButton: i32, continueTexts: &[&str], interpreter: &Interprete) -> R<i32> {
    if interpreter.isInSecondPass() { interpreter.pon_isInSecondPass(false); return Ok(thePauseForm_clicked.get()); }
    if thePauseForm.get().nulo() { return throw("Found the function “endPause” without a preceding “beginPause”."); }
    enseña(interpreter, defaultContinueButton, cancelContinueButton, continueTexts).map(|_| 0)
}
pub fn UiPause_pauseScript(topShell: GuiWindow, interpreter: &Interprete, text: &str) -> R<()> {
    if interpreter.isInSecondPass() { interpreter.pon_isInSecondPass(false); return Ok(()); }
    libre()?;
    let f = UiForm_create(topShell, "Pause: stop or continue", Rc::new(thePauseFormOkCallback), None, None);
    thePauseForm.set(f);
    UiForm_addComentario(f, Tipo::COMMENT, "", text)?;
    enseña(interpreter, 1, 0, &["Continue"])
}
pub fn UiPause_cleanUp() {
    let f = thePauseForm.replace(nulo());
    if f.si() { UiForm_destroy(f) }
    thePauseForm_clicked.set(0);
    theCancelContinueButton.set(0);
    pon_referencia(None);
    thePauseForm_savedEditorReference.set(None);
}
