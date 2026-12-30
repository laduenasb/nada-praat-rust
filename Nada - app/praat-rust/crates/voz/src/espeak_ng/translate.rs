// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/translate.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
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
#[allow(unused_imports)] use super::synthdata::*;
#[allow(unused_imports)] use super::synthesize::*;
#[allow(unused_imports)] use super::tr_languages::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;

const N_EMBEDDED_LIST: i32 = 250;
pub static mut translator: *mut Translator = null_mut();
pub static mut translator2: *mut Translator = null_mut();
static mut translator2_language: [i8; 20] = [0; 20];
pub static mut translator3: *mut Translator = null_mut();
static mut translator3_language: [i8; 20] = [0; 20];
pub static mut f_trans: *mut FILE_ = null_mut();
pub static mut option_tone_flags: i32 = 0;
pub static mut option_phonemes: i32 = 0;
pub static mut option_phoneme_events: i32 = 0;
pub static mut option_endpause: i32 = 0;
pub static mut option_capitals: i32 = 0;
pub static mut option_punctuation: i32 = 0;
pub static mut option_sayas: i32 = 0;
static mut option_sayas2: i32 = 0;
static mut option_emphasis: i32 = 0;
pub static mut option_ssml: i32 = 0;
pub static mut option_phoneme_input: i32 = 0;
pub static mut option_wordgap: i32 = 0;
static mut count_sayas_digits: i32 = 0;
pub static mut skip_sentences: i32 = 0;
pub static mut skip_words: i32 = 0;
pub static mut skip_characters: i32 = 0;
pub static mut skip_marker: [i8; 50] = [0; 50];
pub static mut skipping_text: bool = false;
pub static mut end_character_position: i32 = 0;
pub static mut count_sentences: i32 = 0;
static mut count_words: i32 = 0;
pub static mut clause_start_char: i32 = 0;
pub static mut clause_start_word: i32 = 0;
static mut new_sentence: bool = false;
static mut word_emphasis: i32 = 0;
static mut embedded_flag: i32 = 0;
static mut max_clause_pause: i32 = 0;
static mut any_stressed_words: bool = false;
pub static mut pre_pause: i32 = 0;
static mut current_alphabet: *mut ALPHABET = null_mut();
pub static mut word_phonemes: [i8; 200] = [0; 200];
pub static mut n_ph_list2: i32 = 0;
pub static mut ph_list2: [PHONEME_LIST2; 1000] = [zeroed(); 1000];
pub static mut option_punctlist: [u16; 60] = [0; 60];
pub static mut option_linelength: i32 = 0;
static mut embedded_ix: i32 = 0;
static mut embedded_read: i32 = 0;
pub static mut embedded_list: [u32; 250] = [0; 250];
static mut source: [i8; 840] = [0; 840];
pub static mut n_replace_phonemes: i32 = 0;
pub static mut replace_phonemes: [REPLACE_PHONEMES; 60] = [zeroed(); 60];
static mut breaks: [u16; 2] = [(b'_' as u16), 0];
static mut UCase_ga: [*mut i8; 12] = [c!("bp"), c!("bhf"), c!("dt"), c!("gc"), c!("hA"), c!("mb"), c!("nd"), c!("ng"), c!("ts"), c!("tA"), c!("nA"), null_mut()];

/// translate.cpp:115
pub unsafe fn DeleteTranslator(mut tr: *mut Translator) {
    if tr.is_null() {
        return;
    }
    if !((*tr).data_dictlist).is_null() {
        free((*tr).data_dictlist as *mut u8);
    }
    free(tr as *mut u8);
}

/// translate.cpp:124
pub unsafe fn lookupwchar(mut list: *mut u16, mut c: i32) -> i32 {
    let mut ix: i32 = 0;
    ix = 0;
    while ((*list.offset(ix as isize)) as i32) != 0 {
        if ((*list.offset(ix as isize)) as i32) == c {
            return ix + 1;
        }
        ix += 1;
    }
    return 0;
}

/// translate.cpp:136
pub unsafe fn strchr_w(mut s: *mut i8, mut c: i32) -> *mut i8 {
    if c >= 0x80 {
        return null_mut();
    }
    return strchr(s, c);
}

/// translate.cpp:144
pub unsafe fn TranslateWord(mut tr: *mut Translator, mut word_start: *mut i8, mut wtab: *mut WORD_TAB, mut word_out: *mut i8) -> i32 {
    let mut words_phonemes: [i8; 200] = [0; 200];
    let mut phonemes: *mut i8 = a0(&raw mut words_phonemes);
    let mut flags: i32 = TranslateWord3(tr, word_start, wtab, word_out, &raw mut any_stressed_words, current_alphabet, a0(&raw mut word_phonemes), size_of::<[i8; 200]>() as u64);
    if ((flags & FLAG_TEXTMODE) != 0) && (!word_out.is_null()) {
        let mut word: [i8; 161] = [0; 161];
        word[0] = 0;
        word[1] = b' ' as i8;
        strcpy(a0(&raw mut word).offset(2), word_out);
        word_out = a0(&raw mut word).offset(2);
        let mut first_word: bool = true;
        let mut available: i32 = N_WORD_PHONEMES;
        while ((*word_out) != 0) && (available > 1) {
            let mut c: i32 = 0;
            utf8_in(&raw mut c, word_out);
            if iswupper_portable(c as u16) != 0 {
                (*wtab).flags |= FLAG_FIRST_UPPER as u32;
                utf8_out(tolower(c) as u32, word_out);
            } else {
                (*wtab).flags &= (!FLAG_FIRST_UPPER) as u32;
            }
            let mut skipwords: i32 = dictionary_skipwords;
            TranslateWord3(tr, word_out, wtab, null_mut(), &raw mut any_stressed_words, current_alphabet, a0(&raw mut word_phonemes), size_of::<[i8; 200]>() as u64);
            let mut n: i32 = 0;
            if first_word {
                n = snprintf(phonemes, available as u64, c!("%s"), &[arg_(a0(&raw mut word_phonemes))]);
                first_word = false;
            } else {
                n = snprintf(phonemes, available as u64, c!("%c%s"), &[V::I(phonEND_WORD as i64), arg_(a0(&raw mut word_phonemes))]);
            }
            available -= n;
            phonemes = phonemes.offset(n as isize);
            dictionary_skipwords += 1;
            while dictionary_skipwords > 0 {
                while isspace((*word_out) as i32) == 0 {
                    word_out = word_out.offset(1);
                }
                while isspace((*word_out) as i32) != 0 {
                    word_out = word_out.offset(1);
                }
                dictionary_skipwords -= 1;
            }
            dictionary_skipwords = skipwords;
        }
        if phonemes != a0(&raw mut words_phonemes) {
            snprintf(a0(&raw mut word_phonemes), size_of::<[i8; 200]>() as u64, c!("%s"), &[arg_(a0(&raw mut words_phonemes))]);
        }
    }
    return flags;
}

/// translate.cpp:213
unsafe fn SetPlist2(mut p: *mut PHONEME_LIST2, mut phcode: u8) {
    (*p).phcode = phcode;
    (*p).stresslevel = 0;
    (*p).tone_ph = 0;
    (*p).synthflags = embedded_flag as u16;
    (*p).sourceix = 0;
    embedded_flag = 0;
}

/// translate.cpp:223
unsafe fn CountSyllables(mut phonemes: *mut u8) -> i32 {
    let mut count: i32 = 0;
    let mut phon: i32 = 0;
    while ({ let v_: i32 = (*post(&raw mut phonemes, 1)) as i32; phon = v_; v_ }) != 0 {
        if ((*(*a0(&raw mut phoneme_tab).offset(phon as isize))).type_ as i32) == phVOWEL {
            count += 1;
        }
    }
    return count;
}

/// translate.cpp:234
unsafe fn Word_EmbeddedCmd() {
    let mut embedded_cmd: i32 = 0;
    loop {
        embedded_cmd = (*a0(&raw mut embedded_list).offset(post(&raw mut embedded_read, 1) as isize)) as i32;
        let mut value: i32 = embedded_cmd >> 8;
        match embedded_cmd & 0x1f {
            EMBED_Y => {
                option_sayas = value;
            }
            EMBED_F => {
                option_emphasis = value;
            }
            EMBED_B => {
                if value == 0 {
                    pre_pause = 0;
                } else {
                    pre_pause += value;
                }
            }
            _ => {}
        }
        if !(((embedded_cmd & 0x80) == 0) && (embedded_read < embedded_ix)) { break; }
    }
}

/// translate.cpp:263
unsafe fn SetAlternateTranslator(mut new_language: *mut i8, mut trans: *mut *mut Translator, mut translator_language: *mut i8) -> i32 {
    let mut new_phoneme_tab: i32 = 0;
    if ({ let v_: i32 = SelectPhonemeTableName(new_language); new_phoneme_tab = v_; v_ }) >= 0 {
        if (!(*trans).is_null()) && (strcmp(new_language, translator_language) != 0) {
            DeleteTranslator(*trans);
            *trans = null_mut();
        }
        if (*trans).is_null() {
            *trans = SelectTranslator(new_language);
            strcpy(translator_language, new_language);
            if LoadDictionary(*trans, a0(&raw mut (*(*trans)).dictionary_name), 0) != 0 {
                SelectPhonemeTable((*voice).phoneme_tab_ix);
                new_phoneme_tab = -1;
                *translator_language.offset(0) = 0;
            }
            (*(*trans)).phoneme_tab_ix = new_phoneme_tab;
        }
    }
    if !(*trans).is_null() {
        (*(*trans)).phonemes_repeat[0] = 0;
    }
    return new_phoneme_tab;
}

