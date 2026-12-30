// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/readclause.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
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

const N_SSML_STACK: i32 = 20;
const ESPEAKNG_CLAUSE_TYPE_PROPERTY_MASK: u64 = 0xfff0000000000000;
const N_XML_BUF: i32 = 500;
const N_XML_BUF2: i32 = 20;
static mut xmlbase: *mut i8 = c!("");
static mut namedata_ix: i32 = 0;
static mut n_namedata: i32 = 0;
pub static mut namedata: *mut i8 = null_mut();
static mut ungot_char2: i32 = 0;
pub static mut p_decoder: *mut espeak_ng_TEXT_DECODER_ = null_mut();
static mut ungot_char: i32 = 0;
static mut ignore_text: bool = false;
static mut audio_text: bool = false;
static mut clear_skipping_text: bool = false;
pub static mut count_characters: i32 = 0;
static mut sayas_mode: i32 = 0;
static mut sayas_start: i32 = 0;
static mut n_ssml_stack: i32 = 0;
static mut ssml_stack: [SSML_STACK; 20] = [zeroed(); 20];
static mut base_voice: espeak_VOICE = zeroed();
static mut base_voice_variant_name: [i8; 40] = [0; 40];
static mut current_voice_id: [i8; 40] = [0; 40];
static mut n_param_stack: i32 = 0;
pub static mut param_stack: [PARAM_STACK; 20] = [zeroed(); 20];
static mut speech_parameters: [i32; 15] = [0; 15];
pub static mut saved_parameters: [i32; 15] = [0; 15];

/// readclause.cpp:89
pub unsafe fn clause_type_from_codepoint(mut c: u32) -> i32 {
    let mut cat: i32 = ucd_lookup_category(c);
    let mut props: u64 = ucd_properties(c, cat);
    match props & ESPEAKNG_CLAUSE_TYPE_PROPERTY_MASK {
        ESPEAKNG_PROPERTY_FULL_STOP => {
            return CLAUSE_PERIOD;
        }
        9241386435364257792 => {
            return CLAUSE_PERIOD | CLAUSE_OPTIONAL_SPACE_AFTER;
        }
        ESPEAKNG_PROPERTY_QUESTION_MARK => {
            return CLAUSE_QUESTION;
        }
        4629700416936869888 => {
            return CLAUSE_QUESTION | CLAUSE_OPTIONAL_SPACE_AFTER;
        }
        4620693217682128896 => {
            return CLAUSE_QUESTION | CLAUSE_PUNCTUATION_IN_WORD;
        }
        ESPEAKNG_PROPERTY_EXCLAMATION_MARK => {
            return CLAUSE_EXCLAMATION;
        }
        2323857407723175936 => {
            return CLAUSE_EXCLAMATION | CLAUSE_OPTIONAL_SPACE_AFTER;
        }
        2314850208468434944 => {
            return CLAUSE_EXCLAMATION | CLAUSE_PUNCTUATION_IN_WORD;
        }
        ESPEAKNG_PROPERTY_COMMA => {
            return CLAUSE_COMMA;
        }
        1170935903116328960 => {
            return CLAUSE_COMMA | CLAUSE_OPTIONAL_SPACE_AFTER;
        }
        ESPEAKNG_PROPERTY_COLON => {
            return CLAUSE_COLON;
        }
        594475150812905472 => {
            return CLAUSE_COLON | CLAUSE_OPTIONAL_SPACE_AFTER;
        }
        ESPEAKNG_PROPERTY_SEMI_COLON | ESPEAKNG_PROPERTY_EXTENDED_DASH => {
            return CLAUSE_SEMICOLON;
        }
        306244774661193728 | 4634204016564240384 | 2328361007350546432 => {
            return CLAUSE_SEMICOLON | CLAUSE_OPTIONAL_SPACE_AFTER;
        }
        ESPEAKNG_PROPERTY_ELLIPSIS => {
            return (CLAUSE_SEMICOLON | CLAUSE_SPEAK_PUNCTUATION_NAME) | CLAUSE_OPTIONAL_SPACE_AFTER;
        }
        ESPEAKNG_PROPERTY_PARAGRAPH_SEPARATOR => {
            return CLAUSE_PARAGRAPH;
        }
        _ => {}
    }
    return CLAUSE_NONE;
}

/// readclause.cpp:136
unsafe fn IsRomanU(mut c: u32) -> i32 {
    if (((c == (b'I' as u32)) || (c == (b'V' as u32))) || (c == (b'X' as u32))) || (c == (b'L' as u32)) {
        return 1;
    }
    return 0;
}

/// readclause.cpp:143
pub unsafe fn Eof() -> i32 {
    if ungot_char != 0 {
        return 0;
    }
    return text_decoder_eof(p_decoder);
}

/// readclause.cpp:151
unsafe fn GetC() -> i32 {
    let mut c1: i32 = 0;
    if ({ let v_: i32 = ungot_char; c1 = v_; v_ }) != 0 {
        ungot_char = 0;
        return c1;
    }
    count_characters += 1;
    return text_decoder_getc(p_decoder) as i32;
}

