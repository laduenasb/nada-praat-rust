// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/proplist.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2017-2018 Reece H. Dunn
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
#[allow(unused_imports)] use super::mnemonics::*;
#[allow(unused_imports)] use super::numbers::*;
#[allow(unused_imports)] use super::phoneme::*;
#[allow(unused_imports)] use super::phonemelist::*;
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




/// proplist.cpp:23
unsafe fn properties_Cc(mut c: u32) -> u64 {
    if (c >= 0x0009) && (c <= 0x000d) {
        return UCD_PROPERTY_WHITE_SPACE | UCD_PROPERTY_PATTERN_WHITE_SPACE;
    }
    if c == 0x0085 {
        return UCD_PROPERTY_WHITE_SPACE | UCD_PROPERTY_PATTERN_WHITE_SPACE;
    }
    return 0;
}

/// proplist.cpp:30
unsafe fn properties_Cf(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            if c == 0x00ad {
                return UCD_PROPERTY_HYPHEN;
            }
        }
        1536 => {
            if (c >= 0x0600) && (c <= 0x0605) {
                return UCD_PROPERTY_PREPENDED_CONCATENATION_MARK;
            }
            if c == 0x061c {
                return UCD_PROPERTY_BIDI_CONTROL;
            }
            if c == 0x06dd {
                return UCD_PROPERTY_PREPENDED_CONCATENATION_MARK;
            }
        }
        1792 => {
            if c == 0x070f {
                return UCD_PROPERTY_PREPENDED_CONCATENATION_MARK;
            }
        }
        2048 => {
            if c == 0x08e2 {
                return UCD_PROPERTY_PREPENDED_CONCATENATION_MARK;
            }
        }
        8192 => {
            if c == 0x200c {
                return UCD_PROPERTY_JOIN_CONTROL | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x200d {
                return UCD_PROPERTY_JOIN_CONTROL | UCD_PROPERTY_EMOJI_COMPONENT;
            }
            if (c >= 0x200e) && (c <= 0x200f) {
                return UCD_PROPERTY_BIDI_CONTROL | UCD_PROPERTY_PATTERN_WHITE_SPACE;
            }
            if (c >= 0x202a) && (c <= 0x202e) {
                return UCD_PROPERTY_BIDI_CONTROL;
            }
            if (c >= 0x2061) && (c <= 0x2064) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x2066) && (c <= 0x2069) {
                return UCD_PROPERTY_BIDI_CONTROL;
            }
            if (c >= 0x206a) && (c <= 0x206f) {
                return UCD_PROPERTY_DEPRECATED;
            }
        }
        69632 => {
            if c == 0x0110bd {
                return UCD_PROPERTY_PREPENDED_CONCATENATION_MARK;
            }
            if c == 0x0110cd {
                return UCD_PROPERTY_PREPENDED_CONCATENATION_MARK;
            }
        }
        917504 => {
            if c == 0x0e0001 {
                return UCD_PROPERTY_DEPRECATED;
            }
            if c == 0x0e0021 {
                return (UCD_PROPERTY_OTHER_GRAPHEME_EXTEND | UCD_PROPERTY_EMOJI_COMPONENT) | ESPEAKNG_PROPERTY_EXCLAMATION_MARK;
            }
            if c == 0x0e002c {
                return (UCD_PROPERTY_OTHER_GRAPHEME_EXTEND | UCD_PROPERTY_EMOJI_COMPONENT) | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x0e002e {
                return (UCD_PROPERTY_OTHER_GRAPHEME_EXTEND | UCD_PROPERTY_EMOJI_COMPONENT) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0x0e003a {
                return (UCD_PROPERTY_OTHER_GRAPHEME_EXTEND | UCD_PROPERTY_EMOJI_COMPONENT) | ESPEAKNG_PROPERTY_COLON;
            }
            if c == 0x0e003b {
                return (UCD_PROPERTY_OTHER_GRAPHEME_EXTEND | UCD_PROPERTY_EMOJI_COMPONENT) | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if c == 0x0e003f {
                return (UCD_PROPERTY_OTHER_GRAPHEME_EXTEND | UCD_PROPERTY_EMOJI_COMPONENT) | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if (c >= 0x0e0020) && (c <= 0x0e007f) {
                return UCD_PROPERTY_OTHER_GRAPHEME_EXTEND | UCD_PROPERTY_EMOJI_COMPONENT;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:75
unsafe fn properties_Cn(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        8192 => {
            if c == 0x2065 {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
        }
        9216 => {
            if (c >= 0x2427) && (c <= 0x243f) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x244b) && (c <= 0x245f) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        11008 => {
            if (c >= 0x2b74) && (c <= 0x2b75) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x2b96) && (c <= 0x2b97) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x2bba) && (c <= 0x2bbc) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2bc9 {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x2bd3) && (c <= 0x2beb) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x2bf0) && (c <= 0x2bff) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        11776 => {
            if (c >= 0x2e45) && (c <= 0x2e7f) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        64768 => {
            if (c >= 0xfdd0) && (c <= 0xfdef) {
                return UCD_PROPERTY_NONCHARACTER_CODE_POINT;
            }
        }
        65280 => {
            if (c >= 0xfff0) && (c <= 0xfff8) {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
        }
        126976 | 127232 | 127488 | 127744 | 128000 | 128256 | 128512 | 128768 | 129024 | 129280 | 129536 | 129792 | 130048 | 130304 | 130560 | 130816 => {
            if c >= 0x1fffe {
                return UCD_PROPERTY_NONCHARACTER_CODE_POINT;
            }
            return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
        }
        917504 => {
            if c == 0xe0000 {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
            if (c >= 0xe0002) && (c <= 0xe001f) {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
            if (c >= 0xe0080) && (c <= 0xe00ff) {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
        }
        917760 => {
            if c >= 0xe01f0 {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
        }
        918016 | 918272 | 918528 | 918784 | 919040 | 919296 | 919552 | 919808 | 920064 | 920320 | 920576 | 920832 | 921088 | 921344 => {
            return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
        }
        _ => {}
    }
    if (c & 0x0000ffff) >= 0xfffe {
        return UCD_PROPERTY_NONCHARACTER_CODE_POINT;
    }
    return 0;
}

/// proplist.cpp:149
unsafe fn properties_Ll(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            if (c >= 0x0061) && (c <= 0x0066) {
                return UCD_PROPERTY_HEX_DIGIT | UCD_PROPERTY_ASCII_HEX_DIGIT;
            }
            if (c >= 0x0069) && (c <= 0x006a) {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
        }
        256 => {
            if c == 0x012f {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
            if c == 0x0149 {
                return UCD_PROPERTY_DEPRECATED;
            }
        }
        512 => {
            if c == 0x0249 {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
            if c == 0x0268 {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
            if c == 0x029d {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
        }
        768 => {
            if (c >= 0x03d0) && (c <= 0x03d2) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x03d5 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x03f0) && (c <= 0x03f1) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x03f3 {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x03f4) && (c <= 0x03f5) {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        1024 => {
            if c == 0x0456 {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
            if c == 0x0458 {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
        }
        7424 => {
            if c == 0x1d96 {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
        }
        7680 => {
            if c == 0x1e2d {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
            if c == 0x1ecb {
                return UCD_PROPERTY_SOFT_DOTTED;
            }
        }
        8448 => {
            if (c >= 0x210a) && (c <= 0x2113) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x212f) && (c <= 0x2131) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x2133) && (c <= 0x2134) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x2139 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x213c) && (c <= 0x213f) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x2145) && (c <= 0x2147) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x2148) && (c <= 0x2149) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
        }
        65280 => {
            if (c >= 0xff41) && (c <= 0xff46) {
                return UCD_PROPERTY_HEX_DIGIT;
            }
        }
        119808 => {
            if (c >= 0x01d422) && (c <= 0x01d423) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x01d400) && (c <= 0x01d454) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d456) && (c <= 0x01d457) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x01d48a) && (c <= 0x01d48b) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x01d458) && (c <= 0x01d49c) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d4ae) && (c <= 0x01d4b9) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x01d4bb {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d4be) && (c <= 0x01d4bf) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x01d4bd) && (c <= 0x01d4c3) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d4f2) && (c <= 0x01d4f3) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if c >= 0x01d4c5 {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        120064 => {
            if c <= 0x01d505 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d526) && (c <= 0x01d527) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x01d51e) && (c <= 0x01d539) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d55a) && (c <= 0x01d55b) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x01d58e) && (c <= 0x01d58f) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x01d5c2) && (c <= 0x01d5c3) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x01d5f6) && (c <= 0x01d5f7) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if c >= 0x01d552 {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        120320 => {
            if (c >= 0x01d62a) && (c <= 0x01d62b) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x01d65e) && (c <= 0x01d65f) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x01d692) && (c <= 0x01d693) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_SOFT_DOTTED;
            }
            if c <= 0x01d6a5 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d6c2) && (c <= 0x01d6da) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d6dc) && (c <= 0x01d6fa) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c >= 0x01d6fc {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        120576 => {
            if c <= 0x01d714 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d716) && (c <= 0x01d734) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d736) && (c <= 0x01d74e) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d750) && (c <= 0x01d76e) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d770) && (c <= 0x01d788) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d78a) && (c <= 0x01d7a8) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d7aa) && (c <= 0x01d7c2) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d7c4) && (c <= 0x01d7cb) {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:242
unsafe fn properties_Lm(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        512 => {
            if c == 0x02b2 {
                return (UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_LOWERCASE) | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x02b0) && (c <= 0x02b8) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_LOWERCASE;
            }
            if (c >= 0x02b9) && (c <= 0x02bf) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x02c0) && (c <= 0x02c1) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_LOWERCASE;
            }
            if (c >= 0x02c6) && (c <= 0x02cf) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x02d0) && (c <= 0x02d1) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_EXTENDER;
            }
            if (c >= 0x02e0) && (c <= 0x02e4) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_LOWERCASE;
            }
            if c == 0x02ec {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x02ee {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        768 => {
            if c == 0x0374 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x037a {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_LOWERCASE;
            }
        }
        1280 => {
            if c == 0x0559 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        1536 => {
            if c == 0x0640 {
                return UCD_PROPERTY_EXTENDER;
            }
            if (c >= 0x06e5) && (c <= 0x06e6) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        1792 => {
            if (c >= 0x07f4) && (c <= 0x07f5) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x07fa {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        2304 => {
            if c == 0x0971 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        3584 => {
            if c == 0x0e46 {
                return UCD_PROPERTY_EXTENDER;
            }
            if c == 0x0ec6 {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        6144 => {
            if c == 0x1843 {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        6656 => {
            if c == 0x1aa7 {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        7168 => {
            if c == 0x1c7b {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_EXTENDER;
            }
            if (c >= 0x1c78) && (c <= 0x1c7d) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        7424 => {
            if c == 0x1d62 {
                return (UCD_PROPERTY_OTHER_LOWERCASE | UCD_PROPERTY_DIACRITIC) | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x1d2c) && (c <= 0x1d6a) {
                return UCD_PROPERTY_OTHER_LOWERCASE | UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x1d78 {
                return UCD_PROPERTY_OTHER_LOWERCASE;
            }
            if c == 0x1da4 {
                return UCD_PROPERTY_OTHER_LOWERCASE | UCD_PROPERTY_SOFT_DOTTED;
            }
            if c == 0x1da8 {
                return UCD_PROPERTY_OTHER_LOWERCASE | UCD_PROPERTY_SOFT_DOTTED;
            }
            if (c >= 0x1d9b) && (c <= 0x1dbf) {
                return UCD_PROPERTY_OTHER_LOWERCASE;
            }
        }
        8192 => {
            if c == 0x2071 {
                return UCD_PROPERTY_OTHER_LOWERCASE | UCD_PROPERTY_SOFT_DOTTED;
            }
            if c == 0x207f {
                return UCD_PROPERTY_OTHER_LOWERCASE;
            }
            if (c >= 0x2090) && (c <= 0x209c) {
                return UCD_PROPERTY_OTHER_LOWERCASE;
            }
        }
        11264 => {
            if c == 0x2c7c {
                return UCD_PROPERTY_OTHER_LOWERCASE | UCD_PROPERTY_SOFT_DOTTED;
            }
            if c == 0x2c7d {
                return UCD_PROPERTY_OTHER_LOWERCASE;
            }
        }
        11776 => {
            if c == 0x2e2f {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        12288 => {
            if c == 0x3005 {
                return UCD_PROPERTY_EXTENDER;
            }
            if (c >= 0x3031) && (c <= 0x3035) {
                return UCD_PROPERTY_EXTENDER;
            }
            if (c >= 0x309d) && (c <= 0x309e) {
                return UCD_PROPERTY_EXTENDER;
            }
            if c == 0x30fc {
                return UCD_PROPERTY_EXTENDER | UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x30fd) && (c <= 0x30fe) {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        40960 => {
            if c == 0xa015 {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        42496 => {
            if c == 0xa60c {
                return UCD_PROPERTY_EXTENDER;
            }
            if c == 0xa67f {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0xa69c) && (c <= 0xa69d) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_LOWERCASE;
            }
        }
        42752 => {
            if (c >= 0xa717) && (c <= 0xa71f) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0xa770 {
                return UCD_PROPERTY_OTHER_LOWERCASE;
            }
            if c == 0xa788 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0xa7f8) && (c <= 0xa7f9) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_LOWERCASE;
            }
        }
        43264 => {
            if c == 0xa9cf {
                return UCD_PROPERTY_EXTENDER;
            }
            if c == 0xa9e6 {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        43520 => {
            if c == 0xaa70 {
                return UCD_PROPERTY_EXTENDER;
            }
            if c == 0xaadd {
                return UCD_PROPERTY_EXTENDER;
            }
            if (c >= 0xaaf3) && (c <= 0xaaf4) {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        43776 => {
            if (c >= 0xab5c) && (c <= 0xab5f) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_LOWERCASE;
            }
        }
        65280 => {
            if c == 0xff70 {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_EXTENDER;
            }
            if (c >= 0xff9e) && (c <= 0xff9f) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
        }
        92928 => {
            if (c >= 0x016b42) && (c <= 0x016b43) {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        93952 => {
            if (c >= 0x016f93) && (c <= 0x016f9f) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x016fe0) && (c <= 0x016fe1) {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:357
unsafe fn properties_Lo(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            if c == 0x00aa {
                return UCD_PROPERTY_OTHER_LOWERCASE;
            }
            if c == 0x00ba {
                return UCD_PROPERTY_OTHER_LOWERCASE;
            }
        }
        1536 => {
            if c == 0x0673 {
                return UCD_PROPERTY_DEPRECATED;
            }
        }
        3584 => {
            if (c >= 0x0e40) && (c <= 0x0e44) {
                return UCD_PROPERTY_LOGICAL_ORDER_EXCEPTION;
            }
            if c == 0x0eaf {
                return ESPEAKNG_PROPERTY_ELLIPSIS;
            }
            if (c >= 0x0ec0) && (c <= 0x0ec4) {
                return UCD_PROPERTY_LOGICAL_ORDER_EXCEPTION;
            }
        }
        4352 => {
            if (c >= 0x115f) && (c <= 0x1160) {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
        }
        5888 => {
            if (c >= 0x17a3) && (c <= 0x17a4) {
                return UCD_PROPERTY_DEPRECATED;
            }
        }
        6400 => {
            if (c >= 0x19b5) && (c <= 0x19b7) {
                return UCD_PROPERTY_LOGICAL_ORDER_EXCEPTION;
            }
            if c == 0x19ba {
                return UCD_PROPERTY_LOGICAL_ORDER_EXCEPTION;
            }
        }
        8448 => {
            if (c >= 0x2135) && (c <= 0x2138) {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        12288 => {
            if c == 0x3006 {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
        }
        12544 => {
            if c == 0x3164 {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
        }
        43520 => {
            if (c >= 0xaab5) && (c <= 0xaab6) {
                return UCD_PROPERTY_LOGICAL_ORDER_EXCEPTION;
            }
            if c == 0xaab9 {
                return UCD_PROPERTY_LOGICAL_ORDER_EXCEPTION;
            }
            if (c >= 0xaabb) && (c <= 0xaabc) {
                return UCD_PROPERTY_LOGICAL_ORDER_EXCEPTION;
            }
            if c == 0xaac0 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0xaac2 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        64000 => {
            if (c >= 0xfa0e) && (c <= 0xfa0f) {
                return UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if c == 0xfa11 {
                return UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if (c >= 0xfa13) && (c <= 0xfa14) {
                return UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if c == 0xfa1f {
                return UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if c == 0xfa21 {
                return UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if (c >= 0xfa23) && (c <= 0xfa24) {
                return UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if (c >= 0xfa27) && (c <= 0xfa29) {
                return UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
        }
        65280 => {
            if c == 0xffa0 {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
        }
        68864 => {
            if c == 0x10d22 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x10d23 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        100096 => {
            if (c >= 0x187ed) && (c <= 0x187f1) {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
        }
        70400 => {
            if c == 0x1135d {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        126464 => {
            return UCD_PROPERTY_OTHER_MATH;
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:427
unsafe fn properties_Lo_ideographic(mut c: u32) -> u64 {
    match c & 0xffff0000 {
        0 => {
            if (c >= 0x3400) && (c <= 0x4db5) {
                return UCD_PROPERTY_IDEOGRAPHIC | UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if (c >= 0x4e00) && (c <= 0x9fef) {
                return UCD_PROPERTY_IDEOGRAPHIC | UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if (c >= 0xf900) && (c <= 0xfa6d) {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
            if (c >= 0xfa70) && (c <= 0xfad9) {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
        }
        65536 => {
            if (c >= 0x017000) && (c <= 0x0187ec) {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
            if (c >= 0x018800) && (c <= 0x018af2) {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
            if (c >= 0x01b170) && (c <= 0x01b2fb) {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
        }
        131072 => {
            if (c >= 0x020000) && (c <= 0x02a6d6) {
                return UCD_PROPERTY_IDEOGRAPHIC | UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if (c >= 0x02a700) && (c <= 0x02b734) {
                return UCD_PROPERTY_IDEOGRAPHIC | UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if (c >= 0x02b740) && (c <= 0x02b81d) {
                return UCD_PROPERTY_IDEOGRAPHIC | UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if (c >= 0x02b820) && (c <= 0x02cea1) {
                return UCD_PROPERTY_IDEOGRAPHIC | UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if (c >= 0x02ceb0) && (c <= 0x02ebe0) {
                return UCD_PROPERTY_IDEOGRAPHIC | UCD_PROPERTY_UNIFIED_IDEOGRAPH;
            }
            if (c >= 0x02f800) && (c <= 0x02fa1d) {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:454
unsafe fn properties_Lu(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            if (c >= 0x0041) && (c <= 0x0046) {
                return UCD_PROPERTY_HEX_DIGIT | UCD_PROPERTY_ASCII_HEX_DIGIT;
            }
        }
        768 => {
            if (c >= 0x03d0) && (c <= 0x03d2) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x03f4) && (c <= 0x03f5) {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        65280 => {
            if (c >= 0xff21) && (c <= 0xff26) {
                return UCD_PROPERTY_HEX_DIGIT;
            }
        }
        8448 => {
            if c == 0x2102 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x2107 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x210a) && (c <= 0x2113) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x2115 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x2119) && (c <= 0x211d) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x2124 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x2128 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x212c) && (c <= 0x212d) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x212f) && (c <= 0x2131) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x2133) && (c <= 0x2134) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x213c) && (c <= 0x213f) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x2145) && (c <= 0x2149) {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        119808 => {
            if (c >= 0x01d400) && (c <= 0x01d454) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d456) && (c <= 0x01d49c) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d49e) && (c <= 0x01d49f) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x01d4a2 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d4a5) && (c <= 0x01d4a6) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d4a9) && (c <= 0x01d4ac) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d4ae) && (c <= 0x01d4b9) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c >= 0x01d4c5 {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        120064 => {
            if c <= 0x01d505 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d507) && (c <= 0x01d50a) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d50d) && (c <= 0x01d514) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d516) && (c <= 0x01d51c) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d51e) && (c <= 0x01d539) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d53b) && (c <= 0x01d53e) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d540) && (c <= 0x01d544) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x01d546 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d54a) && (c <= 0x01d550) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c >= 0x01d552 {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        120320 => {
            if c <= 0x01d6a5 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d6a8) && (c <= 0x01d6c0) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d6dc) && (c <= 0x01d6fa) {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        120576 => {
            if (c >= 0x01d716) && (c <= 0x01d734) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d750) && (c <= 0x01d76e) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d78a) && (c <= 0x01d7a8) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x01d7c4) && (c <= 0x01d7cb) {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:519
unsafe fn properties_Mc(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        2304 => {
            if c == 0x09be {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x09d7 {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
        }
        2816 => {
            if c == 0x0b3e {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x0b57 {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x0bbe {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x0bd7 {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
        }
        3072 => {
            if c == 0x0cc2 {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if (c >= 0x0cd5) && (c <= 0x0cd6) {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
        }
        3328 => {
            if c == 0x0d3e {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x0d57 {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x0dcf {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x0ddf {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
        }
        3840 => {
            if (c >= 0x0f3e) && (c <= 0x0f3f) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        4096 => {
            if (c >= 0x102b) && (c <= 0x102c) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1031 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1038 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x103b) && (c <= 0x103c) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1056) && (c <= 0x1057) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1062 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1067) && (c <= 0x1068) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1083) && (c <= 0x1084) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1087) && (c <= 0x108c) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x108f {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x109a) && (c <= 0x109b) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x109c {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            return 0;
        }
        6912 => {
            if c == 0x1b04 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1b35 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1b3b {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1b3d) && (c <= 0x1b41) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1b43 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1b44 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x1b82 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1ba1 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1ba6) && (c <= 0x1ba7) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1baa {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x1be7 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1bea) && (c <= 0x1bec) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1bee {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            return 0;
        }
        7168 => {
            if c == 0x1ce1 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x1cf7 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        12288 => {
            if (c >= 0x302e) && (c <= 0x302f) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
        }
        43264 => {
            if c == 0xa953 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0xa9c0 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        43520 => {
            if c == 0xaa7b {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0xaa7d {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        43776 => {
            if c == 0xabec {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        69888 => {
            if c == 0x0111c0 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        70144 => {
            if c == 0x011235 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        70400 => {
            if c == 0x01133e {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x01134d {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x011357 {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
        }
        70656 => {
            if c == 0x0114b0 {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x0114bd {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
        }
        70912 => {
            if c == 0x0115af {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
        }
        71168 => {
            if c == 0x0116b6 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        119040 => {
            if c == 0x01d165 {
                return UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
            if c == 0x01d166 {
                return 0;
            }
            if c == 0x01d16d {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x01d16e) && (c <= 0x01d172) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_GRAPHEME_EXTEND;
            }
        }
        _ => {}
    }
    return UCD_PROPERTY_OTHER_ALPHABETIC;
}

/// proplist.cpp:624
unsafe fn properties_Me(mut c: u32) -> u64 {
    if c == 0x20e3 {
        return UCD_PROPERTY_EMOJI_COMPONENT;
    }
    return 0;
}

/// proplist.cpp:630
unsafe fn properties_Mn(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        768 => {
            if (c >= 0x0300) && (c <= 0x0344) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0345 {
                return (UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC) | UCD_PROPERTY_OTHER_LOWERCASE;
            }
            if (c >= 0x0346) && (c <= 0x034e) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x034f {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
            if (c >= 0x0350) && (c <= 0x0357) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x035d) && (c <= 0x0362) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        1024 => {
            if (c >= 0x0483) && (c <= 0x0487) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        1280 => {
            if (c >= 0x0591) && (c <= 0x05a1) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x05a3) && (c <= 0x05af) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x05b0) && (c <= 0x05bd) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x05bf {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x05c1) && (c <= 0x05c2) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x05c4 {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x05c5 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x05c7 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        1536 => {
            if (c >= 0x0610) && (c <= 0x061a) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x064b) && (c <= 0x0652) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0653) && (c <= 0x0656) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0657 {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0658 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0659) && (c <= 0x065f) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0670 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x06d6) && (c <= 0x06dc) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x06df) && (c <= 0x06e0) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x06e1) && (c <= 0x06e4) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x06e7) && (c <= 0x06e8) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x06ea) && (c <= 0x06ec) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x06ed {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        1792 => {
            if c == 0x0711 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0730) && (c <= 0x073f) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0740) && (c <= 0x074a) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x07a6) && (c <= 0x07b0) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x07eb) && (c <= 0x07f3) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        2048 => {
            if (c >= 0x0816) && (c <= 0x0817) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0818) && (c <= 0x0819) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x081b) && (c <= 0x0823) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0825) && (c <= 0x0827) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0829) && (c <= 0x082c) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x08d4) && (c <= 0x08df) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x08e3) && (c <= 0x08e9) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x08ea) && (c <= 0x08ef) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x08f0) && (c <= 0x08fe) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x08ff {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        2304 => {
            if c <= 0x0902 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x093a {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x093c {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0941) && (c <= 0x0948) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x094d {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0951) && (c <= 0x0954) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0955) && (c <= 0x0957) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0962) && (c <= 0x0963) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0981 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x09bc {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x09c1) && (c <= 0x09c4) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x09cd {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x09e2) && (c <= 0x09e3) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        2560 => {
            if (c >= 0x0a01) && (c <= 0x0a02) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0a3c {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0a41) && (c <= 0x0a42) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0a47) && (c <= 0x0a48) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0a4b) && (c <= 0x0a4c) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0a4d {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0a51 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0a70) && (c <= 0x0a71) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0a75 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0a81) && (c <= 0x0a82) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0abc {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0ac1) && (c <= 0x0ac5) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0ac7) && (c <= 0x0ac8) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0acd {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0ae2) && (c <= 0x0ae3) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0afa) && (c <= 0x0afc) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0afd) && (c <= 0x0aff) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        2816 => {
            if c == 0x0b01 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0b3c {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0b3f {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0b41) && (c <= 0x0b44) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0b4d {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0b56 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0b62) && (c <= 0x0b63) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0b82 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0bc0 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0bcd {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        3072 => {
            if c == 0x0c00 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0c3e) && (c <= 0x0c40) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0c46) && (c <= 0x0c48) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0c4a) && (c <= 0x0c4c) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0c4d {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0c55) && (c <= 0x0c56) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0c62) && (c <= 0x0c63) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0c81 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0cbc {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0cbf {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0cc6 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0ccc {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0ccd {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0ce2) && (c <= 0x0ce3) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        3328 => {
            if (c >= 0x0d00) && (c <= 0x0d01) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0d3b) && (c <= 0x0d3c) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0d41) && (c <= 0x0d44) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0d4d {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0d62) && (c <= 0x0d63) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0dca {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0dd2) && (c <= 0x0dd4) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0dd6 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        3584 => {
            if c == 0x0e31 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0e34) && (c <= 0x0e3a) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0e47) && (c <= 0x0e4c) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0e4d {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0e4e {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0eb1 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0eb4) && (c <= 0x0eb9) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0ebb) && (c <= 0x0ebc) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0ec8) && (c <= 0x0ecc) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0ecd {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        3840 => {
            if (c >= 0x0f18) && (c <= 0x0f19) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0f35 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0f37 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0f39 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x0f77 {
                return UCD_PROPERTY_DEPRECATED | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0f79 {
                return UCD_PROPERTY_DEPRECATED | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0f71) && (c <= 0x0f7e) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0f80) && (c <= 0x0f81) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0f82) && (c <= 0x0f84) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0f86) && (c <= 0x0f87) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0f8d) && (c <= 0x0f97) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0f99) && (c <= 0x0fbc) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0fc6 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        4096 => {
            if (c >= 0x102d) && (c <= 0x1030) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1032) && (c <= 0x1036) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1037 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1039) && (c <= 0x103a) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x103d) && (c <= 0x103e) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1058) && (c <= 0x1059) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x105e) && (c <= 0x1060) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1071) && (c <= 0x1074) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1082 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1085) && (c <= 0x1086) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x108d {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x109d {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        4864 => {
            if c == 0x135f {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        5888 => {
            if (c >= 0x1712) && (c <= 0x1713) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1732) && (c <= 0x1733) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1752) && (c <= 0x1753) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1772) && (c <= 0x1773) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x17b4) && (c <= 0x17b5) {
                return UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT;
            }
            if (c >= 0x17b7) && (c <= 0x17bd) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x17c6 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x17c9) && (c <= 0x17d3) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x17dd {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        6144 => {
            if (c >= 0x180b) && (c <= 0x180d) {
                return UCD_PROPERTY_VARIATION_SELECTOR;
            }
            if (c >= 0x1885) && (c <= 0x1886) {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_ID_START;
            }
            if c == 0x18a9 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        6400 => {
            if (c >= 0x1920) && (c <= 0x1922) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1927) && (c <= 0x1928) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1932 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1939) && (c <= 0x193b) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        6656 => {
            if (c >= 0x1a17) && (c <= 0x1a18) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1a1b {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1a56 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1a58) && (c <= 0x1a5e) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1a62 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1a65) && (c <= 0x1a6c) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1a73) && (c <= 0x1a74) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1a75) && (c <= 0x1a7c) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x1a7f {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1ab0) && (c <= 0x1abd) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        6912 => {
            if (c >= 0x1b00) && (c <= 0x1b03) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1b34 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1b36) && (c <= 0x1b3a) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1b3c {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1b42 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1b6b) && (c <= 0x1b73) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1b80) && (c <= 0x1b81) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1ba2) && (c <= 0x1ba5) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1ba8) && (c <= 0x1ba9) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1bab {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1bac) && (c <= 0x1bad) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1be8) && (c <= 0x1be9) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1bed {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1bef) && (c <= 0x1bf1) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        7168 => {
            if (c >= 0x1c2c) && (c <= 0x1c33) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x1c36 {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_EXTENDER;
            }
            if c == 0x1c37 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1cd0) && (c <= 0x1cd2) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1cd4) && (c <= 0x1ce0) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1ce2) && (c <= 0x1ce8) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x1ced {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x1cf4 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1cf8) && (c <= 0x1cf9) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        7424 => {
            if (c >= 0x1dc4) && (c <= 0x1dcf) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1de7) && (c <= 0x1df4) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x1df5) && (c <= 0x1df9) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1dfd) && (c <= 0x1dff) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        8192 => {
            if (c >= 0x20d0) && (c <= 0x20dc) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x20e1 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x20e5) && (c <= 0x20e6) {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x20eb) && (c <= 0x20ef) {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        11264 => {
            if (c >= 0x2cef) && (c <= 0x2cf1) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        11520 => {
            if (c >= 0x2de0) && (c <= 0x2dff) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        12288 => {
            if (c >= 0x302a) && (c <= 0x302d) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x3099) && (c <= 0x309a) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        42496 => {
            if c == 0xa66f {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0xa674) && (c <= 0xa67b) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0xa67c) && (c <= 0xa67d) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0xa69e) && (c <= 0xa69f) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0xa6f0) && (c <= 0xa6f1) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        43008 => {
            if (c >= 0xa825) && (c <= 0xa826) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xa8c4 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0xa8c5 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0xa8e0) && (c <= 0xa8f1) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        43264 => {
            if (c >= 0xa926) && (c <= 0xa92a) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0xa92b) && (c <= 0xa92d) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0xa947) && (c <= 0xa951) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0xa980) && (c <= 0xa982) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xa9b3 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0xa9b6) && (c <= 0xa9b9) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xa9bc {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xa9e5 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        43520 => {
            if (c >= 0xaa29) && (c <= 0xaa2e) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0xaa31) && (c <= 0xaa32) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0xaa35) && (c <= 0xaa36) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xaa43 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xaa4c {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xaa7c {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0xaab0 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0xaab2) && (c <= 0xaab4) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0xaab7) && (c <= 0xaab8) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xaabe {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xaabf {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0xaac1 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0xaaec) && (c <= 0xaaed) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xaaf6 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        43776 => {
            if c == 0xabe5 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xabe8 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0xabed {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        64256 => {
            if c == 0xfb1e {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        65024 => {
            if (c >= 0xfe00) && (c <= 0xfe0e) {
                return UCD_PROPERTY_VARIATION_SELECTOR;
            }
            if c == 0xfe0f {
                return UCD_PROPERTY_VARIATION_SELECTOR | UCD_PROPERTY_EMOJI_COMPONENT;
            }
            if (c >= 0xfe20) && (c <= 0xfe2f) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        66048 => {
            if c == 0x0102e0 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        66304 => {
            if (c >= 0x010376) && (c <= 0x01037a) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        68096 => {
            if (c >= 0x010a01) && (c <= 0x010a03) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x010a05) && (c <= 0x010a06) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x010a0c) && (c <= 0x010a0f) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x010ae5) && (c <= 0x010ae6) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        68864 => {
            if (c >= 0x010d24) && (c <= 0x010d27) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        69376 => {
            if (c >= 0x010f46) && (c <= 0x010f50) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        69632 => {
            if c == 0x011001 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011038) && (c <= 0x011045) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0110b3) && (c <= 0x0110b6) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0110b9) && (c <= 0x0110ba) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        69888 => {
            if (c >= 0x011100) && (c <= 0x011102) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011127) && (c <= 0x01112b) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x01112d) && (c <= 0x011132) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011133) && (c <= 0x011134) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x011173 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x011180) && (c <= 0x011181) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0111b6) && (c <= 0x0111be) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0111ca) && (c <= 0x0111cc) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        70144 => {
            if (c >= 0x01122f) && (c <= 0x011231) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011234 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011236 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x011237 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x01123e {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0112df {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0112e3) && (c <= 0x0112e8) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0112e9) && (c <= 0x0112ea) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        70400 => {
            if (c >= 0x011300) && (c <= 0x011301) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x01133c {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x011340 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011366) && (c <= 0x01136c) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x011370) && (c <= 0x011374) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        70656 => {
            if (c >= 0x011438) && (c <= 0x01143f) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011442 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x011443) && (c <= 0x011444) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011446 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0114b3) && (c <= 0x0114b8) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0114ba {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0114bf) && (c <= 0x0114c0) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0114c2) && (c <= 0x0114c3) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        70912 => {
            if (c >= 0x0115b2) && (c <= 0x0115b5) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0115bc) && (c <= 0x0115bd) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0115bf) && (c <= 0x0115c0) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0115dc) && (c <= 0x0115dd) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        71168 => {
            if (c >= 0x011633) && (c <= 0x01163a) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x01163d {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x01163f {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x011640 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0116ab {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0116ad {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x0116b0) && (c <= 0x0116b5) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x0116b7 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        71424 => {
            if (c >= 0x01171d) && (c <= 0x01171f) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011722) && (c <= 0x011725) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011727) && (c <= 0x01172a) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x01172b {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        71680 => {
            if (c >= 0x01182f) && (c <= 0x011838) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011839) && (c <= 0x01183a) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        72192 => {
            if (c >= 0x011a01) && (c <= 0x011a0a) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011a34 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x011a35) && (c <= 0x011a3e) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011a47 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x011a51) && (c <= 0x011a5b) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011a8a) && (c <= 0x011a96) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011a98 {
                return UCD_PROPERTY_EXTENDER;
            }
            if c == 0x011a99 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        72704 => {
            if (c >= 0x011c30) && (c <= 0x011c36) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011c38) && (c <= 0x011c3d) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011c3f {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x011c92) && (c <= 0x011ca7) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011caa) && (c <= 0x011cb0) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011cb2) && (c <= 0x011cb3) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011cb5) && (c <= 0x011cb6) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        72960 => {
            if (c >= 0x011d31) && (c <= 0x011d36) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011d3a {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011d3c) && (c <= 0x011d3d) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011d3f) && (c <= 0x011d41) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011d42 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x011d43 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x011d44) && (c <= 0x011d45) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x011d47 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011d90 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011d91 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011d95 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011d97 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        73216 => {
            if c == 0x011ef3 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if c == 0x011ef4 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        92672 => {
            if (c >= 0x016af0) && (c <= 0x016af4) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        92928 => {
            if (c >= 0x016b30) && (c <= 0x016b36) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        93952 => {
            if (c >= 0x016f8f) && (c <= 0x016f92) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        113664 => {
            if c == 0x01bc9e {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        119040 => {
            if (c >= 0x01d167) && (c <= 0x01d169) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x01d17b) && (c <= 0x01d182) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x01d185) && (c <= 0x01d18b) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x01d1aa) && (c <= 0x01d1ad) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        122880 => {
            if (c >= 0x01e000) && (c <= 0x01e006) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x01e008) && (c <= 0x01e018) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x01e01b) && (c <= 0x01e021) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x01e023) && (c <= 0x01e024) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x01e026) && (c <= 0x01e02a) {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
        }
        124928 => {
            if (c >= 0x01e8d0) && (c <= 0x01e8d6) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        125184 => {
            if (c >= 0x01e944) && (c <= 0x01e946) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_EXTENDER;
            }
            if c == 0x01e947 {
                return UCD_PROPERTY_OTHER_ALPHABETIC;
            }
            if (c >= 0x01e948) && (c <= 0x01e94a) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        917760 => {
            if (c >= 0x0e0100) && (c <= 0x0e01ef) {
                return UCD_PROPERTY_VARIATION_SELECTOR;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1104
unsafe fn properties_Nd(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            if (c >= 0x0030) && (c <= 0x0039) {
                return ((UCD_PROPERTY_HEX_DIGIT | UCD_PROPERTY_ASCII_HEX_DIGIT) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EMOJI_COMPONENT;
            }
        }
        65280 => {
            if (c >= 0xff10) && (c <= 0xff19) {
                return UCD_PROPERTY_HEX_DIGIT;
            }
        }
        120576 => {
            if (c >= 0x01d7ce) && (c <= 0x01d7ff) {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1121
unsafe fn properties_Nl(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        8448 => {
            if (c >= 0x2160) && (c <= 0x216f) {
                return UCD_PROPERTY_OTHER_UPPERCASE;
            }
            if (c >= 0x2170) && (c <= 0x217f) {
                return UCD_PROPERTY_OTHER_LOWERCASE;
            }
        }
        12288 => {
            if c == 0x3007 {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
            if (c >= 0x3021) && (c <= 0x3029) {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
            if (c >= 0x3038) && (c <= 0x303a) {
                return UCD_PROPERTY_IDEOGRAPHIC;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1138
unsafe fn properties_No(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        4864 => {
            if (c >= 0x1369) && (c <= 0x1371) {
                return UCD_PROPERTY_OTHER_ID_CONTINUE;
            }
        }
        6400 => {
            if c == 0x19da {
                return UCD_PROPERTY_OTHER_ID_CONTINUE;
            }
        }
        9216 => {
            if (c >= 0x2488) && (c <= 0x249b) {
                return ESPEAKNG_PROPERTY_FULL_STOP;
            }
        }
        127232 => {
            if c == 0x01f100 {
                return ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if (c >= 0x01f101) && (c <= 0x01f10a) {
                return ESPEAKNG_PROPERTY_COMMA;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1159
unsafe fn properties_Pc(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        8192 => {
            if c == 0x2040 {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1170
unsafe fn properties_Pd(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            return (UCD_PROPERTY_DASH | UCD_PROPERTY_HYPHEN) | UCD_PROPERTY_PATTERN_SYNTAX;
        }
        1280 => {
            if c == 0x058a {
                return UCD_PROPERTY_DASH | UCD_PROPERTY_HYPHEN;
            }
        }
        6144 => {
            if c == 0x1806 {
                return UCD_PROPERTY_DASH | UCD_PROPERTY_HYPHEN;
            }
        }
        8192 => {
            if (c >= 0x2010) && (c <= 0x2011) {
                return (UCD_PROPERTY_DASH | UCD_PROPERTY_HYPHEN) | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x2013) && (c <= 0x2014) {
                return (UCD_PROPERTY_DASH | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_EXTENDED_DASH;
            }
            return UCD_PROPERTY_DASH | UCD_PROPERTY_PATTERN_SYNTAX;
        }
        11776 => {
            if c == 0x2e17 {
                return (UCD_PROPERTY_DASH | UCD_PROPERTY_HYPHEN) | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x2e3a) && (c <= 0x2e3b) {
                return (UCD_PROPERTY_DASH | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_EXTENDED_DASH;
            }
            return UCD_PROPERTY_DASH | UCD_PROPERTY_PATTERN_SYNTAX;
        }
        12288 => {
            if c == 0x301c {
                return UCD_PROPERTY_DASH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x3030 {
                return ((UCD_PROPERTY_DASH | UCD_PROPERTY_PATTERN_SYNTAX) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        65024 => {
            if (c >= 0xfe31) && (c <= 0xfe32) {
                return UCD_PROPERTY_DASH | ESPEAKNG_PROPERTY_EXTENDED_DASH;
            }
            if c == 0xfe63 {
                return (UCD_PROPERTY_DASH | UCD_PROPERTY_HYPHEN) | UCD_PROPERTY_OTHER_MATH;
            }
        }
        65280 => {
            if c == 0xff0d {
                return UCD_PROPERTY_DASH | UCD_PROPERTY_HYPHEN;
            }
        }
        _ => {}
    }
    return UCD_PROPERTY_DASH;
}

/// proplist.cpp:1205
unsafe fn properties_Pe(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        8192 => {
            if c == 0x2046 {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x207e {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x208e {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        8960 => {
            if c == 0x2309 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x230b {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x232a {
                return UCD_PROPERTY_DEPRECATED | UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        9984 => {
            if c == 0x27c6 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x27e6) && (c <= 0x27ef) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        10496 => {
            return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
        }
        11776 => {
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        12288 => {
            if c == 0x300d {
                return UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_QUOTATION_MARK;
            }
            if c == 0x300f {
                return UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_QUOTATION_MARK;
            }
            if (c >= 0x301e) && (c <= 0x301f) {
                return UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_QUOTATION_MARK;
            }
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        64768 => {
            if c == 0xfd3e {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        65024 => {
            if c == 0xfe42 {
                return UCD_PROPERTY_QUOTATION_MARK;
            }
            if c == 0xfe44 {
                return UCD_PROPERTY_QUOTATION_MARK;
            }
        }
        65280 => {
            if c == 0xff63 {
                return UCD_PROPERTY_QUOTATION_MARK;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1248
unsafe fn properties_Pf(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 | 8192 => {
            return UCD_PROPERTY_QUOTATION_MARK | UCD_PROPERTY_PATTERN_SYNTAX;
        }
        11776 => {
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1261
unsafe fn properties_Pi(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 | 8192 => {
            return UCD_PROPERTY_QUOTATION_MARK | UCD_PROPERTY_PATTERN_SYNTAX;
        }
        11776 => {
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1274
unsafe fn properties_Po(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            if c == 0x0021 {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_EXCLAMATION_MARK;
            }
            if c == 0x0022 {
                return UCD_PROPERTY_QUOTATION_MARK | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x0023 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_PATTERN_SYNTAX) | UCD_PROPERTY_EMOJI_COMPONENT;
            }
            if c == 0x0027 {
                return UCD_PROPERTY_QUOTATION_MARK | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x002a {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_PATTERN_SYNTAX) | UCD_PROPERTY_EMOJI_COMPONENT;
            }
            if c == 0x002c {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x002e {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0x003a {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_COLON;
            }
            if c == 0x003b {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if c == 0x003f {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if c == 0x00a1 {
                return ((UCD_PROPERTY_PATTERN_SYNTAX | ESPEAKNG_PROPERTY_EXCLAMATION_MARK) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER) | ESPEAKNG_PROPERTY_INVERTED_TERMINAL_PUNCTUATION;
            }
            if c == 0x00b7 {
                return (UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_EXTENDER) | UCD_PROPERTY_OTHER_ID_CONTINUE;
            }
            if c == 0x00bf {
                return ((UCD_PROPERTY_PATTERN_SYNTAX | ESPEAKNG_PROPERTY_QUESTION_MARK) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER) | ESPEAKNG_PROPERTY_INVERTED_TERMINAL_PUNCTUATION;
            }
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        768 => {
            if c == 0x037e {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if c == 0x0387 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_OTHER_ID_CONTINUE) | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
        }
        1280 => {
            if (c >= 0x055b) && (c <= 0x055c) {
                return ESPEAKNG_PROPERTY_EXCLAMATION_MARK | ESPEAKNG_PROPERTY_PUNCTUATION_IN_WORD;
            }
            if c == 0x055d {
                return ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x055e {
                return ESPEAKNG_PROPERTY_QUESTION_MARK | ESPEAKNG_PROPERTY_PUNCTUATION_IN_WORD;
            }
            if c == 0x0589 {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0x05c3 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        1536 => {
            if c == 0x060c {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x061b {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if c == 0x061e {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x061f {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if c == 0x06d4 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
        }
        1792 => {
            if c == 0x0700 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_PARAGRAPH_SEPARATOR;
            }
            if c == 0x0701 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0x0702 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x0703 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_EXCLAMATION_MARK;
            }
            if c == 0x0704 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0x0705 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if (c >= 0x0706) && (c <= 0x0707) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COLON;
            }
            if c == 0x0708 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if c == 0x0709 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if c == 0x070a {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x070c {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x07f8 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x07f9 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_EXCLAMATION_MARK;
            }
        }
        2048 => {
            if c == 0x0837 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x0839 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x083d {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x083e {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if (c >= 0x0830) && (c <= 0x083e) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x085e {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        2304 => {
            if c == 0x0964 {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0x0965 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_PARAGRAPH_SEPARATOR;
            }
        }
        3328 => {
            if c == 0x0df4 {
                return ESPEAKNG_PROPERTY_FULL_STOP | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
        }
        3584 => {
            if (c >= 0x0e5a) && (c <= 0x0e5b) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        3840 => {
            if c == 0x0f08 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x0f0d {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_FULL_STOP) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0x0f0e {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_PARAGRAPH_SEPARATOR;
            }
            if (c >= 0x0f0e) && (c <= 0x0f12) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x0f14 {
                return ESPEAKNG_PROPERTY_COMMA;
            }
        }
        4096 => {
            if (c >= 0x104a) && (c <= 0x104b) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x10fb {
                return ESPEAKNG_PROPERTY_PARAGRAPH_SEPARATOR;
            }
        }
        4864 => {
            if c == 0x1361 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x1362 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0x1363 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x1364 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if (c >= 0x1365) && (c <= 0x1366) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COLON;
            }
            if c == 0x1367 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if c == 0x1368 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_PARAGRAPH_SEPARATOR;
            }
        }
        5632 => {
            if c == 0x166d {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x166e {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if (c >= 0x16eb) && (c <= 0x16ed) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        5888 => {
            if (c >= 0x1735) && (c <= 0x1736) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if (c >= 0x17d4) && (c <= 0x17d6) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x17da {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        6144 => {
            if c == 0x1801 {
                return ESPEAKNG_PROPERTY_ELLIPSIS;
            }
            if c == 0x1802 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x1803 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0x1804 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COLON;
            }
            if c == 0x1805 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x1808 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x1809 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0x180a {
                return UCD_PROPERTY_EXTENDER;
            }
        }
        6400 => {
            if c == 0x1944 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_EXCLAMATION_MARK;
            }
            if c == 0x1945 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
        }
        6656 => {
            if (c >= 0x1aa8) && (c <= 0x1aab) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        6912 => {
            if (c >= 0x1b5a) && (c <= 0x1b5b) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x1b5d {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if (c >= 0x1b5e) && (c <= 0x1b5f) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        7168 => {
            if (c >= 0x1c3b) && (c <= 0x1c3c) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if (c >= 0x1c3d) && (c <= 0x1c3f) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if (c >= 0x1c7e) && (c <= 0x1c7f) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x1cd3 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        8192 => {
            if c == 0x2016 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2017 {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2026 {
                return UCD_PROPERTY_PATTERN_SYNTAX | ESPEAKNG_PROPERTY_ELLIPSIS;
            }
            if (c >= 0x2020) && (c <= 0x2027) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x2032) && (c <= 0x2034) {
                return UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_OTHER_MATH;
            }
            if (c >= 0x2030) && (c <= 0x2038) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x203c {
                return ((((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_EXCLAMATION_MARK) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x203d {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x203b) && (c <= 0x203e) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x2041) && (c <= 0x2043) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2047 {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if c == 0x2048 {
                return (((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_QUESTION_MARK) | ESPEAKNG_PROPERTY_EXCLAMATION_MARK;
            }
            if c == 0x2049 {
                return (((((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_QUESTION_MARK) | ESPEAKNG_PROPERTY_EXCLAMATION_MARK) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x204f {
                return UCD_PROPERTY_PATTERN_SYNTAX | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if (c >= 0x204a) && (c <= 0x2051) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2053 {
                return UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_DASH;
            }
            if (c >= 0x2055) && (c <= 0x205e) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        11264 => {
            if c == 0x2cf9 {
                return ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if (c >= 0x2cfa) && (c <= 0x2cfb) {
                return ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if c == 0x2cfe {
                return ESPEAKNG_PROPERTY_FULL_STOP;
            }
        }
        11776 => {
            if c == 0x2e2e {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2e32 {
                return UCD_PROPERTY_PATTERN_SYNTAX | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x2e33 {
                return UCD_PROPERTY_PATTERN_SYNTAX | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0x2e34 {
                return UCD_PROPERTY_PATTERN_SYNTAX | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x2e35 {
                return UCD_PROPERTY_PATTERN_SYNTAX | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if c == 0x2e3c {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0x2e41 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x2e4c {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2e4e {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        12288 => {
            if c == 0x3001 {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_COMMA) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0x3002 {
                return (((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | UCD_PROPERTY_PATTERN_SYNTAX) | ESPEAKNG_PROPERTY_FULL_STOP) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0x3003 {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x303d {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x30fb {
                return UCD_PROPERTY_HYPHEN;
            }
        }
        41984 => {
            if c == 0xa4fe {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0xa4ff {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
        }
        42496 => {
            if c == 0xa60d {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0xa60e {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0xa60f {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if c == 0xa6f3 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0xa6f4 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COLON;
            }
            if c == 0xa6f5 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0xa6f6 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if c == 0xa6f7 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
        }
        43008 => {
            if (c >= 0xa876) && (c <= 0xa877) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if (c >= 0xa8ce) && (c <= 0xa8cf) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        43264 => {
            if c == 0xa92e {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0xa92f {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0xa9c7 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if (c >= 0xa9c8) && (c <= 0xa9c9) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        43520 => {
            if (c >= 0xaa5d) && (c <= 0xaa5f) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0xaadf {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if (c >= 0xaaf0) && (c <= 0xaaf1) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        43776 => {
            if c == 0xabeb {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        65024 => {
            if (c >= 0xfe10) && (c <= 0xfe11) {
                return ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0xfe12 {
                return ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0xfe13 {
                return ESPEAKNG_PROPERTY_COLON;
            }
            if c == 0xfe14 {
                return ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if c == 0xfe15 {
                return ESPEAKNG_PROPERTY_EXCLAMATION_MARK;
            }
            if c == 0xfe16 {
                return ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if c == 0xfe19 {
                return ESPEAKNG_PROPERTY_ELLIPSIS;
            }
            if (c >= 0xfe45) && (c <= 0xfe46) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0xfe50) && (c <= 0xfe51) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0xfe52 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0xfe54 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if c == 0xfe55 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COLON;
            }
            if c == 0xfe56 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if c == 0xfe57 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_EXCLAMATION_MARK;
            }
            if c == 0xfe61 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0xfe68 {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        65280 => {
            if c == 0xff01 {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_EXCLAMATION_MARK) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0xff02 {
                return UCD_PROPERTY_QUOTATION_MARK;
            }
            if c == 0xff07 {
                return UCD_PROPERTY_QUOTATION_MARK;
            }
            if c == 0xff0c {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0xff0e {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0xff3c {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0xff65 {
                return UCD_PROPERTY_HYPHEN;
            }
            if c == 0xff1a {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COLON) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0xff1b {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_SEMI_COLON) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0xff1f {
                return ((UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_QUESTION_MARK) | ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER;
            }
            if c == 0xff61 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0xff64 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
        }
        66304 => {
            if c == 0x01039f {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x0103d0 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        67584 => {
            if c == 0x010857 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        67840 => {
            if c == 0x01091f {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        68096 => {
            if (c >= 0x010a56) && (c <= 0x010a57) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if (c >= 0x010af0) && (c <= 0x010af5) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        68352 => {
            if (c >= 0x010b3a) && (c <= 0x010b3f) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if (c >= 0x010b99) && (c <= 0x010b9c) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        69376 => {
            if (c >= 0x10f55) && (c <= 0x10f59) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        69632 => {
            if (c >= 0x011047) && (c <= 0x011048) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if (c >= 0x011049) && (c <= 0x01104d) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if (c >= 0x0110be) && (c <= 0x0110c1) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        69888 => {
            if (c >= 0x011141) && (c <= 0x011142) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x011143 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
            if (c >= 0x0111c5) && (c <= 0x0111c6) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x0111cd {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if (c >= 0x0111de) && (c <= 0x0111df) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        70144 => {
            if c == 0x01123a {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if (c >= 0x011238) && (c <= 0x01123c) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x0112a9 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        70656 => {
            if (c >= 0x01144b) && (c <= 0x01144c) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x01144d {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x01145b {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        70912 => {
            if (c >= 0x0115c2) && (c <= 0x0115c3) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if (c >= 0x0115c4) && (c <= 0x0115c5) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if (c >= 0x0115c6) && (c <= 0x0115c8) {
                return UCD_PROPERTY_EXTENDER;
            }
            if (c >= 0x0115c9) && (c <= 0x0115d7) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        71168 => {
            if (c >= 0x011641) && (c <= 0x011642) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        71424 => {
            if (c >= 0x01173c) && (c <= 0x01173e) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        72192 => {
            if (c >= 0x011a42) && (c <= 0x011a43) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if (c >= 0x011a9b) && (c <= 0x011a9c) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if (c >= 0x011aa1) && (c <= 0x011aa2) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        72704 => {
            if (c >= 0x011c41) && (c <= 0x011c42) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x011c43 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x011c71 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        73216 => {
            if (c >= 0x11ef7) && (c <= 0x11ef8) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        74752 => {
            if (c >= 0x012471) && (c <= 0x012472) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COLON;
            }
            if (c >= 0x012470) && (c <= 0x012474) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
        }
        93696 => {
            if c == 0x016e97 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x016e98 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        92672 => {
            if (c >= 0x016a6e) && (c <= 0x016a6f) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x016af5 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
        }
        92928 => {
            if (c >= 0x016b37) && (c <= 0x016b38) {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
            if c == 0x016b39 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION;
            }
            if c == 0x016b44 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL;
            }
        }
        113664 => {
            if c == 0x01bc9f {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
        }
        121344 => {
            if c == 0x01da87 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COMMA;
            }
            if c == 0x01da88 {
                return (UCD_PROPERTY_TERMINAL_PUNCTUATION | UCD_PROPERTY_SENTENCE_TERMINAL) | ESPEAKNG_PROPERTY_FULL_STOP;
            }
            if c == 0x01da89 {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_SEMI_COLON;
            }
            if c == 0x01da8a {
                return UCD_PROPERTY_TERMINAL_PUNCTUATION | ESPEAKNG_PROPERTY_COLON;
            }
        }
        125184 => {
            if c == 0x01e95e {
                return ESPEAKNG_PROPERTY_EXCLAMATION_MARK;
            }
            if c == 0x01e95f {
                return ESPEAKNG_PROPERTY_QUESTION_MARK;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1610
unsafe fn properties_Ps(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        8192 => {
            if c == 0x201a {
                return UCD_PROPERTY_QUOTATION_MARK | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x201e {
                return UCD_PROPERTY_QUOTATION_MARK | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2045 {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x207d {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x208d {
                return UCD_PROPERTY_OTHER_MATH;
            }
        }
        8960 => {
            if c == 0x2308 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x230a {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2329 {
                return UCD_PROPERTY_DEPRECATED | UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        9984 => {
            if c == 0x27c5 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x27e6) && (c <= 0x27ef) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        10496 => {
            return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
        }
        11776 => {
            if c == 0x2e42 {
                return UCD_PROPERTY_QUOTATION_MARK | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        12288 => {
            if c == 0x300c {
                return UCD_PROPERTY_QUOTATION_MARK | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x300e {
                return UCD_PROPERTY_QUOTATION_MARK | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x301d {
                return UCD_PROPERTY_QUOTATION_MARK | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        64768 => {
            if c == 0xfd3f {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        65024 => {
            if c == 0xfe41 {
                return UCD_PROPERTY_QUOTATION_MARK;
            }
            if c == 0xfe43 {
                return UCD_PROPERTY_QUOTATION_MARK;
            }
        }
        65280 => {
            if c == 0xff62 {
                return UCD_PROPERTY_QUOTATION_MARK;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1656
unsafe fn properties_Sc(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1666
unsafe fn properties_Sk(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            if c == 0x005e {
                return (UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_DIACRITIC) | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x0060 {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x00a8 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x00af {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x00b4 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x00b8 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        512 => {
            if (c >= 0x02c2) && (c <= 0x02c5) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x02d2) && (c <= 0x02df) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x02e5) && (c <= 0x02eb) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0x02ed {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x02ef) && (c <= 0x02ff) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        768 => {
            if c == 0x0375 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x0384) && (c <= 0x0385) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        7936 => {
            if c == 0x1fbd {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1fbf) && (c <= 0x1fc1) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1fcd) && (c <= 0x1fcf) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1fdd) && (c <= 0x1fdf) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1fed) && (c <= 0x1fef) {
                return UCD_PROPERTY_DIACRITIC;
            }
            if (c >= 0x1ffd) && (c <= 0x1ffe) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        12288 => {
            if (c >= 0x309b) && (c <= 0x309c) {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_ID_START;
            }
        }
        42752 => {
            if (c >= 0xa720) && (c <= 0xa721) {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        43776 => {
            if c == 0xab5b {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        65280 => {
            if c == 0xff3e {
                return UCD_PROPERTY_DIACRITIC | UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0xff40 {
                return UCD_PROPERTY_DIACRITIC;
            }
            if c == 0xffe3 {
                return UCD_PROPERTY_DIACRITIC;
            }
        }
        127744 => {
            return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER) | UCD_PROPERTY_EMOJI_COMPONENT;
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1717
unsafe fn properties_Sm(mut c: u32) -> u64 {
    's1: {
        'k11: {
        'k10: {
        'k9: {
        'k8: {
        'k7: {
        'k6: {
        'k5: {
        'k4: {
        'k3: {
        'k2: {
        match c & 0xffffff00 {
            0 => break 'k2,
            8192 => break 'k3,
            8448 => break 'k4,
            8704 => break 'k5,
            8960 => break 'k6,
            9472 => break 'k7,
            9728 => break 'k8,
            9984 => break 'k9,
            10496 => break 'k10,
            10752 | 11008 => break 'k11,
            _ => break 's1,
        }
        }
        // 0
        return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        // 8192
        if c == 0x2044 {
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        if c == 0x2052 {
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        if c == 0x207b {
            return UCD_PROPERTY_DASH;
        }
        if c == 0x208b {
            return UCD_PROPERTY_DASH;
        }
        break 's1;
        }
        // 8448
        if c == 0x2118 {
            return UCD_PROPERTY_OTHER_ID_START;
        }
        if c == 0x2194 {
            return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
        }
        if c >= 0x2190 {
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        break 's1;
        }
        // 8704
        if c == 0x2212 {
            return UCD_PROPERTY_DASH | UCD_PROPERTY_PATTERN_SYNTAX;
        }
        if (c >= 0x22ee) && (c <= 0x22f1) {
            return UCD_PROPERTY_PATTERN_SYNTAX | ESPEAKNG_PROPERTY_ELLIPSIS;
        }
        return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        // 8960
        return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        // 9472
        if (c >= 0x25fb) && (c <= 0x25fc) {
            return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
        }
        if (c >= 0x25fd) && (c <= 0x25fe) {
            return ((UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
        }
        return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        // 9728
        if c == 0x266f {
            return UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
        }
        }
        // 9984
        return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        // 10496
        if (c >= 0x2934) && (c <= 0x2935) {
            return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
        }
        if c == 0x2982 {
            return UCD_PROPERTY_PATTERN_SYNTAX | ESPEAKNG_PROPERTY_COLON;
        }
        return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        // 10752 | 11008
        return UCD_PROPERTY_PATTERN_SYNTAX;
    }
    return 0;
}

/// proplist.cpp:1759
unsafe fn properties_So_002600(mut c: u32) -> u64 {
    match c & 0xfffffff0 {
        9728 => {
            if c <= 0x2604 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2605 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2606 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x260e {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        9744 => {
            if c == 0x2611 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2613 {
                return 0;
            }
            if c == 0x2614 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x2615 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x2618 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x261d {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
        }
        9760 => {
            if c == 0x2620 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x2622) && (c <= 0x2623) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2626 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x262a {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c >= 0x262e {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        9776 => {
            if (c >= 0x2638) && (c <= 0x263a) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        9792 => {
            if c == 0x2640 {
                return (UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2642 {
                return (UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c >= 0x2648 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        9808 => {
            if c <= 0x2653 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x265f {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        9824 => {
            if c == 0x2606 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x2660 {
                return (UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x2661) && (c <= 0x2662) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2663 {
                return (UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x2665) && (c <= 0x2666) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2668 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x266d) && (c <= 0x266e) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        9840 => {
            if c == 0x267b {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x267e {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x267f {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        9856 => {
            if c >= 0x2686 {
                return 0;
            }
        }
        9872 => {
            if c == 0x2693 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x2692) && (c <= 0x2697) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2699 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x269b) && (c <= 0x269c) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        9888 => {
            if c == 0x26a0 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x26a1 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x26aa) && (c <= 0x26ab) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        9904 => {
            if (c >= 0x26b0) && (c <= 0x26b1) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x26bd) && (c <= 0x26be) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        9920 => {
            if (c >= 0x26c4) && (c <= 0x26c5) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x26c8 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x26ce {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x26cf {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        9936 => {
            if c == 0x26d1 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x26d3 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x26d4 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        9952 => {
            if c == 0x26e9 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x26ea {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        9968 => {
            if c <= 0x26f1 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x26f4 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c <= 0x26f5 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x26f7) && (c <= 0x26f8) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x26f9 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x26fa {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x26fd {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        _ => {}
    }
    return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
}

/// proplist.cpp:1856
unsafe fn properties_So_002700(mut c: u32) -> u64 {
    match c & 0xfffffff0 {
        9984 => {
            if c == 0x2702 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c <= 0x2704 {
                return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2705 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x270a) && (c <= 0x270b) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x270c) && (c <= 0x270d) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x2708) && (c <= 0x270d) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x270e {
                return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x270f {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        10000 => {
            if c <= 0x2711 {
                return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2712 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2714 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2716 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x271d {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        10016 => {
            if c == 0x2721 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2728 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        10032 => {
            if c == 0x2733 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2734 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        10048 => {
            if c == 0x2744 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2747 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x274c {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x274e {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        10064 => {
            if (c >= 0x2753) && (c <= 0x2754) {
                return ((ESPEAKNG_PROPERTY_QUESTION_MARK | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x2755 {
                return ((ESPEAKNG_PROPERTY_EXCLAMATION_MARK | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x2757 {
                return ((ESPEAKNG_PROPERTY_EXCLAMATION_MARK | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        10080 => {
            if c == 0x2762 {
                return ESPEAKNG_PROPERTY_EXCLAMATION_MARK;
            }
            if c == 0x2763 {
                return (ESPEAKNG_PROPERTY_EXCLAMATION_MARK | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2764 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c >= 0x2765 {
                return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        10128 => {
            if (c >= 0x2795) && (c <= 0x2797) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        10144 => {
            if c == 0x27a1 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        10160 => {
            if c == 0x27b0 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x27bf {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:1916
unsafe fn properties_So(mut c: u32) -> u64 {
    match c & 0xffffff00 {
        0 => {
            if c == 0x00a9 {
                return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x00ae {
                return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        8448 => {
            if c == 0x2122 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x2129 {
                return UCD_PROPERTY_OTHER_MATH;
            }
            if c == 0x212e {
                return UCD_PROPERTY_OTHER_ID_START;
            }
            if c == 0x21a8 {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x21a9 {
                return ((UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x21aa {
                return ((UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x2195) && (c <= 0x2199) {
                return ((UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x219c) && (c <= 0x21ad) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x21b0) && (c <= 0x21b1) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x21b6) && (c <= 0x21b7) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x21af) && (c <= 0x21bb) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x21bc) && (c <= 0x21cd) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x21d0) && (c <= 0x21d1) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x21d3 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x21d5) && (c <= 0x21db) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x21dd {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x21e4) && (c <= 0x21e5) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x21d5) && (c <= 0x21f3) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        8960 => {
            if c <= 0x2307 {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x231a) && (c <= 0x231b) {
                return ((UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x230c) && (c <= 0x231f) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x2322) && (c <= 0x2327) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2328 {
                return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x232b) && (c <= 0x237b) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x2388 {
                return UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x237d) && (c <= 0x239a) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x23b4) && (c <= 0x23b5) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x23b7 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x23cf {
                return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x23d0 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x23b4) && (c <= 0x23db) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x23e2 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x23e9) && (c <= 0x23ec) {
                return ((UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x23f0 {
                return ((UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x23f3 {
                return ((UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x23e9) && (c <= 0x23f3) {
                return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x23f8) && (c <= 0x23fa) {
                return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c >= 0x23e3 {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        9216 => {
            if (c >= 0x2400) && (c <= 0x244a) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x24c2 {
                return ((UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_UPPERCASE) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x24b6) && (c <= 0x24cf) {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_UPPERCASE;
            }
            if (c >= 0x24d0) && (c <= 0x24e9) {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_LOWERCASE;
            }
        }
        9472 => {
            if (c >= 0x25a0) && (c <= 0x25a1) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x25aa) && (c <= 0x25ab) {
                return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x25ae) && (c <= 0x25b5) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x25b6 {
                return ((UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x25bc) && (c <= 0x25bf) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x25c0 {
                return ((UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x25c6) && (c <= 0x25c7) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x25ca) && (c <= 0x25cb) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x25cf) && (c <= 0x25d3) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x25e2 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x25e4 {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if (c >= 0x25e7) && (c <= 0x25ec) {
                return UCD_PROPERTY_OTHER_MATH | UCD_PROPERTY_PATTERN_SYNTAX;
            }
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        9728 => {
            return properties_So_002600(c) | UCD_PROPERTY_PATTERN_SYNTAX;
        }
        9984 => {
            return properties_So_002700(c) | UCD_PROPERTY_PATTERN_SYNTAX;
        }
        10240 => {
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        11008 => {
            if (c >= 0x2b05) && (c <= 0x2b07) {
                return (UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x2b1b) && (c <= 0x2b1c) {
                return ((UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x2b50 {
                return ((UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x2b55 {
                return ((UCD_PROPERTY_PATTERN_SYNTAX | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            return UCD_PROPERTY_PATTERN_SYNTAX;
        }
        11776 => {
            if (c >= 0x2e80) && (c <= 0x2e99) {
                return UCD_PROPERTY_RADICAL;
            }
            if (c >= 0x2e9b) && (c <= 0x2ef3) {
                return UCD_PROPERTY_RADICAL;
            }
        }
        12032 => {
            if c <= 0x2fd5 {
                return UCD_PROPERTY_RADICAL;
            }
            if (c >= 0x2ff0) && (c <= 0x2ff1) {
                return UCD_PROPERTY_IDS_BINARY_OPERATOR;
            }
            if (c >= 0x2ff2) && (c <= 0x2ff3) {
                return UCD_PROPERTY_IDS_TRINARY_OPERATOR;
            }
            if (c >= 0x2ff4) && (c <= 0x2ffb) {
                return UCD_PROPERTY_IDS_BINARY_OPERATOR;
            }
        }
        12288 => {
            if (c >= 0x3012) && (c <= 0x3013) {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
            if c == 0x3020 {
                return UCD_PROPERTY_PATTERN_SYNTAX;
            }
        }
        12800 => {
            if c == 0x3297 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x3299 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        126976 => {
            if c == 0x01f004 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f0cf {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
        }
        127232 => {
            if c == 0x01f12f {
                return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f130) && (c <= 0x01f149) {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_UPPERCASE;
            }
            if (c >= 0x01f150) && (c <= 0x01f169) {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_UPPERCASE;
            }
            if (c >= 0x01f170) && (c <= 0x01f171) {
                return ((UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_UPPERCASE) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f17e) && (c <= 0x01f17f) {
                return ((UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_UPPERCASE) | UCD_PROPERTY_EMOJI) | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f170) && (c <= 0x01f189) {
                return UCD_PROPERTY_OTHER_ALPHABETIC | UCD_PROPERTY_OTHER_UPPERCASE;
            }
            if c == 0x01f18e {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x01f191) && (c <= 0x01f19a) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c >= 0x01f1e6 {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_REGIONAL_INDICATOR) | UCD_PROPERTY_EMOJI_COMPONENT;
            }
        }
        127488 => {
            if c == 0x01f201 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f202 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f21a {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f22f {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f237 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f232) && (c <= 0x01f23a) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x01f250) && (c <= 0x01f251) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c >= 0x01f260 {
                return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        127744 => {
            if c <= 0x01f320 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f321 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f32d) && (c <= 0x01f335) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x01f337) && (c <= 0x01f37c) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f385 {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f37e) && (c <= 0x01f393) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x01f324) && (c <= 0x01f393) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f396) && (c <= 0x01f397) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f399) && (c <= 0x01f39b) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f3c2) && (c <= 0x01f3c4) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f3c7 {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f3a0) && (c <= 0x01f3c9) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f3ca {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f3cb) && (c <= 0x01f3cc) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f3cf) && (c <= 0x01f3d3) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x01f3e0) && (c <= 0x01f3f0) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x01f39e) && (c <= 0x01f3f0) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f3f3 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f3f4 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f3f5 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f3f7 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f3f8) && (c <= 0x01f3fa) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
        }
        128000 => {
            if c == 0x01f43f {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f441 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f442) && (c <= 0x01f443) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f446) && (c <= 0x01f450) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f466) && (c <= 0x01f469) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f46e {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f470) && (c <= 0x01f478) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f47c {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f481) && (c <= 0x01f483) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f485) && (c <= 0x01f487) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f4aa {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f4fe {
                return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f4fd {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
        }
        128256 => {
            if c <= 0x01f53d {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c <= 0x01f545 {
                return 0;
            }
            if (c >= 0x01f549) && (c <= 0x01f54a) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f54b) && (c <= 0x01f54e) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x01f550) && (c <= 0x01f567) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x01f56f) && (c <= 0x01f570) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f574) && (c <= 0x01f575) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f573) && (c <= 0x01f579) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f57a {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f587 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f58a) && (c <= 0x01f58d) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f590 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f595) && (c <= 0x01f596) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f5a4 {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f5a5 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f5a8 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f5b1) && (c <= 0x01f5b2) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f5bc {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f5c2) && (c <= 0x01f5c4) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f5d1) && (c <= 0x01f5d3) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f5dc) && (c <= 0x01f5de) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f5e1 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f5e3 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f5e8 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f5ef {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f5f3 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f5fa {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c >= 0x01f5fb {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
        }
        128512 => {
            if (c >= 0x01f645) && (c <= 0x01f647) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f64b) && (c <= 0x01f64f) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c <= 0x01f64f {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x01f650) && (c <= 0x01f67f) {
                return 0;
            }
            if c == 0x01f6a3 {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f6b4) && (c <= 0x01f6b6) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f6c0 {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f680) && (c <= 0x01f6c5) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f6cc {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f6cb) && (c <= 0x01f6cf) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f6d0) && (c <= 0x01f6d2) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if (c >= 0x01f6e0) && (c <= 0x01f6e5) {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f6e9 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f6eb) && (c <= 0x01f6ec) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            if c == 0x01f6f0 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if c == 0x01f6f3 {
                return UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
            if (c >= 0x01f6f4) && (c <= 0x01f6f9) {
                return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
            }
            return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
        }
        128768 => {
            if (c >= 0x01f7d5) && (c <= 0x01f7d8) {
                return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
            }
        }
        129280 => {
            if c <= 0x01f90b {
                return 0;
            }
            if (c >= 0x01f918) && (c <= 0x01f91c) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f91e) && (c <= 0x01f91f) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f926 {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f930) && (c <= 0x01f939) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f93b {
                return 0;
            }
            if (c >= 0x01f93d) && (c <= 0x01f93e) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if c == 0x01f946 {
                return 0;
            }
            if (c >= 0x01f9b0) && (c <= 0x01f9b3) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_COMPONENT;
            }
            if (c >= 0x01f9b5) && (c <= 0x01f9b6) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f9b8) && (c <= 0x01f9b9) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            if (c >= 0x01f9d1) && (c <= 0x01f9dd) {
                return ((UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION) | UCD_PROPERTY_EMOJI_MODIFIER_BASE;
            }
            return (UCD_PROPERTY_EMOJI | UCD_PROPERTY_EXTENDED_PICTOGRAPHIC) | UCD_PROPERTY_EMOJI_PRESENTATION;
        }
        129536 => {
            return UCD_PROPERTY_EXTENDED_PICTOGRAPHIC;
        }
        _ => {}
    }
    return 0;
}

/// proplist.cpp:2152
unsafe fn properties_Zs(mut c: u32) -> u64 {
    if c == 0x0020 {
        return UCD_PROPERTY_WHITE_SPACE | UCD_PROPERTY_PATTERN_WHITE_SPACE;
    }
    return UCD_PROPERTY_WHITE_SPACE;
}

/// proplist.cpp:2158
pub unsafe fn ucd_properties(mut c: u32, mut category: i32) -> u64 {
    match category {
        UCD_CATEGORY_Cc => {
            return properties_Cc(c);
        }
        UCD_CATEGORY_Cf => {
            return properties_Cf(c);
        }
        UCD_CATEGORY_Cn => {
            return properties_Cn(c);
        }
        UCD_CATEGORY_Ll => {
            return properties_Ll(c);
        }
        UCD_CATEGORY_Lm => {
            return properties_Lm(c);
        }
        UCD_CATEGORY_Lo => {
            return properties_Lo(c) | properties_Lo_ideographic(c);
        }
        UCD_CATEGORY_Lu => {
            return properties_Lu(c);
        }
        UCD_CATEGORY_Mc => {
            return properties_Mc(c);
        }
        UCD_CATEGORY_Me => {
            return properties_Me(c);
        }
        UCD_CATEGORY_Mn => {
            return properties_Mn(c);
        }
        UCD_CATEGORY_Nd => {
            return properties_Nd(c);
        }
        UCD_CATEGORY_Nl => {
            return properties_Nl(c);
        }
        UCD_CATEGORY_No => {
            return properties_No(c);
        }
        UCD_CATEGORY_Pc => {
            return properties_Pc(c);
        }
        UCD_CATEGORY_Pd => {
            return properties_Pd(c);
        }
        UCD_CATEGORY_Pe => {
            return properties_Pe(c);
        }
        UCD_CATEGORY_Pf => {
            return properties_Pf(c);
        }
        UCD_CATEGORY_Pi => {
            return properties_Pi(c);
        }
        UCD_CATEGORY_Po => {
            return properties_Po(c);
        }
        UCD_CATEGORY_Ps => {
            return properties_Ps(c);
        }
        UCD_CATEGORY_Sc => {
            return properties_Sc(c);
        }
        UCD_CATEGORY_Sk => {
            return properties_Sk(c);
        }
        UCD_CATEGORY_Sm => {
            return properties_Sm(c);
        }
        UCD_CATEGORY_So => {
            return properties_So(c);
        }
        UCD_CATEGORY_Zl => {
            return UCD_PROPERTY_WHITE_SPACE | UCD_PROPERTY_PATTERN_WHITE_SPACE;
        }
        UCD_CATEGORY_Zp => {
            return (UCD_PROPERTY_WHITE_SPACE | UCD_PROPERTY_PATTERN_WHITE_SPACE) | ESPEAKNG_PROPERTY_PARAGRAPH_SEPARATOR;
        }
        UCD_CATEGORY_Zs => {
            return properties_Zs(c);
        }
        _ => {
            return 0;
        }
    }
    0
}
