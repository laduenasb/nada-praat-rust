// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/tr_languages.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2015 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2015-2016, 2020 Reece H. Dunn
//! Copyright (C) 2021 Juho Hiltunen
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
#[allow(unused_imports)] use super::proplist::*;
#[allow(unused_imports)] use super::readclause::*;
#[allow(unused_imports)] use super::setlengths::*;
#[allow(unused_imports)] use super::soundicon::*;
#[allow(unused_imports)] use super::speech::*;
#[allow(unused_imports)] use super::ssml::*;
#[allow(unused_imports)] use super::synthdata::*;
#[allow(unused_imports)] use super::synthesize::*;
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;

const OFFSET_GREEK: i32 = 0x380;
const OFFSET_CYRILLIC: i32 = 0x420;
const OFFSET_ARMENIAN: i32 = 0x530;
const OFFSET_HEBREW: i32 = 0x590;
const OFFSET_ARABIC: i32 = 0x600;
const OFFSET_SYRIAC: i32 = 0x700;
const OFFSET_DEVANAGARI: i32 = 0x900;
const OFFSET_BENGALI: i32 = 0x980;
const OFFSET_GURMUKHI: i32 = 0xa00;
const OFFSET_GUJARATI: i32 = 0xa80;
const OFFSET_ORIYA: i32 = 0xb00;
const OFFSET_TAMIL: i32 = 0xb80;
const OFFSET_TELUGU: i32 = 0xc00;
const OFFSET_KANNADA: i32 = 0xc80;
const OFFSET_MALAYALAM: i32 = 0xd00;
const OFFSET_SINHALA: i32 = 0x0d80;
const OFFSET_THAI: i32 = 0x0e00;
const OFFSET_LAO: i32 = 0x0e80;
const OFFSET_TIBET: i32 = 0x0f00;
const OFFSET_MYANMAR: i32 = 0x1000;
const OFFSET_GEORGIAN: i32 = 0x10a0;
const OFFSET_KOREAN: i32 = 0x1100;
const OFFSET_ETHIOPIC: i32 = 0x1200;
static mut alphabets: [ALPHABET; 28] = [ALPHABET { name: c!("_el"), offset: OFFSET_GREEK, range_min: 0x380, range_max: 0x3ff, language: 25964, flags: 7 }, ALPHABET { name: c!("_cyr"), offset: OFFSET_CYRILLIC, range_min: 0x400, range_max: 0x52f, language: 0, flags: 0 }, ALPHABET { name: c!("_hy"), offset: OFFSET_ARMENIAN, range_min: 0x530, range_max: 0x58f, language: 26745, flags: AL_WORDS }, ALPHABET { name: c!("_he"), offset: OFFSET_HEBREW, range_min: 0x590, range_max: 0x5ff, language: 0, flags: 0 }, ALPHABET { name: c!("_ar"), offset: OFFSET_ARABIC, range_min: 0x600, range_max: 0x6ff, language: 0, flags: 0 }, ALPHABET { name: c!("_syc"), offset: OFFSET_SYRIAC, range_min: 0x700, range_max: 0x74f, language: 0, flags: 0 }, ALPHABET { name: c!("_hi"), offset: OFFSET_DEVANAGARI, range_min: 0x900, range_max: 0x97f, language: 26729, flags: AL_WORDS }, ALPHABET { name: c!("_bn"), offset: OFFSET_BENGALI, range_min: 0x0980, range_max: 0x9ff, language: 25198, flags: AL_WORDS }, ALPHABET { name: c!("_gur"), offset: OFFSET_GURMUKHI, range_min: 0xa00, range_max: 0xa7f, language: 28769, flags: AL_WORDS }, ALPHABET { name: c!("_gu"), offset: OFFSET_GUJARATI, range_min: 0xa80, range_max: 0xaff, language: 26485, flags: AL_WORDS }, ALPHABET { name: c!("_or"), offset: OFFSET_ORIYA, range_min: 0xb00, range_max: 0xb7f, language: 0, flags: 0 }, ALPHABET { name: c!("_ta"), offset: OFFSET_TAMIL, range_min: 0xb80, range_max: 0xbff, language: 29793, flags: AL_WORDS }, ALPHABET { name: c!("_te"), offset: OFFSET_TELUGU, range_min: 0xc00, range_max: 0xc7f, language: 29797, flags: 0 }, ALPHABET { name: c!("_kn"), offset: OFFSET_KANNADA, range_min: 0xc80, range_max: 0xcff, language: 27502, flags: AL_WORDS }, ALPHABET { name: c!("_ml"), offset: OFFSET_MALAYALAM, range_min: 0xd00, range_max: 0xd7f, language: 28012, flags: AL_WORDS }, ALPHABET { name: c!("_si"), offset: OFFSET_SINHALA, range_min: 0xd80, range_max: 0xdff, language: 29545, flags: AL_WORDS }, ALPHABET { name: c!("_th"), offset: OFFSET_THAI, range_min: 0xe00, range_max: 0xe7f, language: 0, flags: 0 }, ALPHABET { name: c!("_lo"), offset: OFFSET_LAO, range_min: 0xe80, range_max: 0xeff, language: 0, flags: 0 }, ALPHABET { name: c!("_ti"), offset: OFFSET_TIBET, range_min: 0xf00, range_max: 0xfff, language: 0, flags: 0 }, ALPHABET { name: c!("_my"), offset: OFFSET_MYANMAR, range_min: 0x1000, range_max: 0x109f, language: 0, flags: 0 }, ALPHABET { name: c!("_ka"), offset: OFFSET_GEORGIAN, range_min: 0x10a0, range_max: 0x10ff, language: 27489, flags: AL_WORDS }, ALPHABET { name: c!("_ko"), offset: OFFSET_KOREAN, range_min: 0x1100, range_max: 0x11ff, language: 27503, flags: AL_WORDS }, ALPHABET { name: c!("_eth"), offset: OFFSET_ETHIOPIC, range_min: 0x1200, range_max: 0x139f, language: 0, flags: 0 }, ALPHABET { name: c!("_braille"), offset: 0x2800, range_min: 0x2800, range_max: 0x28ff, language: 0, flags: AL_NO_SYMBOL }, ALPHABET { name: c!("_ja"), offset: 0x3040, range_min: 0x3040, range_max: 0x30ff, language: 0, flags: AL_NOT_CODE }, ALPHABET { name: c!("_zh"), offset: 0x3100, range_min: 0x3100, range_max: 0x9fff, language: 0, flags: AL_NOT_CODE }, ALPHABET { name: c!("_ko"), offset: 0xa700, range_min: 0xa700, range_max: 0xd7ff, language: 27503, flags: 12 }, ALPHABET { name: null_mut(), offset: 0, range_min: 0, range_max: 0, language: 0, flags: 0 }];
static mut chars_ignore_default: [u16; 6] = [0xad, 1, 0x200c, 1, 0, 0];
static mut chars_ignore_zwnj_hyphen: [u16; 8] = [0xad, 1, 0x640, 1, 0x200c, (b'-' as u16), 0, 0];
static mut utf8_ordinal: [u8; 3] = [0xc2, 0xba, 0];
static mut utf8_null: [u8; 1] = [0; 1];
static mut pairs_ru: [i16; 30] = [0x010c, 0x010e, 0x0113, 0x0301, 0x030f, 0x060e, 0x0611, 0x0903, 0x0b01, 0x0b0f, 0x0c01, 0x0c09, 0x0e01, 0x0e06, 0x0e09, 0x0e0e, 0x0e0f, 0x0e1c, 0x0f03, 0x0f11, 0x0f12, 0x100f, 0x1011, 0x1101, 0x1106, 0x1109, 0x110f, 0x1213, 0x1220, 0x7fff];
static mut ru_vowels: [u8; 16] = [0x10, 0x15, 0x31, 0x18, 0x1e, 0x23, 0x2b, 0x2d, 0x2e, 0x2f, 0xb9, 0xc9, 0x91, 0x8f, 0x36, 0];
static mut ru_consonants: [u8; 28] = [0x11, 0x12, 0x13, 0x14, 0x16, 0x17, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1f, 0x20, 0x21, 0x22, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2c, 0x73, 0x7b, 0x83, 0x9b, 0];

/// tr_languages.cpp:95
pub unsafe fn AlphabetFromChar(mut c: i32) -> *mut ALPHABET {
    let mut alphabet: *mut ALPHABET = a0(&raw mut alphabets);
    'l1: while !((*alphabet).name).is_null() {
        if c <= ((*alphabet).range_max as i32) {
            if c >= ((*alphabet).range_min as i32) {
                return alphabet;
            } else {
                break 'l1;
            }
        }
        alphabet = alphabet.offset(1);
    }
    return null_mut();
}

/// tr_languages.cpp:114
unsafe fn SetLetterVowel(mut tr: *mut Translator, mut c: i32) {
    *(a0(&raw mut (*tr).letter_bits)).offset(c as isize) = ((((*(a0(&raw mut (*tr).letter_bits)).offset(c as isize)) as i32) & 0x40) | 0x81) as u8;
}

/// tr_languages.cpp:119
unsafe fn ResetLetterBits(mut tr: *mut Translator, mut groups: i32) {
    let mut ix: u32 = 0;
    let mut mask: u32 = 0;
    mask = (!groups) as u32;
    ix = 0;
    while (ix as u64) < (size_of::<[u8; 256]>() as u64) {
        *(a0(&raw mut (*tr).letter_bits)).offset(ix as isize) = (((*(a0(&raw mut (*tr).letter_bits)).offset(ix as isize)) as u32) & mask) as u8;
        ix = ix.wrapping_add(1);
    }
}

/// tr_languages.cpp:131
unsafe fn SetLetterBits(mut tr: *mut Translator, mut group: i32, mut string: *mut i8) {
    let mut bits: i32 = 0;
    let mut c: u8 = 0;
    bits = 1 << (group);
    while (({ let v_: u8 = (*post(&raw mut string, 1)) as u8; c = v_; v_ }) as i32) != 0 {
        *(a0(&raw mut (*tr).letter_bits)).offset(c as isize) = (((*(a0(&raw mut (*tr).letter_bits)).offset(c as isize)) as i32) | bits) as u8;
    }
}

/// tr_languages.cpp:141
unsafe fn SetLetterBitsRange(mut tr: *mut Translator, mut group: i32, mut first: i32, mut last: i32) {
    let mut bits: i32 = 0;
    let mut ix: i32 = 0;
    bits = 1 << (group);
    ix = first;
    while ix <= last {
        *(a0(&raw mut (*tr).letter_bits)).offset(ix as isize) = (((*(a0(&raw mut (*tr).letter_bits)).offset(ix as isize)) as i32) | bits) as u8;
        ix += 1;
    }
}

/// tr_languages.cpp:151
unsafe fn SetLetterBitsUTF8(mut tr: *mut Translator, mut group: i32, mut letters: *mut i8, mut offset: i32) {
    let mut p: *mut i8 = letters;
    let mut code: i32 = -1;
    while code != 0 {
        let mut bytes: i32 = utf8_in(&raw mut code, p);
        if code > 0x20 {
            *(a0(&raw mut (*tr).letter_bits)).offset((code - offset) as isize) = (((*(a0(&raw mut (*tr).letter_bits)).offset((code - offset) as isize)) as i32) | (1 << (group))) as u8;
        }
        p = p.offset(bytes as isize);
    }
}

