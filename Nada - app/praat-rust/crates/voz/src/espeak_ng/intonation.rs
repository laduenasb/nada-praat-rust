// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/intonation.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2007 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2015-2016 Reece H. Dunn
use super::apoyo::*;
use super::tipos::*;
#[allow(unused_imports)] use super::case::*;
#[allow(unused_imports)] use super::categories::*;
#[allow(unused_imports)] use super::common::*;
#[allow(unused_imports)] use super::compiledict::*;
#[allow(unused_imports)] use super::dictionary::*;
#[allow(unused_imports)] use super::encoding::*;
#[allow(unused_imports)] use super::error::*;
#[allow(unused_imports)] use super::espeak_api::*;
#[allow(unused_imports)] use super::klatt::*;
#[allow(unused_imports)] use super::langopts::*;
#[allow(unused_imports)] use super::mnemonics::*;
#[allow(unused_imports)] use super::numbers::*;
#[allow(unused_imports)] use super::phoneme::*;
#[allow(unused_imports)] use super::phonemelist::*;
#[allow(unused_imports)] use super::proplist::*;
#[allow(unused_imports)] use super::readclause::*;
#[allow(unused_imports)] use super::setlengths::*;
#[allow(unused_imports)] use super::soundicon::*;
#[allow(unused_imports)] use super::speech::*;
#[allow(unused_imports)] use super::ssml::*;
#[allow(unused_imports)] use super::synthdata::*;
#[allow(unused_imports)] use super::synthesize::*;
#[allow(unused_imports)] use super::tr_languages::*;
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;

