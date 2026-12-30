// external/lame/version.c (Praat 7.0.04)
/*
 *      Version numbering for LAME.
 *
 *      Copyright (c) 1999 A.L. Faber
 *
 * This library is free software; you can redistribute it and/or
 * modify it under the terms of the GNU Library General Public
 * License as published by the Free Software Foundation; either
 * version 2 of the License, or (at your option) any later version.
 *
 * This library is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
 * Library General Public License for more details.
 *
 * You should have received a copy of the GNU Library General Public
 * License along with this library; if not, write to the
 * Free Software Foundation, Inc., 59 Temple Place - Suite 330,
 * Boston, MA 02111-1307, USA.
 */
#![allow(non_snake_case, non_camel_case_types)]
// version.h: 3.100, LAME_TYPE_VERSION 2 (publicada), sin parche; psicoacústica 1.0.
pub const LAME_URL: &str = "http://lame.sf.net";
pub const LAME_MAJOR_VERSION: i32 = 3;
pub const LAME_MINOR_VERSION: i32 = 100;
pub const LAME_PATCH_VERSION: i32 = 0;
pub const PSY_MAJOR_VERSION: i32 = 1;
pub const PSY_MINOR_VERSION: i32 = 0;
pub const PSY_ALPHA_VERSION: i32 = 0;
pub const PSY_BETA_VERSION: i32 = 0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct lame_version_t {
    pub major: i32, pub minor: i32, pub alpha: i32, pub beta: i32,
    pub psy_major: i32, pub psy_minor: i32, pub psy_alpha: i32, pub psy_beta: i32,
    pub features: &'static str,
}

pub fn get_lame_version() -> &'static str { "3.100" }
pub fn get_lame_short_version() -> &'static str { "3.100" }
pub fn get_lame_very_short_version() -> &'static str { "LAME3.100 " }
pub fn get_lame_tag_encoder_short_version() -> &'static str { "LAME3.100 " }
pub fn get_psy_version() -> &'static str { "1.0" }
pub fn get_lame_url() -> &'static str { LAME_URL }
pub fn get_lame_version_numerical(lvp: &mut lame_version_t) {
    *lvp = lame_version_t { major: LAME_MAJOR_VERSION, minor: LAME_MINOR_VERSION, alpha: 0, beta: 0,
        psy_major: PSY_MAJOR_VERSION, psy_minor: PSY_MINOR_VERSION, psy_alpha: PSY_ALPHA_VERSION, psy_beta: PSY_BETA_VERSION, features: "" };
}
pub fn get_lame_os_bitness() -> &'static str {
    match std::mem::size_of::<usize>() { 4 => "32bits", 8 => "64bits", _ => "" }
}
