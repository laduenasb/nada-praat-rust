// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(non_snake_case, non_upper_case_globals)]
//! melder/melder_error.cpp: cada `Melder_throw` dentro de un `catch` añade una línea al mensaje.
#[derive(Debug, Clone, PartialEq)]
pub struct MelderError(pub String);
pub type R<T> = Result<T, MelderError>;
impl std::fmt::Display for MelderError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for MelderError {}
pub fn throw<T>(message: impl Into<String>) -> R<T> { Err(MelderError(message.into())) }
pub trait Context<T> {
    /// Equivale a `catch (MelderError) { Melder_throw (...); }`.
    fn context(self, message: impl FnOnce() -> String) -> R<T>;
}
impl<T> Context<T> for R<T> {
    fn context(self, message: impl FnOnce() -> String) -> R<T> {
        self.map_err(|e| MelderError(format!("{}\n{}", e.0, message())))
    }
}

// ---- Caídas, aserciones y la salida de los errores ----
use std::sync::{atomic::{AtomicBool, Ordering}, RwLock};

/// Melder_batch: lo pone a `false` quien abre ventanas.
pub static Melder_batch: AtomicBool = AtomicBool::new(true);
const CRASH_SEMAPHORE: &str = " will crash. Please notify the authors (";

fn crashMessage() -> String {
    format!("{}{CRASH_SEMAPHORE}{}) with all of the following information{} (and please mention in your email precisely what you were doing when this crash occurred):\n\n",
        crate::app::Melder_upperCaseAppName(), crate::app::Melder_appContactAddress(), if Melder_batch.load(Ordering::Relaxed) { "" } else { ", before closing this window" })
}
/// Melder_hasCrash: el mensaje es de una caída.
pub fn Melder_hasCrash(e: &MelderError) -> bool { e.0.find(' ').is_some_and(|i| e.0[i..].starts_with(CRASH_SEMAPHORE)) }
/// Aquí los mensajes no llevan el último salto de línea: lo pone quien los une o los escribe.
/// Melder_crash. Aquí la caída es un error que sube, no el fin del programa.
pub fn Melder_crash(message: &str) -> MelderError { MelderError(format!("Crashing bug: {}{message}", crashMessage())) }
fn _assert(pathName: &str, lineNumber: u32, condition: &str, intro: &str) -> MelderError {
    let fileName = pathName.rsplit(['/', '\\']).next().unwrap_or(pathName);
    MelderError(format!("Crashing bug: {}{intro}{} in file \"{fileName}\" at line {lineNumber}:\n   {condition}\n", crashMessage(), crate::app::Melder_appVersionSTR()))
}
pub fn _private_Melder_assert(pathName: &str, lineNumber: u32, condition: &str) -> MelderError { _assert(pathName, lineNumber, condition, "Assertion failed in Praat ") }
pub fn _private_Melder_pre(pathName: &str, lineNumber: u32, condition: &str) -> MelderError { _assert(pathName, lineNumber, condition, "Precondition failed in Praat ") }
pub fn _private_Melder_post(pathName: &str, lineNumber: u32, condition: &str) -> MelderError { _assert(pathName, lineNumber, condition, "Postcondition failed in Praat ") }

type Salida = fn(&str);
fn defaultErrorProc(message: &str) {
    eprintln!("{}{message}", if message.contains("You interrupted ") { "User interrupt: " } else { "Error: " });
}
/// El mensaje de una caída ya empieza por «Crashing bug: », que en Praat pone esta función.
fn defaultCrashProc(message: &str) { eprintln!("{message}"); }
static p_theErrorProc: RwLock<Salida> = RwLock::new(defaultErrorProc);
static p_theCrashProc: RwLock<Salida> = RwLock::new(defaultCrashProc);
pub fn Melder_setErrorProc(p_errorProc: Option<Salida>) { *p_theErrorProc.write().unwrap() = p_errorProc.unwrap_or(defaultErrorProc); }
pub fn Melder_setCrashProc(p_crashProc: Option<Salida>) { *p_theCrashProc.write().unwrap() = p_crashProc.unwrap_or(defaultCrashProc); }
/// Melder_flushError: enseña el error. Con una caída Praat además se cierra; eso lo decide quien llama.
pub fn Melder_flushError(e: MelderError) {
    let p = if Melder_hasCrash_mensaje(&e) { *p_theCrashProc.read().unwrap() } else { *p_theErrorProc.read().unwrap() };
    p(&e.0)
}
fn Melder_hasCrash_mensaje(e: &MelderError) -> bool { e.0.starts_with("Crashing bug: ") || Melder_hasCrash(e) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caidas_y_salidas() {
        let e = _private_Melder_assert("a/b/x.cpp", 7, "n > 0");
        assert_eq!(e.0, "Crashing bug: Praat will crash. Please notify the authors (paul.boersma@uva.nl) with all of the following information (and please mention in your email precisely what you were doing when this crash occurred):\n\nAssertion failed in Praat 7.0.04 in file \"x.cpp\" at line 7:\n   n > 0\n");
        assert!(_private_Melder_pre("x", 1, "c").0.contains("Precondition failed"));
        assert!(_private_Melder_post("x", 1, "c").0.contains("Postcondition failed"));
        assert!(Melder_crash("boom").0.ends_with("\n\nboom"));
        assert!(Melder_hasCrash(&MelderError("Praat will crash. Please notify the authors (x)".into())));
        assert!(!Melder_hasCrash(&MelderError("Praat sigue".into())));
        static VISTO: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
        Melder_setErrorProc(Some(|m| VISTO.lock().unwrap().push_str(m)));
        Melder_setCrashProc(Some(|_| VISTO.lock().unwrap().push_str("caída ")));
        Melder_flushError(e);
        Melder_flushError(MelderError("mal".into()));
        assert_eq!(*VISTO.lock().unwrap(), "caída mal");
        Melder_setErrorProc(None);
        Melder_setCrashProc(None);
    }
}
