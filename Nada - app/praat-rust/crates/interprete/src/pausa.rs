// SPDX-License-Identifier: GPL-3.0-or-later
//! Pausas de un guion. sys/Interpreter.cpp (InterpreterStack), sys/UiPause.cpp y sys/Formula.cpp, Praat 7.0.04, Paul Boersma.
//! Praat no espera dentro del guion: `haltAll` detiene todos los niveles y el guion se deshace hasta la ventana. Al pulsar un botón,
//! `resumeFromTop` vuelve a ejecutar en cada nivel la línea en que estaba (la segunda pasada), y endPause da entonces el botón pulsado.
use crate::{carpeta_de_trabajo, ejecucion::Stackel, formula::Resultado, IntRef, Praat};
use praat_melder::{throw, R};
use std::cell::Cell;

/// Un campo del formulario de pausa. `tipo` es el nombre de la función del guion.
#[derive(Debug, Clone, PartialEq)]
pub enum Campo {
    /// real, positive, integer, natural, word, sentence, text, infile, outfile, folder.
    Texto { tipo: &'static str, etiqueta: String, valor: String, lineas: i64 },
    /// realvector, positivevector, integervector, naturalvector. `formato`: 1 = (whitespace-separated), 2 = (formula); en los enteros, 2 = (ranges) y 3 = (formula).
    Vector { tipo: &'static str, etiqueta: String, formato: i32, valor: String, lineas: i64 },
    Booleano { etiqueta: String, valor: bool },
    /// choice, optionmenu.
    Opciones { tipo: &'static str, etiqueta: String, valor: i64 },
    Opcion(String),
    /// heading, comment.
    Comentario { tipo: &'static str, texto: String },
}

/// Lo que pone la ventana. Ninguna de estas funciones espera: `fin` y `pauseScript` enseñan el formulario, llaman a `Pausa::haltAll` y vuelven.
pub trait VentanaDePausa {
    /// UiPause_begin
    fn empieza(&self, i: &Pausa, titulo: &str) -> R<()>;
    fn campo(&self, campo: Campo) -> R<()>;
    /// UiPause_end. `cancela`: 0 si no se dio, -1 si se dijo que no hay. En la segunda pasada, el botón pulsado.
    fn fin(&self, i: &Pausa, omision: i64, cancela: i64, botones: &[String]) -> R<i64>;
    fn pauseScript(&self, i: &Pausa, texto: &str) -> R<()>;
}

/// UiPause sin ventana, como en Praat por lotes: el formulario se hace y no se ve. endPause detiene el guion y nadie lo reanuda, así que acaba ahí sin error.
/// pauseScript y pause no hacen nada.
pub struct PorLotes;
thread_local! {
    /// thePauseForm: si está abierto y si su último campo admite opciones.
    static FORMULARIO: Cell<Option<bool>> = const { Cell::new(None) };
}
impl VentanaDePausa for PorLotes {
    fn empieza(&self, i: &Pausa, _: &str) -> R<()> {
        if i.isInSecondPass() { return Ok(()); }
        if FORMULARIO.get().is_some() { return throw("Praat cannot have more than one pause form at a time."); }
        FORMULARIO.set(Some(false));
        Ok(())
    }
    fn campo(&self, campo: Campo) -> R<()> {
        let Some(opciones) = FORMULARIO.get() else {
            // El de «heading» dice «comment», como en el original.
            let f = match &campo { Campo::Texto { tipo, .. } | Campo::Vector { tipo, .. } | Campo::Opciones { tipo, .. } => tipo, Campo::Booleano { .. } => "boolean", Campo::Opcion(_) => "option", Campo::Comentario { .. } => "comment" };
            return throw(format!("The function “{f}” should be between a “beginPause” and an “endPause”."));
        };
        match campo {
            Campo::Opcion(_) if !opciones => { FORMULARIO.set(None); return throw("Found the function “option” without a preceding “choice” or “optionmenu”."); }
            Campo::Opcion(_) => {}
            c => FORMULARIO.set(Some(matches!(c, Campo::Opciones { .. }))),
        }
        Ok(())
    }
    fn fin(&self, i: &Pausa, _: i64, _: i64, _: &[String]) -> R<i64> {
        if FORMULARIO.get().is_none() { return throw("Found the function “endPause” without a preceding “beginPause”."); }
        i.haltAll();
        Ok(0)
    }
    fn pauseScript(&self, _: &Pausa, _: &str) -> R<()> { Ok(()) }
}

/// El intérprete que se detiene, con su pila. La ventana lo guarda hasta que se pulsa un botón; no toca el `Praat`, que está ocupado mientras corre el guion.
#[derive(Clone, Debug)]
pub struct Pausa { pub interprete: IntRef, pila: Vec<IntRef> }
impl PartialEq for Pausa { fn eq(&self, o: &Self) -> bool { std::rc::Rc::ptr_eq(&self.interprete, &o.interprete) } }
impl Pausa {
    /// Incluye al guion principal cuando la espera está dentro de runScript.
    pub fn contiene_interprete(&self, i: &IntRef) -> bool {
        std::rc::Rc::ptr_eq(&self.interprete, i)
            || self.pila.iter().any(|otro| std::rc::Rc::ptr_eq(otro, i))
    }
    pub fn editor_dinamico(&self) -> Option<usize> { self.interprete.borrow().editor_dinamico }
    pub fn isInSecondPass(&self) -> bool { self.interprete.borrow().isInSecondPass }
    pub fn pon_isInSecondPass(&self, si: bool) { self.interprete.borrow_mut().isInSecondPass = si }
    pub fn lineNumber(&self) -> i64 { self.interprete.borrow().lineNumber as i64 }
    /// structInterpreterStack::haltAll: la línea se repetirá al seguir.
    pub fn haltAll(&self) {
        for i in &self.pila { let mut i = i.borrow_mut(); i.isHalted = true; i.lineNumber = i.lineNumber.saturating_sub(1); }
    }
    pub fn Interpreter_stop(&self) { let mut i = self.interprete.borrow_mut(); i.stopped = true; i.running = false; }
    /// UiForm_Interpreter_addVariables, con los nombres ya puestos por el formulario («number_of_people», «colour$», «list#»).
    pub fn addVariables(&self, v: Vec<(String, Stackel)>) -> R<()> {
        for (n, x) in v {
            let r = match x { Stackel::Numero(x) => Resultado::Numero(x), Stackel::Texto(x) => Resultado::Texto(x), Stackel::Vector(x) => Resultado::Vector(x), Stackel::Matriz(x) => Resultado::Matriz(x), Stackel::Textos(x) => Resultado::Textos(x), _ => continue };
            Praat::guarda(&self.interprete, &n, r)?;
        }
        Ok(())
    }
}
impl Praat {
    /// El intérprete en curso con su pila, para detenerlo.
    pub fn pausa(&self) -> Pausa { Pausa { interprete: self.interprete(), pila: self.interpretes.clone() } }
    /// structInterpreterStack::resumeFromTop. Se llama al pulsar un botón, con el guion ya deshecho.
    pub fn resumeFromTop(&mut self, pausa: &Pausa) -> R<()> {
        let Some(me) = pausa.pila.first().cloned() else { return throw("There is no script to resume.") };
        for i in &pausa.pila { let mut i = i.borrow_mut(); i.isHalted = false; i.isInSecondPass = true; }
        let fuera = std::mem::replace(&mut self.interpretes, vec![me.clone()]);
        let antes = std::mem::replace(&mut self.reanudados, pausa.pila.clone());
        let r = self.en_carpeta(carpeta_de_trabajo(&me), |s| s.Interpreter_resume(&me));
        self.interpretes = fuera;
        self.reanudados = antes;
        r
    }
    /// structInterpreterStack::resumeNextLevelInSecondPass, si quien llama está en la segunda pasada: el guion llamado sigue donde estaba.
    pub(crate) fn sigue_el_siguiente(&mut self) -> Option<R<()>> {
        let padre = self.interpretes.last()?.clone();
        if !padre.borrow().isInSecondPass { return None; }
        let nivel = self.interpretes.len();
        let Some(hijo) = self.reanudados.get(nivel).cloned() else { return Some(throw("There is no script to resume.")) };
        self.interpretes.push(hijo.clone());
        let r = self.en_carpeta(carpeta_de_trabajo(&hijo), |s| s.Interpreter_resume(&hijo));
        self.interpretes.truncate(nivel);
        if r.is_ok() && !hijo.borrow().isHalted { padre.borrow_mut().isInSecondPass = false; }
        Some(r)
    }
}
