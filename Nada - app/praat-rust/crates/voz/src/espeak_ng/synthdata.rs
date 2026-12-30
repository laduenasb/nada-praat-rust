// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/synthdata.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2014 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2015-2017 Reece H. Dunn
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
#[allow(unused_imports)] use super::synthesize::*;
#[allow(unused_imports)] use super::tr_languages::*;
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;

const N_RETURN: i32 = 10;
pub static mut n_tunes: i32 = 0;
pub static mut tunes: *mut TUNE = null_mut();
pub static mut version_phdata: i32 = 0x014801;
pub static mut n_phoneme_tab: i32 = 0;
static mut current_phoneme_table: i32 = 0;
pub static mut phoneme_tab: [*mut PHONEME_TAB; 256] = [null_mut(); 256];
static mut phoneme_index: *mut u16 = null_mut();
static mut phondata_ptr: *mut i8 = null_mut();
pub static mut wavefile_data: *mut u8 = null_mut();
static mut phoneme_tab_data: *mut u8 = null_mut();
static mut n_phoneme_tables: i32 = 0;
pub static mut phoneme_tab_list: [PHONEME_TAB_LIST; 150] = [zeroed(); 150];
pub static mut phoneme_tab_number: i32 = 0;
pub static mut seq_len_adjust: i32 = 0;

/// synthdata.cpp:68
unsafe fn ReadPhFile(mut ptr_: *mut *mut u8, mut fname: *mut i8, mut size: *mut i32, mut context: *mut *mut espeak_ng_ERROR_CONTEXT_) -> i32 {
    if ptr_.is_null() {
        return EINVAL;
    }
    let mut f_in: *mut structFileInMemory = null_mut();
    let mut length: i32 = 0;
    let mut buf: [i8; 270] = [0; 270];
    sprintf(a0(&raw mut buf), c!("%s%c%s"), &[arg_(a0(&raw mut path_home)), V::I(PATHSEP as i64), arg_(fname)]);
    length = GetFileLength(a0(&raw mut buf));
    if length < 0 {
        return create_file_error_context(context, -length, a0(&raw mut buf));
    }
    if ({ let v_: *mut structFileInMemory = FileInMemorySet_fopen(theEspeakPraatFileInMemorySet(), a0(&raw mut buf), c!("rb")); f_in = v_; v_ }).is_null() {
        return create_file_error_context(context, errno, a0(&raw mut buf));
    }
    if !(*ptr_).is_null() {
        free(*ptr_);
        *ptr_ = null_mut();
    }
    if length == 0 {
        *ptr_ = null_mut();
        return 0;
    }
    if ({ let v_: *mut u8 = malloc(length as u64); *ptr_ = v_; v_ }).is_null() {
        FileInMemory_fclose(f_in);
        return ENOMEM;
    }
    if FileInMemory_fread(*ptr_, 1, length as u64, f_in) != (length as u64) {
        let mut error: i32 = errno;
        FileInMemory_fclose(f_in);
        free(*ptr_);
        *ptr_ = null_mut();
        return create_file_error_context(context, error, a0(&raw mut buf));
    }
    FileInMemory_fclose(f_in);
    if !size.is_null() {
        *size = length;
    }
    return ENS_OK;
}

/// synthdata.cpp:112
pub unsafe fn LoadPhData(mut srate: *mut i32, mut context: *mut *mut espeak_ng_ERROR_CONTEXT_) -> i32 {
    let mut ix: i32 = 0;
    let mut version: i32 = 0;
    let mut length: i32 = 0;
    let mut rate: i32 = 0;
    let mut p: *mut u8 = null_mut();
    let mut status: i32 = 0;
    if ({ let v_: i32 = ReadPhFile((&raw mut phoneme_tab_data) as *mut *mut u8, c!("phontab"), null_mut(), context); status = v_; v_ }) != ENS_OK {
        return status;
    }
    if ({ let v_: i32 = ReadPhFile((&raw mut phoneme_index) as *mut *mut u8, c!("phonindex"), null_mut(), context); status = v_; v_ }) != ENS_OK {
        return status;
    }
    if ({ let v_: i32 = ReadPhFile((&raw mut phondata_ptr) as *mut *mut u8, c!("phondata"), null_mut(), context); status = v_; v_ }) != ENS_OK {
        return status;
    }
    if ({ let v_: i32 = ReadPhFile((&raw mut tunes) as *mut *mut u8, c!("intonations"), &raw mut length, context); status = v_; v_ }) != ENS_OK {
        return status;
    }
    wavefile_data = phondata_ptr as *mut u8;
    n_tunes = ((length as u64) / (size_of::<TUNE>() as u64)) as i32;
    version = 0;
    rate = 0;
    if !wavefile_data.is_null() {
        ix = 0;
        while ix < 4 {
            version += ((*wavefile_data.offset(ix as isize)) as i32) << (ix * 8);
            rate += ((*wavefile_data.offset((ix + 4) as isize)) as i32) << (ix * 8);
            ix += 1;
        }
    }
    if version != version_phdata {
        return create_version_mismatch_error_context(context, a0(&raw mut path_home), version, version_phdata);
    }
    p = phoneme_tab_data;
    n_phoneme_tables = (*p.offset(0)) as i32;
    p = p.offset(4);
    ix = 0;
    while ix < n_phoneme_tables {
        let mut n_phonemes: i32 = (*p.offset(0)) as i32;
        (*a0(&raw mut phoneme_tab_list).offset(ix as isize)).n_phonemes = (*p.offset(0)) as i32;
        (*a0(&raw mut phoneme_tab_list).offset(ix as isize)).includes = (*p.offset(1)) as i32;
        p = p.offset(4);
        memcpy(a0(&raw mut (*a0(&raw mut phoneme_tab_list).offset(ix as isize)).name) as *mut u8, p as *mut u8, N_PHONEME_TAB_NAME as u64);
        p = p.offset(N_PHONEME_TAB_NAME as isize);
        (*a0(&raw mut phoneme_tab_list).offset(ix as isize)).phoneme_tab_ptr = p as *mut PHONEME_TAB;
        p = p.offset((n_phonemes as u64).wrapping_mul(size_of::<PHONEME_TAB>() as u64) as isize);
        ix += 1;
    }
    if phoneme_tab_number >= n_phoneme_tables {
        phoneme_tab_number = 0;
    }
    if !srate.is_null() {
        *srate = rate;
    }
    return ENS_OK;
}