/// readclause.cpp:164
unsafe fn UngetC(mut c: i32) {
    ungot_char = c;
}

/// readclause.cpp:169
pub unsafe fn WordToString2(mut buf: *mut i8, mut word: u32) -> *mut i8 {
    let mut ix: i32 = 0;
    let mut p: *mut i8 = null_mut();
    p = buf;
    ix = 3;
    while ix >= 0 {
        if (({ let v_: i8 = (word >> (ix * 8)) as i8; *p = v_; v_ }) as i32) != 0 {
            p = p.offset(1);
        }
        ix -= 1;
    }
    *p = 0;
    return buf;
}

/// readclause.cpp:184
unsafe fn LookupSpecial(mut tr: *mut Translator, mut string: *mut i8, mut text_out: *mut i8) -> *mut i8 {
    let mut flags: [u32; 2] = [0; 2];
    let mut phonemes: [i8; 55] = [0; 55];
    let mut string1: *mut i8 = string;
    flags[0] = ({ let v_: u32 = 0; flags[1] = v_; v_ });
    if LookupDictList(tr, &raw mut string1, a0(&raw mut phonemes), a0(&raw mut flags), 0, null_mut()) != 0 {
        DecodeWithPhonemeMode(text_out, a0(&raw mut phonemes), tr, null_mut(), a0(&raw mut flags));
        return text_out;
    }
    return null_mut();
}

/// readclause.cpp:198
unsafe fn LookupCharName(mut buf: *mut i8, mut tr: *mut Translator, mut c: i32, mut only: bool) -> *mut i8 {
    let mut ix: i32 = 0;
    let mut flags: [u32; 2] = [0; 2];
    let mut single_letter: [i8; 24] = [0; 24];
    let mut phonemes: [i8; 60] = [0; 60];
    let mut lang_name: *mut i8 = null_mut();
    let mut string: *mut i8 = null_mut();
    *buf.offset(0) = 0;
    flags[0] = 0;
    flags[1] = 0;
    single_letter[0] = 0;
    single_letter[1] = b'_' as i8;
    ix = utf8_out(c as u32, a0(&raw mut single_letter).offset(2));
    *a0(&raw mut single_letter).offset((2 + ix) as isize) = 0;
    if only == true {
        string = a0(&raw mut single_letter).offset(2);
        LookupDictList(tr, &raw mut string, a0(&raw mut phonemes), a0(&raw mut flags), 0, null_mut());
    }
    if only == false {
        string = a0(&raw mut single_letter).offset(1);
        if LookupDictList(tr, &raw mut string, a0(&raw mut phonemes), a0(&raw mut flags), 0, null_mut()) == 0 {
            string = a0(&raw mut single_letter).offset(2);
            if LookupDictList(tr, &raw mut string, a0(&raw mut phonemes), a0(&raw mut flags), 0, null_mut()) == 0 {
                single_letter[1] = b' ' as i8;
                TranslateRules(tr, a0(&raw mut single_letter).offset(2), a0(&raw mut phonemes), (size_of::<[i8; 60]>() as u64) as i32, null_mut(), 0, null_mut());
            }
        }
        if (((phonemes[0] as i32) == 0) || ((phonemes[0] as i32) == phonSWITCH)) && ((*tr).translator_name != (((b'e' as i32) << 8) + (b'n' as i32))) {
            SetTranslator2(c!("en"));
            string = a0(&raw mut single_letter).offset(1);
            single_letter[1] = b'_' as i8;
            if LookupDictList(translator2, &raw mut string, a0(&raw mut phonemes), a0(&raw mut flags), 0, null_mut()) == 0 {
                string = a0(&raw mut single_letter).offset(2);
                LookupDictList(translator2, &raw mut string, a0(&raw mut phonemes), a0(&raw mut flags), 0, null_mut());
            }
            if phonemes[0] != 0 {
                lang_name = c!("en");
            } else {
                SelectPhonemeTable((*voice).phoneme_tab_ix);
            }
        }
    }
    if phonemes[0] != 0 {
        if !lang_name.is_null() {
            DecodeWithPhonemeMode(buf, a0(&raw mut phonemes), tr, translator2, a0(&raw mut flags));
            SelectPhonemeTable((*voice).phoneme_tab_ix);
        } else {
            DecodeWithPhonemeMode(buf, a0(&raw mut phonemes), tr, null_mut(), a0(&raw mut flags));
        }
    } else if only == false {
        strcpy(buf, b"[\x02(X1)(X1)(X1)]]\0".as_ptr() as *mut i8);
    }
    return buf;
}