/// translate.cpp:292
pub unsafe fn SetTranslator2(mut new_language: *mut i8) -> i32 {
    return SetAlternateTranslator(new_language, &raw mut translator2, a0(&raw mut translator2_language));
}

/// translate.cpp:297
pub unsafe fn SetTranslator3(mut new_language: *mut i8) -> i32 {
    return SetAlternateTranslator(new_language, &raw mut translator3, a0(&raw mut translator3_language));
}

/// translate.cpp:302
unsafe fn TranslateWord2(mut tr: *mut Translator, mut word: *mut i8, mut wtab: *mut WORD_TAB, mut prePause: i32) -> i32 {
    let mut flags: i32 = 0;
    let mut stress: i32 = 0;
    let mut next_stress: i32 = 0;
    let mut next_tone: i32 = 0;
    let mut p: *mut u8 = null_mut();
    let mut srcix: i32 = 0;
    let mut found_dict_flag: i32 = 0;
    let mut ph_code: u8 = 0;
    let mut plist2: *mut PHONEME_LIST2 = null_mut();
    let mut ph: *mut PHONEME_TAB = null_mut();
    let mut max_stress: i32 = 0;
    let mut max_stress_ix: i32 = 0;
    let mut prev_vowel: i32 = -1;
    let mut pitch_raised: i32 = 0;
    let mut switch_phonemes: i32 = -1;
    let mut first_phoneme: bool = true;
    let mut source_ix: i32 = 0;
    let mut len: i32 = 0;
    let mut bad_phoneme: i32 = 0;
    let mut word_flags: i32 = 0;
    let mut word_copy: [i8; 161] = [0; 161];
    let mut word_replaced: [i8; 161] = [0; 161];
    let mut old_dictionary_name: [i8; 40] = [0; 40];
    len = (*wtab).length as i32;
    if len > 31 {
        len = 31;
    }
    source_ix = (((*wtab).sourceix as i32) & 0x7ff) | (len << 11);
    word_flags = (*wtab.offset(0)).flags as i32;
    if (word_flags & FLAG_EMBEDDED) != 0 {
        (*wtab.offset(0)).flags &= (!FLAG_EMBEDDED) as u32;
        embedded_flag = SFLAG_EMBEDDED;
        Word_EmbeddedCmd();
    }
    if n_ph_list2 >= (N_PHONEME_LIST - 2) {
        return 0;
    }
    if (((*word.offset(0)) as i32) == 0) || ((word_flags & FLAG_DELETE_WORD) != 0) {
        if embedded_flag != 0 {
            SetPlist2(a0(&raw mut ph_list2).offset(n_ph_list2 as isize), phonEND_WORD as u8);
            (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).wordstress = 0;
            n_ph_list2 += 1;
            embedded_flag = 0;
        }
        word_phonemes[0] = 0;
        return 0;
    }
    if n_ph_list2 >= ((N_PHONEME_LIST - 7) - 2) {
        return 0;
    }
    if (*tr).prepause_timeout > 0 {
        (*tr).prepause_timeout -= 1;
    }
    if (option_sayas & 0xf0) == 0x10 {
        if (word_flags & FLAG_FIRST_WORD) == 0 {
            prePause += 4;
        }
    }
    if (word_flags & FLAG_FIRST_UPPER) != 0 {
        if (option_capitals > 2) && (embedded_ix < (N_EMBEDDED_LIST - 6)) {
            if embedded_flag != 0 {
                *a0(&raw mut embedded_list).offset((embedded_ix - 1) as isize) &= (!0x80) as u32;
            }
            if ({ let v_: i32 = option_capitals; pitch_raised = v_; v_ }) == 3 {
                pitch_raised = 20;
            }
            *a0(&raw mut embedded_list).offset(post(&raw mut embedded_ix, 1) as isize) = (((EMBED_P + 0x40) + 0x80) + (pitch_raised << 8)) as u32;
            embedded_flag = SFLAG_EMBEDDED;
        }
    }
    p = a0(&raw mut word_phonemes) as *mut u8;
    if (word_flags & FLAG_PHONEMES) != 0 {
        if memcmp(word as *mut u8, c!("_^_") as *mut u8, 3) == 0 {
            SwitchLanguage(word, a0(&raw mut word_phonemes));
        } else {
            EncodePhonemes(word, a0(&raw mut word_phonemes), &raw mut bad_phoneme);
        }
        flags = FLAG_FOUND as i32;
    } else {
        let mut c2: i32 = 0;
        let mut ix: i32 = 0;
        let mut word_copy_len: i32 = 0;
        while ((({ let v_: i32 = ({ let v_: i8 = *word.offset(ix as isize); *a0(&raw mut word_copy).offset(ix as isize) = v_; v_ }) as i32; c2 = v_; v_ }) != (b' ' as i32)) && (c2 != 0)) && (ix < N_WORD_BYTES) {
            ix += 1;
        }
        word_copy_len = ix;
        word_replaced[2] = 0;
        flags = TranslateWord(translator, word, wtab, a0(&raw mut word_replaced).offset(2));
        if (flags & FLAG_SPELLWORD) != 0 {
            memcpy(word as *mut u8, a0(&raw mut word_copy) as *mut u8, word_copy_len as u64);
            return flags;
        }
        if ((flags & FLAG_COMBINE) != 0) && (((*wtab.offset(1)).flags & (FLAG_PHONEMES as u32)) == 0) {
            CombineFlag(tr, wtab, word, &raw mut flags, p, a0(&raw mut word_phonemes));
        }
        if ((*p.offset(0)) as i32) == phonSWITCH {
            let mut switch_attempt: i32 = 0;
            strcpy(a0(&raw mut old_dictionary_name), a0(&raw mut dictionary_name));
            switch_attempt = 0;
            'l2: while switch_attempt < 2 {
                memcpy(word as *mut u8, a0(&raw mut word_copy) as *mut u8, word_copy_len as u64);
                let mut new_language: *mut i8 = null_mut();
                new_language = p.offset(1) as *mut i8;
                if ((*new_language.offset(0)) as i32) == 0 {
                    new_language = c!("en");
                }
                switch_phonemes = SetTranslator2(new_language);
                if switch_phonemes >= 0 {
                    (*wtab.offset(0)).flags |= FLAG_TRANSLATOR2 as u32;
                    if (word_replaced[2] as i32) != 0 {
                        word_replaced[0] = 0;
                        word_replaced[1] = b' ' as i8;
                        flags = TranslateWord(translator2, a0(&raw mut word_replaced).offset(1), wtab, null_mut());
                    } else {
                        flags = TranslateWord(translator2, word, wtab, a0(&raw mut word_replaced).offset(2));
                    }
                }
                if ((*p.offset(0)) as i32) != phonSWITCH {
                    break 'l2;
                }
                switch_attempt += 1;
            }
            if ((*p.offset(0)) as i32) == phonSWITCH {
                return FLAG_SPELLWORD;
            }
            if switch_phonemes < 0 {
                *p.offset(0) = phonSCHWA as u8;
                *p.offset(1) = phonSCHWA as u8;
                *p.offset(2) = 0;
            }
            if switch_phonemes == (-1) {
                strcpy(a0(&raw mut dictionary_name), a0(&raw mut old_dictionary_name));
                SelectPhonemeTable((*voice).phoneme_tab_ix);
                switch_phonemes = (*voice).phoneme_tab_ix;
            }
        }
        if (word_flags & FLAG_HYPHEN) == 0 {
            if (flags & FLAG_PAUSE1) != 0 {
                if prePause < 1 {
                    prePause = 1;
                }
            }
            if ((((flags & FLAG_PREPAUSE) != 0) && ((word_flags & (FLAG_LAST_WORD | FLAG_FIRST_WORD)) == 0)) && (((*wtab.offset(-1)).flags & (FLAG_FIRST_WORD as u32)) == 0)) && ((*tr).prepause_timeout == 0) {
                if prePause < 4 {
                    prePause = 4;
                }
                (*tr).prepause_timeout = 3;
            }
        }
        if (option_emphasis >= 3) && (prePause < 1) {
            prePause = 1;
        }
    }
    stress = 0;
    next_stress = 1;
    srcix = 0;
    max_stress = -1;
    found_dict_flag = 0;
    if (((flags as u32) & FLAG_FOUND) != 0) && ((flags & FLAG_TEXTMODE) == 0) {
        found_dict_flag = SFLAG_DICTIONARY;
    }
    while (prePause > 0) && (n_ph_list2 < ((N_PHONEME_LIST - 7) - 2)) {
        if prePause > 1 {
            SetPlist2(a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize), phonPAUSE as u8);
            prePause -= 2;
        } else {
            SetPlist2(a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize), phonPAUSE_NOLINK as u8);
            prePause -= 1;
        }
        (*tr).end_stressed_vowel = 0;
        (*tr).prev_dict_flags[0] = 0;
        (*tr).prev_dict_flags[1] = 0;
    }
    plist2 = a0(&raw mut ph_list2).offset(n_ph_list2 as isize);
    if (option_capitals == 1) && ((word_flags & FLAG_FIRST_UPPER) != 0) {
        SetPlist2(a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize), phonPAUSE_SHORT as u8);
        SetPlist2(a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize), phonCAPITAL as u8);
        if ((word_flags & FLAG_ALL_UPPER) != 0) && (IsAlpha((*word.offset(1)) as u32) != 0) {
            SetPlist2(a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize), phonPAUSE_SHORT as u8);
            SetPlist2(a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize), phonCAPITAL as u8);
        }
    }
    if switch_phonemes >= 0 {
        if (((*p.offset(0)) as i32) == phonPAUSE) && (((*p.offset(1)) as i32) == phonSWITCH) {
            if ((*a0(&raw mut ph_list2).offset((n_ph_list2 - 1) as isize)).phcode as i32) == phonSWITCH {
                n_ph_list2 -= 1;
            }
        } else {
            if ((*a0(&raw mut ph_list2).offset((n_ph_list2 - 1) as isize)).phcode as i32) == phonSWITCH {
                n_ph_list2 -= 1;
            } else {
                SetPlist2(a0(&raw mut ph_list2).offset(n_ph_list2 as isize), phonSWITCH as u8);
            }
            (*a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize)).tone_ph = switch_phonemes as u8;
        }
    }
    if ((word_flags & FLAG_HYPHEN) != 0) && (((*(*a0(&raw mut phoneme_tab).offset((*p) as isize))).type_ as i32) == phPAUSE) {
        p = p.offset(1);
    }
    if (((*p.offset(0)) as i32) == 0) && (embedded_flag != 0) {
        *p.offset(0) = phonPAUSE_VSHORT as u8;
        *p.offset(1) = 0;
    }
    'l5: while ((({ let v_: u8 = *post(&raw mut p, 1); ph_code = v_; v_ }) as i32) != 0) && (n_ph_list2 < ((N_PHONEME_LIST - 3) - 2)) {
        if (ph_code as i32) == 255 {
            continue 'l5;
        }
        ph = *a0(&raw mut phoneme_tab).offset(ph_code as isize);
        if ph.is_null() {
            printf(b"Invalid phoneme code %d\x0a\0".as_ptr() as *mut i8, &[V::I(ph_code as i64)]);
            continue 'l5;
        }
        if (ph_code as i32) == phonSWITCH {
            (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).phcode = ph_code;
            (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).stresslevel = 0;
            (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).sourceix = 0;
            (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).synthflags = 0;
            (*a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize)).tone_ph = *p;
            SelectPhonemeTable((*p) as i32);
            p = p.offset(1);
        } else if ((*ph).type_ as i32) == phSTRESS {
            if ((*ph).program as i32) == 0 {
                next_stress = (*ph).std_length as i32;
            } else {
                if prev_vowel >= 0 {
                    (*a0(&raw mut ph_list2).offset(prev_vowel as isize)).tone_ph = ph_code;
                } else {
                    next_tone = ph_code as i32;
                }
            }
        } else if (ph_code as i32) == phonSYLLABIC {
            prev_vowel = n_ph_list2 - 1;
            (*a0(&raw mut ph_list2).offset(prev_vowel as isize)).synthflags = (((*a0(&raw mut ph_list2).offset(prev_vowel as isize)).synthflags as i32) | SFLAG_SYLLABLE) as u16;
            (*a0(&raw mut ph_list2).offset(prev_vowel as isize)).stresslevel = next_stress as u8;
        } else if (ph_code as i32) == phonLENGTHEN {
            (*a0(&raw mut ph_list2).offset((n_ph_list2 - 1) as isize)).synthflags = (((*a0(&raw mut ph_list2).offset((n_ph_list2 - 1) as isize)).synthflags as i32) | SFLAG_LENGTHEN) as u16;
        } else if (ph_code as i32) == phonEND_WORD {
            srcix = source_ix + 1;
        } else if (ph_code as i32) == phonX1 {
            flags |= FLAG_DOUBLING;
        } else {
            (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).phcode = ph_code;
            (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).tone_ph = 0;
            (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).synthflags = (embedded_flag | found_dict_flag) as u16;
            embedded_flag = 0;
            (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).sourceix = srcix as u16;
            srcix = 0;
            if ((*ph).type_ as i32) == phVOWEL {
                stress = next_stress;
                next_stress = 1;
                if stress >= 4 {
                    any_stressed_words = true;
                }
                if (prev_vowel >= 0) && ((n_ph_list2 - 1) != prev_vowel) {
                    (*a0(&raw mut ph_list2).offset((n_ph_list2 - 1) as isize)).stresslevel = stress as u8;
                }
                (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).synthflags = (((*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).synthflags as i32) | SFLAG_SYLLABLE) as u16;
                prev_vowel = n_ph_list2;
                if stress > max_stress {
                    max_stress = stress;
                    max_stress_ix = n_ph_list2;
                }
                if next_tone != 0 {
                    (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).tone_ph = next_tone as u8;
                    next_tone = 0;
                }
            } else {
                if first_phoneme && (((*tr).prev_dict_flags[0] & FLAG_DOUBLING) != 0) {
                    (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).synthflags = (((*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).synthflags as i32) | SFLAG_LENGTHEN) as u16;
                }
            }
            (*a0(&raw mut ph_list2).offset(n_ph_list2 as isize)).stresslevel = stress as u8;
            n_ph_list2 += 1;
            first_phoneme = false;
        }
    }
    if (word_flags & FLAG_COMMA_AFTER) != 0 {
        SetPlist2(a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize), phonPAUSE_CLAUSE as u8);
    }
    if (word_flags & FLAG_HYPHEN) == 0 {
        (*plist2).sourceix = source_ix as u16;
    }
    (*tr).end_stressed_vowel = 0;
    if (stress >= 4) && (((*(*a0(&raw mut phoneme_tab).offset((*a0(&raw mut ph_list2).offset((n_ph_list2 - 1) as isize)).phcode as isize))).type_ as i32) == phVOWEL) {
        (*tr).end_stressed_vowel = 1;
    }
    if switch_phonemes >= 0 {
        strcpy(a0(&raw mut dictionary_name), a0(&raw mut old_dictionary_name));
        SelectPhonemeTable((*voice).phoneme_tab_ix);
        SetPlist2(a0(&raw mut ph_list2).offset(n_ph_list2 as isize), phonSWITCH as u8);
        (*a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize)).tone_ph = (*voice).phoneme_tab_ix as u8;
    }
    if pitch_raised > 0 {
        *a0(&raw mut embedded_list).offset(post(&raw mut embedded_ix, 1) as isize) = (((EMBED_P + 0x60) + 0x80) + (pitch_raised << 8)) as u32;
        SetPlist2(a0(&raw mut ph_list2).offset(n_ph_list2 as isize), phonPAUSE_SHORT as u8);
        (*a0(&raw mut ph_list2).offset(post(&raw mut n_ph_list2, 1) as isize)).synthflags = SFLAG_EMBEDDED as u16;
    }
    if (flags & FLAG_STRESS_END2) != 0 {
        (*a0(&raw mut ph_list2).offset(max_stress_ix as isize)).synthflags = (((*a0(&raw mut ph_list2).offset(max_stress_ix as isize)).synthflags as i32) | SFLAG_PROMOTE_STRESS) as u16;
    }
    (*tr).prev_dict_flags[0] = flags;
    return flags;
}