const N_TONE_HEAD_TABLE: i32 = 13;
const N_TONE_NUCLEUS_TABLE: i32 = 13;
const PITCHfall: i32 = 0;
const PITCHfrise: i32 = 4;
const PITCHfrise2: i32 = 6;
const T_EMPH: i32 = 1;
const PITCHrise: i32 = 2;
const PRIMARY: i32 = 4;
const PRIMARY_LAST: i32 = 7;
const SYL_RISE: i32 = 1;
const PRIMARY_STRESSED: i32 = 6;
const SECONDARY: i32 = 3;
const SYL_EMPHASIS: i32 = 2;
const SYL_END_CLAUSE: i32 = 4;
static mut tone_pitch_env: i32 = 0;
pub static mut env_fall: [u8; 128] = [0xff, 0xfd, 0xfa, 0xf8, 0xf6, 0xf4, 0xf2, 0xf0, 0xee, 0xec, 0xea, 0xe8, 0xe6, 0xe4, 0xe2, 0xe0, 0xde, 0xdc, 0xda, 0xd8, 0xd6, 0xd4, 0xd2, 0xd0, 0xce, 0xcc, 0xca, 0xc8, 0xc6, 0xc4, 0xc2, 0xc0, 0xbe, 0xbc, 0xba, 0xb8, 0xb6, 0xb4, 0xb2, 0xb0, 0xae, 0xac, 0xaa, 0xa8, 0xa6, 0xa4, 0xa2, 0xa0, 0x9e, 0x9c, 0x9a, 0x98, 0x96, 0x94, 0x92, 0x90, 0x8e, 0x8c, 0x8a, 0x88, 0x86, 0x84, 0x82, 0x80, 0x7e, 0x7c, 0x7a, 0x78, 0x76, 0x74, 0x72, 0x70, 0x6e, 0x6c, 0x6a, 0x68, 0x66, 0x64, 0x62, 0x60, 0x5e, 0x5c, 0x5a, 0x58, 0x56, 0x54, 0x52, 0x50, 0x4e, 0x4c, 0x4a, 0x48, 0x46, 0x44, 0x42, 0x40, 0x3e, 0x3c, 0x3a, 0x38, 0x36, 0x34, 0x32, 0x30, 0x2e, 0x2c, 0x2a, 0x28, 0x26, 0x24, 0x22, 0x20, 0x1e, 0x1c, 0x1a, 0x18, 0x16, 0x14, 0x12, 0x10, 0x0e, 0x0c, 0x0a, 0x08, 0x06, 0x04, 0x02, 0x00];
static mut env_rise: [u8; 128] = [0x00, 0x02, 0x04, 0x06, 0x08, 0x0a, 0x0c, 0x0e, 0x10, 0x12, 0x14, 0x16, 0x18, 0x1a, 0x1c, 0x1e, 0x20, 0x22, 0x24, 0x26, 0x28, 0x2a, 0x2c, 0x2e, 0x30, 0x32, 0x34, 0x36, 0x38, 0x3a, 0x3c, 0x3e, 0x40, 0x42, 0x44, 0x46, 0x48, 0x4a, 0x4c, 0x4e, 0x50, 0x52, 0x54, 0x56, 0x58, 0x5a, 0x5c, 0x5e, 0x60, 0x62, 0x64, 0x66, 0x68, 0x6a, 0x6c, 0x6e, 0x70, 0x72, 0x74, 0x76, 0x78, 0x7a, 0x7c, 0x7e, 0x80, 0x82, 0x84, 0x86, 0x88, 0x8a, 0x8c, 0x8e, 0x90, 0x92, 0x94, 0x96, 0x98, 0x9a, 0x9c, 0x9e, 0xa0, 0xa2, 0xa4, 0xa6, 0xa8, 0xaa, 0xac, 0xae, 0xb0, 0xb2, 0xb4, 0xb6, 0xb8, 0xba, 0xbc, 0xbe, 0xc0, 0xc2, 0xc4, 0xc6, 0xc8, 0xca, 0xcc, 0xce, 0xd0, 0xd2, 0xd4, 0xd6, 0xd8, 0xda, 0xdc, 0xde, 0xe0, 0xe2, 0xe4, 0xe6, 0xe8, 0xea, 0xec, 0xee, 0xf0, 0xf2, 0xf4, 0xf6, 0xf8, 0xfa, 0xfd, 0xff];
static mut env_frise: [u8; 128] = [0xff, 0xf4, 0xea, 0xe0, 0xd6, 0xcc, 0xc3, 0xba, 0xb1, 0xa8, 0x9f, 0x97, 0x8f, 0x87, 0x7f, 0x78, 0x71, 0x6a, 0x63, 0x5c, 0x56, 0x50, 0x4a, 0x44, 0x3f, 0x39, 0x34, 0x2f, 0x2b, 0x26, 0x22, 0x1e, 0x1a, 0x17, 0x13, 0x10, 0x0d, 0x0b, 0x08, 0x06, 0x04, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x07, 0x08, 0x0a, 0x0c, 0x0e, 0x10, 0x13, 0x15, 0x17, 0x1a, 0x1d, 0x1f, 0x22, 0x25, 0x28, 0x2c, 0x2e, 0x30, 0x32, 0x34, 0x36, 0x39, 0x3b, 0x3d, 0x40, 0x42, 0x45, 0x47, 0x4a, 0x4c, 0x4f, 0x51, 0x54, 0x57, 0x5a, 0x5d, 0x5f, 0x62, 0x65, 0x68, 0x6b, 0x6e, 0x71, 0x74, 0x78, 0x7b, 0x7e, 0x81, 0x85, 0x88, 0x8b, 0x8f, 0x92, 0x96, 0x99, 0x9d, 0xa0, 0xa4, 0xa8, 0xac, 0xaf, 0xb3, 0xb7, 0xbb, 0xbf, 0xc3, 0xc7, 0xcb, 0xcf, 0xd3, 0xd7, 0xdb, 0xe0];
static mut env_r_frise: [u8; 128] = [0xcf, 0xcc, 0xc9, 0xc6, 0xc3, 0xc0, 0xbd, 0xb9, 0xb4, 0xb0, 0xab, 0xa7, 0xa2, 0x9c, 0x97, 0x92, 0x8c, 0x86, 0x81, 0x7b, 0x75, 0x6f, 0x69, 0x63, 0x5d, 0x57, 0x50, 0x4a, 0x44, 0x3e, 0x38, 0x33, 0x2d, 0x27, 0x22, 0x1c, 0x17, 0x12, 0x0d, 0x08, 0x04, 0x02, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x02, 0x03, 0x04, 0x05, 0x07, 0x08, 0x0a, 0x0c, 0x0d, 0x0f, 0x12, 0x14, 0x16, 0x19, 0x1b, 0x1e, 0x21, 0x24, 0x27, 0x2a, 0x2d, 0x30, 0x34, 0x36, 0x38, 0x3a, 0x3c, 0x3f, 0x41, 0x43, 0x46, 0x48, 0x4b, 0x4d, 0x50, 0x52, 0x55, 0x58, 0x5a, 0x5d, 0x60, 0x63, 0x66, 0x69, 0x6c, 0x6f, 0x72, 0x75, 0x78, 0x7b, 0x7e, 0x81, 0x85, 0x88, 0x8b, 0x8f, 0x92, 0x96, 0x99, 0x9d, 0xa0, 0xa4, 0xa8, 0xac, 0xaf, 0xb3, 0xb7, 0xbb, 0xbf, 0xc3, 0xc7, 0xcb, 0xcf, 0xd3, 0xd7, 0xdb, 0xe0];
static mut env_frise2: [u8; 128] = [0xff, 0xf9, 0xf4, 0xee, 0xe9, 0xe4, 0xdf, 0xda, 0xd5, 0xd0, 0xcb, 0xc6, 0xc1, 0xbd, 0xb8, 0xb3, 0xaf, 0xaa, 0xa6, 0xa1, 0x9d, 0x99, 0x95, 0x90, 0x8c, 0x88, 0x84, 0x80, 0x7d, 0x79, 0x75, 0x71, 0x6e, 0x6a, 0x67, 0x63, 0x60, 0x5d, 0x59, 0x56, 0x53, 0x50, 0x4d, 0x4a, 0x47, 0x44, 0x41, 0x3e, 0x3c, 0x39, 0x37, 0x34, 0x32, 0x2f, 0x2d, 0x2b, 0x28, 0x26, 0x24, 0x22, 0x20, 0x1e, 0x1c, 0x1a, 0x19, 0x17, 0x15, 0x14, 0x12, 0x11, 0x0f, 0x0e, 0x0d, 0x0c, 0x0a, 0x09, 0x08, 0x07, 0x06, 0x05, 0x05, 0x04, 0x03, 0x02, 0x02, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x02, 0x02, 0x03, 0x04, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0e, 0x0f, 0x10, 0x12, 0x13, 0x15, 0x17, 0x18, 0x1a, 0x1c, 0x1e, 0x20];
static mut env_r_frise2: [u8; 128] = [0xd0, 0xce, 0xcd, 0xcc, 0xca, 0xc8, 0xc7, 0xc5, 0xc3, 0xc1, 0xc0, 0xbd, 0xbb, 0xb8, 0xb5, 0xb3, 0xb0, 0xad, 0xaa, 0xa7, 0xa3, 0xa0, 0x9d, 0x99, 0x96, 0x92, 0x8f, 0x8b, 0x87, 0x84, 0x80, 0x7c, 0x78, 0x74, 0x70, 0x6d, 0x69, 0x65, 0x61, 0x5d, 0x59, 0x55, 0x51, 0x4d, 0x4a, 0x46, 0x42, 0x3e, 0x3b, 0x37, 0x34, 0x31, 0x2f, 0x2d, 0x2a, 0x28, 0x26, 0x24, 0x22, 0x20, 0x1e, 0x1c, 0x1a, 0x19, 0x17, 0x15, 0x14, 0x12, 0x11, 0x0f, 0x0e, 0x0d, 0x0c, 0x0a, 0x09, 0x08, 0x07, 0x06, 0x05, 0x05, 0x04, 0x03, 0x02, 0x02, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x02, 0x02, 0x03, 0x04, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0e, 0x0f, 0x10, 0x12, 0x13, 0x15, 0x17, 0x18, 0x1a, 0x1c, 0x1e, 0x20];
static mut env_risefall: [u8; 128] = [0x98, 0x99, 0x99, 0x9a, 0x9c, 0x9d, 0x9f, 0xa1, 0xa4, 0xa7, 0xa9, 0xac, 0xb0, 0xb3, 0xb6, 0xba, 0xbe, 0xc1, 0xc5, 0xc9, 0xcd, 0xd1, 0xd4, 0xd8, 0xdc, 0xdf, 0xe3, 0xe6, 0xea, 0xed, 0xf0, 0xf2, 0xf5, 0xf7, 0xf9, 0xfb, 0xfc, 0xfd, 0xfe, 0xfe, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe, 0xfd, 0xfb, 0xfa, 0xf8, 0xf6, 0xf3, 0xf1, 0xee, 0xec, 0xe9, 0xe6, 0xe4, 0xe0, 0xdd, 0xda, 0xd7, 0xd3, 0xd0, 0xcc, 0xc8, 0xc4, 0xc0, 0xbc, 0xb8, 0xb4, 0xb0, 0xac, 0xa7, 0xa3, 0x9f, 0x9a, 0x96, 0x91, 0x8d, 0x88, 0x84, 0x7f, 0x7b, 0x76, 0x72, 0x6d, 0x69, 0x65, 0x60, 0x5c, 0x58, 0x54, 0x50, 0x4c, 0x48, 0x44, 0x40, 0x3c, 0x39, 0x35, 0x32, 0x2f, 0x2b, 0x28, 0x26, 0x23, 0x20, 0x1d, 0x1a, 0x17, 0x15, 0x12, 0x0f, 0x0d, 0x0a, 0x08, 0x07, 0x05, 0x03, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00];
static mut env_rise2: [u8; 128] = [0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x01, 0x02, 0x02, 0x03, 0x03, 0x04, 0x04, 0x05, 0x06, 0x06, 0x07, 0x08, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x16, 0x17, 0x18, 0x19, 0x1b, 0x1c, 0x1d, 0x1f, 0x20, 0x22, 0x23, 0x25, 0x26, 0x28, 0x29, 0x2b, 0x2d, 0x2f, 0x30, 0x32, 0x34, 0x36, 0x38, 0x3a, 0x3c, 0x3e, 0x40, 0x42, 0x44, 0x47, 0x49, 0x4b, 0x4e, 0x50, 0x52, 0x55, 0x57, 0x5a, 0x5d, 0x5f, 0x62, 0x65, 0x67, 0x6a, 0x6d, 0x70, 0x73, 0x76, 0x79, 0x7c, 0x7f, 0x82, 0x86, 0x89, 0x8c, 0x90, 0x93, 0x96, 0x9a, 0x9d, 0xa0, 0xa3, 0xa6, 0xa9, 0xac, 0xaf, 0xb2, 0xb5, 0xb8, 0xbb, 0xbe, 0xc1, 0xc4, 0xc7, 0xca, 0xcd, 0xd0, 0xd3, 0xd6, 0xd9, 0xdc, 0xdf, 0xe2, 0xe4, 0xe7, 0xe9, 0xec, 0xee, 0xf0, 0xf2, 0xf4, 0xf6, 0xf8, 0xfa, 0xfb, 0xfd];
static mut env_fall2: [u8; 128] = [0xfe, 0xfe, 0xfd, 0xfd, 0xfc, 0xfb, 0xfb, 0xfa, 0xfa, 0xf9, 0xf8, 0xf8, 0xf7, 0xf7, 0xf6, 0xf6, 0xf5, 0xf4, 0xf4, 0xf3, 0xf3, 0xf2, 0xf2, 0xf1, 0xf0, 0xf0, 0xef, 0xee, 0xee, 0xed, 0xec, 0xeb, 0xea, 0xea, 0xe9, 0xe8, 0xe7, 0xe6, 0xe5, 0xe4, 0xe3, 0xe2, 0xe1, 0xe0, 0xde, 0xdd, 0xdc, 0xdb, 0xd9, 0xd8, 0xd6, 0xd5, 0xd3, 0xd2, 0xd0, 0xce, 0xcc, 0xcb, 0xc9, 0xc7, 0xc5, 0xc3, 0xc0, 0xbe, 0xbc, 0xb9, 0xb7, 0xb5, 0xb2, 0xaf, 0xad, 0xaa, 0xa7, 0xa4, 0xa1, 0x9e, 0x9a, 0x97, 0x94, 0x90, 0x8d, 0x89, 0x85, 0x81, 0x7d, 0x79, 0x75, 0x71, 0x6d, 0x68, 0x64, 0x61, 0x5e, 0x5b, 0x57, 0x54, 0x51, 0x4d, 0x4a, 0x46, 0x43, 0x40, 0x3c, 0x39, 0x35, 0x32, 0x2e, 0x2a, 0x27, 0x23, 0x1f, 0x1c, 0x18, 0x14, 0x11, 0x0d, 0x0b, 0x09, 0x07, 0x05, 0x04, 0x03, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00];
static mut env_fallrise3: [u8; 128] = [0xfe, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe, 0xfd, 0xfc, 0xfa, 0xf8, 0xf6, 0xf4, 0xf1, 0xee, 0xeb, 0xe8, 0xe5, 0xe1, 0xde, 0xda, 0xd6, 0xd2, 0xcd, 0xc9, 0xc4, 0xbf, 0xba, 0xb6, 0xb0, 0xab, 0xa6, 0xa1, 0x9c, 0x96, 0x91, 0x8b, 0x86, 0x80, 0x7b, 0x75, 0x6f, 0x6a, 0x64, 0x5f, 0x59, 0x54, 0x4f, 0x49, 0x44, 0x3f, 0x3a, 0x35, 0x30, 0x2b, 0x26, 0x22, 0x1d, 0x19, 0x15, 0x11, 0x0d, 0x0a, 0x07, 0x04, 0x03, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x02, 0x04, 0x05, 0x07, 0x09, 0x0b, 0x0d, 0x10, 0x12, 0x15, 0x18, 0x1b, 0x1e, 0x22, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x3a, 0x3e, 0x43, 0x48, 0x4c, 0x51, 0x57, 0x5b, 0x5e, 0x62, 0x65, 0x68, 0x6b, 0x6e, 0x71, 0x74, 0x76, 0x78, 0x7b, 0x7c, 0x7e, 0x80, 0x81, 0x82, 0x83, 0x83, 0x84, 0x84, 0x83, 0x83, 0x82, 0x81];
static mut env_fallrise4: [u8; 128] = [0x72, 0x72, 0x71, 0x71, 0x70, 0x6f, 0x6d, 0x6c, 0x6a, 0x68, 0x66, 0x64, 0x61, 0x5f, 0x5c, 0x5a, 0x57, 0x54, 0x51, 0x4e, 0x4b, 0x48, 0x45, 0x42, 0x3f, 0x3b, 0x38, 0x35, 0x32, 0x2f, 0x2c, 0x29, 0x26, 0x23, 0x20, 0x1d, 0x1b, 0x18, 0x16, 0x14, 0x12, 0x10, 0x0e, 0x0c, 0x0b, 0x0a, 0x09, 0x08, 0x07, 0x07, 0x07, 0x07, 0x07, 0x06, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x06, 0x07, 0x07, 0x08, 0x09, 0x0a, 0x0c, 0x0d, 0x0f, 0x10, 0x12, 0x14, 0x16, 0x18, 0x1b, 0x1d, 0x20, 0x23, 0x26, 0x29, 0x2c, 0x2f, 0x33, 0x37, 0x3b, 0x3f, 0x43, 0x47, 0x4c, 0x51, 0x56, 0x5b, 0x60, 0x65, 0x6a, 0x6f, 0x74, 0x79, 0x7f, 0x84, 0x89, 0x8f, 0x95, 0x9b, 0xa1, 0xa7, 0xad, 0xb3, 0xba, 0xc0, 0xc7, 0xce, 0xd5, 0xdc, 0xe3, 0xea, 0xf1, 0xf5, 0xf7, 0xfa, 0xfc, 0xfd, 0xfe, 0xff, 0xff];
static mut env_risefallrise: [u8; 128] = [0x7f, 0x7f, 0x7f, 0x80, 0x81, 0x83, 0x84, 0x87, 0x89, 0x8c, 0x8f, 0x92, 0x96, 0x99, 0x9d, 0xa1, 0xa5, 0xaa, 0xae, 0xb2, 0xb7, 0xbb, 0xc0, 0xc5, 0xc9, 0xcd, 0xd2, 0xd6, 0xda, 0xde, 0xe2, 0xe6, 0xea, 0xed, 0xf0, 0xf3, 0xf5, 0xf8, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe, 0xfe, 0xfd, 0xfc, 0xfb, 0xf9, 0xf7, 0xf4, 0xf0, 0xec, 0xe7, 0xe2, 0xdc, 0xd5, 0xce, 0xc6, 0xbd, 0xb4, 0xa9, 0x9e, 0x92, 0x88, 0x82, 0x7d, 0x77, 0x72, 0x6c, 0x66, 0x60, 0x5a, 0x54, 0x4e, 0x49, 0x42, 0x3c, 0x37, 0x32, 0x2d, 0x28, 0x24, 0x1f, 0x1b, 0x18, 0x14, 0x11, 0x0e, 0x0c, 0x09, 0x07, 0x06, 0x05, 0x04, 0x04, 0x04, 0x04, 0x05, 0x06, 0x08, 0x0a, 0x0d, 0x10, 0x14, 0x18, 0x1d, 0x23, 0x29, 0x2f, 0x37, 0x3e, 0x47, 0x50, 0x5a, 0x64, 0x70, 0x7c, 0x83, 0x85, 0x88, 0x8a, 0x8c, 0x8e, 0x8f, 0x91, 0x92, 0x93, 0x93];
pub static mut envelope_data: [*mut u8; 20] = [a0(&raw mut env_fall), a0(&raw mut env_fall), a0(&raw mut env_rise), a0(&raw mut env_rise), a0(&raw mut env_frise), a0(&raw mut env_r_frise), a0(&raw mut env_frise2), a0(&raw mut env_r_frise2), a0(&raw mut env_risefall), a0(&raw mut env_risefall), a0(&raw mut env_fallrise3), a0(&raw mut env_fallrise3), a0(&raw mut env_fallrise4), a0(&raw mut env_fallrise4), a0(&raw mut env_fall2), a0(&raw mut env_fall2), a0(&raw mut env_rise2), a0(&raw mut env_rise2), a0(&raw mut env_risefallrise), a0(&raw mut env_risefallrise)];
static mut min_drop: [i32; 8] = [6, 7, 9, 9, 20, 20, 20, 25];
static mut drops_0: [i32; 8] = [9, 9, 16, 16, 16, 23, 55, 32];
static mut oflow: [i8; 5] = [0, 40, 24, 8, 0];
static mut oflow_emf: [i8; 5] = [10, 52, 32, 20, 10];
static mut oflow_less: [i8; 5] = [6, 38, 24, 14, 4];
static mut tone_head_table: [TONE_HEAD; 13] = [TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 78, body_end: 50, body_drops: a0(&raw mut drops_0), body_max_steps: 3, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 78, body_end: 46, body_drops: a0(&raw mut drops_0), body_max_steps: 3, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 78, body_end: 46, body_drops: a0(&raw mut drops_0), body_max_steps: 3, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 90, body_end: 50, body_drops: a0(&raw mut drops_0), body_max_steps: 3, body_lower_u: 9, n_overflow: 5, overflow: a0(&raw mut oflow_emf) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 78, body_end: 50, body_drops: a0(&raw mut drops_0), body_max_steps: 3, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 74, body_end: 55, body_drops: a0(&raw mut drops_0), body_max_steps: 4, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow_less) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 74, body_end: 55, body_drops: a0(&raw mut drops_0), body_max_steps: 4, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow_less) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 74, body_end: 55, body_drops: a0(&raw mut drops_0), body_max_steps: 4, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow_less) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 78, body_end: 50, body_drops: a0(&raw mut drops_0), body_max_steps: 3, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 78, body_end: 46, body_drops: a0(&raw mut drops_0), body_max_steps: 3, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 78, body_end: 50, body_drops: a0(&raw mut drops_0), body_max_steps: 3, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow) }, TONE_HEAD { pre_start: 34, pre_end: 41, body_start: 41, body_end: 32, body_drops: a0(&raw mut drops_0), body_max_steps: 3, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow_less) }, TONE_HEAD { pre_start: 46, pre_end: 57, body_start: 55, body_end: 50, body_drops: a0(&raw mut drops_0), body_max_steps: 3, body_lower_u: 7, n_overflow: 5, overflow: a0(&raw mut oflow_less) }];
static mut tone_nucleus_table: [TONE_NUCLEUS; 13] = [TONE_NUCLEUS { pitch_env0: PITCHfall as u8, tonic_max0: 64, tonic_min0: 8, pitch_env1: PITCHfall as u8, tonic_max1: 70, tonic_min1: 18, backwards: null_mut(), tail_start: 24, tail_end: 12, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHfrise as u8, tonic_max0: 80, tonic_min0: 18, pitch_env1: PITCHfrise2 as u8, tonic_max1: 78, tonic_min1: 22, backwards: null_mut(), tail_start: 34, tail_end: 52, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHfrise as u8, tonic_max0: 88, tonic_min0: 22, pitch_env1: PITCHfrise2 as u8, tonic_max1: 82, tonic_min1: 22, backwards: null_mut(), tail_start: 34, tail_end: 64, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHfall as u8, tonic_max0: 92, tonic_min0: 8, pitch_env1: PITCHfall as u8, tonic_max1: 92, tonic_min1: 80, backwards: null_mut(), tail_start: 76, tail_end: 8, flags: T_EMPH as u8 }, TONE_NUCLEUS { pitch_env0: PITCHfall as u8, tonic_max0: 86, tonic_min0: 4, pitch_env1: PITCHfall as u8, tonic_max1: 94, tonic_min1: 66, backwards: null_mut(), tail_start: 34, tail_end: 10, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHfall as u8, tonic_max0: 62, tonic_min0: 10, pitch_env1: PITCHfall as u8, tonic_max1: 62, tonic_min1: 20, backwards: null_mut(), tail_start: 28, tail_end: 16, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHfrise as u8, tonic_max0: 68, tonic_min0: 18, pitch_env1: PITCHfrise2 as u8, tonic_max1: 68, tonic_min1: 22, backwards: null_mut(), tail_start: 30, tail_end: 44, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHfrise2 as u8, tonic_max0: 64, tonic_min0: 16, pitch_env1: PITCHfall as u8, tonic_max1: 66, tonic_min1: 32, backwards: null_mut(), tail_start: 32, tail_end: 18, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHrise as u8, tonic_max0: 68, tonic_min0: 46, pitch_env1: PITCHfall as u8, tonic_max1: 42, tonic_min1: 32, backwards: null_mut(), tail_start: 46, tail_end: 58, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHfrise as u8, tonic_max0: 78, tonic_min0: 24, pitch_env1: PITCHfrise2 as u8, tonic_max1: 72, tonic_min1: 22, backwards: null_mut(), tail_start: 42, tail_end: 52, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHfrise as u8, tonic_max0: 88, tonic_min0: 34, pitch_env1: PITCHfall as u8, tonic_max1: 64, tonic_min1: 32, backwards: null_mut(), tail_start: 46, tail_end: 82, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHfall as u8, tonic_max0: 56, tonic_min0: 12, pitch_env1: PITCHfall as u8, tonic_max1: 56, tonic_min1: 20, backwards: null_mut(), tail_start: 24, tail_end: 12, flags: 0 }, TONE_NUCLEUS { pitch_env0: PITCHfall as u8, tonic_max0: 70, tonic_min0: 18, pitch_env1: PITCHfall as u8, tonic_max1: 70, tonic_min1: 24, backwards: null_mut(), tail_start: 32, tail_end: 20, flags: 0 }];
static mut number_pre: i32 = 0;
static mut number_tail: i32 = 0;
static mut last_primary: i32 = 0;
static mut tone_posn: i32 = 0;
static mut tone_posn2: i32 = 0;
static mut no_tonic: i32 = 0;

