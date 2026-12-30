// SPDX-License-Identifier: GPL-3.0-or-later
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
