// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/translateword.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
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
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;


static mut hex_letters: [*mut i8; 6] = [c!("'e:j"), c!("b'i:"), c!("s'i:"), c!("d'i:"), c!("'i:"), c!("'ef")];
static mut modifiers: [*mut i8; 4] = [null_mut(), c!("_sub"), c!("_sup"), null_mut()];
static mut number_ranges: [i32; 17] = [0x660, 0x6f0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66, 0xe50, 0xed0, 0xf20, 0x1040, 0x1090, 0];

/// translateword.cpp:58
pub unsafe fn TranslateWord3(mut tr: *mut Translator, mut word_start: *mut i8, mut wtab: *mut WORD_TAB, mut word_out: *mut i8, mut any_stressed_words: *mut bool, mut current_alphabet: *mut ALPHABET, mut word_phonemes_: *mut i8, mut size_word_phonemes: u64) -> i32 {
    let mut word1: *mut i8 = null_mut();
    let mut word_length: i32 = 0;
    let mut ix: i32 = 0;
    let mut p: *mut i8 = null_mut();
    let mut pfix: i32 = 0;
    let mut n_chars: i32 = 0;
    let mut dictionary_flags: [u32; 2] = [0; 2];
    let mut dictionary_flags2: [u32; 2] = [0; 2];
    let mut end_type: i32 = 0;
    let mut end_type1: i32 = 0;
    let mut prefix_type: i32 = 0;
    let mut prefix_stress: i32 = 0;
    let mut wordx: *mut i8 = null_mut();
    let mut phonemes: [i8; 200] = [0; 200];
    let mut phonemes2: [i8; 200] = [0; 200];
    let mut prefix_phonemes: [i8; 200] = [0; 200];
    let mut unpron_phonemes: [i8; 200] = [0; 200];
    let mut end_phonemes: [i8; 200] = [0; 200];
    let mut end_phonemes2: [i8; 200] = [0; 200];
    let mut word_copy: [i8; 160] = [0; 160];
    let mut word_copy2: [i8; 160] = [0; 160];
    let mut word_copy_length: i32 = 0;
    let mut prefix_chars: [i8; 65] = [0; 65];
    let mut found: bool = false;
    let mut end_flags: i32 = 0;
    let mut c_temp: i32 = 0;
    let mut first_char: i32 = 0;
    let mut last_char: i32 = 0;
    let mut prefix_flags: i32 = 0;
    let mut more_suffixes: bool = false;
    let mut confirm_prefix: bool = false;
    let mut spell_word: i32 = 0;
    let mut emphasize_allcaps: i32 = 0;
    let mut wflags: i32 = 0;
    let mut was_unpronouncable: i32 = 0;
    let mut loopcount: i32 = 0;
    let mut add_suffix_phonemes: i32 = 0;
    let mut wtab_null: [WORD_TAB; 8] = [zeroed(); 8];
    if wtab.is_null() {
        memset(a0(&raw mut wtab_null) as *mut u8, 0, size_of::<[WORD_TAB; 8]>() as u64);
        wtab = a0(&raw mut wtab_null);
    }
    wflags = (*wtab).flags as i32;
    dictionary_flags[0] = 0;
    dictionary_flags[1] = 0;
    dictionary_flags2[0] = 0;
    dictionary_flags2[1] = 0;
    dictionary_skipwords = 0;
    phonemes[0] = 0;
    unpron_phonemes[0] = 0;
    prefix_phonemes[0] = 0;
    end_phonemes[0] = 0;
    if ((*tr).data_dictlist).is_null() {
        *word_phonemes_.offset(0) = 0;
        return 0;
    }
    word1 = word_start;
    if ((*word1) as i32) == (b' ' as i32) {
        word1 = word1.offset(1);
    }
    wordx = word1;
    utf8_in(&raw mut first_char, wordx);
    word_length = 0;
    while (((*wordx) as i32) != 0) && (((*wordx) as i32) != (b' ' as i32)) {
        wordx = wordx.offset(utf8_in(&raw mut last_char, wordx) as isize);
        word_length += 1;
    }
    word_copy_length = dif(wordx, word_start) as i32;
    if word_copy_length >= N_WORD_BYTES {
        word_copy_length = N_WORD_BYTES - 1;
    }
    memcpy(a0(&raw mut word_copy2) as *mut u8, word_start as *mut u8, word_copy_length as u64);
    spell_word = 0;
    if (word_length == 1) && ((wflags & FLAG_TRANSLATOR2) != 0) {
        utf8_in(&raw mut c_temp, wordx.offset(1));
        if (IsAlpha(c_temp as u32) == 0) || (AlphabetFromChar(last_char) != AlphabetFromChar(c_temp)) {
            spell_word = 1;
        }
    }
    if option_sayas == SAYAS_KEY {
        if word_length == 1 {
            spell_word = 4;
        } else {
            word1 = word1.offset(-1);
            *word1 = b'_' as i8;
            found = LookupDictList(tr, &raw mut word1, a0(&raw mut phonemes), a0(&raw mut dictionary_flags), 0, wtab) != 0;
        }
    }
    if (option_sayas & 0x10) != 0 {
        spell_word = option_sayas & 0xf;
    } else {
        if !found {
            found = LookupDictList(tr, &raw mut word1, a0(&raw mut phonemes), a0(&raw mut dictionary_flags), FLAG_ALLOW_TEXTMODE, wtab) != 0;
        }
        if ((dictionary_flags[0] & ((FLAG_ALLOW_DOT | FLAG_NEEDS_DOT) as u32)) != 0) && (((*wordx.offset(1)) as i32) == (b'.' as i32)) {
            *wordx.offset(1) = b' ' as i8;
        }
        if (dictionary_flags[0] & (FLAG_TEXTMODE as u32)) != 0 {
            if !word_out.is_null() {
                strcpy(word_out, word1);
            }
            return dictionary_flags[0] as i32;
        } else if ((found == false) && ((dictionary_flags[0] & (FLAG_SKIPWORDS as u32)) != 0)) && ((dictionary_flags[0] & (FLAG_ABBREV as u32)) == 0) {
            wordx = word1;
            ix = 0;
            while ix < dictionary_skipwords {
                if ((*wordx) as i32) == (b' ' as i32) {
                    *wordx = b'-' as i8;
                    ix += 1;
                }
                wordx = wordx.offset(1);
            }
        }
        if (word_length == 1) && (dictionary_skipwords == 0) {
            if CheckDottedAbbrev(word1) != 0 {
                dictionary_flags[0] = 0;
                dictionary_flags[1] = 0;
                spell_word = 1;
                if dictionary_skipwords != 0 {
                    dictionary_flags[0] = FLAG_SKIPWORDS as u32;
                }
            }
        }
        if (phonemes[0] as i32) == phonSWITCH {
            strcpy(word_phonemes_, a0(&raw mut phonemes));
            return 0;
        }
        if !found && ((dictionary_flags[0] & (FLAG_ABBREV as u32)) != 0) {
            spell_word = 1;
        }
        if !found && (iswdigit_portable(first_char as u16) != 0) {
            Lookup(tr, c!("_0lang"), word_phonemes_);
            if ((*word_phonemes_.offset(0)) as i32) == phonSWITCH {
                return 0;
            }
            if (((*tr).langopts.numbers2 & NUM2_ENGLISH_NUMERALS) != 0) && (((*wtab).flags & (FLAG_CHAR_REPLACED as u32)) == 0) {
                sprintf(word_phonemes_, c!("%c"), &[V::I(phonSWITCH as i64)]);
                return 0;
            }
            found = TranslateNumber(tr, word1, a0(&raw mut phonemes), a0(&raw mut dictionary_flags), wtab, 0) != 0;
        }
        if !found && ((wflags & FLAG_UPPERS) != FLAG_FIRST_UPPER) {
            if (((*tr).langopts.numbers & NUM_ROMAN) != 0) || ((((*tr).langopts.numbers & NUM_ROMAN_CAPITALS) != 0) && ((wflags & FLAG_ALL_UPPER) != 0)) {
                if ((wflags & FLAG_LAST_WORD) != 0) || (((*wtab.offset(1)).flags & (FLAG_NOSPACE as u32)) == 0) {
                    if (({ let v_: bool = TranslateRoman(tr, word1, a0(&raw mut phonemes), wtab) != 0; found = v_; v_ }) as i32) != 0 {
                        dictionary_flags[0] |= FLAG_ABBREV as u32;
                    }
                }
            }
        }
        if (((wflags & FLAG_ALL_UPPER) != 0) && (word_length > 1)) && (iswalpha_portable(first_char as u16) != 0) {
            if ((option_tone_flags & OPTION_EMPHASIZE_ALLCAPS) != 0) && ((dictionary_flags[0] & (FLAG_ABBREV as u32)) == 0) {
                emphasize_allcaps = FLAG_EMPHASIZED;
            } else if (((!found && ((dictionary_flags[0] & (FLAG_SKIPWORDS as u32)) == 0)) && (word_length < 4)) && ((*tr).clause_lower_count > 3)) && ((*tr).clause_upper_count <= (*tr).clause_lower_count) {
                spell_word = 1;
            }
        }
    }
    if spell_word > 0 {
        phonemes[0] = 0;
        if (SpeakIndividualLetters(tr, word1, a0(&raw mut phonemes), spell_word, current_alphabet, word_phonemes_)).is_null() {
            if word_length > 1 {
                return FLAG_SPELLWORD;
            }
            return 0;
        }
        strcpy(word_phonemes_, a0(&raw mut phonemes));
        if (wflags & FLAG_TRANSLATOR2) != 0 {
            return 0;
        }
        addPluralSuffixes(wflags, tr, last_char as i8, word_phonemes_);
        return (dictionary_flags[0] & (FLAG_SKIPWORDS as u32)) as i32;
    } else if found == false {
        let mut posn: i32 = 0;
        let mut non_initial: bool = false;
        let mut length: i32 = 0;
        posn = 0;
        length = 999;
        wordx = word1;
        'l3: while ((length < 3) && (length > 0)) || ((word_length > 1) && (Unpronouncable(tr, wordx, posn) != 0)) {
            was_unpronouncable = FLAG_WAS_UNPRONOUNCABLE;
            emphasize_allcaps = 0;
            if ((*wordx.offset(0)) as i32) == (b'\'' as i32) {
                break 'l3;
            }
            if posn > 0 {
                non_initial = true;
            }
            wordx = wordx.offset(TranslateLetter(tr, wordx, a0(&raw mut unpron_phonemes), non_initial as i32, current_alphabet) as isize);
            posn += 1;
            if (unpron_phonemes[0] as i32) == phonSWITCH {
                strcpy(word_phonemes_, a0(&raw mut unpron_phonemes));
                if strcmp(a0(&raw mut unpron_phonemes).offset(1), c!("en")) == 0 {
                    return FLAG_SPELLWORD;
                }
                return 0;
            }
            length = 0;
            while ((*wordx.offset(length as isize)) as i32) != (b' ' as i32) {
                length += 1;
            }
        }
        SetSpellingStress(tr, a0(&raw mut unpron_phonemes), 0, posn);
        if ((*wordx) as i32) != (b' ' as i32) {
            if ((unpron_phonemes[0] as i32) != 0) && (((*wordx.offset(0)) as i32) != (b'\'' as i32)) {
                *wordx.offset(-1) = b' ' as i8;
            }
            end_type = TranslateRules(tr, wordx, a0(&raw mut phonemes), N_WORD_PHONEMES, a0(&raw mut end_phonemes), wflags, a0(&raw mut dictionary_flags));
            if (phonemes[0] as i32) == phonSWITCH {
                strcpy(word_phonemes_, a0(&raw mut phonemes));
                return 0;
            }
            if ((phonemes[0] as i32) == 0) && ((end_phonemes[0] as i32) == 0) {
                let mut wc: i32 = 0;
                utf8_in(&raw mut wc, wordx);
                if (word_length == 1) && ((IsAlpha(wc as u32) != 0) || (IsSuperscript(wc) != 0)) {
                    if ({ let v_: *mut i8 = SpeakIndividualLetters(tr, wordx, a0(&raw mut phonemes), spell_word, current_alphabet, word_phonemes_); wordx = v_; v_ }).is_null() {
                        return 0;
                    }
                    strcpy(word_phonemes_, a0(&raw mut phonemes));
                    return 0;
                }
            }
            c_temp = (*wordx.offset(-1)) as i32;
            found = false;
            confirm_prefix = true;
            loopcount = 0;
            while (loopcount < 50) && ((end_type & SUFX_P) != 0) {
                'c6: {
                    if confirm_prefix && ((end_type & SUFX_B) == 0) {
                        let mut end2: i32 = 0;
                        let mut end_phonemes2l: [i8; 200] = [0; 200];
                        phonemes2[0] = 0;
                        end2 = TranslateRules(tr, wordx, a0(&raw mut phonemes2), N_WORD_PHONEMES, a0(&raw mut end_phonemes2l), (wflags | FLAG_NO_PREFIX) | FLAG_NO_TRACE, a0(&raw mut dictionary_flags));
                        if end2 != 0 {
                            RemoveEnding(tr, wordx, end2, a0(&raw mut word_copy));
                            end_type = TranslateRules(tr, wordx, a0(&raw mut phonemes), N_WORD_PHONEMES, a0(&raw mut end_phonemes), wflags | FLAG_NO_TRACE, a0(&raw mut dictionary_flags));
                            memcpy(wordx as *mut u8, a0(&raw mut word_copy) as *mut u8, strlen(a0(&raw mut word_copy)));
                            if (end_type & SUFX_P) == 0 {
                                end_type = end2;
                                strcpy(a0(&raw mut phonemes), a0(&raw mut phonemes2));
                                strcpy(a0(&raw mut end_phonemes), a0(&raw mut end_phonemes2l));
                                if (option_phonemes & espeakPHONEMES_TRACE) != 0 {
                                    DecodePhonemes(a0(&raw mut end_phonemes), a0(&raw mut end_phonemes2l));
                                    fprintf(f_trans, b"  suffix [%s]\x0a\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut end_phonemes2l))]);
                                }
                            }
                            confirm_prefix = false;
                            break 'c6;
                        }
                    }
                    prefix_type = end_type;
                    if (prefix_type & SUFX_V) != 0 {
                        (*tr).expect_verb = 1;
                    }
                    *wordx.offset(-1) = c_temp as i8;
                    if (prefix_type & SUFX_B) == 0 {
                        ix = prefix_type & 0xf;
                        while ix > 0 {
                            wordx = wordx.offset(1);
                            while (((*wordx) as i32) & 0xc0) == 0x80 {
                                wordx = wordx.offset(1);
                            }
                            ix -= 1;
                        }
                    } else {
                        pfix = 1;
                        prefix_chars[0] = 0;
                        n_chars = prefix_type & 0x3f;
                        ix = 0;
                        while ix < n_chars {
                            *a0(&raw mut prefix_chars).offset(post(&raw mut pfix, 1) as isize) = *post(&raw mut wordx, 1);
                            if ((prefix_type & SUFX_B) != 0) && (ix == (n_chars - 1)) {
                                *a0(&raw mut prefix_chars).offset((pfix - 1) as isize) = 0;
                            }
                            ix += 1;
                        }
                        *a0(&raw mut prefix_chars).offset(pfix as isize) = 0;
                    }
                    c_temp = (*wordx.offset(-1)) as i32;
                    *wordx.offset(-1) = b' ' as i8;
                    confirm_prefix = true;
                    wflags |= FLAG_PREFIX_REMOVED;
                    if (prefix_type & SUFX_B) != 0 {
                        let mut wordpf: *mut i8 = null_mut();
                        let mut prefix_phonemes2: [i8; 12] = [0; 12];
                        strncpy0(a0(&raw mut prefix_phonemes2), a0(&raw mut end_phonemes), (size_of::<[i8; 12]>() as u64) as i32);
                        wordpf = a0(&raw mut prefix_chars).offset(1);
                        strcpy(a0(&raw mut prefix_phonemes), a0(&raw mut phonemes));
                        found = LookupDictList(tr, &raw mut wordpf, a0(&raw mut phonemes), a0(&raw mut dictionary_flags), 0, wtab) != 0;
                        if found {
                            strcpy(a0(&raw mut prefix_phonemes), a0(&raw mut phonemes));
                        }
                        if (dictionary_flags[0] & (FLAG_ABBREV as u32)) != 0 {
                            prefix_phonemes[0] = 0;
                            SpeakIndividualLetters(tr, wordpf, a0(&raw mut prefix_phonemes), 1, current_alphabet, word_phonemes_);
                        }
                    } else {
                        strcat(a0(&raw mut prefix_phonemes), a0(&raw mut end_phonemes));
                    }
                    end_phonemes[0] = 0;
                    end_type = 0;
                    found = LookupDictList(tr, &raw mut wordx, a0(&raw mut phonemes), a0(&raw mut dictionary_flags2), SUFX_P, wtab) != 0;
                    if dictionary_flags[0] == 0 {
                        dictionary_flags[0] = dictionary_flags2[0];
                        dictionary_flags[1] = dictionary_flags2[1];
                    } else {
                        prefix_flags = 1;
                    }
                    if found == false {
                        end_type = TranslateRules(tr, wordx, a0(&raw mut phonemes), N_WORD_PHONEMES, a0(&raw mut end_phonemes), wflags & (FLAG_HYPHEN_AFTER | FLAG_PREFIX_REMOVED), a0(&raw mut dictionary_flags));
                        if (phonemes[0] as i32) == phonSWITCH {
                            *wordx.offset(-1) = c_temp as i8;
                            strcpy(word_phonemes_, a0(&raw mut phonemes));
                            return 0;
                        }
                    }
                }
                loopcount += 1;
            }
            if (end_type != 0) && ((end_type & SUFX_P) == 0) {
                end_type1 = end_type;
                strcpy(a0(&raw mut phonemes2), a0(&raw mut phonemes));
                end_flags = RemoveEnding(tr, wordx, end_type, a0(&raw mut word_copy));
                more_suffixes = true;
                while more_suffixes {
                    more_suffixes = false;
                    phonemes[0] = 0;
                    if (prefix_phonemes[0] as i32) != 0 {
                        *wordx.offset(-1) = c_temp as i8;
                        found = LookupDictList(tr, &raw mut word1, a0(&raw mut phonemes), a0(&raw mut dictionary_flags2), end_flags, wtab) != 0;
                        *wordx.offset(-1) = b' ' as i8;
                        if (phonemes[0] as i32) == phonSWITCH {
                            memcpy(wordx as *mut u8, a0(&raw mut word_copy) as *mut u8, strlen(a0(&raw mut word_copy)));
                            strcpy(word_phonemes_, a0(&raw mut phonemes));
                            return 0;
                        }
                        if dictionary_flags[0] == 0 {
                            dictionary_flags[0] = dictionary_flags2[0];
                            dictionary_flags[1] = dictionary_flags2[1];
                        }
                        if found {
                            prefix_phonemes[0] = 0;
                        }
                        if (found == false) && (dictionary_flags2[0] != 0) {
                            prefix_flags = 1;
                        }
                    }
                    if found == false {
                        found = LookupDictList(tr, &raw mut wordx, a0(&raw mut phonemes), a0(&raw mut dictionary_flags2), end_flags, wtab) != 0;
                        if (phonemes[0] as i32) == phonSWITCH {
                            memcpy(wordx as *mut u8, a0(&raw mut word_copy) as *mut u8, strlen(a0(&raw mut word_copy)));
                            strcpy(word_phonemes_, a0(&raw mut phonemes));
                            return 0;
                        }
                        if dictionary_flags[0] == 0 {
                            dictionary_flags[0] = dictionary_flags2[0];
                            dictionary_flags[1] = dictionary_flags2[1];
                        }
                    }
                    if found == false {
                        if (end_type & SUFX_Q) != 0 {
                            strcpy(a0(&raw mut phonemes), a0(&raw mut phonemes2));
                        } else {
                            if (end_flags & FLAG_SUFX) != 0 {
                                wflags |= FLAG_SUFFIX_REMOVED;
                            }
                            if (end_type & SUFX_A) != 0 {
                                wflags |= FLAG_SUFFIX_VOWEL;
                            }
                            if (end_type & SUFX_M) != 0 {
                                strcpy(a0(&raw mut end_phonemes2), a0(&raw mut end_phonemes));
                                end_type = TranslateRules(tr, wordx, a0(&raw mut phonemes), N_WORD_PHONEMES, a0(&raw mut end_phonemes), wflags, a0(&raw mut dictionary_flags));
                                strcat(a0(&raw mut end_phonemes), a0(&raw mut end_phonemes2));
                                if (end_type != 0) && ((end_type & SUFX_P) == 0) {
                                    end_flags = RemoveEnding(tr, wordx, end_type, null_mut());
                                    more_suffixes = true;
                                }
                            } else {
                                TranslateRules(tr, wordx, a0(&raw mut phonemes), N_WORD_PHONEMES, null_mut(), wflags, a0(&raw mut dictionary_flags));
                                end_type = 0;
                            }
                            if (phonemes[0] as i32) == phonSWITCH {
                                strcpy(word_phonemes_, a0(&raw mut phonemes));
                                memcpy(wordx as *mut u8, a0(&raw mut word_copy) as *mut u8, strlen(a0(&raw mut word_copy)));
                                *wordx.offset(-1) = c_temp as i8;
                                return 0;
                            }
                        }
                    }
                }
                if (end_type1 & SUFX_T) == 0 {
                    AppendPhonemes(tr, a0(&raw mut phonemes), N_WORD_PHONEMES, a0(&raw mut end_phonemes));
                    end_phonemes[0] = 0;
                }
                memcpy(wordx as *mut u8, a0(&raw mut word_copy) as *mut u8, strlen(a0(&raw mut word_copy)));
            }
            *wordx.offset(-1) = c_temp as i8;
        }
    }
    addPluralSuffixes(wflags, tr, last_char as i8, word_phonemes_);
    wflags |= emphasize_allcaps;
    add_suffix_phonemes = 0;
    if (end_phonemes[0] as i32) != 0 {
        add_suffix_phonemes = 2;
    }
    prefix_stress = 0;
    p = a0(&raw mut prefix_phonemes);
    while ((*p) as i32) != 0 {
        if (((*p) as i32) == phonSTRESS_P) || (((*p) as i32) == phonSTRESS_P2) {
            prefix_stress = (*p) as i32;
        }
        p = p.offset(1);
    }
    if (prefix_flags != 0) || (prefix_stress != 0) {
        if ((*tr).langopts.param[LOPT_PREFIXES as usize] != 0) || ((prefix_type & SUFX_T) != 0) {
            SetWordStress(tr, a0(&raw mut phonemes), a0(&raw mut dictionary_flags), 3, 0);
            ix = 0;
            {
                let mut pp: *mut i8 = a0(&raw mut prefix_phonemes);
                while ((*pp) as i32) != 0 {
                    if ((*pp) as i32) == phonSTRESS_P {
                        if ix == 0 {
                            ix = 1;
                        } else {
                            *pp = phonSTRESS_3 as i8;
                        }
                    }
                    pp = pp.offset(1);
                }
            }
            snprintf(word_phonemes_, size_word_phonemes, c!("%s%s%s"), &[arg_(a0(&raw mut unpron_phonemes)), arg_(a0(&raw mut prefix_phonemes)), arg_(a0(&raw mut phonemes))]);
            *word_phonemes_.offset((N_WORD_PHONEMES - 1) as isize) = 0;
            SetWordStress(tr, word_phonemes_, a0(&raw mut dictionary_flags), -1, 0);
        } else {
            snprintf(word_phonemes_, size_word_phonemes, c!("%s%s%s"), &[arg_(a0(&raw mut unpron_phonemes)), arg_(a0(&raw mut prefix_phonemes)), arg_(a0(&raw mut phonemes))]);
            *word_phonemes_.offset((N_WORD_PHONEMES - 1) as isize) = 0;
            SetWordStress(tr, word_phonemes_, a0(&raw mut dictionary_flags), -1, 0);
        }
    } else {
        SetWordStress(tr, a0(&raw mut phonemes), a0(&raw mut dictionary_flags), -1, add_suffix_phonemes);
        snprintf(word_phonemes_, size_word_phonemes, c!("%s%s%s"), &[arg_(a0(&raw mut unpron_phonemes)), arg_(a0(&raw mut prefix_phonemes)), arg_(a0(&raw mut phonemes))]);
        *word_phonemes_.offset((N_WORD_PHONEMES - 1) as isize) = 0;
    }
    if (end_phonemes[0] as i32) != 0 {
        ix = strlen(word_phonemes_) as i32;
        *a0(&raw mut end_phonemes).offset(((N_WORD_PHONEMES - 1) - ix) as isize) = 0;
        strcpy(word_phonemes_.offset(ix as isize), a0(&raw mut end_phonemes));
    }
    if (wflags & FLAG_LAST_WORD) != 0 {
        dictionary_flags[0] &= (!FLAG_PAUSE1) as u32;
    }
    if ((wflags & FLAG_HYPHEN) != 0) && (((*tr).langopts.stress_flags & S_HYPEN_UNSTRESS) != 0) {
        ChangeWordStress(tr, word_phonemes_, 3);
    } else if (wflags & FLAG_EMPHASIZED2) != 0 {
        ChangeWordStress(tr, word_phonemes_, 6);
        if (wflags & FLAG_EMPHASIZED) != 0 {
            dictionary_flags[0] |= FLAG_PAUSE1 as u32;
        }
    } else if ((*wtab.offset(dictionary_skipwords as isize)).flags & (FLAG_LAST_WORD as u32)) != 0 {
        if (dictionary_flags[0] & ((FLAG_STRESS_END | FLAG_STRESS_END2) as u32)) != 0 {
            ChangeWordStress(tr, word_phonemes_, 4);
        } else if ((dictionary_flags[0] & (FLAG_UNSTRESS_END as u32)) != 0) && (!any_stressed_words.is_null()) {
            ChangeWordStress(tr, word_phonemes_, 3);
        }
    }
    if (end_type1 & SUFX_F) != 0 {
        (*tr).expect_verb = 2;
        (*tr).expect_verb_s = 2;
    }
    if (dictionary_flags[1] & (FLAG_PASTF as u32)) != 0 {
        (*tr).expect_past = 3;
        (*tr).expect_verb = 0;
        (*tr).expect_noun = 0;
    } else if (dictionary_flags[1] & (FLAG_VERBF as u32)) != 0 {
        (*tr).expect_verb = 2;
        (*tr).expect_verb_s = 0;
        (*tr).expect_noun = 0;
    } else if (dictionary_flags[1] & (FLAG_VERBSF as u32)) != 0 {
        (*tr).expect_verb = 0;
        (*tr).expect_verb_s = 2;
        (*tr).expect_past = 0;
        (*tr).expect_noun = 0;
    } else if (dictionary_flags[1] & (FLAG_NOUNF as u32)) != 0 {
        (*tr).expect_noun = 2;
        (*tr).expect_verb = 0;
        (*tr).expect_verb_s = 0;
        (*tr).expect_past = 0;
    }
    if (((*wordx.offset(0)) as i32) != 0) && ((dictionary_flags[1] & (FLAG_VERB_EXT as u32)) == 0) {
        if (*tr).expect_verb > 0 {
            (*tr).expect_verb -= 1;
        }
        if (*tr).expect_verb_s > 0 {
            (*tr).expect_verb_s -= 1;
        }
        if (*tr).expect_noun > 0 {
            (*tr).expect_noun -= 1;
        }
        if (*tr).expect_past > 0 {
            (*tr).expect_past -= 1;
        }
    }
    if (((word_length == 1) && ((*tr).translator_name == (((b'e' as i32) << 8) + (b'n' as i32)))) && (iswalpha_portable(first_char as u16) != 0)) && (first_char != (b'i' as i32)) {
        dictionary_flags[0] |= FLAG_ALLOW_DOT as u32;
    }
    if (((*tr).langopts.param[LOPT_ALT as usize] & 2) != 0) && ((dictionary_flags[0] & ((FLAG_ALT_TRANS | FLAG_ALT2_TRANS) as u32)) != 0) {
        ApplySpecialAttribute2(tr, word_phonemes_, dictionary_flags[0] as i32);
    }
    dictionary_flags[0] |= was_unpronouncable as u32;
    memcpy(word_start as *mut u8, a0(&raw mut word_copy2) as *mut u8, word_copy_length as u64);
    return dictionary_flags[0] as i32;
}

