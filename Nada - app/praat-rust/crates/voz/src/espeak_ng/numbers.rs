// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/numbers.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2015 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2015-2016, 2020 Reece H. Dunn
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

const M_GRAVE: i32 = 13;
const M_ACUTE: i32 = 5;
const M_CIRCUMFLEX: i32 = 9;
const M_TILDE: i32 = 18;
const M_DIAERESIS: i32 = 10;
const M_RING: i32 = 16;
const M_LIGATURE: i32 = 0x8000;
const M_CEDILLA: i32 = 8;
const M_NAME: i32 = 0;
const M_STROKE: i32 = 17;
const CAPITAL: i32 = 0;
const M_MACRON: i32 = 14;
const M_BREVE: i32 = 6;
const M_OGONEK: i32 = 15;
const M_DOT_ABOVE: i32 = 12;
const M_CARON: i32 = 7;
const M_MIDDLE_DOT: i32 = 12;
const M_DOUBLE_ACUTE: i32 = 11;
const M_TURNED: i32 = 2;
const L_ALPHA: i32 = 60;
const M_HOOK: i32 = 21;
const M_IMPLOSIVE: i32 = 21;
const M_CURL: i32 = 4;
const M_RETROFLEX: i32 = 20;
const M_REVERSED: i32 = 3;
const L_SCHWA: i32 = 61;
const L_OPEN_E: i32 = 62;
const M_BAR: i32 = 19;
const M_SMALLCAP: i32 = 1;
const L_GAMMA: i32 = 63;
const L_IOTA: i32 = 64;
const L_PHI: i32 = 67;
const L_RLONG: i32 = 73;
const L_RTAP: i32 = 72;
const L_ESH: i32 = 68;
const L_UPSILON: i32 = 69;
const L_EZH: i32 = 70;
const L_GLOTTAL: i32 = 71;
const L_SUP: i32 = 0x8000;
const L_SUB: i32 = 0x4000;
static mut n_digit_lookup: i32 = 0;
static mut digit_lookup: *mut i8 = null_mut();
static mut speak_missing_thousands: i32 = 0;
static mut number_control: i32 = 0;
static mut accents_tab: [ACCENTS; 22] = [ACCENTS { name: c!("_lig"), accent_flags: 1 }, ACCENTS { name: c!("_smc"), accent_flags: 0 }, ACCENTS { name: c!("_tur"), accent_flags: 0 }, ACCENTS { name: c!("_rev"), accent_flags: 0 }, ACCENTS { name: c!("_crl"), accent_flags: 0 }, ACCENTS { name: c!("_acu"), accent_flags: 0 }, ACCENTS { name: c!("_brv"), accent_flags: 0 }, ACCENTS { name: c!("_hac"), accent_flags: 0 }, ACCENTS { name: c!("_ced"), accent_flags: 0 }, ACCENTS { name: c!("_cir"), accent_flags: 0 }, ACCENTS { name: c!("_dia"), accent_flags: 0 }, ACCENTS { name: c!("_ac2"), accent_flags: 0 }, ACCENTS { name: c!("_dot"), accent_flags: 0 }, ACCENTS { name: c!("_grv"), accent_flags: 0 }, ACCENTS { name: c!("_mcn"), accent_flags: 0 }, ACCENTS { name: c!("_ogo"), accent_flags: 0 }, ACCENTS { name: c!("_rng"), accent_flags: 0 }, ACCENTS { name: c!("_stk"), accent_flags: 0 }, ACCENTS { name: c!("_tld"), accent_flags: 0 }, ACCENTS { name: c!("_bar"), accent_flags: 0 }, ACCENTS { name: c!("_rfx"), accent_flags: 0 }, ACCENTS { name: c!("_hok"), accent_flags: 0 }];
static mut non_ascii_tab: [i16; 15] = [0, 0x3b1, 0x259, 0x25b, 0x3b3, 0x3b9, 0x153, 0x3c9, 0x3c6, 0x283, 0x3c5, 0x292, 0x294, 0x27e, 0x27c];
static mut letter_accents_0e0: [u16; 160] = [870, 358, 614, 1190, 678, 1062, 35494, 552, 874, 362, 618, 682, 878, 366, 622, 686, 41, 1203, 884, 372, 628, 1204, 692, 0, 1140, 890, 378, 634, 698, 382, 57, 702, CAPITAL as u16, 934, CAPITAL as u16, 422, CAPITAL as u16, 998, CAPITAL as u16, 360, CAPITAL as u16, 616, CAPITAL as u16, 808, CAPITAL as u16, 488, CAPITAL as u16, 489, CAPITAL as u16, 1129, CAPITAL as u16, 938, CAPITAL as u16, 426, CAPITAL as u16, 810, CAPITAL as u16, 1002, CAPITAL as u16, 490, CAPITAL as u16, 620, CAPITAL as u16, 428, CAPITAL as u16, 812, CAPITAL as u16, 556, CAPITAL as u16, 621, CAPITAL as u16, 1133, CAPITAL as u16, 1198, CAPITAL as u16, 942, CAPITAL as u16, 430, CAPITAL as u16, 1006, CAPITAL as u16, 46, CAPITAL as u16, 35822, CAPITAL as u16, 623, CAPITAL as u16, 560, 48, CAPITAL as u16, 369, CAPITAL as u16, 561, CAPITAL as u16, 497, CAPITAL as u16, 817, CAPITAL as u16, 1137, CAPITAL as u16, 371, CAPITAL as u16, 563, CAPITAL as u16, 499, 51, CAPITAL as u16, 51, CAPITAL as u16, 948, CAPITAL as u16, 436, CAPITAL as u16, 756, CAPITAL as u16, 35508, CAPITAL as u16, 375, CAPITAL as u16, 567, CAPITAL as u16, 503, CAPITAL as u16, 376, CAPITAL as u16, 632, CAPITAL as u16, 568, CAPITAL as u16, 504, CAPITAL as u16, 569, CAPITAL as u16, 505, CAPITAL as u16, 1145, CAPITAL as u16, 1210, CAPITAL as u16, 954, CAPITAL as u16, 442, CAPITAL as u16, 1082, CAPITAL as u16, 762, CAPITAL as u16, 1018, CAPITAL as u16, 636, CAPITAL as u16, 638, CAPITAL as u16, CAPITAL as u16, 383, CAPITAL as u16, 831, CAPITAL as u16, 511, 56];
static mut letter_accents_250: [u16; 89] = [166, 1, 129, 1383, 0, 296, 1321, 1385, 234, 0, 1346, 0, 195, 7491, 0, 1263, 1388, 44, 108, 4, 0, 173, 1389, 0, 1262, 5, 110, 1201, 1265, 1329, 36849, 178, 0, 1394, 0, 1331, 115, 1268, 39604, 0, 8, 183, 142, 5431, 0, 1335, 0, 205, 119, 2231, 1336, 0, 1391, 201, 265, 185, 1337, 1274, 10, 1403, 187, 188, 190, 126, 1343, 319, 0, 267, 0, 204, 140, 0, 0, 103, 0, 3436, 109, 303, 176, 113, 1398, 1100, 7244, 36841, 0, 53225, 36409, 0, 52793];
static mut derived_letters: [u16; 126] = [0x00aa, 32865, 0x00b2, 32818, 0x00b3, 32819, 0x00b9, 32817, 0x00ba, 32879, 0x02b0, 32872, 0x02b1, 33382, 0x02b2, 32874, 0x02b3, 32882, 0x02b4, 33401, 0x02b5, 33403, 0x02b6, 33409, 0x02b7, 32887, 0x02b8, 32889, 0x02c0, 33428, 0x02c1, 33429, 0x02e0, 33379, 0x02e1, 32876, 0x02e2, 32883, 0x02e3, 32888, 0x2070, 32816, 0x2071, 32873, 0x2074, 32820, 0x2075, 32821, 0x2076, 32822, 0x2077, 32823, 0x2078, 32824, 0x2079, 32825, 0x207a, 32811, 0x207b, 32813, 0x207c, 32829, 0x207d, 32808, 0x207e, 32809, 0x207f, 32878, 0x2080, 16432, 0x2081, 16433, 0x2082, 16434, 0x2083, 16435, 0x2084, 16436, 0x2085, 16437, 0x2086, 16438, 0x2087, 16439, 0x2088, 16440, 0x2089, 16441, 0x208a, 16427, 0x208b, 16429, 0x208c, 16445, 0x208d, 16424, 0x208e, 16425, 0x2090, 16481, 0x2091, 16485, 0x2092, 16495, 0x2093, 16504, 0x2094, 16985, 0x2095, 16488, 0x2096, 16491, 0x2097, 16492, 0x2098, 16493, 0x2099, 16494, 0x209a, 16496, 0x209b, 16499, 0x209c, 16500, 0, 0];
static mut ph_ordinal2: [i8; 12] = [0; 12];
static mut ph_ordinal2x: [i8; 12] = [0; 12];

