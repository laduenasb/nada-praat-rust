// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/setlengths.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2011 by Jonathan Duddington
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
#[allow(unused_imports)] use super::intonation::*;
#[allow(unused_imports)] use super::klatt::*;
#[allow(unused_imports)] use super::langopts::*;
#[allow(unused_imports)] use super::mnemonics::*;
#[allow(unused_imports)] use super::numbers::*;
#[allow(unused_imports)] use super::phoneme::*;
#[allow(unused_imports)] use super::phonemelist::*;
#[allow(unused_imports)] use super::proplist::*;
#[allow(unused_imports)] use super::readclause::*;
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


static mut speed_lookup: [u8; 280] = [255, 255, 255, 255, 255, 253, 249, 245, 242, 238, 235, 232, 228, 225, 222, 218, 216, 213, 210, 207, 204, 201, 198, 196, 193, 191, 188, 186, 183, 181, 179, 176, 174, 172, 169, 168, 165, 163, 161, 159, 158, 155, 153, 152, 150, 148, 146, 145, 143, 141, 139, 137, 136, 135, 133, 131, 130, 129, 127, 126, 124, 123, 122, 120, 119, 118, 117, 115, 114, 113, 112, 111, 110, 109, 107, 106, 105, 104, 103, 102, 101, 100, 99, 98, 97, 96, 95, 94, 93, 92, 91, 90, 89, 89, 88, 87, 86, 85, 84, 83, 82, 82, 81, 80, 80, 79, 78, 77, 76, 76, 75, 75, 74, 73, 72, 71, 71, 70, 69, 69, 68, 67, 67, 66, 66, 65, 64, 64, 63, 62, 62, 61, 61, 60, 59, 59, 58, 58, 57, 57, 56, 56, 55, 54, 54, 53, 53, 52, 52, 52, 51, 50, 50, 49, 49, 48, 48, 47, 47, 46, 46, 46, 45, 45, 44, 44, 44, 43, 43, 42, 41, 40, 40, 40, 39, 39, 39, 38, 38, 38, 37, 37, 37, 36, 36, 35, 35, 35, 35, 34, 34, 34, 33, 33, 33, 32, 32, 31, 31, 31, 30, 30, 30, 29, 29, 29, 29, 28, 28, 27, 27, 27, 27, 26, 26, 26, 26, 25, 25, 25, 24, 24, 24, 24, 23, 23, 23, 23, 22, 22, 22, 21, 21, 21, 21, 20, 20, 20, 20, 19, 19, 19, 18, 18, 17, 17, 17, 16, 16, 16, 16, 16, 16, 15, 15, 15, 15, 14, 14, 14, 13, 13, 13, 12, 12, 12, 12, 11, 11, 11, 11, 10, 10, 10, 9, 9, 9, 8, 8, 8];
static mut pause_factor_350: [u8; 25] = [22, 22, 22, 22, 22, 22, 22, 21, 21, 21, 21, 20, 20, 19, 19, 18, 17, 16, 15, 15, 15, 15, 15, 15, 15];
static mut wav_factor_350: [u8; 101] = [120, 121, 120, 119, 119, 118, 118, 117, 116, 116, 115, 114, 113, 112, 112, 111, 111, 110, 109, 108, 107, 106, 106, 104, 103, 103, 102, 102, 102, 101, 101, 99, 98, 98, 97, 96, 96, 95, 94, 93, 91, 90, 91, 90, 89, 88, 86, 85, 86, 85, 85, 84, 82, 81, 80, 79, 77, 78, 78, 76, 77, 75, 75, 74, 73, 71, 72, 70, 69, 69, 69, 67, 65, 64, 63, 63, 63, 61, 61, 59, 59, 59, 58, 56, 57, 58, 56, 54, 53, 52, 52, 53, 52, 52, 50, 48, 47, 47, 45, 46, 45];
static mut len_speeds: [i32; 3] = [130, 121, 118];
static mut length_mods_en: [u8; 100] = [100, 120, 100, 105, 100, 110, 110, 100, 95, 100, 105, 120, 105, 110, 125, 130, 135, 115, 125, 100, 105, 120, 75, 100, 75, 105, 120, 85, 75, 100, 105, 120, 85, 105, 95, 115, 120, 100, 95, 100, 110, 120, 95, 105, 100, 115, 120, 100, 100, 100, 105, 120, 100, 105, 95, 115, 120, 110, 95, 100, 105, 120, 100, 105, 105, 122, 125, 110, 105, 100, 105, 120, 100, 105, 105, 122, 125, 110, 105, 100, 105, 120, 95, 105, 100, 115, 120, 110, 100, 100, 100, 120, 100, 100, 100, 100, 100, 100, 100, 100];
static mut length_mods_en0: [u8; 100] = [100, 150, 100, 105, 110, 115, 110, 110, 110, 100, 105, 150, 105, 110, 125, 135, 140, 115, 135, 100, 105, 150, 90, 105, 90, 122, 135, 100, 90, 100, 105, 150, 100, 105, 100, 122, 135, 100, 100, 100, 105, 150, 100, 105, 105, 115, 135, 110, 105, 100, 105, 150, 100, 105, 105, 122, 130, 120, 125, 100, 105, 150, 100, 105, 110, 122, 125, 115, 110, 100, 105, 150, 100, 105, 105, 122, 135, 120, 105, 100, 105, 150, 100, 105, 105, 115, 135, 110, 105, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100];
static mut length_mods_equal: [u8; 100] = [110, 120, 100, 110, 110, 110, 110, 110, 110, 110, 110, 120, 100, 110, 110, 110, 110, 110, 110, 110, 110, 120, 100, 110, 100, 110, 110, 110, 100, 110, 110, 120, 100, 110, 110, 110, 110, 110, 110, 110, 110, 120, 100, 110, 110, 110, 110, 110, 110, 110, 110, 120, 100, 110, 110, 110, 110, 110, 110, 110, 110, 120, 100, 110, 110, 110, 110, 110, 110, 110, 110, 120, 100, 110, 110, 110, 110, 110, 110, 110, 110, 120, 100, 110, 110, 110, 110, 110, 110, 110, 110, 120, 100, 110, 110, 110, 110, 110, 110, 110];
static mut length_mod_tabs: [*mut u8; 6] = [a0(&raw mut length_mods_en), a0(&raw mut length_mods_en), a0(&raw mut length_mods_en0), a0(&raw mut length_mods_equal), a0(&raw mut length_mods_equal), a0(&raw mut length_mods_equal)];

