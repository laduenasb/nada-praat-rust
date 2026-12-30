// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/voices.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2015 by Jonathan Duddington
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
#[allow(unused_imports)] use super::synthdata::*;
#[allow(unused_imports)] use super::synthesize::*;
#[allow(unused_imports)] use super::tr_languages::*;
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::wavegen::*;

const N_VOICES_LIST: i32 = 350;
const N_VOICE_VARIANTS: i32 = 12;
const DEFAULT_LANGUAGE_PRIORITY: i32 = 5;
const AGE_OLD: i32 = 60;
static mut genders: [MNEM_TAB; 3] = [MNEM_TAB { mnem: c!("male"), value: ENGENDER_MALE }, MNEM_TAB { mnem: c!("female"), value: ENGENDER_FEMALE }, MNEM_TAB { mnem: null_mut(), value: ENGENDER_MALE }];
pub static mut tone_points: [i32; 12] = [600, 170, 1200, 135, 2000, 110, 3000, 110, (-1), 0, 0, 0];
static mut formant_rate_22050: [i32; 9] = [240, 170, 170, 170, 170, 170, 170, 170, 170];
pub static mut formant_rate: [i32; 9] = [0; 9];
pub static mut n_voices_list: i32 = 0;
pub static mut voices_list: [*mut espeak_VOICE; 350] = [null_mut(); 350];
static mut current_voice_selected: espeak_VOICE = zeroed();
static mut variants_either: [i8; 12] = [1, 2, 12, 3, 13, 4, 14, 5, 11, 0, 0, 0];
static mut variants_male: [i8; 12] = [1, 2, 3, 4, 5, 6, 0, 0, 0, 0, 0, 0];
static mut variants_female: [i8; 12] = [11, 12, 13, 14, 0, 0, 0, 0, 0, 0, 0, 0];
static mut variant_lists: [*mut i8; 3] = [a0(&raw mut variants_either), a0(&raw mut variants_male), a0(&raw mut variants_female)];
static mut voicedata: voice_t = zeroed();
pub static mut voice: *mut voice_t = &raw mut voicedata;

/// voices.cpp:88
unsafe fn fgets_strip(mut buf: *mut i8, mut size: i32, mut f_in: *mut structFileInMemory) -> *mut i8 {
    let mut len: i32 = 0;
    let mut p: *mut i8 = null_mut();
    if (FileInMemory_fgets(buf, size, f_in)).is_null() {
        return null_mut();
    }
    if ((*buf.offset(0)) as i32) == (b'#' as i32) {
        *buf.offset(0) = 0;
        return buf;
    }
    len = strlen(buf) as i32;
    while (pre(&raw mut len, -1) > 0) && (isspace((*buf.offset(len as isize)) as i32) != 0) {
        *buf.offset(len as isize) = 0;
    }
    if !({ let v_: *mut i8 = strstr(buf, c!("//")); p = v_; v_ }).is_null() {
        *p = 0;
    }
    return buf;
}

/// voices.cpp:112
unsafe fn SetToneAdjust(mut voicet: *mut voice_t, mut tone_pts: *mut i32) {
    let mut ix: i32 = 0;
    let mut pt: i32 = 0;
    let mut y: i32 = 0;
    let mut freq1: i32 = 0;
    let mut height1: i32 = *tone_pts.offset(1);
    pt = 0;
    while pt < 12 {
        if (*tone_pts.offset(pt as isize)) == (-1) {
            *tone_pts.offset(pt as isize) = N_TONE_ADJUST * 8;
            if pt > 0 {
                *tone_pts.offset((pt + 1) as isize) = *tone_pts.offset((pt - 1) as isize);
            }
        }
        let mut freq2: i32 = 0;
        let mut height2: i32 = 0;
        freq2 = (*tone_pts.offset(pt as isize)) / 8;
        height2 = *tone_pts.offset((pt + 1) as isize);
        if (freq2 - freq1) > 0 {
            ix = freq1;
            while ix < freq2 {
                y = height1 + (((ix - freq1) * (height2 - height1)) / (freq2 - freq1));
                if y > 255 {
                    y = 255;
                }
                *(a0(&raw mut (*voicet).tone_adjust)).offset(ix as isize) = y as u8;
                ix += 1;
            }
        }
        freq1 = freq2;
        height1 = height2;
        pt += 2;
    }
}

/// voices.cpp:144
pub unsafe fn ReadTonePoints(mut string: *mut i8, mut tone_pts: *mut i32) {
    let mut ix: i32 = 0;
    ix = 0;
    while ix < 12 {
        *tone_pts.offset(ix as isize) = -1;
        ix += 1;
    }
    sscanf(string, c!("%d %d %d %d %d %d %d %d %d %d"), &[arg_(tone_pts.offset(0)), arg_(tone_pts.offset(1)), arg_(tone_pts.offset(2)), arg_(tone_pts.offset(3)), arg_(tone_pts.offset(4)), arg_(tone_pts.offset(5)), arg_(tone_pts.offset(6)), arg_(tone_pts.offset(7)), arg_(tone_pts.offset(8)), arg_(tone_pts.offset(9))]);
}

