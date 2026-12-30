// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/ssml.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2015 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2015-2017 Reece H. Dunn
//! Copyright (C) 2018 Juho Hiltunen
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
#[allow(unused_imports)] use super::synthdata::*;
#[allow(unused_imports)] use super::synthesize::*;
#[allow(unused_imports)] use super::tr_languages::*;
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;


static mut ssmltags: [MNEM_TAB; 33] = [MNEM_TAB { mnem: c!("speak"), value: SSML_SPEAK }, MNEM_TAB { mnem: c!("voice"), value: SSML_VOICE }, MNEM_TAB { mnem: c!("prosody"), value: SSML_PROSODY }, MNEM_TAB { mnem: c!("say-as"), value: SSML_SAYAS }, MNEM_TAB { mnem: c!("mark"), value: SSML_MARK }, MNEM_TAB { mnem: c!("s"), value: SSML_SENTENCE }, MNEM_TAB { mnem: c!("p"), value: SSML_PARAGRAPH }, MNEM_TAB { mnem: c!("phoneme"), value: SSML_PHONEME }, MNEM_TAB { mnem: c!("sub"), value: SSML_SUB }, MNEM_TAB { mnem: c!("tts:style"), value: SSML_STYLE }, MNEM_TAB { mnem: c!("audio"), value: SSML_AUDIO }, MNEM_TAB { mnem: c!("emphasis"), value: SSML_EMPHASIS }, MNEM_TAB { mnem: c!("break"), value: SSML_BREAK }, MNEM_TAB { mnem: c!("metadata"), value: SSML_IGNORE_TEXT }, MNEM_TAB { mnem: c!("br"), value: HTML_BREAK }, MNEM_TAB { mnem: c!("li"), value: HTML_BREAK }, MNEM_TAB { mnem: c!("dd"), value: HTML_BREAK }, MNEM_TAB { mnem: c!("img"), value: HTML_BREAK }, MNEM_TAB { mnem: c!("td"), value: HTML_BREAK }, MNEM_TAB { mnem: c!("h1"), value: SSML_PARAGRAPH }, MNEM_TAB { mnem: c!("h2"), value: SSML_PARAGRAPH }, MNEM_TAB { mnem: c!("h3"), value: SSML_PARAGRAPH }, MNEM_TAB { mnem: c!("h4"), value: SSML_PARAGRAPH }, MNEM_TAB { mnem: c!("hr"), value: SSML_PARAGRAPH }, MNEM_TAB { mnem: c!("script"), value: SSML_IGNORE_TEXT }, MNEM_TAB { mnem: c!("style"), value: SSML_IGNORE_TEXT }, MNEM_TAB { mnem: c!("font"), value: HTML_NOSPACE }, MNEM_TAB { mnem: c!("b"), value: HTML_NOSPACE }, MNEM_TAB { mnem: c!("i"), value: HTML_NOSPACE }, MNEM_TAB { mnem: c!("strong"), value: HTML_NOSPACE }, MNEM_TAB { mnem: c!("em"), value: HTML_NOSPACE }, MNEM_TAB { mnem: c!("code"), value: HTML_NOSPACE }, MNEM_TAB { mnem: null_mut(), value: 0 }];
static mut uri_callback: Option<unsafe fn(i32, *mut i8, *mut i8) -> i32> = None;
static mut xml_entity_mnemonics: [MNEM_TAB; 7] = [MNEM_TAB { mnem: c!("gt"), value: (b'>' as i32) }, MNEM_TAB { mnem: c!("lt"), value: 57404 }, MNEM_TAB { mnem: c!("amp"), value: (b'&' as i32) }, MNEM_TAB { mnem: c!("quot"), value: (b'"' as i32) }, MNEM_TAB { mnem: c!("nbsp"), value: (b' ' as i32) }, MNEM_TAB { mnem: c!("apos"), value: (b'\'' as i32) }, MNEM_TAB { mnem: null_mut(), value: (-1) }];

/// ssml.cpp:92
unsafe fn attrcmp(mut string1: *mut u16, mut string2: *mut i8) -> i32 {
    let mut ix: i32 = 0;
    if string1.is_null() {
        return 1;
    }
    ix = 0;
    while (((*string1.offset(ix as isize)) as i32) == ((*string2.offset(ix as isize)) as i32)) && (((*string1.offset(ix as isize)) as i32) != 0) {
        ix += 1;
    }
    if ((((*string1.offset(ix as isize)) as i32) == (b'"' as i32)) || (((*string1.offset(ix as isize)) as i32) == (b'\'' as i32))) && (((*string2.offset(ix as isize)) as i32) == 0) {
        return 0;
    }
    return 1;
}

/// ssml.cpp:107
unsafe fn attrlookup(mut string1: *mut u16, mut mtab: *mut MNEM_TAB) -> i32 {
    let mut ix: i32 = 0;
    ix = 0;
    while !((*mtab.offset(ix as isize)).mnem).is_null() {
        if attrcmp(string1, (*mtab.offset(ix as isize)).mnem) == 0 {
            return (*mtab.offset(ix as isize)).value;
        }
        ix += 1;
    }
    return (*mtab.offset(ix as isize)).value;
}

/// ssml.cpp:118
unsafe fn attrnumber(mut pw: *mut u16, mut default_value: i32, mut type_: i32) -> i32 {
    let mut value: i32 = 0;
    if pw.is_null() || (IsDigit09((*pw) as u32) == 0) {
        return default_value;
    }
    while IsDigit09((*pw) as u32) != 0 {
        value = ((value * 10) + ((*post(&raw mut pw, 1)) as i32)) - (b'0' as i32);
    }
    if (type_ == 1) && (ucd_tolower((*pw) as u32) == (b's' as u32)) {
        value *= 1000;
    }
    return value;
}

