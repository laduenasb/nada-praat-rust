// SPDX-License-Identifier: GPL-3.0-or-later
//! El manual de Praat 7.0.04 (8909a1f7e79738ce815e0171ad3685bdfc9f5ef7): traducción de sys/ManPage, ManPages, ManPages_toHtml,
//! Manual e HyperPage (Copyright (C) 1996-2026 Paul Boersma). Las páginas están en paginas/, cada una con sus autores. Ver COPYING.
//! Aquí no hay ventanas, ni dibujo, ni intérprete: quien use el crate los pone con los rasgos `Interprete`, `Dibujante` y `Graphics`.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
pub mod HyperPage;
pub mod ManPage;
pub mod ManPages;
pub mod ManPages_toHtml;
pub mod Manual;
pub mod ayuda;
pub mod ayudas;
pub mod paginas;
pub use ManPage::{kManPage_type, ManPage_Paragraph};
pub use ManPages::ManPages as Paginas;

/// ¿Empieza `t[p..]` por `s`? `t` acaba en 0.
pub(crate) fn en(t: &[u32], p: usize, s: &str) -> bool { s.chars().enumerate().all(|(i, c)| t.get(p + i) == Some(&(c as u32))) }
pub(crate) fn kar(c: u32) -> char { char::from_u32(c).unwrap_or('\u{fffd}') }