/// translateword.cpp:673
pub unsafe fn ApplySpecialAttribute2(mut tr: *mut Translator, mut phonemes: *mut i8, mut dict_flags: i32) {
    let mut len: i32 = 0;
    len = strlen(phonemes) as i32;
    if ((*tr).langopts.param[LOPT_ALT as usize] & 2) != 0 {
        {
            let mut ix: i32 = 0;
            'l1: while ix < (len - 1) {
                if ((*phonemes.offset(ix as isize)) as i32) == phonSTRESS_P {
                    let mut p: *mut i8 = null_mut();
                    p = phonemes.offset((ix + 1) as isize);
                    if (dict_flags & FLAG_ALT2_TRANS) != 0 {
                        if ((*p) as i32) == PhonemeCode(b'E' as u32) {
                            *p = PhonemeCode(b'e' as u32) as i8;
                        }
                        if ((*p) as i32) == PhonemeCode(b'O' as u32) {
                            *p = PhonemeCode(b'o' as u32) as i8;
                        }
                    } else {
                        if ((*p) as i32) == PhonemeCode(b'e' as u32) {
                            *p = PhonemeCode(b'E' as u32) as i8;
                        }
                        if ((*p) as i32) == PhonemeCode(b'o' as u32) {
                            *p = PhonemeCode(b'O' as u32) as i8;
                        }
                    }
                    break 'l1;
                }
                ix += 1;
            }
        }
    }
}

