// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/mnemonics.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2014 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2013-2017 Reece H. Dunn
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
#[allow(unused_imports)] use super::intonation::*;
#[allow(unused_imports)] use super::klatt::*;
#[allow(unused_imports)] use super::langopts::*;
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




/// mnemonics.cpp:28
pub unsafe fn LookupMnem(mut table: *mut MNEM_TAB, mut string: *mut i8) -> i32 {
    while !((*table).mnem).is_null() {
        if (!string.is_null()) && (strcmp(string, (*table).mnem) == 0) {
            return (*table).value;
        }
        table = table.offset(1);
    }
    return (*table).value;
}

/// mnemonics.cpp:38
pub unsafe fn LookupMnemName(mut table: *mut MNEM_TAB, mut value: i32) -> *mut i8 {
    while !((*table).mnem).is_null() {
        if (*table).value == value {
            return (*table).mnem;
        }
        table = table.offset(1);
    }
    return c!("");
}
