// SPDX-License-Identifier: GPL-3.0-or-later
//! Algoritmos de Praat 7.0.04 sobre las clases de praat-objetos: un módulo por .cpp, con los nombres de Praat.
//! Traducción directa del código fuente de Praat (8909a1f7e79738ce815e0171ad3685bdfc9f5ef7). Ver COPYING, PENDIENTE.md y hecho.tsv.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]
pub mod artsynth;
pub mod comun;
pub mod dwsys;
pub mod dwtools;
pub mod ffnet;
pub mod fon;
pub mod fon2;
pub mod fon3;
pub mod glpk;
pub mod gram;
pub mod lpc;
pub mod numlinprog;
pub mod sensors;
pub mod stat;
pub mod tabla;