/// setlengths.cpp:143
pub unsafe fn SetSpeed(mut control: i32) {
    let mut x: i32 = 0;
    let mut wpm: i32 = 0;
    speed.min_sample_len = espeakRATE_MAXIMUM;
    speed.lenmod_factor = 110;
    speed.lenmod2_factor = 100;
    wpm = embedded_value[EMBED_S as usize];
    if control == 2 {
        wpm = embedded_value[EMBED_S2 as usize];
    }
    speed.min_pause = 5;
    if (*voice).speed_percent > 0 {
        wpm = (wpm * (*voice).speed_percent) / 100;
    }
    SetSpeedMultiplier(&raw mut x, &raw mut wpm);
    if (control & 1) != 0 {
        SetSpeedFactors(voice, x, a0(&raw mut len_speeds));
    }
    if (control & 2) != 0 {
        SetSpeedMods(&raw mut speed, (*voice).speedf1, wpm, x);
    }
}

/// setlengths.cpp:210
unsafe fn SetSpeedMultiplier(mut x: *mut i32, mut wpm: *mut i32) {
    let mut wpm2: i32 = 0;
    if (*wpm) > espeakRATE_MAXIMUM {
        *wpm = espeakRATE_MAXIMUM;
    }
    wpm2 = *wpm;
    if (*wpm) > 359 {
        wpm2 = 359;
    }
    if (*wpm) < espeakRATE_MINIMUM {
        wpm2 = espeakRATE_MINIMUM;
    }
    *x = (*a0(&raw mut speed_lookup).offset((wpm2 - espeakRATE_MINIMUM) as isize)) as i32;
    if (*wpm) >= 380 {
        *x = 7;
    }
    if (*wpm) >= 400 {
        *x = 6;
    }
}

/// setlengths.cpp:230
unsafe fn SetSpeedFactors(mut voicet: *mut voice_t, mut x: i32, mut speeds: *mut i32) {
    *speeds.offset(0) = (x * (*voicet).speedf1) / 256;
    *speeds.offset(1) = (x * (*voicet).speedf2) / 256;
    *speeds.offset(2) = (x * (*voicet).speedf3) / 256;
    if x <= 7 {
        *speeds.offset(0) = x;
        *speeds.offset(1) = ({ let v_: i32 = x - 1; *speeds.offset(2) = v_; v_ });
    }
}

