// SPDX-License-Identifier: GPL-3.0-or-later
//! eSpeak NG tal como lo lleva Praat 7.0.04 (Jonathan Duddington, Reece H. Dunn, Valdis Vitolins y otros), un módulo por archivo de C.
//! Lo escribe generar/espeak.py: mismas funciones, mismas operaciones y mismo estado global que en C, por eso `static mut` y punteros.
//! Sólo se entra por crate::sintesis, que pasa de uno en uno (con un cerrojo).
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, static_mut_refs, unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels, unused_unsafe, dead_code, unreachable_code, unused_imports, arithmetic_overflow, overflowing_literals, unpredictable_function_pointer_comparisons, unreachable_patterns, clippy::all)]
pub mod apoyo;
pub mod tipos;
pub mod case;
pub mod categories;
pub mod common;
pub mod compiledict;
pub mod dictionary;
pub mod encoding;
pub mod error;
pub mod espeak_api;
pub mod intonation;
pub mod klatt;
pub mod langopts;
pub mod mnemonics;
pub mod numbers;
pub mod phoneme;
pub mod phonemelist;
pub mod proplist;
pub mod readclause;
pub mod setlengths;
pub mod soundicon;
pub mod speech;
pub mod ssml;
pub mod synthdata;
pub mod synthesize;
pub mod tr_languages;
pub mod translate;
pub mod translateword;
pub mod voices;
pub mod wavegen;