/// voices.cpp:158
pub unsafe fn ReadVoiceFile(mut f_in: *mut structFileInMemory, mut fname: *mut i8, mut is_language_file: i32) -> *mut espeak_VOICE {
    let mut linebuf: [i8; 120] = [0; 120];
    let mut vname: [i8; 80] = [0; 80];
    let mut vgender: [i8; 80] = [0; 80];
    let mut vlanguage: [i8; 80] = [0; 80];
    let mut languages: [i8; 300] = [0; 300];
    let mut len: u32 = 0;
    let mut langix: i32 = 0;
    let mut n_languages: i32 = 0;
    let mut p: *mut i8 = null_mut();
    let mut voice_data: *mut espeak_VOICE = null_mut();
    let mut priority: i32 = 0;
    let mut age: i32 = 0;
    let mut n_variants: i32 = 4;
    let mut gender: i32 = 0;
    vname[0] = 0;
    vgender[0] = 0;
    age = 0;
    'l1: while !(fgets_strip(a0(&raw mut linebuf), (size_of::<[i8; 120]>() as u64) as i32, f_in)).is_null() {
        p = a0(&raw mut linebuf);
        while (((*p) as i32) != 0) && (iswspace_portable((*p) as u16) == 0) {
            p = p.offset(1);
        }
        *post(&raw mut p, 1) = 0;
        if (linebuf[0] as i32) == 0 {
            continue 'l1;
        }
        match LookupMnem(a0(&raw mut keyword_tab), a0(&raw mut linebuf)) {
            V_NAME => {
                while isspace((*p) as i32) != 0 {
                    p = p.offset(1);
                }
                strncpy0(a0(&raw mut vname), p, (size_of::<[i8; 80]>() as u64) as i32);
            }
            V_LANGUAGE => {
                priority = DEFAULT_LANGUAGE_PRIORITY;
                vlanguage[0] = 0;
                sscanf(p, c!("%s %d"), &[arg_(a0(&raw mut vlanguage)), arg_(&raw mut priority)]);
                len = (strlen(a0(&raw mut vlanguage))).wrapping_add(2) as u32;
                if (len as u64) < ((size_of::<[i8; 300]>() as u64).wrapping_sub(langix as u64)).wrapping_sub(1) {
                    *a0(&raw mut languages).offset(langix as isize) = priority as i8;
                    strcpy(a0(&raw mut languages).offset((langix + 1) as isize), a0(&raw mut vlanguage));
                    langix = (langix as u32).wrapping_add(len) as i32;
                    n_languages += 1;
                }
            }
            V_GENDER => {
                sscanf(p, c!("%s %d"), &[arg_(a0(&raw mut vgender)), arg_(&raw mut age)]);
                if is_language_file != 0 {
                    fprintf(null_mut(), b"Error (%s): gender attribute specified on a language file\x0a\0".as_ptr() as *mut i8, &[arg_(fname)]);
                }
            }
            V_VARIANTS => {
                sscanf(p, c!("%d"), &[arg_(&raw mut n_variants)]);
            }
            _ => {}
        }
    }
    *a0(&raw mut languages).offset(post(&raw mut langix, 1) as isize) = 0;
    gender = LookupMnem(a0(&raw mut genders), a0(&raw mut vgender));
    if n_languages == 0 {
        return null_mut();
    }
    p = calloc(((((size_of::<espeak_VOICE>() as u64).wrapping_add(langix as u64)).wrapping_add(strlen(fname))).wrapping_add(strlen(a0(&raw mut vname)))).wrapping_add(3), 1) as *mut i8;
    voice_data = p as *mut espeak_VOICE;
    p = p.offset((size_of::<espeak_VOICE>() as u64) as isize);
    memcpy(p as *mut u8, a0(&raw mut languages) as *mut u8, langix as u64);
    (*voice_data).languages = p;
    strcpy(p.offset(langix as isize), fname);
    (*voice_data).identifier = p.offset(langix as isize);
    (*voice_data).name = p.offset(langix as isize);
    if (vname[0] as i32) != 0 {
        langix = (langix as u64).wrapping_add((strlen(fname)).wrapping_add(1)) as i32;
        strcpy(p.offset(langix as isize), a0(&raw mut vname));
        (*voice_data).name = p.offset(langix as isize);
    }
    (*voice_data).age = age as u8;
    (*voice_data).gender = gender as u8;
    (*voice_data).variant = 0;
    (*voice_data).xx1 = n_variants as u8;
    return voice_data;
}

/// voices.cpp:251
pub unsafe fn VoiceReset(mut tone_only: i32) {
    let mut pk: i32 = 0;
    static mut default_heights: [u8; 9] = [130, 128, 120, 116, 100, 100, 128, 128, 128];
    static mut default_widths: [u8; 9] = [140, 128, 128, 160, 171, 171, 128, 128, 128];
    static mut breath_widths: [i32; 9] = [0, 200, 200, 400, 400, 400, 600, 600, 600];
    (*voice).pitch_base = 0x47000;
    (*voice).pitch_range = 4104;
    (*voice).formant_factor = 256;
    (*voice).speed_percent = 100;
    (*voice).echo_delay = 0;
    (*voice).echo_amp = 0;
    (*voice).flutter = 64;
    (*voice).n_harmonic_peaks = 5;
    (*voice).peak_shape = 0;
    (*voice).voicing = 64;
    (*voice).consonant_amp = 90;
    (*voice).consonant_ampv = 100;
    (*voice).samplerate = samplerate;
    memset(a0(&raw mut (*voice).klattv) as *mut u8, 0, size_of::<[i32; 8]>() as u64);
    speed.fast_settings = espeakRATE_MAXIMUM;
    (*voice).roughness = 2;
    InitBreath();
    pk = 0;
    while pk < N_PEAKS {
        *(a0(&raw mut (*voice).freq)).offset(pk as isize) = 256;
        *(a0(&raw mut (*voice).freq2)).offset(pk as isize) = *(a0(&raw mut (*voice).freq)).offset(pk as isize);
        *(a0(&raw mut (*voice).height)).offset(pk as isize) = (((*a0(&raw mut default_heights).offset(pk as isize)) as i32) * 2) as i16;
        *(a0(&raw mut (*voice).height2)).offset(pk as isize) = *(a0(&raw mut (*voice).height)).offset(pk as isize);
        *(a0(&raw mut (*voice).width)).offset(pk as isize) = (((*a0(&raw mut default_widths).offset(pk as isize)) as i32) * 2) as i16;
        *(a0(&raw mut (*voice).breath)).offset(pk as isize) = 0;
        *(a0(&raw mut (*voice).breathw)).offset(pk as isize) = *a0(&raw mut breath_widths).offset(pk as isize);
        *(a0(&raw mut (*voice).freqadd)).offset(pk as isize) = 0;
        *a0(&raw mut formant_rate).offset(pk as isize) = ((*a0(&raw mut formant_rate_22050).offset(pk as isize)) * 22050) / samplerate;
        pk += 1;
    }
    SetToneAdjust(voice, a0(&raw mut tone_points));
    (*voice).speedf1 = 256;
    (*voice).speedf2 = 238;
    (*voice).speedf3 = 232;
    if tone_only == 0 {
        n_replace_phonemes = 0;
    }
    (*voice).width[0] = ((((*voice).width[0] as i32) * 105) / 100) as i16;
}

/// voices.cpp:319
unsafe fn VoiceFormant(mut p: *mut i8) {
    let mut ix: i32 = 0;
    let mut formant: i32 = 0;
    let mut freq: i32 = 100;
    let mut height: i32 = 100;
    let mut width: i32 = 100;
    let mut freqadd: i32 = 0;
    ix = sscanf(p, c!("%d %d %d %d %d"), &[arg_(&raw mut formant), arg_(&raw mut freq), arg_(&raw mut height), arg_(&raw mut width), arg_(&raw mut freqadd)]);
    if ix < 2 {
        return;
    }
    if (formant < 0) || (formant > 8) {
        return;
    }
    if freq >= 0 {
        *(a0(&raw mut (*voice).freq)).offset(formant as isize) = d2i32((freq as f64) * 2.56001) as i16;
        *(a0(&raw mut (*voice).freq2)).offset(formant as isize) = *(a0(&raw mut (*voice).freq)).offset(formant as isize);
    }
    if height >= 0 {
        *(a0(&raw mut (*voice).height)).offset(formant as isize) = d2i32((height as f64) * 2.56001) as i16;
        *(a0(&raw mut (*voice).height2)).offset(formant as isize) = *(a0(&raw mut (*voice).height)).offset(formant as isize);
    }
    if width >= 0 {
        *(a0(&raw mut (*voice).width)).offset(formant as isize) = d2i32((width as f64) * 2.56001) as i16;
    }
    *(a0(&raw mut (*voice).freqadd)).offset(formant as isize) = freqadd as i16;
    if formant == 0 {
        (*voice).width[0] = ((((*voice).width[0] as i32) * 105) / 100) as i16;
    }
}