/// synthdata.cpp:169
pub unsafe fn FreePhData() {
    free(phoneme_tab_data as *mut u8);
    free(phoneme_index as *mut u8);
    free(phondata_ptr as *mut u8);
    free(tunes as *mut u8);
    phoneme_tab_data = null_mut();
    phoneme_index = null_mut();
    phondata_ptr = null_mut();
    tunes = null_mut();
    current_phoneme_table = -1;
}

/// synthdata.cpp:182
pub unsafe fn PhonemeCode(mut mnem: u32) -> i32 {
    let mut ix: i32 = 0;
    ix = 0;
    while ix < n_phoneme_tab {
        'c2: {
            if (*a0(&raw mut phoneme_tab).offset(ix as isize)).is_null() {
                break 'c2;
            }
            if (*(*a0(&raw mut phoneme_tab).offset(ix as isize))).mnemonic == mnem {
                return (*(*a0(&raw mut phoneme_tab).offset(ix as isize))).code as i32;
            }
        }
        ix += 1;
    }
    return 0;
}

/// synthdata.cpp:195
pub unsafe fn LookupPhonemeString(mut string: *mut i8) -> i32 {
    let mut ix: i32 = 0;
    let mut mnem: u32 = 0;
    mnem = 0;
    ix = 0;
    'l1: while ix < 4 {
        if ((*string.offset(ix as isize)) as i32) == 0 {
            break 'l1;
        }
        let mut c: u8 = (*string.offset(ix as isize)) as u8;
        mnem |= ((c as i32) << (ix * 8)) as u32;
        ix += 1;
    }
    return PhonemeCode(mnem);
}