/// numbers.cpp:394
unsafe fn LookupLetter2(mut tr: *mut Translator, mut letter: u32, mut ph_buf: *mut i8) -> i32 {
    let mut len: i32 = 0;
    let mut single_letter: [i8; 10] = [0; 10];
    single_letter[0] = 0;
    single_letter[1] = b'_' as i8;
    len = utf8_out(letter, a0(&raw mut single_letter).offset(2));
    *a0(&raw mut single_letter).offset((len + 2) as isize) = b' ' as i8;
    *a0(&raw mut single_letter).offset((len + 3) as isize) = 0;
    if Lookup(tr, a0(&raw mut single_letter).offset(1), ph_buf) == 0 {
        single_letter[1] = b' ' as i8;
        if Lookup(tr, a0(&raw mut single_letter).offset(2), ph_buf) == 0 {
            TranslateRules(tr, a0(&raw mut single_letter).offset(2), ph_buf, 20, null_mut(), 0, null_mut());
        }
    }
    return (*ph_buf.offset(0)) as i32;
}

/// numbers.cpp:413
pub unsafe fn LookupAccentedLetter(mut tr: *mut Translator, mut letter: u32, mut ph_buf: *mut i8) {
    let mut accent_data: i32 = 0;
    let mut accent1: i32 = 0;
    let mut accent2: i32 = 0;
    let mut flags1: i32 = 0;
    let mut flags2: i32 = 0;
    let mut basic_letter: i32 = 0;
    let mut letter2: i32 = 0;
    let mut ph_letter1: [i8; 30] = [0; 30];
    let mut ph_letter2: [i8; 30] = [0; 30];
    let mut ph_accent1: [i8; 30] = [0; 30];
    let mut ph_accent2: [i8; 30] = [0; 30];
    ph_accent2[0] = 0;
    if (letter >= 0xe0) && (letter < 0x17f) {
        accent_data = (*a0(&raw mut letter_accents_0e0).offset(letter.wrapping_sub(0xe0) as isize)) as i32;
    } else if (letter >= 0x250) && (letter <= 0x2a8) {
        accent_data = (*a0(&raw mut letter_accents_250).offset(letter.wrapping_sub(0x250) as isize)) as i32;
    }
    if accent_data != 0 {
        basic_letter = (accent_data & 0x3f) + 59;
        if basic_letter < (b'a' as i32) {
            basic_letter = (*a0(&raw mut non_ascii_tab).offset((basic_letter - 59) as isize)) as i32;
        }
        if (accent_data & M_LIGATURE) != 0 {
            letter2 = (accent_data >> 6) & 0x3f;
            letter2 += 59;
            accent2 = (accent_data >> 12) & 0x7;
        } else {
            accent1 = (accent_data >> 6) & 0x1f;
            accent2 = (accent_data >> 11) & 0xf;
        }
        if (accent1 == 0) && ((accent_data & M_LIGATURE) == 0) {
            return;
        }
        if ({ let v_: i32 = Lookup(tr, (*a0(&raw mut accents_tab).offset(accent1 as isize)).name, a0(&raw mut ph_accent1)); flags1 = v_; v_ }) != 0 {
            if LookupLetter2(tr, basic_letter as u32, a0(&raw mut ph_letter1)) != 0 {
                if accent2 != 0 {
                    flags2 = Lookup(tr, (*a0(&raw mut accents_tab).offset(accent2 as isize)).name, a0(&raw mut ph_accent2));
                    if (flags2 & FLAG_ACCENT_BEFORE) != 0 {
                        strcpy(ph_buf, a0(&raw mut ph_accent2));
                        ph_buf = ph_buf.offset(strlen(ph_buf) as isize);
                        ph_accent2[0] = 0;
                    }
                }
                if letter2 != 0 {
                    LookupLetter2(tr, letter2 as u32, a0(&raw mut ph_letter2));
                    sprintf(ph_buf, c!("%s%c%s%c%s%s"), &[arg_(a0(&raw mut ph_accent1)), V::I(phonPAUSE_VSHORT as i64), arg_(a0(&raw mut ph_letter1)), V::I(phonSTRESS_P as i64), arg_(a0(&raw mut ph_letter2)), arg_(a0(&raw mut ph_accent2))]);
                } else {
                    if accent1 == 0 {
                        strcpy(ph_buf, a0(&raw mut ph_letter1));
                    } else if ((((*tr).langopts.accents & 1) != 0) || ((flags1 & FLAG_ACCENT_BEFORE) != 0)) || (((*a0(&raw mut accents_tab).offset(accent1 as isize)).accent_flags & 1) != 0) {
                        sprintf(ph_buf, c!("%s%c%c%s"), &[arg_(a0(&raw mut ph_accent1)), V::I(phonPAUSE_VSHORT as i64), V::I(phonSTRESS_P as i64), arg_(a0(&raw mut ph_letter1))]);
                    } else {
                        sprintf(ph_buf, c!("%c%s%c%s%c"), &[V::I(phonSTRESS_2 as i64), arg_(a0(&raw mut ph_letter1)), V::I(phonPAUSE_VSHORT as i64), arg_(a0(&raw mut ph_accent1)), V::I(phonPAUSE_VSHORT as i64)]);
                    }
                }
            }
        }
    }
}

/// numbers.cpp:480
pub unsafe fn LookupLetter(mut tr: *mut Translator, mut letter: u32, mut next_byte: i32, mut ph_buf1: *mut i8, mut control: i32) {
    let mut len: i32 = 0;
    let mut single_letter: [i8; 10] = [0; 10];
    let mut dict_flags: [u32; 2] = [0; 2];
    let mut ph_buf3: [i8; 40] = [0; 40];
    *ph_buf1.offset(0) = 0;
    len = utf8_out(letter, a0(&raw mut single_letter).offset(2));
    *a0(&raw mut single_letter).offset((len + 2) as isize) = b' ' as i8;
    if next_byte == (-1) {
        if Lookup(tr, a0(&raw mut single_letter).offset(2), ph_buf1) != 0 {
            return;
        }
        single_letter[1] = b'_' as i8;
        if Lookup(tr, a0(&raw mut single_letter).offset(1), a0(&raw mut ph_buf3)) != 0 {
            return;
        }
        if (*tr).translator_name == (((b'e' as i32) << 8) + (b'n' as i32)) {
            return;
        }
        SetTranslator3(c!("en"));
        if Lookup(translator3, a0(&raw mut single_letter).offset(2), a0(&raw mut ph_buf3)) != 0 {
            sprintf(ph_buf1, c!("%c"), &[V::I(phonSWITCH as i64)]);
        }
        SelectPhonemeTable((*voice).phoneme_tab_ix);
        return;
    }
    if (letter <= 32) || (iswspace_portable(letter as u16) != 0) {
        sprintf(a0(&raw mut single_letter).offset(1), c!("_#%d "), &[V::I(letter as i64)]);
        Lookup(tr, a0(&raw mut single_letter).offset(1), ph_buf1);
        return;
    }
    if next_byte != (b' ' as i32) {
        next_byte = RULE_SPELLING;
    }
    *a0(&raw mut single_letter).offset((3 + len) as isize) = next_byte as i8;
    single_letter[1] = b'_' as i8;
    dict_flags[1] = 0;
    if Lookup(tr, a0(&raw mut single_letter).offset(1), a0(&raw mut ph_buf3)) == 0 {
        single_letter[1] = b' ' as i8;
        if Lookup(tr, a0(&raw mut single_letter).offset(2), a0(&raw mut ph_buf3)) == 0 {
            TranslateRules(tr, a0(&raw mut single_letter).offset(2), a0(&raw mut ph_buf3), (size_of::<[i8; 40]>() as u64) as i32, null_mut(), FLAG_NO_TRACE, null_mut());
        }
    }
    if (ph_buf3[0] as i32) == 0 {
        LookupAccentedLetter(tr, letter, a0(&raw mut ph_buf3));
    }
    strcpy(ph_buf1, a0(&raw mut ph_buf3));
    if (((*ph_buf1.offset(0)) as i32) == 0) || (((*ph_buf1.offset(0)) as i32) == phonSWITCH) {
        return;
    }
    dict_flags[0] = 0;
    dict_flags[1] = 0;
    SetWordStress(tr, ph_buf1, a0(&raw mut dict_flags), -1, control & 1);
}

/// numbers.cpp:624
pub unsafe fn IsSuperscript(mut letter: i32) -> i32 {
    let mut ix: i32 = 0;
    let mut c: i32 = 0;
    ix = 0;
    'l1: while ({ let v_: i32 = (*a0(&raw mut derived_letters).offset(ix as isize)) as i32; c = v_; v_ }) != 0 {
        if c > letter {
            break 'l1;
        }
        if c == letter {
            return (*a0(&raw mut derived_letters).offset((ix + 1) as isize)) as i32;
        }
        ix += 2;
    }
    return 0;
}