/// translateword.cpp:704
unsafe fn ChangeWordStress(mut tr: *mut Translator, mut word: *mut i8, mut new_stress: i32) {
    let mut ix: i32 = 0;
    let mut p: *mut u8 = null_mut();
    let mut max_stress: i32 = 0;
    let mut vowel_count: i32 = 0;
    let mut stressed_syllable: i32 = 0;
    let mut phonetic: [u8; 200] = [0; 200];
    let mut vowel_stress: [i8; 100] = [0; 100];
    strcpy(a0(&raw mut phonetic) as *mut i8, word);
    max_stress = GetVowelStress(tr, a0(&raw mut phonetic), a0(&raw mut vowel_stress), &raw mut vowel_count, &raw mut stressed_syllable, 0);
    if new_stress >= STRESS_IS_PRIMARY {
        ix = 1;
        'l1: while ix < vowel_count {
            if ((*a0(&raw mut vowel_stress).offset(ix as isize)) as i32) >= max_stress {
                *a0(&raw mut vowel_stress).offset(ix as isize) = new_stress as i8;
                break 'l1;
            }
            ix += 1;
        }
    } else {
        ix = 1;
        while ix < vowel_count {
            if ((*a0(&raw mut vowel_stress).offset(ix as isize)) as i32) > new_stress {
                *a0(&raw mut vowel_stress).offset(ix as isize) = new_stress as i8;
            }
            ix += 1;
        }
    }
    ix = 1;
    p = a0(&raw mut phonetic);
    while ((*p) as i32) != 0 {
        if (((*(*a0(&raw mut phoneme_tab).offset((*p) as isize))).type_ as i32) == phVOWEL) && (((*(*a0(&raw mut phoneme_tab).offset((*p) as isize))).phflags & phNONSYLLABIC) == 0) {
            if (((*a0(&raw mut vowel_stress).offset(ix as isize)) as i32) == STRESS_IS_DIMINISHED) || (((*a0(&raw mut vowel_stress).offset(ix as isize)) as i32) > STRESS_IS_UNSTRESSED) {
                *post(&raw mut word, 1) = *a0(&raw mut stress_phonemes).offset(((*a0(&raw mut vowel_stress).offset(ix as isize)) as u8) as isize);
            }
            ix += 1;
        }
        *post(&raw mut word, 1) = (*post(&raw mut p, 1)) as i8;
    }
    *word = 0;
}