/// readclause.cpp:264
unsafe fn AnnouncePunctuation(mut tr: *mut Translator, mut c1: i32, mut c2_ptr: *mut i32, mut output: *mut i8, mut bufix: *mut i32, mut end_clause: i32) -> i32 {
    let mut punctname: *mut i8 = null_mut();
    let mut soundicon: i32 = 0;
    let mut attributes: i32 = 0;
    let mut short_pause: i32 = 0;
    let mut c2: i32 = 0;
    let mut len: i32 = 0;
    let mut bufix1: i32 = 0;
    let mut buf: [i8; 200] = [0; 200];
    let mut ph_buf: [i8; 30] = [0; 30];
    let mut cn_buf: [i8; 60] = [0; 60];
    c2 = *c2_ptr;
    buf[0] = 0;
    if ({ let v_: i32 = LookupSoundicon(c1); soundicon = v_; v_ }) >= 0 {
        sprintf(a0(&raw mut buf), b"\x01%dI \0".as_ptr() as *mut i8, &[V::I(soundicon as i64)]);
        UngetC(c2);
    } else {
        if ((c1 == (b'.' as i32)) && (end_clause != 0)) && (c2 != (b'.' as i32)) {
            if !(LookupSpecial(tr, c!("_.p"), a0(&raw mut ph_buf))).is_null() {
                punctname = a0(&raw mut ph_buf);
            }
        }
        if punctname.is_null() {
            punctname = LookupCharName(a0(&raw mut cn_buf), tr, c1, false);
        }
        if punctname.is_null() {
            return -1;
        }
        if (((*bufix) == 0) || (end_clause == 0)) || (((*tr).langopts.param[LOPT_ANNOUNCE_PUNCT as usize] & 2) != 0) {
            let mut punct_count: i32 = 1;
            while ((Eof() == 0) && (c2 == c1)) && (c1 != (b'<' as i32)) {
                punct_count += 1;
                c2 = GetC();
            }
            *c2_ptr = c2;
            if end_clause != 0 {
                UngetC(c2);
            }
            if punct_count == 1 {
                sprintf(a0(&raw mut buf), c!(" %s"), &[arg_(punctname)]);
            } else if punct_count < 4 {
                buf[0] = 0;
                if embedded_value[EMBED_S as usize] < 300 {
                    sprintf(a0(&raw mut buf), b"\x01+10S\0".as_ptr() as *mut i8, &[]);
                }
                let mut buf2: [i8; 80] = [0; 80];
                while post(&raw mut punct_count, -1) > 0 {
                    sprintf(a0(&raw mut buf2), c!(" %s"), &[arg_(punctname)]);
                    strcat(a0(&raw mut buf), a0(&raw mut buf2));
                }
                if embedded_value[EMBED_S as usize] < 300 {
                    sprintf(a0(&raw mut buf2), b" \x01-10S\0".as_ptr() as *mut i8, &[]);
                    strcat(a0(&raw mut buf), a0(&raw mut buf2));
                }
            } else {
                sprintf(a0(&raw mut buf), c!(" %s %d %s"), &[arg_(punctname), V::I(punct_count as i64), arg_(punctname)]);
            }
        } else {
            ungot_char2 = c1;
            TerminateBufWithSpaceAndZero(a0(&raw mut buf), 0, &raw mut c2);
        }
    }
    bufix1 = *bufix;
    len = strlen(a0(&raw mut buf)) as i32;
    strcpy(output.offset((*bufix) as isize), a0(&raw mut buf));
    *bufix += len;
    if end_clause == 0 {
        return -1;
    }
    if c1 == (b'-' as i32) {
        return CLAUSE_NONE;
    }
    attributes = clause_type_from_codepoint(c1 as u32);
    short_pause = CLAUSE_SHORTFALL;
    if (attributes & CLAUSE_INTONATION_TYPE) == 0x1000 {
        short_pause = CLAUSE_SHORTCOMMA;
    }
    if (bufix1 > 0) && (((*tr).langopts.param[LOPT_ANNOUNCE_PUNCT as usize] & 2) == 0) {
        if (attributes & (!CLAUSE_OPTIONAL_SPACE_AFTER)) == CLAUSE_SEMICOLON {
            return CLAUSE_SHORTFALL;
        }
        return short_pause;
    }
    if (attributes & CLAUSE_TYPE_SENTENCE) != 0 {
        return attributes;
    }
    return short_pause;
}

/// readclause.cpp:367
pub unsafe fn AddNameData(mut name: *mut i8, mut wide: i32) -> i32 {
    let mut ix: i32 = 0;
    let mut len: i32 = 0;
    if wide != 0 {
        len = ((wcslen(name as *mut u16)).wrapping_add(1)).wrapping_mul(size_of::<u16>() as u64) as i32;
        n_namedata = (((n_namedata as u64).wrapping_add(size_of::<u16>() as u64)).wrapping_sub(1) % (size_of::<u16>() as u64)) as i32;
    } else {
        len = (strlen(name)).wrapping_add(1) as i32;
    }
    if (namedata_ix + len) >= n_namedata {
        let mut vp: *mut u8 = null_mut();
        if ({ let v_: *mut u8 = realloc(namedata as *mut u8, ((namedata_ix + len) + 1000) as u64); vp = v_; v_ }).is_null() {
            return -1;
        }
        namedata = vp as *mut i8;
        n_namedata = (namedata_ix + len) + 1000;
    }
    memcpy(namedata.offset(({ let v_: i32 = namedata_ix; ix = v_; v_ }) as isize) as *mut u8, name as *mut u8, len as u64);
    namedata_ix += len;
    return ix;
}