/// synthdata.cpp:211
pub unsafe fn LookupSpect(mut this_ph: *mut PHONEME_TAB, mut which: i32, mut fmt_params: *mut FMT_PARAMS, mut n_frames: *mut i32, mut plist: *mut PHONEME_LIST) -> *mut frameref_t {
    let mut ix: i32 = 0;
    let mut nf: i32 = 0;
    let mut nf1: i32 = 0;
    let mut seq_break: i32 = 0;
    let mut frames: *mut frameref_t = null_mut();
    let mut length1: i32 = 0;
    let mut seq: *mut SPECT_SEQ = null_mut();
    let mut seq2: *mut SPECT_SEQ = null_mut();
    let mut seqk: *mut SPECT_SEQK = null_mut();
    let mut seqk2: *mut SPECT_SEQK = null_mut();
    let mut frame: *mut frame_t = null_mut();
    static mut frames_buf: [frameref_t; 25] = [zeroed(); 25];
    seq = phondata_ptr.offset((*fmt_params).fmt_addr as isize) as *mut SPECT_SEQ;
    seqk = seq as *mut SPECT_SEQK;
    nf = (*seq).n_frames as i32;
    if nf >= N_SEQ_FRAMES {
        nf = N_SEQ_FRAMES - 1;
    }
    seq_len_adjust = (*fmt_params).fmt2_lenadj + (*fmt_params).fmt_length;
    seq_break = 0;
    ix = 0;
    while ix < nf {
        if (((*seq).frame[0].frflags as i32) & FRFLAG_KLATT) != 0 {
            frame = (a0(&raw mut (*seqk).frame)).offset(ix as isize);
        } else {
            frame = (a0(&raw mut (*seq).frame)).offset(ix as isize) as *mut frame_t;
        }
        (*a0(&raw mut frames_buf).offset(ix as isize)).frame = frame;
        (*a0(&raw mut frames_buf).offset(ix as isize)).frflags = (*frame).frflags;
        (*a0(&raw mut frames_buf).offset(ix as isize)).length = (*frame).length as i16;
        if (((*frame).frflags as i32) & FRFLAG_VOWEL_CENTRE) != 0 {
            seq_break = ix;
        }
        ix += 1;
    }
    frames = a0(&raw mut frames_buf).offset(0);
    if seq_break > 0 {
        if which == 1 {
            nf = seq_break + 1;
        } else {
            frames = a0(&raw mut frames_buf).offset(seq_break as isize);
            nf -= seq_break;
        }
    }
    if ((((*this_ph).type_ as i32) == phVOWEL) && ((*fmt_params).fmt2_addr == 0)) && ((*fmt_params).use_vowelin != 0) {
        seq_len_adjust += FormantTransition2(frames, &raw mut nf, (*fmt_params).transition0 as u32, (*fmt_params).transition1 as u32, null_mut(), which);
    }
    length1 = 0;
    nf1 = nf - 1;
    ix = 0;
    while ix < nf1 {
        length1 += (*frames.offset(ix as isize)).length as i32;
        ix += 1;
    }
    if (*fmt_params).fmt2_addr != 0 {
        seq2 = phondata_ptr.offset((*fmt_params).fmt2_addr as isize) as *mut SPECT_SEQ;
        seqk2 = seq2 as *mut SPECT_SEQK;
        nf -= 1;
        ix = 0;
        while ix < ((*seq2).n_frames as i32) {
            if (((*seq2).frame[0].frflags as i32) & FRFLAG_KLATT) != 0 {
                frame = (a0(&raw mut (*seqk2).frame)).offset(ix as isize);
            } else {
                frame = (a0(&raw mut (*seq2).frame)).offset(ix as isize) as *mut frame_t;
            }
            (*frames.offset(nf as isize)).length = (*frame).length as i16;
            if ix > 0 {
                (*frames.offset(nf as isize)).frame = frame;
                (*frames.offset(nf as isize)).frflags = (*frame).frflags;
            }
            nf += 1;
            ix += 1;
        }
    }
    if length1 > 0 {
        let mut length_factor: i32 = 0;
        if which == 2 {
            let mut length_std: i32 = ((*fmt_params).std_length + seq_len_adjust) - 45;
            if length_std < 10 {
                length_std = 10;
            }
            if (((*plist).synthflags as i32) & SFLAG_LENGTHEN) != 0 {
                length_std += ((*phoneme_tab[phonLENGTHEN as usize]).std_length as i32) * 2;
            }
            length_factor = (length_std * 256) / length1;
            ix = 0;
            while ix < nf1 {
                (*frames.offset(ix as isize)).length = ((((*frames.offset(ix as isize)).length as i32) * length_factor) / 256) as i16;
                ix += 1;
            }
        } else {
            if which == 1 {
                if (*fmt_params).fmt_control == 1 {
                    if (*fmt_params).std_length < 130 {
                        (*frames.offset(0)).length = ((((*frames.offset(0)).length as i32) * (*fmt_params).std_length) / 130) as i16;
                    }
                }
            } else {
                if (*fmt_params).std_length > 0 {
                    seq_len_adjust += (*fmt_params).std_length - length1;
                }
            }
            if seq_len_adjust != 0 {
                length_factor = ((length1 + seq_len_adjust) * 256) / length1;
                ix = 0;
                while ix < nf1 {
                    (*frames.offset(ix as isize)).length = ((((*frames.offset(ix as isize)).length as i32) * length_factor) / 256) as i16;
                    ix += 1;
                }
            }
        }
    }
    *n_frames = nf;
    return frames;
}

/// synthdata.cpp:335
pub unsafe fn GetEnvelope(mut index: i32) -> *mut u8 {
    if index == 0 {
        fprintf(null_mut(), b"espeak: No envelope\x0a\0".as_ptr() as *mut i8, &[]);
        return envelope_data[0];
    }
    return phondata_ptr.offset(index as isize) as *mut u8;
}