/// translateword.cpp:748
unsafe fn SpeakIndividualLetters(mut tr: *mut Translator, mut word: *mut i8, mut phonemes: *mut i8, mut spell_word: i32, mut current_alphabet: *mut ALPHABET, mut word_phonemes_: *mut i8) -> *mut i8 {
    let mut posn: i32 = 0;
    let mut capitals: i32 = 0;
    let mut non_initial: bool = false;
    if spell_word > 2 {
        capitals = 2;
    }
    if spell_word > 1 {
        capitals |= 4;
    }
    while (((*word) as i32) != (b' ' as i32)) && (((*word) as i32) != 0) {
        word = word.offset(TranslateLetter(tr, word, phonemes, capitals | (non_initial as i32), current_alphabet) as isize);
        posn += 1;
        non_initial = true;
        if ((*phonemes.offset(0)) as i32) == phonSWITCH {
            strcpy(word_phonemes_, phonemes);
            return null_mut();
        }
    }
    SetSpellingStress(tr, phonemes, spell_word, posn);
    return word;
}

/// translateword.cpp:785
unsafe fn TranslateLetter(mut tr: *mut Translator, mut word: *mut i8, mut phonemes: *mut i8, mut control: i32, mut current_alphabet: *mut ALPHABET) -> i32 {
    let mut n_bytes: i32 = 0;
    let mut letter: i32 = 0;
    let mut len: i32 = 0;
    let mut alphabet: *mut ALPHABET = null_mut();
    let mut al_offset: i32 = 0;
    let mut al_flags: i32 = 0;
    let mut number: i32 = 0;
    let mut phontab_1: i32 = 0;
    let mut capital: [i8; 30] = [0; 30];
    let mut ph_buf: [i8; 80] = [0; 80];
    let mut ph_buf2: [i8; 80] = [0; 80];
    let mut ph_alphabet: [i8; 80] = [0; 80];
    let mut hexbuf: [i8; 12] = [0; 12];
    static mut pause_string: [i8; 2] = [phonPAUSE as i8, 0];
    ph_buf[0] = 0;
    ph_alphabet[0] = 0;
    capital[0] = 0;
    phontab_1 = (*translator).phoneme_tab_ix;
    n_bytes = utf8_in(&raw mut letter, word);
    if (letter & 0xfff00) == 0x0e000 {
        letter &= 0xff;
    }
    if (control & 2) != 0 {
        if iswupper_portable(letter as u16) != 0 {
            Lookup(tr, c!("_cap"), a0(&raw mut capital));
        }
    }
    letter = towlower2(letter as u32, tr);
    LookupLetter(tr, letter as u32, (*word.offset(n_bytes as isize)) as i32, a0(&raw mut ph_buf), control & 1);
    if (ph_buf[0] as i32) == 0 {
        let mut c: i32 = 0;
        if ({ let v_: i32 = IsSuperscript(letter); c = v_; v_ }) != 0 {
            letter = c & 0x3fff;
            let mut modifier: *mut i8 = null_mut();
            if ((control & 4) != 0) && (!({ let v_: *mut i8 = *a0(&raw mut modifiers).offset((c >> 14) as isize); modifier = v_; v_ }).is_null()) {
                Lookup(tr, modifier, a0(&raw mut capital));
                if (capital[0] as i32) == 0 {
                    capital[2] = SetTranslator3(c!("en")) as i8;
                    Lookup(translator3, modifier, a0(&raw mut capital).offset(3));
                    if (capital[3] as i32) != 0 {
                        capital[0] = phonPAUSE as i8;
                        capital[1] = phonSWITCH as i8;
                        len = strlen(a0(&raw mut capital).offset(3)) as i32;
                        *a0(&raw mut capital).offset((len + 3) as isize) = phonSWITCH as i8;
                        *a0(&raw mut capital).offset((len + 4) as isize) = phontab_1 as i8;
                        *a0(&raw mut capital).offset((len + 5) as isize) = 0;
                    }
                }
            }
        }
        LookupLetter(tr, letter as u32, (*word.offset(n_bytes as isize)) as i32, a0(&raw mut ph_buf), control & 1);
    }
    if (ph_buf[0] as i32) == phonSWITCH {
        strcpy(phonemes, a0(&raw mut ph_buf));
        return 0;
    }
    if ((ph_buf[0] as i32) == 0) && (({ let v_: i32 = NonAsciiNumber(letter); number = v_; v_ }) > 0) {
        LookupLetter(tr, number as u32, 0, a0(&raw mut ph_buf), control & 1);
    }
    al_offset = 0;
    al_flags = 0;
    if !({ let v_: *mut ALPHABET = AlphabetFromChar(letter); alphabet = v_; v_ }).is_null() {
        al_offset = (*alphabet).offset;
        al_flags = (*alphabet).flags;
    }
    if alphabet != current_alphabet {
        current_alphabet = alphabet;
        if ((!alphabet.is_null()) && ((al_flags & AL_DONT_NAME) == 0)) && (al_offset != (*translator).letter_bits_offset) {
            if (((al_flags & AL_DONT_NAME) != 0) || (al_offset == (*translator).langopts.alt_alphabet)) || (al_offset == (*translator).langopts.our_alphabet) {
            } else {
                ph_buf2[0] = 0;
                if Lookup(translator, (*alphabet).name, a0(&raw mut ph_alphabet)) == 0 {
                    ph_alphabet[2] = SetTranslator3(c!("en")) as i8;
                    Lookup(translator3, (*alphabet).name, a0(&raw mut ph_buf2));
                } else if translator != tr {
                    phontab_1 = (*tr).phoneme_tab_ix;
                    strcpy(a0(&raw mut ph_buf2), a0(&raw mut ph_alphabet));
                    ph_alphabet[2] = (*translator).phoneme_tab_ix as i8;
                }
                if (ph_buf2[0] as i32) != 0 {
                    ph_alphabet[0] = phonPAUSE as i8;
                    ph_alphabet[1] = phonSWITCH as i8;
                    strcpy(a0(&raw mut ph_alphabet).offset(3), a0(&raw mut ph_buf2));
                    len = (strlen(a0(&raw mut ph_buf2))).wrapping_add(3) as i32;
                    *a0(&raw mut ph_alphabet).offset(len as isize) = phonSWITCH as i8;
                    *a0(&raw mut ph_alphabet).offset((len + 1) as isize) = phontab_1 as i8;
                    *a0(&raw mut ph_alphabet).offset((len + 2) as isize) = 0;
                }
            }
        }
    }
    if (ph_buf[0] as i32) == 0 {
        let mut language: i32 = 0;
        if (al_offset != 0) && (al_offset == (*translator).langopts.alt_alphabet) {
            language = (*translator).langopts.alt_alphabet_lang;
        } else if ((!alphabet.is_null()) && ((*alphabet).language != 0)) && ((al_flags & AL_NOT_LETTERS) == 0) {
            language = (*alphabet).language;
        } else {
            language = ((b'e' as i32) << 8) + (b'n' as i32);
        }
        if (language != (*tr).translator_name) || (language == (((b'k' as i32) << 8) + (b'o' as i32))) {
            let mut p3: *mut i8 = null_mut();
            let mut hangul_buf: [i8; 12] = [0; 12];
            let mut word_buf: [i8; 5] = [0; 5];
            ph_buf[2] = SetTranslator3(WordToString2(a0(&raw mut word_buf), language as u32)) as i8;
            if !translator3.is_null() {
                let mut code: i32 = 0;
                if (({ let v_: i32 = letter - 0xac00; code = v_; v_ }) >= 0) && (letter <= 0xd7af) {
                    hangul_buf[0] = b' ' as i8;
                    p3 = a0(&raw mut hangul_buf).offset(1);
                    let mut initial: i32 = 0;
                    if ({ let v_: i32 = (code / 28) / 21; initial = v_; v_ }) != 11 {
                        p3 = p3.offset(utf8_out((initial + 0x1100) as u32, p3) as isize);
                    }
                    utf8_out((((code / 28) % 21) + 0x1161) as u32, p3);
                    utf8_out(((code % 28) + 0x11a7) as u32, p3.offset(3));
                    *p3.offset(6) = b' ' as i8;
                    *p3.offset(7) = 0;
                    ph_buf[3] = 0;
                    TranslateRules(translator3, a0(&raw mut hangul_buf).offset(1), a0(&raw mut ph_buf).offset(3), (size_of::<[i8; 80]>() as u64).wrapping_sub(3) as i32, null_mut(), 0, null_mut());
                    SetWordStress(translator3, a0(&raw mut ph_buf).offset(3), null_mut(), -1, 0);
                } else {
                    LookupLetter(translator3, letter as u32, (*word.offset(n_bytes as isize)) as i32, a0(&raw mut ph_buf).offset(3), control & 1);
                }
                if (ph_buf[3] as i32) == phonSWITCH {
                    ph_buf[2] = SetTranslator3(a0(&raw mut ph_buf).offset(4)) as i8;
                    LookupLetter(translator3, letter as u32, (*word.offset(n_bytes as isize)) as i32, a0(&raw mut ph_buf).offset(3), control & 1);
                }
                SelectPhonemeTable((*voice).phoneme_tab_ix);
                if (ph_buf[3] as i32) != 0 {
                    ph_buf[0] = phonPAUSE as i8;
                    ph_buf[1] = phonSWITCH as i8;
                    len = (strlen(a0(&raw mut ph_buf).offset(3))).wrapping_add(3) as i32;
                    *a0(&raw mut ph_buf).offset(len as isize) = phonSWITCH as i8;
                    *a0(&raw mut ph_buf).offset((len + 1) as isize) = (*tr).phoneme_tab_ix as i8;
                    *a0(&raw mut ph_buf).offset((len + 2) as isize) = 0;
                }
            }
        }
    }
    if (ph_buf[0] as i32) == 0 {
        let mut speak_letter_number: i32 = 1;
        if (al_flags & AL_NO_SYMBOL) == 0 {
            if iswalpha_portable(letter as u16) != 0 {
                Lookup(translator, c!("_?A"), a0(&raw mut ph_buf));
            }
            if ((ph_buf[0] as i32) == 0) && (iswspace_portable(letter as u16) == 0) {
                Lookup(translator, c!("_??"), a0(&raw mut ph_buf));
            }
            if (ph_buf[0] as i32) == 0 {
                EncodePhonemes(c!("l'et@"), a0(&raw mut ph_buf), null_mut());
            }
        }
        if ((control & 4) == 0) && ((al_flags & AL_NOT_CODE) != 0) {
            speak_letter_number = 0;
        }
        if speak_letter_number != 0 {
            let mut p2: *mut i8 = null_mut();
            if al_offset == 0x2800 {
                p2 = a0(&raw mut hexbuf);
                {
                    let mut ix: i32 = 0;
                    while ix < 8 {
                        if (letter & (1 << (ix))) != 0 {
                            *post(&raw mut p2, 1) = ((b'1' as i32) + ix) as i8;
                        }
                        ix += 1;
                    }
                }
                *p2 = 0;
            } else {
                sprintf(a0(&raw mut hexbuf), c!("%x"), &[V::I(letter as i64)]);
            }
            let mut pbuf: *mut i8 = null_mut();
            pbuf = a0(&raw mut ph_buf);
            p2 = a0(&raw mut hexbuf);
            while ((*p2) as i32) != 0 {
                pbuf = pbuf.offset(strlen(pbuf) as isize);
                *post(&raw mut pbuf, 1) = phonPAUSE_VSHORT as i8;
                LookupLetter(translator, (*p2) as u32, 0, pbuf, 1);
                if ((((*pbuf.offset(0)) as i32) == 0) || (((*pbuf.offset(0)) as i32) == phonSWITCH)) && (((*p2) as i32) >= (b'a' as i32)) {
                    EncodePhonemes(*a0(&raw mut hex_letters).offset((((*p2) as i32) - (b'a' as i32)) as isize), pbuf, null_mut());
                }
                p2 = p2.offset(1);
            }
            strcat(pbuf, a0(&raw mut pause_string));
        }
    }
    len = strlen(phonemes) as i32;
    if ((*tr).langopts.accents & 2) != 0 {
        sprintf(a0(&raw mut ph_buf2), c!("%c%s%s%s"), &[V::I(0xff as i64), arg_(a0(&raw mut ph_alphabet)), arg_(a0(&raw mut ph_buf)), arg_(a0(&raw mut capital))]);
    } else {
        sprintf(a0(&raw mut ph_buf2), c!("%c%s%s%s"), &[V::I(0xff as i64), arg_(a0(&raw mut ph_alphabet)), arg_(a0(&raw mut capital)), arg_(a0(&raw mut ph_buf))]);
    }
    if (len as u64).wrapping_add(strlen(a0(&raw mut ph_buf2))) < (N_WORD_PHONEMES as u64) {
        strcpy(phonemes.offset(len as isize), a0(&raw mut ph_buf2));
    }
    return n_bytes;
}

