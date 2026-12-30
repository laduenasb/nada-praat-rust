// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/langopts.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2015 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2015-2017 Reece H. Dunn
//! Copyright (C) 2022 Juho Hiltunen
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




/// langopts.cpp:45
pub unsafe fn LoadLanguageOptions(mut transltr: *mut Translator, mut key: i32, mut keyValue: *mut i8) {
    if CheckTranslator(transltr, a0(&raw mut langopts_tab), key) != 0 {
        return;
    }
    let mut ix: i32 = 0;
    let mut n: i32 = 0;
    match key {
        V_DICTMIN => {
            if sscanf(keyValue, c!("%d"), &[arg_(&raw mut n)]) == 1 {
                (*transltr).dict_min_size = n;
            }
        }
        V_DICTRULES => {
            ReadNumbers(keyValue, &raw mut (*transltr).dict_condition, 32, a0(&raw mut langopts_tab), key);
        }
        V_INTONATION => {
            sscanf(keyValue, c!("%d"), &[arg_(&raw mut option_tone_flags)]);
            if (option_tone_flags & 0xff) != 0 {
                (*transltr).langopts.intonation_group = option_tone_flags & 0xff;
            }
        }
        V_NUMBERS => {
            while ((*keyValue) as i32) != 0 {
                while isspace((*keyValue) as i32) != 0 {
                    keyValue = keyValue.offset(1);
                }
                if ({ let v_: i32 = atoi(keyValue); n = v_; v_ }) > 0 {
                    keyValue = keyValue.offset(1);
                    if n < 32 {
                        (*transltr).langopts.numbers |= 1 << (n);
                    } else {
                        if n < 64 {
                            (*transltr).langopts.numbers2 |= 1 << (n - 32);
                        } else {
                            fprintf(null_mut(), b"numbers: Bad option number %d\x0a\0".as_ptr() as *mut i8, &[V::I(n as i64)]);
                        }
                    }
                }
                while isalnum((*keyValue) as i32) != 0 {
                    keyValue = keyValue.offset(1);
                }
            }
            ProcessLanguageOptions(&raw mut (*transltr).langopts);
        }
        V_LOWERCASE_SENTENCE => {
            (*transltr).langopts.lowercase_sentence = true;
        }
        V_SPELLINGSTRESS => {
            (*transltr).langopts.spelling_stress = true;
        }
        V_STRESSADD => {
            let mut stress_add_set: i32 = 0;
            let mut stress_add: [i32; 8] = [0; 8];
            stress_add_set = Read8Numbers(keyValue, a0(&raw mut stress_add));
            ix = 0;
            while ix < stress_add_set {
                *(a0(&raw mut (*transltr).stress_lengths)).offset(ix as isize) = (((*(a0(&raw mut (*transltr).stress_lengths)).offset(ix as isize)) as i32) + (*a0(&raw mut stress_add).offset(ix as isize))) as i16;
                ix += 1;
            }
        }
        V_STRESSAMP => {
            let mut stress_amps_set: i32 = 0;
            let mut stress_amps: [i32; 8] = [0; 8];
            stress_amps_set = Read8Numbers(keyValue, a0(&raw mut stress_amps));
            ix = 0;
            while ix < stress_amps_set {
                *(a0(&raw mut (*transltr).stress_amps)).offset(ix as isize) = (*a0(&raw mut stress_amps).offset(ix as isize)) as u8;
                ix += 1;
            }
        }
        V_STRESSLENGTH => {
            let mut stress_lengths_set: i32 = 0;
            let mut stress_lengths: [i32; 8] = [0; 8];
            stress_lengths_set = Read8Numbers(keyValue, a0(&raw mut stress_lengths));
            ix = 0;
            while ix < stress_lengths_set {
                *(a0(&raw mut (*transltr).stress_lengths)).offset(ix as isize) = (*a0(&raw mut stress_lengths).offset(ix as isize)) as i16;
                ix += 1;
            }
        }
        V_STRESSOPT => {
            ReadNumbers(keyValue, &raw mut (*transltr).langopts.stress_flags, 32, a0(&raw mut langopts_tab), key);
        }
        V_STRESSRULE => {
            sscanf(keyValue, c!("%d %d %d"), &[arg_(&raw mut (*transltr).langopts.stress_rule), arg_(&raw mut (*transltr).langopts.unstressed_wd1), arg_(&raw mut (*transltr).langopts.unstressed_wd2)]);
        }
        V_TUNES => {
            let mut names: [[i8; 40]; 6] = [[0; 40]; 6];
            n = sscanf(keyValue, c!("%s %s %s %s %s %s"), &[arg_(a0(&raw mut names[0])), arg_(a0(&raw mut names[1])), arg_(a0(&raw mut names[2])), arg_(a0(&raw mut names[3])), arg_(a0(&raw mut names[4])), arg_(a0(&raw mut names[5]))]);
            (*transltr).langopts.intonation_group = 0;
            let mut value: i32 = 0;
            ix = 0;
            while ix < n {
                'c12: {
                    if strcmp(a0(&raw mut (*a0(&raw mut names).offset(ix as isize))), c!("NULL")) == 0 {
                        break 'c12;
                    }
                    if ({ let v_: i32 = LookupTune(a0(&raw mut (*a0(&raw mut names).offset(ix as isize)))); value = v_; v_ }) < 0 {
                        fprintf(null_mut(), b"Unknown tune '%s'\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut (*a0(&raw mut names).offset(ix as isize))))]);
                    } else {
                        *(a0(&raw mut (*transltr).langopts.tunes)).offset(ix as isize) = value as u8;
                    }
                }
                ix += 1;
            }
        }
        V_WORDGAP => {
            sscanf(keyValue, c!("%d %d"), &[arg_(&raw mut (*transltr).langopts.word_gap), arg_(&raw mut (*transltr).langopts.vowel_pause)]);
        }
        _ => {
            if (key & 0xff00) == 0x100 {
                sscanf(keyValue, c!("%d"), &[arg_((a0(&raw mut (*transltr).langopts.param)).offset((key & 0xff) as isize))]);
            }
        }
    }
}