/// synthdata.cpp:344
unsafe fn SetUpPhonemeTable(mut number: i32) {
    let mut ix: i32 = 0;
    let mut includes: i32 = 0;
    let mut phtab: *mut PHONEME_TAB = null_mut();
    if ({ let v_: i32 = (*a0(&raw mut phoneme_tab_list).offset(number as isize)).includes; includes = v_; v_ }) > 0 {
        SetUpPhonemeTable(includes - 1);
    }
    phtab = (*a0(&raw mut phoneme_tab_list).offset(number as isize)).phoneme_tab_ptr;
    ix = 0;
    while ix < (*a0(&raw mut phoneme_tab_list).offset(number as isize)).n_phonemes {
        let mut ph_code: i32 = (*phtab.offset(ix as isize)).code as i32;
        *a0(&raw mut phoneme_tab).offset(ph_code as isize) = phtab.offset(ix as isize);
        if ph_code > n_phoneme_tab {
            memset(a0(&raw mut phoneme_tab).offset((n_phoneme_tab + 1) as isize) as *mut u8, 0, ((ph_code - (n_phoneme_tab + 1)) as u64).wrapping_mul(size_of::<*mut PHONEME_TAB>() as u64));
            n_phoneme_tab = ph_code;
        }
        ix += 1;
    }
}

/// synthdata.cpp:367
pub unsafe fn SelectPhonemeTable(mut number: i32) {
    if current_phoneme_table == number {
        return;
    }
    n_phoneme_tab = 0;
    SetUpPhonemeTable(number);
    n_phoneme_tab += 1;
    current_phoneme_table = number;
}

/// synthdata.cpp:377
pub unsafe fn LookupPhonemeTable(mut name: *mut i8) -> i32 {
    let mut ix: i32 = 0;
    ix = 0;
    'l1: while ix < n_phoneme_tables {
        if strcmp(name, a0(&raw mut (*a0(&raw mut phoneme_tab_list).offset(ix as isize)).name)) == 0 {
            phoneme_tab_number = ix;
            break 'l1;
        }
        ix += 1;
    }
    if ix == n_phoneme_tables {
        return -1;
    }
    return ix;
}

/// synthdata.cpp:393
pub unsafe fn SelectPhonemeTableName(mut name: *mut i8) -> i32 {
    let mut ix: i32 = 0;
    if ({ let v_: i32 = LookupPhonemeTable(name); ix = v_; v_ }) == (-1) {
        return -1;
    }
    SelectPhonemeTable(ix);
    return ix;
}

/// synthdata.cpp:406
unsafe fn InvalidInstn(mut ph: *mut PHONEME_TAB, mut instn: i32) {
    let mut buf: [i8; 5] = [0; 5];
    fprintf(null_mut(), b"Invalid instruction %.4x for phoneme '%s'\x0a\0".as_ptr() as *mut i8, &[V::I(instn as i64), arg_(WordToString(a0(&raw mut buf), (*ph).mnemonic))]);
}

/// synthdata.cpp:412
unsafe fn StressCondition(mut tr: *mut Translator, mut plist: *mut PHONEME_LIST, mut condition: i32, mut control: i32) -> bool {
    let mut stress_level: i32 = 0;
    let mut pl: *mut PHONEME_LIST = null_mut();
    static mut condition_level: [i32; 4] = [1, 2, 4, 15];
    if ((*(*a0(&raw mut phoneme_tab).offset((*plist.offset(0)).phcode as isize))).type_ as i32) == phVOWEL {
        pl = plist;
    } else {
        if ((*(*a0(&raw mut phoneme_tab).offset((*plist.offset(1)).phcode as isize))).type_ as i32) == phVOWEL {
            pl = plist.offset(1);
        } else {
            return false;
        }
    }
    stress_level = ((*pl).stresslevel as i32) & 0xf;
    if !tr.is_null() {
        if (((control & 1) != 0) && ((((*plist).synthflags as i32) & SFLAG_DICTIONARY) != 0)) && (((*tr).langopts.param[LOPT_REDUCE as usize] & 1) == 0) {
            return false;
        }
        if (((*tr).langopts.param[LOPT_REDUCE as usize] & 0x2) != 0) && (stress_level >= ((*pl).wordstress as i32)) {
            stress_level = STRESS_IS_PRIMARY;
        }
    }
    if condition == STRESS_IS_PRIMARY {
        return stress_level >= ((*pl).wordstress as i32);
    }
    if condition == STRESS_IS_SECONDARY {
        if stress_level > STRESS_IS_SECONDARY {
            return true;
        }
    } else {
        if stress_level < (*a0(&raw mut condition_level).offset(condition as isize)) {
            return true;
        }
    }
    return false;
}

/// synthdata.cpp:456
unsafe fn CountVowelPosition(mut plist: *mut PHONEME_LIST) -> i32 {
    let mut count: i32 = 0;
    'l1: loop {
        if ((*(*plist).ph).type_ as i32) == phVOWEL {
            count += 1;
        }
        if ((*plist).sourceix as i32) != 0 {
            break 'l1;
        }
        plist = plist.offset(-1);
    }
    return count;
}