/// translateword.cpp:1026
unsafe fn addPluralSuffixes(mut flags: i32, mut tr: *mut Translator, mut last_char: i8, mut word_phonemes_: *mut i8) {
    let mut word_zz: [i8; 4] = [b' ' as i8, b'z' as i8, b'z' as i8, 0];
    let mut word_iz: [i8; 4] = [b' ' as i8, b'i' as i8, b'z' as i8, 0];
    let mut word_ss: [i8; 4] = [b' ' as i8, b's' as i8, b's' as i8, 0];
    if (flags & FLAG_HAS_PLURAL) != 0 {
        if (last_char as i32) == (b'f' as i32) {
            TranslateRules(tr, a0(&raw mut word_ss).offset(1), word_phonemes_, N_WORD_PHONEMES, null_mut(), 0, null_mut());
        } else if ((last_char as i32) == 0) || (strchr_w(c!("hsx"), last_char as i32)).is_null() {
            TranslateRules(tr, a0(&raw mut word_zz).offset(1), word_phonemes_, N_WORD_PHONEMES, null_mut(), 0, null_mut());
        } else {
            TranslateRules(tr, a0(&raw mut word_iz).offset(1), word_phonemes_, N_WORD_PHONEMES, null_mut(), 0, null_mut());
        }
    }
}