/// voices.cpp:353
unsafe fn PhonemeReplacement(mut p: *mut i8) {
    let mut n: i32 = 0;
    let mut phon: i32 = 0;
    let mut flags: i32 = 0;
    let mut phon_string1: [i8; 12] = [0; 12];
    let mut phon_string2: [i8; 12] = [0; 12];
    strcpy(a0(&raw mut phon_string2), c!("NULL"));
    n = sscanf(p, c!("%d %s %s"), &[arg_(&raw mut flags), arg_(a0(&raw mut phon_string1)), arg_(a0(&raw mut phon_string2))]);
    if (n < 2) || (n_replace_phonemes >= N_REPLACE_PHONEMES) {
        return;
    }
    if ({ let v_: i32 = LookupPhonemeString(a0(&raw mut phon_string1)); phon = v_; v_ }) == 0 {
        return;
    }
    (*a0(&raw mut replace_phonemes).offset(n_replace_phonemes as isize)).old_ph = phon as u8;
    (*a0(&raw mut replace_phonemes).offset(n_replace_phonemes as isize)).new_ph = LookupPhonemeString(a0(&raw mut phon_string2)) as u8;
    (*a0(&raw mut replace_phonemes).offset(post(&raw mut n_replace_phonemes, 1) as isize)).type_ = flags as i8;
}

/// voices.cpp:374
pub unsafe fn Read8Numbers(mut data_in: *mut i8, mut data: *mut i32) -> i32 {
    memset(data as *mut u8, 0, (8 as u64).wrapping_mul(size_of::<i32>() as u64));
    return sscanf(data_in, c!("%d %d %d %d %d %d %d %d"), &[arg_(data.offset(0)), arg_(data.offset(1)), arg_(data.offset(2)), arg_(data.offset(3)), arg_(data.offset(4)), arg_(data.offset(5)), arg_(data.offset(6)), arg_(data.offset(7))]);
}

/// voices.cpp:382
pub unsafe fn ReadNumbers(mut p: *mut i8, mut flags: *mut i32, mut maxValue: i32, mut keyword_table: *mut MNEM_TAB, mut key: i32) {
    while ((*p) as i32) != 0 {
        while isspace((*p) as i32) != 0 {
            p = p.offset(1);
        }
        let mut n: i32 = 0;
        if ({ let v_: i32 = atoi(p); n = v_; v_ }) > 0 {
            p = p.offset(1);
            if n < maxValue {
                *flags |= 1 << (n);
            } else {
                fprintf(null_mut(), b"%s: Bad option number %d\x0a\0".as_ptr() as *mut i8, &[arg_(LookupMnemName(keyword_table, key)), V::I(n as i64)]);
            }
        }
        while isalnum((*p) as i32) != 0 {
            p = p.offset(1);
        }
    }
}