/// synthdata.cpp:470
unsafe fn InterpretCondition(mut tr: *mut Translator, mut control: i32, mut plist: *mut PHONEME_LIST, mut p_prog: *mut u16, mut worddata: *mut WORD_PH_DATA) -> bool {
    let mut data: u32 = 0;
    let mut instn: i32 = 0;
    let mut instn2: i32 = 0;
    instn = ((*p_prog) as i32) & 0xfff;
    data = (instn & 0xff) as u32;
    instn2 = instn >> 8;
    if instn2 < 14 {
        let mut plist_this: *mut PHONEME_LIST = null_mut();
        plist_this = plist;
        let mut which: i32 = instn2 % 7;
        if which == 6 {
            p_prog = p_prog.offset(1);
            which = (*p_prog) as i32;
        }
        if which == 4 {
            if (*plist.offset(1)).sourceix != 0 {
                return false;
            }
        }
        if which == 5 {
            if (*plist.offset(0)).sourceix != 0 {
                return false;
            }
        }
        if which == 6 {
            if ((*plist.offset(1)).sourceix != 0) || ((*plist.offset(2)).sourceix != 0) {
                return false;
            }
        }
        let mut check_endtype: bool = false;
        match which {
            0 | 5 => {
                plist = plist.offset(-1);
                check_endtype = true;
            }
            1 => {}
            2 | 4 => {
                plist = plist.offset(1);
            }
            3 | 6 => {
                plist = plist.offset(2);
            }
            7 => {
                which = 1;
                'l2: loop {
                    if (*plist.offset(which as isize)).sourceix != 0 {
                        return false;
                    }
                    if ((*(*a0(&raw mut phoneme_tab).offset((*plist.offset(which as isize)).phcode as isize))).type_ as i32) == phVOWEL {
                        plist = plist.offset(which as isize);
                        break 'l2;
                    }
                    which += 1;
                }
            }
            8 => {
                if worddata.is_null() || ((*worddata).prev_vowel.ph).is_null() {
                    return false;
                }
                plist = &raw mut (*worddata).prev_vowel;
                check_endtype = true;
            }
            9 => {
                {
                    let mut ix: i32 = 1;
                    while ix <= 3 {
                        if (*plist.offset(ix as isize)).sourceix != 0 {
                            return false;
                        }
                        ix += 1;
                    }
                }
                plist = plist.offset(3);
            }
            10 => {
                if ((*plist.offset(0)).sourceix != 0) || ((*plist.offset(-1)).sourceix != 0) {
                    return false;
                }
                plist = plist.offset(-2);
                check_endtype = true;
            }
            _ => {}
        }
        if (which == 0) || (which == 5) {
            if ((*plist).phcode as i32) == 1 {
                plist = plist.offset(-1);
            }
        }
        if (control & 0x100) != 0 {
            (*plist).ph = *a0(&raw mut phoneme_tab).offset((*plist).phcode as isize);
        }
        let mut ph: *mut PHONEME_TAB = null_mut();
        ph = (*plist).ph;
        if instn2 < 7 {
            if ((*(*a0(&raw mut phoneme_tab).offset(data as isize))).mnemonic == (*ph).mnemonic) == true {
                return true;
            }
            if check_endtype && (((*ph).type_ as i32) == phVOWEL) {
                return data == ((*ph).end_type as u32);
            }
            return data == ((*ph).start_type as u32);
        }
        data = (instn & 0x1f) as u32;
        match instn & 0xe0 {
            CONDITION_IS_PHONEME_TYPE => {
                return ((*ph).type_ as u32) == data;
            }
            CONDITION_IS_PLACE_OF_ARTICULATION => {
                return (((*ph).phflags >> 16) & 0xf) == data;
            }
            CONDITION_IS_PHFLAG_SET => {
                return ((*ph).phflags & ((1 << (data as i32)) as u32)) != 0;
            }
            CONDITION_IS_OTHER => {
                's7: {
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
                    match data {
                        0 | 1 | 2 | 3 | 4 /* STRESS_IS_DIMINISHED STRESS_IS_UNSTRESSED STRESS_IS_NOT_STRESSED STRESS_IS_SECONDARY STRESS_IS_PRIMARY */ => break 'k8,
                        17 /* isBreak */ => break 'k9,
                        18 /* isWordStart */ => break 'k10,
                        19 /* isWordEnd */ => break 'k11,
                        9 /* isAfterStress */ => break 'k12,
                        10 /* isNotVowel */ => break 'k13,
                        11 /* isFinalVowel */ => break 'k14,
                        12 /* isVoiced */ => break 'k15,
                        13 /* isFirstVowel */ => break 'k16,
                        14 /* isSecondVowel */ => break 'k17,
                        16 /* isTranslationGiven */ => break 'k18,
                        _ => break 's7,
                    }
                    }
                    // 0 | 1 | 2 | 3 | 4 /* STRESS_IS_DIMINISHED STRESS_IS_UNSTRESSED STRESS_IS_NOT_STRESSED STRESS_IS_SECONDARY STRESS_IS_PRIMARY */
                    return StressCondition(tr, plist, data as i32, 0);
                    }
                    // 17 /* isBreak */
                    return (((*ph).type_ as i32) == phPAUSE) || ((((*plist_this).synthflags as i32) & SFLAG_NEXT_PAUSE) != 0);
                    }
                    // 18 /* isWordStart */
                    return ((*plist).sourceix as i32) != 0;
                    }
                    // 19 /* isWordEnd */
                    return ((*plist.offset(1)).sourceix != 0) || (((*(*plist.offset(1)).ph).type_ as i32) == phPAUSE);
                    }
                    // 9 /* isAfterStress */
                    if ((*plist).sourceix as i32) != 0 {
                        return false;
                    }
                    loop {
                        plist = plist.offset(-1);
                        if (((*plist).stresslevel as i32) & 0xf) >= 4 {
                            return true;
                        }
                        if !(((*plist).sourceix as i32) == 0) { break; }
                    }
                    break 's7;
                    }
                    // 10 /* isNotVowel */
                    return ((*ph).type_ as i32) != phVOWEL;
                    }
                    // 11 /* isFinalVowel */
                    loop {
                        plist = plist.offset(1);
                        if ((*plist).sourceix as i32) != 0 {
                            return true;
                        }
                        if ((*(*plist).ph).type_ as i32) == phVOWEL {
                            return false;
                        }
                    }
                    }
                    // 12 /* isVoiced */
                    return ((((*ph).type_ as i32) == phVOWEL) || (((*ph).type_ as i32) == phLIQUID)) || (((*ph).phflags & phVOICED) != 0);
                    }
                    // 13 /* isFirstVowel */
                    return CountVowelPosition(plist) == 1;
                    }
                    // 14 /* isSecondVowel */
                    return CountVowelPosition(plist) == 2;
                    }
                    // 16 /* isTranslationGiven */
                    return (((*plist).synthflags as i32) & SFLAG_DICTIONARY) != 0;
                }
            }
            _ => {}
        }
        return false;
    } else if instn2 == 0xf {
        match data {
            1 => {
                return (control & 1) != 0;
            }
            2 => {
                return (*voice).klattv[0] != 0;
            }
            _ => {}
        }
    }
    return false;
}