/// readclause.cpp:396
pub unsafe fn SetVoiceStack(mut v: *mut espeak_VOICE, mut variant_name: *mut i8) {
    let mut sp: *mut SSML_STACK = null_mut();
    sp = a0(&raw mut ssml_stack).offset(0);
    if v.is_null() {
        memset(sp as *mut u8, 0, size_of::<SSML_STACK>() as u64);
        return;
    }
    if !((*v).languages).is_null() {
        strcpy(a0(&raw mut (*sp).language), (*v).languages);
    }
    if !((*v).name).is_null() {
        strncpy0(a0(&raw mut (*sp).voice_name), (*v).name, (size_of::<[i8; 40]>() as u64) as i32);
    }
    (*sp).voice_variant_number = (*v).variant as i32;
    (*sp).voice_age = (*v).age as i32;
    (*sp).voice_gender = (*v).gender as i32;
    if ((((*variant_name.offset(0)) as i32) == (b'!' as i32)) && (((*variant_name.offset(1)) as i32) == (b'v' as i32))) && (((*variant_name.offset(2)) as i32) == (PATHSEP as i32)) {
        variant_name = variant_name.offset(3);
    }
    strncpy0(a0(&raw mut base_voice_variant_name), variant_name, (size_of::<[i8; 40]>() as u64) as i32);
    memcpy((&raw mut base_voice) as *mut u8, espeak_GetCurrentVoice() as *mut u8, size_of::<espeak_VOICE>() as u64);
}

/// readclause.cpp:419
unsafe fn RemoveChar(mut p: *mut i8) {
    let mut c: i32 = 0;
    memset(p as *mut u8, b' ' as i32, utf8_in(&raw mut c, p) as u64);
}

/// readclause.cpp:427
unsafe fn lookupwchar2(mut list: *mut u16, mut c: i32) -> i32 {
    let mut ix: i32 = 0;
    ix = 0;
    while ((*list.offset(ix as isize)) as i32) != 0 {
        if ((*list.offset(ix as isize)) as i32) == c {
            return (*list.offset((ix + 1) as isize)) as i32;
        }
        ix += 2;
    }
    return 0;
}

/// readclause.cpp:441
unsafe fn IgnoreOrReplaceChar(mut tr: *mut Translator, mut c1: *mut i32) -> bool {
    let mut i: i32 = 0;
    if ({ let v_: i32 = lookupwchar2((*tr).chars_ignore, *c1); i = v_; v_ }) != 0 {
        if i == 1 {
            return true;
        }
        *c1 = i;
    }
    return false;
}

/// readclause.cpp:453
unsafe fn CheckPhonemeMode(mut optionPhonemeInput: i32, mut phoneme_mode: i32, mut c1: i32, mut c2: i32) -> i32 {
    if optionPhonemeInput != 0 {
        if phoneme_mode > 0 {
            phoneme_mode -= 1;
        } else if (c1 == (b'[' as i32)) && (c2 == (b'[' as i32)) {
            phoneme_mode = -1;
        } else if (c1 == (b']' as i32)) && (c2 == (b']' as i32)) {
            phoneme_mode = 2;
        }
    }
    return phoneme_mode;
}