/// voices.cpp:402
pub unsafe fn LoadVoice(mut vname: *mut i8, mut control: i32) -> *mut voice_t {
    let mut f_voice: *mut structFileInMemory = null_mut();
    let mut p: *mut i8 = null_mut();
    let mut key: i32 = 0;
    let mut ix: i32 = 0;
    let mut value: i32 = 0;
    let mut langix: i32 = 0;
    let mut tone_only: i32 = control & 2;
    let mut language_set: bool = false;
    let mut phonemes_set: bool = false;
    let mut voicename: [i8; 40] = [0; 40];
    let mut language_name: [i8; 40] = [0; 40];
    let mut translator_name: [i8; 40] = [0; 40];
    let mut new_dictionary: [i8; 40] = [0; 40];
    let mut phonemes_name: [i8; 40] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let mut language_type: *mut i8 = null_mut();
    let mut buf: [i8; 260] = [0; 260];
    let mut pitch1: i32 = 0;
    let mut pitch2: i32 = 0;
    static mut voice_identifier: [i8; 40] = [0; 40];
    static mut voice_name: [i8; 40] = [0; 40];
    static mut voice_languages: [i8; 100] = [0; 100];
    if tone_only == 0 {
    }
    if (vname.is_null() || (((*vname.offset(0)) as i32) == 0)) && ((control & 8) == 0) {
        return null_mut();
    }
    strncpy0(a0(&raw mut voicename), vname, (size_of::<[i8; 40]>() as u64) as i32);
    if (control & 0x10) != 0 {
        strcpy(a0(&raw mut buf), vname);
        if GetFileLength(a0(&raw mut buf)) <= 0 {
            return null_mut();
        }
    } else {
        if ((voicename[0] as i32) == 0) && ((control & 8) == 0) {
            strcpy(a0(&raw mut voicename), c!("en"));
        }
        let mut path_voices: [i8; 242] = [0; 242];
        sprintf(a0(&raw mut path_voices), c!("%s%cvoices%c"), &[arg_(a0(&raw mut path_home)), V::I(PATHSEP as i64), V::I(PATHSEP as i64)]);
        sprintf(a0(&raw mut buf), c!("%s%s"), &[arg_(a0(&raw mut path_voices)), arg_(a0(&raw mut voicename))]);
        if GetFileLength(a0(&raw mut buf)) <= 0 {
            sprintf(a0(&raw mut path_voices), c!("%s%clang%c"), &[arg_(a0(&raw mut path_home)), V::I(PATHSEP as i64), V::I(PATHSEP as i64)]);
            sprintf(a0(&raw mut buf), c!("%s%s"), &[arg_(a0(&raw mut path_voices)), arg_(a0(&raw mut voicename))]);
        }
    }
    f_voice = FileInMemorySet_fopen(theEspeakPraatFileInMemorySet(), a0(&raw mut buf), c!("r"));
    if (control & 8) == 0 {
        language_type = c!("en");
    } else {
        language_type = c!("");
    }
    if f_voice.is_null() {
        if (control & 3) != 0 {
            return null_mut();
        }
        if SelectPhonemeTableName(a0(&raw mut voicename)) >= 0 {
            language_type = a0(&raw mut voicename);
        }
    }
    if (tone_only == 0) && (!translator.is_null()) {
        DeleteTranslator(translator);
        translator = null_mut();
    }
    strcpy(a0(&raw mut translator_name), language_type);
    strcpy(a0(&raw mut new_dictionary), language_type);
    if tone_only == 0 {
        voice = &raw mut voicedata;
        strncpy0(a0(&raw mut voice_identifier), vname, (size_of::<[i8; 40]>() as u64) as i32);
        voice_name[0] = 0;
        voice_languages[0] = 0;
        current_voice_selected.identifier = a0(&raw mut voice_identifier);
        current_voice_selected.name = a0(&raw mut voice_name);
        current_voice_selected.languages = a0(&raw mut voice_languages);
    } else {
        if !({ let v_: *mut i8 = strchr(a0(&raw mut voice_identifier), b'+' as i32); p = v_; v_ }).is_null() {
            *p = 0;
        }
        sprintf(a0(&raw mut buf), c!("+%s"), &[arg_(vname.offset(3))]);
        strcat(a0(&raw mut voice_identifier), a0(&raw mut buf));
    }
    VoiceReset(tone_only);
    'l1: while (!f_voice.is_null()) && (!(fgets_strip(a0(&raw mut buf), (size_of::<[i8; 260]>() as u64) as i32, f_voice)).is_null()) {
        p = a0(&raw mut buf);
        while (((*p) as i32) != 0) && (isspace((*p) as i32) == 0) {
            p = p.offset(1);
        }
        *post(&raw mut p, 1) = 0;
        if (buf[0] as i32) == 0 {
            continue 'l1;
        }
        key = LookupMnem(a0(&raw mut langopts_tab), a0(&raw mut buf));
        if key != 0 {
            LoadLanguageOptions(translator, key, p);
        } else {
            key = LookupMnem(a0(&raw mut keyword_tab), a0(&raw mut buf));
            's4: { match key {
                V_LANGUAGE => {
                    let mut len: u32 = 0;
                    let mut priority: i32 = 0;
                    if tone_only != 0 {
                        break 's4;
                    }
                    priority = DEFAULT_LANGUAGE_PRIORITY;
                    language_name[0] = 0;
                    sscanf(p, c!("%s %d"), &[arg_(a0(&raw mut language_name)), arg_(&raw mut priority)]);
                    if strcmp(a0(&raw mut language_name), c!("variant")) == 0 {
                        break 's4;
                    }
                    len = (strlen(a0(&raw mut language_name))).wrapping_add(2) as u32;
                    if (len as u64) < ((size_of::<[i8; 100]>() as u64).wrapping_sub(langix as u64)).wrapping_sub(1) {
                        *a0(&raw mut voice_languages).offset(langix as isize) = priority as i8;
                        strcpy(a0(&raw mut voice_languages).offset((langix + 1) as isize), a0(&raw mut language_name));
                        langix = (langix as u32).wrapping_add(len) as i32;
                    }
                    if language_set == false {
                        language_type = strtok(a0(&raw mut language_name), c!("-"));
                        language_set = true;
                        strcpy(a0(&raw mut translator_name), language_type);
                        strcpy(a0(&raw mut new_dictionary), language_type);
                        strcpy(a0(&raw mut phonemes_name), language_type);
                        SelectPhonemeTableName(a0(&raw mut phonemes_name));
                        translator = SelectTranslator(a0(&raw mut translator_name));
                        strncpy0(a0(&raw mut (*voice).language_name), a0(&raw mut language_name), (size_of::<[i8; 20]>() as u64) as i32);
                    }
                }
                V_NAME => {
                    if tone_only == 0 {
                        while isspace((*p) as i32) != 0 {
                            p = p.offset(1);
                        }
                        strncpy0(a0(&raw mut voice_name), p, (size_of::<[i8; 40]>() as u64) as i32);
                    }
                }
                V_GENDER => {
                    let mut age: i32 = 0;
                    let mut vgender: [i8; 80] = [0; 80];
                    sscanf(p, c!("%s %d"), &[arg_(a0(&raw mut vgender)), arg_(&raw mut age)]);
                    current_voice_selected.gender = LookupMnem(a0(&raw mut genders), a0(&raw mut vgender)) as u8;
                    current_voice_selected.age = age as u8;
                }
                V_DICTIONARY => {
                    sscanf(p, c!("%s"), &[arg_(a0(&raw mut new_dictionary))]);
                }
                V_PHONEMES => {
                    sscanf(p, c!("%s"), &[arg_(a0(&raw mut phonemes_name))]);
                }
                V_FORMANT => {
                    VoiceFormant(p);
                }
                V_PITCH => {
                    if sscanf(p, c!("%d %d"), &[arg_(&raw mut pitch1), arg_(&raw mut pitch2)]) == 2 {
                        (*voice).pitch_base = (pitch1 - 9) << 12;
                        (*voice).pitch_range = (pitch2 - pitch1) * 108;
                        let mut factor: f64 = ((pitch1 - 82) as f64) / 82.0;
                        (*voice).formant_factor = d2i32((1.0 + (factor / 4.0)) * 256.0);
                    }
                }
                V_REPLACE => {
                    if phonemes_set == false {
                        SelectPhonemeTableName(a0(&raw mut phonemes_name));
                        phonemes_set = true;
                    }
                    PhonemeReplacement(p);
                }
                V_ECHO => {
                    value = 0;
                    (*voice).echo_amp = 0;
                    sscanf(p, c!("%d %d"), &[arg_(&raw mut (*voice).echo_delay), arg_(&raw mut (*voice).echo_amp)]);
                }
                V_FLUTTER => {
                    if sscanf(p, c!("%d"), &[arg_(&raw mut value)]) == 1 {
                        (*voice).flutter = value * 32;
                    }
                }
                V_ROUGHNESS => {
                    if sscanf(p, c!("%d"), &[arg_(&raw mut value)]) == 1 {
                        (*voice).roughness = value;
                    }
                }
                V_CLARITY => {
                    if sscanf(p, c!("%d"), &[arg_(&raw mut value)]) == 1 {
                        if value > 4 {
                            (*voice).peak_shape = 1;
                            value = 4;
                        }
                        (*voice).n_harmonic_peaks = 1 + value;
                    }
                }
                V_TONE => {
                    let mut tone_data: [i32; 12] = [0; 12];
                    ReadTonePoints(p, a0(&raw mut tone_data));
                    SetToneAdjust(voice, a0(&raw mut tone_data));
                }
                V_VOICING => {
                    if sscanf(p, c!("%d"), &[arg_(&raw mut value)]) == 1 {
                        (*voice).voicing = (value * 64) / 100;
                    }
                }
                V_BREATH => {
                    (*voice).breath[0] = Read8Numbers(p, (a0(&raw mut (*voice).breath)).offset(1));
                    ix = 1;
                    while ix < 8 {
                        if (ix % 2) != 0 {
                            *(a0(&raw mut (*voice).breath)).offset(ix as isize) = -(*(a0(&raw mut (*voice).breath)).offset(ix as isize));
                        }
                        ix += 1;
                    }
                }
                V_BREATHW => {
                    (*voice).breathw[0] = Read8Numbers(p, (a0(&raw mut (*voice).breathw)).offset(1));
                }
                V_CONSONANTS => {
                    value = sscanf(p, c!("%d %d"), &[arg_(&raw mut (*voice).consonant_amp), arg_(&raw mut (*voice).consonant_ampv)]);
                }
                V_SPEED => {
                    sscanf(p, c!("%d"), &[arg_(&raw mut (*voice).speed_percent)]);
                    SetSpeed(3);
                }
                V_KLATT => {
                    (*voice).klattv[0] = 1;
                    Read8Numbers(p, a0(&raw mut (*voice).klattv));
                    (*voice).klattv[KLATT_Kopen as usize] -= 40;
                }
                V_FAST => {
                    sscanf(p, c!("%d"), &[arg_(&raw mut speed.fast_settings)]);
                    SetSpeed(3);
                }
                V_MAINTAINER | V_STATUS => {}
                _ => {
                    fprintf(null_mut(), b"Bad voice attribute: %s\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut buf))]);
                }
            } }
        }
    }
    if !f_voice.is_null() {
        FileInMemory_fclose(f_voice);
    }
    if translator.is_null() && (tone_only == 0) {
        translator = SelectTranslator(a0(&raw mut translator_name));
    }
    if tone_only == 0 {
        if !((control & 8) == 0) {
            ix = 0;
        } else if ({ let v_: i32 = SelectPhonemeTableName(a0(&raw mut phonemes_name)); ix = v_; v_ }) < 0 {
            fprintf(null_mut(), b"Unknown phoneme table: '%s'\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut phonemes_name))]);
            ix = 0;
        }
        (*voice).phoneme_tab_ix = ix;
        (*translator).phoneme_tab_ix = ix;
        if (control & 8) == 0 {
            LoadDictionary(translator, a0(&raw mut new_dictionary), control & 4);
            if (dictionary_name[0] as i32) == 0 {
                DeleteTranslator(translator);
                return null_mut();
            }
        }
        *a0(&raw mut voice_languages).offset(langix as isize) = 0;
    }
    return voice;
}