/// numbers.cpp:639
pub unsafe fn SetSpellingStress(mut tr: *mut Translator, mut phonemes: *mut i8, mut control: i32, mut n_chars: i32) {
    let mut ix: i32 = 0;
    let mut c: u32 = 0;
    let mut n_stress: i32 = 0;
    let mut prev: i32 = 0;
    let mut count: i32 = 0;
    let mut buf: [u8; 200] = [0; 200];
    ix = 0;
    while ({ let v_: u32 = (*phonemes.offset(ix as isize)) as u32; c = v_; v_ }) != 0 {
        if (c == (phonSTRESS_P as u32)) && (prev != phonSWITCH) {
            n_stress += 1;
        }
        *a0(&raw mut buf).offset(ix as isize) = ({ let v_: i32 = c as i32; prev = v_; v_ }) as u8;
        ix += 1;
    }
    *a0(&raw mut buf).offset(ix as isize) = 0;
    count = 0;
    prev = 0;
    ix = 0;
    while ({ let v_: u32 = (*a0(&raw mut buf).offset(ix as isize)) as u32; c = v_; v_ }) != 0 {
        'c4: {
            if ((c == (phonSTRESS_P as u32)) && (n_chars > 1)) && (prev != phonSWITCH) {
                count += 1;
                if (*tr).langopts.spelling_stress {
                    if count > 1 {
                        c = phonSTRESS_3 as u32;
                    }
                } else {
                    if count != n_stress {
                        if ((count % 3) != 0) || (count == (n_stress - 1)) {
                            c = phonSTRESS_3 as u32;
                        }
                    }
                }
            } else if c == 0xff {
                if (control < 2) || (ix == 0) {
                    break 'c4;
                }
                if ((count % 3) == 0) || (control > 2) {
                    c = phonPAUSE_NOLINK as u32;
                } else {
                    c = phonPAUSE_VSHORT as u32;
                }
            }
            *post(&raw mut phonemes, 1) = ({ let v_: i32 = c as i32; prev = v_; v_ }) as i8;
        }
        ix += 1;
    }
    if control >= 2 {
        *post(&raw mut phonemes, 1) = phonPAUSE_NOLINK as i8;
    }
    *phonemes = 0;
}

/// numbers.cpp:693
unsafe fn CheckDotOrdinal(mut tr: *mut Translator, mut word: *mut i8, mut word_end: *mut i8, mut wtab: *mut WORD_TAB, mut roman: i32) -> i32 {
    let mut ordinal: i32 = 0;
    let mut c2: i32 = 0;
    let mut nextflags: i32 = 0;
    if ((((*tr).langopts.numbers & NUM_ORDINAL_DOT) != 0) && ((((*word_end.offset(0)) as i32) == (b'.' as i32)) || (((*wtab.offset(0)).flags & (FLAG_HAS_DOT as u32)) != 0))) && (((*wtab.offset(1)).flags & (FLAG_NOSPACE as u32)) == 0) {
        if (roman != 0) || (((*wtab.offset(1)).flags & (FLAG_FIRST_UPPER as u32)) == 0) {
            if ((*word_end.offset(0)) as i32) == (b'.' as i32) {
                utf8_in(&raw mut c2, word_end.offset(2));
            } else {
                utf8_in(&raw mut c2, word_end.offset(0));
            }
            if ((((*word_end.offset(0)) as i32) != 0) && (((*word_end.offset(1)) as i32) != 0)) && (((c2 == 0) || (((*wtab.offset(0)).flags & (FLAG_COMMA_AFTER as u32)) != 0)) || (IsAlpha(c2 as u32) != 0)) {
                ordinal = 2;
                if ((*word_end.offset(0)) as i32) == (b'.' as i32) {
                    *word_end.offset(0) = b' ' as i8;
                }
                if (roman == 0) && ((*tr).translator_name == (((b'h' as i32) << 8) + (b'u' as i32))) {
                    nextflags = 0;
                    if IsAlpha(c2 as u32) != 0 {
                        nextflags = TranslateWord(tr, word_end.offset(2), null_mut(), null_mut());
                    }
                    if (((*tr).prev_dict_flags[0] & FLAG_ALT_TRANS) != 0) && (((c2 == 0) || (((*wtab.offset(0)).flags & (FLAG_COMMA_AFTER as u32)) != 0)) || (iswdigit_portable(c2 as u16) != 0)) {
                        ordinal = 0;
                    }
                    if (nextflags & FLAG_ALT_TRANS) != 0 {
                        ordinal = 0;
                    }
                    if (nextflags & FLAG_ALT3_TRANS) != 0 {
                        if ((*word.offset(-2)) as i32) == (b'-' as i32) {
                            ordinal = 0;
                        }
                        if ((*tr).prev_dict_flags[0] & (FLAG_ALT_TRANS | FLAG_ALT3_TRANS)) != 0 {
                            ordinal = 0x22;
                        }
                    }
                }
            }
        }
    }
    return ordinal;
}

/// numbers.cpp:740
unsafe fn hu_number_e(mut word: *mut i8, mut thousandplex: i32, mut value: i32) -> i32 {
    if (((*word.offset(0)) as i32) == (b'a' as i32)) || (((*word.offset(0)) as i32) == (b'e' as i32)) {
        if ((((*word.offset(1)) as i32) == (b' ' as i32)) || (((*word.offset(1)) as i32) == (b'z' as i32))) || ((((*word.offset(1)) as i32) == (b't' as i32)) && (((*word.offset(2)) as i32) == (b't' as i32))) {
            return 0;
        }
        if ((thousandplex == 1) || ((value % 1000) == 0)) && (((*word.offset(1)) as i32) == (b'l' as i32)) {
            return 0;
        }
        return 1;
    }
    return 0;
}

/// numbers.cpp:756
pub unsafe fn TranslateRoman(mut tr: *mut Translator, mut word: *mut i8, mut ph_out: *mut i8, mut wtab: *mut WORD_TAB) -> i32 {
    let mut c: i32 = 0;
    let mut p: *mut i8 = null_mut();
    let mut p2: *mut i8 = null_mut();
    let mut acc: i32 = 0;
    let mut prev: i32 = 0;
    let mut value: i32 = 0;
    let mut subtract: i32 = 0;
    let mut repeat: i32 = 0;
    let mut word_start: *mut i8 = null_mut();
    let mut num_control: i32 = 0;
    let mut flags: [u32; 2] = [0; 2];
    let mut ph_roman: [i8; 30] = [0; 30];
    let mut number_chars: [i8; 160] = [0; 160];
    static mut roman_numbers: [i8; 8] = [105, 120, 99, 109, 118, 108, 100, 0];
    static mut roman_values: [i32; 7] = [1, 10, 100, 1000, 5, 50, 500];
    acc = 0;
    prev = 0;
    subtract = 0x7fff;
    *ph_out.offset(0) = 0;
    flags[0] = 0;
    flags[1] = 0;
    if ((((*tr).langopts.numbers & NUM_ROMAN_CAPITALS) != 0) && (((*wtab.offset(0)).flags & (FLAG_ALL_UPPER as u32)) == 0)) || (IsDigit09((*word.offset(-2)) as u32) != 0) {
        return 0;
    }
    if ((*word.offset(1)) as i32) == (b' ' as i32) {
        if (((*tr).langopts.numbers & ((NUM_ROMAN_CAPITALS | NUM_ROMAN_ORDINAL) | NUM_ORDINAL_DOT)) != 0) && (((*wtab.offset(0)).flags & (FLAG_HAS_DOT as u32)) != 0) {
        } else {
            return 0;
        }
    }
    word_start = word;
    while ({ let v_: i32 = (*post(&raw mut word, 1)) as i32; c = v_; v_ }) != (b' ' as i32) {
        if ({ let v_: *mut i8 = strchr(a0(&raw mut roman_numbers), c); p2 = v_; v_ }).is_null() {
            return 0;
        }
        value = *a0(&raw mut roman_values).offset(dif(p2, a0(&raw mut roman_numbers)) as isize);
        if value == prev {
            repeat += 1;
            if repeat >= 3 {
                return 0;
            }
        } else {
            repeat = 0;
        }
        if ((prev > 1) && (prev != 10)) && (prev != 100) {
            if value >= prev {
                return 0;
            }
        }
        if (prev != 0) && (prev < value) {
            if ((acc % 10) != 0) || ((prev * 10) < value) {
                return 0;
            }
            subtract = prev;
            value -= subtract;
        } else if value >= subtract {
            return 0;
        } else {
            acc += prev;
        }
        prev = value;
    }
    if IsDigit09((*word.offset(0)) as u32) != 0 {
        return 0;
    }
    acc += prev;
    if acc < (*tr).langopts.min_roman {
        return 0;
    }
    if acc > (*tr).langopts.max_roman {
        return 0;
    }
    Lookup(tr, c!("_roman"), a0(&raw mut ph_roman));
    p = ph_out.offset(0);
    if ((*tr).langopts.numbers & NUM_ROMAN_AFTER) == 0 {
        strcpy(ph_out, a0(&raw mut ph_roman));
        p = ph_out.offset(strlen(a0(&raw mut ph_roman)) as isize);
    }
    sprintf(a0(&raw mut number_chars), c!("  %d %s    "), &[V::I(acc as i64), arg_((*tr).langopts.roman_suffix)]);
    if ((*word.offset(0)) as i32) == (b'.' as i32) {
        return 0;
    }
    if CheckDotOrdinal(tr, word_start, word, wtab, 1) != 0 {
        (*wtab.offset(0)).flags |= FLAG_ORDINAL as u32;
    }
    if ((*tr).langopts.numbers & NUM_ROMAN_ORDINAL) != 0 {
        if (*tr).translator_name == (((b'h' as i32) << 8) + (b'u' as i32)) {
            if ((*wtab.offset(0)).flags & (FLAG_ORDINAL as u32)) == 0 {
                if (((*wtab.offset(0)).flags & (FLAG_HYPHEN_AFTER as u32)) != 0) && (hu_number_e(word, 0, acc) != 0) {
                    num_control |= 1;
                } else {
                    return 0;
                }
            }
        } else {
            (*wtab.offset(0)).flags |= FLAG_ORDINAL as u32;
        }
    }
    (*tr).prev_dict_flags[0] = 0;
    (*tr).prev_dict_flags[1] = 0;
    TranslateNumber(tr, a0(&raw mut number_chars).offset(2), p, a0(&raw mut flags), wtab, num_control);
    if ((*tr).langopts.numbers & NUM_ROMAN_AFTER) != 0 {
        strcat(ph_out, a0(&raw mut ph_roman));
    }
    return 1;
}