/// translate.cpp:681
unsafe fn EmbeddedCommand(mut source_index_out: *mut u32) -> i32 {
    let mut commands: *mut i8 = c!("PSARHTIVYMUBF");
    let mut value: i32 = -1;
    let mut sign: i32 = 0;
    let mut c: u8 = 0;
    let mut p: *mut i8 = null_mut();
    let mut cmd: i32 = 0;
    let mut source_index: i32 = (*source_index_out) as i32;
    c = (*a0(&raw mut source).offset(source_index as isize)) as u8;
    if (c as i32) == (b'+' as i32) {
        sign = 0x40;
        source_index += 1;
    } else if (c as i32) == (b'-' as i32) {
        sign = 0x60;
        source_index += 1;
    }
    if IsDigit09((*a0(&raw mut source).offset(source_index as isize)) as u32) != 0 {
        value = atoi(a0(&raw mut source).offset(source_index as isize));
        while IsDigit09((*a0(&raw mut source).offset(source_index as isize)) as u32) != 0 {
            source_index += 1;
        }
    }
    c = (*a0(&raw mut source).offset(post(&raw mut source_index, 1) as isize)) as u8;
    if embedded_ix >= (N_EMBEDDED_LIST - 2) {
        return 0;
    }
    if ({ let v_: *mut i8 = strchr_w(commands, c as i32); p = v_; v_ }).is_null() {
        return 0;
    }
    cmd = (dif(p, commands) + 1) as i32;
    if value == (-1) {
        value = *a0(&raw mut embedded_default).offset(cmd as isize);
        sign = 0;
    }
    if cmd == EMBED_Y {
        option_sayas2 = value;
        count_sayas_digits = 0;
    }
    if cmd == EMBED_F {
        if value >= 3 {
            word_emphasis = FLAG_EMPHASIZED;
        } else {
            word_emphasis = 0;
        }
    }
    *a0(&raw mut embedded_list).offset(post(&raw mut embedded_ix, 1) as isize) = ((cmd + sign) + (value << 8)) as u32;
    *source_index_out = source_index as u32;
    return 1;
}

