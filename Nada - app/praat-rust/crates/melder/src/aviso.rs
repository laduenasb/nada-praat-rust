// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_warning.cpp (Paul Boersma): adónde van los avisos. Vale para el hilo que los pone.
use std::cell::RefCell;
type Salida = Box<dyn FnMut(&str)>;
thread_local! {
    static AVISO: RefCell<Salida> = RefCell::new(Box::new(|t| eprintln!("{t}")));
}
/// Melder_setWarningProc.
pub fn pon_salida_avisos(f: impl FnMut(&str) + 'static) { AVISO.with(|x| *x.borrow_mut() = Box::new(f)) }
pub fn Melder_warning(t: &str) { AVISO.with(|x| (x.borrow_mut())(t)) }