/// numbers.cpp:872
unsafe fn M_Variant(mut value: i32) -> *mut i8 {
    let mut teens: bool = false;
    if ((value % 100) > 10) && ((value % 100) < 20) {
        teens = true;
    }
    match (*translator).langopts.numbers2 & NUM2_THOUSANDS_VAR_BITS {
        NUM2_THOUSANDS_VAR1 => {
            if teens == false {
                if (value % 10) == 1 {
                    return c!("1MA");
                }
                if ((value % 10) >= 2) && ((value % 10) <= 4) {
                    return c!("0MA");
                }
            }
        }
        NUM2_THOUSANDS_VAR2 => {
            if (value >= 2) && (value <= 4) {
                return c!("0MA");
            }
        }
        NUM2_THOUSANDS_VAR3 => {
            if (teens == false) && (((value % 10) >= 2) && ((value % 10) <= 4)) {
                return c!("0MA");
            }
        }
        NUM2_THOUSANDS_VAR4 => {
            if (teens == true) || ((value % 10) == 0) {
                return c!("0MB");
            }
            if (value % 10) == 1 {
                return c!("0MA");
            }
        }
        NUM2_THOUSANDS_VAR5 => {
            if teens == false {
                if (value % 10) == 1 {
                    return c!("1M");
                }
                if ((value % 10) >= 2) && ((value % 10) <= 4) {
                    return c!("0MA");
                }
            }
        }
        _ => {}
    }
    return c!("0M");
}

/// numbers.cpp:917
unsafe fn LookupThousands(mut tr: *mut Translator, mut value: i32, mut thousandplex: i32, mut thousands_exact: i32, mut ph_out: *mut i8) -> i32 {
    let mut found: i32 = 0;
    let mut found_value: i32 = 0;
    let mut string: [i8; 14] = [0; 14];
    let mut ph_of: [i8; 12] = [0; 12];
    let mut ph_thousands: [i8; 40] = [0; 40];
    let mut ph_buf: [i8; 40] = [0; 40];
    ph_of[0] = 0;
    if value > 0 {
        if (thousands_exact & 1) != 0 {
            if (thousands_exact & 2) != 0 {
                sprintf(a0(&raw mut string), c!("_%dM%do"), &[V::I(value as i64), V::I(thousandplex as i64)]);
                found_value = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_thousands));
            }
            if (found_value == 0) && ((number_control & 1) != 0) {
                sprintf(a0(&raw mut string), c!("_%dM%de"), &[V::I(value as i64), V::I(thousandplex as i64)]);
                found_value = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_thousands));
            }
            if found_value == 0 {
                sprintf(a0(&raw mut string), c!("_%dM%dx"), &[V::I(value as i64), V::I(thousandplex as i64)]);
                found_value = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_thousands));
            }
        }
        if found_value == 0 {
            sprintf(a0(&raw mut string), c!("_%dM%d"), &[V::I(value as i64), V::I(thousandplex as i64)]);
            found_value = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_thousands));
        }
    }
    if found_value == 0 {
        if (value % 100) >= 20 {
            Lookup(tr, c!("_0of"), a0(&raw mut ph_of));
        }
        found = 0;
        if (thousands_exact & 1) != 0 {
            if (thousands_exact & 2) != 0 {
                sprintf(a0(&raw mut string), c!("_%s%do"), &[arg_(M_Variant(value)), V::I(thousandplex as i64)]);
                found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_thousands));
            }
            if (found == 0) && ((number_control & 1) != 0) {
                sprintf(a0(&raw mut string), c!("_%s%de"), &[arg_(M_Variant(value)), V::I(thousandplex as i64)]);
                found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_thousands));
            }
            if found == 0 {
                sprintf(a0(&raw mut string), c!("_%s%dx"), &[arg_(M_Variant(value)), V::I(thousandplex as i64)]);
                found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_thousands));
            }
        }
        if found == 0 {
            sprintf(a0(&raw mut string), c!("_%s%d"), &[arg_(M_Variant(value)), V::I(thousandplex as i64)]);
            if Lookup(tr, a0(&raw mut string), a0(&raw mut ph_thousands)) == 0 {
                if thousandplex > 3 {
                    sprintf(a0(&raw mut string), c!("_0M%d"), &[V::I((thousandplex - 1) as i64)]);
                    if Lookup(tr, a0(&raw mut string), a0(&raw mut ph_buf)) == 0 {
                        Lookup(tr, c!("_0M2"), a0(&raw mut ph_thousands));
                        speak_missing_thousands = 3;
                    }
                }
                if (ph_thousands[0] as i32) == 0 {
                    sprintf(a0(&raw mut string), c!("_%dM1"), &[V::I(value as i64)]);
                    if ({ let v_: i32 = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_thousands)); found_value = v_; v_ }) == 0 {
                        Lookup(tr, c!("_0M1"), a0(&raw mut ph_thousands));
                    }
                    speak_missing_thousands = 2;
                }
            }
        }
    }
    sprintf(ph_out, c!("%s%s"), &[arg_(a0(&raw mut ph_of)), arg_(a0(&raw mut ph_thousands))]);
    if ((value == 1) && (thousandplex == 1)) && (((*tr).langopts.numbers & NUM_OMIT_1_THOUSAND) != 0) {
        return 1;
    }
    return found_value;
}