/// translate.cpp:738
unsafe fn FindReplacementChars(mut tr: *mut Translator, mut pfrom: *mut *mut i8, mut c: u32, mut next: *mut i8, mut ignore_next_n: *mut i32) -> *mut i8 {
    let mut from: *mut i8 = *pfrom;
    while is_str_totally_null(from, 4) == 0 {
        let mut fc: u32 = 0;
        let mut nc: u32 = c;
        let mut match_next: *mut i8 = next;
        *pfrom = from;
        from = from.offset(utf8_in((&raw mut fc) as *mut i32, from) as isize);
        if nc == fc {
            if ((*from) as i32) == 0 {
                return from.offset(1);
            }
            let mut matched: bool = true;
            let mut nmatched: i32 = 0;
            while ((*from) as i32) != 0 {
                from = from.offset(utf8_in((&raw mut fc) as *mut i32, from) as isize);
                match_next = match_next.offset(utf8_in((&raw mut nc) as *mut i32, match_next) as isize);
                nc = towlower2(nc, tr) as u32;
                if nc != fc {
                    matched = false;
                } else {
                    nmatched += 1;
                }
            }
            if matched {
                *ignore_next_n = nmatched;
                return from.offset(1);
            }
        }
        while ((*from) as i32) != 0 {
            from = from.offset(1);
        }
        from = from.offset(1);
        while ((*from) as i32) != 0 {
            from = from.offset(1);
        }
        from = from.offset(1);
    }
    return null_mut();
}

/// translate.cpp:784
unsafe fn SubstituteChar(mut tr: *mut Translator, mut c: u32, mut next_in: u32, mut next: *mut i8, mut insert: *mut i32, mut wordflags: *mut i32) -> i32 {
    let mut new_c: u32 = 0;
    let mut c2: u32 = b' ' as u32;
    let mut c_lower: u32 = 0;
    let mut upper_case: i32 = 0;
    static mut ignore_next_n: i32 = 0;
    if ignore_next_n > 0 {
        ignore_next_n -= 1;
        return 8;
    }
    if c == 0 {
        return 0;
    }
    let mut from: *mut i8 = (*tr).langopts.replace_chars as *mut i8;
    if from.is_null() {
        return c as i32;
    }
    if iswupper_portable(({ let v_: u32 = c; c_lower = v_; v_ }) as u16) != 0 {
        c_lower = towlower2(c, tr) as u32;
        upper_case = 1;
    }
    let mut to: *mut i8 = FindReplacementChars(tr, &raw mut from, c_lower, next, &raw mut ignore_next_n);
    if to.is_null() {
        return c as i32;
    }
    if (option_phonemes & espeakPHONEMES_TRACE) != 0 {
        fprintf(f_trans, b"Replace: %s > %s\x0a\0".as_ptr() as *mut i8, &[arg_(from), arg_(to)]);
    }
    to = to.offset(utf8_in((&raw mut new_c) as *mut i32, to) as isize);
    if ((*to) as i32) != 0 {
        to = to.offset(utf8_in((&raw mut c2) as *mut i32, to) as isize);
        if (upper_case != 0) && (iswupper_portable(next_in as u16) != 0) {
            c2 = ucd_toupper(c2);
        }
        *insert = c2 as i32;
    }
    if upper_case != 0 {
        new_c = ucd_toupper(new_c);
    }
    *wordflags |= FLAG_CHAR_REPLACED;
    return new_c as i32;
}

/// translate.cpp:832
unsafe fn TranslateChar(mut tr: *mut Translator, mut ptr_: *mut i8, mut prev_in: i32, mut c: u32, mut next_in: u32, mut insert: *mut i32, mut wordflags: *mut i32) -> i32 {
    let mut code: i32 = 0;
    let mut next2: i32 = 0;
    static mut hangul_compatibility: [u8; 52] = [0, 0x00, 0x01, 0xaa, 0x02, 0xac, 0xad, 0x03, 0x04, 0x05, 0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb4, 0xb6, 0x06, 0x07, 0x08, 0xb9, 0x09, 0x0a, 0xbc, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75];
    if (({ let v_: i32 = c.wrapping_sub(0xac00) as i32; code = v_; v_ }) >= 0) && (c <= 0xd7af) {
        let mut initial: i32 = (code / 28) / 21;
        let mut medial: i32 = (code / 28) % 21;
        let mut final_: i32 = code % 28;
        if initial == 11 {
            c = (medial + 0x1161) as u32;
            if final_ > 0 {
                *insert = final_ + 0x11a7;
            }
        } else {
            c = (initial + 0x1100) as u32;
            *insert = ((((11 * 28) * 21) + (medial * 28)) + final_) + 0xac00;
        }
        return c as i32;
    } else if (({ let v_: i32 = c.wrapping_sub(0x3130) as i32; code = v_; v_ }) >= 0) && (code < 0x34) {
        return ((*a0(&raw mut hangul_compatibility).offset(code as isize)) as i32) + 0x1100;
    }
    match (*tr).translator_name {
        24934 | 28268 => {
            if (c == (b'\'' as u32)) && (iswalpha_portable(prev_in as u16) == 0) {
                utf8_in(&raw mut next2, ptr_.offset(1));
                if IsSpace(next2 as u32) != 0 {
                    if (next_in == (b'n' as u32)) && ((*tr).translator_name == (((b'a' as i32) << 8) + (b'f' as i32))) {
                        *ptr_.offset(0) = b' ' as i8;
                        return 0x0259;
                    }
                    if (next_in == (b'n' as u32)) || (next_in == (b't' as u32)) {
                        return 0x0259;
                    }
                }
            }
        }
        _ => {}
    }
    return SubstituteChar(tr, c, next_in, ptr_, insert, wordflags);
}

/// translate.cpp:901
unsafe fn UpperCaseInWord(mut tr: *mut Translator, mut word: *mut i8, mut c: i32) -> i32 {
    if (*tr).translator_name == (((b'g' as i32) << 8) + (b'a' as i32)) {
        let mut ix: i32 = 0;
        let mut p: *mut i8 = null_mut();
        ix = 0;
        'l1: loop {
            let mut len: i32 = 0;
            if ({ let v_: *mut i8 = *a0(&raw mut UCase_ga).offset(ix as isize); p = v_; v_ }).is_null() {
                break 'l1;
            }
            len = strlen(p) as i32;
            if (((*word.offset((-len) as isize)) as i32) == (b' ' as i32)) && (memcmp(word.offset(((-len) + 1) as isize) as *mut u8, p as *mut u8, (len - 1) as u64) == 0) {
                if (c == ((*p.offset((len - 1) as isize)) as i32)) || ((((*p.offset((len - 1) as isize)) as i32) == (b'A' as i32)) && (IsVowel(tr, c) != 0)) {
                    return 1;
                }
            }
            ix += 1;
        }
    }
    return 0;
}