/// ssml.cpp:134
unsafe fn attrcopy_utf8(mut buf: *mut i8, mut pw: *mut u16, mut len: i32) -> i32 {
    let mut ix: i32 = 0;
    if !pw.is_null() {
        let mut quote: u16 = *pw.offset(-1);
        if ((quote as i32) != (b'"' as i32)) && ((quote as i32) != (b'\'' as i32)) {
            quote = 0;
        }
        let mut c: u32 = 0;
        let mut prev_c: i32 = 0;
        'l1: while (ix < (len - 4)) && (({ let v_: u32 = (*post(&raw mut pw, 1)) as u32; c = v_; v_ }) != 0) {
            if ((quote as i32) == 0) && ((isspace(c as i32) != 0) || (c == (b'/' as u32))) {
                break 'l1;
            }
            if (((quote as i32) != 0) && (c == (quote as u32))) && (prev_c != (b'\\' as i32)) {
                break 'l1;
            }
            let mut n: i32 = utf8_out(c, buf.offset(ix as isize));
            ix += n;
            prev_c = c as i32;
        }
    }
    *buf.offset(ix as isize) = 0;
    return ix;
}

/// ssml.cpp:160
unsafe fn attr_prosody_value(mut param_type: i32, mut pw: *mut u16, mut value_out: *mut i32) -> i32 {
    let mut sign: i32 = 0;
    let mut tail: *mut u16 = null_mut();
    let mut value: f64 = 0.0;
    while iswspace_portable(*pw) != 0 {
        pw = pw.offset(1);
    }
    if ((*pw) as i32) == (b'+' as i32) {
        pw = pw.offset(1);
        sign = 1;
    }
    if ((*pw) as i32) == (b'-' as i32) {
        pw = pw.offset(1);
        sign = -1;
    }
    value = wcstod(pw, &raw mut tail);
    if tail == pw {
        *value_out = 100;
        return 2;
    }
    if ((*tail) as i32) == (b'%' as i32) {
        if sign != 0 {
            value = ((sign as f64)).mul_add(value, 100.0);
        }
        *value_out = d2i32(value);
        return 2;
    }
    if (((*tail.offset(0)) as i32) == (b's' as i32)) && (((*tail.offset(1)) as i32) == (b't' as i32)) {
        let mut x: f64 = 0.0;
        x = pow(2.0, (value * (sign as f64)) / 12.0) * 100.0;
        *value_out = d2i32(x);
        return 2;
    }
    if param_type == espeakRATE {
        if sign == 0 {
            *value_out = d2i32(value * 100.0);
        } else {
            *value_out = 100 + d2i32(((sign as f64) * value) * 100.0);
        }
        return 2;
    }
    *value_out = d2i32(value);
    return sign;
}

/// ssml.cpp:209
unsafe fn VoiceFromStack(mut ssml_stack: *mut SSML_STACK, mut n_ssml_stack: i32, mut base_voice: *mut espeak_VOICE, mut base_voice_variant_name: *mut i8) -> *mut i8 {
    let mut ix: i32 = 0;
    let mut p: *mut i8 = null_mut();
    let mut sp: *mut SSML_STACK = null_mut();
    let mut v_id: *mut i8 = null_mut();
    let mut voice_found: i32 = 0;
    let mut voice_select: espeak_VOICE = zeroed();
    static mut voice_name: [i8; 40] = [0; 40];
    let mut language: [i8; 40] = [0; 40];
    strcpy(a0(&raw mut voice_name), a0(&raw mut (*ssml_stack.offset(0)).voice_name));
    strcpy(a0(&raw mut language), a0(&raw mut (*ssml_stack.offset(0)).language));
    voice_select.age = (*ssml_stack.offset(0)).voice_age as u8;
    voice_select.gender = (*ssml_stack.offset(0)).voice_gender as u8;
    voice_select.variant = (*ssml_stack.offset(0)).voice_variant_number as u8;
    voice_select.identifier = null_mut();
    ix = 0;
    while ix < n_ssml_stack {
        sp = ssml_stack.offset(ix as isize);
        let mut voice_name_specified: i32 = 0;
        if (((*sp).voice_name[0] as i32) != 0) && (!(SelectVoiceByName(null_mut(), a0(&raw mut (*sp).voice_name))).is_null()) {
            voice_name_specified = 1;
            strcpy(a0(&raw mut voice_name), a0(&raw mut (*sp).voice_name));
            language[0] = 0;
            voice_select.gender = ENGENDER_UNKNOWN as u8;
            voice_select.age = 0;
            voice_select.variant = 0;
        }
        if ((*sp).language[0] as i32) != 0 {
            strcpy(a0(&raw mut language), a0(&raw mut (*sp).language));
            p = (*base_voice).languages;
            'l3: while ((*post(&raw mut p, 1)) as i32) != 0 {
                if strcmp(p, a0(&raw mut language)) == 0 {
                    strcpy(a0(&raw mut language), ((*base_voice).languages).offset(1));
                    break 'l3;
                }
                p = p.offset((strlen(p)).wrapping_add(1) as isize);
            }
            if voice_name_specified == 0 {
                voice_name[0] = 0;
            }
        }
        if (*sp).voice_gender != ENGENDER_UNKNOWN {
            voice_select.gender = (*sp).voice_gender as u8;
        }
        if (*sp).voice_age != 0 {
            voice_select.age = (*sp).voice_age as u8;
        }
        if (*sp).voice_variant_number != 0 {
            voice_select.variant = (*sp).voice_variant_number as u8;
        }
        ix += 1;
    }
    voice_select.name = a0(&raw mut voice_name);
    voice_select.languages = a0(&raw mut language);
    v_id = SelectVoice(&raw mut voice_select, &raw mut voice_found);
    if v_id.is_null() {
        return c!("default");
    }
    if ((strchr(v_id, b'+' as i32)).is_null() && (((voice_select.gender as i32) == ENGENDER_UNKNOWN) || ((voice_select.gender as i32) == ((*base_voice).gender as i32)))) && (((*base_voice_variant_name.offset(0)) as i32) != 0) {
        let mut buf: [i8; 80] = [0; 80];
        sprintf(a0(&raw mut buf), c!("%s+%s"), &[arg_(v_id), arg_(base_voice_variant_name)]);
        strncpy0(a0(&raw mut voice_name), a0(&raw mut buf), (size_of::<[i8; 40]>() as u64) as i32);
        return a0(&raw mut voice_name);
    }
    return v_id;
}