/// numbers.cpp:1006
unsafe fn LookupNum2(mut tr: *mut Translator, mut value: i32, mut thousandplex: i32, mut control: i32, mut ph_out: *mut i8) -> i32 {
    let mut found: i32 = 0;
    let mut ix: i32 = 0;
    let mut units: i32 = 0;
    let mut tens: i32 = 0;
    let mut is_ordinal: i32 = 0;
    let mut used_and: i32 = 0;
    let mut found_ordinal: i32 = 0;
    let mut next_phtype: i32 = 0;
    let mut ord_type: i32 = b'o' as i32;
    let mut string: [i8; 12] = [0; 12];
    let mut ph_ordinal: [i8; 20] = [0; 20];
    let mut ph_tens: [i8; 50] = [0; 50];
    let mut ph_digits: [i8; 50] = [0; 50];
    let mut ph_and: [i8; 12] = [0; 12];
    units = value % 10;
    tens = value / 10;
    found = 0;
    ph_ordinal[0] = 0;
    ph_tens[0] = 0;
    ph_digits[0] = 0;
    ph_and[0] = 0;
    if (control & 0x20) != 0 {
        ord_type = b'q' as i32;
    }
    is_ordinal = control & 1;
    if ((control & 2) != 0) && (n_digit_lookup == 2) {
        strcpy(ph_out, digit_lookup);
    } else {
        if ((*digit_lookup.offset(0)) as i32) == 0 {
            if (control & 8) != 0 {
                sprintf(a0(&raw mut string), c!("_%dfx"), &[V::I(value as i64)]);
                if ({ let v_: i32 = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits)); found = v_; v_ }) == 0 {
                    sprintf(a0(&raw mut string), c!("_%df"), &[V::I(value as i64)]);
                    found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                }
            } else if is_ordinal != 0 {
                strcpy(a0(&raw mut ph_ordinal), a0(&raw mut ph_ordinal2));
                if (control & 4) != 0 {
                    sprintf(a0(&raw mut string), c!("_%d%cx"), &[V::I(value as i64), V::I(ord_type as i64)]);
                    if ({ let v_: i32 = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits)); found = v_; v_ }) != 0 {
                        if (ph_ordinal2x[0] as i32) != 0 {
                            strcpy(a0(&raw mut ph_ordinal), a0(&raw mut ph_ordinal2x));
                        }
                    }
                }
                if found == 0 {
                    sprintf(a0(&raw mut string), c!("_%d%c"), &[V::I(value as i64), V::I(ord_type as i64)]);
                    found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                }
                found_ordinal = found;
            }
            if found == 0 {
                if (control & 2) != 0 {
                    if (number_control & 1) != 0 {
                        sprintf(a0(&raw mut string), c!("_%de"), &[V::I(value as i64)]);
                        found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                    }
                } else {
                    if (((*tr).langopts.numbers2 & NUM2_ORDINAL_AND_THOUSANDS) != 0) && (thousandplex <= 1) {
                        sprintf(a0(&raw mut string), c!("_%do"), &[V::I(value as i64)]);
                    } else {
                        sprintf(a0(&raw mut string), c!("_%da"), &[V::I(value as i64)]);
                    }
                    found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                }
                if found == 0 {
                    if (is_ordinal != 0) && (((*tr).langopts.numbers2 & NUM2_NO_TEEN_ORDINALS) != 0) {
                    } else {
                        sprintf(a0(&raw mut string), c!("_%d"), &[V::I(value as i64)]);
                        found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                    }
                }
            }
        }
        if (value < 10) && ((control & 0x10) != 0) {
            Lookup(tr, c!("_0"), a0(&raw mut ph_tens));
        } else {
            if found != 0 {
                ph_tens[0] = 0;
            } else {
                if is_ordinal != 0 {
                    sprintf(a0(&raw mut string), c!("_%dX%c"), &[V::I(tens as i64), V::I(ord_type as i64)]);
                    if Lookup(tr, a0(&raw mut string), a0(&raw mut ph_tens)) != 0 {
                        found_ordinal = 1;
                        if (units != 0) && (((*tr).langopts.numbers2 & NUM2_MULTIPLE_ORDINAL) != 0) {
                            strcat(a0(&raw mut ph_tens), a0(&raw mut ph_ordinal2));
                        }
                    }
                }
                if found_ordinal == 0 {
                    if (control & 0x200) != 0 {
                        sprintf(a0(&raw mut string), c!("_%dXf"), &[V::I(tens as i64)]);
                    } else {
                        sprintf(a0(&raw mut string), c!("_%dX"), &[V::I(tens as i64)]);
                    }
                    Lookup(tr, a0(&raw mut string), a0(&raw mut ph_tens));
                }
                if ((ph_tens[0] as i32) == 0) && (((*tr).langopts.numbers & NUM_VIGESIMAL) != 0) {
                    units = value % 20;
                    sprintf(a0(&raw mut string), c!("_%dX"), &[V::I((tens & 0xfe) as i64)]);
                    Lookup(tr, a0(&raw mut string), a0(&raw mut ph_tens));
                }
                ph_digits[0] = 0;
                if units > 0 {
                    found = 0;
                    if ((control & 2) != 0) && (((*digit_lookup.offset(0)) as i32) != 0) {
                        strcpy(a0(&raw mut ph_digits), digit_lookup);
                        found_ordinal = 1;
                        ph_ordinal[0] = 0;
                    } else {
                        if (control & 8) != 0 {
                            sprintf(a0(&raw mut string), c!("_%df"), &[V::I(units as i64)]);
                            found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                        }
                        if (is_ordinal != 0) && (((*tr).langopts.numbers & NUM_SWAP_TENS) == 0) {
                            sprintf(a0(&raw mut string), c!("_%d%c"), &[V::I(units as i64), V::I(ord_type as i64)]);
                            if ({ let v_: i32 = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits)); found = v_; v_ }) != 0 {
                                found_ordinal = 1;
                            }
                        }
                        if found == 0 {
                            if ((number_control & 1) != 0) && ((control & 2) != 0) {
                                sprintf(a0(&raw mut string), c!("_%de"), &[V::I(units as i64)]);
                                found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                            } else if ((control & 2) == 0) || (((*tr).langopts.numbers & NUM_SWAP_TENS) != 0) {
                                if (((*tr).langopts.numbers2 & NUM2_ORDINAL_AND_THOUSANDS) != 0) && (thousandplex <= 1) {
                                    sprintf(a0(&raw mut string), c!("_%do"), &[V::I(units as i64)]);
                                } else {
                                    sprintf(a0(&raw mut string), c!("_%da"), &[V::I(units as i64)]);
                                }
                                found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                            }
                        }
                        if found == 0 {
                            sprintf(a0(&raw mut string), c!("_%d"), &[V::I(units as i64)]);
                            Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                        }
                    }
                }
            }
        }
        if ((is_ordinal != 0) && (found_ordinal == 0)) && ((ph_ordinal[0] as i32) == 0) {
            if (value >= 20) && (((value % 10) == 0) || (((*tr).langopts.numbers & NUM_SWAP_TENS) != 0)) {
                Lookup(tr, c!("_ord20"), a0(&raw mut ph_ordinal));
            }
            if (ph_ordinal[0] as i32) == 0 {
                Lookup(tr, c!("_ord"), a0(&raw mut ph_ordinal));
            }
        }
        if ((((*tr).langopts.numbers & (NUM_SWAP_TENS | NUM_AND_UNITS)) != 0) && ((ph_tens[0] as i32) != 0)) && ((ph_digits[0] as i32) != 0) {
            Lookup(tr, c!("_0and"), a0(&raw mut ph_and));
            if (is_ordinal != 0) && (((*tr).langopts.numbers2 & NUM2_ORDINAL_NO_AND) != 0) {
                ph_and[0] = 0;
            }
            if ((*tr).langopts.numbers & NUM_SWAP_TENS) != 0 {
                sprintf(ph_out, c!("%s%s%s%s"), &[arg_(a0(&raw mut ph_digits)), arg_(a0(&raw mut ph_and)), arg_(a0(&raw mut ph_tens)), arg_(a0(&raw mut ph_ordinal))]);
            } else {
                sprintf(ph_out, c!("%s%s%s%s"), &[arg_(a0(&raw mut ph_tens)), arg_(a0(&raw mut ph_and)), arg_(a0(&raw mut ph_digits)), arg_(a0(&raw mut ph_ordinal))]);
            }
            used_and = 1;
        } else {
            if ((*tr).langopts.numbers & NUM_SINGLE_VOWEL) != 0 {
                if (({ let v_: i32 = (strlen(a0(&raw mut ph_tens))).wrapping_sub(1) as i32; ix = v_; v_ }) >= 0) && ((ph_digits[0] as i32) != 0) {
                    if ({ let v_: i32 = (*(*a0(&raw mut phoneme_tab).offset((ph_digits[0] as u32) as isize))).type_ as i32; next_phtype = v_; v_ }) == phSTRESS {
                        next_phtype = (*(*a0(&raw mut phoneme_tab).offset((ph_digits[1] as u32) as isize))).type_ as i32;
                    }
                    if (((*(*a0(&raw mut phoneme_tab).offset(((*a0(&raw mut ph_tens).offset(ix as isize)) as u32) as isize))).type_ as i32) == phVOWEL) && (next_phtype == phVOWEL) {
                        *a0(&raw mut ph_tens).offset(ix as isize) = 0;
                    }
                }
            }
            if (((*tr).langopts.numbers2 & NUM2_ORDINAL_DROP_VOWEL) != 0) && ((ph_ordinal[0] as i32) != 0) {
                ix = sprintf(ph_out, c!("%s%s"), &[arg_(a0(&raw mut ph_tens)), arg_(a0(&raw mut ph_digits))]);
                if (ix > 0) && (((*(*a0(&raw mut phoneme_tab).offset(((*ph_out.offset((ix - 1) as isize)) as u8) as isize))).type_ as i32) == phVOWEL) {
                    ix -= 1;
                }
                sprintf(ph_out.offset(ix as isize), c!("%s"), &[arg_(a0(&raw mut ph_ordinal))]);
            } else {
                sprintf(ph_out, c!("%s%s%s"), &[arg_(a0(&raw mut ph_tens)), arg_(a0(&raw mut ph_digits)), arg_(a0(&raw mut ph_ordinal))]);
            }
        }
    }
    if ((*tr).langopts.numbers & NUM_SINGLE_STRESS_L) != 0 {
        found = 0;
        ix = 0;
        while ix < (strlen(ph_out) as i32) {
            if ((*ph_out.offset(ix as isize)) as i32) == phonSTRESS_P {
                if found != 0 {
                    *ph_out.offset(ix as isize) = phonSTRESS_3 as i8;
                } else {
                    found = 1;
                }
            }
            ix += 1;
        }
    } else if ((*tr).langopts.numbers & NUM_SINGLE_STRESS) != 0 {
        found = 0;
        ix = (strlen(ph_out)).wrapping_sub(1) as i32;
        while ix >= 0 {
            if ((*ph_out.offset(ix as isize)) as i32) == phonSTRESS_P {
                if found != 0 {
                    *ph_out.offset(ix as isize) = phonSTRESS_3 as i8;
                } else {
                    found = 1;
                }
            }
            ix -= 1;
        }
    }
    return used_and;
}