/// translate.cpp:922
pub unsafe fn TranslateClause(mut tr: *mut Translator, mut tone_out: *mut i32, mut voice_change: *mut *mut i8) {
    let mut ix: i32 = 0;
    let mut c: i32 = 0;
    let mut cc: i32 = 0;
    let mut source_index: u32 = 0;
    let mut source_index_word: i32 = 0;
    let mut prev_in: i32 = 0;
    let mut prev_out: i32 = b' ' as i32;
    let mut prev_in_save: i32 = 0;
    let mut next_in: i32 = 0;
    let mut next_in_nbytes: i32 = 0;
    let mut char_inserted: i32 = 0;
    let mut clause_pause: i32 = 0;
    let mut pre_pause_add: i32 = 0;
    let mut all_upper_case: i32 = FLAG_ALL_UPPER;
    let mut alpha_count: i32 = 0;
    let mut finished: bool = false;
    let mut single_quoted: bool = false;
    let mut phoneme_mode: bool = false;
    let mut dict_flags: i32 = 0;
    let mut word_flags: i32 = 0;
    let mut next_word_flags: i32 = 0;
    let mut new_sentence2: bool = false;
    let mut embedded_count: i32 = 0;
    let mut letter_count: i32 = 0;
    let mut space_inserted: bool = false;
    let mut syllable_marked: bool = false;
    let mut decimal_sep_count: bool = false;
    let mut word: *mut i8 = null_mut();
    let mut p: *mut i8 = null_mut();
    let mut j: i32 = 0;
    let mut k: i32 = 0;
    let mut n_digits: i32 = 0;
    let mut charix_top: i32 = 0;
    let mut charix: [i16; 804] = [0; 804];
    let mut words: [WORD_TAB; 300] = [zeroed(); 300];
    static mut voice_change_name: [i8; 40] = [0; 40];
    let mut word_count: i32 = 0;
    let mut sbuf: [i8; 800] = [0; 800];
    let mut terminator: i32 = 0;
    let mut tone: i32 = 0;
    if tr.is_null() {
        return;
    }
    embedded_ix = 0;
    embedded_read = 0;
    pre_pause = 0;
    any_stressed_words = false;
    if ({ let v_: i32 = count_characters; clause_start_char = v_; v_ }) < 0 {
        clause_start_char = 0;
    }
    clause_start_word = count_words + 1;
    ix = 0;
    while ix < N_TR_SOURCE {
        *a0(&raw mut charix).offset(ix as isize) = 0;
        ix += 1;
    }
    terminator = ReadClause(tr, a0(&raw mut source), a0(&raw mut charix), &raw mut charix_top, N_TR_SOURCE, &raw mut tone, a0(&raw mut voice_change_name));
    if !tone_out.is_null() {
        if tone == 0 {
            *tone_out = (terminator & CLAUSE_INTONATION_TYPE) >> 12;
        } else {
            *tone_out = tone;
        }
    }
    *a0(&raw mut charix).offset((charix_top + 1) as isize) = 0;
    *a0(&raw mut charix).offset((charix_top + 2) as isize) = 0x7fff;
    *a0(&raw mut charix).offset((charix_top + 3) as isize) = 0;
    clause_pause = (terminator & CLAUSE_PAUSE) * 10;
    if (terminator & CLAUSE_PAUSE_LONG) != 0 {
        clause_pause = clause_pause * 32;
    }
    p = a0(&raw mut source);
    'l3: while ((*p) as i32) != 0 {
        if isspace2((*p) as u32) == 0 {
            break 'l3;
        }
        p = p.offset(1);
    }
    if ((*p) as i32) == 0 {
        clause_pause -= max_clause_pause;
        if clause_pause < 0 {
            clause_pause = 0;
        }
        if new_sentence {
            terminator |= CLAUSE_TYPE_SENTENCE;
        }
        max_clause_pause += clause_pause;
        new_sentence2 = false;
    } else {
        max_clause_pause = clause_pause;
        new_sentence2 = new_sentence;
    }
    (*tr).clause_terminator = terminator;
    if new_sentence2 {
        count_sentences += 1;
        if skip_sentences > 0 {
            skip_sentences -= 1;
            if skip_sentences == 0 {
                skipping_text = false;
            }
        }
    }
    memset(a0(&raw mut ph_list2).offset(0) as *mut u8, 0, size_of::<PHONEME_LIST2>() as u64);
    ph_list2[0].phcode = phonPAUSE_SHORT as u8;
    n_ph_list2 = 1;
    (*tr).prev_last_stress = 0;
    (*tr).prepause_timeout = 0;
    (*tr).expect_verb = 0;
    (*tr).expect_noun = 0;
    (*tr).expect_past = 0;
    (*tr).expect_verb_s = 0;
    (*tr).phonemes_repeat_count = 0;
    (*tr).end_stressed_vowel = 0;
    (*tr).prev_dict_flags[0] = 0;
    (*tr).prev_dict_flags[1] = 0;
    word_count = 0;
    word_flags = 0;
    next_word_flags = 0;
    sbuf[0] = 0;
    sbuf[1] = b' ' as i8;
    sbuf[2] = b' ' as i8;
    ix = 3;
    prev_in = b' ' as i32;
    words[0].start = ix as u16;
    words[0].flags = 0;
    words[0].length = CalcWordLength(source_index as i32, charix_top, a0(&raw mut charix), a0(&raw mut words), 0) as u8;
    let mut prev_out2: i32 = 0;
    'l5: while !finished && (ix < (((size_of::<[i8; 800]>() as u64) as i32) - 1)) {
        prev_out2 = prev_out;
        utf8_in2(&raw mut prev_out, a0(&raw mut sbuf).offset((ix - 1) as isize), 1);
        if (((*tr).langopts.tone_numbers != 0) && (IsDigit09(prev_out as u32) != 0)) && (IsAlpha(prev_out2 as u32) != 0) {
            prev_out = b'a' as i32;
        }
        if prev_in_save != 0 {
            prev_in = prev_in_save;
            prev_in_save = 0;
        } else if source_index > 0 {
            utf8_in2(&raw mut prev_in, a0(&raw mut source).offset(source_index.wrapping_sub(1) as isize), 1);
        }
        let mut prev_source_index: u32 = source_index;
        if char_inserted != 0 {
            c = char_inserted;
            char_inserted = 0;
        } else {
            source_index = source_index.wrapping_add(utf8_in(&raw mut cc, a0(&raw mut source).offset(source_index as isize)) as u32);
            c = cc;
        }
        if c == 0 {
            finished = true;
            c = b' ' as i32;
            next_in = b' ' as i32;
            next_in_nbytes = 0;
        } else {
            next_in_nbytes = utf8_in(&raw mut next_in, a0(&raw mut source).offset(source_index as isize));
        }
        if c == CTRL_EMBEDDED {
            let mut srcix: i32 = source_index.wrapping_sub(1) as i32;
            if prev_in != (b' ' as i32) {
                c = b' ' as i32;
                prev_in_save = c;
                source_index = source_index.wrapping_sub(1);
            } else {
                embedded_count += EmbeddedCommand(&raw mut source_index);
                prev_in_save = prev_in;
                memset(a0(&raw mut source).offset(srcix as isize) as *mut u8, b' ' as i32, source_index.wrapping_sub(srcix as u32) as u64);
                source_index = srcix as u32;
                continue 'l5;
            }
        }
        if (option_sayas2 == SAYAS_KEY) && (c != (b' ' as i32)) {
            if (prev_in == (b' ' as i32)) && (next_in == (b' ' as i32)) {
                option_sayas2 = SAYAS_SINGLE_CHARS;
            }
            c = towlower2(c as u32, tr);
        }
        if phoneme_mode {
            all_upper_case = FLAG_PHONEMES;
            if (c == (b']' as i32)) && (next_in == (b']' as i32)) {
                phoneme_mode = false;
                source_index = source_index.wrapping_add(1);
                c = b' ' as i32;
            }
        } else if (option_sayas2 & 0xf0) == SAYAS_DIGITS {
            if iswdigit_portable(c as u16) != 0 {
                count_sayas_digits += 1;
                if count_sayas_digits > (option_sayas2 & 0xf) {
                    c = b' ' as i32;
                    space_inserted = true;
                    count_sayas_digits = 0;
                }
            } else {
                count_sayas_digits = 0;
                if iswdigit_portable(prev_out as u16) != 0 {
                    c = b' ' as i32;
                    space_inserted = true;
                }
            }
        } else if (option_sayas2 & 0x10) == 0 {
            if (((c == 0x92) || (c == 0xb4)) || (c == 0x2019)) || (c == 0x2032) {
                c = b'\'' as i32;
            }
            if (((c == 0x2018) || (c == (b'?' as i32))) && (IsAlpha(prev_out as u32) != 0)) && (IsAlpha(next_in as u32) != 0) {
                c = b'\'' as i32;
            }
            if c == CHAR_EMPHASIS {
                c = b' ' as i32;
                word_flags |= FLAG_FOCUS;
            }
            if c == CHAR_COMMA_BREAK {
                c = b' ' as i32;
                word_flags |= FLAG_COMMA_AFTER;
            }
            c = TranslateChar(tr, a0(&raw mut source).offset(source_index as isize), prev_in, c as u32, next_in as u32, &raw mut char_inserted, &raw mut word_flags);
            if c == 8 {
                continue 'l5;
            }
            if char_inserted != 0 {
                next_in = char_inserted;
            }
            if ((IsAlpha(c as u32) == 0) && (IsSpace(c as u32) == 0)) && (wcschr((*tr).punct_within_word, c as u16) == (0 as isize as *mut u16)) {
                if IsAlpha(prev_out as u32) != 0 {
                    if (((*tr).langopts.tone_numbers != 0) && (IsDigit09(c as u32) != 0)) && (IsDigit09(next_in as u32) == 0) {
                    } else {
                        c = b' ' as i32;
                        space_inserted = true;
                    }
                }
            }
            if iswdigit_portable(prev_out as u16) != 0 {
                if (((iswdigit_portable(c as u16) == 0) && (c != (b'.' as i32))) && (c != (b',' as i32))) && (c != (b' ' as i32)) {
                    c = b' ' as i32;
                    space_inserted = true;
                }
            } else {
                if prev_in == (b',' as i32) {
                    if c == (b',' as i32) {
                        c = b' ' as i32;
                    }
                } else {
                    decimal_sep_count = false;
                }
            }
            if c == (b'[' as i32) {
                if (next_in == 2) || ((next_in == (b'[' as i32)) && (option_phoneme_input != 0)) {
                    phoneme_mode = true;
                    source_index = source_index.wrapping_add(1);
                    continue 'l5;
                }
            }
            if IsAlpha(c as u32) != 0 {
                alpha_count += 1;
                if (IsAlpha(prev_out as u32) == 0) || (((*tr).langopts.ideographs != 0) && ((c > 0x3040) || (prev_out > 0x3040))) {
                    if wcschr((*tr).punct_within_word, prev_out as u16) == (0 as isize as *mut u16) {
                        letter_count = 0;
                    }
                    if (prev_out != (b' ' as i32)) && (wcschr((*tr).punct_within_word, prev_out as u16) == (0 as isize as *mut u16)) {
                        c = b' ' as i32;
                        space_inserted = true;
                        if IsBracket(prev_out) == 0 {
                            next_word_flags |= FLAG_NOSPACE;
                        }
                    } else {
                        if iswupper_portable(c as u16) != 0 {
                            word_flags |= FLAG_FIRST_UPPER;
                        }
                        if ((prev_out == (b' ' as i32)) && (iswdigit_portable((*a0(&raw mut sbuf).offset((ix - 2) as isize)) as u16) != 0)) && (iswdigit_portable(prev_in as u16) == 0) {
                            *a0(&raw mut sbuf).offset(post(&raw mut ix, 1) as isize) = b' ' as i8;
                            (*a0(&raw mut words).offset(word_count as isize)).start = (((*a0(&raw mut words).offset(word_count as isize)).start as i32) + 1) as u16;
                        }
                    }
                }
                if c != (b' ' as i32) {
                    letter_count += 1;
                    if (*tr).letter_bits_offset > 0 {
                        if ((c < 0x250) && (prev_out >= (*tr).letter_bits_offset)) || (((c >= (*tr).letter_bits_offset) && (letter_count > 1)) && (prev_out < 0x250)) {
                            if IsAlpha(prev_out as u32) != 0 {
                                c = b' ' as i32;
                                space_inserted = true;
                                word_flags |= FLAG_HYPHEN_AFTER;
                                next_word_flags |= FLAG_HYPHEN;
                            }
                        }
                    }
                }
                if iswupper_portable(c as u16) != 0 {
                    c = towlower2(c as u32, tr);
                    if (*tr).langopts.param[LOPT_CAPS_IN_WORD as usize] != 0 {
                        if syllable_marked == false {
                            char_inserted = c;
                            c = 0x2c8;
                            syllable_marked = true;
                        }
                    } else {
                        if iswlower_portable(prev_in as u16) != 0 {
                            if (prev_out != (b' ' as i32)) && (UpperCaseInWord(tr, a0(&raw mut sbuf).offset(ix as isize), c) == 0) {
                                c = b' ' as i32;
                                space_inserted = true;
                                prev_in_save = c;
                            }
                        } else if ((c != (b' ' as i32)) && (iswupper_portable(prev_in as u16) != 0)) && (iswlower_portable(next_in as u16) != 0) {
                            let mut next2_in: i32 = 0;
                            utf8_in(&raw mut next2_in, a0(&raw mut source).offset(source_index.wrapping_add(next_in_nbytes as u32) as isize));
                            if ((((*tr).translator_name == (((b'n' as i32) << 8) + (b'l' as i32))) && (letter_count == 2)) && (c == (b'j' as i32))) && (prev_in == (b'I' as i32)) {
                            } else if (prev_out != (b' ' as i32)) && (IsAlpha(next2_in as u32) != 0) {
                                c = b' ' as i32;
                                space_inserted = true;
                                prev_in_save = c;
                                next_word_flags |= FLAG_NOSPACE;
                            }
                        }
                    }
                } else {
                    if (all_upper_case != 0) && (letter_count > 2) {
                        if (((*tr).translator_name == (((b'e' as i32) << 8) + (b'n' as i32))) && (c == (b's' as i32))) && (next_in == (b' ' as i32)) {
                            c = b' ' as i32;
                            all_upper_case |= FLAG_HAS_PLURAL;
                            if ((*a0(&raw mut sbuf).offset((ix - 1) as isize)) as i32) == (b'\'' as i32) {
                                *a0(&raw mut sbuf).offset((ix - 1) as isize) = b' ' as i8;
                            }
                        } else {
                            all_upper_case = 0;
                        }
                    } else {
                        all_upper_case = 0;
                    }
                }
            } else if c == (b'-' as i32) {
                if (IsSpace(prev_in as u32) == 0) && (IsAlpha(next_in as u32) != 0) {
                    if prev_out != (b' ' as i32) {
                        c = b' ' as i32;
                        space_inserted = true;
                    } else {
                        word_flags |= FLAG_HYPHEN;
                        if word_count > 0 {
                            (*a0(&raw mut words).offset((word_count - 1) as isize)).flags |= FLAG_HYPHEN_AFTER as u32;
                        }
                        c = b' ' as i32;
                    }
                } else if (prev_in == (b' ' as i32)) && (next_in == (b' ' as i32)) {
                    c = b' ' as i32;
                    pre_pause_add = 4;
                } else if next_in == (b'-' as i32) {
                    source_index = source_index.wrapping_add(1);
                    c = b' ' as i32;
                    pre_pause_add = 4;
                } else if ((prev_out == (b' ' as i32)) && (IsAlpha(prev_out2 as u32) != 0)) && (IsAlpha(prev_in as u32) == 0) {
                    *a0(&raw mut sbuf).offset(post(&raw mut ix, 1) as isize) = b' ' as i8;
                    (*a0(&raw mut words).offset(word_count as isize)).start = (((*a0(&raw mut words).offset(word_count as isize)).start as i32) + 1) as u16;
                }
            } else if c == (b'.' as i32) {
                if prev_out == (b'.' as i32) {
                    c = b' ' as i32;
                    space_inserted = true;
                } else if ((word_count > 0) && (((*a0(&raw mut words).offset((word_count - 1) as isize)).flags & (FLAG_NOSPACE as u32)) == 0)) && (IsAlpha(prev_in as u32) != 0) {
                    (*a0(&raw mut words).offset((word_count - 1) as isize)).flags |= FLAG_HAS_DOT as u32;
                    if (IsSpace(next_in as u32) != 0) || (next_in == (b'-' as i32)) {
                        c = b' ' as i32;
                    }
                }
            } else if c == (b'\'' as i32) {
                if (((prev_in == (b'.' as i32)) && (next_in == (b's' as i32))) || (iswalnum_portable(prev_in as u16) != 0)) && (IsAlpha(next_in as u32) != 0) {
                    single_quoted = false;
                } else if (((*tr).langopts.param[LOPT_APOSTROPHE as usize] & 1) != 0) && (IsAlpha(next_in as u32) != 0) {
                    single_quoted = false;
                } else if (((*tr).langopts.param[LOPT_APOSTROPHE as usize] & 2) != 0) && (IsAlpha(prev_in as u32) != 0) {
                    single_quoted = false;
                } else if (wcschr((*tr).char_plus_apostrophe, prev_in as u16) != (0 as isize as *mut u16)) && (prev_out2 == (b' ' as i32)) {
                    single_quoted = false;
                    if next_in == (b' ' as i32) {
                        source_index = source_index.wrapping_add(1);
                    }
                } else {
                    if (prev_out == (b's' as i32)) && (single_quoted == false) {
                        c = b' ' as i32;
                    } else {
                        if IsSpace(prev_out as u32) != 0 {
                            single_quoted = true;
                        } else {
                            single_quoted = false;
                        }
                        pre_pause_add = 4;
                        c = b' ' as i32;
                    }
                }
            } else if lookupwchar(a0(&raw mut breaks), c) != 0 {
                c = b' ' as i32;
            } else if iswdigit_portable(c as u16) != 0 {
                if (((*tr).langopts.tone_numbers != 0) && (IsAlpha(prev_out as u32) != 0)) && (IsDigit(next_in as u32) == 0) {
                } else if (prev_out != (b' ' as i32)) && (iswdigit_portable(prev_out as u16) == 0) {
                    if (prev_out != (*tr).langopts.decimal_sep) || ((decimal_sep_count == true) && ((*tr).langopts.decimal_sep == (b',' as i32))) {
                        c = b' ' as i32;
                        space_inserted = true;
                    } else {
                        decimal_sep_count = true;
                    }
                } else if ((prev_out == (b' ' as i32)) && (IsAlpha(prev_out2 as u32) != 0)) && (IsAlpha(prev_in as u32) == 0) {
                    *a0(&raw mut sbuf).offset(post(&raw mut ix, 1) as isize) = b' ' as i8;
                    (*a0(&raw mut words).offset(word_count as isize)).start = (((*a0(&raw mut words).offset(word_count as isize)).start as i32) + 1) as u16;
                }
            }
        }
        if IsSpace(c as u32) != 0 {
            if prev_out == (b' ' as i32) {
                word_flags |= FLAG_MULTIPLE_SPACES;
                continue 'l5;
            }
            if (cc == 0x09) || (cc == 0x0a) {
                next_word_flags |= FLAG_MULTIPLE_SPACES;
            }
            if space_inserted {
                j = 0;
                k = source_index.wrapping_sub(1) as i32;
                while (k >= source_index_word) && (((*a0(&raw mut charix).offset(k as isize)) as i32) != 0) {
                    if ((*a0(&raw mut charix).offset(k as isize)) as i32) > 0 {
                        j += 1;
                    }
                    k -= 1;
                }
                (*a0(&raw mut words).offset(word_count as isize)).length = j as u8;
            }
            source_index_word = source_index as i32;
            *a0(&raw mut sbuf).offset(post(&raw mut ix, 1) as isize) = b' ' as i8;
            if (word_count < (N_CLAUSE_WORDS - 1)) && (ix > ((*a0(&raw mut words).offset(word_count as isize)).start as i32)) {
                if embedded_count > 0 {
                    *a0(&raw mut embedded_list).offset((embedded_ix - 1) as isize) |= 0x80;
                    (*a0(&raw mut words).offset(word_count as isize)).flags |= FLAG_EMBEDDED as u32;
                    embedded_count = 0;
                }
                if alpha_count == 0 {
                    all_upper_case &= !FLAG_ALL_UPPER;
                }
                (*a0(&raw mut words).offset(word_count as isize)).pre_pause = pre_pause as u8;
                (*a0(&raw mut words).offset(word_count as isize)).flags |= ((all_upper_case | word_flags) | word_emphasis) as u32;
                if pre_pause > 0 {
                    j = ix;
                    while j > ((*a0(&raw mut words).offset(word_count as isize)).start as i32) {
                        *a0(&raw mut sbuf).offset(j as isize) = *a0(&raw mut sbuf).offset((j - 1) as isize);
                        j -= 1;
                    }
                    *a0(&raw mut sbuf).offset(j as isize) = b' ' as i8;
                    (*a0(&raw mut words).offset(word_count as isize)).start = (((*a0(&raw mut words).offset(word_count as isize)).start as i32) + 1) as u16;
                    ix += 1;
                }
                word_count += 1;
                (*a0(&raw mut words).offset(word_count as isize)).start = ix as u16;
                (*a0(&raw mut words).offset(word_count as isize)).flags = 0;
                (*a0(&raw mut words).offset(word_count as isize)).length = CalcWordLength(source_index as i32, charix_top, a0(&raw mut charix), a0(&raw mut words), word_count) as u8;
                word_flags = next_word_flags;
                next_word_flags = 0;
                pre_pause = 0;
                all_upper_case = FLAG_ALL_UPPER;
                alpha_count = 0;
                syllable_marked = false;
            }
            if space_inserted {
                source_index = prev_source_index;
                char_inserted = 0;
                space_inserted = false;
            }
        } else {
            if ix < (N_TR_SOURCE - 4) {
                ix += utf8_out(c as u32, a0(&raw mut sbuf).offset(ix as isize));
            }
        }
        if pre_pause_add > pre_pause {
            pre_pause = pre_pause_add;
        }
        pre_pause_add = 0;
    }
    if (word_count == 0) && (embedded_count > 0) {
        *a0(&raw mut embedded_list).offset((embedded_ix - 1) as isize) |= 0x80;
        (*a0(&raw mut words).offset(word_count as isize)).flags |= FLAG_EMBEDDED as u32;
        word_count = 1;
    }
    (*tr).clause_end = a0(&raw mut sbuf).offset((ix - 1) as isize);
    *a0(&raw mut sbuf).offset(ix as isize) = 0;
    words[0].pre_pause = 0;
    (*a0(&raw mut words).offset(word_count as isize)).pre_pause = 8;
    if word_count > 0 {
        ix = word_count - 1;
        while (ix > 0) && (IsBracket((*a0(&raw mut sbuf).offset((*a0(&raw mut words).offset(ix as isize)).start as isize)) as i32) != 0) {
            ix -= 1;
        }
        (*a0(&raw mut words).offset(ix as isize)).flags |= FLAG_LAST_WORD as u32;
        if ((terminator & CLAUSE_DOT_AFTER_LAST_WORD) != 0) && (((*a0(&raw mut words).offset((word_count - 1) as isize)).flags & (FLAG_NOSPACE as u32)) == 0) {
            (*a0(&raw mut words).offset((word_count - 1) as isize)).flags |= FLAG_HAS_DOT as u32;
        }
    }
    words[0].flags |= FLAG_FIRST_WORD as u32;
    ix = 0;
    while (ix < word_count) && (n_ph_list2 < ((N_PHONEME_LIST - 7) - 2)) {
        'c11: {
            let mut nx: i32 = 0;
            let mut c_temp: i32 = 0;
            let mut pn: *mut i8 = null_mut();
            let mut pw: *mut i8 = null_mut();
            let mut number_buf: [i8; 150] = [0; 150];
            let mut num_wtab: [WORD_TAB; 50] = [zeroed(); 50];
            count_words += 1;
            if skip_words > 0 {
                skip_words -= 1;
                if skip_words == 0 {
                    skipping_text = false;
                }
            }
            if skipping_text {
                break 'c11;
            }
            current_alphabet = null_mut();
            word = ({ let v_: *mut i8 = a0(&raw mut sbuf).offset((*a0(&raw mut words).offset(ix as isize)).start as isize); pw = v_; v_ });
            if (iswdigit_portable((*word.offset(0)) as u16) != 0) && ((*tr).langopts.break_numbers != (BREAK_THOUSANDS as u32)) {
                pn = a0(&raw mut number_buf);
                'l12: while pn < a0(&raw mut number_buf).offset((size_of::<[i8; 150]>() as u64).wrapping_sub(20) as isize) {
                    if iswdigit_portable((*pw) as u16) != 0 {
                        *post(&raw mut pn, 1) = *post(&raw mut pw, 1);
                    } else if ((((((*pw) as i32) == (*tr).langopts.thousands_sep) && (((*pw.offset(1)) as i32) == (b' ' as i32))) && (iswdigit_portable((*pw.offset(2)) as u16) != 0)) && (((*pw.offset(3)) as i32) != (b' ' as i32))) && (((*pw.offset(4)) as i32) != (b' ' as i32)) {
                        pw = pw.offset(2);
                        ix += 1;
                    } else {
                        nx = dif(pw, word) as i32;
                        memset(word as *mut u8, b' ' as i32, nx as u64);
                        nx = dif(pn, a0(&raw mut number_buf)) as i32;
                        memcpy(word as *mut u8, a0(&raw mut number_buf) as *mut u8, nx as u64);
                        break 'l12;
                    }
                }
                pw = word;
            }
            n_digits = 0;
            while iswdigit_portable((*word.offset(n_digits as isize)) as u16) != 0 {
                n_digits += 1;
            }
            if (n_digits > 4) && (n_digits <= 32) {
                let mut nw: i32 = 0;
                number_buf[0] = b' ' as i8;
                number_buf[1] = b' ' as i8;
                number_buf[2] = b' ' as i8;
                pn = a0(&raw mut number_buf).offset(3);
                nx = n_digits;
                if (n_digits > (*tr).langopts.max_digits) || (((*word.offset(0)) as i32) == (b'0' as i32)) {
                    (*a0(&raw mut words).offset(ix as isize)).flags |= FLAG_INDIVIDUAL_DIGITS as u32;
                }
                'l15: while pn < a0(&raw mut number_buf).offset((size_of::<[i8; 150]>() as u64).wrapping_sub(20) as isize) {
                    if (IsDigit09(({ let v_: i32 = (*post(&raw mut pw, 1)) as i32; c = v_; v_ }) as u32) == 0) && (c != (*tr).langopts.decimal_sep) {
                        break 'l15;
                    }
                    *post(&raw mut pn, 1) = c as i8;
                    nx -= 1;
                    if (nx > 0) && (((*tr).langopts.break_numbers & (1 << (nx))) != 0) {
                        memcpy(a0(&raw mut num_wtab).offset(post(&raw mut nw, 1) as isize) as *mut u8, a0(&raw mut words).offset(ix as isize) as *mut u8, size_of::<WORD_TAB>() as u64);
                        if (*tr).langopts.thousands_sep != (b' ' as i32) {
                            *post(&raw mut pn, 1) = (*tr).langopts.thousands_sep as i8;
                        }
                        *post(&raw mut pn, 1) = b' ' as i8;
                        if ((*a0(&raw mut words).offset(ix as isize)).flags & (FLAG_INDIVIDUAL_DIGITS as u32)) == 0 {
                            if ((*tr).langopts.break_numbers & ((1 << (nx - 1)) as u32)) != 0 {
                                *post(&raw mut pn, 1) = b'0' as i8;
                                *post(&raw mut pn, 1) = b'0' as i8;
                            }
                            if ((*tr).langopts.break_numbers & ((1 << (nx - 2)) as u32)) != 0 {
                                *post(&raw mut pn, 1) = b'0' as i8;
                            }
                        }
                    }
                }
                pw = pw.offset(-1);
                memcpy(a0(&raw mut num_wtab).offset(nw as isize) as *mut u8, a0(&raw mut words).offset(ix as isize) as *mut u8, (size_of::<WORD_TAB>() as u64).wrapping_mul(2));
                j = 1;
                while j <= nw {
                    (*a0(&raw mut num_wtab).offset(j as isize)).flags &= (!(FLAG_MULTIPLE_SPACES | FLAG_EMBEDDED)) as u32;
                    j += 1;
                }
                memcpy(pn as *mut u8, pw as *mut u8, 16);
                *pn.offset(16) = 0;
                nw = 0;
                pw = a0(&raw mut number_buf).offset(3);
                while pw < pn {
                    dict_flags = TranslateWord2(tr, pw, a0(&raw mut num_wtab).offset(post(&raw mut nw, 1) as isize), (*a0(&raw mut words).offset(ix as isize)).pre_pause as i32);
                    while ((*post(&raw mut pw, 1)) as i32) != (b' ' as i32) {
                    }
                    (*a0(&raw mut words).offset(ix as isize)).pre_pause = 0;
                }
            } else {
                pre_pause = 0;
                dict_flags = TranslateWord2(tr, word, a0(&raw mut words).offset(ix as isize), (*a0(&raw mut words).offset(ix as isize)).pre_pause as i32);
                if pre_pause > ((*a0(&raw mut words).offset((ix + 1) as isize)).pre_pause as i32) {
                    (*a0(&raw mut words).offset((ix + 1) as isize)).pre_pause = pre_pause as u8;
                    pre_pause = 0;
                }
                if (dict_flags & FLAG_SPELLWORD) != 0 {
                    pw = word;
                    while ((*pw) as i32) != (b' ' as i32) {
                        memset(a0(&raw mut number_buf) as *mut u8, 0, size_of::<[i8; 150]>() as u64);
                        memset(a0(&raw mut number_buf) as *mut u8, b' ' as i32, 9);
                        nx = utf8_in(&raw mut c_temp, pw);
                        memcpy(a0(&raw mut number_buf).offset(2) as *mut u8, pw as *mut u8, nx as u64);
                        TranslateWord2(tr, a0(&raw mut number_buf).offset(2), a0(&raw mut words).offset(ix as isize), 0);
                        pw = pw.offset(nx as isize);
                    }
                }
                if (((dict_flags & (FLAG_ALLOW_DOT | FLAG_NEEDS_DOT)) != 0) && (ix == ((word_count - 1) - dictionary_skipwords))) && ((terminator & CLAUSE_DOT_AFTER_LAST_WORD) != 0) {
                    clause_pause = 10;
                    if !tone_out.is_null() {
                        *tone_out = 4;
                    }
                }
            }
            if (dict_flags & FLAG_SKIPWORDS) != 0 {
                while dictionary_skipwords > 0 {
                    (*a0(&raw mut words).offset((ix + dictionary_skipwords) as isize)).flags |= FLAG_DELETE_WORD as u32;
                    dictionary_skipwords -= 1;
                }
            }
        }
        ix += 1;
    }
    if embedded_read < embedded_ix {
        Word_EmbeddedCmd();
    }
    ix = 0;
    while ix < 2 {
        let mut p2: *mut PHONEME_LIST2 = null_mut();
        p2 = a0(&raw mut ph_list2).offset((n_ph_list2 + ix) as isize);
        (*p2).phcode = phonPAUSE as u8;
        (*p2).stresslevel = 0;
        (*p2).sourceix = source_index as u16;
        (*p2).synthflags = 0;
        ix += 1;
    }
    n_ph_list2 += 2;
    if (Eof() != 0) && ((word_count == 0) || (option_endpause == 0)) {
        clause_pause = 10;
    }
    MakePhonemeList(tr, clause_pause, new_sentence2);
    phoneme_list[N_PHONEME_LIST as usize].ph = null_mut();
    phoneme_list[N_PHONEME_LIST as usize].sourceix = 1;
    if embedded_count != 0 {
        (*a0(&raw mut phoneme_list).offset((n_phoneme_list - 2) as isize)).synthflags = SFLAG_EMBEDDED as u16;
        *a0(&raw mut embedded_list).offset((embedded_ix - 1) as isize) |= 0x80;
        *a0(&raw mut embedded_list).offset(embedded_ix as isize) = 0x80;
    }
    new_sentence = false;
    if (terminator & CLAUSE_TYPE_SENTENCE) != 0 {
        new_sentence = true;
    }
    if !voice_change.is_null() {
        if (terminator & CLAUSE_TYPE_VOICE_CHANGE) != 0 {
            *voice_change = a0(&raw mut voice_change_name);
        } else {
            *voice_change = null_mut();
        }
    }
}