/// ssml.cpp:287
unsafe fn GetSsmlAttribute(mut pw: *mut u16, mut name: *mut i8) -> *mut u16 {
    let mut ix: i32 = 0;
    static mut empty: [u16; 1] = [0; 1];
    while ((*pw) as i32) != 0 {
        if iswspace_portable(*pw.offset(-1)) != 0 {
            ix = 0;
            while ((*pw) as i32) == ((*name.offset(ix as isize)) as i32) {
                pw = pw.offset(1);
                ix += 1;
            }
            if ((*name.offset(ix as isize)) as i32) == 0 {
                while iswspace_portable(*pw) != 0 {
                    pw = pw.offset(1);
                }
                if ((*pw) as i32) == (b'=' as i32) {
                    pw = pw.offset(1);
                }
                while iswspace_portable(*pw) != 0 {
                    pw = pw.offset(1);
                }
                if (((*pw) as i32) == (b'"' as i32)) || (((*pw) as i32) == (b'\'' as i32)) {
                    return pw.offset(1);
                } else if (iswspace_portable(*pw) != 0) || (((*pw) as i32) == (b'/' as i32)) {
                    return a0(&raw mut empty);
                } else {
                    return pw;
                }
            }
        }
        pw = pw.offset(1);
    }
    return null_mut();
}

/// ssml.cpp:321
unsafe fn GetVoiceAttributes(mut pw: *mut u16, mut tag_type: i32, mut ssml_sp: *mut SSML_STACK, mut ssml_stack: *mut SSML_STACK, mut n_ssml_stack: i32, mut current_voice_id: *mut i8, mut base_voice: *mut espeak_VOICE, mut base_voice_variant_name: *mut i8) -> i32 {
    let mut new_voice_id: *mut i8 = null_mut();
    static mut mnem_gender: [MNEM_TAB; 4] = [MNEM_TAB { mnem: c!("male"), value: ENGENDER_MALE }, MNEM_TAB { mnem: c!("female"), value: ENGENDER_FEMALE }, MNEM_TAB { mnem: c!("neutral"), value: ENGENDER_NEUTRAL }, MNEM_TAB { mnem: null_mut(), value: ENGENDER_UNKNOWN }];
    if (tag_type & SSML_CLOSE) != 0 {
        if n_ssml_stack > 1 {
            n_ssml_stack -= 1;
        }
    } else {
        let mut lang: *mut u16 = null_mut();
        let mut gender: *mut u16 = null_mut();
        let mut name: *mut u16 = null_mut();
        let mut age: *mut u16 = null_mut();
        let mut variant: *mut u16 = null_mut();
        lang = GetSsmlAttribute(pw, c!("xml:lang"));
        if tag_type != SSML_VOICE {
            name = null_mut();
            variant = null_mut();
            age = null_mut();
            gender = null_mut();
        } else {
            name = GetSsmlAttribute(pw, c!("name"));
            variant = GetSsmlAttribute(pw, c!("variant"));
            age = GetSsmlAttribute(pw, c!("age"));
            gender = GetSsmlAttribute(pw, c!("gender"));
        }
        if (tag_type != SSML_VOICE) && lang.is_null() {
            return 0;
        }
        ssml_sp = ssml_stack.offset(post(&raw mut n_ssml_stack, 1) as isize);
        let mut value: i32 = 0;
        attrcopy_utf8(a0(&raw mut (*ssml_sp).language), lang, (size_of::<[i8; 20]>() as u64) as i32);
        attrcopy_utf8(a0(&raw mut (*ssml_sp).voice_name), name, (size_of::<[i8; 40]>() as u64) as i32);
        if ({ let v_: i32 = attrnumber(variant, 1, 0); value = v_; v_ }) > 0 {
            value -= 1;
        }
        (*ssml_sp).voice_variant_number = value;
        (*ssml_sp).voice_age = attrnumber(age, 0, 0);
        (*ssml_sp).voice_gender = attrlookup(gender, a0(&raw mut mnem_gender));
        (*ssml_sp).tag_type = tag_type;
    }
    new_voice_id = VoiceFromStack(ssml_stack, n_ssml_stack, base_voice, base_voice_variant_name);
    if strcmp(new_voice_id, current_voice_id) != 0 {
        strcpy(current_voice_id, new_voice_id);
        return CLAUSE_TYPE_VOICE_CHANGE;
    }
    return 0;
}