/// setlengths.cpp:243
unsafe fn SetSpeedMods(mut speedf: *mut SPEED_FACTORS, mut voiceSpeedF1: i32, mut wpm: i32, mut x: i32) {
    if wpm > 350 {
        (*speedf).lenmod_factor = 85 - ((wpm - 350) / 3);
        (*speedf).lenmod2_factor = 60 - ((wpm - 350) / 8);
    } else if wpm > 250 {
        (*speedf).lenmod_factor = 110 - ((wpm - 250) / 4);
        (*speedf).lenmod2_factor = 110 - ((wpm - 250) / 2);
    }
    let mut s1: i32 = (x * voiceSpeedF1) / 256;
    if wpm >= 170 {
        (*speedf).wav_factor = 110 + ((150 * s1) / 128);
    } else {
        (*speedf).wav_factor = 128 + ((128 * s1) / 130);
    }
    if wpm >= 350 {
        (*speedf).wav_factor = (*a0(&raw mut wav_factor_350).offset((wpm - 350) as isize)) as i32;
    }
    if wpm >= 390 {
        (*speedf).min_sample_len = espeakRATE_MAXIMUM - ((wpm - 400) / 2);
        if wpm > 440 {
            (*speedf).min_sample_len = 420 - (wpm - 440);
        }
    }
    (*speedf).pause_factor = (256 * s1) / 115;
    (*speedf).clause_pause_factor = 0;
    if wpm > 430 {
        (*speedf).pause_factor = 12;
    } else if wpm > 400 {
        (*speedf).pause_factor = 13;
    } else if wpm > 374 {
        (*speedf).pause_factor = 14;
    } else if wpm > 350 {
        (*speedf).pause_factor = (*a0(&raw mut pause_factor_350).offset((wpm - 350) as isize)) as i32;
    }
    if (*speedf).clause_pause_factor == 0 {
        if ({ let v_: i32 = (*speedf).pause_factor; (*speedf).clause_pause_factor = v_; v_ }) < 16 {
            (*speedf).clause_pause_factor = 16;
        }
    }
}

/// setlengths.cpp:290
pub unsafe fn SetParameter(mut parameter: i32, mut value: i32, mut relative: i32) -> i32 {
    let mut new_value: i32 = value;
    if relative != 0 {
        if parameter < 5 {
            let mut default_value: i32 = 0;
            default_value = *a0(&raw mut param_defaults).offset(parameter as isize);
            new_value = default_value + ((default_value * value) / 100);
        }
    }
    *(a0(&raw mut param_stack[0].parameter)).offset(parameter as isize) = new_value;
    *a0(&raw mut saved_parameters).offset(parameter as isize) = new_value;
    match parameter {
        espeakRATE => {
            embedded_value[EMBED_S as usize] = new_value;
            embedded_value[EMBED_S2 as usize] = new_value;
            SetSpeed(3);
        }
        espeakVOLUME => {
            embedded_value[EMBED_A as usize] = new_value;
            GetAmplitude();
        }
        espeakPITCH => {
            if new_value > 99 {
                new_value = 99;
            }
            if new_value < 0 {
                new_value = 0;
            }
            embedded_value[EMBED_P as usize] = new_value;
        }
        espeakRANGE => {
            if new_value > 99 {
                new_value = 99;
            }
            embedded_value[EMBED_R as usize] = new_value;
        }
        espeakLINELENGTH => {
            option_linelength = new_value;
        }
        espeakWORDGAP => {
            option_wordgap = new_value;
        }
        espeakINTONATION => {
            if (new_value & 0xff) != 0 {
                (*translator).langopts.intonation_group = new_value & 0xff;
            }
            option_tone_flags = new_value;
        }
        espeakSSML_BREAK_MUL => {}
        _ => {
            return EINVAL;
        }
    }
    return ENS_OK;
}

/// setlengths.cpp:347
unsafe fn DoEmbedded2(mut embix: *mut i32) {
    let mut word: u32 = 0;
    loop {
        word = *a0(&raw mut embedded_list).offset(post(embix, 1) as isize);
        if (word & 0x1f) == (EMBED_S as u32) {
            SetEmbedded((word & 0x7f) as i32, (word >> 8) as i32);
            SetSpeed(1);
        }
        if !((word & 0x80) == 0) { break; }
    }
}