/// synthdata.cpp:667
unsafe fn SwitchOnVowelType(mut plist: *mut PHONEME_LIST, mut phdata: *mut PHONEME_DATA, mut p_prog: *mut *mut u16, mut instn_type: i32) {
    let mut voweltype: i32 = 0;
    if instn_type == 2 {
        (*phdata).pd_control |= pd_FORNEXTPH;
        voweltype = (*(*plist.offset(1)).ph).start_type as i32;
    } else {
        voweltype = (*(*plist.offset(-1)).ph).end_type as i32;
    }
    voweltype -= phonVOWELTYPES;
    if (voweltype >= 0) && (voweltype < 6) {
        let mut prog: *mut u16 = null_mut();
        let mut x: i8 = 0;
        prog = (*p_prog).offset((voweltype * 2) as isize);
        *(a0(&raw mut (*phdata).sound_addr)).offset(instn_type as isize) = (((((*prog.offset(1)) as i32) & 0xf) << 16) + ((*prog.offset(2)) as i32)) * 4;
        x = ((((*prog.offset(1)) as i32) >> 4) & 0xff) as i8;
        *(a0(&raw mut (*phdata).sound_param)).offset(instn_type as isize) = x as i32;
    }
    *p_prog = (*p_prog).offset(12);
}

/// synthdata.cpp:692
unsafe fn NumInstnWords(mut prog: *mut u16) -> i32 {
    let mut instn: i32 = 0;
    let mut instn2: i32 = 0;
    let mut instn_type: i32 = 0;
    let mut n: i32 = 0;
    let mut type2: i32 = 0;
    static mut n_words: [i8; 16] = [0, 1, 0, 0, 1, 1, 0, 1, 1, 2, 4, 0, 0, 0, 0, 0];
    instn = (*prog) as i32;
    instn_type = instn >> 12;
    if ({ let v_: i32 = (*a0(&raw mut n_words).offset(instn_type as isize)) as i32; n = v_; v_ }) > 0 {
        return n;
    }
    match instn_type {
        0 => {
            if ((instn & 0xf00) >> 8) == i_IPA_NAME {
                n = ((instn & 0xff) + 1) / 2;
                return n + 1;
            }
            return 1;
        }
        6 => {
            type2 = (instn & 0xf00) >> 9;
            if (type2 == 5) || (type2 == 6) {
                return 12;
            }
            return 1;
        }
        2 | 3 => {
            if (({ let v_: i32 = instn & 0x0f00; n = v_; v_ }) == 0x600) || (n == 0x0d00) {
                return 2;
            }
            return 1;
        }
        _ => {
            instn2 = (*prog.offset(2)) as i32;
            if (instn2 >> 12) == 0xf {
                return 4;
            }
            if instn2 == INSTN_CONTINUE {
                return 3;
            }
            return 2;
        }
    }
    0
}