/// intonation.cpp:302
unsafe fn count_pitch_vowels(mut syllable_tab: *mut SYLLABLE, mut start: i32, mut end: i32, mut clause_end: i32) {
    let mut ix: i32 = 0;
    let mut stress: i32 = 0;
    let mut max_stress: i32 = 0;
    let mut max_stress_posn: i32 = 0;
    let mut max_stress_posn2: i32 = 0;
    number_pre = -1;
    number_tail = 0;
    last_primary = -1;
    ix = start;
    while ix < end {
        stress = (*syllable_tab.offset(ix as isize)).stress as i32;
        if stress >= max_stress {
            if stress > max_stress {
                max_stress_posn2 = ix;
            } else {
                max_stress_posn2 = max_stress_posn;
            }
            max_stress_posn = ix;
            max_stress = stress;
        }
        if stress >= PRIMARY {
            if number_pre < 0 {
                number_pre = ix - start;
            }
            last_primary = ix;
        }
        ix += 1;
    }
    if number_pre < 0 {
        number_pre = end;
    }
    number_tail = (end - max_stress_posn) - 1;
    tone_posn = max_stress_posn;
    tone_posn2 = max_stress_posn2;
    if no_tonic != 0 {
        tone_posn = ({ let v_: i32 = end; tone_posn2 = v_; v_ });
    } else if last_primary >= 0 {
        if end == clause_end {
            (*syllable_tab.offset(last_primary as isize)).stress = PRIMARY_LAST as i8;
        }
    } else {
        (*syllable_tab.offset(tone_posn as isize)).stress = PRIMARY_LAST as i8;
    }
}

