// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Artword_to_Art.cpp. Copyright (C) 1992-2005,2011,2015-2017 Paul Boersma
use super::*;
use praat_objetos::clases::{Artword};
pub fn Artword_to_Art(me: &mut Artword, time: f64) -> Art { let mut t = Art_create(); Artword_intoArt(me, &mut t, time); t }