/// numbers.cpp:1250
unsafe fn LookupNum3(mut tr: *mut Translator, mut value: i32, mut ph_out: *mut i8, mut suppress_null: bool, mut thousandplex: i32, mut control: i32) -> i32 {
    let mut found: i32 = 0;
    let mut hundreds: i32 = 0;
    let mut tensunits: i32 = 0;
    let mut x: i32 = 0;
    let mut ix: i32 = 0;
    let mut exact: i32 = 0;
    let mut ordinal: i32 = 0;
    let mut tplex: i32 = 0;
    let mut say_zero_hundred: bool = false;
    let mut say_one_hundred: bool = false;
    let mut string: [i8; 12] = [0; 12];
    let mut buf1: [i8; 100] = [0; 100];
    let mut buf2: [i8; 100] = [0; 100];
    let mut ph_100: [i8; 20] = [0; 20];
    let mut ph_10T: [i8; 20] = [0; 20];
    let mut ph_digits: [i8; 50] = [0; 50];
    let mut ph_thousands: [i8; 50] = [0; 50];
    let mut ph_hundred_and: [i8; 12] = [0; 12];
    let mut ph_thousand_and: [i8; 12] = [0; 12];
    ordinal = control & 0x22;
    hundreds = value / 100;
    tensunits = value % 100;
    buf1[0] = 0;
    ph_thousands[0] = 0;
    ph_thousand_and[0] = 0;
    if (((*tr).langopts.numbers & NUM_ZERO_HUNDRED) != 0) && (((control & 1) != 0) || (hundreds >= 10)) {
        say_zero_hundred = true;
    }
    if (hundreds > 0) || say_zero_hundred {
        found = 0;
        if (ordinal != 0) && (tensunits == 0) {
            found = Lookup(tr, c!("_0Co"), a0(&raw mut ph_100));
        }
        if found == 0 {
            if tensunits == 0 {
                found = Lookup(tr, c!("_0C0"), a0(&raw mut ph_100));
            }
            if found == 0 {
                Lookup(tr, c!("_0C"), a0(&raw mut ph_100));
            }
        }
        if (((*tr).langopts.numbers & NUM_1900) != 0) && (hundreds == 19) {
        } else if hundreds >= 10 {
            ph_digits[0] = 0;
            exact = 0;
            if (value % 1000) == 0 {
                exact = 1;
            }
            tplex = thousandplex + 1;
            if ((*tr).langopts.numbers2 & NUM2_MYRIADS) != 0 {
                tplex = 0;
            }
            if LookupThousands(tr, hundreds / 10, tplex, exact | ordinal, a0(&raw mut ph_10T)) == 0 {
                x = 0;
                if (((*tr).langopts.numbers2 & (1 << (tplex))) != 0) && (tplex <= 3) {
                    x = 8;
                }
                if (*tr).translator_name == (((b'm' as i32) << 8) + (b'l' as i32)) {
                    x = 0x208;
                }
                LookupNum2(tr, hundreds / 10, thousandplex, x, a0(&raw mut ph_digits));
            }
            if ((*tr).langopts.numbers2 & NUM2_SWAP_THOUSANDS) != 0 {
                sprintf(a0(&raw mut ph_thousands), c!("%s%c%s%c"), &[arg_(a0(&raw mut ph_10T)), V::I(phonEND_WORD as i64), arg_(a0(&raw mut ph_digits)), V::I(phonEND_WORD as i64)]);
            } else {
                sprintf(a0(&raw mut ph_thousands), c!("%s%c%s%c"), &[arg_(a0(&raw mut ph_digits)), V::I(phonEND_WORD as i64), arg_(a0(&raw mut ph_10T)), V::I(phonEND_WORD as i64)]);
            }
            hundreds %= 10;
            if (hundreds == 0) && (say_zero_hundred == false) {
                ph_100[0] = 0;
            }
            suppress_null = true;
            control |= 1;
        }
        ph_digits[0] = 0;
        if (hundreds > 0) || say_zero_hundred {
            if (((*tr).langopts.numbers & NUM_AND_HUNDRED) != 0) && (((control & 1) != 0) || ((ph_thousands[0] as i32) != 0)) {
                Lookup(tr, c!("_0and"), a0(&raw mut ph_thousand_and));
            }
            suppress_null = true;
            found = 0;
            if (ordinal != 0) && ((tensunits == 0) || (((*tr).langopts.numbers2 & NUM2_MULTIPLE_ORDINAL) != 0)) {
                sprintf(a0(&raw mut string), c!("_%dCo"), &[V::I(hundreds as i64)]);
                found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                if (((*tr).langopts.numbers2 & NUM2_MULTIPLE_ORDINAL) != 0) && (tensunits > 0) {
                    strcat(a0(&raw mut ph_digits), a0(&raw mut ph_ordinal2));
                }
            }
            if (hundreds == 0) && say_zero_hundred {
                Lookup(tr, c!("_0"), a0(&raw mut ph_digits));
            } else {
                if ((hundreds == 1) && (((*tr).langopts.numbers2 & NUM2_OMIT_1_HUNDRED_ONLY) != 0)) && ((control & 1) == 0) {
                } else {
                    if (found == 0) && (tensunits == 0) {
                        sprintf(a0(&raw mut string), c!("_%dC0"), &[V::I(hundreds as i64)]);
                        found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                    }
                    if found == 0 {
                        sprintf(a0(&raw mut string), c!("_%dC"), &[V::I(hundreds as i64)]);
                        found = Lookup(tr, a0(&raw mut string), a0(&raw mut ph_digits));
                    }
                }
                if found != 0 {
                    ph_100[0] = 0;
                } else {
                    say_one_hundred = true;
                    if hundreds == 1 {
                        if ((*tr).langopts.numbers & NUM_OMIT_1_HUNDRED) != 0 {
                            say_one_hundred = false;
                        }
                    }
                    if say_one_hundred == true {
                        LookupNum2(tr, hundreds, thousandplex, 0, a0(&raw mut ph_digits));
                    }
                }
            }
        }
        sprintf(a0(&raw mut buf1), c!("%s%s%s%s"), &[arg_(a0(&raw mut ph_thousands)), arg_(a0(&raw mut ph_thousand_and)), arg_(a0(&raw mut ph_digits)), arg_(a0(&raw mut ph_100))]);
    }
    ph_hundred_and[0] = 0;
    if tensunits > 0 {
        if ((control & 2) != 0) && (((*tr).langopts.numbers2 & NUM2_MULTIPLE_ORDINAL) != 0) {
        } else {
            if (value > 100) || (((control & 1) != 0) && (thousandplex == 0)) {
                if (((*tr).langopts.numbers & NUM_HUNDRED_AND) != 0) || ((((*tr).langopts.numbers & NUM_HUNDRED_AND_DIGIT) != 0) && (tensunits < 10)) {
                    Lookup(tr, c!("_0and"), a0(&raw mut ph_hundred_and));
                }
            }
            if ((((*tr).langopts.numbers & NUM_THOUSAND_AND) != 0) && (hundreds == 0)) && (((control & 1) != 0) || ((ph_thousands[0] as i32) != 0)) {
                Lookup(tr, c!("_0and"), a0(&raw mut ph_hundred_and));
            }
        }
    }
    buf2[0] = 0;
    if (tensunits != 0) || (suppress_null == false) {
        x = 0;
        if thousandplex == 0 {
            x = 2;
            if ordinal != 0 {
                x = 3;
            }
            if (value < 100) && ((control & 1) == 0) {
                x |= 4;
            }
            if (ordinal & 0x20) != 0 {
                x |= 0x20;
            }
        } else if (((*tr).langopts.numbers2 & (1 << (thousandplex))) != 0) && (thousandplex <= 3) {
            x = 8;
        }
        if ((*tr).translator_name == (((b'm' as i32) << 8) + (b'l' as i32))) && (thousandplex == 1) {
            x |= 0x208;
        }
        if (((*tr).langopts.numbers2 & NUM2_ZERO_TENS) != 0) && (((control & 1) != 0) || (hundreds > 0)) {
            x |= 0x10;
        }
        if LookupNum2(tr, tensunits, thousandplex, x | (control & 0x100), a0(&raw mut buf2)) != 0 {
            if ((*tr).langopts.numbers & NUM_SINGLE_AND) != 0 {
                ph_hundred_and[0] = 0;
            }
        }
    } else {
        if (ph_ordinal2[0] as i32) != 0 {
            ix = strlen(a0(&raw mut buf1)) as i32;
            if (ix > 0) && (((*a0(&raw mut buf1).offset((ix - 1) as isize)) as i32) == phonPAUSE_SHORT) {
                *a0(&raw mut buf1).offset((ix - 1) as isize) = 0;
            }
            strcpy(a0(&raw mut buf2), a0(&raw mut ph_ordinal2));
        }
    }
    sprintf(ph_out, c!("%s%s%c%s"), &[arg_(a0(&raw mut buf1)), arg_(a0(&raw mut ph_hundred_and)), V::I(phonEND_WORD as i64), arg_(a0(&raw mut buf2))]);
    return 0;
}

/// numbers.cpp:1451
unsafe fn CheckThousandsGroup(mut word: *mut i8, mut group_len: i32) -> bool {
    let mut ix: i32 = 0;
    ix = 0;
    while ix < group_len {
        if IsDigit09((*word.offset(ix as isize)) as u32) == 0 {
            return false;
        }
        ix += 1;
    }
    if (IsDigit09((*word.offset(group_len as isize)) as u32) != 0) || (IsDigit09((*word.offset(-1)) as u32) != 0) {
        return false;
    }
    return true;
}