/// intonation.cpp:352
unsafe fn count_increments(mut syllable_tab: *mut SYLLABLE, mut ix: i32, mut end_ix: i32, mut min_stress: i32) -> i32 {
    let mut count: i32 = 0;
    let mut stress: i32 = 0;
    'l1: while ix < end_ix {
        stress = (*syllable_tab.offset(post(&raw mut ix, 1) as isize)).stress as i32;
        if stress >= PRIMARY_LAST {
            break 'l1;
        }
        if stress >= min_stress {
            count += 1;
        }
    }
    return count;
}

/// intonation.cpp:369
unsafe fn set_pitch(mut syl_: *mut SYLLABLE, mut base: i32, mut drop: i32) {
    let mut pitch1: i32 = 0;
    let mut pitch2: i32 = 0;
    let mut flags: i32 = 0;
    if base < 0 {
        base = 0;
    }
    pitch2 = base;
    if drop < 0 {
        flags = SYL_RISE;
        drop = -drop;
    }
    pitch1 = pitch2 + drop;
    if pitch1 < 0 {
        pitch1 = 0;
    }
    if pitch1 > 254 {
        pitch1 = 254;
    }
    if pitch2 > 254 {
        pitch2 = 254;
    }
    (*syl_).pitch1 = pitch1 as u8;
    (*syl_).pitch2 = pitch2 as u8;
    (*syl_).flags = (((*syl_).flags as i32) | flags) as i8;
}