/// langopts.cpp:181
pub unsafe fn LoadConfig() {
    let mut buf: [i8; 240] = [0; 240];
    let mut f: *mut FILE_ = null_mut();
    let mut ix: i32 = 0;
    let mut c1: i8 = 0;
    let mut string: [i8; 200] = [0; 200];
    sprintf(a0(&raw mut buf), c!("%s%c%s"), &[arg_(a0(&raw mut path_home)), V::I(PATHSEP as i64), arg_(c!("config"))]);
    if ({ let v_: *mut FILE_ = fopen(a0(&raw mut buf), c!("r")); f = v_; v_ }).is_null() {
        return;
    }
    'l1: while !(fgets(a0(&raw mut buf), (size_of::<[i8; 240]>() as u64) as i32, f)).is_null() {
        if (buf[0] as i32) == (b'/' as i32) {
            continue 'l1;
        }
        if memcmp(a0(&raw mut buf) as *mut u8, c!("tone") as *mut u8, 4) == 0 {
            ReadTonePoints(a0(&raw mut buf).offset(5), a0(&raw mut tone_points));
        } else if memcmp(a0(&raw mut buf) as *mut u8, c!("soundicon") as *mut u8, 9) == 0 {
            ix = sscanf(a0(&raw mut buf).offset(10), c!("_%c %s"), &[arg_(&raw mut c1), arg_(a0(&raw mut string))]);
            if ix == 2 {
                (*a0(&raw mut soundicon_tab).offset(n_soundicon_tab as isize)).name = c1 as i32;
                (*a0(&raw mut soundicon_tab).offset(n_soundicon_tab as isize)).filename = strdup(a0(&raw mut string));
                (*a0(&raw mut soundicon_tab).offset(post(&raw mut n_soundicon_tab, 1) as isize)).length = 0;
            }
        }
    }
    fclose(f);
}

/// langopts.cpp:213
unsafe fn LookupTune(mut name: *mut i8) -> i32 {
    let mut ix: i32 = 0;
    ix = 0;
    while ix < n_tunes {
        if strcmp(name, a0(&raw mut (*tunes.offset(ix as isize)).name)) == 0 {
            return ix;
        }
        ix += 1;
    }
    return -1;
}

/// langopts.cpp:223
pub unsafe fn CheckTranslator(mut tr: *mut Translator, mut keyword_table: *mut MNEM_TAB, mut key: i32) -> i32 {
    if !tr.is_null() {
        return 0;
    }
    fprintf(null_mut(), b"Cannot set %s: language not set, or is invalid.\x0a\0".as_ptr() as *mut i8, &[arg_(LookupMnemName(keyword_table, key))]);
    return 1;
}