/// ssml.cpp:392
unsafe fn ProcessParamStack(mut outbuf: *mut i8, mut outix: *mut i32, mut n_param_stack: i32, mut paramStack: *mut PARAM_STACK, mut speech_parameters: *mut i32) {
    let mut param: i32 = 0;
    let mut ix: i32 = 0;
    let mut buf: [i8; 20] = [0; 20];
    let mut new_parameters: [i32; 15] = [0; 15];
    static mut cmd_letter: [i8; 15] = [0, (b'S' as i8), (b'A' as i8), (b'P' as i8), (b'R' as i8), 0, (b'C' as i8), 0, 0, 0, 0, 0, (b'F' as i8), 0, 0];
    param = 0;
    while param < N_SPEECH_PARAM {
        *a0(&raw mut new_parameters).offset(param as isize) = -1;
        param += 1;
    }
    ix = 0;
    while ix < n_param_stack {
        param = 0;
        while param < N_SPEECH_PARAM {
            if (*(a0(&raw mut (*paramStack.offset(ix as isize)).parameter)).offset(param as isize)) >= 0 {
                *a0(&raw mut new_parameters).offset(param as isize) = *(a0(&raw mut (*paramStack.offset(ix as isize)).parameter)).offset(param as isize);
            }
            param += 1;
        }
        ix += 1;
    }
    param = 0;
    while param < N_SPEECH_PARAM {
        let mut value: i32 = 0;
        if ({ let v_: i32 = *a0(&raw mut new_parameters).offset(param as isize); value = v_; v_ }) != (*speech_parameters.offset(param as isize)) {
            buf[0] = 0;
            match param {
                espeakPUNCTUATION => {
                    option_punctuation = value - 1;
                }
                espeakCAPITALS => {
                    option_capitals = value;
                }
                espeakRATE | espeakVOLUME | espeakPITCH | espeakRANGE | espeakEMPHASIS => {
                    sprintf(a0(&raw mut buf), c!("%c%d%c"), &[V::I(CTRL_EMBEDDED as i64), V::I(value as i64), V::I((*a0(&raw mut cmd_letter).offset(param as isize)) as i64)]);
                }
                _ => {}
            }
            *speech_parameters.offset(param as isize) = *a0(&raw mut new_parameters).offset(param as isize);
            strcpy(outbuf.offset((*outix) as isize), a0(&raw mut buf));
            *outix = ((*outix) as u64).wrapping_add(strlen(a0(&raw mut buf))) as i32;
        }
        param += 1;
    }
}

/// ssml.cpp:440
unsafe fn PushParamStack(mut tag_type: i32, mut n_param_stack: *mut i32, mut paramStack: *mut PARAM_STACK) -> *mut PARAM_STACK {
    let mut ix: i32 = 0;
    let mut sp: *mut PARAM_STACK = null_mut();
    sp = paramStack.offset((*n_param_stack) as isize);
    if (*n_param_stack) < (N_PARAM_STACK - 1) {
        *n_param_stack += 1;
    }
    (*sp).type_ = tag_type;
    ix = 0;
    while ix < N_SPEECH_PARAM {
        *(a0(&raw mut (*sp).parameter)).offset(ix as isize) = -1;
        ix += 1;
    }
    return sp;
}

/// ssml.cpp:455
unsafe fn PopParamStack(mut tag_type: i32, mut outbuf: *mut i8, mut outix: *mut i32, mut n_param_stack: *mut i32, mut paramStack: *mut PARAM_STACK, mut speech_parameters: *mut i32) {
    let mut ix: i32 = 0;
    let mut top: i32 = 0;
    if tag_type >= SSML_CLOSE {
        tag_type -= SSML_CLOSE;
    }
    ix = 0;
    while ix < (*n_param_stack) {
        if (*paramStack.offset(ix as isize)).type_ == tag_type {
            top = ix;
        }
        ix += 1;
    }
    if top > 0 {
        *n_param_stack = top;
    }
    ProcessParamStack(outbuf, outix, *n_param_stack, paramStack, speech_parameters);
}

/// ssml.cpp:473
unsafe fn ReplaceKeyName(mut outbuf: *mut i8, mut index: i32, mut outix: *mut i32) -> i32 {
    static mut keynames: [MNEM_TAB; 5] = [MNEM_TAB { mnem: c!("space "), value: 0xe020 }, MNEM_TAB { mnem: c!("tab "), value: 0xe009 }, MNEM_TAB { mnem: c!("underscore "), value: 0xe05f }, MNEM_TAB { mnem: c!("double-quote "), value: (b'"' as i32) }, MNEM_TAB { mnem: null_mut(), value: 0 }];
    let mut letter: i32 = 0;
    let mut p: *mut i8 = null_mut();
    p = outbuf.offset(index as isize);
    if ({ let v_: i32 = LookupMnem(a0(&raw mut keynames), p); letter = v_; v_ }) != 0 {
        let mut ix: i32 = 0;
        ix = utf8_out(letter as u32, p);
        *outix = index + ix;
        return letter;
    }
    return 0;
}