/// intonation.cpp:395
unsafe fn CountUnstressed(mut syllable_tab: *mut SYLLABLE, mut start: i32, mut end: i32, mut limit: i32) -> i32 {
    let mut ix: i32 = 0;
    ix = start;
    'l1: while ix <= end {
        if ((*syllable_tab.offset(ix as isize)).stress as i32) >= limit {
            break 'l1;
        }
        ix += 1;
    }
    return ix - start;
}

/// intonation.cpp:406
unsafe fn SetHeadIntonation(mut syllable_tab: *mut SYLLABLE, mut tune: *mut TUNE, mut syl_ix: i32, mut end_ix: i32) -> i32 {
    let mut stress: i32 = 0;
    let mut syl_: *mut SYLLABLE = null_mut();
    let mut ix: i32 = 0;
    let mut pitch: i32 = 0;
    let mut increment: i32 = 0;
    let mut n_steps: i32 = 0;
    let mut stage: i32 = 0;
    let mut initial: bool = false;
    let mut overflow_ix: i32 = 0;
    let mut pitch_range: i32 = 0;
    let mut pitch_range_abs: i32 = 0;
    let mut drops: *mut i32 = null_mut();
    let mut n_unstressed: i32 = 0;
    let mut unstressed_ix: i32 = 0;
    let mut unstressed_inc: i32 = 0;
    let mut used_onset: bool = false;
    let mut head_final: i32 = end_ix;
    let mut secondary: i32 = 2;
    pitch_range = (((*tune).head_end as i32) - ((*tune).head_start as i32)) * 256;
    pitch_range_abs = abs(pitch_range);
    drops = a0(&raw mut drops_0);
    initial = true;
    stage = 0;
    if ((*tune).onset as i32) == 255 {
        stage = 1;
    }
    if ((*tune).head_last as i32) != 255 {
        ix = end_ix - 1;
        'l1: while ix >= syl_ix {
            if ((*syllable_tab.offset(ix as isize)).stress as i32) >= 4 {
                head_final = ix;
                break 'l1;
            }
            ix -= 1;
        }
    }
    while syl_ix < end_ix {
        syl_ = syllable_tab.offset(syl_ix as isize);
        stress = (*syl_).stress as i32;
        if initial || (stress >= 4) {
            if initial || (stress == 5) {
                initial = false;
                overflow_ix = 0;
                if ((*tune).onset as i32) == 255 {
                    n_steps = count_increments(syllable_tab, syl_ix, head_final, 4);
                    pitch = ((*tune).head_start as i32) * 256;
                } else {
                    n_steps = count_increments(syllable_tab, syl_ix + 1, head_final, 4);
                    pitch = ((*tune).onset as i32) * 256;
                    used_onset = true;
                }
                if n_steps > ((*tune).head_max_steps as i32) {
                    n_steps = (*tune).head_max_steps as i32;
                }
                if n_steps > 1 {
                    increment = pitch_range / (n_steps - 1);
                } else {
                    increment = 0;
                }
            } else if syl_ix == head_final {
                pitch = ((*tune).head_last as i32) * 256;
                stage = 2;
            } else {
                if used_onset {
                    stage = 1;
                    used_onset = false;
                    pitch = ((*tune).head_start as i32) * 256;
                    n_steps += 1;
                } else if n_steps > 0 {
                    pitch += increment;
                } else {
                    pitch = (((*tune).head_end as i32) * 256) + ((pitch_range_abs * ((*(a0(&raw mut (*tune).head_extend)).offset(post(&raw mut overflow_ix, 1) as isize)) as i32)) / 64);
                    if overflow_ix >= ((*tune).n_head_extend as i32) {
                        overflow_ix = 0;
                    }
                }
            }
            n_steps -= 1;
        }
        if stress >= PRIMARY {
            n_unstressed = CountUnstressed(syllable_tab, syl_ix + 1, end_ix, secondary);
            unstressed_ix = 0;
            (*syl_).stress = PRIMARY_STRESSED as i8;
            (*syl_).env = (*tune).stressed_env as i8;
            set_pitch(syl_, pitch / 256, (*tune).stressed_drop as i32);
        } else if stress >= secondary {
            n_unstressed = CountUnstressed(syllable_tab, syl_ix + 1, end_ix, secondary);
            unstressed_ix = 0;
            set_pitch(syl_, pitch / 256, *drops.offset(stress as isize));
        } else {
            if n_unstressed > 1 {
                unstressed_inc = (((*(a0(&raw mut (*tune).unstr_end)).offset(stage as isize)) as i32) - ((*(a0(&raw mut (*tune).unstr_start)).offset(stage as isize)) as i32)) / (n_unstressed - 1);
            } else {
                unstressed_inc = 0;
            }
            set_pitch(syl_, ((pitch / 256) + ((*(a0(&raw mut (*tune).unstr_start)).offset(stage as isize)) as i32)) + (unstressed_inc * unstressed_ix), *drops.offset(stress as isize));
            unstressed_ix += 1;
        }
        syl_ix += 1;
    }
    return syl_ix;
}

