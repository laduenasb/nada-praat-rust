// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/ de Praat. Adaptado de la traduccion de ordenes/src/artsynth.rs.
#![allow(unused_mut, unused_assignments, unused_parens, unused_variables)]
use crate::comun::{messageName, require, throw, Context, R};
use crate::fon::Sound_createSimple;
use crate::fon2::VocalTract_create;
use praat_numeros::*;
use praat_objetos::{clases::*, enums::kArt_muscle};
#[inline] fn u(i: i64) -> usize { (i - 1) as usize }
const DLIP: f64 = 5e-3;
const Dymin: f64 = 0.00001;
const criticalVelocity: f64 = 10.0;
const noiseFactor: f64 = 0.1;
const FIRST_TUBE: i64 = 7;
pub mod Delta;
pub use Delta::*;
pub mod Articulation;
pub use Articulation::*;
pub mod Speaker;
pub use Speaker::*;
pub mod Artword;
pub use Artword::*;
pub mod Artword_to_Art;
pub use Artword_to_Art::*;
pub mod Art_Speaker_to_VocalTract;
pub use Art_Speaker_to_VocalTract::*;
pub mod Art_Speaker;
pub use Art_Speaker::*;
pub mod Art_Speaker_Delta;
pub use Art_Speaker_Delta::*;
pub mod Speaker_to_Delta;
pub use Speaker_to_Delta::*;
pub mod Artword_Speaker_to_Sound;
pub use Artword_Speaker_to_Sound::*;