/// translateword.cpp:1045
unsafe fn CheckDottedAbbrev(mut word1: *mut i8) -> i32 {
    let mut wc: i32 = 0;
    let mut count: i32 = 0;
    let mut ix: i32 = 0;
    let mut word: *mut i8 = null_mut();
    let mut wbuf: *mut i8 = null_mut();
    let mut word_buf: [i8; 80] = [0; 80];
    word = word1;
    wbuf = a0(&raw mut word_buf);
    'l1: loop {
        let mut ok: i32 = 0;
        let mut nbytes: i32 = utf8_in(&raw mut wc, word);
        if (((*word.offset(nbytes as isize)) as i32) == (b' ' as i32)) && (IsAlpha(wc as u32) != 0) {
            if ((*word.offset((nbytes + 1) as isize)) as i32) == (b'.' as i32) {
                if ((*word.offset((nbytes + 2) as isize)) as i32) == (b' ' as i32) {
                    ok = 1;
                } else if (((*word.offset((nbytes + 2) as isize)) as i32) == (b'\'' as i32)) && (((*word.offset((nbytes + 3) as isize)) as i32) == (b's' as i32)) {
                    nbytes += 2;
                    ok = 2;
                }
            } else if count > 0 {
                ok = 2;
            }
        }
        if ok == 0 {
            break 'l1;
        }
        ix = 0;
        while ix < nbytes {
            *post(&raw mut wbuf, 1) = *word.offset(ix as isize);
            ix += 1;
        }
        count += 1;
        if ok == 2 {
            word = word.offset(nbytes as isize);
            break 'l1;
        }
        word = word.offset((nbytes + 3) as isize);
    }
    if count > 1 {
        ix = dif(wbuf, a0(&raw mut word_buf)) as i32;
        memcpy(word1 as *mut u8, a0(&raw mut word_buf) as *mut u8, ix as u64);
        while word1.offset(ix as isize) < word {
            *word1.offset(post(&raw mut ix, 1) as isize) = b' ' as i8;
        }
        dictionary_skipwords = (count - 1) * 2;
    }
    return count;
}