/// translate.cpp:1672
unsafe fn CalcWordLength(mut source_index: i32, mut charix_top: i32, mut charix: *mut i16, mut words: *mut WORD_TAB, mut word_count: i32) -> i32 {
    let mut j: i32 = 0;
    let mut k: i32 = 0;
    j = source_index;
    while (j < charix_top) && (((*charix.offset(j as isize)) as i32) <= 0) {
        j += 1;
    }
    (*words.offset(word_count as isize)).sourceix = (*charix.offset(j as isize)) as u16;
    k = 0;
    while ((*charix.offset(j as isize)) as i32) != 0 {
        if ((*charix.offset(post(&raw mut j, 1) as isize)) as i32) != (-1) {
            k += 1;
        }
    }
    return k;
}

/// translate.cpp:1687
unsafe fn CombineFlag(mut tr: *mut Translator, mut wtab: *mut WORD_TAB, mut word: *mut i8, mut flags: *mut i32, mut p: *mut u8, mut wordPhonemes: *mut i8) {
    let mut sylimit: i32 = 0;
    sylimit = (*tr).langopts.param[LOPT_COMBINE_WORDS as usize];
    let mut p2: *mut i8 = null_mut();
    p2 = word;
    while ((*p2) as i32) != (b' ' as i32) {
        p2 = p2.offset(1);
    }
    let mut ok: bool = true;
    let mut c_word2: i32 = 0;
    utf8_in(&raw mut c_word2, p2.offset(1));
    if iswalpha_portable(c_word2 as u16) == 0 {
        ok = false;
    }
    let mut flags2: [i32; 2] = [0; 2];
    flags2[0] = 0;
    if ok {
        let mut ph_buf: [i8; 200] = [0; 200];
        strcpy(a0(&raw mut ph_buf), wordPhonemes);
        flags2[0] = TranslateWord(tr, p2.offset(1), wtab.offset(1), null_mut());
        if ((flags2[0] & FLAG_WAS_UNPRONOUNCABLE) != 0) || (((*wordPhonemes.offset(0)) as i32) == phonSWITCH) {
            ok = false;
        }
        if ((sylimit & 0x100) != 0) && ((flags2[0] & FLAG_ALT_TRANS) == 0) {
            ok = false;
        }
        if ((sylimit & 0x200) != 0) && (((*wtab.offset(1)).flags & (FLAG_LAST_WORD as u32)) != 0) {
            ok = false;
        }
        if ok == false {
            strcpy(wordPhonemes, a0(&raw mut ph_buf));
        }
    }
    if ok {
        *p2 = b'-' as i8;
        (*wtab.offset(0)).flags &= (!FLAG_ALL_UPPER) as u32;
        *flags = TranslateWord(translator, word, wtab, null_mut());
        if (sylimit > 0) && (CountSyllables(p) > (sylimit & 0x1f)) {
            *p2 = b' ' as i8;
            *flags = TranslateWord(translator, word, wtab, null_mut());
        } else {
            if (*flags) == 0 {
                *flags = flags2[0];
            }
            *flags |= FLAG_SKIPWORDS;
            dictionary_skipwords = 1;
        }
    }
}