/// synthdata.cpp:738
pub unsafe fn InterpretPhoneme(mut tr: *mut Translator, mut control: i32, mut plist: *mut PHONEME_LIST, mut phdata: *mut PHONEME_DATA, mut worddata: *mut WORD_PH_DATA) {
    let mut ph: *mut PHONEME_TAB = null_mut();
    let mut prog: *mut u16 = null_mut();
    let mut or_flag: i32 = 0;
    let mut truth: bool = false;
    let mut truth2: bool = false;
    let mut data: i32 = 0;
    let mut end_flag: i32 = 0;
    let mut ix: i32 = 0;
    let mut param_sc: i8 = 0;
    let mut n_return: i32 = 0;
    let mut return_addr: [*mut u16; 10] = [null_mut(); 10];
    ph = (*plist).ph;
    if (!worddata.is_null()) && ((*plist).sourceix != 0) {
        (*worddata).prev_vowel.ph = null_mut();
    }
    memset(phdata as *mut u8, 0, size_of::<PHONEME_DATA>() as u64);
    (*phdata).pd_param[i_SET_LENGTH as usize] = (*ph).std_length as i32;
    (*phdata).pd_param[i_LENGTH_MOD as usize] = (*ph).length_mod as i32;
    if ((*ph).program as i32) == 0 {
        return;
    }
    end_flag = 0;
    prog = phoneme_index.offset((*ph).program as isize);
    while end_flag != 1 {
        let mut instn: u16 = 0;
        let mut instn2: i32 = 0;
        instn = *prog;
        instn2 = ((instn as i32) >> 8) & 0xf;
        's3: { match (instn as i32) >> 12 {
            0 => {
                data = (instn as i32) & 0xff;
                if instn2 == 0 {
                    match data {
                        INSTN_RETURN => {
                            end_flag = 1;
                        }
                        INSTN_CONTINUE => {}
                        _ => {
                            InvalidInstn(ph, instn as i32);
                        }
                    }
                } else if instn2 == i_APPEND_IFNEXTVOWEL {
                    if ((*(*a0(&raw mut phoneme_tab).offset((*plist.offset(1)).phcode as isize))).type_ as i32) == phVOWEL {
                        (*phdata).pd_param[i_APPEND_PHONEME as usize] = data;
                    }
                } else if instn2 == i_ADD_LENGTH {
                    if (data & 0x80) != 0 {
                        data = -(0x100 - data);
                    }
                    (*phdata).pd_param[i_SET_LENGTH as usize] += data;
                } else if instn2 == i_IPA_NAME {
                    ix = 0;
                    while (ix < data) && (ix < 16) {
                        prog = prog.offset(1);
                        *(a0(&raw mut (*phdata).ipa_string)).offset(ix as isize) = (((*prog.offset(0)) as i32) >> 8) as i8;
                        *(a0(&raw mut (*phdata).ipa_string)).offset((ix + 1) as isize) = (((*prog.offset(0)) as i32) & 0xff) as i8;
                        ix += 2;
                    }
                    *(a0(&raw mut (*phdata).ipa_string)).offset(ix as isize) = 0;
                } else if instn2 < N_PHONEME_DATA_PARAM {
                    *(a0(&raw mut (*phdata).pd_param)).offset(instn2 as isize) = data;
                    if (instn2 == i_CHANGE_PHONEME) && ((control & 0x100) != 0) {
                        end_flag = 1;
                    }
                } else {
                    InvalidInstn(ph, instn as i32);
                }
            }
            1 => {
                if tr.is_null() {
                    break 's3;
                }
                if instn2 < 8 {
                    if StressCondition(tr, plist, instn2 & 7, 1) == true {
                        (*phdata).pd_param[i_CHANGE_PHONEME as usize] = (instn as i32) & 0xff;
                        end_flag = 1;
                    }
                }
            }
            2 | 3 => {
                or_flag = 0;
                truth = true;
                while ((instn as i32) & 0xe000) == 0x2000 {
                    truth2 = InterpretCondition(tr, control, plist, prog, worddata);
                    prog = prog.offset(NumInstnWords(prog) as isize);
                    if ((*prog) as i32) == i_NOT {
                        truth2 = ((truth2 as i32) ^ 1) != 0;
                        prog = prog.offset(1);
                    }
                    if or_flag != 0 {
                        truth = truth || truth2;
                    } else {
                        truth = truth && truth2;
                    }
                    or_flag = (instn as i32) & 0x1000;
                    instn = *prog;
                }
                if truth == false {
                    if ((instn as i32) & 0xf800) == i_JUMP_FALSE {
                        prog = prog.offset(((instn as i32) & 0xff) as isize);
                    } else {
                        prog = prog.offset(NumInstnWords(prog) as isize);
                        if (((*prog.offset(0)) as i32) & 0xfe00) == 0x6000 {
                            prog = prog.offset(1);
                        }
                    }
                }
                prog = prog.offset(-1);
            }
            6 => {
                match instn2 >> 1 {
                    0 => {
                        prog = prog.offset((((instn as i32) & 0xff) - 1) as isize);
                    }
                    4 => {}
                    5 => {
                        SwitchOnVowelType(plist, phdata, &raw mut prog, 2);
                    }
                    6 => {
                        SwitchOnVowelType(plist, phdata, &raw mut prog, 3);
                    }
                    _ => {}
                }
            }
            9 => {
                data = (((instn as i32) & 0xf) << 16) + ((*prog.offset(1)) as i32);
                prog = prog.offset(1);
                match instn2 {
                    1 => {
                        if n_return < N_RETURN {
                            *a0(&raw mut return_addr).offset(post(&raw mut n_return, 1) as isize) = prog;
                            prog = (phoneme_index.offset(data as isize)).offset(-1);
                        }
                    }
                    2 => {
                        (*phdata).pitch_env = data;
                    }
                    3 => {
                        (*phdata).amp_env = data;
                    }
                    _ => {}
                }
            }
            10 => {
                if instn2 == 1 {
                    ix = 0;
                } else {
                    ix = 2;
                }
                *(a0(&raw mut (*phdata).vowel_transition)).offset(ix as isize) = ((((*prog.offset(0)) as i32) & 0xff) << 16) + ((*prog.offset(1)) as i32);
                *(a0(&raw mut (*phdata).vowel_transition)).offset((ix + 1) as isize) = (((*prog.offset(2)) as i32) << 16) + ((*prog.offset(3)) as i32);
                prog = prog.offset(3);
            }
            11 | 12 | 13 | 14 | 15 => {
                instn2 = ((instn as i32) >> 12) - 11;
                *(a0(&raw mut (*phdata).sound_addr)).offset(instn2 as isize) = (((instn as i32) & 0xf) << 18) + (((*prog.offset(1)) as i32) << 2);
                param_sc = ({ let v_: i32 = ((instn as i32) >> 4) & 0xff; *(a0(&raw mut (*phdata).sound_param)).offset(instn2 as isize) = v_; v_ }) as i8;
                prog = prog.offset(1);
                if ((*prog.offset(1)) as i32) != INSTN_CONTINUE {
                    if instn2 < 2 {
                        end_flag = 1;
                        if (((*prog.offset(1)) as i32) >> 12) == 0xf {
                            end_flag = 2;
                        }
                    } else if instn2 == pd_ADDWAV {
                        end_flag -= 1;
                    }
                    if (instn2 == pd_VWLSTART) || (instn2 == pd_VWLEND) {
                        *(a0(&raw mut (*phdata).sound_param)).offset(instn2 as isize) = param_sc as i32;
                    }
                }
            }
            _ => {
                InvalidInstn(ph, instn as i32);
            }
        } }
        if (end_flag == 1) && (n_return > 0) {
            end_flag = 0;
            prog = *a0(&raw mut return_addr).offset(pre(&raw mut n_return, -1) as isize);
        }
        prog = prog.offset(1);
    }
    if (!worddata.is_null()) && (((*plist).type_ as i32) == phVOWEL) {
        memcpy((&raw mut (*worddata).prev_vowel) as *mut u8, plist.offset(0) as *mut u8, size_of::<PHONEME_LIST>() as u64);
    }
    (*plist).std_length = (*phdata).pd_param[i_SET_LENGTH as usize] as u8;
    if (*phdata).sound_addr[0] != 0 {
        (*plist).phontab_addr = (*phdata).sound_addr[0] as u32;
        (*plist).sound_param = (*phdata).sound_param[0];
    } else {
        (*plist).phontab_addr = (*phdata).sound_addr[1] as u32;
        (*plist).sound_param = (*phdata).sound_param[1];
    }
}

/// synthdata.cpp:975
pub unsafe fn InterpretPhoneme2(mut phcode: i32, mut phdata: *mut PHONEME_DATA) {
    let mut ix: i32 = 0;
    let mut plist: [PHONEME_LIST; 4] = [zeroed(); 4];
    memset(a0(&raw mut plist) as *mut u8, 0, size_of::<[PHONEME_LIST; 4]>() as u64);
    ix = 0;
    while ix < 4 {
        (*a0(&raw mut plist).offset(ix as isize)).phcode = phonPAUSE as u8;
        (*a0(&raw mut plist).offset(ix as isize)).ph = phoneme_tab[phonPAUSE as usize];
        ix += 1;
    }
    plist[1].phcode = phcode as u8;
    plist[1].ph = *a0(&raw mut phoneme_tab).offset(phcode as isize);
    plist[2].sourceix = 1;
    InterpretPhoneme(null_mut(), 0, a0(&raw mut plist).offset(1), phdata, null_mut());
}
