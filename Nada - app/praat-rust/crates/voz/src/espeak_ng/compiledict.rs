// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/compiledict.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2014 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2015-2017 Reece H. Dunn
use super::apoyo::*;
use super::tipos::*;
#[allow(unused_imports)] use super::case::*;
#[allow(unused_imports)] use super::categories::*;
#[allow(unused_imports)] use super::common::*;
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
#[allow(unused_imports)] use super::tr_languages::*;
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;

const LEN_GROUP_NAME: i32 = 12;
const N_LETTERGP_ITEMS: i32 = 200;
const N_RULES: i32 = 3000;
const LINE_PARSER_WORD: i32 = 0;
const LINE_PARSER_END_OF_WORD: i32 = 1;
const LINE_PARSER_MULTIPLE_WORDS: i32 = 2;
const LINE_PARSER_END_OF_WORDS: i32 = 3;
const LINE_PARSER_PRONUNCIATION: i32 = 4;
const LINE_PARSER_END_OF_PRONUNCIATION: i32 = 5;
static mut mnem_rules: [MNEM_TAB; 18] = [MNEM_TAB { mnem: c!("unpr"), value: DOLLAR_UNPR }, MNEM_TAB { mnem: c!("noprefix"), value: DOLLAR_NOPREFIX }, MNEM_TAB { mnem: c!("list"), value: DOLLAR_LIST }, MNEM_TAB { mnem: c!("w_alt1"), value: 0x11 }, MNEM_TAB { mnem: c!("w_alt2"), value: 0x12 }, MNEM_TAB { mnem: c!("w_alt3"), value: 0x13 }, MNEM_TAB { mnem: c!("w_alt4"), value: 0x14 }, MNEM_TAB { mnem: c!("w_alt5"), value: 0x15 }, MNEM_TAB { mnem: c!("w_alt6"), value: 0x16 }, MNEM_TAB { mnem: c!("w_alt"), value: 0x11 }, MNEM_TAB { mnem: c!("p_alt1"), value: 0x21 }, MNEM_TAB { mnem: c!("p_alt2"), value: 0x22 }, MNEM_TAB { mnem: c!("p_alt3"), value: 0x23 }, MNEM_TAB { mnem: c!("p_alt4"), value: 0x24 }, MNEM_TAB { mnem: c!("p_alt5"), value: 0x25 }, MNEM_TAB { mnem: c!("p_alt6"), value: 0x26 }, MNEM_TAB { mnem: c!("p_alt"), value: 0x21 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
static mut mnem_flags: [MNEM_TAB; 58] = [MNEM_TAB { mnem: c!("$1"), value: 0x41 }, MNEM_TAB { mnem: c!("$2"), value: 0x42 }, MNEM_TAB { mnem: c!("$3"), value: 0x43 }, MNEM_TAB { mnem: c!("$4"), value: 0x44 }, MNEM_TAB { mnem: c!("$5"), value: 0x45 }, MNEM_TAB { mnem: c!("$6"), value: 0x46 }, MNEM_TAB { mnem: c!("$7"), value: 0x47 }, MNEM_TAB { mnem: c!("$u"), value: 0x48 }, MNEM_TAB { mnem: c!("$u1"), value: 0x49 }, MNEM_TAB { mnem: c!("$u2"), value: 0x4a }, MNEM_TAB { mnem: c!("$u3"), value: 0x4b }, MNEM_TAB { mnem: c!("$u+"), value: 0x4c }, MNEM_TAB { mnem: c!("$u1+"), value: 0x4d }, MNEM_TAB { mnem: c!("$u2+"), value: 0x4e }, MNEM_TAB { mnem: c!("$u3+"), value: 0x4f }, MNEM_TAB { mnem: c!("$pause"), value: 8 }, MNEM_TAB { mnem: c!("$strend"), value: 9 }, MNEM_TAB { mnem: c!("$strend2"), value: 10 }, MNEM_TAB { mnem: c!("$unstressend"), value: 11 }, MNEM_TAB { mnem: c!("$accent_before"), value: 12 }, MNEM_TAB { mnem: c!("$abbrev"), value: 13 }, MNEM_TAB { mnem: c!("$double"), value: 14 }, MNEM_TAB { mnem: c!("$alt"), value: 15 }, MNEM_TAB { mnem: c!("$alt1"), value: 15 }, MNEM_TAB { mnem: c!("$alt2"), value: 16 }, MNEM_TAB { mnem: c!("$alt3"), value: 17 }, MNEM_TAB { mnem: c!("$alt4"), value: 18 }, MNEM_TAB { mnem: c!("$alt5"), value: 19 }, MNEM_TAB { mnem: c!("$alt6"), value: 20 }, MNEM_TAB { mnem: c!("$alt7"), value: 21 }, MNEM_TAB { mnem: c!("$combine"), value: 23 }, MNEM_TAB { mnem: c!("$dot"), value: 24 }, MNEM_TAB { mnem: c!("$hasdot"), value: 25 }, MNEM_TAB { mnem: c!("$max3"), value: 27 }, MNEM_TAB { mnem: c!("$brk"), value: 28 }, MNEM_TAB { mnem: c!("$text"), value: 29 }, MNEM_TAB { mnem: c!("$verbf"), value: 0x20 }, MNEM_TAB { mnem: c!("$verbsf"), value: 0x21 }, MNEM_TAB { mnem: c!("$nounf"), value: 0x22 }, MNEM_TAB { mnem: c!("$pastf"), value: 0x23 }, MNEM_TAB { mnem: c!("$verb"), value: 0x24 }, MNEM_TAB { mnem: c!("$noun"), value: 0x25 }, MNEM_TAB { mnem: c!("$past"), value: 0x26 }, MNEM_TAB { mnem: c!("$verbextend"), value: 0x28 }, MNEM_TAB { mnem: c!("$capital"), value: 0x29 }, MNEM_TAB { mnem: c!("$allcaps"), value: 0x2a }, MNEM_TAB { mnem: c!("$accent"), value: 0x2b }, MNEM_TAB { mnem: c!("$sentence"), value: 0x2d }, MNEM_TAB { mnem: c!("$only"), value: 0x2e }, MNEM_TAB { mnem: c!("$onlys"), value: 0x2f }, MNEM_TAB { mnem: c!("$stem"), value: 0x30 }, MNEM_TAB { mnem: c!("$atend"), value: 0x31 }, MNEM_TAB { mnem: c!("$atstart"), value: 0x32 }, MNEM_TAB { mnem: c!("$native"), value: 0x33 }, MNEM_TAB { mnem: c!("$?"), value: 100 }, MNEM_TAB { mnem: c!("$textmode"), value: 200 }, MNEM_TAB { mnem: c!("$phonememode"), value: 201 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];

/// compiledict.cpp:206
pub unsafe fn print_dictionary_flags(mut flags: *mut u32, mut buf: *mut i8, mut buf_len: i32) {
    let mut stress: i32 = 0;
    let mut ix: i32 = 0;
    let mut name: *mut i8 = null_mut();
    let mut len: i32 = 0;
    let mut total: i32 = 0;
    *buf.offset(0) = 0;
    if ({ let v_: i32 = ((*flags.offset(0)) & 0xf) as i32; stress = v_; v_ }) != 0 {
        sprintf(buf, c!("%s"), &[arg_(LookupMnemName(a0(&raw mut mnem_flags), stress + 0x40))]);
        total = strlen(buf) as i32;
        buf = buf.offset(total as isize);
    }
    ix = 8;
    while ix < 64 {
        'c2: {
            if ((ix < 30) && (((*flags.offset(0)) & ((1 << (ix)) as u32)) != 0)) || ((ix >= 0x20) && (((*flags.offset(1)) & ((1 << (ix - 0x20)) as u32)) != 0)) {
                name = LookupMnemName(a0(&raw mut mnem_flags), ix);
                len = (strlen(name)).wrapping_add(1) as i32;
                total += len;
                if total >= buf_len {
                    break 'c2;
                }
                sprintf(buf, c!(" %s"), &[arg_(name)]);
                buf = buf.offset(len as isize);
            }
        }
        ix += 1;
    }
}

/// compiledict.cpp:234
pub unsafe fn DecodeRule(mut group_chars: *mut i8, mut group_length: i32, mut rule: *mut i8, mut control: i32, mut output: *mut i8) -> *mut i8 {
    let mut rb: u8 = 0;
    let mut c: u8 = 0;
    let mut p: *mut i8 = null_mut();
    let mut p_end: *mut i8 = null_mut();
    let mut ix: i32 = 0;
    let mut match_type: i32 = 0;
    let mut finished: bool = false;
    let mut value: i32 = 0;
    let mut linenum: i32 = 0;
    let mut flags: i32 = 0;
    let mut suffix_char: i32 = 0;
    let mut condition_num: i32 = 0;
    let mut at_start: bool = false;
    let mut name: *mut i8 = null_mut();
    let mut buf: [i8; 200] = [0; 200];
    let mut buf_pre: [i8; 200] = [0; 200];
    let mut suffix: [i8; 20] = [0; 20];
    static mut symbols: [i8; 32] = [(b' ' as i8), (b' ' as i8), (b' ' as i8), (b' ' as i8), (b' ' as i8), (b' ' as i8), (b' ' as i8), (b' ' as i8), (b' ' as i8), (b' ' as i8), (b'&' as i8), (b'%' as i8), (b'+' as i8), (b'#' as i8), (b'S' as i8), (b'D' as i8), (b'Z' as i8), (b'A' as i8), (b'L' as i8), (b'!' as i8), (b' ' as i8), (b'@' as i8), (b'?' as i8), (b'J' as i8), (b'N' as i8), (b'K' as i8), (b'V' as i8), (b'?' as i8), (b'T' as i8), (b'X' as i8), (b'?' as i8), (b'W' as i8)];
    static mut symbols_lg: [i8; 7] = [(b'A' as i8), (b'B' as i8), (b'C' as i8), (b'H' as i8), (b'F' as i8), (b'G' as i8), (b'Y' as i8)];
    match_type = 0;
    buf_pre[0] = 0;
    ix = 0;
    while ix < group_length {
        *a0(&raw mut buf).offset(ix as isize) = *group_chars.offset(ix as isize);
        ix += 1;
    }
    *a0(&raw mut buf).offset(ix as isize) = 0;
    p = a0(&raw mut buf).offset(strlen(a0(&raw mut buf)) as isize);
    'l3: while !finished {
        rb = (*post(&raw mut rule, 1)) as u8;
        if (rb as i32) <= RULE_LINENUM {
            's4: {
                'k11: {
                'k10: {
                'k9: {
                'k8: {
                'k7: {
                'k6: {
                'k5: {
                match rb as i32 {
                    0 | RULE_PHONEMES => break 'k5,
                    RULE_PRE_ATSTART => break 'k6,
                    RULE_PRE => break 'k7,
                    RULE_POST => break 'k8,
                    RULE_PH_COMMON => break 'k9,
                    RULE_CONDITION => break 'k10,
                    RULE_LINENUM => break 'k11,
                    _ => break 's4,
                }
                }
                // 0 | RULE_PHONEMES
                finished = true;
                break 's4;
                }
                // RULE_PRE_ATSTART
                at_start = true;
                }
                // RULE_PRE
                match_type = RULE_PRE;
                *p = 0;
                p = a0(&raw mut buf_pre);
                break 's4;
                }
                // RULE_POST
                match_type = RULE_POST;
                *p = 0;
                strcat(a0(&raw mut buf), c!(" ("));
                p = a0(&raw mut buf).offset(strlen(a0(&raw mut buf)) as isize);
                break 's4;
                }
                // RULE_PH_COMMON
                break 's4;
                }
                // RULE_CONDITION
                condition_num = (*post(&raw mut rule, 1)) as i32;
                break 's4;
                }
                // RULE_LINENUM
                value = (((*rule.offset(1)) as i32) & 0xff) - 1;
                linenum = ((((*rule.offset(0)) as i32) & 0xff) - 1) + (value * 255);
                rule = rule.offset(2);
                break 's4;
            }
            continue 'l3;
        }
        if (rb as i32) == RULE_DOLLAR {
            value = ((*post(&raw mut rule, 1)) as i32) & 0xff;
            if (value != 0x01) || (((control as u32) & FLAG_UNPRON_TEST) != 0) {
                *p.offset(0) = b'$' as i8;
                name = LookupMnemName(a0(&raw mut mnem_rules), value);
                strcpy(p.offset(1), name);
                p = p.offset((strlen(name)).wrapping_add(1) as isize);
            }
            c = b' ';
        } else if (rb as i32) == RULE_ENDING {
            static mut flag_chars: [i8; 13] = [101, 105, 112, 118, 100, 102, 113, 32, 116, 98, 97, 32, 0];
            flags = ((((*rule.offset(0)) as i32) & 0x7f) << 8) + (((*rule.offset(1)) as i32) & 0x7f);
            suffix_char = b'S' as i32;
            if (flags & (SUFX_P >> 8)) != 0 {
                suffix_char = b'P' as i32;
            }
            sprintf(a0(&raw mut suffix), c!("%c%d"), &[V::I(suffix_char as i64), V::I((((*rule.offset(2)) as i32) & 0x7f) as i64)]);
            rule = rule.offset(3);
            ix = 0;
            while ix < 9 {
                if (flags & 1) != 0 {
                    sprintf(a0(&raw mut suffix).offset(strlen(a0(&raw mut suffix)) as isize), c!("%c"), &[V::I((*a0(&raw mut flag_chars).offset(ix as isize)) as i64)]);
                }
                flags = flags >> 1;
                ix += 1;
            }
            strcpy(p, a0(&raw mut suffix));
            p = p.offset(strlen(a0(&raw mut suffix)) as isize);
            c = b' ';
        } else if (rb as i32) == RULE_LETTERGP {
            c = (*a0(&raw mut symbols_lg).offset((((*post(&raw mut rule, 1)) as i32) - (b'A' as i32)) as isize)) as u8;
        } else if (rb as i32) == RULE_LETTERGP2 {
            value = ((*post(&raw mut rule, 1)) as i32) - (b'A' as i32);
            if value < 0 {
                value += 256;
            }
            *p.offset(0) = b'L' as i8;
            *p.offset(1) = ((value / 10) + (b'0' as i32)) as i8;
            c = ((value % 10) + (b'0' as i32)) as u8;
            if match_type == RULE_PRE {
                *p.offset(0) = c as i8;
                c = b'L';
            }
            p = p.offset(2);
        } else if (rb as i32) <= RULE_LAST_RULE {
            c = (*a0(&raw mut symbols).offset(rb as isize)) as u8;
        } else if (rb as i32) == RULE_SPACE {
            c = b'_';
        } else {
            c = rb;
        }
        *post(&raw mut p, 1) = c as i8;
    }
    *p = 0;
    p = output;
    p_end = (p.offset((size_of::<*mut i8>() as u64) as isize)).offset(-1);
    if linenum > 0 {
        sprintf(p, b"%5d:\x09\0".as_ptr() as *mut i8, &[V::I(linenum as i64)]);
        p = p.offset(7);
    }
    if condition_num > 0 {
        sprintf(p, c!("?%d "), &[V::I(condition_num as i64)]);
        p = p.offset(strlen(p) as isize);
    }
    if (({ let v_: i32 = strlen(a0(&raw mut buf_pre)) as i32; ix = v_; v_ }) > 0) || at_start {
        if at_start {
            *post(&raw mut p, 1) = b'_' as i8;
        }
        while (pre(&raw mut ix, -1) >= 0) && (p < p_end.offset(-3)) {
            *post(&raw mut p, 1) = *a0(&raw mut buf_pre).offset(ix as isize);
        }
        *post(&raw mut p, 1) = (b')' as i8);
        *post(&raw mut p, 1) = b' ' as i8;
    }
    *p = 0;
    *a0(&raw mut buf).offset(dif(p_end, p) as isize) = 0;
    strcat(p, a0(&raw mut buf));
    ix = strlen(output) as i32;
    while ix < 8 {
        *output.offset(post(&raw mut ix, 1) as isize) = b' ' as i8;
    }
    *output.offset(ix as isize) = 0;
    return output;
}