/// numbers.cpp:1467
unsafe fn TranslateNumber_1(mut tr: *mut Translator, mut word: *mut i8, mut ph_out: *mut i8, mut flags: *mut u32, mut wtab: *mut WORD_TAB, mut control: i32) -> i32 {
    let mut n_digits: i32 = 0;
    let mut value: i32 = 0;
    let mut ix: i32 = 0;
    let mut digix: i32 = 0;
    let mut c: u8 = 0;
    let mut suppress_null: bool = false;
    let mut decimal_point: i32 = 0;
    let mut thousandplex: i32 = 0;
    let mut thousands_exact: i32 = 1;
    let mut thousands_inc: i32 = 0;
    let mut prev_thousands: i32 = 0;
    let mut ordinal: i32 = 0;
    let mut this_value: i32 = 0;
    let mut decimal_count: i32 = 0;
    let mut max_decimal_count: i32 = 0;
    let mut decimal_mode: i32 = 0;
    let mut suffix_ix: i32 = 0;
    let mut skipwords: i32 = 0;
    let mut group_len: i32 = 0;
    let mut len: i32 = 0;
    let mut p: *mut i8 = null_mut();
    let mut string: [i8; 32] = [0; 32];
    let mut buf1: [i8; 100] = [0; 100];
    let mut ph_append: [i8; 50] = [0; 50];
    let mut ph_buf: [i8; 200] = [0; 200];
    let mut ph_buf2: [i8; 50] = [0; 50];
    let mut ph_zeros: [i8; 50] = [0; 50];
    let mut suffix: [i8; 30] = [0; 30];
    let mut buf_digit_lookup: [i8; 50] = [0; 50];
    static mut str_pause: [i8; 2] = [phonPAUSE_NOLINK as i8, 0];
    let mut end: *mut i8 = null_mut();
    *flags = 0;
    n_digit_lookup = 0;
    buf_digit_lookup[0] = 0;
    digit_lookup = a0(&raw mut buf_digit_lookup);
    number_control = control;
    ix = 0;
    while IsDigit09((*word.offset(ix as isize)) as u32) != 0 {
        ix += 1;
    }
    n_digits = ix;
    errno = 0;
    this_value = strtol(word, &raw mut end, 10);
    if ((errno != 0) || (end == word)) || (this_value > INT_MAX) {
        return 0;
    }
    value = this_value;
    group_len = 3;
    if ((*tr).langopts.numbers2 & NUM2_MYRIADS) != 0 {
        group_len = 4;
    }
    if ((n_digits == group_len) && (((*word.offset(-2)) as i32) == (*tr).langopts.thousands_sep)) && (IsDigit09((*word.offset(-3)) as u32) != 0) {
        prev_thousands = 1;
    } else if ((*tr).langopts.thousands_sep == (b' ' as i32)) || (((*tr).langopts.numbers & NUM_ALLOW_SPACE) != 0) {
        if ((n_digits == 3) && (((*wtab).flags & (FLAG_MULTIPLE_SPACES as u32)) == 0)) && (IsDigit09((*word.offset(-2)) as u32) != 0) {
            prev_thousands = 1;
        }
    }
    if prev_thousands == 0 {
        speak_missing_thousands = 0;
    }
    ph_ordinal2[0] = 0;
    ph_zeros[0] = 0;
    if (prev_thousands != 0) || (((*word.offset(0)) as i32) != (b'0' as i32)) {
        ordinal = CheckDotOrdinal(tr, word, word.offset(ix as isize), wtab, 0);
    }
    if (((((*word.offset(ix as isize)) as i32) == (b'.' as i32)) && (IsDigit09((*word.offset((ix + 1) as isize)) as u32) == 0)) && (IsDigit09((*word.offset((ix + 2) as isize)) as u32) == 0)) && (((*wtab.offset(1)).flags & (FLAG_NOSPACE as u32)) == 0) {
        *word.offset(ix as isize) = 0;
    }
    if (ordinal == 0) || ((*tr).translator_name == (((b'h' as i32) << 8) + (b'u' as i32))) {
        ix += 1;
        p = a0(&raw mut suffix);
        if ((*wtab.offset(0)).flags & (FLAG_HYPHEN_AFTER as u32)) != 0 {
            *post(&raw mut p, 1) = b'-' as i8;
            ix += 1;
        }
        while ((((*word.offset(ix as isize)) as i32) != 0) && (((*word.offset(ix as isize)) as i32) != (b' ' as i32))) && (ix < ((size_of::<[i8; 30]>() as u64).wrapping_sub(1) as i32)) {
            *post(&raw mut p, 1) = *word.offset(post(&raw mut ix, 1) as isize);
        }
        *p = 0;
        if (suffix[0] as i32) != 0 {
            if (!((*tr).langopts.ordinal_indicator).is_null()) && (strcmp(a0(&raw mut suffix), (*tr).langopts.ordinal_indicator) == 0) {
                ordinal = 2;
            } else if IsDigit09(suffix[0] as u32) == 0 {
                sprintf(a0(&raw mut string), c!("_#%s"), &[arg_(a0(&raw mut suffix))]);
                if Lookup(tr, a0(&raw mut string), a0(&raw mut ph_ordinal2)) != 0 {
                    ordinal = 2;
                    *flags.offset(0) |= FLAG_SKIPWORDS as u32;
                    skipwords = 1;
                    sprintf(a0(&raw mut string), c!("_x#%s"), &[arg_(a0(&raw mut suffix))]);
                    Lookup(tr, a0(&raw mut string), a0(&raw mut ph_ordinal2x));
                }
            }
        }
    }
    if ((*wtab.offset(0)).flags & (FLAG_ORDINAL as u32)) != 0 {
        ordinal = 2;
    }
    ph_append[0] = 0;
    ph_buf2[0] = 0;
    if (((((*word.offset(0)) as i32) == (b'0' as i32)) && (prev_thousands == 0)) && (((*word.offset(1)) as i32) != (b' ' as i32))) && (((*word.offset(1)) as i32) != (*tr).langopts.decimal_sep) {
        if (((n_digits == 2) && (((*word.offset(3)) as i32) == (b':' as i32))) && (IsDigit09((*word.offset(5)) as u32) != 0)) && (isspace((*word.offset(7)) as i32) != 0) {
        } else {
            if n_digits > 3 {
                *flags.offset(0) &= (!FLAG_SKIPWORDS) as u32;
                return 0;
            }
            ix = 0;
            while (((*word.offset(ix as isize)) as i32) == (b'0' as i32)) && (ix < (n_digits - 1)) {
                Lookup(tr, c!("_0"), a0(&raw mut ph_zeros).offset(strlen(a0(&raw mut ph_zeros)) as isize));
                ix += 1;
            }
        }
    }
    if (((*tr).langopts.numbers & NUM_ALLOW_SPACE) != 0) && (((*word.offset(n_digits as isize)) as i32) == (b' ' as i32)) {
        thousands_inc = 1;
    } else if ((*word.offset(n_digits as isize)) as i32) == (*tr).langopts.thousands_sep {
        thousands_inc = 2;
    }
    suffix_ix = n_digits + 2;
    if thousands_inc > 0 {
        digix = n_digits + thousands_inc;
        'l6: while (((*wtab.offset((thousandplex + 1) as isize)).flags & (FLAG_MULTIPLE_SPACES as u32)) == 0) && CheckThousandsGroup(word.offset(digix as isize), group_len) {
            ix = 0;
            'l7: while ix < group_len {
                if ((*word.offset((digix + ix) as isize)) as i32) != (b'0' as i32) {
                    thousands_exact = 0;
                    break 'l7;
                }
                ix += 1;
            }
            thousandplex += 1;
            digix += group_len;
            if (((*word.offset(digix as isize)) as i32) == (*tr).langopts.thousands_sep) || ((((*tr).langopts.numbers & NUM_ALLOW_SPACE) != 0) && (((*word.offset(digix as isize)) as i32) == (b' ' as i32))) {
                suffix_ix = digix + 2;
                digix += thousands_inc;
            } else {
                break 'l6;
            }
        }
    }
    if (value == 0) && (prev_thousands != 0) {
        suppress_null = true;
    }
    if (*tr).translator_name == (((b'h' as i32) << 8) + (b'u' as i32)) {
        if ((((*wtab.offset(thousandplex as isize)).flags & (FLAG_HYPHEN_AFTER as u32)) != 0) && (thousands_exact == 1)) && (hu_number_e(word.offset(suffix_ix as isize), thousandplex, value) != 0) {
            number_control |= 1;
        }
    }
    if (((*word.offset(n_digits as isize)) as i32) == (*tr).langopts.decimal_sep) && (IsDigit09((*word.offset((n_digits + 1) as isize)) as u32) != 0) {
        Lookup(tr, c!("_dpt"), a0(&raw mut ph_append));
        decimal_point = 0x100;
    } else if suppress_null == false {
        if thousands_inc > 0 {
            if thousandplex > 0 {
                if (suppress_null == false) && (LookupThousands(tr, value, thousandplex, thousands_exact, a0(&raw mut ph_append)) != 0) {
                    value = 0;
                    suppress_null = true;
                }
            }
        }
    } else if speak_missing_thousands == 1 {
        sprintf(a0(&raw mut string), c!("_0M%d"), &[V::I((thousandplex + 1) as i64)]);
        if Lookup(tr, a0(&raw mut string), a0(&raw mut buf1)) == 0 {
            sprintf(a0(&raw mut string), c!("_0M%d"), &[V::I(thousandplex as i64)]);
            Lookup(tr, a0(&raw mut string), a0(&raw mut ph_append));
        }
    }
    if (((ph_append[0] as i32) == 0) && (((*word.offset(n_digits as isize)) as i32) == (b'.' as i32))) && (thousandplex == 0) {
        Lookup(tr, c!("_."), a0(&raw mut ph_append));
    }
    if thousandplex == 0 {
        let mut p2: *mut i8 = null_mut();
        p = word;
        while IsDigit09((*p.offset(1)) as u32) != 0 {
            p = p.offset(1);
        }
        if IsDigit09((*p.offset(-1)) as u32) != 0 {
            p2 = p.offset(-1);
            if LookupDictList(tr, &raw mut p2, a0(&raw mut buf_digit_lookup), flags, FLAG_SUFX, wtab) != 0 {
                n_digit_lookup = 2;
            }
        }
        if ((buf_digit_lookup[0] as i32) == 0) && (((*p) as i32) != (b'0' as i32)) {
            if LookupDictList(tr, &raw mut p, a0(&raw mut buf_digit_lookup), flags, FLAG_SUFX, wtab) != 0 {
                n_digit_lookup = 1;
            }
        }
        if prev_thousands == 0 {
            if (decimal_point == 0) && (ordinal == 0) {
                sprintf(a0(&raw mut string), c!("_%ldn"), &[V::I(value as i64)]);
                if Lookup(tr, a0(&raw mut string), ph_out) != 0 {
                    return 1;
                }
            }
            if ((*tr).langopts.numbers2 & NUM2_PERCENT_BEFORE) != 0 {
                p2 = word;
                while (((*p2) as i32) != (b' ' as i32)) && (((*p2) as i32) != 0) {
                    p2 = p2.offset(1);
                }
                if ((*p2.offset(1)) as i32) == (b'%' as i32) {
                    Lookup(tr, c!("%"), ph_out);
                    ph_out = ph_out.offset(strlen(ph_out) as isize);
                    *p2.offset(1) = b' ' as i8;
                }
            }
        }
    }
    LookupNum3(tr, value, a0(&raw mut ph_buf), suppress_null, thousandplex, (prev_thousands | ordinal) | decimal_point);
    if (thousandplex > 0) && (((*tr).langopts.numbers2 & NUM2_SWAP_THOUSANDS) != 0) {
        sprintf(ph_out, c!("%s%s%c%s%s"), &[arg_(a0(&raw mut ph_zeros)), arg_(a0(&raw mut ph_append)), V::I(phonEND_WORD as i64), arg_(a0(&raw mut ph_buf2)), arg_(a0(&raw mut ph_buf))]);
    } else {
        sprintf(ph_out, c!("%s%s%s%c%s"), &[arg_(a0(&raw mut ph_zeros)), arg_(a0(&raw mut ph_buf2)), arg_(a0(&raw mut ph_buf)), V::I(phonEND_WORD as i64), arg_(a0(&raw mut ph_append))]);
    }
    while decimal_point != 0 {
        n_digits += 1;
        decimal_count = 0;
        while IsDigit09((*word.offset((n_digits + decimal_count) as isize)) as u32) != 0 {
            decimal_count += 1;
        }
        max_decimal_count = 2;
        's13: {
            'k18: {
            'k17: {
            'k16: {
            'k15: {
            'k14: {
            match ({ let v_: i32 = (*tr).langopts.numbers & NUM_DFRACTION_BITS; decimal_mode = v_; v_ }) {
                NUM_DFRACTION_4 => break 'k14,
                NUM_DFRACTION_2 => break 'k15,
                NUM_DFRACTION_1 | NUM_DFRACTION_5 | NUM_DFRACTION_6 => break 'k16,
                NUM_DFRACTION_3 => break 'k17,
                NUM_DFRACTION_7 => break 'k18,
                _ => break 's13,
            }
            }
            // NUM_DFRACTION_4
            max_decimal_count = 5;
            }
            // NUM_DFRACTION_2
            while ((*word.offset(n_digits as isize)) as i32) == (b'0' as i32) {
                Lookup(tr, c!("_0"), a0(&raw mut buf1));
                strcat(ph_out, a0(&raw mut buf1));
                decimal_count -= 1;
                n_digits += 1;
            }
            if (decimal_count <= max_decimal_count) && (IsDigit09((*word.offset(n_digits as isize)) as u32) != 0) {
                LookupNum3(tr, atoi(word.offset(n_digits as isize)), a0(&raw mut buf1), false, 0, 0);
                strcat(ph_out, a0(&raw mut buf1));
                n_digits += decimal_count;
            }
            break 's13;
            }
            // NUM_DFRACTION_1 | NUM_DFRACTION_5 | NUM_DFRACTION_6
            LookupNum3(tr, atoi(word.offset(n_digits as isize)), a0(&raw mut ph_buf), false, 0, 0);
            if (((*word.offset(n_digits as isize)) as i32) == (b'0' as i32)) || (decimal_mode != NUM_DFRACTION_1) {
                sprintf(a0(&raw mut string), c!("_0Z%d"), &[V::I(decimal_count as i64)]);
                if Lookup(tr, a0(&raw mut string), a0(&raw mut buf1)) == 0 {
                    break 's13;
                }
                if decimal_mode == NUM_DFRACTION_6 {
                    strcat(ph_out, a0(&raw mut buf1));
                } else {
                    strcat(a0(&raw mut ph_buf), a0(&raw mut buf1));
                }
            }
            strcat(ph_out, a0(&raw mut ph_buf));
            n_digits += decimal_count;
            break 's13;
            }
            // NUM_DFRACTION_3
            if (decimal_count <= 4) && (((*word.offset(n_digits as isize)) as i32) != (b'0' as i32)) {
                LookupNum3(tr, atoi(word.offset(n_digits as isize)), a0(&raw mut buf1), false, 0, 0);
                strcat(ph_out, a0(&raw mut buf1));
                n_digits += decimal_count;
            }
            break 's13;
            }
            // NUM_DFRACTION_7
            'l20: while post(&raw mut decimal_count, -1) > 1 {
                sprintf(a0(&raw mut string), c!("_%cd"), &[V::I((*word.offset(n_digits as isize)) as i64)]);
                if Lookup(tr, a0(&raw mut string), a0(&raw mut buf1)) == 0 {
                    break 'l20;
                }
                n_digits += 1;
                strcat(ph_out, a0(&raw mut buf1));
            }
        }
        while (IsDigit09(({ let v_: u8 = (*word.offset(n_digits as isize)) as u8; c = v_; v_ }) as u32) != 0) && (strlen(ph_out) < ((N_WORD_PHONEMES - 10) as u64)) {
            value = ((*word.offset(post(&raw mut n_digits, 1) as isize)) as i32) - (b'0' as i32);
            LookupNum2(tr, value, 0, 2, a0(&raw mut buf1));
            len = strlen(ph_out) as i32;
            sprintf(ph_out.offset(len as isize), c!("%c%s"), &[V::I(phonEND_WORD as i64), arg_(a0(&raw mut buf1))]);
        }
        if Lookup(tr, c!("_dpt2"), a0(&raw mut buf1)) != 0 {
            strcat(ph_out, a0(&raw mut buf1));
        }
        if ((c as i32) == (*tr).langopts.decimal_sep) && (IsDigit09((*word.offset((n_digits + 1) as isize)) as u32) != 0) {
            Lookup(tr, c!("_dpt"), a0(&raw mut buf1));
            strcat(ph_out, a0(&raw mut buf1));
        } else {
            decimal_point = 0;
        }
    }
    if (((*ph_out.offset(0)) as i32) != 0) && (((*ph_out.offset(0)) as i32) != phonSWITCH) {
        let mut next_char: i32 = 0;
        let mut p1: *mut i8 = null_mut();
        p1 = word.offset((n_digits + 1) as isize);
        p1 = p1.offset(utf8_in(&raw mut next_char, p1) as isize);
        if (((*tr).langopts.numbers & NUM_NOPAUSE) != 0) && (next_char == (b' ' as i32)) {
            utf8_in(&raw mut next_char, p1);
        }
        if (iswalpha_portable(next_char as u16) == 0) && (thousands_exact == 0) {
            strcat(ph_out, a0(&raw mut str_pause));
        }
    }
    *flags |= FLAG_FOUND;
    speak_missing_thousands -= 1;
    if skipwords != 0 {
        dictionary_skipwords = skipwords;
    }
    return 1;
}

/// numbers.cpp:1815
pub unsafe fn TranslateNumber(mut tr: *mut Translator, mut word1: *mut i8, mut ph_out: *mut i8, mut flags: *mut u32, mut wtab: *mut WORD_TAB, mut control: i32) -> i32 {
    if (option_sayas == SAYAS_DIGITS1) || (((*wtab.offset(0)).flags & (FLAG_INDIVIDUAL_DIGITS as u32)) != 0) {
        return 0;
    }
    if (*tr).langopts.numbers != 0 {
        return TranslateNumber_1(tr, word1, ph_out, flags, wtab, control);
    }
    return 0;
}
