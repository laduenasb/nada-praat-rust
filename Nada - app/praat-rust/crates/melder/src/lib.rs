// SPDX-License-Identifier: GPL-3.0-or-later
//! Traducción de melder/ de Praat 7.0.04, 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7. Ver COPYING.
pub mod abcio;
#[allow(non_snake_case, non_upper_case_globals)]
pub mod alloc;
#[allow(non_snake_case)]
pub mod app;
#[allow(non_snake_case)]
pub mod aviso;
pub mod error;
#[allow(non_snake_case, non_upper_case_globals)]
pub mod file;
#[allow(non_snake_case, non_upper_case_globals)]
pub mod files;
pub mod ftoa;
pub mod gzip;
pub mod hilos;
pub mod progreso;
pub mod quantity;
pub mod readtext;
pub mod tablas;
pub mod tensor;
#[allow(non_snake_case)]
pub mod textencoding;
pub mod writefile;
pub use error::{throw, Context, MelderError, R};