/// voices.cpp:755
unsafe fn ExtractVoiceVariantName(mut vname: *mut i8, mut variant_num: i32, mut add_dir: i32) -> *mut i8 {
    static mut variant_name: [i8; 40] = [0; 40];
    let mut variant_prefix: [i8; 5] = [0; 5];
    variant_name[0] = 0;
    sprintf(a0(&raw mut variant_prefix), c!("!v%c"), &[V::I(PATHSEP as i64)]);
    if add_dir == 0 {
        variant_prefix[0] = 0;
    }
    if !vname.is_null() {
        let mut p: *mut i8 = null_mut();
        if !({ let v_: *mut i8 = strchr(vname, b'+' as i32); p = v_; v_ }).is_null() {
            variant_num = 0;
            *post(&raw mut p, 1) = 0;
            if IsDigit09((*p) as u32) != 0 {
                variant_num = atoi(p);
            } else {
                sprintf(a0(&raw mut variant_name), c!("%s%s"), &[arg_(a0(&raw mut variant_prefix)), arg_(p)]);
            }
        }
    }
    if variant_num > 0 {
        if variant_num < 10 {
            sprintf(a0(&raw mut variant_name), c!("%sm%d"), &[arg_(a0(&raw mut variant_prefix)), V::I(variant_num as i64)]);
        } else {
            sprintf(a0(&raw mut variant_name), c!("%sf%d"), &[arg_(a0(&raw mut variant_prefix)), V::I((variant_num - 10) as i64)]);
        }
    }
    return a0(&raw mut variant_name);
}

/// voices.cpp:794
pub unsafe fn LoadVoiceVariant(mut vname: *mut i8, mut variant_num: i32) -> *mut voice_t {
    let mut v: *mut voice_t = null_mut();
    let mut variant_name: *mut i8 = null_mut();
    let mut buf: [i8; 60] = [0; 60];
    strncpy0(a0(&raw mut buf), vname, (size_of::<[i8; 60]>() as u64) as i32);
    variant_name = ExtractVoiceVariantName(a0(&raw mut buf), variant_num, 1);
    if ({ let v_: *mut voice_t = LoadVoice(a0(&raw mut buf), 0); v = v_; v_ }).is_null() {
        return null_mut();
    }
    if ((*variant_name.offset(0)) as i32) != 0 {
        v = LoadVoice(variant_name, 2);
    }
    return v;
}

/// voices.cpp:814
unsafe fn VoiceNameSorter(mut p1: *mut u8, mut p2: *mut u8) -> i32 {
    let mut ix: i32 = 0;
    let mut v1: *mut espeak_VOICE = *(p1 as *mut *mut espeak_VOICE);
    let mut v2: *mut espeak_VOICE = *(p2 as *mut *mut espeak_VOICE);
    if ({ let v_: i32 = strcmp(((*v1).languages).offset(1), ((*v2).languages).offset(1)); ix = v_; v_ }) != 0 {
        return ix;
    }
    if ({ let v_: i32 = ((*((*v1).languages).offset(0)) as i32) - ((*((*v2).languages).offset(0)) as i32); ix = v_; v_ }) != 0 {
        return ix;
    }
    return strcmp((*v1).name, (*v2).name);
}

/// voices.cpp:827
unsafe fn VoiceScoreSorter(mut p1: *mut u8, mut p2: *mut u8) -> i32 {
    let mut ix: i32 = 0;
    let mut v1: *mut espeak_VOICE = *(p1 as *mut *mut espeak_VOICE);
    let mut v2: *mut espeak_VOICE = *(p2 as *mut *mut espeak_VOICE);
    if ({ let v_: i32 = (*v2).score - (*v1).score; ix = v_; v_ }) != 0 {
        return ix;
    }
    return strcmp((*v1).name, (*v2).name);
}