/// intonation.cpp:524
unsafe fn calc_pitch_segment(mut syllable_tab: *mut SYLLABLE, mut ix: i32, mut end_ix: i32, mut th: *mut TONE_HEAD, mut tn: *mut TONE_NUCLEUS, mut min_stress: i32, mut continuing: bool) -> i32 {
    let mut stress: i32 = 0;
    let mut pitch: i32 = 0;
    let mut increment: i32 = 0;
    let mut n_primary: i32 = 0;
    let mut n_steps: i32 = 0;
    let mut initial: bool = false;
    let mut overflow: i32 = 0;
    let mut n_overflow: i32 = 0;
    let mut pitch_range: i32 = 0;
    let mut pitch_range_abs: i32 = 0;
    let mut drops: *mut i32 = null_mut();
    let mut overflow_tab: *mut i8 = null_mut();
    let mut syl_: *mut SYLLABLE = null_mut();
    static mut continue_tab: [i8; 5] = [(-26), 32, 20, 8, 0];
    drops = (*th).body_drops;
    pitch_range = (((*th).body_end as i32) - ((*th).body_start as i32)) * 256;
    pitch_range_abs = abs(pitch_range);
    if continuing {
        initial = false;
        overflow = 0;
        n_overflow = 5;
        overflow_tab = a0(&raw mut continue_tab);
        increment = pitch_range / (((*th).body_max_steps as i32) - 1);
    } else {
        n_overflow = (*th).n_overflow as i32;
        overflow_tab = (*th).overflow;
        initial = true;
    }
    while ix < end_ix {
        syl_ = syllable_tab.offset(ix as isize);
        stress = (*syl_).stress as i32;
        if initial || (stress >= min_stress) {
            if initial || (stress == 5) {
                initial = false;
                overflow = 0;
                n_steps = ({ let v_: i32 = count_increments(syllable_tab, ix, end_ix, min_stress); n_primary = v_; v_ });
                if n_steps > ((*th).body_max_steps as i32) {
                    n_steps = (*th).body_max_steps as i32;
                }
                if n_steps > 1 {
                    increment = pitch_range / (n_steps - 1);
                } else {
                    increment = 0;
                }
                pitch = ((*th).body_start as i32) * 256;
            } else {
                if n_steps > 0 {
                    pitch += increment;
                } else {
                    pitch = (((*th).body_end as i32) * 256) + ((pitch_range_abs * ((*overflow_tab.offset(post(&raw mut overflow, 1) as isize)) as i32)) / 64);
                    if overflow >= n_overflow {
                        overflow = 0;
                        overflow_tab = (*th).overflow;
                    }
                }
            }
            n_steps -= 1;
            n_primary -= 1;
            if (!((*tn).backwards).is_null()) && (n_primary < 2) {
                pitch = ((*((*tn).backwards).offset(n_primary as isize)) as i32) * 256;
            }
        }
        if stress >= PRIMARY {
            (*syl_).stress = PRIMARY_STRESSED as i8;
            set_pitch(syl_, pitch / 256, *drops.offset(stress as isize));
        } else if stress >= SECONDARY {
            set_pitch(syl_, pitch / 256, *drops.offset(stress as isize));
        } else {
            if (((*syllable_tab.offset((ix - 1) as isize)).stress as i32) & 0x3f) >= SECONDARY {
                set_pitch(syl_, (pitch / 256) - ((*th).body_lower_u as i32), *drops.offset(stress as isize));
            } else {
                set_pitch(syl_, pitch / 256, *drops.offset(stress as isize));
            }
        }
        ix += 1;
    }
    return ix;
}

/// intonation.cpp:616
unsafe fn SetPitchGradient(mut syllable_tab: *mut SYLLABLE, mut start_ix: i32, mut end_ix: i32, mut start_pitch: i32, mut end_pitch: i32) {
    let mut ix: i32 = 0;
    let mut stress: i32 = 0;
    let mut pitch: i32 = 0;
    let mut increment: i32 = 0;
    let mut n_increments: i32 = 0;
    let mut drop: i32 = 0;
    let mut syl_: *mut SYLLABLE = null_mut();
    increment = (end_pitch - start_pitch) * 256;
    n_increments = end_ix - start_ix;
    if n_increments <= 0 {
        return;
    }
    if n_increments > 1 {
        increment = increment / n_increments;
    }
    pitch = start_pitch * 256;
    ix = start_ix;
    while ix < end_ix {
        syl_ = syllable_tab.offset(ix as isize);
        stress = (*syl_).stress as i32;
        if increment > 0 {
            set_pitch(syl_, pitch / 256, -(increment / 256));
            pitch += increment;
        } else {
            drop = -(increment / 256);
            if drop < (*a0(&raw mut min_drop).offset(stress as isize)) {
                drop = *a0(&raw mut min_drop).offset(stress as isize);
            }
            pitch += increment;
            if drop > 18 {
                drop = 18;
            }
            set_pitch(syl_, pitch / 256, drop);
        }
        ix += 1;
    }
}

/// intonation.cpp:662
unsafe fn calc_pitches2(mut syllable_tab: *mut SYLLABLE, mut start: i32, mut end: i32, mut tune_number: i32) -> i32 {
    let mut ix: i32 = 0;
    let mut tune: *mut TUNE = null_mut();
    let mut drop: i32 = 0;
    tune = tunes.offset(tune_number as isize);
    ix = start;
    SetPitchGradient(syllable_tab, ix, ix + number_pre, (*tune).prehead_start as i32, (*tune).prehead_end as i32);
    ix += number_pre;
    if (option_tone_flags & OPTION_EMPHASIZE_PENULTIMATE) != 0 {
        tone_posn = tone_posn2;
    }
    ix = SetHeadIntonation(syllable_tab, tune, ix, tone_posn);
    if no_tonic != 0 {
        return 0;
    }
    if number_tail == 0 {
        tone_pitch_env = (*tune).nucleus0_env as i32;
        drop = ((*tune).nucleus0_max as i32) - ((*tune).nucleus0_min as i32);
        set_pitch(syllable_tab.offset(post(&raw mut ix, 1) as isize), (*tune).nucleus0_min as i32, drop);
    } else {
        tone_pitch_env = (*tune).nucleus1_env as i32;
        drop = ((*tune).nucleus1_max as i32) - ((*tune).nucleus1_min as i32);
        set_pitch(syllable_tab.offset(post(&raw mut ix, 1) as isize), (*tune).nucleus1_min as i32, drop);
    }
    (*syllable_tab.offset(tone_posn as isize)).env = tone_pitch_env as i8;
    if ((*syllable_tab.offset(tone_posn as isize)).stress as i32) == PRIMARY {
        (*syllable_tab.offset(tone_posn as isize)).stress = PRIMARY_STRESSED as i8;
    }
    SetPitchGradient(syllable_tab, ix, end, (*tune).tail_start as i32, (*tune).tail_end as i32);
    return tone_pitch_env;
}

/// intonation.cpp:709
unsafe fn calc_pitches(mut syllable_tab: *mut SYLLABLE, mut control: i32, mut start: i32, mut end: i32, mut tune_number: i32) -> i32 {
    let mut ix: i32 = 0;
    let mut th: *mut TONE_HEAD = null_mut();
    let mut tn: *mut TONE_NUCLEUS = null_mut();
    let mut drop: i32 = 0;
    let mut continuing: bool = false;
    if control == 0 {
        return calc_pitches2(syllable_tab, start, end, tune_number);
    }
    if start > 0 {
        continuing = true;
    }
    th = a0(&raw mut tone_head_table).offset(tune_number as isize);
    tn = a0(&raw mut tone_nucleus_table).offset(tune_number as isize);
    ix = start;
    SetPitchGradient(syllable_tab, ix, ix + number_pre, (*th).pre_start as i32, (*th).pre_end as i32);
    ix += number_pre;
    if (option_tone_flags & OPTION_EMPHASIZE_PENULTIMATE) != 0 {
        tone_posn = tone_posn2;
    }
    ix = calc_pitch_segment(syllable_tab, ix, tone_posn, th, tn, PRIMARY, continuing);
    if no_tonic != 0 {
        return 0;
    }
    if (((*tn).flags as i32) & T_EMPH) != 0 {
        (*syllable_tab.offset(ix as isize)).flags = (((*syllable_tab.offset(ix as isize)).flags as i32) | SYL_EMPHASIS) as i8;
    }
    if number_tail == 0 {
        tone_pitch_env = (*tn).pitch_env0 as i32;
        drop = ((*tn).tonic_max0 as i32) - ((*tn).tonic_min0 as i32);
        set_pitch(syllable_tab.offset(post(&raw mut ix, 1) as isize), (*tn).tonic_min0 as i32, drop);
    } else {
        tone_pitch_env = (*tn).pitch_env1 as i32;
        drop = ((*tn).tonic_max1 as i32) - ((*tn).tonic_min1 as i32);
        set_pitch(syllable_tab.offset(post(&raw mut ix, 1) as isize), (*tn).tonic_min1 as i32, drop);
    }
    (*syllable_tab.offset(tone_posn as isize)).env = tone_pitch_env as i8;
    if ((*syllable_tab.offset(tone_posn as isize)).stress as i32) == PRIMARY {
        (*syllable_tab.offset(tone_posn as isize)).stress = PRIMARY_STRESSED as i8;
    }
    SetPitchGradient(syllable_tab, ix, end, (*tn).tail_start as i32, (*tn).tail_end as i32);
    return tone_pitch_env;
}

