// SPDX-License-Identifier: GPL-3.0-or-later AND MIT
//! Reconocimiento de voz de Praat: external/whispercpp, fon/SpeechRecognizer.cpp y las órdenes de Sound y TextGrid que lo usan.
#![allow(non_snake_case, non_camel_case_types, clippy::needless_range_loop, clippy::excessive_precision)]
pub mod ggml;
pub mod SpeechRecognizer;
#[allow(clippy::nonminimal_bool)]
mod TextGrid;
pub mod TextGrid_Sound;
pub mod silero;
pub mod whisper;
pub mod diarize;
thread_local! { static AVISOS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }
/// Melder_warning: se guarda, y quien llama lo enseña donde toque.
pub(crate) fn aviso(x: String) { AVISOS.with_borrow_mut(|a| a.push(x)) }
/// Los avisos que han salido desde la última vez.
pub fn avisos() -> Vec<String> { AVISOS.take() }
