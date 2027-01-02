// SPDX-License-Identifier: GPL-3.0-or-later
//! Salidas que no son resultados: MelderInfo_writeLine (…) y Melder_warning (…). Quien use el crate decide adónde van.
use std::cell::RefCell;
type Salida = Box<dyn FnMut(&str)>;
thread_local! {
    static INFO: RefCell<Salida> = RefCell::new(Box::new(|t| print!("{t}")));
}
/// Recibe trozos de texto, con sus saltos de línea.
pub fn pon_salida_info(f: impl FnMut(&str) + 'static) { INFO.with(|x| *x.borrow_mut() = Box::new(f)) }
pub use praat_melder::aviso::{pon_salida_avisos, Melder_warning};
pub fn MelderInfo_writeLine(t: &str) { INFO.with(|x| (x.borrow_mut())(&format!("{t}\n"))) }