/// voices.cpp:838
unsafe fn ScoreVoice(mut voice_spec: *mut espeak_VOICE, mut spec_language: *mut i8, mut spec_n_parts: i32, mut spec_lang_len: i32, mut voicet: *mut espeak_VOICE) -> i32 {
    let mut p: *mut i8 = null_mut();
    let mut score: i32 = 0;
    let mut x: i32 = 0;
    p = (*voicet).languages;
    if spec_n_parts < 0 {
        if memcmp((*voicet).identifier as *mut u8, spec_language as *mut u8, spec_lang_len as u64) == 0 {
            return 100;
        }
        return 0;
    }
    if spec_n_parts == 0 {
        score = 100;
    } else {
        if (((*p) as i32) == 0) && (strcmp(spec_language, c!("variants")) == 0) {
            score = 100;
        }
        'l1: while ((*p) as i32) != 0 {
            let mut language_priority: i32 = (*post(&raw mut p, 1)) as i32;
            let mut n_parts: i32 = 1;
            let mut matching: i32 = 1;
            let mut matching_parts: i32 = 0;
            let mut ix: i32 = 0;
            ix = 0;
            'l2: loop {
                let mut c1: i32 = 0;
                let mut c2: i32 = 0;
                if (ix >= spec_lang_len) || (({ let v_: i32 = (*spec_language.offset(ix as isize)) as i32; c1 = v_; v_ }) == (b'-' as i32)) {
                    c1 = 0;
                }
                if ({ let v_: i32 = (*p.offset(ix as isize)) as i32; c2 = v_; v_ }) == (b'-' as i32) {
                    c2 = 0;
                }
                if c1 != c2 {
                    matching = 0;
                }
                if ((*p.offset(ix as isize)) as i32) == (b'-' as i32) {
                    n_parts += 1;
                    if matching != 0 {
                        matching_parts += 1;
                    }
                }
                if ((*p.offset(ix as isize)) as i32) == 0 {
                    break 'l2;
                }
                ix += 1;
            }
            p = p.offset((ix + 1) as isize);
            matching_parts += matching;
            if matching_parts == 0 {
                continue 'l1;
            }
            x = 5;
            let mut diff: i32 = 0;
            if ({ let v_: i32 = spec_n_parts - matching_parts; diff = v_; v_ }) > 0 {
                x -= diff;
            }
            if ({ let v_: i32 = n_parts - matching_parts; diff = v_; v_ }) > 0 {
                x -= diff;
            }
            x = (x * 100) - (language_priority * 2);
            if x > score {
                score = x;
            }
        }
    }
    if score == 0 {
        return 0;
    }
    if !((*voice_spec).name).is_null() {
        if strcmp((*voice_spec).name, (*voicet).name) == 0 {
            score += 500;
        } else if strcmp((*voice_spec).name, (*voicet).identifier) == 0 {
            score += 400;
        }
    }
    if ((((*voice_spec).gender as i32) == ENGENDER_MALE) || (((*voice_spec).gender as i32) == ENGENDER_FEMALE)) && ((((*voicet).gender as i32) == ENGENDER_MALE) || (((*voicet).gender as i32) == ENGENDER_FEMALE)) {
        if ((*voice_spec).gender as i32) == ((*voicet).gender as i32) {
            score += 50;
        } else {
            score -= 50;
        }
    }
    if ((((*voice_spec).age as i32) <= 12) && (((*voicet).gender as i32) == ENGENDER_FEMALE)) && (((*voicet).age as i32) > 12) {
        score += 5;
    }
    if ((*voicet).age as i32) != 0 {
        let mut required_age: i32 = 0;
        if ((*voice_spec).age as i32) == 0 {
            required_age = 30;
        } else {
            required_age = (*voice_spec).age as i32;
        }
        let mut ratio: i32 = 0;
        ratio = (required_age * 100) / ((*voicet).age as i32);
        if ratio < 100 {
            ratio = 10000 / ratio;
        }
        ratio = (ratio - 100) / 10;
        x = 5 - ratio;
        if x > 0 {
            x = 0;
        }
        score = score + x;
        if ((*voice_spec).age as i32) > 0 {
            score += 10;
        }
    }
    if score < 1 {
        score = 1;
    }
    return score;
}

/// voices.cpp:957
unsafe fn SetVoiceScores(mut voice_select: *mut espeak_VOICE, mut voices: *mut *mut espeak_VOICE, mut control: i32) -> i32 {
    let mut ix: i32 = 0;
    let mut score: i32 = 0;
    let mut nv: i32 = 0;
    let mut n_parts: i32 = 0;
    let mut lang_len: i32 = 0;
    let mut vp: *mut espeak_VOICE = null_mut();
    let mut language: [i8; 80] = [0; 80];
    if (!((*voice_select).languages).is_null()) && (((*((*voice_select).languages).offset(0)) as i32) != 0) {
        n_parts = 1;
        lang_len = strlen((*voice_select).languages) as i32;
        ix = 0;
        while (ix <= lang_len) && (((ix as u32) as u64) < (size_of::<[i8; 80]>() as u64)) {
            if (({ let v_: i8 = tolower((*((*voice_select).languages).offset(ix as isize)) as i32) as i8; *a0(&raw mut language).offset(ix as isize) = v_; v_ }) as i32) == (b'-' as i32) {
                n_parts += 1;
            }
            ix += 1;
        }
    }
    if (n_parts == 1) && ((control & 1) != 0) {
        if strcmp(a0(&raw mut language), c!("mbrola")) == 0 {
            language[2] = 0;
            lang_len = 2;
        }
        let mut buf: [i8; 310] = [0; 310];
        sprintf(a0(&raw mut buf), c!("%s/voices/%s"), &[arg_(a0(&raw mut path_home)), arg_(a0(&raw mut language))]);
        if GetFileLength(a0(&raw mut buf)) == (-EISDIR) {
            *a0(&raw mut language).offset(post(&raw mut lang_len, 1) as isize) = PATHSEP;
            *a0(&raw mut language).offset(lang_len as isize) = 0;
            n_parts = -1;
        }
    }
    nv = 0;
    ix = 0;
    while ix < n_voices_list {
        'c4: {
            vp = *a0(&raw mut voices_list).offset(ix as isize);
            if ((control & 1) == 0) && (memcmp((*vp).identifier as *mut u8, c!("mb/") as *mut u8, 3) == 0) {
                break 'c4;
            }
            if ((*voice_select).languages).is_null() || (memcmp((*voice_select).languages as *mut u8, c!("all") as *mut u8, 3) == 0) {
                *voices.offset(post(&raw mut nv, 1) as isize) = vp;
                break 'c4;
            }
            if ({ let v_: i32 = ScoreVoice(voice_select, a0(&raw mut language), n_parts, lang_len, *a0(&raw mut voices_list).offset(ix as isize)); score = v_; v_ }) > 0 {
                *voices.offset(post(&raw mut nv, 1) as isize) = vp;
                (*vp).score = score;
            }
        }
        ix += 1;
    }
    *voices.offset(nv as isize) = null_mut();
    if nv == 0 {
        return 0;
    }
    qsort(voices as *mut u8, nv as u64, size_of::<*mut espeak_VOICE>() as u64, Some(VoiceScoreSorter as unsafe fn(*mut u8, *mut u8) -> i32));
    return nv;
}

/// voices.cpp:1023
pub unsafe fn SelectVoiceByName(mut voices: *mut *mut espeak_VOICE, mut name2: *mut i8) -> *mut espeak_VOICE {
    let mut ix: i32 = 0;
    let mut match_fname: i32 = -1;
    let mut match_fname2: i32 = -1;
    let mut match_name: i32 = -1;
    let mut id: *mut i8 = null_mut();
    let mut last_part_len: i32 = 0;
    let mut last_part: [i8; 41] = [0; 41];
    let mut name: [i8; 40] = [0; 40];
    if voices.is_null() {
        if n_voices_list == 0 {
            espeak_ListVoices(null_mut());
        }
        voices = a0(&raw mut voices_list);
    }
    strncpy0(a0(&raw mut name), name2, (size_of::<[i8; 40]>() as u64) as i32);
    sprintf(a0(&raw mut last_part), c!("%c%s"), &[V::I(PATHSEP as i64), arg_(a0(&raw mut name))]);
    last_part_len = strlen(a0(&raw mut last_part)) as i32;
    ix = 0;
    'l1: while !(*voices.offset(ix as isize)).is_null() {
        if strcasecmp(a0(&raw mut name), (*(*voices.offset(ix as isize))).name) == 0 {
            match_name = ix;
            break 'l1;
        } else {
            id = (*(*voices.offset(ix as isize))).identifier;
            if strcasecmp(a0(&raw mut name), id) == 0 {
                match_fname = ix;
            } else if strcasecmp(a0(&raw mut last_part), id.offset((strlen(id)).wrapping_sub(last_part_len as u64) as isize)) == 0 {
                match_fname2 = ix;
            }
        }
        ix += 1;
    }
    if match_name < 0 {
        match_name = match_fname;
        if match_name < 0 {
            match_name = match_fname2;
        }
    }
    if match_name < 0 {
        return null_mut();
    }
    return *voices.offset(match_name as isize);
}