/// intonation.cpp:767
unsafe fn CalcPitches_Tone(mut tr: *mut Translator) {
    let mut p: *mut PHONEME_LIST = null_mut();
    let mut ix: i32 = 0;
    let mut final_stressed: i32 = 0;
    let mut tone_ph: i32 = 0;
    let mut pause: bool = false;
    let mut tone_promoted: bool = false;
    let mut tph: *mut PHONEME_TAB = null_mut();
    let mut prev_tph: *mut PHONEME_TAB = null_mut();
    let mut prevw_tph: *mut PHONEME_TAB = null_mut();
    let mut prev_p: *mut PHONEME_LIST = null_mut();
    let mut pitch_adjust: i32 = 0;
    let mut pitch_decrement: i32 = 0;
    let mut pitch_low: i32 = 0;
    let mut pitch_high: i32 = 0;
    p = a0(&raw mut phoneme_list).offset(0);
    ix = 0;
    while ix < n_phoneme_list {
        if (((*p).type_ as i32) == phVOWEL) && (((*p).stresslevel as i32) >= 4) {
            final_stressed = ix;
        }
        ix += 1; p = p.offset(1);
    }
    (*a0(&raw mut phoneme_list).offset(final_stressed as isize)).stresslevel = 7;
    if (*tr).translator_name == (((b'v' as i32) << 8) + (b'i' as i32)) {
        p = a0(&raw mut phoneme_list).offset(final_stressed as isize);
        if ((*p).tone_ph as i32) == 0 {
            (*p).tone_ph = PhonemeCode(b'7' as u32) as u8;
        }
    }
    pause = true;
    tone_promoted = false;
    prev_p = ({ let v_: *mut PHONEME_LIST = a0(&raw mut phoneme_list).offset(0); p = v_; v_ });
    prev_tph = ({ let v_: *mut PHONEME_TAB = phoneme_tab[phonPAUSE as usize]; prevw_tph = v_; v_ });
    ix = 0;
    while ix < n_phoneme_list {
        if (((*p).type_ as i32) == phPAUSE) && (((*(*p).ph).std_length as i32) > 50) {
            pause = true;
            prevw_tph = phoneme_tab[phonPAUSE as usize];
        }
        if (*p).newword != 0 {
            prev_tph = phoneme_tab[phonPAUSE as usize];
        }
        if (((*p).synthflags as i32) & SFLAG_SYLLABLE) != 0 {
            tone_ph = (*p).tone_ph as i32;
            tph = *a0(&raw mut phoneme_tab).offset(tone_ph as isize);
            if (*tr).translator_name == ((((b'h' as i32) << 16) + ((b'a' as i32) << 8)) + (b'k' as i32)) {
                if (*prev_tph).mnemonic == 0x31 {
                    if (((*tph).mnemonic == 0x31) || ((*tph).mnemonic == 0x34)) || ((*tph).mnemonic == 0x36) {
                        (*prev_p).tone_ph = PhonemeCode(b'2' as u32) as u8;
                    }
                }
            }
            if ((*tr).translator_name == (((b'z' as i32) << 8) + (b'h' as i32))) || ((*tr).translator_name == ((((b'c' as i32) << 16) + ((b'm' as i32) << 8)) + (b'n' as i32))) {
                if tone_ph == 0 {
                    if pause || tone_promoted {
                        tone_ph = PhonemeCode((((b'5' as i32) << 8) + (b'5' as i32)) as u32);
                        tone_promoted = true;
                    } else {
                        tone_ph = PhonemeCode((((b'1' as i32) << 8) + (b'1' as i32)) as u32);
                    }
                    (*p).tone_ph = tone_ph as u8;
                    tph = *a0(&raw mut phoneme_tab).offset(tone_ph as isize);
                } else {
                    tone_promoted = false;
                }
                if ix == final_stressed {
                    if ((*tph).mnemonic == 0x3535) || ((*tph).mnemonic == 0x3135) {
                        (*a0(&raw mut phoneme_list).offset(final_stressed as isize)).stresslevel = 6;
                    }
                }
                if (*prevw_tph).mnemonic == 0x343132 {
                    if (*tph).mnemonic == 0x343132 {
                        (*prev_p).tone_ph = PhonemeCode((((b'5' as i32) << 8) + (b'3' as i32)) as u32) as u8;
                    } else {
                        (*prev_p).tone_ph = PhonemeCode((((b'1' as i32) << 8) + (b'2' as i32)) as u32) as u8;
                    }
                }
                if ((*prev_tph).mnemonic == 0x3135) && ((*tph).mnemonic == 0x3135) {
                    (*prev_p).tone_ph = PhonemeCode((((b'3' as i32) << 8) + (b'5' as i32)) as u32) as u8;
                }
                if (*tph).mnemonic == 0x3131 {
                    if (*prevw_tph).mnemonic == 0x3535 {
                        (*p).tone_ph = PhonemeCode((((b'2' as i32) << 8) + (b'2' as i32)) as u32) as u8;
                    }
                    if (*prevw_tph).mnemonic == 0x3533 {
                        (*p).tone_ph = PhonemeCode((((b'3' as i32) << 8) + (b'3' as i32)) as u32) as u8;
                    }
                    if (*prevw_tph).mnemonic == 0x343132 {
                        (*p).tone_ph = PhonemeCode((((b'4' as i32) << 8) + (b'4' as i32)) as u32) as u8;
                    }
                    (*p).stresslevel = 0;
                }
            }
            prev_p = p;
            prevw_tph = ({ let v_: *mut PHONEME_TAB = tph; prev_tph = v_; v_ });
            pause = false;
        }
        ix += 1; p = p.offset(1);
    }
    p = a0(&raw mut phoneme_list).offset(0);
    ix = 0;
    while ix < n_phoneme_list {
        if (((*p).synthflags as i32) & SFLAG_SYLLABLE) != 0 {
            tone_ph = (*p).tone_ph as i32;
            if ((*p).stresslevel as i32) != 0 {
                if ix == final_stressed {
                    pitch_adjust = pitch_low;
                } else {
                    pitch_adjust -= pitch_decrement;
                    if pitch_adjust <= pitch_low {
                        pitch_adjust = pitch_high;
                    }
                }
            }
            if tone_ph == 0 {
                tone_ph = phonDEFAULTTONE;
                (*p).tone_ph = tone_ph as u8;
            }
            (*p).pitch1 = (pitch_adjust + ((*(*a0(&raw mut phoneme_tab).offset(tone_ph as isize))).start_type as i32)) as u8;
            (*p).pitch2 = (pitch_adjust + ((*(*a0(&raw mut phoneme_tab).offset(tone_ph as isize))).end_type as i32)) as u8;
        }
        ix += 1; p = p.offset(1);
    }
}