/// translate.cpp:1750
unsafe fn SwitchLanguage(mut word: *mut i8, mut wordPhonemes: *mut i8) {
    let mut lang_name: [i8; 12] = [0; 12];
    let mut ix: i32 = 0;
    word = word.offset(3);
    ix = 0;
    'l1: loop {
        let mut c1: i32 = 0;
        c1 = (*post(&raw mut word, 1)) as i32;
        if (c1 == (b' ' as i32)) || (c1 == 0) {
            break 'l1;
        }
        *a0(&raw mut lang_name).offset(post(&raw mut ix, 1) as isize) = tolower(c1) as i8;
    }
    *a0(&raw mut lang_name).offset(ix as isize) = 0;
    if ({ let v_: i32 = LookupPhonemeTable(a0(&raw mut lang_name)); ix = v_; v_ }) > 0 {
        SelectPhonemeTable(ix);
        *wordPhonemes.offset(0) = phonSWITCH as i8;
        *wordPhonemes.offset(1) = ix as i8;
        *wordPhonemes.offset(2) = 0;
    }
}

/// translate.cpp:1773
pub unsafe fn InitText(mut control: i32) {
    count_sentences = 0;
    count_words = 0;
    end_character_position = 0;
    skip_sentences = 0;
    skip_marker[0] = 0;
    skip_words = 0;
    skip_characters = 0;
    skipping_text = false;
    new_sentence = true;
    option_sayas = 0;
    option_sayas2 = 0;
    option_emphasis = 0;
    word_emphasis = 0;
    embedded_flag = 0;
    InitText2();
    if (control & espeakKEEP_NAMEDATA) == 0 {
        InitNamedata();
    }
}