/// ssml.cpp:498
unsafe fn SetProsodyParameter(mut param_type: i32, mut attr1: *mut u16, mut sp: *mut PARAM_STACK, mut paramStack: *mut PARAM_STACK, mut speech_parameters: *mut i32) {
    let mut value: i32 = 0;
    static mut mnem_volume: [MNEM_TAB; 8] = [MNEM_TAB { mnem: c!("default"), value: 100 }, MNEM_TAB { mnem: c!("silent"), value: 0 }, MNEM_TAB { mnem: c!("x-soft"), value: 30 }, MNEM_TAB { mnem: c!("soft"), value: 65 }, MNEM_TAB { mnem: c!("medium"), value: 100 }, MNEM_TAB { mnem: c!("loud"), value: 150 }, MNEM_TAB { mnem: c!("x-loud"), value: 230 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut mnem_rate: [MNEM_TAB; 7] = [MNEM_TAB { mnem: c!("default"), value: 100 }, MNEM_TAB { mnem: c!("x-slow"), value: 60 }, MNEM_TAB { mnem: c!("slow"), value: 80 }, MNEM_TAB { mnem: c!("medium"), value: 100 }, MNEM_TAB { mnem: c!("fast"), value: 125 }, MNEM_TAB { mnem: c!("x-fast"), value: 160 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut mnem_pitch: [MNEM_TAB; 7] = [MNEM_TAB { mnem: c!("default"), value: 100 }, MNEM_TAB { mnem: c!("x-low"), value: 70 }, MNEM_TAB { mnem: c!("low"), value: 85 }, MNEM_TAB { mnem: c!("medium"), value: 100 }, MNEM_TAB { mnem: c!("high"), value: 110 }, MNEM_TAB { mnem: c!("x-high"), value: 120 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut mnem_range: [MNEM_TAB; 7] = [MNEM_TAB { mnem: c!("default"), value: 100 }, MNEM_TAB { mnem: c!("x-low"), value: 20 }, MNEM_TAB { mnem: c!("low"), value: 50 }, MNEM_TAB { mnem: c!("medium"), value: 100 }, MNEM_TAB { mnem: c!("high"), value: 140 }, MNEM_TAB { mnem: c!("x-high"), value: 180 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut mnem_tabs: [*mut MNEM_TAB; 5] = [null_mut(), a0(&raw mut mnem_rate), a0(&raw mut mnem_volume), a0(&raw mut mnem_pitch), a0(&raw mut mnem_range)];
    if ({ let v_: i32 = attrlookup(attr1, *a0(&raw mut mnem_tabs).offset(param_type as isize)); value = v_; v_ }) >= 0 {
        *(a0(&raw mut (*sp).parameter)).offset(param_type as isize) = ((*(a0(&raw mut (*paramStack.offset(0)).parameter)).offset(param_type as isize)) * value) / 100;
    } else {
        let mut sign: i32 = attr_prosody_value(param_type, attr1, &raw mut value);
        if sign == 0 {
            *(a0(&raw mut (*sp).parameter)).offset(param_type as isize) = value;
        } else if sign == 2 {
            *(a0(&raw mut (*sp).parameter)).offset(param_type as isize) = ((*speech_parameters.offset(param_type as isize)) * value) / 100;
        } else {
            *(a0(&raw mut (*sp).parameter)).offset(param_type as isize) = (*speech_parameters.offset(param_type as isize)) + (value * sign);
        }
    }
}

/// ssml.cpp:566
pub unsafe fn ProcessSsmlTag(mut xml_buf: *mut u16, mut outbuf: *mut i8, mut outix: *mut i32, mut n_outbuf: i32, mut xmlbase: *mut i8, mut audio_text: *mut bool, mut current_voice_id: *mut i8, mut base_voice: *mut espeak_VOICE, mut base_voice_variant_name: *mut i8, mut ignore_text: *mut bool, mut clear_skipping_text: *mut bool, mut sayas_mode: *mut i32, mut sayas_start: *mut i32, mut ssml_stack: *mut SSML_STACK, mut n_ssml_stack: *mut i32, mut n_param_stack: *mut i32, mut speech_parameters: *mut i32) -> i32 {
    let mut ix: u32 = 0;
    let mut index: i32 = 0;
    let mut tag_type: i32 = 0;
    let mut value: i32 = 0;
    let mut value2: i32 = 0;
    let mut value3: i32 = 0;
    let mut voice_change_flag: i32 = 0;
    let mut px: *mut u16 = null_mut();
    let mut attr1: *mut u16 = null_mut();
    let mut attr2: *mut u16 = null_mut();
    let mut attr3: *mut u16 = null_mut();
    let mut terminator: i32 = 0;
    let mut param_type: i32 = 0;
    let mut tag_name: [i8; 40] = [0; 40];
    let mut buf: [i8; 160] = [0; 160];
    let mut sp: *mut PARAM_STACK = null_mut();
    let mut ssml_sp: *mut SSML_STACK = null_mut();
    if (wcsncmp(xml_buf, c!("!--") as *mut u16, 3) == 0) || (wcsncmp(xml_buf, c!("?xml") as *mut u16, 4) == 0) {
        return 0;
    }
    static mut ignore_if_self_closing: [i8; 19] = [0, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 0, 1, 0, 1, 0, 0, 0, 0];
    let mut self_closing: bool = false;
    let mut len: i32 = 0;
    len = wcslen(xml_buf) as i32;
    if ((*xml_buf.offset((len - 1) as isize)) as i32) == (b'/' as i32) {
        *xml_buf.offset((len - 1) as isize) = b' ' as u16;
        self_closing = true;
    }
    static mut mnem_phoneme_alphabet: [MNEM_TAB; 2] = [MNEM_TAB { mnem: c!("espeak"), value: 1 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut mnem_punct: [MNEM_TAB; 4] = [MNEM_TAB { mnem: c!("none"), value: 1 }, MNEM_TAB { mnem: c!("all"), value: 2 }, MNEM_TAB { mnem: c!("some"), value: 3 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut mnem_capitals: [MNEM_TAB; 5] = [MNEM_TAB { mnem: c!("no"), value: 0 }, MNEM_TAB { mnem: c!("icon"), value: 1 }, MNEM_TAB { mnem: c!("spelling"), value: 2 }, MNEM_TAB { mnem: c!("pitch"), value: 20 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut mnem_interpret_as: [MNEM_TAB; 6] = [MNEM_TAB { mnem: c!("characters"), value: SAYAS_CHARS }, MNEM_TAB { mnem: c!("tts:char"), value: SAYAS_SINGLE_CHARS }, MNEM_TAB { mnem: c!("tts:key"), value: SAYAS_KEY }, MNEM_TAB { mnem: c!("tts:digits"), value: SAYAS_DIGITS }, MNEM_TAB { mnem: c!("telephone"), value: SAYAS_DIGITS1 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut mnem_sayas_format: [MNEM_TAB; 2] = [MNEM_TAB { mnem: c!("glyphs"), value: 1 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut mnem_break: [MNEM_TAB; 7] = [MNEM_TAB { mnem: c!("none"), value: 0 }, MNEM_TAB { mnem: c!("x-weak"), value: 1 }, MNEM_TAB { mnem: c!("weak"), value: 2 }, MNEM_TAB { mnem: c!("medium"), value: 3 }, MNEM_TAB { mnem: c!("strong"), value: 4 }, MNEM_TAB { mnem: c!("x-strong"), value: 5 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut mnem_emphasis: [MNEM_TAB; 6] = [MNEM_TAB { mnem: c!("none"), value: 1 }, MNEM_TAB { mnem: c!("reduced"), value: 2 }, MNEM_TAB { mnem: c!("moderate"), value: 3 }, MNEM_TAB { mnem: c!("strong"), value: 4 }, MNEM_TAB { mnem: c!("x-strong"), value: 5 }, MNEM_TAB { mnem: null_mut(), value: (-1) }];
    static mut prosody_attr: [*mut i8; 5] = [null_mut(), c!("rate"), c!("volume"), c!("pitch"), c!("range")];
    ix = 0;
    'l1: while (ix as u64) < (size_of::<[i8; 40]>() as u64).wrapping_sub(1) {
        let mut c: i32 = 0;
        if (({ let v_: i32 = (*xml_buf.offset(ix as isize)) as i32; c = v_; v_ }) == 0) || (iswspace_portable(c as u16) != 0) {
            break 'l1;
        }
        *a0(&raw mut tag_name).offset(ix as isize) = tolower((c as i8) as i32) as i8;
        ix = ix.wrapping_add(1);
    }
    *a0(&raw mut tag_name).offset(ix as isize) = 0;
    px = xml_buf.offset(ix as isize);
    if (tag_name[0] as i32) == (b'/' as i32) {
        if ({ let v_: i32 = LookupMnem(a0(&raw mut ssmltags), a0(&raw mut tag_name).offset(1)); tag_type = v_; v_ }) != HTML_NOSPACE {
            *outbuf.offset(post(outix, 1) as isize) = b' ' as i8;
        }
        tag_type += SSML_CLOSE;
    } else {
        if ({ let v_: i32 = LookupMnem(a0(&raw mut ssmltags), a0(&raw mut tag_name)); tag_type = v_; v_ }) != HTML_NOSPACE {
            *outbuf.offset(post(outix, 1) as isize) = b' ' as i8;
        }
        if self_closing && ((*a0(&raw mut ignore_if_self_closing).offset(tag_type as isize)) != 0) {
            return 0;
        }
    }
    voice_change_flag = 0;
    ssml_sp = ssml_stack.offset(((*n_ssml_stack) - 1) as isize);
    match tag_type {
        SSML_STYLE => {
            sp = PushParamStack(tag_type, n_param_stack, a0(&raw mut param_stack));
            attr1 = GetSsmlAttribute(px, c!("field"));
            attr2 = GetSsmlAttribute(px, c!("mode"));
            if attrcmp(attr1, c!("punctuation")) == 0 {
                value = attrlookup(attr2, a0(&raw mut mnem_punct));
                (*sp).parameter[espeakPUNCTUATION as usize] = value;
            } else if attrcmp(attr1, c!("capital_letters")) == 0 {
                value = attrlookup(attr2, a0(&raw mut mnem_capitals));
                (*sp).parameter[espeakCAPITALS as usize] = value;
            }
            ProcessParamStack(outbuf, outix, *n_param_stack, a0(&raw mut param_stack), speech_parameters);
        }
        SSML_PROSODY => {
            sp = PushParamStack(tag_type, n_param_stack, a0(&raw mut param_stack));
            param_type = espeakRATE;
            while param_type <= espeakRANGE {
                if !({ let v_: *mut u16 = GetSsmlAttribute(px, *a0(&raw mut prosody_attr).offset(param_type as isize)); attr1 = v_; v_ }).is_null() {
                    SetProsodyParameter(param_type, attr1, sp, a0(&raw mut param_stack), speech_parameters);
                }
                param_type += 1;
            }
            ProcessParamStack(outbuf, outix, *n_param_stack, a0(&raw mut param_stack), speech_parameters);
        }
        SSML_EMPHASIS => {
            sp = PushParamStack(tag_type, n_param_stack, a0(&raw mut param_stack));
            value = 3;
            if !({ let v_: *mut u16 = GetSsmlAttribute(px, c!("level")); attr1 = v_; v_ }).is_null() {
                value = attrlookup(attr1, a0(&raw mut mnem_emphasis));
            }
            if (*translator).langopts.tone_language == 1 {
                static mut emphasis_to_pitch_range: [u8; 6] = [50, 50, 40, 70, 90, 100];
                static mut emphasis_to_volume: [u8; 6] = [100, 100, 70, 110, 135, 150];
                (*sp).parameter[espeakRANGE as usize] = (*a0(&raw mut emphasis_to_pitch_range).offset(value as isize)) as i32;
                (*sp).parameter[espeakVOLUME as usize] = (*a0(&raw mut emphasis_to_volume).offset(value as isize)) as i32;
            } else {
                static mut emphasis_to_volume2: [u8; 6] = [100, 100, 75, 100, 120, 150];
                (*sp).parameter[espeakVOLUME as usize] = (*a0(&raw mut emphasis_to_volume2).offset(value as isize)) as i32;
                (*sp).parameter[espeakEMPHASIS as usize] = value;
            }
            ProcessParamStack(outbuf, outix, *n_param_stack, a0(&raw mut param_stack), speech_parameters);
        }
        42 | 35 | 44 => {
            PopParamStack(tag_type, outbuf, outix, n_param_stack, a0(&raw mut param_stack), speech_parameters);
        }
        SSML_PHONEME => {
            attr1 = GetSsmlAttribute(px, c!("alphabet"));
            attr2 = GetSsmlAttribute(px, c!("ph"));
            value = attrlookup(attr1, a0(&raw mut mnem_phoneme_alphabet));
            if value == 1 {
                *outbuf.offset(post(outix, 1) as isize) = b'[' as i8;
                *outbuf.offset(post(outix, 1) as isize) = b'[' as i8;
                *outix += attrcopy_utf8(outbuf.offset((*outix) as isize), attr2, n_outbuf - (*outix));
                *outbuf.offset(post(outix, 1) as isize) = b']' as i8;
                *outbuf.offset(post(outix, 1) as isize) = b']' as i8;
            }
        }
        SSML_SAYAS => {
            attr1 = GetSsmlAttribute(px, c!("interpret-as"));
            attr2 = GetSsmlAttribute(px, c!("format"));
            attr3 = GetSsmlAttribute(px, c!("detail"));
            value = attrlookup(attr1, a0(&raw mut mnem_interpret_as));
            value2 = attrlookup(attr2, a0(&raw mut mnem_sayas_format));
            if value2 == 1 {
                value = SAYAS_GLYPHS;
            }
            value3 = attrnumber(attr3, 0, 0);
            if value == SAYAS_DIGITS {
                if value3 <= 1 {
                    value = SAYAS_DIGITS1;
                } else {
                    value = SAYAS_DIGITS + value3;
                }
            }
            sprintf(a0(&raw mut buf), c!("%c%dY"), &[V::I(CTRL_EMBEDDED as i64), V::I(value as i64)]);
            strcpy(outbuf.offset((*outix) as isize), a0(&raw mut buf));
            *outix = ((*outix) as u64).wrapping_add(strlen(a0(&raw mut buf))) as i32;
            *sayas_start = *outix;
            *sayas_mode = value;
        }
        36 => {
            if (*sayas_mode) == SAYAS_KEY {
                *outbuf.offset((*outix) as isize) = 0;
                ReplaceKeyName(outbuf, *sayas_start, outix);
            }
            *outbuf.offset(post(outix, 1) as isize) = CTRL_EMBEDDED as i8;
            *outbuf.offset(post(outix, 1) as isize) = b'Y' as i8;
            *sayas_mode = 0;
        }
        SSML_SUB => {
            if !({ let v_: *mut u16 = GetSsmlAttribute(px, c!("alias")); attr1 = v_; v_ }).is_null() {
                *ignore_text = true;
                *outix += attrcopy_utf8(outbuf.offset((*outix) as isize), attr1, n_outbuf - (*outix));
            }
        }
        SSML_IGNORE_TEXT => {
            *ignore_text = true;
        }
        41 | 46 => {
            *ignore_text = false;
        }
        SSML_MARK => {
            if !({ let v_: *mut u16 = GetSsmlAttribute(px, c!("name")); attr1 = v_; v_ }).is_null() {
                attrcopy_utf8(a0(&raw mut buf), attr1, (size_of::<[i8; 160]>() as u64) as i32);
                if ((buf[0] as i32) != 0) && (strcmp(a0(&raw mut skip_marker), a0(&raw mut buf)) == 0) {
                    *clear_skipping_text = true;
                    skip_marker[0] = 0;
                    return CLAUSE_NONE;
                }
                if ({ let v_: i32 = AddNameData(a0(&raw mut buf), 0); index = v_; v_ }) >= 0 {
                    sprintf(a0(&raw mut buf), c!("%c%dM"), &[V::I(CTRL_EMBEDDED as i64), V::I(index as i64)]);
                    strcpy(outbuf.offset((*outix) as isize), a0(&raw mut buf));
                    *outix = ((*outix) as u64).wrapping_add(strlen(a0(&raw mut buf))) as i32;
                }
            }
        }
        SSML_AUDIO => {
            sp = PushParamStack(tag_type, n_param_stack, a0(&raw mut param_stack));
            if !({ let v_: *mut u16 = GetSsmlAttribute(px, c!("src")); attr1 = v_; v_ }).is_null() {
                attrcopy_utf8(a0(&raw mut buf), attr1, (size_of::<[i8; 160]>() as u64) as i32);
                if uri_callback.is_none() {
                    if (!xmlbase.is_null()) && ((buf[0] as i32) != (b'/' as i32)) {
                        let mut fname: [i8; 256] = [0; 256];
                        sprintf(a0(&raw mut fname), c!("%s/%s"), &[arg_(xmlbase), arg_(a0(&raw mut buf))]);
                        index = LoadSoundFile2(a0(&raw mut fname));
                    } else {
                        index = LoadSoundFile2(a0(&raw mut buf));
                    }
                    if index >= 0 {
                        sprintf(a0(&raw mut buf), c!("%c%dI"), &[V::I(CTRL_EMBEDDED as i64), V::I(index as i64)]);
                        strcpy(outbuf.offset((*outix) as isize), a0(&raw mut buf));
                        *outix = ((*outix) as u64).wrapping_add(strlen(a0(&raw mut buf))) as i32;
                        (*sp).parameter[espeakSILENCE as usize] = 1;
                    }
                } else {
                    if ({ let v_: i32 = AddNameData(a0(&raw mut buf), 0); index = v_; v_ }) >= 0 {
                        let mut uri: *mut i8 = null_mut();
                        uri = namedata.offset(index as isize);
                        if uri_callback.unwrap()(1, uri, xmlbase) == 0 {
                            sprintf(a0(&raw mut buf), c!("%c%dU"), &[V::I(CTRL_EMBEDDED as i64), V::I(index as i64)]);
                            strcpy(outbuf.offset((*outix) as isize), a0(&raw mut buf));
                            *outix = ((*outix) as u64).wrapping_add(strlen(a0(&raw mut buf))) as i32;
                            (*sp).parameter[espeakSILENCE as usize] = 1;
                        }
                    }
                }
            }
            ProcessParamStack(outbuf, outix, *n_param_stack, a0(&raw mut param_stack), speech_parameters);
            if self_closing {
                PopParamStack(tag_type, outbuf, outix, n_param_stack, a0(&raw mut param_stack), speech_parameters);
            } else {
                *audio_text = true;
            }
            return CLAUSE_NONE;
        }
        43 => {
            PopParamStack(tag_type, outbuf, outix, n_param_stack, a0(&raw mut param_stack), speech_parameters);
            *audio_text = false;
            return CLAUSE_NONE;
        }
        SSML_BREAK => {
            value = 21;
            terminator = CLAUSE_NONE;
            if !({ let v_: *mut u16 = GetSsmlAttribute(px, c!("strength")); attr1 = v_; v_ }).is_null() {
                static mut break_value: [i32; 6] = [0, 7, 14, 21, 40, 80];
                value = attrlookup(attr1, a0(&raw mut mnem_break));
                if value < 0 {
                    value = 2;
                }
                if value < 3 {
                    sprintf(outbuf.offset((*outix) as isize), c!("%c%dB"), &[V::I(CTRL_EMBEDDED as i64), V::I(value as i64)]);
                    *outix += 3;
                    terminator = 0;
                }
                value = *a0(&raw mut break_value).offset(value as isize);
            }
            if !({ let v_: *mut u16 = GetSsmlAttribute(px, c!("time")); attr2 = v_; v_ }).is_null() {
                value2 = attrnumber(attr2, 0, 1);
                value2 = (value2 * (*speech_parameters.offset(espeakSSML_BREAK_MUL as isize))) / 100;
                let mut wpm: i32 = *speech_parameters.offset(espeakRATE as isize);
                espeak_SetParameter(espeakRATE, wpm, 0);
                value = (value2 * 256) / (speed.clause_pause_factor * 10);
                if value < 200 {
                    value = (value2 * 256) / (speed.pause_factor * 10);
                }
                if terminator == 0 {
                    terminator = CLAUSE_NONE;
                }
            }
            if terminator != 0 {
                if value > 0xfff {
                    value = value / 32;
                    if value > 0xfff {
                        value = 0xfff;
                    }
                    terminator |= CLAUSE_PAUSE_LONG;
                }
                return terminator + value;
            }
        }
        SSML_SPEAK => {
            if !({ let v_: *mut u16 = GetSsmlAttribute(px, c!("xml:base")); attr1 = v_; v_ }).is_null() {
                attrcopy_utf8(a0(&raw mut buf), attr1, (size_of::<[i8; 160]>() as u64) as i32);
                if ({ let v_: i32 = AddNameData(a0(&raw mut buf), 0); index = v_; v_ }) >= 0 {
                    xmlbase = namedata.offset(index as isize);
                }
            }
            if GetVoiceAttributes(px, tag_type, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name) == 0 {
                return 0;
            }
            return CLAUSE_VOICE;
        }
        SSML_VOICE => {
            if GetVoiceAttributes(px, tag_type, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name) == 0 {
                return 0;
            }
            return CLAUSE_VOICE;
        }
        33 => {
            while ((*n_ssml_stack) > 1) && ((*ssml_stack.offset(((*n_ssml_stack) - 1) as isize)).tag_type != SSML_SPEAK) {
                *n_ssml_stack -= 1;
            }
            return CLAUSE_PERIOD + GetVoiceAttributes(px, tag_type, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name);
        }
        34 => {
            while ((*n_ssml_stack) > 1) && ((*ssml_stack.offset(((*n_ssml_stack) - 1) as isize)).tag_type != SSML_VOICE) {
                *n_ssml_stack -= 1;
            }
            terminator = 0;
            return terminator + GetVoiceAttributes(px, tag_type, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name);
        }
        HTML_BREAK | 47 => {
            return CLAUSE_COLON;
        }
        SSML_SENTENCE => {
            if (*ssml_sp).tag_type == SSML_SENTENCE {
                voice_change_flag = GetVoiceAttributes(px, SSML_SENTENCE + SSML_CLOSE, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name);
            }
            voice_change_flag |= GetVoiceAttributes(px, tag_type, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name);
            return CLAUSE_PARAGRAPH + voice_change_flag;
        }
        SSML_PARAGRAPH => {
            if (*ssml_sp).tag_type == SSML_SENTENCE {
                voice_change_flag = GetVoiceAttributes(px, SSML_SENTENCE + SSML_CLOSE, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name);
            }
            if (*ssml_sp).tag_type == SSML_PARAGRAPH {
                voice_change_flag |= GetVoiceAttributes(px, SSML_PARAGRAPH + SSML_CLOSE, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name);
            }
            voice_change_flag |= GetVoiceAttributes(px, tag_type, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name);
            return CLAUSE_PARAGRAPH + voice_change_flag;
        }
        38 => {
            if (*ssml_sp).tag_type == SSML_SENTENCE {
                voice_change_flag = GetVoiceAttributes(px, tag_type, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name);
            }
            return CLAUSE_PERIOD + voice_change_flag;
        }
        39 => {
            if ((*ssml_sp).tag_type == SSML_SENTENCE) || ((*ssml_sp).tag_type == SSML_PARAGRAPH) {
                return GetVoiceAttributes(px, tag_type, ssml_sp, ssml_stack, *n_ssml_stack, current_voice_id, base_voice, base_voice_variant_name) + CLAUSE_PARAGRAPH;
            }
            return CLAUSE_PARAGRAPH;
        }
        _ => {}
    }
    return 0;
}

/// ssml.cpp:982
pub unsafe fn espeak_SetUriCallback(mut UriCallback: Option<unsafe fn(i32, *mut i8, *mut i8) -> i32>) {
    uri_callback = UriCallback;
}

/// ssml.cpp:998
pub unsafe fn ParseSsmlReference(mut ref_: *mut i8, mut c1: *mut i32, mut c2: *mut i32) -> i32 {
    if ((*ref_.offset(0)) as i32) == (b'#' as i32) {
        if ((*ref_.offset(1)) as i32) == (b'x' as i32) {
            return sscanf(ref_.offset(2), c!("%x"), &[arg_(c1)]);
        } else {
            return sscanf(ref_.offset(1), c!("%d"), &[arg_(c1)]);
        }
    } else {
        let mut found: i32 = 0;
        if ({ let v_: i32 = LookupMnem(a0(&raw mut xml_entity_mnemonics), ref_); found = v_; v_ }) != (-1) {
            *c1 = found;
            if (*c2) == 0 {
                *c2 = b' ' as i32;
            }
            return found;
        }
    }
    return -1;
}