/// tr_languages.cpp:209
unsafe fn NewTranslator() -> *mut Translator {
    let mut tr: *mut Translator = null_mut();
    let mut ix: i32 = 0;
    static mut stress_amps2: [u8; 8] = [18, 18, 20, 20, 20, 22, 22, 20];
    static mut stress_lengths2: [i16; 8] = [182, 140, 220, 220, 220, 240, 260, 280];
    static mut empty_wstring: [u16; 1] = [0; 1];
    static mut punct_in_word: [u16; 2] = [(b'\'' as u16), 0];
    static mut default_tunes: [u8; 6] = [0, 1, 2, 3, 0, 0];
    static mut transpose_map_latin: [i8; 288] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 27, 28, 29, 0, 0, 30, 31, 32, 33, 34, 35, 36, 0, 37, 38, 0, 0, 0, 0, 39, 0, 0, 40, 0, 41, 0, 42, 0, 43, 0, 0, 0, 0, 0, 0, 44, 0, 45, 0, 46, 0, 0, 0, 0, 0, 47, 0, 0, 0, 48, 0, 0, 0, 0, 0, 0, 0, 49, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 50, 0, 51, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 52, 0, 0, 0, 0, 0, 53, 0, 54, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 55, 0, 56, 0, 57, 0];
    if ({ let v_: *mut Translator = malloc(size_of::<Translator>() as u64) as *mut Translator; tr = v_; v_ }).is_null() {
        return null_mut();
    }
    (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_1;
    dictionary_name[0] = 0;
    (*tr).dictionary_name[0] = 0;
    (*tr).phonemes_repeat[0] = 0;
    (*tr).dict_condition = 0;
    (*tr).dict_min_size = 0;
    (*tr).data_dictrules = null_mut();
    (*tr).data_dictlist = null_mut();
    (*tr).transpose_min = 0x60;
    (*tr).transpose_max = 0x17f;
    (*tr).transpose_map = a0(&raw mut transpose_map_latin);
    (*tr).frequent_pairs = null_mut();
    (*tr).expect_verb = 0;
    (*tr).expect_past = 0;
    (*tr).expect_verb_s = 0;
    (*tr).expect_noun = 0;
    (*tr).clause_upper_count = 0;
    (*tr).clause_lower_count = 0;
    (*tr).letter_bits_offset = 0;
    memset(a0(&raw mut (*tr).letter_bits) as *mut u8, 0, size_of::<[u8; 256]>() as u64);
    memset(a0(&raw mut (*tr).letter_groups) as *mut u8, 0, size_of::<[*mut u16; 8]>() as u64);
    SetLetterBits(tr, 0, c!("aeiou"));
    SetLetterBits(tr, 1, c!("bcdfgjklmnpqstvxz"));
    SetLetterBits(tr, 2, c!("bcdfghjklmnpqrstvwxz"));
    SetLetterBits(tr, 3, c!("hlmnr"));
    SetLetterBits(tr, 4, c!("cfhkpqstx"));
    SetLetterBits(tr, 5, c!("bdgjlmnrvwyz"));
    SetLetterBits(tr, 6, c!("eiy"));
    SetLetterBits(tr, 7, c!("aeiouy"));
    (*tr).char_plus_apostrophe = a0(&raw mut empty_wstring);
    (*tr).punct_within_word = a0(&raw mut punct_in_word);
    (*tr).chars_ignore = a0(&raw mut chars_ignore_default);
    ix = 0;
    while ix < 8 {
        *(a0(&raw mut (*tr).stress_amps)).offset(ix as isize) = *a0(&raw mut stress_amps2).offset(ix as isize);
        *(a0(&raw mut (*tr).stress_lengths)).offset(ix as isize) = *a0(&raw mut stress_lengths2).offset(ix as isize);
        ix += 1;
    }
    memset((&raw mut (*tr).langopts) as *mut u8, 0, size_of::<LANGUAGE_OPTIONS>() as u64);
    (*tr).langopts.max_lengthmod = 500;
    (*tr).langopts.lengthen_tonic = 20;
    (*tr).langopts.stress_rule = STRESSPOSN_2R;
    (*tr).langopts.unstressed_wd1 = 1;
    (*tr).langopts.unstressed_wd2 = 3;
    (*tr).langopts.param[LOPT_SONORANT_MIN as usize] = 95;
    (*tr).langopts.param[LOPT_LONG_VOWEL_THRESHOLD as usize] = 190 / 2;
    (*tr).langopts.param[LOPT_MAXAMP_EOC as usize] = 19;
    (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = b's' as i32;
    (*tr).langopts.param[LOPT_BRACKET_PAUSE as usize] = 4;
    (*tr).langopts.param[LOPT_BRACKET_PAUSE_ANNOUNCED as usize] = 2;
    (*tr).langopts.spelling_stress = false;
    (*tr).langopts.max_initial_consonants = 3;
    (*tr).langopts.replace_chars = null_mut();
    (*tr).langopts.alt_alphabet_lang = ((b'e' as i32) << 8) + (b'n' as i32);
    (*tr).langopts.roman_suffix = a0(&raw mut utf8_null);
    (*tr).langopts.lowercase_sentence = false;
    SetLengthMods(tr, 201);
    (*tr).langopts.long_stop = 100;
    (*tr).langopts.max_roman = 49;
    (*tr).langopts.min_roman = 2;
    (*tr).langopts.thousands_sep = b',' as i32;
    (*tr).langopts.decimal_sep = b'.' as i32;
    (*tr).langopts.numbers = NUM_DEFAULT;
    (*tr).langopts.break_numbers = BREAK_THOUSANDS as u32;
    (*tr).langopts.max_digits = 14;
    let mut punctuation_to_tone: [[u8; 6]; 8] = [[0, 1, 2, 3, 0, 4], [0, 1, 2, 3, 0, 4], [5, 6, 2, 3, 0, 4], [5, 7, 1, 3, 0, 4], [8, 9, 10, 3, 0, 0], [8, 8, 10, 3, 0, 0], [11, 11, 11, 11, 0, 0], [12, 12, 12, 12, 0, 0]];
    memcpy(a0(&raw mut (*tr).punct_to_tone) as *mut u8, a0(&raw mut punctuation_to_tone) as *mut u8, size_of::<[[u8; 6]; 8]>() as u64);
    memcpy(a0(&raw mut (*tr).langopts.tunes) as *mut u8, a0(&raw mut default_tunes) as *mut u8, size_of::<[u8; 6]>() as u64);
    return tr;
}

/// tr_languages.cpp:385
unsafe fn SetArabicLetters(mut tr: *mut Translator) {
    let mut arab_vowel_letters: *mut i8 = b"\xd9\x8e  \xd9\x8f  \xd9\x90\0".as_ptr() as *mut i8;
    let mut arab_consonant_vowel_letters: *mut i8 = b"\xd8\xa7 \xd9\x88 \xd9\x8a\0".as_ptr() as *mut i8;
    let mut arab_consonant_letters: *mut i8 = b"\xd8\xa8 \xd9\xbe \xd8\xaa \xd8\xa9 \xd8\xab \xd8\xac \xd8\xad \xd8\xae \xd8\xaf \xd8\xb0 \xd8\xb1 \xd8\xb2 \xd8\xb3 \xd8\xb4 \xd8\xb5 \xd8\xb6 \xd8\xb7 \xd8\xb8 \xd8\xb9 \xd8\xba \xd9\x81 \xd9\x82 \xd9\x83 \xd9\x84 \xd9\x85 \xd9\x86 \xd8\xa6 \xd8\xa4 \xd8\xa1 \xd8\xa3 \xd8\xa2 \xd8\xa5 \xd9\x87\0".as_ptr() as *mut i8;
    let mut arab_thick_letters: *mut i8 = b"\xd8\xb5 \xd8\xb6 \xd8\xb7 \xd8\xb8\0".as_ptr() as *mut i8;
    let mut arab_shadda_letter: *mut i8 = b" \xd9\x91 \0".as_ptr() as *mut i8;
    let mut arab_hamza_letter: *mut i8 = b" \xd9\x91 \0".as_ptr() as *mut i8;
    let mut arab_sukun_letter: *mut i8 = b" \xd9\x91 \0".as_ptr() as *mut i8;
    SetLetterBitsUTF8(tr, LETTERGP_A, arab_vowel_letters, OFFSET_ARABIC);
    SetLetterBitsUTF8(tr, LETTERGP_B, arab_consonant_vowel_letters, OFFSET_ARABIC);
    SetLetterBitsUTF8(tr, LETTERGP_C, arab_consonant_letters, OFFSET_ARABIC);
    SetLetterBitsUTF8(tr, LETTERGP_F, arab_thick_letters, OFFSET_ARABIC);
    SetLetterBitsUTF8(tr, LETTERGP_G, arab_shadda_letter, OFFSET_ARABIC);
    SetLetterBitsUTF8(tr, LETTERGP_H, arab_hamza_letter, OFFSET_ARABIC);
    SetLetterBitsUTF8(tr, LETTERGP_Y, arab_sukun_letter, OFFSET_ARABIC);
}

/// tr_languages.cpp:404
unsafe fn SetCyrillicLetters(mut tr: *mut Translator) {
    static mut cyrl_soft: [i8; 5] = [0x2c, 0x19, 0x27, 0x29, 0];
    static mut cyrl_hard: [i8; 5] = [0x2a, 0x16, 0x26, 0x28, 0];
    static mut cyrl_nothard: [i8; 20] = [0x11, 0x12, 0x13, 0x14, 0x17, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1f, 0x20, 0x21, 0x22, 0x24, 0x25, 0x27, 0x29, 0x2c, 0];
    static mut cyrl_voiced: [i8; 7] = [0x11, 0x12, 0x13, 0x14, 0x16, 0x17, 0];
    static mut cyrl_ivowels: [i8; 5] = [0x2c, 0x2e, 0x2f, 0x31, 0];
    (*tr).encoding = ESPEAKNG_ENCODING_KOI8_R;
    (*tr).transpose_min = 0x430;
    (*tr).transpose_max = 0x451;
    (*tr).transpose_map = null_mut();
    (*tr).frequent_pairs = a0(&raw mut pairs_ru);
    (*tr).letter_bits_offset = OFFSET_CYRILLIC;
    memset(a0(&raw mut (*tr).letter_bits) as *mut u8, 0, size_of::<[u8; 256]>() as u64);
    SetLetterBits(tr, LETTERGP_A, a0(&raw mut ru_vowels) as *mut i8);
    SetLetterBits(tr, LETTERGP_B, a0(&raw mut cyrl_soft));
    SetLetterBits(tr, LETTERGP_C, a0(&raw mut ru_consonants) as *mut i8);
    SetLetterBits(tr, LETTERGP_H, a0(&raw mut cyrl_hard));
    SetLetterBits(tr, LETTERGP_F, a0(&raw mut cyrl_nothard));
    SetLetterBits(tr, LETTERGP_G, a0(&raw mut cyrl_voiced));
    SetLetterBits(tr, LETTERGP_Y, a0(&raw mut cyrl_ivowels));
    SetLetterBits(tr, LETTERGP_VOWEL2, a0(&raw mut ru_vowels) as *mut i8);
}

/// tr_languages.cpp:432
unsafe fn SetIndicLetters(mut tr: *mut Translator) {
    static mut deva_consonants2: [i8; 15] = [0x02, 0x03, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x5f, 0x7b, 0x7c, 0x7e, 0x7f, 0];
    static mut deva_vowels2: [i8; 8] = [0x60, 0x61, 0x55, 0x56, 0x57, 0x62, 0x63, 0];
    memset(a0(&raw mut (*tr).letter_bits) as *mut u8, 0, size_of::<[u8; 256]>() as u64);
    SetLetterBitsRange(tr, LETTERGP_A, 0x04, 0x14);
    SetLetterBitsRange(tr, LETTERGP_A, 0x3e, 0x4d);
    SetLetterBits(tr, LETTERGP_A, a0(&raw mut deva_vowels2));
    SetLetterBitsRange(tr, LETTERGP_B, 0x3e, 0x4d);
    SetLetterBits(tr, LETTERGP_B, a0(&raw mut deva_vowels2));
    SetLetterBitsRange(tr, LETTERGP_C, 0x15, 0x39);
    SetLetterBits(tr, LETTERGP_C, a0(&raw mut deva_consonants2));
    SetLetterBitsRange(tr, LETTERGP_Y, 0x04, 0x14);
    SetLetterBitsRange(tr, LETTERGP_Y, 0x3e, 0x4c);
    SetLetterBits(tr, LETTERGP_Y, a0(&raw mut deva_vowels2));
    (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
    (*tr).langopts.suffix_add_e = (*tr).letter_bits_offset + 0x4d;
}

/// tr_languages.cpp:458
unsafe fn SetupTranslator(mut tr: *mut Translator, mut lengths: *mut i16, mut amps: *mut u8) {
    if !lengths.is_null() {
        memcpy(a0(&raw mut (*tr).stress_lengths) as *mut u8, lengths as *mut u8, size_of::<[i16; 8]>() as u64);
    }
    if !amps.is_null() {
        memcpy(a0(&raw mut (*tr).stress_amps) as *mut u8, amps as *mut u8, size_of::<[u8; 8]>() as u64);
    }
}

/// tr_languages.cpp:466
pub unsafe fn SelectTranslator(mut name: *mut i8) -> *mut Translator {
    let mut name2: i32 = 0;
    let mut tr: *mut Translator = null_mut();
    static mut stress_lengths_equal: [i16; 8] = [230, 230, 230, 230, 0, 0, 230, 230];
    static mut stress_amps_equal: [u8; 8] = [19, 19, 19, 19, 19, 19, 19, 19];
    static mut stress_lengths_fr: [i16; 8] = [190, 170, 190, 200, 0, 0, 190, 240];
    static mut stress_amps_fr: [u8; 8] = [18, 16, 18, 18, 18, 18, 18, 18];
    static mut stress_amps_sk: [u8; 8] = [17, 16, 20, 20, 20, 22, 22, 21];
    static mut stress_lengths_sk: [i16; 8] = [190, 190, 210, 210, 0, 0, 210, 210];
    static mut stress_lengths_ta: [i16; 8] = [200, 200, 210, 210, 0, 0, 230, 230];
    static mut stress_lengths_ta2: [i16; 8] = [230, 230, 240, 240, 0, 0, 260, 260];
    static mut stress_amps_ta: [u8; 8] = [18, 18, 18, 18, 20, 20, 22, 22];
    tr = NewTranslator();
    strcpy(a0(&raw mut (*tr).dictionary_name), name);
    while ((*name) as i32) != 0 {
        name2 = (name2 << 8) + ((*post(&raw mut name, 1)) as i32);
    }
    's2: {
        'k69: {
        'k68: {
        'k67: {
        'k66: {
        'k65: {
        'k64: {
        'k63: {
        'k62: {
        'k61: {
        'k60: {
        'k59: {
        'k58: {
        'k57: {
        'k56: {
        'k55: {
        'k54: {
        'k53: {
        'k52: {
        'k51: {
        'k50: {
        'k49: {
        'k48: {
        'k47: {
        'k46: {
        'k45: {
        'k44: {
        'k43: {
        'k42: {
        'k41: {
        'k40: {
        'k39: {
        'k38: {
        'k37: {
        'k36: {
        'k35: {
        'k34: {
        'k33: {
        'k32: {
        'k31: {
        'k30: {
        'k29: {
        'k28: {
        'k27: {
        'k26: {
        'k25: {
        'k24: {
        'k23: {
        'k22: {
        'k21: {
        'k20: {
        'k19: {
        'k18: {
        'k17: {
        'k16: {
        'k15: {
        'k14: {
        'k13: {
        'k12: {
        'k11: {
        'k10: {
        'k9: {
        'k8: {
        'k7: {
        'k6: {
        'k5: {
        'k4: {
        'k3: {
        match name2 {
            28009 | 28025 | 1885958500 | 28793 | 29045 | 7435619 | 29800 | 30074 => break 'k3,
            24934 => break 'k4,
            24941 => break 'k5,
            24946 => break 'k6,
            25189 => break 'k7,
            25191 => break 'k8,
            25198 | 24947 | 6451321 => break 'k9,
            6514802 => break 'k10,
            25465 => break 'k11,
            25697 => break 'k12,
            25701 => break 'k13,
            25966 => break 'k14,
            25964 | 6779491 => break 'k15,
            25967 => break 'k16,
            25971 | 24942 | 25441 | 26977 | 7364976 => break 'k17,
            25973 => break 'k18,
            26209 => break 'k19,
            25972 => break 'k20,
            26217 => break 'k21,
            26226 => break 'k22,
            6840683 => break 'k23,
            26465 | 26468 => break 'k24,
            26478 => break 'k25,
            26729 | 28261 | 28530 | 28769 | 26485 | 28018 => break 'k26,
            26738 | 25203 | 29554 => break 'k27,
            26740 => break 'k28,
            26741 => break 'k29,
            26745 => break 'k30,
            26991 => break 'k31,
            26980 | 28019 => break 'k32,
            26995 => break 'k33,
            26996 => break 'k34,
            6972015 => break 'k35,
            27489 => break 'k36,
            27499 => break 'k37,
            27500 => break 'k38,
            27503 => break 'k39,
            27509 => break 'k40,
            27513 => break 'k41,
            27745 => break 'k42,
            27764 => break 'k43,
            27766 | 7107687 => break 'k44,
            28011 => break 'k45,
            28020 => break 'k46,
            28268 => break 'k47,
            28258 => break 'k48,
            28525 => break 'k49,
            28780 => break 'k50,
            28788 => break 'k51,
            29295 => break 'k52,
            29301 => break 'k53,
            29547 | 25459 => break 'k54,
            29545 => break 'k55,
            29548 => break 'k56,
            7564650 => break 'k57,
            29553 => break 'k58,
            29558 => break 'k59,
            29559 | 29806 => break 'k60,
            29793 | 27502 | 28012 | 29797 => break 'k61,
            29810 | 24954 => break 'k62,
            29812 => break 'k63,
            30059 => break 'k64,
            30066 | 29540 => break 'k65,
            30313 => break 'k66,
            7563374 => break 'k67,
            6516078 | 7959909 | 31336 => break 'k68,
            _ => break 'k69,
        }
        }
        // 28009 | 28025 | 1885958500 | 28793 | 29045 | 7435619 | 29800 | 30074
         {
            (*tr).langopts.numbers = 0;
        }
        break 's2;
        }
        // 24934
         {
            static mut stress_lengths_af: [i16; 8] = [170, 140, 220, 220, 0, 0, 250, 270];
            SetupTranslator(tr, a0(&raw mut stress_lengths_af), null_mut());
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.vowel_pause = 0x30;
            (*tr).langopts.param[LOPT_DIERESES as usize] = 1;
            (*tr).langopts.param[LOPT_PREFIXES as usize] = 1;
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.numbers = (((NUM_SWAP_TENS | NUM_HUNDRED_AND) | NUM_SINGLE_AND) | NUM_ROMAN) | NUM_1900;
            (*tr).langopts.accents = 1;
        }
        break 's2;
        }
        // 24941
         {
            SetupTranslator(tr, a0(&raw mut stress_lengths_fr), a0(&raw mut stress_amps_fr));
            (*tr).letter_bits_offset = OFFSET_ETHIOPIC;
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = S_NO_AUTO_2 | S_FINAL_DIM;
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
            (*tr).langopts.numbers = NUM_OMIT_1_HUNDRED;
        }
        break 's2;
        }
        // 24946
        (*tr).transpose_min = OFFSET_ARABIC;
        (*tr).transpose_max = 0x65f;
        (*tr).transpose_map = null_mut();
        (*tr).letter_bits_offset = OFFSET_ARABIC;
        (*tr).langopts.numbers = (((((NUM_SWAP_TENS | NUM_AND_UNITS) | NUM_HUNDRED_AND) | NUM_OMIT_1_HUNDRED) | NUM_AND_HUNDRED) | NUM_THOUSAND_AND) | NUM_OMIT_1_THOUSAND;
        (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
        (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_6;
        SetArabicLetters(tr);
        break 's2;
        }
        // 25189
         {
            static mut stress_amps_be: [u8; 8] = [12, 10, 8, 8, 0, 0, 16, 17];
            static mut stress_lengths_be: [i16; 8] = [160, 140, 200, 140, 0, 0, 240, 160];
            static mut vowels_be: [u16; 11] = [0x10, 0x15, 0x31, 0x1e, 0x23, 0x2b, 0x2d, 0x2e, 0x2f, 0x36, 0];
            static mut consonants_be: [u8; 22] = [0x11, 0x12, 0x13, 0x14, 0x16, 0x17, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1f, 0x20, 0x21, 0x22, 0x24, 0x25, 0x26, 0x27, 0x28, 0x3e, 0];
            (*tr).langopts.stress_flags = S_NO_AUTO_2 | S_NO_DIM;
            (*tr).letter_bits_offset = OFFSET_CYRILLIC;
            (*tr).transpose_min = 0x430;
            (*tr).transpose_max = 0x45e;
            memset(a0(&raw mut (*tr).letter_bits) as *mut u8, 0, size_of::<[u8; 256]>() as u64);
            SetLetterBits(tr, LETTERGP_A, a0(&raw mut vowels_be) as *mut i8);
            SetLetterBits(tr, LETTERGP_C, a0(&raw mut consonants_be) as *mut i8);
            SetLetterBits(tr, LETTERGP_VOWEL2, a0(&raw mut vowels_be) as *mut i8);
            SetupTranslator(tr, a0(&raw mut stress_lengths_be), a0(&raw mut stress_amps_be));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_5;
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.numbers = NUM_DECIMAL_COMMA | NUM_OMIT_1_HUNDRED;
            (*tr).langopts.numbers2 = NUM2_THOUSANDPLEX_VAR_THOUSANDS | NUM2_THOUSANDS_VAR1;
        }
        break 's2;
        }
        // 25191
         {
            SetCyrillicLetters(tr);
            SetLetterVowel(tr, 0x2a);
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_5;
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 0x432;
            (*tr).langopts.param[LOPT_REGRESSIVE_VOICING as usize] = 0x107;
            (*tr).langopts.param[LOPT_REDUCE as usize] = 2;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.numbers = (((((((NUM_DECIMAL_COMMA | NUM_ALLOW_SPACE) | NUM_OMIT_1_HUNDRED) | NUM_HUNDRED_AND) | NUM_AND_UNITS) | NUM_SINGLE_AND) | NUM_ROMAN) | NUM_ROMAN_ORDINAL) | NUM_ROMAN_CAPITALS;
            (*tr).langopts.thousands_sep = b' ' as i32;
        }
        break 's2;
        }
        // 25198 | 24947 | 6451321
         {
            static mut stress_lengths_bn: [i16; 8] = [180, 180, 210, 210, 0, 0, 230, 240];
            static mut stress_amps_bn: [u8; 8] = [18, 18, 18, 18, 20, 20, 22, 22];
            static mut bn_consonants2: [i8; 3] = [0x70, 0x71, 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_bn), a0(&raw mut stress_amps_bn));
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = S_MID_DIM | S_FINAL_DIM;
            (*tr).letter_bits_offset = OFFSET_BENGALI;
            SetIndicLetters(tr);
            SetLetterBitsRange(tr, LETTERGP_B, 0x01, 0x01);
            SetLetterBitsRange(tr, LETTERGP_F, 0x3e, 0x4c);
            SetLetterBits(tr, LETTERGP_C, a0(&raw mut bn_consonants2));
            (*tr).langopts.numbers = NUM_SWAP_TENS;
            (*tr).langopts.break_numbers = BREAK_LAKH_BN as u32;
            if name2 == ((((b'b' as i32) << 16) + ((b'p' as i32) << 8)) + (b'y' as i32)) {
                (*tr).langopts.numbers = NUM_DEFAULT;
                (*tr).langopts.numbers2 = NUM2_SWAP_THOUSANDS;
            }
        }
        break 's2;
        }
        // 6514802
         {
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
            (*tr).langopts.stress_flags = ((S_NO_AUTO_2 | S_FINAL_DIM) | S_FINAL_DIM_ONLY) | S_EO_CLAUSE1;
        }
        break 's2;
        }
        // 25465
         {
            static mut stress_lengths_cy: [i16; 8] = [170, 220, 180, 180, 0, 0, 250, 270];
            static mut stress_amps_cy: [u8; 8] = [17, 15, 18, 18, 0, 0, 22, 20];
            SetupTranslator(tr, a0(&raw mut stress_lengths_cy), a0(&raw mut stress_amps_cy));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_14;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = S_FINAL_DIM_ONLY | S_FINAL_NO_2;
            (*tr).langopts.unstressed_wd1 = 0;
            (*tr).langopts.unstressed_wd2 = 2;
            (*tr).langopts.param[LOPT_SONORANT_MIN as usize] = 120;
            (*tr).langopts.numbers = NUM_OMIT_1_HUNDRED;
            SetLetterVowel(tr, b'w' as i32);
            SetLetterVowel(tr, b'y' as i32);
        }
        break 's2;
        }
        // 25697
         {
            static mut stress_lengths_da: [i16; 8] = [160, 140, 200, 200, 0, 0, 220, 230];
            SetupTranslator(tr, a0(&raw mut stress_lengths_da), null_mut());
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.param[LOPT_PREFIXES as usize] = 1;
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.numbers = (((((((NUM_DECIMAL_COMMA | NUM_SWAP_TENS) | NUM_HUNDRED_AND) | NUM_OMIT_1_HUNDRED) | NUM_ORDINAL_DOT) | NUM_1900) | NUM_ROMAN) | NUM_ROMAN_CAPITALS) | NUM_ROMAN_ORDINAL;
        }
        break 's2;
        }
        // 25701
         {
            static mut stress_lengths_de: [i16; 8] = [150, 130, 200, 200, 0, 0, 270, 270];
            static mut stress_amps_de: [u8; 8] = [20, 20, 20, 20, 20, 22, 22, 20];
            SetupTranslator(tr, a0(&raw mut stress_lengths_de), a0(&raw mut stress_amps_de));
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.word_gap = 0x8;
            (*tr).langopts.vowel_pause = 0x30;
            (*tr).langopts.param[LOPT_PREFIXES as usize] = 1;
            (*tr).langopts.param[LOPT_REGRESSIVE_VOICING as usize] = 0x100;
            (*tr).langopts.param[LOPT_LONG_VOWEL_THRESHOLD as usize] = 175 / 2;
            (*tr).langopts.numbers = (((NUM_DECIMAL_COMMA | NUM_SWAP_TENS) | NUM_ALLOW_SPACE) | NUM_ORDINAL_DOT) | NUM_ROMAN;
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 2;
        }
        break 's2;
        }
        // 25966
         {
            static mut stress_lengths_en: [i16; 8] = [182, 140, 220, 220, 0, 0, 248, 275];
            SetupTranslator(tr, a0(&raw mut stress_lengths_en), null_mut());
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = 0x08;
            (*tr).langopts.numbers = (NUM_HUNDRED_AND | NUM_ROMAN) | NUM_1900;
            (*tr).langopts.max_digits = 33;
            (*tr).langopts.param[LOPT_COMBINE_WORDS as usize] = 2;
            (*tr).langopts.suffix_add_e = b'e' as i32;
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 2;
            SetLetterBits(tr, 6, c!("aeiouy"));
        }
        break 's2;
        }
        // 25964 | 6779491
         {
            static mut stress_lengths_el: [i16; 8] = [155, 180, 210, 210, 0, 0, 270, 300];
            static mut stress_amps_el: [u8; 8] = [15, 12, 20, 20, 20, 22, 22, 21];
            static mut el_vowels: [i8; 20] = [0x10, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x35, 0x37, 0x39, 0x3f, 0x45, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0];
            static mut el_fvowels: [i8; 9] = [0x2d, 0x2e, 0x2f, 0x35, 0x37, 0x39, 0x45, 0x4d, 0];
            static mut el_voiceless: [i8; 10] = [0x38, 0x3a, 0x3e, 0x40, 0x42, 0x43, 0x44, 0x46, 0x47, 0];
            static mut el_consonants: [i8; 19] = [0x32, 0x33, 0x34, 0x36, 0x38, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x40, 0x41, 0x42, 0x43, 0x44, 0x46, 0x47, 0x48, 0];
            static mut el_char_apostrophe: [u16; 2] = [0x3c3, 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_el), a0(&raw mut stress_amps_el));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_7;
            (*tr).char_plus_apostrophe = a0(&raw mut el_char_apostrophe);
            (*tr).letter_bits_offset = OFFSET_GREEK;
            memset(a0(&raw mut (*tr).letter_bits) as *mut u8, 0, size_of::<[u8; 256]>() as u64);
            SetLetterBits(tr, LETTERGP_A, a0(&raw mut el_vowels));
            SetLetterBits(tr, LETTERGP_VOWEL2, a0(&raw mut el_vowels));
            SetLetterBits(tr, LETTERGP_B, a0(&raw mut el_voiceless));
            SetLetterBits(tr, LETTERGP_C, a0(&raw mut el_consonants));
            SetLetterBits(tr, LETTERGP_Y, a0(&raw mut el_fvowels));
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = S_FINAL_DIM_ONLY;
            (*tr).langopts.unstressed_wd1 = 0;
            (*tr).langopts.unstressed_wd2 = 2;
            (*tr).langopts.param[LOPT_SONORANT_MIN as usize] = 130;
            (*tr).langopts.numbers = NUM_SINGLE_STRESS | NUM_DECIMAL_COMMA;
            (*tr).langopts.numbers2 = (NUM2_THOUSANDPLEX_VAR_THOUSANDS | NUM2_MULTIPLE_ORDINAL) | NUM2_ORDINAL_NO_AND;
            if name2 == ((((b'g' as i32) << 16) + ((b'r' as i32) << 8)) + (b'c' as i32)) {
                (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
            }
        }
        break 's2;
        }
        // 25967
         {
            static mut stress_lengths_eo: [i16; 8] = [150, 140, 180, 180, 0, 0, 200, 200];
            static mut stress_amps_eo: [u8; 8] = [16, 14, 20, 20, 20, 22, 22, 21];
            static mut eo_char_apostrophe: [u16; 2] = [(b'l' as u16), 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_eo), a0(&raw mut stress_amps_eo));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_3;
            (*tr).char_plus_apostrophe = a0(&raw mut eo_char_apostrophe);
            (*tr).langopts.vowel_pause = 2;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = S_FINAL_DIM_ONLY | S_FINAL_NO_2;
            (*tr).langopts.unstressed_wd2 = 2;
            (*tr).langopts.numbers = ((NUM_DECIMAL_COMMA | NUM_OMIT_1_HUNDRED) | NUM_ALLOW_SPACE) | NUM_ROMAN;
        }
        break 's2;
        }
        // 25971 | 24942 | 25441 | 26977 | 7364976
         {
            static mut stress_lengths_es: [i16; 8] = [160, 145, 155, 150, 0, 0, 200, 245];
            static mut stress_amps_es: [u8; 8] = [16, 14, 15, 16, 20, 20, 22, 22];
            static mut ca_punct_within_word: [u16; 3] = [(b'\'' as u16), 0xb7, 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_es), a0(&raw mut stress_amps_es));
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = (S_FINAL_SPANISH | S_FINAL_DIM_ONLY) | S_FINAL_NO_2;
            (*tr).langopts.unstressed_wd1 = 0;
            (*tr).langopts.unstressed_wd2 = 2;
            (*tr).langopts.param[LOPT_SONORANT_MIN as usize] = 120;
            (*tr).langopts.numbers = ((((((NUM_SINGLE_STRESS | NUM_DECIMAL_COMMA) | NUM_AND_UNITS) | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND) | NUM_ROMAN) | NUM_ROMAN_AFTER) | NUM_DFRACTION_4;
            (*tr).langopts.numbers2 = NUM2_MULTIPLE_ORDINAL | NUM2_ORDINAL_NO_AND;
            if name2 == (((b'c' as i32) << 8) + (b'a' as i32)) {
                (*tr).punct_within_word = a0(&raw mut ca_punct_within_word);
                (*tr).langopts.stress_flags = ((S_FINAL_SPANISH | S_FINAL_DIM_ONLY) | S_FINAL_NO_2) | S_NO_AUTO_2;
            } else if name2 == (((b'i' as i32) << 8) + (b'a' as i32)) {
                (*tr).langopts.stress_flags = (S_FINAL_SPANISH | S_FINAL_DIM_ONLY) | S_FINAL_NO_2;
                (*tr).langopts.numbers = (((NUM_DECIMAL_COMMA | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND) | NUM_ROMAN) | NUM_ROMAN_AFTER;
            } else if name2 == (((b'a' as i32) << 8) + (b'n' as i32)) {
                (*tr).langopts.stress_flags = (S_FINAL_SPANISH | S_FINAL_DIM_ONLY) | S_FINAL_NO_2;
                (*tr).langopts.numbers = (((((NUM_SINGLE_STRESS | NUM_DECIMAL_COMMA) | NUM_AND_UNITS) | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND) | NUM_ROMAN) | NUM_ROMAN_ORDINAL;
                (*tr).langopts.numbers2 = NUM2_ORDINAL_NO_AND;
                (*tr).langopts.roman_suffix = a0(&raw mut utf8_ordinal);
            } else if name2 == ((((b'p' as i32) << 16) + ((b'a' as i32) << 8)) + (b'p' as i32)) {
                (*tr).langopts.stress_rule = STRESSPOSN_1R;
                (*tr).langopts.stress_flags = ((S_FINAL_VOWEL_UNSTRESSED | S_FINAL_DIM_ONLY) | S_FINAL_NO_2) | S_NO_AUTO_2;
            } else {
                (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 2;
            }
        }
        break 's2;
        }
        // 25973
         {
            static mut stress_lengths_eu: [i16; 8] = [200, 200, 200, 200, 0, 0, 210, 230];
            static mut stress_amps_eu: [u8; 8] = [16, 16, 18, 18, 18, 18, 18, 18];
            SetupTranslator(tr, a0(&raw mut stress_lengths_eu), a0(&raw mut stress_amps_eu));
            (*tr).langopts.stress_flags = S_FINAL_VOWEL_UNSTRESSED | S_MID_DIM;
            (*tr).langopts.param[LOPT_SUFFIX as usize] = 1;
            (*tr).langopts.numbers = ((((NUM_SINGLE_STRESS | NUM_DECIMAL_COMMA) | NUM_HUNDRED_AND) | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND) | NUM_VIGESIMAL;
        }
        break 's2;
        }
        // 26209
         {
            static mut transpose_map_fa: [i8; 173] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 0, 0, 0, 0, 0, 0, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 45, 0, 0, 0, 0, 0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 47, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 0, 0, 49, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 50, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 51];
            (*tr).transpose_min = 0x620;
            (*tr).transpose_max = 0x6cc;
            (*tr).transpose_map = a0(&raw mut transpose_map_fa);
            (*tr).letter_bits_offset = OFFSET_ARABIC;
            (*tr).langopts.numbers = NUM_AND_UNITS | NUM_HUNDRED_AND;
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
            (*tr).chars_ignore = a0(&raw mut chars_ignore_zwnj_hyphen);
        }
        break 's2;
        }
        // 25972
        (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_4;
        }
        // 26217
         {
            (*tr).langopts.long_stop = 130;
            (*tr).langopts.numbers = ((NUM_DECIMAL_COMMA | NUM_ALLOW_SPACE) | NUM_DFRACTION_2) | NUM_ORDINAL_DOT;
            SetLetterVowel(tr, b'y' as i32);
        }
        break 's2;
        }
        // 26226
         {
            SetupTranslator(tr, a0(&raw mut stress_lengths_fr), a0(&raw mut stress_amps_fr));
            (*tr).langopts.stress_rule = STRESSPOSN_1R;
            (*tr).langopts.stress_flags = S_NO_AUTO_2 | S_FINAL_DIM;
            (*tr).langopts.param[LOPT_IT_LENGTHEN as usize] = 1;
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.accents = 2;
            (*tr).langopts.numbers = ((((((((NUM_SINGLE_STRESS | NUM_DECIMAL_COMMA) | NUM_ALLOW_SPACE) | NUM_OMIT_1_HUNDRED) | NUM_NOPAUSE) | NUM_ROMAN) | NUM_ROMAN_CAPITALS) | NUM_ROMAN_AFTER) | NUM_VIGESIMAL) | NUM_DFRACTION_4;
            SetLetterVowel(tr, b'y' as i32);
        }
        break 's2;
        }
        // 6840683
         {
            (*tr).langopts.stress_flags = S_NO_DIM;
            (*tr).langopts.tone_language = 1;
            (*tr).langopts.tone_numbers = 1;
            (*tr).langopts.ideographs = 1;
        }
        break 's2;
        }
        // 26465 | 26468
         {
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = S_NO_AUTO_2;
            (*tr).langopts.numbers = NUM_OMIT_1_HUNDRED | NUM_OMIT_1_THOUSAND;
            (*tr).langopts.accents = 2;
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 3;
            (*tr).langopts.param[LOPT_IT_LENGTHEN as usize] = 1;
        }
        break 's2;
        }
        // 26478
         {
            (*tr).langopts.stress_rule = STRESSPOSN_1R;
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
        }
        break 's2;
        }
        // 26729 | 28261 | 28530 | 28769 | 26485 | 28018
         {
            static mut stress_lengths_hi: [i16; 8] = [190, 190, 210, 210, 0, 0, 230, 250];
            static mut stress_amps_hi: [u8; 8] = [17, 14, 20, 19, 20, 22, 22, 21];
            SetupTranslator(tr, a0(&raw mut stress_lengths_hi), a0(&raw mut stress_amps_hi));
            (*tr).encoding = ESPEAKNG_ENCODING_ISCII;
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.stress_rule = STRESSPOSN_1RH;
            (*tr).langopts.stress_flags = S_MID_DIM | S_FINAL_DIM;
            (*tr).langopts.numbers = NUM_SWAP_TENS;
            (*tr).langopts.break_numbers = BREAK_LAKH_HI as u32;
            (*tr).letter_bits_offset = OFFSET_DEVANAGARI;
            if name2 == (((b'p' as i32) << 8) + (b'a' as i32)) {
                (*tr).letter_bits_offset = OFFSET_GURMUKHI;
            } else if name2 == (((b'g' as i32) << 8) + (b'u' as i32)) {
                SetupTranslator(tr, a0(&raw mut stress_lengths_equal), a0(&raw mut stress_amps_equal));
                (*tr).letter_bits_offset = OFFSET_GUJARATI;
                (*tr).langopts.stress_rule = STRESSPOSN_2R;
            } else if name2 == (((b'n' as i32) << 8) + (b'e' as i32)) {
                SetupTranslator(tr, a0(&raw mut stress_lengths_equal), a0(&raw mut stress_amps_equal));
                (*tr).langopts.break_numbers = BREAK_LAKH;
                (*tr).langopts.max_digits = 22;
                (*tr).langopts.numbers2 |= NUM2_ENGLISH_NUMERALS;
            } else if name2 == (((b'o' as i32) << 8) + (b'r' as i32)) {
                (*tr).letter_bits_offset = OFFSET_ORIYA;
            }
            SetIndicLetters(tr);
        }
        break 's2;
        }
        // 26738 | 25203 | 29554
         {
            static mut stress_amps_hr: [u8; 8] = [17, 17, 20, 20, 20, 22, 22, 21];
            static mut stress_lengths_hr: [i16; 8] = [180, 160, 200, 200, 0, 0, 220, 230];
            static mut stress_lengths_sr: [i16; 8] = [160, 150, 200, 200, 0, 0, 250, 260];
            strcpy(a0(&raw mut (*tr).dictionary_name), c!("hbs"));
            if name2 == (((b's' as i32) << 8) + (b'r' as i32)) {
                SetupTranslator(tr, a0(&raw mut stress_lengths_sr), a0(&raw mut stress_amps_hr));
            } else {
                SetupTranslator(tr, a0(&raw mut stress_lengths_hr), a0(&raw mut stress_amps_hr));
            }
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_2;
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = S_FINAL_NO_2;
            (*tr).langopts.param[LOPT_REGRESSIVE_VOICING as usize] = 0x3;
            (*tr).langopts.max_initial_consonants = 5;
            (*tr).langopts.spelling_stress = true;
            (*tr).langopts.accents = 1;
            (*tr).langopts.numbers = (((((NUM_SINGLE_STRESS | NUM_HUNDRED_AND) | NUM_OMIT_1_HUNDRED) | NUM_DECIMAL_COMMA) | NUM_THOUS_SPACE) | NUM_DFRACTION_2) | NUM_ROMAN_CAPITALS;
            (*tr).langopts.numbers2 = (NUM2_THOUSANDPLEX_VAR_THOUSANDS | NUM2_THOUSANDPLEX_VAR_MILLIARDS) | NUM2_THOUSANDS_VAR5;
            (*tr).langopts.our_alphabet = OFFSET_CYRILLIC;
            SetLetterVowel(tr, b'y' as i32);
            SetLetterVowel(tr, b'r' as i32);
        }
        break 's2;
        }
        // 26740
        (*tr).langopts.stress_rule = STRESSPOSN_1R;
        (*tr).langopts.stress_flags = S_NO_AUTO_2 | S_FINAL_DIM;
        (*tr).langopts.numbers = ((((NUM_SINGLE_STRESS | NUM_OMIT_1_HUNDRED) | NUM_NOPAUSE) | NUM_ROMAN) | NUM_VIGESIMAL) | NUM_DFRACTION_4;
        break 's2;
        }
        // 26741
         {
            static mut stress_amps_hu: [u8; 8] = [17, 17, 19, 19, 20, 22, 22, 21];
            static mut stress_lengths_hu: [i16; 8] = [185, 195, 195, 190, 0, 0, 210, 220];
            SetupTranslator(tr, a0(&raw mut stress_lengths_hu), a0(&raw mut stress_amps_hu));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_2;
            (*tr).langopts.vowel_pause = 0x20;
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = (((S_FINAL_DIM_ONLY | S_FINAL_NO_2) | S_NO_AUTO_2) | 0x8000) | S_HYPEN_UNSTRESS;
            (*tr).langopts.unstressed_wd1 = 2;
            (*tr).langopts.param[LOPT_ANNOUNCE_PUNCT as usize] = 2;
            (*tr).langopts.numbers = ((((((NUM_DFRACTION_5 | NUM_ALLOW_SPACE) | NUM_ROMAN) | NUM_ROMAN_ORDINAL) | NUM_ROMAN_CAPITALS) | NUM_ORDINAL_DOT) | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND;
            (*tr).langopts.thousands_sep = b' ' as i32;
            (*tr).langopts.decimal_sep = b',' as i32;
            (*tr).langopts.max_roman = 899;
            (*tr).langopts.min_roman = 1;
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.spelling_stress = true;
            SetLengthMods(tr, 3);
        }
        break 's2;
        }
        // 26745
         {
            static mut stress_lengths_hy: [i16; 8] = [250, 200, 250, 250, 0, 0, 250, 250];
            static mut hy_vowels: [i8; 8] = [0x31, 0x35, 0x37, 0x38, 0x3b, 0x48, 0x55, 0];
            static mut hy_consonants: [i8; 31] = [0x32, 0x33, 0x34, 0x36, 0x39, 0x3a, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x46, 0x47, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x54, 0x56, 0];
            static mut hy_consonants2: [i8; 2] = [0x45, 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_hy), null_mut());
            (*tr).langopts.stress_rule = STRESSPOSN_1R;
            (*tr).letter_bits_offset = OFFSET_ARMENIAN;
            memset(a0(&raw mut (*tr).letter_bits) as *mut u8, 0, size_of::<[u8; 256]>() as u64);
            SetLetterBits(tr, LETTERGP_A, a0(&raw mut hy_vowels));
            SetLetterBits(tr, LETTERGP_VOWEL2, a0(&raw mut hy_vowels));
            SetLetterBits(tr, LETTERGP_B, a0(&raw mut hy_consonants));
            SetLetterBits(tr, LETTERGP_C, a0(&raw mut hy_consonants));
            SetLetterBits(tr, LETTERGP_C, a0(&raw mut hy_consonants2));
            (*tr).langopts.max_initial_consonants = 6;
            (*tr).langopts.numbers = (NUM_DECIMAL_COMMA | NUM_ALLOW_SPACE) | NUM_OMIT_1_HUNDRED;
        }
        break 's2;
        }
        // 26991
         {
            static mut stress_lengths_eo: [i16; 8] = [150, 140, 180, 180, 0, 0, 200, 200];
            static mut stress_amps_eo: [u8; 8] = [16, 14, 20, 20, 20, 22, 22, 21];
            static mut eo_char_apostrophe: [u16; 2] = [(b'l' as u16), 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_eo), a0(&raw mut stress_amps_eo));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_3;
            (*tr).char_plus_apostrophe = a0(&raw mut eo_char_apostrophe);
            (*tr).langopts.vowel_pause = 2;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = S_FINAL_DIM_ONLY | S_FINAL_NO_2;
            (*tr).langopts.unstressed_wd2 = 2;
            (*tr).langopts.numbers = ((((NUM_DECIMAL_COMMA | NUM_OMIT_1_HUNDRED) | NUM_ALLOW_SPACE) | NUM_AND_UNITS) | NUM_HUNDRED_AND) | NUM_ROMAN;
        }
        break 's2;
        }
        // 26980 | 28019
         {
            static mut stress_lengths_id: [i16; 8] = [160, 200, 180, 180, 0, 0, 220, 240];
            static mut stress_amps_id: [u8; 8] = [16, 18, 18, 18, 20, 22, 22, 21];
            SetupTranslator(tr, a0(&raw mut stress_lengths_id), a0(&raw mut stress_amps_id));
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.numbers = (NUM_DECIMAL_COMMA | NUM_ALLOW_SPACE) | NUM_ROMAN;
            (*tr).langopts.stress_flags = S_FINAL_DIM_ONLY | S_FINAL_NO_2;
            (*tr).langopts.accents = 2;
        }
        break 's2;
        }
        // 26995
         {
            static mut stress_lengths_is: [i16; 8] = [180, 160, 200, 200, 0, 0, 240, 250];
            static mut is_lettergroup_B: [u16; 9] = [(b'c' as u16), (b'f' as u16), (b'h' as u16), (b'k' as u16), (b'p' as u16), (b't' as u16), (b'x' as u16), 0xfe, 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_is), null_mut());
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = S_FINAL_NO_2;
            (*tr).langopts.param[LOPT_IT_LENGTHEN as usize] = 0x11;
            (*tr).langopts.param[LOPT_REDUCE as usize] = 2;
            ResetLetterBits(tr, 0x18);
            SetLetterBits(tr, 4, c!("kpst"));
            SetLetterBits(tr, 3, c!("jvr"));
            (*tr).letter_groups[1] = a0(&raw mut is_lettergroup_B);
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.numbers = (((NUM_DECIMAL_COMMA | NUM_SINGLE_AND) | NUM_HUNDRED_AND) | NUM_AND_UNITS) | NUM_1900;
            (*tr).langopts.numbers2 = NUM2_THOUSANDPLEX_VAR_THOUSANDS;
        }
        break 's2;
        }
        // 26996
         {
            static mut stress_lengths_it: [i16; 8] = [160, 140, 150, 165, 0, 0, 218, 305];
            static mut stress_amps_it: [u8; 8] = [17, 15, 18, 16, 20, 22, 22, 22];
            SetupTranslator(tr, a0(&raw mut stress_lengths_it), a0(&raw mut stress_amps_it));
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = (S_NO_AUTO_2 | S_FINAL_DIM_ONLY) | S_PRIORITY_STRESS;
            (*tr).langopts.vowel_pause = 1;
            (*tr).langopts.unstressed_wd1 = 0;
            (*tr).langopts.unstressed_wd2 = 2;
            (*tr).langopts.param[LOPT_IT_LENGTHEN as usize] = 2;
            (*tr).langopts.param[LOPT_SONORANT_MIN as usize] = 130;
            (*tr).langopts.param[LOPT_REDUCE as usize] = 1;
            (*tr).langopts.param[LOPT_ALT as usize] = 2;
            (*tr).langopts.numbers = (((((NUM_SINGLE_VOWEL | NUM_OMIT_1_HUNDRED) | NUM_DECIMAL_COMMA) | NUM_DFRACTION_1) | NUM_ROMAN) | NUM_ROMAN_CAPITALS) | NUM_ROMAN_ORDINAL;
            (*tr).langopts.numbers2 = NUM2_NO_TEEN_ORDINALS;
            (*tr).langopts.roman_suffix = a0(&raw mut utf8_ordinal);
            (*tr).langopts.accents = 2;
            SetLetterVowel(tr, b'y' as i32);
        }
        break 's2;
        }
        // 6972015
         {
            static mut stress_lengths_jbo: [i16; 8] = [145, 145, 170, 160, 0, 0, 330, 350];
            static mut jbo_punct_within_word: [u16; 5] = [(b'.' as u16), (b',' as u16), (b'\'' as u16), 0x2c8, 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_jbo), null_mut());
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.vowel_pause = 0x20c;
            (*tr).punct_within_word = a0(&raw mut jbo_punct_within_word);
            (*tr).langopts.param[LOPT_CAPS_IN_WORD as usize] = 1;
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.max_lengthmod = 368;
            (*tr).langopts.numbers = 0;
        }
        break 's2;
        }
        // 27489
         {
            static mut ka_vowels: [i8; 8] = [0x30, 0x34, 0x38, 0x3d, 0x43, 0x55, 0x57, 0];
            static mut ka_consonants: [i8; 34] = [0x31, 0x32, 0x33, 0x35, 0x36, 0x37, 0x39, 0x3a, 0x3b, 0x3c, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x54, 0x56, 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_ta), a0(&raw mut stress_amps_ta));
            memset(a0(&raw mut (*tr).letter_bits) as *mut u8, 0, size_of::<[u8; 256]>() as u64);
            SetLetterBits(tr, LETTERGP_A, a0(&raw mut ka_vowels));
            SetLetterBits(tr, LETTERGP_C, a0(&raw mut ka_consonants));
            SetLetterBits(tr, LETTERGP_VOWEL2, a0(&raw mut ka_vowels));
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = S_FINAL_NO_2;
            (*tr).letter_bits_offset = OFFSET_GEORGIAN;
            (*tr).langopts.max_initial_consonants = 7;
            (*tr).langopts.max_digits = 32;
            (*tr).langopts.numbers = ((((NUM_VIGESIMAL | NUM_AND_UNITS) | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND) | NUM_DFRACTION_5) | NUM_ROMAN;
            (*tr).langopts.alt_alphabet = OFFSET_CYRILLIC;
            (*tr).langopts.alt_alphabet_lang = ((b'r' as i32) << 8) + (b'u' as i32);
        }
        break 's2;
        }
        // 27499
         {
            static mut stress_amps_tr: [u8; 8] = [18, 16, 20, 21, 20, 21, 21, 20];
            static mut stress_lengths_tr: [i16; 8] = [190, 180, 230, 230, 0, 0, 250, 250];
            (*tr).letter_bits_offset = OFFSET_CYRILLIC;
            memset(a0(&raw mut (*tr).letter_bits) as *mut u8, 0, size_of::<[u8; 256]>() as u64);
            SetLetterBits(tr, LETTERGP_A, a0(&raw mut ru_vowels) as *mut i8);
            SetLetterBits(tr, LETTERGP_C, a0(&raw mut ru_consonants) as *mut i8);
            SetLetterBits(tr, LETTERGP_VOWEL2, a0(&raw mut ru_vowels) as *mut i8);
            SetupTranslator(tr, a0(&raw mut stress_lengths_tr), a0(&raw mut stress_amps_tr));
            (*tr).langopts.stress_rule = STRESSPOSN_1RU;
            (*tr).langopts.stress_flags = S_NO_AUTO_2 + S_NO_EOC_LENGTHEN;
            (*tr).langopts.lengthen_tonic = 0;
            (*tr).langopts.param[LOPT_SUFFIX as usize] = 1;
            (*tr).langopts.numbers = NUM_OMIT_1_HUNDRED | NUM_DFRACTION_6;
            (*tr).langopts.max_initial_consonants = 2;
            SetLengthMods(tr, 3);
        }
        break 's2;
        }
        // 27500
         {
            SetupTranslator(tr, a0(&raw mut stress_lengths_equal), a0(&raw mut stress_amps_equal));
            (*tr).langopts.stress_rule = STRESSPOSN_GREENLANDIC;
            (*tr).langopts.stress_flags = S_NO_AUTO_2;
            (*tr).langopts.numbers = (((((((NUM_DECIMAL_COMMA | NUM_SWAP_TENS) | NUM_HUNDRED_AND) | NUM_OMIT_1_HUNDRED) | NUM_ORDINAL_DOT) | NUM_1900) | NUM_ROMAN) | NUM_ROMAN_CAPITALS) | NUM_ROMAN_ORDINAL;
        }
        break 's2;
        }
        // 27503
         {
            static mut ko_ivowels: [i8; 9] = [0x63, 0x64, 0x67, 0x68, 0x6d, 0x72, 0x74, 0x75, 0];
            static mut ko_voiced: [u8; 8] = [0x02, 0x05, 0x06, 0xab, 0xaf, 0xb7, 0xbc, 0];
            (*tr).letter_bits_offset = OFFSET_KOREAN;
            (*tr).langopts.our_alphabet = 0xa700;
            memset(a0(&raw mut (*tr).letter_bits) as *mut u8, 0, size_of::<[u8; 256]>() as u64);
            SetLetterBitsRange(tr, LETTERGP_A, 0x61, 0x75);
            SetLetterBits(tr, LETTERGP_Y, a0(&raw mut ko_ivowels));
            SetLetterBits(tr, LETTERGP_G, a0(&raw mut ko_voiced) as *mut i8);
            (*tr).langopts.stress_rule = STRESSPOSN_2LLH;
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
            (*tr).langopts.numbers = NUM_OMIT_1_HUNDRED;
            (*tr).langopts.numbers2 = NUM2_MYRIADS;
            (*tr).langopts.break_numbers = BREAK_MYRIADS as u32;
            (*tr).langopts.max_digits = 20;
        }
        break 's2;
        }
        // 27509
         {
            static mut stress_amps_ku: [u8; 8] = [18, 18, 20, 20, 20, 22, 22, 21];
            static mut stress_lengths_ku: [i16; 8] = [180, 180, 190, 180, 0, 0, 230, 240];
            SetupTranslator(tr, a0(&raw mut stress_lengths_ku), a0(&raw mut stress_amps_ku));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_9;
            (*tr).langopts.stress_rule = STRESSPOSN_1RU;
            (*tr).langopts.numbers = ((NUM_HUNDRED_AND | NUM_AND_UNITS) | NUM_OMIT_1_HUNDRED) | NUM_AND_HUNDRED;
            (*tr).langopts.max_initial_consonants = 2;
        }
        break 's2;
        }
        // 27513
        (*tr).langopts.numbers = NUM_DEFAULT;
        break 's2;
        }
        // 27745
         {
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_4;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = S_NO_AUTO_2;
            (*tr).langopts.unstressed_wd1 = 0;
            (*tr).langopts.unstressed_wd2 = 2;
            (*tr).langopts.param[LOPT_DIERESES as usize] = 1;
            (*tr).langopts.numbers = NUM_ROMAN;
            (*tr).langopts.max_roman = 5000;
        }
        break 's2;
        }
        // 27764
         {
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_4;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = S_NO_AUTO_2;
            (*tr).langopts.unstressed_wd1 = 0;
            (*tr).langopts.unstressed_wd2 = 2;
            (*tr).langopts.param[LOPT_DIERESES as usize] = 1;
            (*tr).langopts.numbers = ((NUM_DECIMAL_COMMA | NUM_OMIT_1_HUNDRED) | NUM_DFRACTION_4) | NUM_ORDINAL_DOT;
            (*tr).langopts.numbers2 = NUM2_THOUSANDS_VAR4;
            (*tr).langopts.max_roman = 5000;
        }
        break 's2;
        }
        // 27766 | 7107687
         {
            static mut stress_amps_lv: [u8; 8] = [14, 10, 10, 8, 0, 0, 20, 15];
            static mut stress_lengths_lv: [i16; 8] = [180, 180, 180, 160, 0, 0, 230, 180];
            SetupTranslator(tr, a0(&raw mut stress_lengths_lv), a0(&raw mut stress_amps_lv));
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.spelling_stress = true;
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_4;
            (*tr).langopts.max_digits = 33;
            (*tr).langopts.numbers = ((NUM_DECIMAL_COMMA | NUM_OMIT_1_HUNDRED) | NUM_DFRACTION_4) | NUM_ORDINAL_DOT;
            (*tr).langopts.stress_flags = ((S_NO_AUTO_2 | S_FINAL_DIM) | S_FINAL_DIM_ONLY) | S_EO_CLAUSE1;
        }
        break 's2;
        }
        // 28011
         {
            static mut vowels_cyrillic: [u16; 18] = [0x440, 0x430, 0x435, 0x438, 0x439, 0x43e, 0x443, 0x44b, 0x44d, 0x44e, 0x44f, 0x450, 0x451, 0x456, 0x457, 0x45d, 0x45e, 0];
            static mut stress_amps_mk: [u8; 8] = [17, 17, 20, 20, 20, 22, 22, 21];
            static mut stress_lengths_mk: [i16; 8] = [180, 160, 200, 200, 0, 0, 220, 230];
            SetupTranslator(tr, a0(&raw mut stress_lengths_mk), a0(&raw mut stress_amps_mk));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_5;
            (*tr).letter_groups[0] = ({ let v_: *mut u16 = a0(&raw mut vowels_cyrillic); (*tr).letter_groups[7] = v_; v_ });
            (*tr).letter_bits_offset = OFFSET_CYRILLIC;
            (*tr).langopts.stress_rule = STRESSPOSN_3R;
            (*tr).langopts.numbers = (((NUM_DECIMAL_COMMA | NUM_AND_UNITS) | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND) | NUM_DFRACTION_2;
            (*tr).langopts.numbers2 = (NUM2_THOUSANDPLEX_VAR_THOUSANDS | NUM2_THOUSANDPLEX_VAR_MILLIARDS) | NUM2_THOUSANDS_VAR2;
        }
        break 's2;
        }
        // 28020
         {
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_3;
            (*tr).langopts.param[LOPT_REGRESSIVE_VOICING as usize] = 0x100;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.numbers = NUM_DEFAULT;
        }
        break 's2;
        }
        // 28268
         {
            static mut stress_lengths_nl: [i16; 8] = [160, 135, 210, 210, 0, 0, 260, 280];
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.vowel_pause = 0x30;
            (*tr).langopts.param[LOPT_DIERESES as usize] = 1;
            (*tr).langopts.param[LOPT_PREFIXES as usize] = 1;
            (*tr).langopts.param[LOPT_REGRESSIVE_VOICING as usize] = 0x100;
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.numbers = (((((NUM_DECIMAL_COMMA | NUM_SWAP_TENS) | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND) | NUM_ALLOW_SPACE) | NUM_1900) | NUM_ORDINAL_DOT;
            (*tr).langopts.ordinal_indicator = c!("e");
            (*tr).langopts.stress_flags = S_FIRST_PRIMARY;
            memcpy(a0(&raw mut (*tr).stress_lengths) as *mut u8, a0(&raw mut stress_lengths_nl) as *mut u8, size_of::<[i16; 8]>() as u64);
        }
        break 's2;
        }
        // 28258
         {
            static mut stress_lengths_no: [i16; 8] = [160, 140, 200, 200, 0, 0, 220, 230];
            SetupTranslator(tr, a0(&raw mut stress_lengths_no), null_mut());
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.numbers = (((NUM_DECIMAL_COMMA | NUM_HUNDRED_AND) | NUM_ALLOW_SPACE) | NUM_1900) | NUM_ORDINAL_DOT;
        }
        break 's2;
        }
        // 28525
         {
            static mut stress_amps_om: [u8; 8] = [18, 15, 20, 20, 20, 22, 22, 22];
            static mut stress_lengths_om: [i16; 8] = [200, 200, 200, 200, 0, 0, 200, 200];
            SetupTranslator(tr, a0(&raw mut stress_lengths_om), a0(&raw mut stress_amps_om));
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = (S_FINAL_DIM_ONLY | S_FINAL_NO_2) | 0x80000;
            (*tr).langopts.numbers = NUM_OMIT_1_HUNDRED | NUM_HUNDRED_AND;
            (*tr).langopts.numbers2 = NUM2_SWAP_THOUSANDS;
        }
        break 's2;
        }
        // 28780
         {
            static mut stress_lengths_pl: [i16; 8] = [160, 190, 175, 175, 0, 0, 200, 210];
            static mut stress_amps_pl: [u8; 8] = [17, 13, 19, 19, 20, 22, 22, 21];
            SetupTranslator(tr, a0(&raw mut stress_lengths_pl), a0(&raw mut stress_amps_pl));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_2;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = S_FINAL_DIM_ONLY;
            (*tr).langopts.param[LOPT_REGRESSIVE_VOICING as usize] = 0x9;
            (*tr).langopts.max_initial_consonants = 7;
            (*tr).langopts.numbers = (NUM_DECIMAL_COMMA | NUM_ALLOW_SPACE) | NUM_DFRACTION_2;
            (*tr).langopts.numbers2 = NUM2_THOUSANDS_VAR3;
            (*tr).langopts.param[LOPT_COMBINE_WORDS as usize] = 4 + 0x100;
            SetLetterVowel(tr, b'y' as i32);
        }
        break 's2;
        }
        // 28788
         {
            static mut stress_lengths_pt: [i16; 8] = [170, 115, 210, 240, 0, 0, 260, 280];
            static mut stress_amps_pt: [u8; 8] = [16, 11, 19, 21, 20, 22, 22, 21];
            SetupTranslator(tr, a0(&raw mut stress_lengths_pt), a0(&raw mut stress_amps_pt));
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.stress_rule = STRESSPOSN_1R;
            (*tr).langopts.stress_flags = ((S_FINAL_DIM_ONLY | S_FINAL_NO_2) | S_INITIAL_2) | S_PRIORITY_STRESS;
            (*tr).langopts.numbers = (((NUM_DECIMAL_COMMA | NUM_DFRACTION_2) | NUM_HUNDRED_AND) | NUM_AND_UNITS) | NUM_ROMAN_CAPITALS;
            (*tr).langopts.numbers2 = (NUM2_MULTIPLE_ORDINAL | NUM2_NO_TEEN_ORDINALS) | NUM2_ORDINAL_NO_AND;
            (*tr).langopts.max_roman = 5000;
            SetLetterVowel(tr, b'y' as i32);
            ResetLetterBits(tr, 0x2);
            SetLetterBits(tr, 1, c!("bcdfgjkmnpqstvxz"));
            (*tr).langopts.param[LOPT_ALT as usize] = 2;
            (*tr).langopts.accents = 2;
        }
        break 's2;
        }
        // 29295
         {
            static mut stress_lengths_ro: [i16; 8] = [170, 170, 180, 180, 0, 0, 240, 260];
            static mut stress_amps_ro: [u8; 8] = [15, 13, 18, 18, 20, 22, 22, 21];
            SetupTranslator(tr, a0(&raw mut stress_lengths_ro), a0(&raw mut stress_amps_ro));
            (*tr).langopts.stress_rule = STRESSPOSN_1R;
            (*tr).langopts.stress_flags = S_FINAL_VOWEL_UNSTRESSED | S_FINAL_DIM_ONLY;
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_2;
            (*tr).langopts.numbers = (((NUM_DECIMAL_COMMA | NUM_ALLOW_SPACE) | NUM_DFRACTION_3) | NUM_AND_UNITS) | NUM_ROMAN;
            (*tr).langopts.numbers2 = NUM2_THOUSANDPLEX_VAR_ALL;
        }
        break 's2;
        }
        // 29301
        Translator_Russian(tr);
        break 's2;
        }
        // 29547 | 25459
         {
            static mut sk_voiced: [i8; 18] = [98, 100, 103, 106, 108, 109, 110, 114, 118, 119, 122, 97, 101, 105, 111, 117, 121, 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_sk), a0(&raw mut stress_amps_sk));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_2;
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = S_FINAL_DIM_ONLY | S_FINAL_NO_2;
            (*tr).langopts.param[LOPT_REGRESSIVE_VOICING as usize] = 0x3;
            (*tr).langopts.max_initial_consonants = 5;
            (*tr).langopts.spelling_stress = true;
            (*tr).langopts.param[LOPT_COMBINE_WORDS as usize] = 4;
            (*tr).langopts.numbers = (NUM_OMIT_1_HUNDRED | NUM_DFRACTION_2) | NUM_ROMAN;
            (*tr).langopts.numbers2 = NUM2_THOUSANDS_VAR2;
            (*tr).langopts.thousands_sep = 0;
            (*tr).langopts.decimal_sep = b',' as i32;
            if name2 == (((b'c' as i32) << 8) + (b's' as i32)) {
                (*tr).langopts.numbers2 = NUM2_THOUSANDPLEX_VAR_MILLIARDS | NUM2_THOUSANDS_VAR2;
            }
            SetLetterVowel(tr, b'y' as i32);
            SetLetterVowel(tr, b'r' as i32);
            ResetLetterBits(tr, 0x20);
            SetLetterBits(tr, 5, a0(&raw mut sk_voiced));
        }
        break 's2;
        }
        // 29545
         {
            SetupTranslator(tr, a0(&raw mut stress_lengths_ta), a0(&raw mut stress_amps_ta));
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = S_FINAL_DIM_ONLY | S_FINAL_NO_2;
            (*tr).langopts.spelling_stress = true;
            (*tr).letter_bits_offset = OFFSET_SINHALA;
            memset(a0(&raw mut (*tr).letter_bits) as *mut u8, 0, size_of::<[u8; 256]>() as u64);
            SetLetterBitsRange(tr, LETTERGP_A, 0x05, 0x16);
            SetLetterBitsRange(tr, LETTERGP_A, 0x4a, 0x73);
            SetLetterBitsRange(tr, LETTERGP_B, 0x4a, 0x73);
            SetLetterBitsRange(tr, LETTERGP_C, 0x1a, 0x46);
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
            (*tr).langopts.suffix_add_e = (*tr).letter_bits_offset + 0x4a;
            (*tr).langopts.numbers = (NUM_OMIT_1_THOUSAND | NUM_SINGLE_STRESS_L) | NUM_DFRACTION_7;
            (*tr).langopts.numbers2 = NUM2_PERCENT_BEFORE;
            (*tr).langopts.break_numbers = BREAK_LAKH_HI as u32;
        }
        break 's2;
        }
        // 29548
        (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_2;
        (*tr).langopts.stress_rule = STRESSPOSN_2R;
        (*tr).langopts.stress_flags = S_NO_AUTO_2;
        (*tr).langopts.param[LOPT_REGRESSIVE_VOICING as usize] = 0x103;
        (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 0x76;
        (*tr).langopts.param[LOPT_ALT as usize] = 2;
        (*tr).langopts.param[LOPT_IT_LENGTHEN as usize] = 1;
        *(a0(&raw mut (*tr).letter_bits)).offset((b'r' as i32) as isize) = (((*(a0(&raw mut (*tr).letter_bits)).offset((b'r' as i32) as isize)) as i32) | 0x80) as u8;
        (*tr).langopts.numbers = (((((NUM_DECIMAL_COMMA | NUM_ALLOW_SPACE) | NUM_SWAP_TENS) | NUM_OMIT_1_HUNDRED) | NUM_DFRACTION_2) | NUM_ORDINAL_DOT) | NUM_ROMAN;
        (*tr).langopts.numbers2 = NUM2_THOUSANDS_VAR4;
        (*tr).langopts.thousands_sep = b' ' as i32;
        break 's2;
        }
        // 7564650
         {
            static mut stress_amps_fi: [u8; 8] = [18, 16, 22, 22, 20, 22, 22, 22];
            static mut stress_lengths_fi: [i16; 8] = [150, 180, 200, 200, 0, 0, 210, 250];
            SetupTranslator(tr, a0(&raw mut stress_lengths_fi), a0(&raw mut stress_amps_fi));
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = (S_FINAL_DIM_ONLY | S_FINAL_NO_2) | S_2_TO_HEAVY;
            (*tr).langopts.long_stop = 130;
            (*tr).langopts.numbers = ((((NUM_DECIMAL_COMMA | NUM_ALLOW_SPACE) | NUM_SWAP_TENS) | NUM_OMIT_1_HUNDRED) | NUM_DFRACTION_2) | NUM_ORDINAL_DOT;
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.spelling_stress = true;
            (*tr).langopts.intonation_group = 3;
        }
        break 's2;
        }
        // 29553
         {
            static mut stress_lengths_sq: [i16; 8] = [150, 150, 180, 180, 0, 0, 300, 300];
            static mut stress_amps_sq: [u8; 8] = [16, 12, 16, 16, 20, 20, 21, 19];
            SetupTranslator(tr, a0(&raw mut stress_lengths_sq), a0(&raw mut stress_amps_sq));
            (*tr).langopts.stress_rule = STRESSPOSN_1R;
            (*tr).langopts.stress_flags = (S_FINAL_DIM_ONLY | S_FINAL_NO_2) | S_FINAL_VOWEL_UNSTRESSED;
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.numbers = ((NUM_DECIMAL_COMMA | NUM_HUNDRED_AND) | NUM_AND_UNITS) | NUM_DFRACTION_4;
            (*tr).langopts.accents = 2;
        }
        break 's2;
        }
        // 29558
         {
            static mut stress_amps_sv: [u8; 8] = [16, 16, 20, 20, 20, 22, 22, 21];
            static mut stress_lengths_sv: [i16; 8] = [160, 135, 220, 220, 0, 0, 250, 280];
            SetupTranslator(tr, a0(&raw mut stress_lengths_sv), a0(&raw mut stress_amps_sv));
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            SetLetterVowel(tr, b'y' as i32);
            (*tr).langopts.numbers = ((NUM_SINGLE_STRESS | NUM_DECIMAL_COMMA) | NUM_ALLOW_SPACE) | NUM_1900;
            (*tr).langopts.accents = 1;
        }
        break 's2;
        }
        // 29559 | 29806
         {
            static mut stress_lengths_sw: [i16; 8] = [160, 170, 200, 200, 0, 0, 320, 340];
            static mut stress_amps_sw: [u8; 8] = [16, 12, 19, 19, 20, 22, 22, 21];
            SetupTranslator(tr, a0(&raw mut stress_lengths_sw), a0(&raw mut stress_amps_sw));
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.vowel_pause = 1;
            (*tr).langopts.stress_rule = STRESSPOSN_2R;
            (*tr).langopts.stress_flags = S_FINAL_DIM_ONLY | S_FINAL_NO_2;
            (*tr).langopts.max_initial_consonants = 4;
            (*tr).langopts.numbers = ((NUM_AND_UNITS | NUM_HUNDRED_AND) | NUM_SINGLE_AND) | NUM_OMIT_1_HUNDRED;
        }
        break 's2;
        }
        // 29793 | 27502 | 28012 | 29797
         {
            SetupTranslator(tr, a0(&raw mut stress_lengths_ta2), a0(&raw mut stress_amps_ta));
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.stress_flags = S_FINAL_DIM_ONLY | S_FINAL_NO_2;
            (*tr).langopts.spelling_stress = true;
            (*tr).langopts.break_numbers = BREAK_LAKH_DV as u32;
            if name2 == (((b't' as i32) << 8) + (b'a' as i32)) {
                SetupTranslator(tr, a0(&raw mut stress_lengths_ta), null_mut());
                (*tr).letter_bits_offset = OFFSET_TAMIL;
                (*tr).langopts.numbers = NUM_OMIT_1_THOUSAND;
                (*tr).langopts.numbers2 = NUM2_ORDINAL_AND_THOUSANDS;
                (*tr).langopts.param[LOPT_WORD_MERGE as usize] = 1;
            } else if name2 == (((b'm' as i32) << 8) + (b'l' as i32)) {
                static mut stress_lengths_ml: [i16; 8] = [180, 160, 240, 240, 0, 0, 260, 260];
                SetupTranslator(tr, a0(&raw mut stress_lengths_ml), a0(&raw mut stress_amps_equal));
                (*tr).letter_bits_offset = OFFSET_MALAYALAM;
                (*tr).langopts.numbers = NUM_OMIT_1_THOUSAND | NUM_OMIT_1_HUNDRED;
                (*tr).langopts.numbers2 = NUM2_OMIT_1_HUNDRED_ONLY;
                (*tr).langopts.stress_rule = STRESSPOSN_1SL;
            } else if name2 == (((b'k' as i32) << 8) + (b'n' as i32)) {
                (*tr).letter_bits_offset = OFFSET_KANNADA;
                (*tr).langopts.numbers = NUM_DEFAULT;
            } else if name2 == (((b't' as i32) << 8) + (b'e' as i32)) {
                (*tr).letter_bits_offset = OFFSET_TELUGU;
                (*tr).langopts.numbers = NUM_DEFAULT;
                (*tr).langopts.numbers2 = NUM2_ORDINAL_DROP_VOWEL;
            }
            SetIndicLetters(tr);
            SetLetterBitsRange(tr, LETTERGP_B, 0x4e, 0x4e);
        }
        break 's2;
        }
        // 29810 | 24954
         {
            static mut stress_amps_tr: [u8; 8] = [18, 16, 20, 21, 20, 21, 21, 20];
            static mut stress_lengths_tr: [i16; 8] = [190, 180, 200, 230, 0, 0, 240, 250];
            SetupTranslator(tr, a0(&raw mut stress_lengths_tr), a0(&raw mut stress_amps_tr));
            (*tr).encoding = ESPEAKNG_ENCODING_ISO_8859_9;
            (*tr).langopts.stress_rule = STRESSPOSN_1RU;
            (*tr).langopts.stress_flags = S_NO_AUTO_2;
            (*tr).langopts.dotless_i = 1;
            (*tr).langopts.param[LOPT_SUFFIX as usize] = 1;
            if name2 == (((b'a' as i32) << 8) + (b'z' as i32)) {
                (*tr).langopts.numbers = ((((NUM_SINGLE_STRESS | NUM_DECIMAL_COMMA) | NUM_ALLOW_SPACE) | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND) | NUM_DFRACTION_2;
            } else {
                (*tr).langopts.numbers = (((NUM_SINGLE_STRESS | NUM_DECIMAL_COMMA) | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND) | NUM_DFRACTION_2;
            }
            (*tr).langopts.max_initial_consonants = 2;
        }
        break 's2;
        }
        // 29812
         {
            SetCyrillicLetters(tr);
            SetupTranslator(tr, a0(&raw mut stress_lengths_fr), a0(&raw mut stress_amps_fr));
            (*tr).langopts.stress_rule = STRESSPOSN_1R;
            (*tr).langopts.stress_flags = S_NO_AUTO_2;
            (*tr).langopts.numbers = (((NUM_SINGLE_STRESS | NUM_DECIMAL_COMMA) | NUM_OMIT_1_HUNDRED) | NUM_OMIT_1_THOUSAND) | NUM_DFRACTION_4;
        }
        break 's2;
        }
        // 30059
         {
            Translator_Russian(tr);
        }
        break 's2;
        }
        // 30066 | 29540
         {
            (*tr).letter_bits_offset = OFFSET_ARABIC;
            (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
            (*tr).langopts.numbers = NUM_SWAP_TENS;
            (*tr).langopts.break_numbers = BREAK_LAKH_UR as u32;
        }
        break 's2;
        }
        // 30313
         {
            static mut stress_lengths_vi: [i16; 8] = [150, 150, 180, 180, 210, 230, 230, 240];
            static mut stress_amps_vi: [u8; 8] = [16, 16, 16, 16, 22, 22, 22, 22];
            static mut vowels_vi: [u16; 73] = [0x61, 0xe0, 0xe1, 0x1ea3, 0xe3, 0x1ea1, 0x103, 0x1eb1, 0x1eaf, 0x1eb3, 0x1eb5, 0x1eb7, 0xe2, 0x1ea7, 0x1ea5, 0x1ea9, 0x1eab, 0x1ead, 0x65, 0xe8, 0xe9, 0x1ebb, 0x1ebd, 0x1eb9, 0xea, 0x1ec1, 0x1ebf, 0x1ec3, 0x1ec5, 0x1ec7, 0x69, 0xec, 0xed, 0x1ec9, 0x129, 0x1ecb, 0x6f, 0xf2, 0xf3, 0x1ecf, 0xf5, 0x1ecd, 0xf4, 0x1ed3, 0x1ed1, 0x1ed5, 0x1ed7, 0x1ed9, 0x1a1, 0x1edd, 0x1edb, 0x1edf, 0x1ee1, 0x1ee3, 0x75, 0xf9, 0xfa, 0x1ee7, 0x169, 0x1ee5, 0x1b0, 0x1eeb, 0x1ee9, 0x1eed, 0x1eef, 0x1ef1, 0x79, 0x1ef3, 0xfd, 0x1ef7, 0x1ef9, 0x1ef5, 0];
            SetupTranslator(tr, a0(&raw mut stress_lengths_vi), a0(&raw mut stress_amps_vi));
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.stress_rule = STRESSPOSN_1L;
            (*tr).langopts.word_gap = 0x21;
            (*tr).letter_groups[0] = ({ let v_: *mut u16 = a0(&raw mut vowels_vi); (*tr).letter_groups[7] = v_; v_ });
            (*tr).langopts.tone_language = 1;
            (*tr).langopts.unstressed_wd1 = 2;
            (*tr).langopts.numbers = ((NUM_DECIMAL_COMMA | NUM_HUNDRED_AND_DIGIT) | NUM_DFRACTION_4) | NUM_ZERO_HUNDRED;
        }
        break 's2;
        }
        // 7563374
        (*tr).langopts.tone_language = 1;
        (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
        (*tr).langopts.numbers = NUM_DEFAULT;
        (*tr).langopts.break_numbers = BREAK_INDIVIDUAL as u32;
        break 's2;
        }
        // 6516078 | 7959909 | 31336
         {
            static mut stress_lengths_zh: [i16; 8] = [230, 150, 230, 230, 230, 0, 240, 250];
            static mut stress_amps_zh: [u8; 8] = [22, 16, 22, 22, 22, 22, 22, 22];
            SetupTranslator(tr, a0(&raw mut stress_lengths_zh), a0(&raw mut stress_amps_zh));
            (*tr).langopts.stress_rule = STRESSPOSN_1R;
            (*tr).langopts.stress_flags = S_NO_DIM;
            (*tr).langopts.vowel_pause = 0;
            (*tr).langopts.tone_language = 1;
            (*tr).langopts.length_mods0 = (*tr).langopts.length_mods;
            (*tr).langopts.tone_numbers = 1;
            (*tr).langopts.ideographs = 1;
            (*tr).langopts.our_alphabet = 0x3100;
            (*tr).langopts.word_gap = 0x21;
            (*tr).langopts.textmode = true;
            (*tr).langopts.listx = 1;
            if name2 == ((((b'y' as i32) << 16) + ((b'u' as i32) << 8)) + (b'e' as i32)) {
                (*tr).langopts.numbers = NUM_DEFAULT;
                (*tr).langopts.numbers2 = NUM2_ZERO_TENS;
                (*tr).langopts.break_numbers = BREAK_INDIVIDUAL as u32;
            }
        }
        break 's2;
        }
        // _
        (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 1;
        break 's2;
    }
    (*tr).translator_name = name2;
    ProcessLanguageOptions(&raw mut (*tr).langopts);
    return tr;
}