/// voices.cpp:1070
pub unsafe fn SelectVoice(mut voice_select: *mut espeak_VOICE, mut found: *mut i32) -> *mut i8 {
    let mut nv: i32 = 0;
    let mut ix: i32 = 0;
    let mut ix2: i32 = 0;
    let mut j: i32 = 0;
    let mut n_variants: i32 = 0;
    let mut variant_number: i32 = 0;
    let mut gender: i32 = 0;
    let mut aged: i32 = 1;
    let mut variant_name: *mut i8 = null_mut();
    let mut p: *mut i8 = null_mut();
    let mut p_start: *mut i8 = null_mut();
    let mut vp: *mut espeak_VOICE = null_mut();
    let mut vp2: *mut espeak_VOICE = null_mut();
    let mut voice_select2: espeak_VOICE = zeroed();
    let mut voices: [*mut espeak_VOICE; 350] = [null_mut(); 350];
    let mut voices2: [*mut espeak_VOICE; 362] = [null_mut(); 362];
    static mut voice_variants: [espeak_VOICE; 12] = [zeroed(); 12];
    static mut voice_id: [i8; 50] = [0; 50];
    *found = 1;
    memcpy((&raw mut voice_select2) as *mut u8, voice_select as *mut u8, size_of::<espeak_VOICE>() as u64);
    if n_voices_list == 0 {
        espeak_ListVoices(null_mut());
    }
    if voice_select2.languages.is_null() || (((*voice_select2.languages.offset(0)) as i32) == 0) {
        let mut buf: [i8; 60] = [0; 60];
        if voice_select2.name.is_null() {
            if ({ let v_: *mut i8 = voice_select2.identifier; voice_select2.name = v_; v_ }).is_null() {
                voice_select2.name = c!("en");
            }
        }
        strncpy0(a0(&raw mut buf), voice_select2.name, (size_of::<[i8; 60]>() as u64) as i32);
        variant_name = ExtractVoiceVariantName(a0(&raw mut buf), 0, 0);
        vp = SelectVoiceByName(a0(&raw mut voices_list), a0(&raw mut buf));
        if !vp.is_null() {
            voice_select2.languages = ((*vp).languages).offset(1);
            if (((voice_select2.gender as i32) == ENGENDER_UNKNOWN) && ((voice_select2.age as i32) == 0)) && ((voice_select2.variant as i32) == 0) {
                if ((*variant_name.offset(0)) as i32) != 0 {
                    sprintf(a0(&raw mut voice_id), c!("%s+%s"), &[arg_((*vp).identifier), arg_(variant_name)]);
                    return a0(&raw mut voice_id);
                }
                return (*vp).identifier;
            }
        }
    }
    nv = SetVoiceScores(&raw mut voice_select2, a0(&raw mut voices), 0);
    if nv == 0 {
        *found = 0;
        if !({ let v_: *mut espeak_VOICE = SelectVoiceByName(a0(&raw mut voices_list), c!("en")); voices[0] = v_; v_ }).is_null() {
            nv = 1;
        }
    }
    gender = 0;
    if ((voice_select2.gender as i32) == ENGENDER_FEMALE) || (((voice_select2.age as i32) > 0) && ((voice_select2.age as i32) < 13)) {
        gender = ENGENDER_FEMALE;
    } else if (voice_select2.gender as i32) == ENGENDER_MALE {
        gender = ENGENDER_MALE;
    }
    if (voice_select2.age as i32) < AGE_OLD {
        aged = 0;
    }
    p = ({ let v_: *mut i8 = *a0(&raw mut variant_lists).offset(gender as isize); p_start = v_; v_ });
    if aged == 0 {
        p = p.offset(1);
    }
    n_variants = 0;
    ix = 0; ix2 = 0;
    while ix < nv {
        vp = *a0(&raw mut voices).offset(ix as isize);
        let mut skip: bool = false;
        if (gender != ENGENDER_UNKNOWN) && (((*vp).gender as i32) != gender) {
            skip = true;
        }
        if ((ix2 == 0) && (aged != 0)) && (((*vp).age as i32) < AGE_OLD) {
            skip = true;
        }
        if skip == false {
            *a0(&raw mut voices2).offset(post(&raw mut ix2, 1) as isize) = vp;
        }
        j = 0;
        'l3: while (j < ((*vp).xx1 as i32)) && (n_variants < N_VOICE_VARIANTS) {
            if ({ let v_: i32 = (*p) as i32; variant_number = v_; v_ }) == 0 {
                p = p_start;
                continue 'l3;
            }
            vp2 = a0(&raw mut voice_variants).offset(post(&raw mut n_variants, 1) as isize);
            memcpy(vp2 as *mut u8, vp as *mut u8, size_of::<espeak_VOICE>() as u64);
            (*vp2).variant = variant_number as u8;
            *a0(&raw mut voices2).offset(post(&raw mut ix2, 1) as isize) = vp2;
            p = p.offset(1);
            j += 1;
        }
        ix += 1;
    }
    while ((!vp.is_null()) && (({ let v_: i32 = (*post(&raw mut p, 1)) as i32; variant_number = v_; v_ }) != 0)) && (n_variants < N_VOICE_VARIANTS) {
        vp2 = a0(&raw mut voice_variants).offset(post(&raw mut n_variants, 1) as isize);
        memcpy(vp2 as *mut u8, vp as *mut u8, size_of::<espeak_VOICE>() as u64);
        (*vp2).variant = variant_number as u8;
        *a0(&raw mut voices2).offset(post(&raw mut ix2, 1) as isize) = vp2;
    }
    if ix2 == 0 {
        return null_mut();
    }
    vp = *a0(&raw mut voices2).offset(((voice_select2.variant as i32) % ix2) as isize);
    if ((*vp).variant as i32) != 0 {
        variant_name = ExtractVoiceVariantName(null_mut(), (*vp).variant as i32, 0);
        sprintf(a0(&raw mut voice_id), c!("%s+%s"), &[arg_((*vp).identifier), arg_(variant_name)]);
        return a0(&raw mut voice_id);
    }
    return (*vp).identifier;
}