/// readclause.cpp:466
pub unsafe fn ReadClause(mut tr: *mut Translator, mut buf: *mut i8, mut charix: *mut i16, mut charix_top: *mut i32, mut n_buf: i32, mut tone_type: *mut i32, mut voice_change: *mut i8) -> i32 {
    let mut c1: i32 = b' ' as i32;
    let mut c2: i32 = 0;
    let mut cprev: i32 = b' ' as i32;
    let mut c_next: i32 = 0;
    let mut parag: i32 = 0;
    let mut ix: i32 = 0;
    let mut j: i32 = 0;
    let mut nl_count: i32 = 0;
    let mut linelength: i32 = 0;
    let mut phoneme_mode: i32 = 0;
    let mut n_xml_buf: i32 = 0;
    let mut terminator: i32 = 0;
    let mut any_alnum: bool = false;
    let mut punct_data: i32 = 0;
    let mut is_end_clause: bool = false;
    let mut announced_punctuation: i32 = 0;
    let mut stressed_word: bool = false;
    let mut end_clause_after_tag: i32 = 0;
    let mut end_clause_index: i32 = 0;
    let mut xml_buf: [u16; 501] = [0; 501];
    let mut xml_buf2: [i8; 22] = [0; 22];
    static mut ungot_string: [i8; 24] = [0; 24];
    static mut ungot_string_ix: i32 = (-1);
    if clear_skipping_text {
        skipping_text = false;
        clear_skipping_text = false;
    }
    (*tr).phonemes_repeat_count = 0;
    (*tr).clause_upper_count = 0;
    (*tr).clause_lower_count = 0;
    *tone_type = 0;
    *voice_change = 0;
    if ungot_char2 != 0 {
        c2 = ungot_char2;
    } else if Eof() != 0 {
        c2 = 0;
    } else {
        c2 = GetC();
    }
    'l1: while (((Eof() == 0) || (ungot_char != 0)) || (ungot_char2 != 0)) || (ungot_string_ix >= 0) {
        if iswalnum_portable(c1 as u16) == 0 {
            if (end_character_position > 0) && (count_characters > end_character_position) {
                return CLAUSE_EOF;
            }
            if (skip_characters > 0) && (count_characters >= skip_characters) {
                clear_skipping_text = true;
                skip_characters = 0;
                UngetC(c2);
                return CLAUSE_NONE;
            }
        }
        let mut cprev2: i32 = cprev;
        cprev = c1;
        c1 = c2;
        if ungot_string_ix >= 0 {
            if ((*a0(&raw mut ungot_string).offset(ungot_string_ix as isize)) as i32) == 0 {
                ungot_string_ix = -1;
            }
        }
        if (ungot_string_ix == 0) && (ungot_char2 == 0) {
            c1 = (*a0(&raw mut ungot_string).offset(post(&raw mut ungot_string_ix, 1) as isize)) as i32;
        }
        if ungot_string_ix >= 0 {
            c2 = (*a0(&raw mut ungot_string).offset(post(&raw mut ungot_string_ix, 1) as isize)) as i32;
        } else if Eof() != 0 {
            c2 = b' ' as i32;
        } else {
            c2 = GetC();
        }
        ungot_char2 = 0;
        if (option_ssml != 0) && (phoneme_mode == 0) {
            if (c1 == (b'&' as i32)) && ((c2 == (b'#' as i32)) || ((c2 >= (b'a' as i32)) && (c2 <= (b'z' as i32)))) {
                n_xml_buf = 0;
                c1 = c2;
                while ((Eof() == 0) && ((iswalnum_portable(c1 as u16) != 0) || (c1 == (b'#' as i32)))) && (n_xml_buf < N_XML_BUF2) {
                    *a0(&raw mut xml_buf2).offset(post(&raw mut n_xml_buf, 1) as isize) = c1 as i8;
                    c1 = GetC();
                }
                *a0(&raw mut xml_buf2).offset(n_xml_buf as isize) = 0;
                if Eof() != 0 {
                    c2 = 0;
                } else {
                    c2 = GetC();
                }
                sprintf(a0(&raw mut ungot_string), c!("%s%c%c"), &[arg_(a0(&raw mut xml_buf2).offset(0)), V::I(c1 as i64), V::I(c2 as i64)]);
                let mut found: i32 = -1;
                if c1 == (b';' as i32) {
                    found = ParseSsmlReference(a0(&raw mut xml_buf2), &raw mut c1, &raw mut c2);
                }
                if found <= 0 {
                    ungot_string_ix = 0;
                    c1 = b'&' as i32;
                    c2 = b' ' as i32;
                }
                if (c1 <= 0x20) && ((sayas_mode == SAYAS_SINGLE_CHARS) || (sayas_mode == SAYAS_KEY)) {
                    c1 += 0xe000;
                }
            } else if c1 == (b'<' as i32) {
                if (((c2 == (b'/' as i32)) || (iswalpha_portable(c2 as u16) != 0)) || (c2 == (b'!' as i32))) || (c2 == (b'?' as i32)) {
                    if ix > (n_buf - 20) {
                        ungot_char2 = c1;
                        TerminateBufWithSpaceAndZero(buf, ix, &raw mut c2);
                        return CLAUSE_NONE;
                    }
                    n_xml_buf = 0;
                    c1 = c2;
                    while ((Eof() == 0) && (c1 != (b'>' as i32))) && (n_xml_buf < N_XML_BUF) {
                        *a0(&raw mut xml_buf).offset(post(&raw mut n_xml_buf, 1) as isize) = c1 as u16;
                        c1 = GetC();
                    }
                    *a0(&raw mut xml_buf).offset(n_xml_buf as isize) = 0;
                    c2 = b' ' as i32;
                    terminator = ProcessSsmlTag(a0(&raw mut xml_buf), buf, &raw mut ix, n_buf, xmlbase, &raw mut audio_text, a0(&raw mut current_voice_id), &raw mut base_voice, a0(&raw mut base_voice_variant_name), &raw mut ignore_text, &raw mut clear_skipping_text, &raw mut sayas_mode, &raw mut sayas_start, a0(&raw mut ssml_stack), &raw mut n_ssml_stack, &raw mut n_param_stack, a0(&raw mut speech_parameters));
                    if terminator != 0 {
                        TerminateBufWithSpaceAndZero(buf, ix, null_mut());
                        if (terminator & CLAUSE_TYPE_VOICE_CHANGE) != 0 {
                            strcpy(voice_change, a0(&raw mut current_voice_id));
                        }
                        return terminator;
                    }
                    c1 = b' ' as i32;
                    if Eof() == 0 {
                        c2 = GetC();
                    }
                    continue 'l1;
                }
            }
        }
        if ignore_text {
            continue 'l1;
        }
        if (c2 == 10) && (option_linelength == (-1)) {
            if ({ let v_: i32 = clause_type_from_codepoint(c1 as u32); terminator = v_; v_ }) == CLAUSE_NONE {
                *charix.offset(ix as isize) = (count_characters - clause_start_char) as i16;
                *charix_top = ix;
                ix += utf8_out(c1 as u32, buf.offset(ix as isize));
                terminator = CLAUSE_PERIOD;
            }
            TerminateBufWithSpaceAndZero(buf, ix, null_mut());
            return terminator;
        }
        if c1 == CTRL_EMBEDDED {
            if c2 == (b'V' as i32) {
                *buf.offset(post(&raw mut ix, 1) as isize) = 0;
                while ((Eof() == 0) && (iswspace_portable(({ let v_: i32 = GetC(); c1 = v_; v_ }) as u16) == 0)) && (ix < (n_buf - 1)) {
                    *buf.offset(post(&raw mut ix, 1) as isize) = c1 as i8;
                }
                *buf.offset(post(&raw mut ix, 1) as isize) = 0;
                return CLAUSE_VOICE;
            } else if c2 == (b'B' as i32) {
                strcpy(buf.offset(ix as isize), c!("   "));
                ix += 3;
                if (Eof() == 0) && (({ let v_: i32 = GetC(); c2 = v_; v_ }) == (b'0' as i32)) {
                    option_punctuation = 0;
                } else {
                    option_punctuation = 1;
                    option_punctlist[0] = 0;
                    if c2 != (b'1' as i32) {
                        j = 0;
                        while ((Eof() == 0) && (iswspace_portable(c2 as u16) == 0)) && (j < (N_PUNCTLIST - 1)) {
                            *a0(&raw mut option_punctlist).offset(post(&raw mut j, 1) as isize) = c2 as u16;
                            c2 = GetC();
                            *buf.offset(post(&raw mut ix, 1) as isize) = b' ' as i8;
                        }
                        *a0(&raw mut option_punctlist).offset(j as isize) = 0;
                        option_punctuation = 2;
                    }
                }
                if Eof() == 0 {
                    c2 = GetC();
                }
                continue 'l1;
            }
        }
        linelength += 1;
        if IgnoreOrReplaceChar(tr, &raw mut c1) == true {
            continue 'l1;
        }
        if iswalnum_portable(c1 as u16) != 0 {
            any_alnum = true;
        } else {
            if stressed_word {
                stressed_word = false;
                c1 = CHAR_EMPHASIS;
                UngetC(c2);
                c2 = b' ' as i32;
            }
            if c1 == 0xf0b {
                c1 = b' ' as i32;
            }
            if c1 == 0xd4d {
                if c2 == 0x200d {
                    c1 = 0xd4e;
                }
            }
        }
        if iswupper_portable(c1 as u16) != 0 {
            (*tr).clause_upper_count += 1;
            if ((option_capitals == 2) && (sayas_mode == 0)) && (iswupper_portable(cprev as u16) == 0) {
                let mut text_buf: [i8; 30] = [0; 30];
                if !(LookupSpecial(tr, c!("_cap"), a0(&raw mut text_buf))).is_null() {
                    j = strlen(a0(&raw mut text_buf)) as i32;
                    if (ix + j) < n_buf {
                        strcpy(buf.offset(ix as isize), a0(&raw mut text_buf));
                        ix += j;
                    }
                }
            }
        } else if iswalpha_portable(c1 as u16) != 0 {
            (*tr).clause_lower_count += 1;
        }
        phoneme_mode = CheckPhonemeMode(option_phoneme_input, phoneme_mode, c1, c2);
        if c1 == 10 {
            parag = 0;
            while (Eof() == 0) && (iswspace_portable(c2 as u16) != 0) {
                if c2 == 10 {
                    parag += 1;
                }
                c2 = GetC();
            }
            if parag > 0 {
                if end_clause_after_tag != 0 {
                    RemoveChar(buf.offset(end_clause_index as isize));
                }
                TerminateBufWithSpaceAndZero(buf, ix, &raw mut c2);
                if parag > 3 {
                    parag = 3;
                }
                if option_ssml != 0 {
                    parag = 1;
                }
                return (CLAUSE_PARAGRAPH - 30) + (30 * parag);
            }
            if linelength <= option_linelength {
                TerminateBufWithSpaceAndZero(buf, ix, &raw mut c2);
                return CLAUSE_COLON;
            }
            linelength = 0;
        }
        announced_punctuation = 0;
        if (phoneme_mode == 0) && (sayas_mode == 0) {
            is_end_clause = false;
            if end_clause_after_tag != 0 {
                if iswspace_portable(c1 as u16) == 0 {
                    if (IsAlpha(c1 as u32) == 0) || (iswlower_portable(c1 as u16) == 0) {
                        ungot_char2 = c1;
                        TerminateBufWithSpaceAndZero(buf, end_clause_index, &raw mut c2);
                        return end_clause_after_tag;
                    }
                    end_clause_after_tag = 0;
                }
            }
            if (c1 == (b'.' as i32)) && (c2 == (b'.' as i32)) {
                while (Eof() == 0) && (({ let v_: i32 = GetC(); c_next = v_; v_ }) == (b'.' as i32)) {
                    c1 = 0x2026;
                    c2 = b' ' as i32;
                }
                if c1 == 0x2026 {
                    c2 = c_next;
                } else {
                    UngetC(c_next);
                }
            }
            punct_data = 0;
            if ({ let v_: i32 = clause_type_from_codepoint(c1 as u32); punct_data = v_; v_ }) != CLAUSE_NONE {
                if (punct_data & (CLAUSE_QUESTION | CLAUSE_EXCLAMATION)) != 0 {
                    while (Eof() == 0) && ((clause_type_from_codepoint(c2 as u32) & (CLAUSE_QUESTION | CLAUSE_EXCLAMATION)) != 0) {
                        c_next = GetC();
                        c2 = c_next;
                    }
                }
                if (punct_data & CLAUSE_PUNCTUATION_IN_WORD) != 0 {
                    stressed_word = true;
                    *tone_type = (punct_data >> 12) & 0xf;
                    continue 'l1;
                }
                if (((((iswspace_portable(c2 as u16) != 0) || ((punct_data & CLAUSE_OPTIONAL_SPACE_AFTER) != 0)) || (IsBracket(c2) != 0)) || (c2 == (b'?' as i32))) || (Eof() != 0)) || (c2 == CTRL_EMBEDDED) {
                    is_end_clause = true;
                }
            }
            if c1 == (0xe000 + (b'<' as i32)) {
                c1 = b'<' as i32;
            }
            if ((option_punctuation != 0) && (iswpunct_portable(c1 as u16) != 0)) && (audio_text == false) {
                if (option_punctuation == 1) || (!(wcschr(a0(&raw mut option_punctlist), c1 as u16)).is_null()) {
                    (*tr).phonemes_repeat_count = 0;
                    if ({ let v_: i32 = AnnouncePunctuation(tr, c1, &raw mut c2, buf, &raw mut ix, is_end_clause as i32); terminator = v_; v_ }) >= 0 {
                        return terminator;
                    }
                    announced_punctuation = c1;
                }
            }
            if ((punct_data & CLAUSE_SPEAK_PUNCTUATION_NAME) != 0) && (announced_punctuation == 0) {
                let mut p2: *mut i8 = null_mut();
                p2 = buf.offset(ix as isize);
                let mut cn_buf: [i8; 60] = [0; 60];
                sprintf(p2, c!("%s"), &[arg_(LookupCharName(a0(&raw mut cn_buf), tr, c1, true))]);
                if ((*p2.offset(0)) as i32) != 0 {
                    ix = (ix as u64).wrapping_add(strlen(p2)) as i32;
                    announced_punctuation = c1;
                    punct_data = punct_data & (!CLAUSE_INTONATION_TYPE);
                }
            }
            if is_end_clause {
                nl_count = 0;
                c_next = c2;
                if iswspace_portable(c_next as u16) != 0 {
                    while (Eof() == 0) && (iswspace_portable(c_next as u16) != 0) {
                        if c_next == 10 {
                            nl_count += 1;
                        }
                        c_next = GetC();
                    }
                }
                if (c1 == (b'.' as i32)) && (nl_count < 2) {
                    punct_data |= CLAUSE_DOT_AFTER_LAST_WORD;
                }
                if nl_count == 0 {
                    if ((((c1 == (b',' as i32)) && (cprev == (b'.' as i32))) && ((*tr).translator_name == (((b'h' as i32) << 8) + (b'u' as i32)))) && (iswdigit_portable(cprev2 as u16) != 0)) && ((iswdigit_portable(c_next as u16) != 0) || (iswlower_portable(c_next as u16) != 0)) {
                        c1 = CHAR_COMMA_BREAK;
                        is_end_clause = false;
                    }
                    if ((c1 == (b'.' as i32)) && (c_next == (b'\'' as i32))) && (text_decoder_peekc(p_decoder) == (b's' as u32)) {
                        is_end_clause = false;
                    }
                    if c1 == (b'.' as i32) {
                        if (((*tr).langopts.numbers & NUM_ORDINAL_DOT) != 0) && ((iswdigit_portable(cprev as u16) != 0) || ((IsRomanU(cprev as u32) != 0) && ((IsRomanU(cprev2 as u32) != 0) || (iswspace_portable(cprev2 as u16) != 0)))) {
                            if iswdigit_portable(cprev as u16) == 0 {
                                is_end_clause = false;
                            } else if (iswlower_portable(c_next as u16) != 0) || (c_next == (b'-' as i32)) {
                                is_end_clause = false;
                            }
                        }
                        if (iswlower_portable(c_next as u16) != 0) && ((*tr).langopts.lowercase_sentence == false) {
                            is_end_clause = false;
                        }
                        if any_alnum == false {
                            c1 = b' ' as i32;
                            is_end_clause = false;
                        }
                    } else {
                        if any_alnum == false {
                            is_end_clause = false;
                        }
                    }
                    if ((is_end_clause && (c1 == (b'.' as i32))) && (c_next == (b'<' as i32))) && (option_ssml != 0) {
                        is_end_clause = false;
                        end_clause_index = ix;
                        end_clause_after_tag = punct_data;
                    }
                }
                if is_end_clause {
                    TerminateBufWithSpaceAndZero(buf, ix, &raw mut c_next);
                    if (iswdigit_portable(cprev as u16) != 0) && (IsAlpha(c_next as u32) == 0) {
                        punct_data &= !CLAUSE_DOT_AFTER_LAST_WORD;
                    }
                    if nl_count > 1 {
                        if (punct_data == CLAUSE_QUESTION) || (punct_data == CLAUSE_EXCLAMATION) {
                            return punct_data + 35;
                        }
                        return CLAUSE_PARAGRAPH;
                    }
                    return punct_data;
                } else if Eof() == 0 {
                    if iswspace_portable(c2 as u16) != 0 {
                        UngetC(c_next);
                    }
                }
            }
        }
        if speech_parameters[espeakSILENCE as usize] == 1 {
            continue 'l1;
        }
        if c1 == announced_punctuation {
            if IsBracket(c1) != 0 {
                c1 = 0xe000 + (b'(' as i32);
            } else if c1 != (b'-' as i32) {
                c1 = b' ' as i32;
            }
        }
        j = ix + 1;
        if c1 == (0xe000 + (b'<' as i32)) {
            c1 = b'<' as i32;
        }
        ix += utf8_out(c1 as u32, buf.offset(ix as isize));
        if (iswspace_portable(c1 as u16) == 0) && (IsBracket(c1) == 0) {
            *charix.offset(ix as isize) = (count_characters - clause_start_char) as i16;
            while j < ix {
                *charix.offset(post(&raw mut j, 1) as isize) = -1;
            }
        }
        *charix_top = ix;
        if (((ix > (n_buf - 75)) && (IsAlpha(c1 as u32) == 0)) && (iswdigit_portable(c1 as u16) == 0)) || (ix >= (n_buf - 4)) {
            TerminateBufWithSpaceAndZero(buf, ix, &raw mut c2);
            return CLAUSE_NONE;
        }
    }
    if stressed_word {
        ix += utf8_out(CHAR_EMPHASIS as u32, buf.offset(ix as isize));
    }
    if end_clause_after_tag != 0 {
        RemoveChar(buf.offset(end_clause_index as isize));
    }
    TerminateBufWithSpaceAndZero(buf, ix, null_mut());
    return CLAUSE_EOF;
}