/// intonation.cpp:914
pub unsafe fn CalcPitches(mut tr: *mut Translator, mut clause_type: i32) {
    let mut p: *mut PHONEME_LIST = null_mut();
    let mut syl_: *mut SYLLABLE = null_mut();
    let mut ix: i32 = 0;
    let mut x: i32 = 0;
    let mut st_ix: i32 = 0;
    let mut n_st: i32 = 0;
    let mut option: i32 = 0;
    let mut group_tone: i32 = 0;
    let mut group_tone_comma: i32 = 0;
    let mut ph_start: i32 = 0;
    let mut st_start: i32 = 0;
    let mut st_clause_end: i32 = 0;
    let mut count: i32 = 0;
    let mut n_primary: i32 = 0;
    let mut count_primary: i32 = 0;
    let mut ph: *mut PHONEME_TAB = null_mut();
    let mut ph_end: i32 = n_phoneme_list;
    let mut syllable_tab: [SYLLABLE; 1000] = [zeroed(); 1000];
    n_st = 0;
    n_primary = 0;
    ix = 0;
    while ix < (n_phoneme_list - 1) {
        p = a0(&raw mut phoneme_list).offset(ix as isize);
        (*a0(&raw mut syllable_tab).offset(ix as isize)).flags = 0;
        if (((*p).synthflags as i32) & SFLAG_SYLLABLE) != 0 {
            (*a0(&raw mut syllable_tab).offset(n_st as isize)).env = PITCHfall as i8;
            (*a0(&raw mut syllable_tab).offset(n_st as isize)).nextph_type = (*a0(&raw mut phoneme_list).offset((ix + 1) as isize)).type_ as i8;
            (*a0(&raw mut syllable_tab).offset(post(&raw mut n_st, 1) as isize)).stress = (*p).stresslevel as i8;
            if ((*p).stresslevel as i32) >= 4 {
                n_primary += 1;
            }
        } else if (((*(*p).ph).code as i32) == phonPAUSE_CLAUSE) && (n_st > 0) {
            (*a0(&raw mut syllable_tab).offset((n_st - 1) as isize)).flags = (((*a0(&raw mut syllable_tab).offset((n_st - 1) as isize)).flags as i32) | SYL_END_CLAUSE) as i8;
        }
        ix += 1;
    }
    (*a0(&raw mut syllable_tab).offset(n_st as isize)).stress = 0;
    if n_st == 0 {
        return;
    }
    if (*tr).langopts.tone_language == 1 {
        CalcPitches_Tone(tr);
        return;
    }
    option = (*tr).langopts.intonation_group;
    if option >= INTONATION_TYPES {
        option = 1;
    }
    if option == 0 {
        group_tone = (*(a0(&raw mut (*tr).langopts.tunes)).offset(clause_type as isize)) as i32;
        group_tone_comma = (*tr).langopts.tunes[1] as i32;
    } else {
        group_tone = (*(a0(&raw mut (*(a0(&raw mut (*tr).punct_to_tone)).offset(option as isize)))).offset(clause_type as isize)) as i32;
        group_tone_comma = (*(a0(&raw mut (*tr).punct_to_tone)).offset(option as isize))[1] as i32;
    }
    if clause_type == 4 {
        no_tonic = 1;
    } else {
        no_tonic = 0;
    }
    st_start = 0;
    count_primary = 0;
    st_ix = 0;
    while st_ix < n_st {
        syl_ = a0(&raw mut syllable_tab).offset(st_ix as isize);
        if ((*syl_).stress as i32) >= 4 {
            count_primary += 1;
        }
        if ((*syl_).stress as i32) == 6 {
            ix = st_ix - 1;
            'l5: while (ix >= st_start) && (ix >= (st_ix - 3)) {
                if ((*a0(&raw mut syllable_tab).offset(ix as isize)).stress as i32) == 6 {
                    break 'l5;
                }
                if ((*a0(&raw mut syllable_tab).offset(ix as isize)).stress as i32) == 4 {
                    (*a0(&raw mut syllable_tab).offset(ix as isize)).stress = 3;
                    break 'l5;
                }
                ix -= 1;
            }
            ix = st_ix + 1;
            'l7: while ix < n_st {
                if ((*a0(&raw mut syllable_tab).offset(ix as isize)).stress as i32) == 4 {
                    break 'l7;
                }
                if ((*a0(&raw mut syllable_tab).offset(ix as isize)).stress as i32) == 6 {
                    (*a0(&raw mut syllable_tab).offset(st_ix as isize)).flags = SYL_EMPHASIS as i8;
                    (*syl_).stress = 5;
                    break 'l7;
                }
                ix += 1;
            }
        }
        if ((*syl_).stress as i32) == 6 {
            (*a0(&raw mut syllable_tab).offset(st_ix as isize)).flags = SYL_EMPHASIS as i8;
            count = 0;
            if (n_primary - count_primary) > 1 {
                count = 1;
            }
            ix = st_ix + 1;
            'l9: while ix < n_st {
                if ((*a0(&raw mut syllable_tab).offset(ix as isize)).stress as i32) > 4 {
                    break 'l9;
                }
                if ((*a0(&raw mut syllable_tab).offset(ix as isize)).stress as i32) == 4 {
                    count += 1;
                    if count > 1 {
                        break 'l9;
                    }
                }
                ix += 1;
            }
            count_pitch_vowels(a0(&raw mut syllable_tab), st_start, ix, n_st);
            if (ix < n_st) || (clause_type == 0) {
                calc_pitches(a0(&raw mut syllable_tab), option, st_start, ix, group_tone);
                if (clause_type == 1) || (clause_type == 2) {
                    group_tone = (*tr).langopts.tunes[1] as i32;
                } else {
                    group_tone = (*tr).langopts.tunes[0] as i32;
                }
            } else {
                calc_pitches(a0(&raw mut syllable_tab), option, st_start, ix, group_tone);
            }
            st_start = ix;
        }
        if (st_start < st_ix) && ((((*syl_).flags as i32) & SYL_END_CLAUSE) != 0) {
            st_clause_end = st_ix + 1;
            count_pitch_vowels(a0(&raw mut syllable_tab), st_start, st_clause_end, st_clause_end);
            calc_pitches(a0(&raw mut syllable_tab), option, st_start, st_clause_end, group_tone_comma);
            st_start = st_clause_end;
        }
        st_ix += 1;
    }
    if st_start < st_ix {
        count_pitch_vowels(a0(&raw mut syllable_tab), st_start, st_ix, n_st);
        calc_pitches(a0(&raw mut syllable_tab), option, st_start, st_ix, group_tone);
    }
    st_ix = 0;
    ix = ph_start;
    while ix < ph_end {
        p = a0(&raw mut phoneme_list).offset(ix as isize);
        (*p).stresslevel = (*a0(&raw mut syllable_tab).offset(st_ix as isize)).stress as u8;
        if (((*p).synthflags as i32) & SFLAG_SYLLABLE) != 0 {
            syl_ = a0(&raw mut syllable_tab).offset(st_ix as isize);
            (*p).pitch1 = (*syl_).pitch1;
            (*p).pitch2 = (*syl_).pitch2;
            (*p).env = PITCHfall as u8;
            if (((*syl_).flags as i32) & SYL_RISE) != 0 {
                (*p).env = PITCHrise as u8;
            } else if ((*p).stresslevel as i32) > 5 {
                (*p).env = (*syl_).env as u8;
            }
            if ((*p).pitch1 as i32) > ((*p).pitch2 as i32) {
                x = (*p).pitch1 as i32;
                (*p).pitch1 = (*p).pitch2;
                (*p).pitch2 = x as u8;
            }
            if (*p).tone_ph != 0 {
                ph = *a0(&raw mut phoneme_tab).offset((*p).tone_ph as isize);
                x = (((*p).pitch1 as i32) + ((*p).pitch2 as i32)) / 2;
                (*p).pitch2 = (x + ((*ph).end_type as i32)) as u8;
                (*p).pitch1 = (x + ((*ph).start_type as i32)) as u8;
            }
            if (((*syl_).flags as i32) & SYL_EMPHASIS) != 0 {
                (*p).stresslevel = (((*p).stresslevel as i32) | 8) as u8;
            }
            st_ix += 1;
        }
        ix += 1;
    }
}