/// voices.cpp:1285
pub unsafe fn espeak_ng_SetVoiceByName(mut name: *mut i8) -> i32 {
    let mut v: *mut espeak_VOICE = null_mut();
    let mut ix: i32 = 0;
    let mut voice_selector: espeak_VOICE = zeroed();
    let mut variant_name: *mut i8 = null_mut();
    let mut buf: [i8; 60] = [0; 60];
    strncpy0(a0(&raw mut buf), name, (size_of::<[i8; 60]>() as u64) as i32);
    variant_name = ExtractVoiceVariantName(a0(&raw mut buf), 0, 1);
    ix = 0;
    'l1: loop {
        if (({ let v_: i8 = tolower((*a0(&raw mut buf).offset(ix as isize)) as i32) as i8; *a0(&raw mut buf).offset(ix as isize) = v_; v_ }) as i32) == 0 {
            break 'l1;
        }
        ix += 1;
    }
    memset((&raw mut voice_selector) as *mut u8, 0, size_of::<espeak_VOICE>() as u64);
    voice_selector.name = name;
    if !(LoadVoice(a0(&raw mut buf), 1)).is_null() {
        if ((*variant_name.offset(0)) as i32) != 0 {
            LoadVoice(variant_name, 2);
        }
        DoVoiceChange(voice);
        voice_selector.languages = a0(&raw mut (*voice).language_name);
        SetVoiceStack(&raw mut voice_selector, variant_name);
        return ENS_OK;
    }
    if n_voices_list == 0 {
        espeak_ListVoices(null_mut());
    }
    if !({ let v_: *mut espeak_VOICE = SelectVoiceByName(a0(&raw mut voices_list), a0(&raw mut buf)); v = v_; v_ }).is_null() {
        if !(LoadVoice((*v).identifier, 0)).is_null() {
            if ((*variant_name.offset(0)) as i32) != 0 {
                LoadVoice(variant_name, 2);
            }
            DoVoiceChange(voice);
            voice_selector.languages = a0(&raw mut (*voice).language_name);
            SetVoiceStack(&raw mut voice_selector, variant_name);
            return ENS_OK;
        }
    }
    return ENS_VOICE_NOT_FOUND;
}

/// voices.cpp:1335
pub unsafe fn espeak_ng_SetVoiceByProperties(mut voice_selector: *mut espeak_VOICE) -> i32 {
    let mut voice_id: *mut i8 = null_mut();
    let mut voice_found: i32 = 0;
    voice_id = SelectVoice(voice_selector, &raw mut voice_found);
    if voice_found == 0 {
        return ENS_VOICE_NOT_FOUND;
    }
    LoadVoiceVariant(voice_id, 0);
    DoVoiceChange(voice);
    SetVoiceStack(voice_selector, c!(""));
    return ENS_OK;
}

/// voices.cpp:1353
pub unsafe fn FreeVoiceList() {
    let mut ix: i32 = 0;
    ix = 0;
    while ix < n_voices_list {
        if !(*a0(&raw mut voices_list).offset(ix as isize)).is_null() {
            free((*a0(&raw mut voices_list).offset(ix as isize)) as *mut u8);
            *a0(&raw mut voices_list).offset(ix as isize) = null_mut();
        }
        ix += 1;
    }
    n_voices_list = 0;
}

/// voices.cpp:1367
pub unsafe fn espeak_ListVoices(mut voice_spec: *mut espeak_VOICE) -> *mut *mut espeak_VOICE {
    let mut path_voices: [i8; 242] = [0; 242];
    let mut v: *mut espeak_VOICE = null_mut();
    static mut voices: *mut *mut espeak_VOICE = null_mut();
    FreeVoiceList();
    sprintf(a0(&raw mut path_voices), c!("%s%cvoices"), &[arg_(a0(&raw mut path_home)), V::I(PATHSEP as i64)]);
    GetVoices(a0(&raw mut path_voices), (strlen(a0(&raw mut path_voices))).wrapping_add(1) as i32, 0);
    sprintf(a0(&raw mut path_voices), c!("%s%clang"), &[arg_(a0(&raw mut path_home)), V::I(PATHSEP as i64)]);
    GetVoices(a0(&raw mut path_voices), (strlen(a0(&raw mut path_voices))).wrapping_add(1) as i32, 1);
    *a0(&raw mut voices_list).offset(n_voices_list as isize) = null_mut();
    let mut new_voices: *mut *mut espeak_VOICE = realloc(voices as *mut u8, (size_of::<*mut espeak_VOICE>() as u64).wrapping_mul((n_voices_list + 1) as u64)) as *mut *mut espeak_VOICE;
    if new_voices.is_null() {
        return voices;
    }
    voices = new_voices;
    qsort(a0(&raw mut voices_list) as *mut u8, n_voices_list as u64, size_of::<*mut espeak_VOICE>() as u64, Some(VoiceNameSorter as unsafe fn(*mut u8, *mut u8) -> i32));
    if !voice_spec.is_null() {
        SetVoiceScores(voice_spec, voices, 1);
    } else {
        let mut ix: i32 = 0;
        let mut j: i32 = 0;
        j = 0;
        ix = 0;
        while !({ let v_: *mut espeak_VOICE = *a0(&raw mut voices_list).offset(ix as isize); v = v_; v_ }).is_null() {
            if ((((*((*v).languages).offset(0)) as i32) != 0) && (strcmp(((*v).languages).offset(1), c!("variant")) != 0)) && (memcmp((*v).identifier as *mut u8, c!("mb/") as *mut u8, 3) != 0) {
                *voices.offset(post(&raw mut j, 1) as isize) = v;
            }
            ix += 1;
        }
        *voices.offset(j as isize) = null_mut();
    }
    return voices;
}

/// voices.cpp:1412
pub unsafe fn espeak_GetCurrentVoice() -> *mut espeak_VOICE {
    return &raw mut current_voice_selected;
}

/// voices.cpp:1419
unsafe fn AddToVoicesList(mut fname: *mut i8, mut len_path_voices: i32, mut is_language_file: i32) -> i32 {
    let mut ftype: i32 = GetFileLength(fname);
    if ftype == (-EISDIR) {
        GetVoices(fname, len_path_voices, is_language_file);
    } else if ftype > 0 {
        let mut f_voice: *mut structFileInMemory = null_mut();
        if ({ let v_: *mut structFileInMemory = FileInMemorySet_fopen(theEspeakPraatFileInMemorySet(), fname, c!("r")); f_voice = v_; v_ }).is_null() {
            return 1;
        }
        let mut voice_data: *mut espeak_VOICE = null_mut();
        voice_data = ReadVoiceFile(f_voice, fname.offset(len_path_voices as isize), is_language_file);
        FileInMemory_fclose(f_voice);
        if !voice_data.is_null() {
            *a0(&raw mut voices_list).offset(post(&raw mut n_voices_list, 1) as isize) = voice_data;
        }
    }
    return 0;
}