/// setlengths.cpp:364
pub unsafe fn CalcLengths(mut tr: *mut Translator) {
    let mut ix: i32 = 0;
    let mut ix2: i32 = 0;
    let mut prev: *mut PHONEME_LIST = null_mut();
    let mut next: *mut PHONEME_LIST = null_mut();
    let mut next2: *mut PHONEME_LIST = null_mut();
    let mut next3: *mut PHONEME_LIST = null_mut();
    let mut p: *mut PHONEME_LIST = null_mut();
    let mut p2: *mut PHONEME_LIST = null_mut();
    static mut more_syllables: i32 = 0;
    let mut pre_sonorant: bool = false;
    let mut pre_voiced: bool = false;
    let mut last_pitch: i32 = 0;
    let mut pitch_start: i32 = 0;
    let mut length_mod: i32 = 0;
    let mut next2type: i32 = 0;
    let mut len: i32 = 0;
    let mut env2: i32 = 0;
    let mut end_of_clause: i32 = 0;
    let mut embedded_ix: i32 = 0;
    let mut min_drop: i32 = 0;
    let mut pitch1: i32 = 0;
    let mut tone_mod: i32 = 0;
    let mut pitch_env: *mut u8 = null_mut();
    let mut phdata_tone: PHONEME_DATA = zeroed();
    ix = 1;
    while ix < n_phoneme_list {
        let mut stress: i32 = 0;
        let mut emphasized: i32 = 0;
        prev = a0(&raw mut phoneme_list).offset((ix - 1) as isize);
        p = a0(&raw mut phoneme_list).offset(ix as isize);
        stress = ((*p).stresslevel as i32) & 0x7;
        emphasized = ((*p).stresslevel as i32) & 0x8;
        next = a0(&raw mut phoneme_list).offset((ix + 1) as isize);
        if (((*p).synthflags as i32) & SFLAG_EMBEDDED) != 0 {
            DoEmbedded2(&raw mut embedded_ix);
        }
        let mut type_: i32 = 0;
        type_ = (*p).type_ as i32;
        if (((*p).synthflags as i32) & SFLAG_SYLLABLE) != 0 {
            type_ = phVOWEL;
        }
        match type_ {
            phPAUSE => {
                last_pitch = 0;
            }
            phSTOP => {
                last_pitch = 0;
                if ((*prev).type_ as i32) == phFRICATIVE {
                    (*p).prepause = 25;
                } else if (more_syllables > 0) || (stress < 4) {
                    (*p).prepause = 48;
                } else {
                    (*p).prepause = 60;
                }
                if ((*prev).type_ as i32) == phSTOP {
                    (*p).prepause = 60;
                }
                if (((*tr).langopts.word_gap & 0x10) != 0) && ((*p).newword != 0) {
                    (*p).prepause = 60;
                }
                if ((*(*p).ph).phflags & phLENGTHENSTOP) != 0 {
                    (*p).prepause = (((*p).prepause as i32) + 30) as u8;
                }
                if (((*p).synthflags as i32) & SFLAG_LENGTHEN) != 0 {
                    (*p).prepause = (((*p).prepause as i32) + (*tr).langopts.long_stop) as u8;
                }
            }
            phVFRICATIVE | phFRICATIVE => {
                if (*p).newword != 0 {
                    if (((*prev).type_ as i32) == phVOWEL) && (((*(*p).ph).phflags & phNOPAUSE) != 0) {
                    } else {
                        (*p).prepause = 15;
                    }
                }
                if ((((*next).type_ as i32) == phPAUSE) && (((*prev).type_ as i32) == phNASAL)) && (((*(*p).ph).phflags & phVOICELESS) == 0) {
                    (*p).prepause = 25;
                }
                if ((*(*prev).ph).phflags & phBRKAFTER) != 0 {
                    (*p).prepause = 30;
                }
                if (((*tr).langopts.word_gap & 0x10) != 0) && ((*p).newword != 0) {
                    (*p).prepause = 30;
                }
                if ((((*(*p).ph).phflags & phSIBILANT) != 0) && (((*next).type_ as i32) == phSTOP)) && ((*next).newword == 0) {
                    if ((*prev).type_ as i32) == phVOWEL {
                        (*p).length = 200;
                    } else {
                        (*p).length = 150;
                    }
                } else {
                    (*p).length = 256;
                }
                if type_ == phVFRICATIVE {
                    if ((*next).type_ as i32) == phVOWEL {
                        pre_voiced = true;
                    }
                    if (((*prev).type_ as i32) == phVOWEL) || (((*prev).type_ as i32) == phLIQUID) {
                        (*p).length = (255 as u32).wrapping_add((*prev).length) / 2;
                    }
                }
            }
            phVSTOP => {
                if (((((*prev).type_ as i32) == phVFRICATIVE) || (((*prev).type_ as i32) == phFRICATIVE)) || (((*(*prev).ph).phflags & phSIBILANT) != 0)) || (((*prev).type_ as i32) == phLIQUID) {
                    (*p).prepause = 30;
                }
                if (((*next).type_ as i32) == phVOWEL) || (((*next).type_ as i32) == phLIQUID) {
                    if (((*next).type_ as i32) == phVOWEL) || ((*next).newword == 0) {
                        pre_voiced = true;
                    }
                    (*p).prepause = 40;
                    if ((*prev).type_ as i32) == phVOWEL {
                        (*p).prepause = 0;
                    } else if ((*prev).type_ as i32) == phPAUSE {
                        if (*prev).length < ((*p).prepause as u32) {
                            (*p).prepause = ((*p).prepause as u32).wrapping_sub((*prev).length) as u8;
                        } else {
                            (*p).prepause = 0;
                        }
                    } else if ((*p).newword as i32) == 0 {
                        if ((*prev).type_ as i32) == phLIQUID {
                            (*p).prepause = 20;
                        }
                        if ((*prev).type_ as i32) == phNASAL {
                            (*p).prepause = 12;
                        }
                        if (((*prev).type_ as i32) == phSTOP) && (((*(*prev).ph).phflags & phVOICELESS) == 0) {
                            (*p).prepause = 0;
                        }
                    }
                }
                if ((((*tr).langopts.word_gap & 0x10) != 0) && ((*p).newword != 0)) && (((*p).prepause as i32) < 20) {
                    (*p).prepause = 20;
                }
            }
            phLIQUID | phNASAL => {
                (*p).amp = (*tr).stress_amps[0];
                (*p).length = 256;
                if (*p).newword != 0 {
                    if ((*prev).type_ as i32) == phLIQUID {
                        (*p).prepause = 25;
                    }
                    if ((*prev).type_ as i32) == phVOWEL {
                        if ((*(*p).ph).phflags & phNOPAUSE) == 0 {
                            (*p).prepause = 12;
                        }
                    }
                }
                if ((*next).type_ as i32) == phVOWEL {
                    pre_sonorant = true;
                } else {
                    (*p).pitch2 = last_pitch as u8;
                    if (((*prev).type_ as i32) == phVOWEL) || (((*prev).type_ as i32) == phLIQUID) {
                        (*p).length = (*prev).length;
                        if ((*p).type_ as i32) == phLIQUID {
                            (*p).length = len_speeds[0] as u32;
                        }
                        if ((*next).type_ as i32) == phVSTOP {
                            (*p).length = ((*p).length).wrapping_mul(160) / 100;
                        }
                        if ((*next).type_ as i32) == phVFRICATIVE {
                            (*p).length = ((*p).length).wrapping_mul(120) / 100;
                        }
                    } else {
                        ix2 = ix;
                        'l4: while ix2 < n_phoneme_list {
                            if ((*a0(&raw mut phoneme_list).offset(ix2 as isize)).type_ as i32) == phVOWEL {
                                (*p).pitch2 = (*a0(&raw mut phoneme_list).offset(ix2 as isize)).pitch2;
                                break 'l4;
                            }
                            ix2 += 1;
                        }
                    }
                    (*p).pitch1 = (((*p).pitch2 as i32) - 16) as u8;
                    if ((*p).pitch2 as i32) < 16 {
                        (*p).pitch1 = 0;
                    }
                    (*p).env = PITCHfall as u8;
                    pre_voiced = false;
                }
            }
            phVOWEL => {
                min_drop = 0;
                next2 = a0(&raw mut phoneme_list).offset((ix + 2) as isize);
                next3 = a0(&raw mut phoneme_list).offset((ix + 3) as isize);
                if stress > 7 {
                    stress = 7;
                }
                if stress <= 1 {
                    stress = stress ^ 1;
                }
                if pre_sonorant {
                    (*p).amp = (((*(a0(&raw mut (*tr).stress_amps)).offset(stress as isize)) as i32) - 1) as u8;
                } else {
                    (*p).amp = *(a0(&raw mut (*tr).stress_amps)).offset(stress as isize);
                }
                if emphasized != 0 {
                    (*p).amp = 25;
                }
                if ix >= (n_phoneme_list - 3) {
                    if ((*p).amp as i32) > (*tr).langopts.param[LOPT_MAXAMP_EOC as usize] {
                        (*p).amp = (*tr).langopts.param[LOPT_MAXAMP_EOC as usize] as u8;
                    }
                }
                more_syllables = 0;
                end_of_clause = 0;
                p2 = p.offset(1);
                while ((*p2).newword as i32) == 0 {
                    if (((*p2).type_ as i32) == phVOWEL) && (((*(*p2).ph).phflags & phNONSYLLABIC) == 0) {
                        more_syllables += 1;
                    }
                    if ((*(*p2).ph).code as i32) == phonPAUSE_CLAUSE {
                        end_of_clause = 2;
                    }
                    p2 = p2.offset(1);
                }
                if ((*(*p2).ph).code as i32) == phonPAUSE_CLAUSE {
                    end_of_clause = 2;
                }
                if ((((*p2).newword as i32) & PHLIST_END_OF_CLAUSE) != 0) && (more_syllables == 0) {
                    end_of_clause = 2;
                }
                if (((*(*next).ph).code as i32) == phonPAUSE_VSHORT) && (((*next2).type_ as i32) == phPAUSE) {
                    next = next2;
                    next2 = next3;
                    next3 = a0(&raw mut phoneme_list).offset((ix + 4) as isize);
                }
                next2type = (*(*next2).ph).length_mod as i32;
                if more_syllables == 0 {
                    if ((*next).newword != 0) || ((*next2).newword != 0) {
                        if next2type != 1 {
                            next2type = 0;
                        }
                    }
                    len = (*((*tr).langopts.length_mods0).offset(((next2type * 10) + ((*(*next).ph).length_mod as i32)) as isize)) as i32;
                    if ((*next).newword != 0) && (((*tr).langopts.word_gap & 0x20) != 0) {
                        length_mod = (len + ((*((*tr).langopts.length_mods0).offset(((((*(*next).ph).length_mod as i32) * 10) + 1) as isize)) as i32)) / 2;
                    } else {
                        length_mod = len;
                    }
                } else {
                    length_mod = (*((*tr).langopts.length_mods).offset(((next2type * 10) + ((*(*next).ph).length_mod as i32)) as isize)) as i32;
                    if ((((*next).type_ as i32) == phNASAL) && ((((*next2).type_ as i32) == phSTOP) || (((*next2).type_ as i32) == phVSTOP))) && (((*(*next3).ph).phflags & phVOICELESS) != 0) {
                        length_mod -= 15;
                    }
                }
                if more_syllables == 0 {
                    length_mod *= len_speeds[0];
                } else if more_syllables == 1 {
                    length_mod *= len_speeds[1];
                } else {
                    length_mod *= len_speeds[2];
                }
                length_mod = length_mod / 128;
                if length_mod < 8 {
                    length_mod = 8;
                }
                if stress >= 7 {
                    length_mod += (*tr).langopts.lengthen_tonic;
                    if emphasized != 0 {
                        length_mod += (*tr).langopts.lengthen_tonic / 2;
                    }
                } else if emphasized != 0 {
                    length_mod += (*tr).langopts.lengthen_tonic;
                }
                if ({ let v_: i32 = (*(a0(&raw mut (*tr).stress_lengths)).offset(stress as isize)) as i32; len = v_; v_ }) == 0 {
                    len = (*tr).stress_lengths[6] as i32;
                }
                length_mod = length_mod * len;
                if ((*p).tone_ph as i32) != 0 {
                    if ({ let v_: i32 = (*(*a0(&raw mut phoneme_tab).offset((*p).tone_ph as isize))).std_length as i32; tone_mod = v_; v_ }) > 0 {
                        length_mod = (length_mod * tone_mod) / 100;
                    }
                }
                if (end_of_clause == 2) && (((*tr).langopts.stress_flags & S_NO_EOC_LENGTHEN) == 0) {
                    len = ((*(*p).ph).std_length as i32) * 2;
                    if ((*tr).langopts.stress_flags & S_EO_CLAUSE1) != 0 {
                        len = 200;
                    }
                    length_mod = (length_mod * (256 + ((280 - len) / 3))) / 256;
                }
                if length_mod > ((*tr).langopts.max_lengthmod * len_speeds[0]) {
                    length_mod = (*tr).langopts.max_lengthmod * len_speeds[0];
                }
                length_mod = length_mod / 128;
                if ((*p).type_ as i32) != phVOWEL {
                    length_mod = 256;
                    min_drop = 16;
                }
                (*p).length = length_mod as u32;
                if ((*p).env as i32) >= (N_ENVELOPE_DATA - 1) {
                    fprintf(null_mut(), b"espeak: Bad intonation data\x0a\0".as_ptr() as *mut i8, &[]);
                    (*p).env = 0;
                }
                env2 = ((*p).env as i32) + 1;
                if ((*p).tone_ph as i32) != 0 {
                    InterpretPhoneme2((*p).tone_ph as i32, &raw mut phdata_tone);
                    pitch_env = GetEnvelope(phdata_tone.pitch_env);
                } else {
                    pitch_env = *a0(&raw mut envelope_data).offset(env2 as isize);
                }
                pitch_start = ((*p).pitch1 as i32) + (((((*p).pitch2 as i32) - ((*p).pitch1 as i32)) * ((*pitch_env.offset(0)) as i32)) / 256);
                if pre_sonorant || pre_voiced {
                    if pitch_start == 255 {
                        last_pitch = pitch_start;
                    }
                    if (pitch_start - last_pitch) > 16 {
                        last_pitch = pitch_start - 16;
                    }
                    (*prev).pitch1 = last_pitch as u8;
                    (*prev).pitch2 = pitch_start as u8;
                    if last_pitch < pitch_start {
                        (*prev).env = PITCHrise as u8;
                        (*p).env = env2 as u8;
                    } else {
                        (*prev).env = PITCHfall as u8;
                    }
                    (*prev).length = length_mod as u32;
                    (*prev).amp = (*p).amp;
                    if (((*prev).type_ as i32) != phLIQUID) && (((*prev).amp as i32) > 18) {
                        (*prev).amp = 18;
                    }
                }
                (*next).synthflags = (((*next).synthflags as i32) & (!SFLAG_SEQCONTINUE)) as u16;
                if (((*next).type_ as i32) == phNASAL) && (((*next2).type_ as i32) != phVOWEL) {
                    (*next).synthflags = (((*next).synthflags as i32) | SFLAG_SEQCONTINUE) as u16;
                }
                if ((*next).type_ as i32) == phLIQUID {
                    (*next).synthflags = (((*next).synthflags as i32) | SFLAG_SEQCONTINUE) as u16;
                    if ((*next2).type_ as i32) == phVOWEL {
                        (*next).synthflags = (((*next).synthflags as i32) & (!SFLAG_SEQCONTINUE)) as u16;
                    }
                    if ((*next2).type_ as i32) != phVOWEL {
                        if (*(*next).ph).mnemonic == ((((b'/' as i32) * 256) + (b'r' as i32)) as u32) {
                            (*next).synthflags = (((*next).synthflags as i32) & (!SFLAG_SEQCONTINUE)) as u16;
                        }
                    }
                }
                if (min_drop > 0) && ((((*p).pitch2 as i32) - ((*p).pitch1 as i32)) < min_drop) {
                    pitch1 = ((*p).pitch2 as i32) - min_drop;
                    if pitch1 < 0 {
                        pitch1 = 0;
                    }
                    (*p).pitch1 = pitch1 as u8;
                }
                last_pitch = ((*p).pitch1 as i32) + (((((*p).pitch2 as i32) - ((*p).pitch1 as i32)) * ((*(*a0(&raw mut envelope_data).offset((*p).env as isize)).offset(127)) as i32)) / 256);
                pre_sonorant = false;
                pre_voiced = false;
            }
            _ => {}
        }
        ix += 1;
    }
}

/// setlengths.cpp:799
pub unsafe fn SetLengthMods(mut tr: *mut Translator, mut value: i32) {
    let mut value2: i32 = 0;
    (*tr).langopts.length_mods0 = ({ let v_: *mut u8 = *a0(&raw mut length_mod_tabs).offset((value % 100) as isize); (*tr).langopts.length_mods = v_; v_ });
    if ({ let v_: i32 = value / 100; value2 = v_; v_ }) != 0 {
        (*tr).langopts.length_mods0 = *a0(&raw mut length_mod_tabs).offset(value2 as isize);
    }
}