/// readclause.cpp:960
pub unsafe fn InitNamedata() {
    namedata_ix = 0;
    if !namedata.is_null() {
        free(namedata as *mut u8);
        namedata = null_mut();
        n_namedata = 0;
    }
}

/// readclause.cpp:970
pub unsafe fn InitText2() {
    let mut param: i32 = 0;
    ungot_char = 0;
    ungot_char2 = 0;
    n_ssml_stack = 1;
    n_param_stack = 1;
    ssml_stack[0].tag_type = 0;
    param = 0;
    while param < N_SPEECH_PARAM {
        *a0(&raw mut speech_parameters).offset(param as isize) = *(a0(&raw mut param_stack[0].parameter)).offset(param as isize);
        param += 1;
    }
    option_punctuation = speech_parameters[espeakPUNCTUATION as usize];
    option_capitals = speech_parameters[espeakCAPITALS as usize];
    current_voice_id[0] = 0;
    ignore_text = false;
    audio_text = false;
    clear_skipping_text = false;
    count_characters = -1;
    sayas_mode = 0;
    xmlbase = null_mut();
}

/// readclause.cpp:1000
unsafe fn TerminateBufWithSpaceAndZero(mut buf: *mut i8, mut index: i32, mut ungetc: *mut i32) {
    *buf.offset(index as isize) = b' ' as i8;
    *buf.offset((index + 1) as isize) = 0;
    if !ungetc.is_null() {
        UngetC(*ungetc);
    }
}

/// readclause.cpp:1009
unsafe fn DecodeWithPhonemeMode(mut buf: *mut i8, mut phonemes: *mut i8, mut tr: *mut Translator, mut tr2: *mut Translator, mut flags: *mut u32) {
    let mut phonemes2: [i8; 55] = [0; 55];
    if tr2.is_null() {
        SetWordStress(tr, phonemes, flags, -1, 0);
        DecodePhonemes(phonemes, a0(&raw mut phonemes2));
        sprintf(buf, b"[\x02%s]]\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut phonemes2))]);
    } else {
        SetWordStress(tr2, phonemes, flags, -1, 0);
        DecodePhonemes(phonemes, a0(&raw mut phonemes2));
        let mut wbuf: [i8; 5] = [0; 5];
        sprintf(buf, b"[\x02_^_%s %s _^_%s]]\0".as_ptr() as *mut i8, &[arg_(c!("en")), arg_(a0(&raw mut phonemes2)), arg_(WordToString2(a0(&raw mut wbuf), (*tr).translator_name as u32))]);
    }
}