/// tr_languages.cpp:1630
pub unsafe fn ProcessLanguageOptions(mut langopts: *mut LANGUAGE_OPTIONS) {
    if ((*langopts).numbers & NUM_DECIMAL_COMMA) != 0 {
        (*langopts).thousands_sep = b'.' as i32;
        (*langopts).decimal_sep = b',' as i32;
    }
    if ((*langopts).numbers & NUM_THOUS_SPACE) != 0 {
        (*langopts).thousands_sep = 0;
    }
}

/// tr_languages.cpp:1641
unsafe fn Translator_Russian(mut tr: *mut Translator) {
    static mut stress_amps_ru: [u8; 8] = [16, 16, 18, 18, 20, 24, 24, 22];
    static mut stress_lengths_ru: [i16; 8] = [150, 140, 220, 220, 0, 0, 260, 280];
    static mut ru_ivowels: [i8; 5] = [0x15, 0x18, 0x34, 0x37, 0];
    SetupTranslator(tr, a0(&raw mut stress_lengths_ru), a0(&raw mut stress_amps_ru));
    SetCyrillicLetters(tr);
    SetLetterBits(tr, LETTERGP_Y, a0(&raw mut ru_ivowels));
    (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] = 0x432;
    (*tr).langopts.param[LOPT_REGRESSIVE_VOICING as usize] = 0x03;
    (*tr).langopts.param[LOPT_REDUCE as usize] = 2;
    (*tr).langopts.stress_rule = STRESSPOSN_SYLCOUNT;
    (*tr).langopts.stress_flags = S_NO_AUTO_2;
    (*tr).langopts.numbers = NUM_DECIMAL_COMMA | NUM_OMIT_1_HUNDRED;
    (*tr).langopts.numbers2 = NUM2_THOUSANDPLEX_VAR_THOUSANDS | NUM2_THOUSANDS_VAR1;
    (*tr).langopts.max_digits = 32;
    (*tr).langopts.max_initial_consonants = 5;
}