/// translateword.cpp:1098
unsafe fn NonAsciiNumber(mut letter: i32) -> i32 {
    let mut p: *mut i32 = null_mut();
    let mut base: i32 = 0;
    p = a0(&raw mut number_ranges);
    'l1: while ({ let v_: i32 = *p; base = v_; v_ }) != 0 {
        if letter < base {
            break 'l1;
        }
        if letter < (base + 10) {
            return (letter - base) + (b'0' as i32);
        }
        p = p.offset(1);
    }
    return -1;
}

/// translateword.cpp:1113
unsafe fn Unpronouncable(mut tr: *mut Translator, mut word: *mut i8, mut posn: i32) -> i32 {
    let mut c: i32 = 0;
    let mut c1: i32 = 0;
    let mut vowel_posn: i32 = 9;
    let mut index: i32 = 0;
    let mut count: i32 = 0;
    let mut alphabet: *mut ALPHABET = null_mut();
    utf8_in(&raw mut c, word);
    if ((*tr).letter_bits_offset > 0) && (c < 0x241) {
        return 0;
    }
    if (!({ let v_: *mut ALPHABET = AlphabetFromChar(c); alphabet = v_; v_ }).is_null()) && ((*alphabet).offset != (*tr).letter_bits_offset) {
        return 0;
    }
    if (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] == 1 {
        return 0;
    }
    if ((({ let v_: i32 = (*word) as i32; c = v_; v_ }) == (b' ' as i32)) || (c == 0)) || (c == (b'\'' as i32)) {
        return 0;
    }
    index = 0;
    count = 0;
    'l1: loop {
        index += utf8_in(&raw mut c, word.offset(index as isize));
        if (c == 0) || (c == (b' ' as i32)) {
            break 'l1;
        }
        if (c == (b'\'' as i32)) && ((count > 1) || (posn > 0)) {
            break 'l1;
        }
        if count == 0 {
            c1 = c;
        }
        if (c == (b'\'' as i32)) && ((*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] == 3) {
        } else {
            count += 1;
        }
        if IsVowel(tr, c) != 0 {
            vowel_posn = count;
            break 'l1;
        }
        if (c != (b'\'' as i32)) && (iswalpha_portable(c as u16) == 0) {
            return 0;
        }
    }
    if (vowel_posn > 2) && ((*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] == 2) {
        return Unpronouncable2(tr, word);
    }
    if c1 == (*tr).langopts.param[LOPT_UNPRONOUNCABLE as usize] {
        vowel_posn -= 1;
    }
    if vowel_posn > (((*tr).langopts.max_initial_consonants as i32) + 1) {
        return 1;
    }
    return 0;
}

/// translateword.cpp:1186
unsafe fn Unpronouncable2(mut tr: *mut Translator, mut word: *mut i8) -> i32 {
    let mut c: i32 = 0;
    let mut end_flags: i32 = 0;
    let mut ph_buf: [i8; 200] = [0; 200];
    ph_buf[0] = 0;
    c = (*word.offset(-1)) as i32;
    *word.offset(-1) = b' ' as i8;
    end_flags = TranslateRules(tr, word, a0(&raw mut ph_buf), (size_of::<[i8; 200]>() as u64) as i32, null_mut(), FLAG_UNPRON_TEST as i32, null_mut());
    *word.offset(-1) = c as i8;
    if (end_flags == 0) || ((end_flags & SUFX_UNPRON) != 0) {
        return 1;
    }
    return 0;
}
