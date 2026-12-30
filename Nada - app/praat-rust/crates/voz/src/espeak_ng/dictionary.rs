// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/dictionary.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2014 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2013-2017 Reece H. Dunn
use super::apoyo::*;
use super::tipos::*;
#[allow(unused_imports)] use super::case::*;
#[allow(unused_imports)] use super::categories::*;
#[allow(unused_imports)] use super::common::*;
#[allow(unused_imports)] use super::compiledict::*;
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

const N_REMOVE_ACCENT: i32 = 0x25e;
const N_PHON_OUT: i32 = 500;
pub static mut dictionary_skipwords: i32 = 0;
pub static mut dictionary_name: [i8; 40] = [0; 40];
static mut diereses_list: [u16; 7] = [0xe4, 0xeb, 0xef, 0xf6, 0xfc, 0xff, 0];
static mut remove_accent: [u8; 606] = [b'a', b'a', b'a', b'a', b'a', b'a', b'a', b'c', b'e', b'e', b'e', b'e', b'i', b'i', b'i', b'i', b'd', b'n', b'o', b'o', b'o', b'o', b'o', 0, b'o', b'u', b'u', b'u', b'u', b'y', b't', b's', b'a', b'a', b'a', b'a', b'a', b'a', b'a', b'c', b'e', b'e', b'e', b'e', b'i', b'i', b'i', b'i', b'd', b'n', b'o', b'o', b'o', b'o', b'o', 0, b'o', b'u', b'u', b'u', b'u', b'y', b't', b'y', b'a', b'a', b'a', b'a', b'a', b'a', b'c', b'c', b'c', b'c', b'c', b'c', b'c', b'c', b'd', b'd', b'd', b'd', b'e', b'e', b'e', b'e', b'e', b'e', b'e', b'e', b'e', b'e', b'g', b'g', b'g', b'g', b'g', b'g', b'g', b'g', b'h', b'h', b'h', b'h', b'i', b'i', b'i', b'i', b'i', b'i', b'i', b'i', b'i', b'i', b'i', b'i', b'j', b'j', b'k', b'k', b'k', b'l', b'l', b'l', b'l', b'l', b'l', b'l', b'l', b'l', b'l', b'n', b'n', b'n', b'n', b'n', b'n', b'n', b'n', b'n', b'o', b'o', b'o', b'o', b'o', b'o', b'o', b'o', b'r', b'r', b'r', b'r', b'r', b'r', b's', b's', b's', b's', b's', b's', b's', b's', b't', b't', b't', b't', b't', b't', b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'w', b'w', b'y', b'y', b'y', b'z', b'z', b'z', b'z', b'z', b'z', b's', b'b', b'b', b'b', b'b', 0, 0, b'o', b'c', b'c', b'd', b'd', b'd', b'd', b'd', b'e', b'e', b'e', b'f', b'f', b'g', b'g', b'h', b'i', b'i', b'k', b'k', b'l', b'l', b'm', b'n', b'n', b'o', b'o', b'o', b'o', b'o', b'p', b'p', b'y', 0, 0, b's', b's', b't', b't', b't', b't', b'u', b'u', b'u', b'v', b'y', b'y', b'z', b'z', b'z', b'z', b'z', b'z', b'z', 0, 0, 0, b'w', b't', b't', b't', b'k', b'd', b'd', b'd', b'l', b'l', b'l', b'n', b'n', b'n', b'a', b'a', b'i', b'i', b'o', b'o', b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'e', b'a', b'a', b'a', b'a', b'a', b'a', b'g', b'g', b'g', b'g', b'k', b'k', b'o', b'o', b'o', b'o', b'z', b'z', b'j', b'd', b'd', b'd', b'g', b'g', b'w', b'w', b'n', b'n', b'a', b'a', b'a', b'a', b'o', b'o', b'a', b'a', b'a', b'a', b'e', b'e', b'e', b'e', b'i', b'i', b'i', b'i', b'o', b'o', b'o', b'o', b'r', b'r', b'r', b'r', b'u', b'u', b'u', b'u', b's', b's', b't', b't', b'y', b'y', b'h', b'h', b'n', b'd', b'o', b'o', b'z', b'z', b'a', b'a', b'e', b'e', b'o', b'o', b'o', b'o', b'o', b'o', b'o', b'o', b'y', b'y', b'l', b'n', b't', b'j', b'd', b'q', b'a', b'c', b'c', b'l', b't', b's', b'z', 0, 0, b'b', b'u', b'v', b'e', b'e', b'j', b'j', b'q', b'q', b'r', b'r', b'y', b'y', b'a', b'a', b'a', b'b', b'o', b'c', b'd', b'd', b'e', b'e', b'e', b'e', b'e', b'e', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
static mut ipa1: [u16; 96] = [0x20, 0x21, 0x22, 0x2b0, 0x24, 0x25, 0x0e6, 0x2c8, 0x28, 0x29, 0x27e, 0x2b, 0x2cc, 0x2d, 0x2e, 0x2f, 0x252, 0x31, 0x32, 0x25c, 0x34, 0x35, 0x36, 0x37, 0x275, 0x39, 0x2d0, 0x2b2, 0x3c, 0x3d, 0x3e, 0x294, 0x259, 0x251, 0x3b2, 0xe7, 0xf0, 0x25b, 0x46, 0x262, 0x127, 0x26a, 0x25f, 0x4b, 0x26b, 0x271, 0x14b, 0x254, 0x3a6, 0x263, 0x280, 0x283, 0x3b8, 0x28a, 0x28c, 0x153, 0x3c7, 0xf8, 0x292, 0x32a, 0x5c, 0x5d, 0x5e, 0x5f, 0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x261, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x303, 0x7f];
static mut phon_out_buf: *mut i8 = null_mut();
static mut phon_out_size: u32 = 0;
pub static mut stress_phonemes: [i8; 7] = [phonSTRESS_D as i8, phonSTRESS_U as i8, phonSTRESS_2 as i8, phonSTRESS_3 as i8, phonSTRESS_P as i8, phonSTRESS_P2 as i8, phonSTRESS_TONIC as i8];

/// dictionary.cpp:99
unsafe fn Reverse4Bytes(mut word: i32) -> i32 {
    return word;
}

/// dictionary.cpp:116
unsafe fn InitGroups(mut tr: *mut Translator) {
    let mut ix: i32 = 0;
    let mut p: *mut i8 = null_mut();
    let mut p_name: *mut i8 = null_mut();
    let mut c: u8 = 0;
    let mut c2: u8 = 0;
    let mut len: i32 = 0;
    (*tr).n_groups2 = 0;
    ix = 0;
    while ix < 256 {
        *(a0(&raw mut (*tr).groups1)).offset(ix as isize) = null_mut();
        *(a0(&raw mut (*tr).groups2_count)).offset(ix as isize) = 0;
        *(a0(&raw mut (*tr).groups2_start)).offset(ix as isize) = 255;
        ix += 1;
    }
    memset(a0(&raw mut (*tr).letterGroups) as *mut u8, 0, size_of::<[*mut i8; 95]>() as u64);
    memset(a0(&raw mut (*tr).groups3) as *mut u8, 0, size_of::<[*mut i8; 128]>() as u64);
    p = (*tr).data_dictrules;
    if ((*p) as i32) != RULE_GROUP_END {
        'l3: while ((*p) as i32) != 0 {
            if ((*p) as i32) != RULE_GROUP_START {
                fprintf(null_mut(), b"Bad rules data in '%s_dict' at 0x%x (%c)\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut dictionary_name)), V::I((dif(p, (*tr).data_dictrules) as u32) as i64), V::I((*p) as i64)]);
                break 'l3;
            }
            p = p.offset(1);
            if ((*p.offset(0)) as i32) == RULE_REPLACEMENTS {
                p = (((p as i64) + 4) & ((!3) as i64)) as isize as *mut i8;
                (*tr).langopts.replace_chars = p as *mut u8;
                while is_str_totally_null(p, 4) == 0 {
                    p = p.offset(1);
                }
                while ((*p) as i32) != RULE_GROUP_END {
                    p = p.offset(1);
                }
                p = p.offset(1);
                continue 'l3;
            }
            if ((*p.offset(0)) as i32) == RULE_LETTERGP2 {
                ix = ((*p.offset(1)) as i32) - (b'A' as i32);
                if ix < 0 {
                    ix += 256;
                }
                p = p.offset(2);
                if (ix >= 0) && (ix < N_LETTER_GROUPS) {
                    *(a0(&raw mut (*tr).letterGroups)).offset(ix as isize) = p;
                }
            } else {
                len = strlen(p) as i32;
                p_name = p;
                c = (*p_name.offset(0)) as u8;
                c2 = (*p_name.offset(1)) as u8;
                p = p.offset((len + 1) as isize);
                if len == 1 {
                    *(a0(&raw mut (*tr).groups1)).offset(c as isize) = p;
                } else if len == 0 {
                    (*tr).groups1[0] = p;
                } else if (c as i32) == 1 {
                    *(a0(&raw mut (*tr).groups3)).offset(((c2 as i32) - 1) as isize) = p;
                } else {
                    if ((*(a0(&raw mut (*tr).groups2_start)).offset(c as isize)) as i32) == 255 {
                        *(a0(&raw mut (*tr).groups2_start)).offset(c as isize) = (*tr).n_groups2 as u8;
                    }
                    *(a0(&raw mut (*tr).groups2_count)).offset(c as isize) = (((*(a0(&raw mut (*tr).groups2_count)).offset(c as isize)) as i32) + 1) as u8;
                    *(a0(&raw mut (*tr).groups2)).offset((*tr).n_groups2 as isize) = p;
                    *(a0(&raw mut (*tr).groups2_name)).offset(post(&raw mut (*tr).n_groups2, 1) as isize) = ((c as i32) + ((c2 as i32) << 8)) as u32;
                }
            }
            while ((*p) as i32) != RULE_GROUP_END {
                p = p.offset((strlen(p)).wrapping_add(1) as isize);
            }
            p = p.offset(1);
        }
    }
}

/// dictionary.cpp:198
pub unsafe fn LoadDictionary(mut tr: *mut Translator, mut name: *mut i8, mut no_error: i32) -> i32 {
    let mut hash: i32 = 0;
    let mut p: *mut i8 = null_mut();
    let mut pw: *mut i32 = null_mut();
    let mut length: i32 = 0;
    let mut f: *mut structFileInMemory = null_mut();
    let mut size: i32 = 0;
    let mut fname: [i8; 250] = [0; 250];
    Melder_assert(strlen(name) < 40);
    if a0(&raw mut dictionary_name) != name {
        strncpy(a0(&raw mut dictionary_name), name, 40);
    }
    if a0(&raw mut (*tr).dictionary_name) != name {
        strncpy(a0(&raw mut (*tr).dictionary_name), name, 40);
    }
    sprintf(a0(&raw mut fname), c!("%s%c%s_dict"), &[arg_(a0(&raw mut path_home)), V::I(PATHSEP as i64), arg_(name)]);
    size = GetFileLength(a0(&raw mut fname));
    if !((*tr).data_dictlist).is_null() {
        free((*tr).data_dictlist as *mut u8);
        (*tr).data_dictlist = null_mut();
    }
    f = FileInMemorySet_fopen(theEspeakPraatFileInMemorySet(), a0(&raw mut fname), c!("rb"));
    if f.is_null() || (size <= 0) {
        if no_error == 0 {
            fprintf(null_mut(), b"Can't read dictionary file: '%s'\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut fname))]);
        }
        if !f.is_null() {
            FileInMemory_fclose(f);
        }
        return 1;
    }
    if ({ let v_: *mut i8 = malloc(size as u64) as *mut i8; (*tr).data_dictlist = v_; v_ }).is_null() {
        FileInMemory_fclose(f);
        return 3;
    }
    size = FileInMemory_fread((*tr).data_dictlist as *mut u8, 1, size as u64, f) as i32;
    FileInMemory_fclose(f);
    pw = (*tr).data_dictlist as *mut i32;
    length = Reverse4Bytes(*pw.offset(1));
    if (size as u64) <= (N_HASH_DICT as u64).wrapping_add((size_of::<i32>() as u64).wrapping_mul(2)) {
        fprintf(null_mut(), b"Empty _dict file: '%s\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut fname))]);
        return 2;
    }
    if ((Reverse4Bytes(*pw.offset(0)) != N_HASH_DICT) || (length <= 0)) || (length > 0x8000000) {
        fprintf(null_mut(), b"Bad data: '%s' (%x length=%x)\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut fname)), V::I(Reverse4Bytes(*pw.offset(0)) as i64), V::I(length as i64)]);
        return 2;
    }
    (*tr).data_dictrules = ((*tr).data_dictlist).offset(length as isize);
    InitGroups(tr);
    p = ((*tr).data_dictlist).offset(8);
    hash = 0;
    while hash < N_HASH_DICT {
        *(a0(&raw mut (*tr).dict_hashtab)).offset(hash as isize) = p;
        while ({ let v_: i32 = (*(p as *mut u8)) as i32; length = v_; v_ }) != 0 {
            p = p.offset(length as isize);
        }
        p = p.offset(1);
        hash += 1;
    }
    if ((*tr).dict_min_size > 0) && ((size as u32) < ((*tr).dict_min_size as u32)) {
        fprintf(null_mut(), b"Full dictionary is not installed for '%s'\x0a\0".as_ptr() as *mut i8, &[arg_(name)]);
    }
    return 0;
}

/// dictionary.cpp:278
pub unsafe fn HashDictionary(mut string: *mut i8) -> i32 {
    let mut c: i32 = 0;
    let mut chars: i32 = 0;
    let mut hash: i32 = 0;
    while ({ let v_: i32 = ((*post(&raw mut string, 1)) as i32) & 0xff; c = v_; v_ }) != 0 {
        hash = (hash * 8) + c;
        hash = (hash & 0x3ff) ^ (hash >> 8);
        chars += 1;
    }
    return (hash + chars) & 0x3ff;
}

/// dictionary.cpp:299
pub unsafe fn EncodePhonemes(mut p: *mut i8, mut outptr: *mut i8, mut bad_phoneme: *mut i32) -> *mut i8 {
    let mut ix: i32 = 0;
    let mut c: u8 = 0;
    let mut count: i32 = 0;
    let mut max: i32 = 0;
    let mut max_ph: i32 = 0;
    let mut consumed: i32 = 0;
    let mut mnemonic_word: u32 = 0;
    if !bad_phoneme.is_null() {
        *bad_phoneme = 0;
    }
    while ((((*p) as u8) as i32) < 0x80) && (isspace((*p) as i32) != 0) {
        p = p.offset(1);
    }
    while ((({ let v_: u8 = (*p) as u8; c = v_; v_ }) as i32) != 0) && (isspace(c as i32) == 0) {
        consumed = 0;
        's3: {
            'k5: {
            'k4: {
            match c as i32 {
                124 /* '| */ => break 'k4,
                _ => break 'k5,
            }
            }
            // 124 /* '| */
            if (({ let v_: u8 = (*p.offset(1)) as u8; c = v_; v_ }) as i32) == (b'|' as i32) {
            } else {
                p = p.offset(1);
                break 's3;
            }
            }
            // _
            max = -1;
            max_ph = 0;
            ix = 1;
            while ix < n_phoneme_tab {
                'c7: {
                    if (*a0(&raw mut phoneme_tab).offset(ix as isize)).is_null() {
                        break 'c7;
                    }
                    if ((*(*a0(&raw mut phoneme_tab).offset(ix as isize))).type_ as i32) == phINVALID {
                        break 'c7;
                    }
                    count = 0;
                    mnemonic_word = (*(*a0(&raw mut phoneme_tab).offset(ix as isize))).mnemonic;
                    while (((({ let v_: u8 = (*p.offset(count as isize)) as u8; c = v_; v_ }) as i32) > (b' ' as i32)) && (count < 4)) && ((c as u32) == ((mnemonic_word >> (count * 8)) & 0xff)) {
                        count += 1;
                    }
                    if (count > max) && ((count == 4) || (((mnemonic_word >> (count * 8)) & 0xff) == 0)) {
                        max = count;
                        max_ph = (*(*a0(&raw mut phoneme_tab).offset(ix as isize))).code as i32;
                    }
                }
                ix += 1;
            }
            if max_ph == 0 {
                if !bad_phoneme.is_null() {
                    utf8_in(bad_phoneme, p);
                }
                *post(&raw mut outptr, 1) = 0;
                return p.offset(1);
            }
            if max <= 0 {
                max = 1;
            }
            p = p.offset((consumed + max) as isize);
            *post(&raw mut outptr, 1) = max_ph as i8;
            if max_ph == phonSWITCH {
                let mut p_lang: *mut i8 = outptr;
                while (isspace(({ let v_: u8 = (*p) as u8; c = v_; v_ }) as i32) == 0) && ((c as i32) != 0) {
                    p = p.offset(1);
                    *post(&raw mut outptr, 1) = tolower(c as i32) as i8;
                }
                *outptr = 0;
                if (c as i32) == 0 {
                    if strcmp(p_lang, c!("en")) == 0 {
                        *p_lang = 0;
                        return p;
                    }
                } else {
                    *post(&raw mut outptr, 1) = b'|' as i8;
                }
            }
            break 's3;
        }
    }
    *outptr = 0;
    return p;
}

/// dictionary.cpp:395
pub unsafe fn DecodePhonemes(mut inptr: *mut i8, mut outptr: *mut i8) {
    let mut phcode: u8 = 0;
    let mut c: u8 = 0;
    let mut mnem: u32 = 0;
    let mut ph: *mut PHONEME_TAB = null_mut();
    static mut stress_chars: [i8; 9] = [61, 61, 44, 44, 39, 42, 32, 32, 0];
    sprintf(outptr, c!("* "), &[]);
    'l1: while (({ let v_: u8 = (*post(&raw mut inptr, 1)) as u8; phcode = v_; v_ }) as i32) > 0 {
        if (phcode as i32) == 255 {
            continue 'l1;
        }
        if ({ let v_: *mut PHONEME_TAB = *a0(&raw mut phoneme_tab).offset(phcode as isize); ph = v_; v_ }).is_null() {
            continue 'l1;
        }
        if ((((*ph).type_ as i32) == phSTRESS) && (((*ph).std_length as i32) <= 4)) && (((*ph).program as i32) == 0) {
            if ((*ph).std_length as i32) > 1 {
                *post(&raw mut outptr, 1) = *a0(&raw mut stress_chars).offset((*ph).std_length as isize);
            }
        } else {
            mnem = (*ph).mnemonic;
            while (({ let v_: u8 = (mnem & 0xff) as u8; c = v_; v_ }) as i32) != 0 {
                *post(&raw mut outptr, 1) = c as i8;
                mnem = mnem >> 8;
            }
            if (phcode as i32) == phonSWITCH {
                while isalpha((*inptr) as i32) != 0 {
                    *post(&raw mut outptr, 1) = *post(&raw mut inptr, 1);
                }
            }
        }
    }
    *outptr = 0;
}

/// dictionary.cpp:444
pub unsafe fn WritePhMnemonic(mut phon_out: *mut i8, mut ph: *mut PHONEME_TAB, mut plist: *mut PHONEME_LIST, mut use_ipa: i32, mut flags: *mut i32) -> *mut i8 {
    let mut c: i32 = 0;
    let mut mnem: i32 = 0;
    let mut len: i32 = 0;
    let mut first: bool = false;
    let mut ix: i32 = 0;
    let mut p: *mut i8 = null_mut();
    let mut phdata: PHONEME_DATA = zeroed();
    if ((*ph).code as i32) == phonEND_WORD {
        *phon_out.offset(0) = 0;
        return phon_out;
    }
    if ((*ph).code as i32) == phonSWITCH {
        p = a0(&raw mut (*a0(&raw mut phoneme_tab_list).offset((*plist).tone_ph as isize)).name);
        sprintf(phon_out, c!("(%s)"), &[arg_(p)]);
        return phon_out.offset(strlen(phon_out) as isize);
    }
    if use_ipa != 0 {
        phdata.ipa_string[0] = 0;
        if plist.is_null() {
            InterpretPhoneme2((*ph).code as i32, &raw mut phdata);
        } else {
            InterpretPhoneme(null_mut(), 0, plist, &raw mut phdata, null_mut());
        }
        p = a0(&raw mut phdata.ipa_string);
        if ((*p) as i32) == 0x20 {
            *phon_out = 0;
            return phon_out;
        }
        if (((*p) as i32) != 0) && ((((*p) as i32) & 0xff) < 0x20) {
            if !flags.is_null() {
                *flags = (*p) as i32;
            }
            p = p.offset(1);
        }
        len = strlen(p) as i32;
        if len > 0 {
            strcpy(phon_out, p);
            phon_out = phon_out.offset(len as isize);
            *phon_out = 0;
            return phon_out;
        }
    }
    first = true;
    mnem = (*ph).mnemonic as i32;
    'l1: while ({ let v_: i32 = mnem & 0xff; c = v_; v_ }) != 0 {
        'c2: {
            if c == (b'/' as i32) {
                break 'l1;
            }
            if use_ipa != 0 {
                if first && (c == (b'_' as i32)) {
                    break 'l1;
                }
                if (c == (b'#' as i32)) && (((*ph).type_ as i32) == phVOWEL) {
                    break 'l1;
                }
                if !first && (IsDigit09(c as u32) != 0) {
                    break 'c2;
                }
                if (c >= 0x20) && (c < 128) {
                    c = (*a0(&raw mut ipa1).offset((c - 0x20) as isize)) as i32;
                }
                ix += utf8_out(c as u32, phon_out.offset(ix as isize));
            } else {
                *phon_out.offset(post(&raw mut ix, 1) as isize) = c as i8;
            }
            first = false;
        }
        mnem = mnem >> 8;
    }
    phon_out = phon_out.offset(ix as isize);
    *phon_out = 0;
    return phon_out;
}

/// dictionary.cpp:529
pub unsafe fn GetTranslatedPhonemeString(mut phoneme_mode: i32) -> *mut i8 {
    let mut ix: i32 = 0;
    let mut len: u32 = 0;
    let mut phon_out_ix: i32 = 0;
    let mut stress: i32 = 0;
    let mut c: i32 = 0;
    let mut p: *mut i8 = null_mut();
    let mut buf: *mut i8 = null_mut();
    let mut count: i32 = 0;
    let mut flags: i32 = 0;
    let mut use_ipa: i32 = 0;
    let mut use_tie: i32 = 0;
    let mut separate_phonemes: i32 = 0;
    let mut phon_buf: [i8; 30] = [0; 30];
    let mut phon_buf2: [i8; 30] = [0; 30];
    let mut plist: *mut PHONEME_LIST = null_mut();
    static mut stress_chars: [i8; 7] = [61, 61, 44, 44, 39, 39, 0];
    if phon_out_buf.is_null() {
        phon_out_size = N_PHON_OUT as u32;
        if ({ let v_: *mut i8 = malloc(phon_out_size as u64) as *mut i8; phon_out_buf = v_; v_ }).is_null() {
            phon_out_size = 0;
            return c!("");
        }
    }
    use_ipa = phoneme_mode & espeakPHONEMES_IPA;
    if (phoneme_mode & espeakPHONEMES_TIE) != 0 {
        use_tie = phoneme_mode >> 8;
        separate_phonemes = 0;
    } else {
        separate_phonemes = phoneme_mode >> 8;
        use_tie = 0;
    }
    ix = 1;
    while ix < (n_phoneme_list - 2) {
        buf = a0(&raw mut phon_buf);
        plist = a0(&raw mut phoneme_list).offset(ix as isize);
        WritePhMnemonic(a0(&raw mut phon_buf2), (*plist).ph, plist, use_ipa, &raw mut flags);
        if ((((*plist).newword as i32) & PHLIST_START_OF_WORD) != 0) && ((((*plist).newword as i32) & (PHLIST_START_OF_SENTENCE | PHLIST_START_OF_CLAUSE)) == 0) {
            *post(&raw mut buf, 1) = b' ' as i8;
        }
        if ((*plist).newword == 0) || (separate_phonemes == (b' ' as i32)) {
            if (separate_phonemes != 0) && (ix > 1) {
                utf8_in(&raw mut c, a0(&raw mut phon_buf2));
                if (c < 0x2b0) || (c > 0x36f) {
                    buf = buf.offset(utf8_out(separate_phonemes as u32, buf) as isize);
                }
            }
        }
        if (((*plist).synthflags as i32) & SFLAG_SYLLABLE) != 0 {
            if ({ let v_: i32 = (*plist).stresslevel as i32; stress = v_; v_ }) > 1 {
                c = 0;
                if stress > STRESS_IS_PRIORITY {
                    stress = STRESS_IS_PRIORITY;
                }
                if use_ipa != 0 {
                    c = 0x2cc;
                    if stress > STRESS_IS_SECONDARY {
                        c = 0x02c8;
                    }
                } else {
                    c = (*a0(&raw mut stress_chars).offset(stress as isize)) as i32;
                }
                if c != 0 {
                    buf = buf.offset(utf8_out(c as u32, buf) as isize);
                }
            }
        }
        flags = 0;
        count = 0;
        p = a0(&raw mut phon_buf2);
        while ((*p) as i32) != 0 {
            p = p.offset(utf8_in(&raw mut c, p) as isize);
            if use_tie != 0 {
                if (((count > 0) && ((flags & (1 << (count - 1))) == 0)) && ((c < 0x2b0) || (c > 0x36f))) && (iswalpha_portable(c as u16) != 0) {
                    buf = buf.offset(utf8_out(use_tie as u32, buf) as isize);
                }
            }
            buf = buf.offset(utf8_out(c as u32, buf) as isize);
            count += 1;
        }
        if ((*(*plist).ph).code as i32) != phonSWITCH {
            if (((*plist).synthflags as i32) & SFLAG_LENGTHEN) != 0 {
                buf = WritePhMnemonic(buf, phoneme_tab[phonLENGTHEN as usize], plist, use_ipa, null_mut());
            }
            if ((((*plist).synthflags as i32) & SFLAG_SYLLABLE) != 0) && (((*plist).type_ as i32) != phVOWEL) {
                buf = WritePhMnemonic(buf, phoneme_tab[phonSYLLABIC as usize], plist, use_ipa, null_mut());
            }
            if ((*plist).tone_ph as i32) > 0 {
                buf = WritePhMnemonic(buf, *a0(&raw mut phoneme_tab).offset((*plist).tone_ph as isize), plist, use_ipa, null_mut());
            }
        }
        len = dif(buf, a0(&raw mut phon_buf)) as u32;
        if (phon_out_ix as u32).wrapping_add(len) >= phon_out_size {
            phon_out_size = ((phon_out_ix as u32).wrapping_add(len)).wrapping_add(N_PHON_OUT as u32);
            let mut new_phon_out_buf: *mut i8 = realloc(phon_out_buf as *mut u8, phon_out_size as u64) as *mut i8;
            if new_phon_out_buf.is_null() {
                phon_out_size = 0;
                return c!("");
            } else {
                phon_out_buf = new_phon_out_buf;
            }
        }
        *a0(&raw mut phon_buf).offset(len as isize) = 0;
        strcpy(phon_out_buf.offset(phon_out_ix as isize), a0(&raw mut phon_buf));
        phon_out_ix = (phon_out_ix as u32).wrapping_add(len) as i32;
        ix += 1;
    }
    if phon_out_buf.is_null() {
        return c!("");
    }
    *phon_out_buf.offset(phon_out_ix as isize) = 0;
    return phon_out_buf;
}

/// dictionary.cpp:659
unsafe fn LetterGroupNo(mut rule: *mut i8) -> i32 {
    let mut groupNo: i32 = (*rule) as i32;
    groupNo = groupNo - (b'A' as i32);
    if groupNo < 0 {
        groupNo += 256;
    }
    return groupNo;
}

/// dictionary.cpp:671
unsafe fn IsLetterGroup(mut tr: *mut Translator, mut word: *mut i8, mut group: i32, mut pre: i32) -> i32 {
    let mut p: *mut i8 = null_mut();
    let mut w: *mut i8 = null_mut();
    let mut len: i32 = 0;
    let mut i: i32 = 0;
    p = *(a0(&raw mut (*tr).letterGroups)).offset(group as isize);
    if p.is_null() {
        return -1;
    }
    while ((*p) as i32) != RULE_GROUP_END {
        'skip: {
        if ((*p) as i32) == (b'~' as i32) {
            return 0;
        }
        if pre != 0 {
            len = strlen(p) as i32;
            w = word;
            i = 0;
            while i < (len - 1) {
                w = w.offset(-1);
                if ((*w) as i32) == 0 {
                    break 'skip;
                }
                i += 1;
            }
        } else {
            w = word;
        }
        while (((*p) as i32) == ((*w) as i32)) && (((*w) as i32) != 0) {
            w = w.offset(1);
            p = p.offset(1);
        }
        if ((*p) as i32) == 0 {
            if pre != 0 {
                return len;
            }
            return dif(w, word) as i32;
        }
        }
        while ((*post(&raw mut p, 1)) as i32) != 0 {
        }
    }
    return -1;
}

/// dictionary.cpp:739
unsafe fn IsLetter(mut tr: *mut Translator, mut letter: i32, mut group: i32) -> i32 {
    let mut letter2: i32 = 0;
    if !(*(a0(&raw mut (*tr).letter_groups)).offset(group as isize)).is_null() {
        if !(wcschr(*(a0(&raw mut (*tr).letter_groups)).offset(group as isize), letter as u16)).is_null() {
            return 1;
        }
        return 0;
    }
    if group > 7 {
        return 0;
    }
    if (*tr).letter_bits_offset > 0 {
        if (({ let v_: i32 = letter - (*tr).letter_bits_offset; letter2 = v_; v_ }) > 0) && (letter2 < 0x100) {
            letter = letter2;
        } else {
            return 0;
        }
    } else if (letter >= 0xc0) && (letter < N_REMOVE_ACCENT) {
        return ((*(a0(&raw mut (*tr).letter_bits)).offset((*a0(&raw mut remove_accent).offset((letter - 0xc0) as isize)) as isize)) as i32) & (1 << (group));
    }
    if (letter >= 0) && (letter < 0x100) {
        return ((*(a0(&raw mut (*tr).letter_bits)).offset(letter as isize)) as i32) & (1 << (group));
    }
    return 0;
}

/// dictionary.cpp:766
pub unsafe fn IsVowel(mut tr: *mut Translator, mut letter: i32) -> i32 {
    return IsLetter(tr, letter, LETTERGP_VOWEL2);
}

/// dictionary.cpp:771
pub unsafe fn GetVowelStress(mut tr: *mut Translator, mut phonemes: *mut u8, mut vowel_stress: *mut i8, mut vowel_count: *mut i32, mut stressed_syllable: *mut i32, mut control: i32) -> i32 {
    let mut phcode: u8 = 0;
    let mut ph: *mut PHONEME_TAB = null_mut();
    let mut ph_out: *mut u8 = phonemes;
    let mut count: i32 = 1;
    let mut max_stress: i32 = -1;
    let mut ix: i32 = 0;
    let mut j: i32 = 0;
    let mut stress: i32 = -1;
    let mut primary_posn: i32 = 0;
    *vowel_stress.offset(0) = STRESS_IS_UNSTRESSED as i8;
    'l1: while ((({ let v_: u8 = *post(&raw mut phonemes, 1); phcode = v_; v_ }) as i32) != 0) && (count < ((N_WORD_PHONEMES / 2) - 1)) {
        if ({ let v_: *mut PHONEME_TAB = *a0(&raw mut phoneme_tab).offset(phcode as isize); ph = v_; v_ }).is_null() {
            continue 'l1;
        }
        if (((*ph).type_ as i32) == phSTRESS) && (((*ph).program as i32) == 0) {
            if (phcode as i32) == phonSTRESS_PREV {
                j = count - 1;
                'l2: while ((j > 0) && ((*stressed_syllable) == 0)) && (((*vowel_stress.offset(j as isize)) as i32) < STRESS_IS_PRIMARY) {
                    if (((*vowel_stress.offset(j as isize)) as i32) != STRESS_IS_DIMINISHED) && (((*vowel_stress.offset(j as isize)) as i32) != STRESS_IS_UNSTRESSED) {
                        *vowel_stress.offset(j as isize) = STRESS_IS_PRIMARY as i8;
                        if max_stress < STRESS_IS_PRIMARY {
                            max_stress = STRESS_IS_PRIMARY;
                            primary_posn = j;
                        }
                        ix = 1;
                        while ix < j {
                            if ((*vowel_stress.offset(ix as isize)) as i32) == STRESS_IS_PRIMARY {
                                *vowel_stress.offset(ix as isize) = STRESS_IS_SECONDARY as i8;
                            }
                            ix += 1;
                        }
                        break 'l2;
                    }
                    j -= 1;
                }
            } else {
                if (((*ph).std_length as i32) < 4) || ((*stressed_syllable) == 0) {
                    stress = (*ph).std_length as i32;
                    if stress > max_stress {
                        max_stress = stress;
                    }
                }
            }
            continue 'l1;
        }
        if (((*ph).type_ as i32) == phVOWEL) && (((*ph).phflags & phNONSYLLABIC) == 0) {
            *vowel_stress.offset(count as isize) = stress as i8;
            if (stress >= STRESS_IS_PRIMARY) && (stress >= max_stress) {
                primary_posn = count;
                max_stress = stress;
            }
            if ((stress < 0) && ((control & 1) != 0)) && (((*ph).phflags & phUNSTRESSED) != 0) {
                *vowel_stress.offset(count as isize) = STRESS_IS_UNSTRESSED as i8;
            }
            count += 1;
            stress = -1;
        } else if (phcode as i32) == phonSYLLABIC {
            *vowel_stress.offset(count as isize) = stress as i8;
            if (stress < 0) && ((control & 1) != 0) {
                *vowel_stress.offset(count as isize) = STRESS_IS_UNSTRESSED as i8;
            }
            count += 1;
        }
        *post(&raw mut ph_out, 1) = phcode;
    }
    *vowel_stress.offset(count as isize) = STRESS_IS_UNSTRESSED as i8;
    *ph_out = 0;
    if (*stressed_syllable) > 0 {
        if (*stressed_syllable) >= count {
            *stressed_syllable = count - 1;
        }
        *vowel_stress.offset((*stressed_syllable) as isize) = STRESS_IS_PRIMARY as i8;
        max_stress = STRESS_IS_PRIMARY;
        primary_posn = *stressed_syllable;
    }
    if max_stress == STRESS_IS_PRIORITY {
        ix = 1;
        while ix < count {
            if ((*vowel_stress.offset(ix as isize)) as i32) == STRESS_IS_PRIMARY {
                if ((*tr).langopts.stress_flags & S_PRIORITY_STRESS) != 0 {
                    *vowel_stress.offset(ix as isize) = STRESS_IS_UNSTRESSED as i8;
                } else {
                    *vowel_stress.offset(ix as isize) = STRESS_IS_SECONDARY as i8;
                }
            }
            if ((*vowel_stress.offset(ix as isize)) as i32) == STRESS_IS_PRIORITY {
                *vowel_stress.offset(ix as isize) = STRESS_IS_PRIMARY as i8;
                primary_posn = ix;
            }
            ix += 1;
        }
        max_stress = STRESS_IS_PRIMARY;
    }
    *stressed_syllable = primary_posn;
    *vowel_count = count;
    return max_stress;
}

/// dictionary.cpp:888
pub unsafe fn SetWordStress(mut tr: *mut Translator, mut output: *mut i8, mut dictionary_flags: *mut u32, mut tonic: i32, mut control: i32) {
    let mut phcode: u8 = 0;
    let mut p: *mut u8 = null_mut();
    let mut ph: *mut PHONEME_TAB = null_mut();
    let mut stress: i32 = 0;
    let mut max_stress: i32 = 0;
    let mut max_stress_input: i32 = 0;
    let mut vowel_count: i32 = 0;
    let mut ix: i32 = 0;
    let mut v: i32 = 0;
    let mut v_stress: i32 = 0;
    let mut stressed_syllable: i32 = 0;
    let mut max_stress_posn: i32 = 0;
    let mut max_output: *mut i8 = null_mut();
    let mut final_ph: i32 = 0;
    let mut final_ph2: i32 = 0;
    let mut mnem: i32 = 0;
    let mut opt_length: i32 = 0;
    let mut stressflags: i32 = 0;
    let mut dflags: i32 = 0;
    let mut first_primary: i32 = 0;
    let mut long_vowel: i32 = 0;
    let mut vowel_stress: [i8; 100] = [0; 100];
    let mut syllable_weight: [i8; 100] = [0; 100];
    let mut vowel_length: [i8; 100] = [0; 100];
    let mut phonetic: [u8; 200] = [0; 200];
    static mut consonant_types: [i8; 16] = [0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0];
    memset(a0(&raw mut syllable_weight) as *mut u8, 0, size_of::<[i8; 100]>() as u64);
    memset(a0(&raw mut vowel_length) as *mut u8, 0, size_of::<[i8; 100]>() as u64);
    stressflags = (*tr).langopts.stress_flags;
    if !dictionary_flags.is_null() {
        dflags = (*dictionary_flags.offset(0)) as i32;
    }
    ix = 0;
    'l1: while ix < N_WORD_PHONEMES {
        *a0(&raw mut phonetic).offset(ix as isize) = (*output.offset(ix as isize)) as u8;
        if ((*a0(&raw mut phonetic).offset(ix as isize)) as i32) >= n_phoneme_tab {
            *a0(&raw mut phonetic).offset(ix as isize) = phonSCHWA as u8;
        }
        if ((*a0(&raw mut phonetic).offset(ix as isize)) as i32) == 0 {
            break 'l1;
        }
        ix += 1;
    }
    if ix == 0 {
        return;
    }
    final_ph = (*a0(&raw mut phonetic).offset((ix - 1) as isize)) as i32;
    final_ph2 = (*a0(&raw mut phonetic).offset((if ix > 1 { ix - 2 } else { ix - 1 }) as isize)) as i32;
    max_output = output.offset((N_WORD_PHONEMES - 3) as isize);
    let mut unstressed_word: bool = false;
    stressed_syllable = dflags & 0x7;
    if (dflags & 0x8) != 0 {
        stressed_syllable = dflags & 0x3;
        unstressed_word = true;
    }
    max_stress = ({ let v_: i32 = GetVowelStress(tr, a0(&raw mut phonetic), a0(&raw mut vowel_stress), &raw mut vowel_count, &raw mut stressed_syllable, 1); max_stress_input = v_; v_ });
    if (max_stress < 0) && (!dictionary_flags.is_null()) {
        max_stress = STRESS_IS_DIMINISHED;
    }
    ix = 1;
    p = a0(&raw mut phonetic);
    while ((*p) as i32) != 0 {
        if (((*(*a0(&raw mut phoneme_tab).offset((*p.offset(0)) as isize))).type_ as i32) == phVOWEL) && (((*(*a0(&raw mut phoneme_tab).offset((*p.offset(0)) as isize))).phflags & phNONSYLLABIC) == 0) {
            let mut weight: i32 = 0;
            let mut lengthened: bool = false;
            if ((*(*a0(&raw mut phoneme_tab).offset((*p.offset(1)) as isize))).code as i32) == phonLENGTHEN {
                lengthened = true;
            }
            if lengthened || (((*(*a0(&raw mut phoneme_tab).offset((*p.offset(0)) as isize))).phflags & phLONG) != 0) {
                weight += 1;
            }
            *a0(&raw mut vowel_length).offset(ix as isize) = weight as i8;
            if lengthened {
                p = p.offset(1);
            }
            if ((*a0(&raw mut consonant_types).offset((*(*a0(&raw mut phoneme_tab).offset((*p.offset(1)) as isize))).type_ as isize)) != 0) && ((((*(*a0(&raw mut phoneme_tab).offset((*p.offset(2)) as isize))).type_ as i32) != phVOWEL) || (((*(*a0(&raw mut phoneme_tab).offset((*p.offset(1)) as isize))).phflags & phLONG) != 0)) {
                weight += 1;
            }
            *a0(&raw mut syllable_weight).offset(ix as isize) = weight as i8;
            ix += 1;
        }
        p = p.offset(1);
    }
    's5: {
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
        'k7: {
        'k6: {
        match (*tr).langopts.stress_rule {
            STRESSPOSN_2LLH => break 'k6,
            STRESSPOSN_2L => break 'k7,
            STRESSPOSN_2R => break 'k8,
            STRESSPOSN_1R => break 'k9,
            STRESSPOSN_3R => break 'k10,
            STRESSPOSN_SYLCOUNT => break 'k11,
            STRESSPOSN_1RH => break 'k12,
            STRESSPOSN_1RU => break 'k13,
            STRESSPOSN_ALL => break 'k14,
            STRESSPOSN_GREENLANDIC => break 'k15,
            STRESSPOSN_1SL => break 'k16,
            STRESSPOSN_EU => break 'k17,
            _ => break 's5,
        }
        }
        // STRESSPOSN_2LLH
        if ((syllable_weight[1] as i32) > 0) || ((syllable_weight[2] as i32) == 0) {
            break 's5;
        }
        }
        // STRESSPOSN_2L
        if (stressed_syllable == 0) && (vowel_count > 2) {
            stressed_syllable = 2;
            if max_stress == STRESS_IS_DIMINISHED {
                *a0(&raw mut vowel_stress).offset(stressed_syllable as isize) = STRESS_IS_PRIMARY as i8;
            }
            max_stress = STRESS_IS_PRIMARY;
        }
        break 's5;
        }
        // STRESSPOSN_2R
        if stressed_syllable == 0 {
            max_stress = STRESS_IS_PRIMARY;
            if vowel_count > 2 {
                stressed_syllable = vowel_count - 2;
                if (stressflags & S_FINAL_SPANISH) != 0 {
                    if ((*(*a0(&raw mut phoneme_tab).offset(final_ph as isize))).type_ as i32) != phVOWEL {
                        mnem = (*(*a0(&raw mut phoneme_tab).offset(final_ph as isize))).mnemonic as i32;
                        if (*tr).translator_name == (((b'a' as i32) << 8) + (b'n' as i32)) {
                            if ((mnem != (b's' as i32)) && (mnem != (b'n' as i32))) || (((*(*a0(&raw mut phoneme_tab).offset(final_ph2 as isize))).type_ as i32) != phVOWEL) {
                                stressed_syllable = vowel_count - 1;
                            }
                        } else if (*tr).translator_name == (((b'i' as i32) << 8) + (b'a' as i32)) {
                            if (mnem != (b's' as i32)) || (((*(*a0(&raw mut phoneme_tab).offset(final_ph2 as isize))).type_ as i32) != phVOWEL) {
                                stressed_syllable = vowel_count - 1;
                            }
                        } else {
                            if (mnem == (b's' as i32)) && (((*(*a0(&raw mut phoneme_tab).offset(final_ph2 as isize))).type_ as i32) == phNASAL) {
                            } else if ((((*(*a0(&raw mut phoneme_tab).offset(final_ph as isize))).type_ as i32) != phNASAL) && (mnem != (b's' as i32))) || (((*(*a0(&raw mut phoneme_tab).offset(final_ph2 as isize))).type_ as i32) != phVOWEL) {
                                stressed_syllable = vowel_count - 1;
                            }
                        }
                    }
                }
                if (stressflags & S_FINAL_LONG) != 0 {
                    if ((*a0(&raw mut vowel_length).offset((vowel_count - 1) as isize)) as i32) > ((*a0(&raw mut vowel_length).offset((vowel_count - 2) as isize)) as i32) {
                        stressed_syllable = vowel_count - 1;
                    }
                }
                if (((*a0(&raw mut vowel_stress).offset(stressed_syllable as isize)) as i32) == STRESS_IS_DIMINISHED) || (((*a0(&raw mut vowel_stress).offset(stressed_syllable as isize)) as i32) == STRESS_IS_UNSTRESSED) {
                    if stressed_syllable > 1 {
                        stressed_syllable -= 1;
                    } else {
                        stressed_syllable += 1;
                    }
                }
            } else {
                stressed_syllable = 1;
            }
            if ((*a0(&raw mut vowel_stress).offset(stressed_syllable as isize)) as i32) < 0 {
                if (((*a0(&raw mut vowel_stress).offset((stressed_syllable - 1) as isize)) as i32) < STRESS_IS_PRIMARY) || (((*a0(&raw mut vowel_stress).offset((stressed_syllable + 1) as isize)) as i32) < STRESS_IS_PRIMARY) {
                    *a0(&raw mut vowel_stress).offset(stressed_syllable as isize) = max_stress as i8;
                }
            }
        }
        break 's5;
        }
        // STRESSPOSN_1R
        if stressed_syllable == 0 {
            stressed_syllable = vowel_count - 1;
            'l18: while stressed_syllable > 0 {
                if ((*a0(&raw mut vowel_stress).offset(stressed_syllable as isize)) as i32) < STRESS_IS_DIMINISHED {
                    *a0(&raw mut vowel_stress).offset(stressed_syllable as isize) = STRESS_IS_PRIMARY as i8;
                    break 'l18;
                } else {
                    stressed_syllable -= 1;
                }
            }
            max_stress = STRESS_IS_PRIMARY;
        }
        break 's5;
        }
        // STRESSPOSN_3R
        if stressed_syllable == 0 {
            stressed_syllable = vowel_count - 3;
            if stressed_syllable < 1 {
                stressed_syllable = 1;
            }
            if max_stress == STRESS_IS_DIMINISHED {
                *a0(&raw mut vowel_stress).offset(stressed_syllable as isize) = STRESS_IS_PRIMARY as i8;
            }
            max_stress = STRESS_IS_PRIMARY;
        }
        break 's5;
        }
        // STRESSPOSN_SYLCOUNT
        if stressed_syllable == 0 {
            static mut guess_ru: [i8; 16] = [0, 0, 1, 1, 2, 3, 3, 4, 5, 6, 7, 7, 8, 9, 10, 11];
            static mut guess_ru_v: [i8; 16] = [0, 0, 1, 1, 2, 2, 3, 3, 4, 5, 6, 7, 7, 8, 9, 10];
            static mut guess_ru_t: [i8; 16] = [0, 0, 1, 2, 3, 3, 3, 4, 5, 6, 7, 7, 7, 8, 9, 10];
            stressed_syllable = vowel_count - 3;
            if vowel_count < 16 {
                if ((*(*a0(&raw mut phoneme_tab).offset(final_ph as isize))).type_ as i32) == phVOWEL {
                    stressed_syllable = (*a0(&raw mut guess_ru_v).offset(vowel_count as isize)) as i32;
                } else if ((*(*a0(&raw mut phoneme_tab).offset(final_ph as isize))).type_ as i32) == phSTOP {
                    stressed_syllable = (*a0(&raw mut guess_ru_t).offset(vowel_count as isize)) as i32;
                } else {
                    stressed_syllable = (*a0(&raw mut guess_ru).offset(vowel_count as isize)) as i32;
                }
            }
            *a0(&raw mut vowel_stress).offset(stressed_syllable as isize) = STRESS_IS_PRIMARY as i8;
            max_stress = STRESS_IS_PRIMARY;
        }
        break 's5;
        }
        // STRESSPOSN_1RH
        if stressed_syllable == 0 {
            let mut wt: i32 = 0;
            let mut max_weight: i32 = -1;
            ix = 1;
            while ix < (vowel_count - 1) {
                if ((*a0(&raw mut vowel_stress).offset(ix as isize)) as i32) < STRESS_IS_DIMINISHED {
                    if ({ let v_: i32 = (*a0(&raw mut syllable_weight).offset(ix as isize)) as i32; wt = v_; v_ }) >= max_weight {
                        max_weight = wt;
                        stressed_syllable = ix;
                    }
                }
                ix += 1;
            }
            if (((*a0(&raw mut syllable_weight).offset((vowel_count - 1) as isize)) as i32) == 2) && (max_weight < 2) {
                stressed_syllable = vowel_count - 1;
            } else if max_weight <= 0 {
                stressed_syllable = 1;
            }
            *a0(&raw mut vowel_stress).offset(stressed_syllable as isize) = STRESS_IS_PRIMARY as i8;
            max_stress = STRESS_IS_PRIMARY;
        }
        break 's5;
        }
        // STRESSPOSN_1RU
        if stressed_syllable == 0 {
            stressed_syllable = vowel_count - 1;
            ix = 1;
            'l21: while ix < vowel_count {
                if ((*a0(&raw mut vowel_stress).offset(ix as isize)) as i32) == STRESS_IS_UNSTRESSED {
                    stressed_syllable = ix - 1;
                    break 'l21;
                }
                ix += 1;
            }
            *a0(&raw mut vowel_stress).offset(stressed_syllable as isize) = STRESS_IS_PRIMARY as i8;
            max_stress = STRESS_IS_PRIMARY;
        }
        break 's5;
        }
        // STRESSPOSN_ALL
        ix = 1;
        while ix < vowel_count {
            if ((*a0(&raw mut vowel_stress).offset(ix as isize)) as i32) < STRESS_IS_DIMINISHED {
                *a0(&raw mut vowel_stress).offset(ix as isize) = STRESS_IS_PRIMARY as i8;
            }
            ix += 1;
        }
        break 's5;
        }
        // STRESSPOSN_GREENLANDIC
        long_vowel = 0;
        ix = 1;
        while ix < vowel_count {
            if ((*a0(&raw mut vowel_stress).offset(ix as isize)) as i32) == STRESS_IS_PRIMARY {
                *a0(&raw mut vowel_stress).offset(ix as isize) = STRESS_IS_SECONDARY as i8;
            }
            if ((*a0(&raw mut vowel_length).offset(ix as isize)) as i32) > 0 {
                long_vowel = ix;
                *a0(&raw mut vowel_stress).offset(ix as isize) = STRESS_IS_SECONDARY as i8;
            }
            ix += 1;
        }
        if stressed_syllable == 0 {
            if long_vowel > 0 {
                stressed_syllable = long_vowel;
            } else {
                if vowel_count > 5 {
                    stressed_syllable = vowel_count - 3;
                } else {
                    stressed_syllable = vowel_count - 1;
                }
            }
        }
        *a0(&raw mut vowel_stress).offset(stressed_syllable as isize) = STRESS_IS_PRIMARY as i8;
        max_stress = STRESS_IS_PRIMARY;
        break 's5;
        }
        // STRESSPOSN_1SL
        if stressed_syllable == 0 {
            stressed_syllable = 1;
            if (((vowel_length[1] as i32) == 0) && (vowel_count > 2)) && ((vowel_length[2] as i32) > 0) {
                stressed_syllable = 2;
            }
            *a0(&raw mut vowel_stress).offset(stressed_syllable as isize) = STRESS_IS_PRIMARY as i8;
            max_stress = STRESS_IS_PRIMARY;
        }
        break 's5;
        }
        // STRESSPOSN_EU
        if (stressed_syllable == 0) && (vowel_count > 2) {
            ix = 1;
            while ix < vowel_count {
                *a0(&raw mut vowel_stress).offset(ix as isize) = STRESS_IS_DIMINISHED as i8;
                ix += 1;
            }
            stressed_syllable = 2;
            if max_stress == STRESS_IS_DIMINISHED {
                *a0(&raw mut vowel_stress).offset(stressed_syllable as isize) = STRESS_IS_PRIMARY as i8;
            }
            max_stress = STRESS_IS_PRIMARY;
            if vowel_count > 3 {
                *a0(&raw mut vowel_stress).offset((vowel_count - 1) as isize) = STRESS_IS_SECONDARY as i8;
            }
        }
        break 's5;
    }
    if (((((stressflags & S_FINAL_VOWEL_UNSTRESSED) != 0) && ((control & 2) == 0)) && (vowel_count > 2)) && (max_stress_input < STRESS_IS_SECONDARY)) && (((*a0(&raw mut vowel_stress).offset((vowel_count - 1) as isize)) as i32) == STRESS_IS_PRIMARY) {
        if ((*(*a0(&raw mut phoneme_tab).offset(final_ph as isize))).type_ as i32) == phVOWEL {
            *a0(&raw mut vowel_stress).offset((vowel_count - 1) as isize) = STRESS_IS_UNSTRESSED as i8;
            *a0(&raw mut vowel_stress).offset((vowel_count - 2) as isize) = STRESS_IS_PRIMARY as i8;
        }
    }
    if max_stress < STRESS_IS_PRIMARY {
        stress = STRESS_IS_PRIMARY;
    } else {
        stress = STRESS_IS_SECONDARY;
    }
    if unstressed_word == false {
        if ((stressflags & S_2_SYL_2) != 0) && (vowel_count == 3) {
            if (vowel_stress[1] as i32) == STRESS_IS_PRIMARY {
                vowel_stress[2] = STRESS_IS_SECONDARY as i8;
            }
            if (vowel_stress[2] as i32) == STRESS_IS_PRIMARY {
                vowel_stress[1] = STRESS_IS_SECONDARY as i8;
            }
        }
        if ((stressflags & S_INITIAL_2) != 0) && ((vowel_stress[1] as i32) < STRESS_IS_DIMINISHED) {
            if (vowel_count > 3) && ((vowel_stress[2] as i32) >= STRESS_IS_PRIMARY) {
                vowel_stress[1] = STRESS_IS_SECONDARY as i8;
            }
        }
    }
    let mut done: bool = false;
    first_primary = 0;
    v = 1;
    while v < vowel_count {
        'c30: {
            if ((*a0(&raw mut vowel_stress).offset(v as isize)) as i32) < STRESS_IS_DIMINISHED {
                if (((stressflags & S_FINAL_NO_2) != 0) && (stress < STRESS_IS_PRIMARY)) && (v == (vowel_count - 1)) {
                } else if ((stressflags & 0x8000) != 0) && (done == false) {
                    *a0(&raw mut vowel_stress).offset(v as isize) = stress as i8;
                    done = true;
                    stress = STRESS_IS_SECONDARY;
                } else if (((*a0(&raw mut vowel_stress).offset((v - 1) as isize)) as i32) <= STRESS_IS_UNSTRESSED) && ((((*a0(&raw mut vowel_stress).offset((v + 1) as isize)) as i32) <= STRESS_IS_UNSTRESSED) || ((stress == STRESS_IS_PRIMARY) && (((*a0(&raw mut vowel_stress).offset((v + 1) as isize)) as i32) <= STRESS_IS_NOT_STRESSED))) {
                    if (stress == STRESS_IS_SECONDARY) && ((stressflags & S_NO_AUTO_2) != 0) {
                        break 'c30;
                    }
                    if ((v > 1) && ((stressflags & S_2_TO_HEAVY) != 0)) && (((*a0(&raw mut syllable_weight).offset(v as isize)) as i32) == 0) {
                        let mut skip: bool = false;
                        {
                            let mut i: i32 = v;
                            'l31: while i < (vowel_count - 1) {
                                if ((*a0(&raw mut syllable_weight).offset(i as isize)) as i32) > 0 {
                                    skip = true;
                                    break 'l31;
                                }
                                i += 1;
                            }
                        }
                        if skip == true {
                            break 'c30;
                        }
                    }
                    if (((v > 1) && ((stressflags & S_2_TO_HEAVY) != 0)) && (((*a0(&raw mut syllable_weight).offset(v as isize)) as i32) == 0)) && (((*a0(&raw mut syllable_weight).offset((v + 1) as isize)) as i32) > 0) {
                        break 'c30;
                    }
                    *a0(&raw mut vowel_stress).offset(v as isize) = stress as i8;
                    done = true;
                    stress = STRESS_IS_SECONDARY;
                }
            }
            if ((*a0(&raw mut vowel_stress).offset(v as isize)) as i32) >= STRESS_IS_PRIMARY {
                if first_primary == 0 {
                    first_primary = v;
                } else if (stressflags & S_FIRST_PRIMARY) != 0 {
                    *a0(&raw mut vowel_stress).offset(v as isize) = STRESS_IS_SECONDARY as i8;
                }
            }
        }
        v += 1;
    }
    if unstressed_word && (tonic < 0) {
        if vowel_count <= 2 {
            tonic = (*tr).langopts.unstressed_wd1;
        } else {
            tonic = (*tr).langopts.unstressed_wd2;
        }
    }
    max_stress = STRESS_IS_DIMINISHED;
    max_stress_posn = 0;
    v = 1;
    while v < vowel_count {
        if ((*a0(&raw mut vowel_stress).offset(v as isize)) as i32) >= max_stress {
            max_stress = (*a0(&raw mut vowel_stress).offset(v as isize)) as i32;
            max_stress_posn = v;
        }
        v += 1;
    }
    if tonic >= 0 {
        if (tonic > max_stress) || (max_stress <= STRESS_IS_PRIMARY) {
            *a0(&raw mut vowel_stress).offset(max_stress_posn as isize) = tonic as i8;
        }
        max_stress = tonic;
    }
    p = a0(&raw mut phonetic);
    v = 1;
    if ((control & 1) == 0) && (!({ let v_: *mut PHONEME_TAB = *a0(&raw mut phoneme_tab).offset((*p) as isize); ph = v_; v_ }).is_null()) {
        while (((*ph).type_ as i32) == phSTRESS) || (((*p) as i32) == phonEND_WORD) {
            p = p.offset(1);
            ph = *a0(&raw mut phoneme_tab).offset((*p.offset(0)) as isize);
        }
        if (((*tr).langopts.vowel_pause & 0x30) != 0) && (((*ph).type_ as i32) == phVOWEL) {
            if (((*tr).langopts.vowel_pause & 0x20) != 0) && ((vowel_stress[1] as i32) >= STRESS_IS_PRIMARY) {
                *post(&raw mut output, 1) = phonPAUSE_NOLINK as i8;
            } else {
                *post(&raw mut output, 1) = phonPAUSE_VSHORT as i8;
            }
        }
    }
    p = a0(&raw mut phonetic);
    'l36: while ((({ let v_: u8 = *post(&raw mut p, 1); phcode = v_; v_ }) as i32) != 0) && (output < max_output) {
        if ({ let v_: *mut PHONEME_TAB = *a0(&raw mut phoneme_tab).offset(phcode as isize); ph = v_; v_ }).is_null() {
            continue 'l36;
        }
        if ((*ph).type_ as i32) == phPAUSE {
            (*tr).prev_last_stress = 0;
        } else if ((((*ph).type_ as i32) == phVOWEL) && (((*ph).phflags & phNONSYLLABIC) == 0)) || (((*p) as i32) == phonSYLLABIC) {
            Melder_assert(v <= vowel_count);
            v_stress = (*a0(&raw mut vowel_stress).offset(v as isize)) as i32;
            (*tr).prev_last_stress = v_stress;
            if v_stress <= STRESS_IS_UNSTRESSED {
                if (((v > 1) && (max_stress >= 2)) && ((stressflags & S_FINAL_DIM) != 0)) && (v == (vowel_count - 1)) {
                    v_stress = STRESS_IS_DIMINISHED;
                } else if (((stressflags & S_NO_DIM) != 0) || (v == 1)) || (v == (vowel_count - 1)) {
                    v_stress = STRESS_IS_UNSTRESSED;
                } else if (v == (vowel_count - 2)) && (((*a0(&raw mut vowel_stress).offset((vowel_count - 1) as isize)) as i32) <= STRESS_IS_UNSTRESSED) {
                    v_stress = STRESS_IS_UNSTRESSED;
                } else {
                    if (((*a0(&raw mut vowel_stress).offset((v - 1) as isize)) as i32) < STRESS_IS_DIMINISHED) || ((stressflags & S_MID_DIM) == 0) {
                        v_stress = STRESS_IS_DIMINISHED;
                        *a0(&raw mut vowel_stress).offset(v as isize) = v_stress as i8;
                    }
                }
            }
            if (v_stress == STRESS_IS_DIMINISHED) || (v_stress > STRESS_IS_UNSTRESSED) {
                *post(&raw mut output, 1) = *a0(&raw mut stress_phonemes).offset(v_stress as isize);
            }
            if ((*a0(&raw mut vowel_stress).offset(v as isize)) as i32) > max_stress {
                max_stress = (*a0(&raw mut vowel_stress).offset(v as isize)) as i32;
            }
            if (((*p) as i32) == phonLENGTHEN) && ((({ let v_: i32 = (*tr).langopts.param[LOPT_IT_LENGTHEN as usize]; opt_length = v_; v_ }) & 1) != 0) {
                let mut shorten: bool = false;
                if (opt_length & 0x10) != 0 {
                    if v != max_stress_posn {
                        shorten = true;
                    }
                } else if v_stress < STRESS_IS_PRIMARY {
                    shorten = true;
                }
                if shorten {
                    p = p.offset(1);
                }
            }
            v += 1;
        }
        if (phcode as i32) != 1 {
            *post(&raw mut output, 1) = phcode as i8;
        }
    }
    *post(&raw mut output, 1) = 0;
    return;
}

/// dictionary.cpp:1413
pub unsafe fn AppendPhonemes(mut tr: *mut Translator, mut string: *mut i8, mut size: i32, mut ph: *mut i8) {
    let mut p: *mut i8 = null_mut();
    let mut c: u8 = 0;
    let mut length: i32 = 0;
    length = (strlen(ph)).wrapping_add(strlen(string)) as i32;
    if length >= size {
        return;
    }
    let mut unstress_mark: bool = false;
    p = ph;
    'l1: while (({ let v_: u8 = (*post(&raw mut p, 1)) as u8; c = v_; v_ }) as i32) != 0 {
        if (c as i32) >= n_phoneme_tab {
            continue 'l1;
        }
        if ((*(*a0(&raw mut phoneme_tab).offset(c as isize))).type_ as i32) == phSTRESS {
            if ((*(*a0(&raw mut phoneme_tab).offset(c as isize))).std_length as i32) < 4 {
                unstress_mark = true;
            }
        } else {
            if ((*(*a0(&raw mut phoneme_tab).offset(c as isize))).type_ as i32) == phVOWEL {
                if (((*(*a0(&raw mut phoneme_tab).offset(c as isize))).phflags & phUNSTRESSED) == 0) && (unstress_mark == false) {
                    (*tr).word_stressed_count += 1;
                }
                unstress_mark = false;
                (*tr).word_vowel_count += 1;
            }
        }
    }
    if !string.is_null() {
        strcat(string, ph);
    }
}

/// dictionary.cpp:1453
unsafe fn MatchRule(mut tr: *mut Translator, mut word: *mut *mut i8, mut word_start: *mut i8, mut group_length: i32, mut rule: *mut i8, mut match_out: *mut MatchRecord, mut word_flags: i32, mut dict_flags: i32) {
    let mut rb: u8 = 0;
    let mut letter: u8 = 0;
    let mut letter_w: i32 = 0;
    let mut last_letter_w: i32 = 0;
    let mut letter_xbytes: i32 = 0;
    let mut pre_ptr: *mut i8 = null_mut();
    let mut post_ptr: *mut i8 = null_mut();
    let mut rule_start: *mut i8 = null_mut();
    let mut match_type: i32 = 0;
    let mut syllable_count: i32 = 0;
    let mut vowel: i32 = 0;
    let mut letter_group: i32 = 0;
    let mut lg_pts: i32 = 0;
    let mut n_bytes: i32 = 0;
    let mut add_points: i32 = 0;
    let mut command: i32 = 0;
    let mut match_: MatchRecord = zeroed();
    let mut best: MatchRecord = zeroed();
    let mut total_consumed: i32 = 0;
    let mut condition_num: u8 = 0;
    let mut common_phonemes: *mut i8 = null_mut();
    let mut group_chars: *mut i8 = null_mut();
    let mut word_buf: [i8; 160] = [0; 160];
    group_chars = *word;
    if rule.is_null() {
        (*match_out).points = 0;
        *word = (*word).offset(1);
        return;
    }
    total_consumed = 0;
    common_phonemes = null_mut();
    best.points = 0;
    best.phonemes = c!("");
    best.end_type = 0;
    best.del_fwd = null_mut();
    while ((*rule.offset(0)) as i32) != RULE_GROUP_END {
        let mut check_atstart: bool = false;
        let mut consumed: i32 = 0;
        let mut distance_left: i32 = -2;
        let mut distance_right: i32 = -6;
        let mut failed: i32 = 0;
        let mut unpron_ignore: i32 = ((word_flags as u32) & FLAG_UNPRON_TEST) as i32;
        match_type = 0;
        letter_w = 0;
        match_.points = 1;
        match_.end_type = 0;
        match_.del_fwd = null_mut();
        pre_ptr = *word;
        post_ptr = (*word).offset(group_length as isize);
        rule_start = rule;
        'l2: while failed == 0 {
            rb = (*post(&raw mut rule, 1)) as u8;
            add_points = 0;
            if (rb as i32) <= RULE_LINENUM {
                match rb as i32 {
                    0 => {
                        if !common_phonemes.is_null() {
                            match_.phonemes = common_phonemes;
                            while ((({ let v_: u8 = (*post(&raw mut match_.phonemes, 1)) as u8; rb = v_; v_ }) as i32) != 0) && ((rb as i32) != RULE_PHONEMES) {
                                if (rb as i32) == RULE_CONDITION {
                                    match_.phonemes = match_.phonemes.offset(1);
                                }
                                if (rb as i32) == RULE_LINENUM {
                                    match_.phonemes = match_.phonemes.offset(2);
                                }
                            }
                        } else {
                            match_.phonemes = c!("");
                        }
                        rule = rule.offset(-1);
                        failed = 2;
                    }
                    RULE_PRE_ATSTART => {
                        check_atstart = true;
                        unpron_ignore = 0;
                        match_type = RULE_PRE;
                    }
                    RULE_PRE => {
                        match_type = RULE_PRE;
                        if ((word_flags as u32) & FLAG_UNPRON_TEST) != 0 {
                            failed = 1;
                        }
                    }
                    RULE_POST => {
                        match_type = RULE_POST;
                    }
                    RULE_PHONEMES => {
                        match_.phonemes = rule;
                        failed = 2;
                    }
                    RULE_PH_COMMON => {
                        common_phonemes = rule;
                    }
                    RULE_CONDITION => {
                        condition_num = (*post(&raw mut rule, 1)) as u8;
                        if (condition_num as i32) >= 32 {
                            if ((*tr).dict_condition & (1 << ((condition_num as i32) - 32))) != 0 {
                                failed = 1;
                            }
                        } else {
                            if ((*tr).dict_condition & (1 << (condition_num as i32))) == 0 {
                                failed = 1;
                            }
                        }
                        if failed == 0 {
                            match_.points += 1;
                        }
                    }
                    RULE_LINENUM => {
                        rule = rule.offset(2);
                    }
                    _ => {}
                }
                continue 'l2;
            }
            's5: { match match_type {
                0 => {
                    letter = (*post(&raw mut post_ptr, 1)) as u8;
                    if ((letter as i32) == (rb as i32)) || (((letter as i32) == ((REPLACED_E as u8) as i32)) && ((rb as i32) == (b'e' as i32))) {
                        if ((letter as i32) & 0xc0) != 0x80 {
                            add_points = 21;
                        }
                        consumed += 1;
                    } else {
                        failed = 1;
                    }
                }
                RULE_POST => {
                    distance_right += 6;
                    if distance_right > 18 {
                        distance_right = 19;
                    }
                    last_letter_w = letter_w;
                    if (*post_ptr.offset(-1)) == 0 {
                        failed = 1;
                        break 's5;
                    }
                    letter_xbytes = utf8_in(&raw mut letter_w, post_ptr) - 1;
                    letter = (*post(&raw mut post_ptr, 1)) as u8;
                    match rb as i32 {
                        RULE_LETTERGP => {
                            letter_group = LetterGroupNo(post(&raw mut rule, 1));
                            if IsLetter(tr, letter_w, letter_group) != 0 {
                                lg_pts = 20;
                                if letter_group == 2 {
                                    lg_pts = 19;
                                }
                                add_points = lg_pts - distance_right;
                                post_ptr = post_ptr.offset(letter_xbytes as isize);
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_LETTERGP2 => {
                            letter_group = LetterGroupNo(post(&raw mut rule, 1));
                            if ({ let v_: i32 = IsLetterGroup(tr, post_ptr.offset(-1), letter_group, 0); n_bytes = v_; v_ }) >= 0 {
                                add_points = 20 - distance_right;
                                post_ptr = post_ptr.offset((n_bytes - 1) as isize);
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_NOTVOWEL => {
                            if (IsLetter(tr, letter_w, 0) != 0) || ((letter_w == (b' ' as i32)) && ((word_flags & FLAG_SUFFIX_VOWEL) != 0)) {
                                failed = 1;
                            } else {
                                add_points = 20 - distance_right;
                                post_ptr = post_ptr.offset(letter_xbytes as isize);
                            }
                        }
                        RULE_DIGIT => {
                            if IsDigit(letter_w as u32) != 0 {
                                add_points = 20 - distance_right;
                                post_ptr = post_ptr.offset(letter_xbytes as isize);
                            } else if (*tr).langopts.tone_numbers != 0 {
                                add_points = 20 - distance_right;
                                post_ptr = post_ptr.offset(-1);
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_NONALPHA => {
                            if iswalpha_portable(letter_w as u16) == 0 {
                                add_points = 21 - distance_right;
                                post_ptr = post_ptr.offset(letter_xbytes as isize);
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_DOUBLE => {
                            if letter_w == last_letter_w {
                                add_points = 21 - distance_right;
                                post_ptr = post_ptr.offset(letter_xbytes as isize);
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_DOLLAR => {
                            post_ptr = post_ptr.offset(-1);
                            command = (*post(&raw mut rule, 1)) as i32;
                            if command == DOLLAR_UNPR {
                                match_.end_type = SUFX_UNPRON;
                            } else if command == DOLLAR_NOPREFIX {
                                if (word_flags & FLAG_PREFIX_REMOVED) != 0 {
                                    failed = 1;
                                } else {
                                    add_points = 1;
                                }
                            } else if (command & 0xf0) == 0x10 {
                                if (dict_flags & (1 << (BITNUM_FLAG_ALT + (command & 0xf)))) != 0 {
                                    add_points = 23;
                                } else {
                                    failed = 1;
                                }
                            } else if ((command & 0xf0) == 0x20) || (command == DOLLAR_LIST) {
                                DollarRule(word, word_start, consumed, group_length, a0(&raw mut word_buf), tr, command, &raw mut failed, &raw mut add_points);
                            }
                        }
                        45 /* '- */ => {
                            if ((letter as i32) == (b'-' as i32)) || (((letter as i32) == (b' ' as i32)) && ((word_flags & FLAG_HYPHEN_AFTER) != 0)) {
                                add_points = 22 - distance_right;
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_SYLLABLE => {
                            let mut p1: *mut i8 = post_ptr.offset(letter_xbytes as isize);
                            let mut vowel_count: i32 = 0;
                            syllable_count = 1;
                            while ((*rule) as i32) == RULE_SYLLABLE {
                                rule = rule.offset(1);
                                syllable_count += 1;
                            }
                            vowel = 0;
                            while letter_w != RULE_SPACE {
                                if (vowel == 0) && (IsLetter(tr, letter_w, LETTERGP_VOWEL2) != 0) {
                                    vowel_count += 1;
                                }
                                vowel = IsLetter(tr, letter_w, LETTERGP_VOWEL2);
                                p1 = p1.offset(utf8_in(&raw mut letter_w, p1) as isize);
                            }
                            if syllable_count <= vowel_count {
                                add_points = (18 + syllable_count) - distance_right;
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_NOVOWELS => {
                            let mut p1: *mut i8 = post_ptr.offset(letter_xbytes as isize);
                            'l9: while letter_w != RULE_SPACE {
                                if IsLetter(tr, letter_w, LETTERGP_VOWEL2) != 0 {
                                    failed = 1;
                                    break 'l9;
                                }
                                p1 = p1.offset(utf8_in(&raw mut letter_w, p1) as isize);
                            }
                            if failed == 0 {
                                add_points = 19 - distance_right;
                            }
                        }
                        RULE_SKIPCHARS => {
                            let mut p: *mut i8 = post_ptr.offset(-1);
                            let mut p2: *mut i8 = p;
                            let mut rule_w: i32 = 0;
                            utf8_in(&raw mut rule_w, rule);
                            let mut g_bytes: i32 = -1;
                            while (((letter_w != rule_w) && (letter_w != RULE_SPACE)) && (letter_w != 0)) && (g_bytes == (-1)) {
                                if rule_w == RULE_LETTERGP2 {
                                    g_bytes = IsLetterGroup(tr, p, LetterGroupNo(rule.offset(1)), 0);
                                }
                                p2 = p;
                                p = p.offset(utf8_in(&raw mut letter_w, p) as isize);
                            }
                            if (letter_w == rule_w) || (g_bytes >= 0) {
                                post_ptr = p2;
                            }
                        }
                        RULE_INC_SCORE => {
                            post_ptr = post_ptr.offset(-1);
                            add_points = 20;
                        }
                        RULE_DEC_SCORE => {
                            post_ptr = post_ptr.offset(-1);
                            add_points = -20;
                        }
                        RULE_DEL_FWD => {
                            {
                                let mut p: *mut i8 = (*word).offset(group_length as isize);
                                'l11: while p < post_ptr {
                                    if ((*p) as i32) == (b'e' as i32) {
                                        match_.del_fwd = p;
                                        break 'l11;
                                    }
                                    p = p.offset(1);
                                }
                            }
                        }
                        RULE_ENDING => {
                            let mut end_type: i32 = 0;
                            end_type = ((((*rule.offset(0)) as i32) << 16) + ((((*rule.offset(1)) as i32) & 0x7f) << 8)) + (((*rule.offset(2)) as i32) & 0x7f);
                            if (((*tr).word_vowel_count == 0) && ((end_type & SUFX_P) == 0)) && (((*tr).langopts.param[LOPT_SUFFIX as usize] & 1) != 0) {
                                failed = 1;
                            } else {
                                match_.end_type = end_type;
                                rule = rule.offset(3);
                            }
                        }
                        RULE_NO_SUFFIX => {
                            if (word_flags & FLAG_SUFFIX_REMOVED) != 0 {
                                failed = 1;
                            } else {
                                post_ptr = post_ptr.offset(-1);
                                add_points = 1;
                            }
                        }
                        _ => {
                            if (letter as i32) == (rb as i32) {
                                if ((letter as i32) & 0xc0) != 0x80 {
                                    add_points = 21 - distance_right;
                                }
                            } else {
                                failed = 1;
                            }
                        }
                    }
                }
                RULE_PRE => {
                    distance_left += 2;
                    if distance_left > 18 {
                        distance_left = 19;
                    }
                    if (*pre_ptr) == 0 {
                        failed = 1;
                        break 's5;
                    }
                    utf8_in(&raw mut last_letter_w, pre_ptr);
                    pre_ptr = pre_ptr.offset(-1);
                    letter_xbytes = utf8_in2(&raw mut letter_w, pre_ptr, 1) - 1;
                    letter = (*pre_ptr) as u8;
                    match rb as i32 {
                        RULE_LETTERGP => {
                            letter_group = LetterGroupNo(post(&raw mut rule, 1));
                            if IsLetter(tr, letter_w, letter_group) != 0 {
                                lg_pts = 20;
                                if letter_group == 2 {
                                    lg_pts = 19;
                                }
                                add_points = lg_pts - distance_left;
                                pre_ptr = pre_ptr.offset(-(letter_xbytes as isize));
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_LETTERGP2 => {
                            letter_group = LetterGroupNo(post(&raw mut rule, 1));
                            if ({ let v_: i32 = IsLetterGroup(tr, pre_ptr, letter_group, 1); n_bytes = v_; v_ }) >= 0 {
                                add_points = 20 - distance_right;
                                pre_ptr = pre_ptr.offset(-((n_bytes - 1) as isize));
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_NOTVOWEL => {
                            if IsLetter(tr, letter_w, 0) == 0 {
                                add_points = 20 - distance_left;
                                pre_ptr = pre_ptr.offset(-(letter_xbytes as isize));
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_DOUBLE => {
                            if letter_w == last_letter_w {
                                add_points = 21 - distance_left;
                                pre_ptr = pre_ptr.offset(-(letter_xbytes as isize));
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_DIGIT => {
                            if IsDigit(letter_w as u32) != 0 {
                                add_points = 21 - distance_left;
                                pre_ptr = pre_ptr.offset(-(letter_xbytes as isize));
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_NONALPHA => {
                            if iswalpha_portable(letter_w as u16) == 0 {
                                add_points = 21 - distance_right;
                                pre_ptr = pre_ptr.offset(-(letter_xbytes as isize));
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_DOLLAR => {
                            pre_ptr = pre_ptr.offset(1);
                            command = (*post(&raw mut rule, 1)) as i32;
                            if (command == DOLLAR_LIST) || ((command & 0xf0) == 0x20) {
                                DollarRule(word, word_start, consumed, group_length, a0(&raw mut word_buf), tr, command, &raw mut failed, &raw mut add_points);
                            }
                        }
                        RULE_SYLLABLE => {
                            syllable_count = 1;
                            while ((*rule) as i32) == RULE_SYLLABLE {
                                rule = rule.offset(1);
                                syllable_count += 1;
                            }
                            if syllable_count <= (*tr).word_vowel_count {
                                add_points = (18 + syllable_count) - distance_left;
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_STRESSED => {
                            pre_ptr = pre_ptr.offset(1);
                            if (*tr).word_stressed_count > 0 {
                                add_points = 19;
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_NOVOWELS => {
                            let mut p: *mut i8 = pre_ptr.offset(-(letter_xbytes as isize));
                            'l15: while letter_w != RULE_SPACE {
                                if IsLetter(tr, letter_w, LETTERGP_VOWEL2) != 0 {
                                    failed = 1;
                                    break 'l15;
                                }
                                p = p.offset(-(utf8_in2(&raw mut letter_w, p.offset(-1), 1) as isize));
                            }
                            if failed == 0 {
                                add_points = 3;
                            }
                        }
                        RULE_IFVERB => {
                            pre_ptr = pre_ptr.offset(1);
                            if (*tr).expect_verb != 0 {
                                add_points = 1;
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_CAPITAL => {
                            pre_ptr = pre_ptr.offset(1);
                            if (word_flags & FLAG_FIRST_UPPER) != 0 {
                                add_points = 1;
                            } else {
                                failed = 1;
                            }
                        }
                        46 /* '. */ => {
                            let mut p: *mut i8 = null_mut();
                            p = pre_ptr;
                            'l16: while ((*p) as i32) != (b' ' as i32) {
                                if ((*p) as i32) == (b'.' as i32) {
                                    add_points = 50;
                                    break 'l16;
                                }
                                p = p.offset(-1);
                            }
                            if ((*p) as i32) == (b' ' as i32) {
                                failed = 1;
                            }
                        }
                        45 /* '- */ => {
                            if ((letter as i32) == (b'-' as i32)) || (((letter as i32) == (b' ' as i32)) && ((word_flags & FLAG_HYPHEN) != 0)) {
                                add_points = 22 - distance_right;
                            } else {
                                failed = 1;
                            }
                        }
                        RULE_SKIPCHARS => {
                            let mut p: *mut i8 = pre_ptr.offset(1);
                            let mut p2: *mut i8 = p;
                            let mut g_bytes: i32 = -1;
                            while (((((*p) as i32) != ((*rule) as i32)) && (((*p) as i32) != RULE_SPACE)) && (((*p) as i32) != 0)) && (g_bytes == (-1)) {
                                p2 = p;
                                p = p.offset(-1);
                                if ((*rule) as i32) == RULE_LETTERGP2 {
                                    g_bytes = IsLetterGroup(tr, p2, LetterGroupNo(rule.offset(1)), 1);
                                }
                            }
                            if ((*p) as i32) == ((*rule) as i32) {
                                pre_ptr = p2;
                            }
                            if g_bytes >= 0 {
                                pre_ptr = p2.offset(1);
                            }
                        }
                        _ => {
                            if (letter as i32) == (rb as i32) {
                                if (letter as i32) == RULE_SPACE {
                                    add_points = 4;
                                } else if ((letter as i32) & 0xc0) != 0x80 {
                                    add_points = 21 - distance_left;
                                }
                            } else {
                                failed = 1;
                            }
                        }
                    }
                }
                _ => {}
            } }
            if failed == 0 {
                match_.points += add_points;
            }
        }
        if (failed == 2) && (unpron_ignore == 0) {
            if (check_atstart == false) || (((*pre_ptr.offset(-1)) as i32) == (b' ' as i32)) {
                if check_atstart {
                    match_.points += 4;
                }
                if match_.points >= best.points {
                    memcpy((&raw mut best) as *mut u8, (&raw mut match_) as *mut u8, size_of::<MatchRecord>() as u64);
                    total_consumed = consumed;
                }
                if (((option_phonemes & espeakPHONEMES_TRACE) != 0) && (match_.points > 0)) && ((word_flags & FLAG_NO_TRACE) == 0) {
                    let mut pts: i32 = 0;
                    let mut decoded_phonemes: [i8; 80] = [0; 80];
                    let mut output: [i8; 80] = [0; 80];
                    pts = match_.points;
                    if group_length > 1 {
                        pts += 35;
                    }
                    DecodePhonemes(match_.phonemes, a0(&raw mut decoded_phonemes));
                    fprintf(f_trans, b"%3d\x09%s [%s]\x0a\0".as_ptr() as *mut i8, &[V::I(pts as i64), arg_(DecodeRule(group_chars, group_length, rule_start, word_flags, a0(&raw mut output))), arg_(a0(&raw mut decoded_phonemes))]);
                }
            }
        }
        while ((*post(&raw mut rule, 1)) as i32) != 0 {
        }
    }
    total_consumed += group_length;
    if total_consumed == 0 {
        total_consumed = 1;
    }
    *word = (*word).offset(total_consumed as isize);
    if best.points == 0 {
        best.phonemes = c!("");
    }
    memcpy(match_out as *mut u8, (&raw mut best) as *mut u8, size_of::<MatchRecord>() as u64);
}

/// dictionary.cpp:2052
pub unsafe fn TranslateRules(mut tr: *mut Translator, mut p_start: *mut i8, mut phonemes: *mut i8, mut ph_size: i32, mut end_phonemes: *mut i8, mut word_flags: i32, mut dict_flags: *mut u32) -> i32 {
    let mut c: u8 = 0;
    let mut c2: u8 = 0;
    let mut c12: u32 = 0;
    let mut wc: i32 = 0;
    let mut p2: *mut i8 = null_mut();
    let mut found: i32 = 0;
    let mut g: i32 = 0;
    let mut g1: i32 = 0;
    let mut letter: i32 = 0;
    let mut any_alpha: i32 = 0;
    let mut ix: i32 = 0;
    let mut digit_count: u32 = 0;
    let mut p: *mut i8 = null_mut();
    let mut word_buf: [i8; 5] = [0; 5];
    let mut alphabet: *mut ALPHABET = null_mut();
    let mut dict_flags0: i32 = 0;
    let mut match1: MatchRecord = MatchRecord { points: 0, phonemes: null_mut(), end_type: 0, del_fwd: null_mut() };
    let mut match2: MatchRecord = MatchRecord { points: 0, phonemes: null_mut(), end_type: 0, del_fwd: null_mut() };
    let mut ph_buf: [i8; 160] = [0; 160];
    let mut word_copy: [i8; 160] = [0; 160];
    static mut str_pause: [i8; 2] = [phonPAUSE_NOLINK as i8, 0];
    if ((*tr).data_dictrules).is_null() {
        return 0;
    }
    if !dict_flags.is_null() {
        dict_flags0 = (*dict_flags.offset(0)) as i32;
    }
    ix = 0;
    'l1: while ix < (N_WORD_BYTES - 1) {
        c = (*p_start.offset(ix as isize)) as u8;
        *a0(&raw mut word_copy).offset(post(&raw mut ix, 1) as isize) = c as i8;
        if (c as i32) == 0 {
            break 'l1;
        }
    }
    *a0(&raw mut word_copy).offset(ix as isize) = 0;
    if ((option_phonemes & espeakPHONEMES_TRACE) != 0) && ((word_flags & FLAG_NO_TRACE) == 0) {
        let mut wordbuf: [i8; 120] = [0; 120];
        let mut ix1: u32 = 0;
        ix1 = 0;
        while (((({ let v_: u8 = (*p_start.offset(ix1 as isize)) as u8; c = v_; v_ }) as i32) != (b' ' as i32)) && ((c as i32) != 0)) && ((ix1 as u64) < (size_of::<[i8; 120]>() as u64).wrapping_sub(1)) {
            *a0(&raw mut wordbuf).offset(ix1 as isize) = c as i8;
            ix1 = ix1.wrapping_add(1);
        }
        *a0(&raw mut wordbuf).offset(ix1 as isize) = 0;
        if ((word_flags as u32) & FLAG_UNPRON_TEST) != 0 {
            fprintf(f_trans, b"Unpronouncable? '%s'\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut wordbuf))]);
        } else {
            fprintf(f_trans, b"Translate '%s'\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut wordbuf))]);
        }
    }
    p = p_start;
    (*tr).word_vowel_count = 0;
    (*tr).word_stressed_count = 0;
    if !end_phonemes.is_null() {
        *end_phonemes.offset(0) = 0;
    }
    'l4: while ((({ let v_: u8 = (*p) as u8; c = v_; v_ }) as i32) != (b' ' as i32)) && ((c as i32) != 0) {
        let mut wc_bytes: i32 = utf8_in(&raw mut wc, p);
        if IsAlpha(wc as u32) != 0 {
            any_alpha += 1;
        }
        let mut n: i32 = (*(a0(&raw mut (*tr).groups2_count)).offset(c as isize)) as i32;
        if (IsDigit(wc as u32) != 0) && ((((*tr).langopts.tone_numbers as i32) == 0) || (any_alpha == 0)) {
            let mut string: [i8; 8] = [0; 8];
            let mut buf: [i8; 40] = [0; 40];
            string[0] = b'_' as i8;
            memcpy(a0(&raw mut string).offset(1) as *mut u8, p as *mut u8, wc_bytes as u64);
            *a0(&raw mut string).offset((1 + wc_bytes) as isize) = 0;
            Lookup(tr, a0(&raw mut string), a0(&raw mut buf));
            if pre(&raw mut digit_count, 1) >= 2 {
                strcat(a0(&raw mut buf), a0(&raw mut str_pause));
                digit_count = 0;
            }
            AppendPhonemes(tr, phonemes, ph_size, a0(&raw mut buf));
            p = p.offset(wc_bytes as isize);
            continue 'l4;
        } else {
            digit_count = 0;
            found = 0;
            if (({ let v_: i32 = wc - (*tr).letter_bits_offset; ix = v_; v_ }) >= 0) && (ix < 128) {
                if !(*(a0(&raw mut (*tr).groups3)).offset(ix as isize)).is_null() {
                    MatchRule(tr, &raw mut p, p_start, wc_bytes, *(a0(&raw mut (*tr).groups3)).offset(ix as isize), &raw mut match1, word_flags, dict_flags0);
                    found = 1;
                }
            }
            if (found == 0) && (n > 0) {
                c2 = (*p.offset(1)) as u8;
                c12 = ((c as i32) + ((c2 as i32) << 8)) as u32;
                g1 = (*(a0(&raw mut (*tr).groups2_start)).offset(c as isize)) as i32;
                g = g1;
                while g < (g1 + n) {
                    if (*(a0(&raw mut (*tr).groups2_name)).offset(g as isize)) == c12 {
                        found = 1;
                        p2 = p;
                        MatchRule(tr, &raw mut p2, p_start, 2, *(a0(&raw mut (*tr).groups2)).offset(g as isize), &raw mut match2, word_flags, dict_flags0);
                        if match2.points > 0 {
                            match2.points += 35;
                        }
                        MatchRule(tr, &raw mut p, p_start, 1, *(a0(&raw mut (*tr).groups1)).offset(c as isize), &raw mut match1, word_flags, dict_flags0);
                        if match2.points >= match1.points {
                            memcpy((&raw mut match1) as *mut u8, (&raw mut match2) as *mut u8, size_of::<MatchRecord>() as u64);
                            p = p2;
                        }
                    }
                    g += 1;
                }
            }
            if found == 0 {
                if !(*(a0(&raw mut (*tr).groups1)).offset(c as isize)).is_null() {
                    MatchRule(tr, &raw mut p, p_start, 1, *(a0(&raw mut (*tr).groups1)).offset(c as isize), &raw mut match1, word_flags, dict_flags0);
                } else {
                    MatchRule(tr, &raw mut p, p_start, 0, (*tr).groups1[0], &raw mut match1, word_flags, dict_flags0);
                    if (match1.points == 0) && ((option_sayas & 0x10) == 0) {
                        n = utf8_in(&raw mut letter, p.offset(-1)) - 1;
                        if (*tr).letter_bits_offset > 0 {
                            if (letter <= 0x241) && (iswalpha_portable(letter as u16) != 0) {
                                sprintf(phonemes, c!("%cen"), &[V::I(phonSWITCH as i64)]);
                                return 0;
                            }
                        }
                        if letter == (0xe000 + (b'(' as i32)) {
                            if pre_pause < (*tr).langopts.param[LOPT_BRACKET_PAUSE_ANNOUNCED as usize] {
                                pre_pause = (*tr).langopts.param[LOPT_BRACKET_PAUSE_ANNOUNCED as usize];
                            }
                        }
                        if IsBracket(letter) != 0 {
                            if pre_pause < (*tr).langopts.param[LOPT_BRACKET_PAUSE as usize] {
                                pre_pause = (*tr).langopts.param[LOPT_BRACKET_PAUSE as usize];
                            }
                        }
                        if ((letter >= 0xc0) && (letter < N_REMOVE_ACCENT)) && (({ let v_: i32 = (*a0(&raw mut remove_accent).offset((letter - 0xc0) as isize)) as i32; ix = v_; v_ }) != 0) {
                            if (((*p.offset(-2)) as i32) != (b' ' as i32)) || (((*p.offset(n as isize)) as i32) != (b' ' as i32)) {
                                p2 = p.offset(-1);
                                *p.offset(-1) = ix as i8;
                                while (({ let v_: i8 = *p.offset(n as isize); *p.offset(0) = v_; v_ }) as i32) != (b' ' as i32) {
                                    p = p.offset(1);
                                }
                                while post(&raw mut n, -1) > 0 {
                                    *post(&raw mut p, 1) = b' ' as i8;
                                }
                                if ((*tr).langopts.param[LOPT_DIERESES as usize] != 0) && (lookupwchar(a0(&raw mut diereses_list), letter) > 0) {
                                    p = p2;
                                    continue 'l4;
                                }
                                *phonemes.offset(0) = 0;
                                p = p_start;
                                (*tr).word_vowel_count = 0;
                                (*tr).word_stressed_count = 0;
                                continue 'l4;
                            }
                        }
                        if (!({ let v_: *mut ALPHABET = AlphabetFromChar(letter); alphabet = v_; v_ }).is_null()) && ((*alphabet).offset != (*tr).letter_bits_offset) {
                            if (*tr).langopts.alt_alphabet == (*alphabet).offset {
                                sprintf(phonemes, c!("%c%s"), &[V::I(phonSWITCH as i64), arg_(WordToString2(a0(&raw mut word_buf), (*tr).langopts.alt_alphabet_lang as u32))]);
                                return 0;
                            }
                            if ((*alphabet).flags & AL_WORDS) != 0 {
                                sprintf(phonemes, c!("%c%s"), &[V::I(phonSWITCH as i64), arg_(WordToString2(a0(&raw mut word_buf), (*alphabet).language as u32))]);
                                return 0;
                            }
                        }
                    }
                }
                if match1.points == 0 {
                    if (wc >= 0x300) && (wc <= 0x36f) {
                    } else if IsAlpha(wc as u32) != 0 {
                        if (any_alpha > 1) || (((*p.offset((wc_bytes - 1) as isize)) as i32) > (b' ' as i32)) {
                            *phonemes.offset(0) = 0;
                            if !dict_flags.is_null() {
                                *dict_flags.offset(0) |= FLAG_SPELLWORD as u32;
                            }
                            break 'l4;
                        }
                    } else {
                        LookupLetter(tr, wc as u32, -1, a0(&raw mut ph_buf), 0);
                        if ph_buf[0] != 0 {
                            match1.phonemes = a0(&raw mut ph_buf);
                            match1.points = 1;
                        }
                    }
                    p = p.offset((wc_bytes - 1) as isize);
                } else {
                    (*tr).phonemes_repeat_count = 0;
                }
            }
        }
        if match1.phonemes.is_null() {
            match1.phonemes = c!("");
        }
        if match1.points > 0 {
            if ((word_flags as u32) & FLAG_UNPRON_TEST) != 0 {
                return match1.end_type | 1;
            }
            if (((*match1.phonemes.offset(0)) as i32) == phonSWITCH) && ((word_flags & FLAG_DONT_SWITCH_TRANSLATOR) == 0) {
                strcpy(phonemes, match1.phonemes);
                return 0;
            }
            if ((option_phonemes & espeakPHONEMES_TRACE) != 0) && ((word_flags & FLAG_NO_TRACE) == 0) {
                fprintf(f_trans, b"\x0a\0".as_ptr() as *mut i8, &[]);
            }
            match1.end_type &= !SUFX_UNPRON;
            if (match1.end_type != 0) && (!end_phonemes.is_null()) {
                if ((match1.end_type & SUFX_P) != 0) && ((word_flags & FLAG_NO_PREFIX) != 0) {
                } else {
                    if ((match1.end_type & SUFX_P) != 0) && ((match1.end_type & 0x7f) == 0) {
                        match1.end_type = ((match1.end_type as i64) | dif(p, p_start)) as i32;
                    }
                    strcpy(end_phonemes, match1.phonemes);
                    memcpy(p_start as *mut u8, a0(&raw mut word_copy) as *mut u8, strlen(a0(&raw mut word_copy)));
                    return match1.end_type;
                }
            }
            if !match1.del_fwd.is_null() {
                *match1.del_fwd = REPLACED_E;
            }
            AppendPhonemes(tr, phonemes, ph_size, match1.phonemes);
        }
    }
    memcpy(p_start as *mut u8, a0(&raw mut word_copy) as *mut u8, strlen(a0(&raw mut word_copy)));
    return 0;
}

/// dictionary.cpp:2305
pub unsafe fn TransposeAlphabet(mut tr: *mut Translator, mut text: *mut i8) -> i32 {
    let mut c: i32 = 0;
    let mut offset: i32 = 0;
    let mut min: i32 = 0;
    let mut max: i32 = 0;
    let mut map: *mut i8 = null_mut();
    let mut p: *mut i8 = text;
    let mut p2: *mut i8 = null_mut();
    let mut all_alpha: bool = true;
    let mut pairs_start: i32 = 0;
    let mut bufix: i32 = 0;
    let mut buf: [i8; 161] = [0; 161];
    offset = (*tr).transpose_min - 1;
    min = (*tr).transpose_min;
    max = (*tr).transpose_max;
    map = (*tr).transpose_map;
    pairs_start = (max - min) + 2;
    bufix = 0;
    'l1: loop {
        p = p.offset(utf8_in(&raw mut c, p) as isize);
        if c != 0 {
            if (c >= min) && (c <= max) {
                if map.is_null() {
                    *a0(&raw mut buf).offset(post(&raw mut bufix, 1) as isize) = (c - offset) as i8;
                } else {
                    if ((*map.offset((c - min) as isize)) as i32) > 0 {
                        *a0(&raw mut buf).offset(post(&raw mut bufix, 1) as isize) = *map.offset((c - min) as isize);
                    } else {
                        all_alpha = false;
                        break 'l1;
                    }
                }
            } else {
                all_alpha = false;
                break 'l1;
            }
        }
        if !((c != 0) && (bufix < N_WORD_BYTES)) { break; }
    }
    *a0(&raw mut buf).offset(bufix as isize) = 0;
    if all_alpha {
        let mut ix: i32 = 0;
        let mut acc: i32 = 0;
        let mut bits: i32 = 0;
        p = a0(&raw mut buf);
        p2 = a0(&raw mut buf);
        while ({ let v_: i32 = (*post(&raw mut p, 1)) as i32; c = v_; v_ }) != 0 {
            let mut pairs_list: *mut i16 = null_mut();
            if !({ let v_: *mut i16 = (*tr).frequent_pairs; pairs_list = v_; v_ }).is_null() {
                let mut c2: i32 = c + (((*p) as i32) << 8);
                ix = 0;
                'l4: while c2 >= ((*pairs_list.offset(ix as isize)) as i32) {
                    if c2 == ((*pairs_list.offset(ix as isize)) as i32) {
                        c = ix + pairs_start;
                        p = p.offset(1);
                        break 'l4;
                    }
                    ix += 1;
                }
            }
            acc = (acc << 6) + (c & 0x3f);
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                *post(&raw mut p2, 1) = (acc >> (bits)) as i8;
            }
        }
        if bits > 0 {
            *post(&raw mut p2, 1) = (acc << (8 - bits)) as i8;
        }
        *p2 = 0;
        ix = dif(p2, a0(&raw mut buf)) as i32;
        memcpy(text as *mut u8, a0(&raw mut buf) as *mut u8, ix as u64);
        return ix | 0x40;
    }
    return strlen(text) as i32;
}

/// dictionary.cpp:2402
unsafe fn LookupDict2(mut tr: *mut Translator, mut word: *mut i8, mut word2: *mut i8, mut phonetic: *mut i8, mut flags: *mut u32, mut end_flags: i32, mut wtab: *mut WORD_TAB) -> *mut i8 {
    let mut p: *mut i8 = null_mut();
    let mut next: *mut i8 = null_mut();
    let mut hash: i32 = 0;
    let mut phoneme_len: i32 = 0;
    let mut wlen: i32 = 0;
    let mut flag: u8 = 0;
    let mut dictionary_flags: u32 = 0;
    let mut dictionary_flags2: u32 = 0;
    let mut condition_failed: bool = false;
    let mut n_chars: i32 = 0;
    let mut no_phonemes: i32 = 0;
    let mut skipwords: i32 = 0;
    let mut ix: i32 = 0;
    let mut c: i32 = 0;
    let mut word_end: *mut i8 = null_mut();
    let mut word1: *mut i8 = null_mut();
    let mut wflags: i32 = 0;
    let mut lookup_symbol: i32 = 0;
    let mut word_buf: [i8; 161] = [0; 161];
    let mut dict_flags_buf: [i8; 80] = [0; 80];
    if !wtab.is_null() {
        wflags = (*wtab).flags as i32;
    }
    lookup_symbol = ((*flags.offset(1)) & (FLAG_LOOKUP_SYMBOL as u32)) as i32;
    word1 = word;
    if (*tr).transpose_min > 0 {
        strncpy0(a0(&raw mut word_buf), word, N_WORD_BYTES);
        wlen = TransposeAlphabet(tr, a0(&raw mut word_buf));
        word = a0(&raw mut word_buf);
    } else {
        wlen = strlen(word) as i32;
    }
    hash = HashDictionary(word);
    p = *(a0(&raw mut (*tr).dict_hashtab)).offset(hash as isize);
    if p.is_null() {
        if !flags.is_null() {
            *flags = 0;
        }
        return null_mut();
    }
    'l1: while ((*p) as i32) != 0 {
        next = p.offset((((*p.offset(0)) as i32) & 0xff) as isize);
        if ((((*p.offset(1)) as i32) & 0x7f) != wlen) || (memcmp(word as *mut u8, p.offset(2) as *mut u8, (wlen & 0x3f) as u64) != 0) {
            p = next;
            continue 'l1;
        }
        word_end = word2;
        dictionary_flags = 0;
        dictionary_flags2 = 0;
        no_phonemes = ((*p.offset(1)) as i32) & 0x80;
        p = p.offset(((((*p.offset(1)) as i32) & 0x3f) + 2) as isize);
        if no_phonemes != 0 {
            *phonetic.offset(0) = 0;
            phoneme_len = 0;
        } else {
            phoneme_len = strlen(p) as i32;
            Melder_assert(phoneme_len < N_PHONEME_BYTES);
            strcpy(phonetic, p);
            p = p.offset((phoneme_len + 1) as isize);
        }
        'l2: while p < next {
            flag = (*post(&raw mut p, 1)) as u8;
            if (flag as i32) >= 100 {
                if (flag as i32) >= 132 {
                    if ((*tr).dict_condition & (1 << ((flag as i32) - 132))) != 0 {
                        condition_failed = true;
                    }
                } else {
                    if ((*tr).dict_condition & (1 << ((flag as i32) - 100))) == 0 {
                        condition_failed = true;
                    }
                }
            } else if (flag as i32) > 80 {
                n_chars = dif(next, p) as i32;
                skipwords = (flag as i32) - 80;
                if !wtab.is_null() {
                    ix = 0;
                    while (ix <= skipwords) && ((*wtab.offset(ix as isize)).length != 0) {
                        if ((*wtab.offset(ix as isize)).flags & (FLAG_EMPHASIZED2 as u32)) != 0 {
                            condition_failed = true;
                        }
                        ix += 1;
                    }
                }
                if strncmp(word2, p, n_chars as u64) != 0 {
                    condition_failed = true;
                }
                if condition_failed {
                    p = next;
                    break 'l2;
                }
                dictionary_flags |= FLAG_SKIPWORDS as u32;
                dictionary_skipwords = skipwords;
                p = next;
                word_end = word2.offset(n_chars as isize);
            } else if (flag as i32) > 64 {
                dictionary_flags = (dictionary_flags & ((!0xf) as u32)) | (((flag as i32) & 0xf) as u32);
                if ((flag as i32) & 0xc) == 0xc {
                    dictionary_flags |= FLAG_STRESS_END as u32;
                }
            } else if (flag as i32) >= 32 {
                dictionary_flags2 |= (1 << ((flag as i32) - 32)) as u32;
            } else {
                dictionary_flags |= (1 << (flag as i32)) as u32;
            }
        }
        if condition_failed {
            condition_failed = false;
            continue 'l1;
        }
        if (end_flags & FLAG_SUFX) == 0 {
            if (dictionary_flags2 & (FLAG_STEM as u32)) != 0 {
                continue 'l1;
            }
        }
        if ((end_flags & SUFX_P) != 0) && ((dictionary_flags2 & ((FLAG_ONLY | FLAG_ONLY_S) as u32)) != 0) {
            continue 'l1;
        }
        if (end_flags & FLAG_SUFX) != 0 {
            if (dictionary_flags2 & (FLAG_ONLY as u32)) != 0 {
                continue 'l1;
            }
            if ((dictionary_flags2 & (FLAG_ONLY_S as u32)) != 0) && ((end_flags & FLAG_SUFX_S) == 0) {
                continue 'l1;
            }
        }
        if (dictionary_flags2 & (FLAG_CAPITAL as u32)) != 0 {
            if (wflags & FLAG_FIRST_UPPER) == 0 {
                continue 'l1;
            }
        }
        if (dictionary_flags2 & (FLAG_ALLCAPS as u32)) != 0 {
            if (wflags & FLAG_ALL_UPPER) == 0 {
                continue 'l1;
            }
        }
        if (dictionary_flags & (FLAG_NEEDS_DOT as u32)) != 0 {
            if (wflags & FLAG_HAS_DOT) == 0 {
                continue 'l1;
            }
        }
        if (((dictionary_flags2 & (FLAG_ATEND as u32)) != 0) && (word_end < (*translator).clause_end)) && (lookup_symbol == 0) {
            continue 'l1;
        }
        if ((dictionary_flags2 & (FLAG_ATSTART as u32)) != 0) && ((wflags & FLAG_FIRST_WORD) == 0) {
            continue 'l1;
        }
        if ((dictionary_flags2 & (FLAG_SENTENCE as u32)) != 0) && (((*translator).clause_terminator & CLAUSE_TYPE_SENTENCE) == 0) {
            continue 'l1;
        }
        if (dictionary_flags2 & (FLAG_VERB as u32)) != 0 {
            if ((*tr).expect_verb != 0) || (((*tr).expect_verb_s != 0) && ((end_flags & FLAG_SUFX_S) != 0)) {
                if (((*tr).translator_name == (((b'e' as i32) << 8) + (b'n' as i32))) && (((*tr).prev_dict_flags[0] & FLAG_ALT7_TRANS) != 0)) && ((end_flags & FLAG_SUFX_S) != 0) {
                    continue 'l1;
                }
            } else {
                continue 'l1;
            }
        }
        if (dictionary_flags2 & (FLAG_PAST as u32)) != 0 {
            if (*tr).expect_past == 0 {
                continue 'l1;
            }
        }
        if (dictionary_flags2 & (FLAG_NOUN as u32)) != 0 {
            if ((*tr).expect_noun == 0) || ((end_flags & SUFX_V) != 0) {
                continue 'l1;
            }
        }
        if (dictionary_flags2 & (FLAG_NATIVE as u32)) != 0 {
            if tr != translator {
                continue 'l1;
            }
        }
        if (dictionary_flags & (FLAG_ALT2_TRANS as u32)) != 0 {
            if ((*tr).translator_name == (((b'h' as i32) << 8) + (b'u' as i32))) && (((*tr).prev_dict_flags[0] & FLAG_ALT_TRANS) == 0) {
                continue 'l1;
            }
        }
        if !flags.is_null() {
            *flags.offset(0) = dictionary_flags | (FLAG_FOUND_ATTRIBUTES as u32);
            *flags.offset(1) = dictionary_flags2;
        }
        if phoneme_len == 0 {
            if (option_phonemes & espeakPHONEMES_TRACE) != 0 {
                print_dictionary_flags(flags, a0(&raw mut dict_flags_buf), (size_of::<[i8; 80]>() as u64) as i32);
                fprintf(f_trans, b"Flags:  %s  %s\x0a\0".as_ptr() as *mut i8, &[arg_(word1), arg_(a0(&raw mut dict_flags_buf))]);
            }
            return null_mut();
        }
        if !flags.is_null() {
            *flags.offset(0) |= FLAG_FOUND;
        }
        if (option_phonemes & espeakPHONEMES_TRACE) != 0 {
            let mut ph_decoded: [i8; 200] = [0; 200];
            let mut textmode: bool = false;
            DecodePhonemes(phonetic, a0(&raw mut ph_decoded));
            if (dictionary_flags & (FLAG_TEXTMODE as u32)) == 0 {
                textmode = false;
            } else {
                textmode = true;
            }
            if textmode == (*translator).langopts.textmode {
                if ((dictionary_flags & (FLAG_SKIPWORDS as u32)) != 0) && (!wtab.is_null()) {
                    memcpy(a0(&raw mut word_buf) as *mut u8, word2 as *mut u8, dif(word_end, word2) as u64);
                    *a0(&raw mut word_buf).offset((dif(word_end, word2) - 1) as isize) = 0;
                    fprintf(f_trans, b"Found: '%s %s\x0a\0".as_ptr() as *mut i8, &[arg_(word1), arg_(a0(&raw mut word_buf))]);
                } else {
                    fprintf(f_trans, c!("Found: '%s"), &[arg_(word1)]);
                }
                print_dictionary_flags(flags, a0(&raw mut dict_flags_buf), (size_of::<[i8; 80]>() as u64) as i32);
                fprintf(f_trans, b"' [%s]  %s\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut ph_decoded)), arg_(a0(&raw mut dict_flags_buf))]);
            }
        }
        ix = utf8_in(&raw mut c, word);
        if ((!flags.is_null()) && (((*word.offset(ix as isize)) as i32) == 0)) && (IsAlpha(c as u32) == 0) {
            *flags.offset(0) |= FLAG_MAX3 as u32;
        }
        return word_end;
    }
    return null_mut();
}

/// dictionary.cpp:2673
unsafe fn utf8_nbytes(mut buf: *mut i8) -> i32 {
    let mut c: u8 = (*buf.offset(0)) as u8;
    if (c as i32) < 0x80 {
        return 1;
    }
    if (c as i32) < 0xe0 {
        return 2;
    }
    if (c as i32) < 0xf0 {
        return 3;
    }
    return 4;
}

/// dictionary.cpp:2692
pub unsafe fn LookupDictList(mut tr: *mut Translator, mut wordptr: *mut *mut i8, mut ph_out: *mut i8, mut flags: *mut u32, mut end_flags: i32, mut wtab: *mut WORD_TAB) -> i32 {
    let mut length: i32 = 0;
    let mut found: *mut i8 = null_mut();
    let mut word1: *mut i8 = null_mut();
    let mut word2: *mut i8 = null_mut();
    let mut c: u8 = 0;
    let mut nbytes: i32 = 0;
    let mut len: i32 = 0;
    let mut word: [i8; 160] = [0; 160];
    static mut word_replacement: [i8; 160] = [0; 160];
    length = 0;
    word2 = ({ let v_: *mut i8 = *wordptr; word1 = v_; v_ });
    'l1: while (((*word2.offset(({ let v_: i32 = utf8_nbytes(word2); nbytes = v_; v_ }) as isize)) as i32) == (b' ' as i32)) && (((*word2.offset((nbytes + 1) as isize)) as i32) == (b'.' as i32)) {
        if ((length + 1) as u64) > (size_of::<[i8; 160]>() as u64) {
            length = 0;
            break 'l1;
        }
        memcpy(a0(&raw mut word).offset(length as isize) as *mut u8, word2 as *mut u8, nbytes as u64);
        length += nbytes;
        *a0(&raw mut word).offset(post(&raw mut length, 1) as isize) = b'.' as i8;
        word2 = word2.offset((nbytes + 3) as isize);
    }
    if length > 0 {
        nbytes = 0;
        while ((({ let v_: u8 = (*word2.offset(nbytes as isize)) as u8; c = v_; v_ }) as i32) != 0) && ((c as i32) != (b' ' as i32)) {
            nbytes += 1;
        }
        if (((length + nbytes) + 1) as u64) <= (size_of::<[i8; 160]>() as u64) {
            memcpy(a0(&raw mut word).offset(length as isize) as *mut u8, word2 as *mut u8, nbytes as u64);
            *a0(&raw mut word).offset((length + nbytes) as isize) = 0;
            found = LookupDict2(tr, a0(&raw mut word), word2, ph_out, flags, end_flags, wtab);
            if !found.is_null() {
                *flags.offset(0) |= FLAG_SKIPWORDS as u32;
                dictionary_skipwords = length;
                return 1;
            }
        }
    }
    length = 0;
    'l3: while length < (N_WORD_BYTES - 1) {
        if ((({ let v_: u8 = (*post(&raw mut word1, 1)) as u8; c = v_; v_ }) as i32) == 0) || ((c as i32) == (b' ' as i32)) {
            break 'l3;
        }
        if (((c as i32) == (b'.' as i32)) && (length > 0)) && (IsDigit09((*a0(&raw mut word).offset((length - 1) as isize)) as u32) != 0) {
            break 'l3;
        }
        *a0(&raw mut word).offset(length as isize) = c as i8;
        length += 1;
    }
    *a0(&raw mut word).offset(length as isize) = 0;
    found = LookupDict2(tr, a0(&raw mut word), word1, ph_out, flags, end_flags, wtab);
    if ((*flags.offset(0)) & (FLAG_MAX3 as u32)) != 0 {
        if strcmp(ph_out, a0(&raw mut (*tr).phonemes_repeat)) == 0 {
            (*tr).phonemes_repeat_count += 1;
            if (*tr).phonemes_repeat_count > 3 {
                *ph_out.offset(0) = 0;
            }
        } else {
            strncpy0(a0(&raw mut (*tr).phonemes_repeat), ph_out, (size_of::<[i8; 20]>() as u64) as i32);
            (*tr).phonemes_repeat_count = 1;
        }
    } else {
        (*tr).phonemes_repeat_count = 0;
    }
    if (found == (0 as isize as *mut i8)) && (((*flags.offset(1)) & (FLAG_ACCENT as u32)) != 0) {
        let mut letter: i32 = 0;
        word2 = a0(&raw mut word);
        if ((*word2) as i32) == (b'_' as i32) {
            word2 = word2.offset(1);
        }
        len = utf8_in(&raw mut letter, word2);
        LookupAccentedLetter(tr, letter as u32, ph_out);
        found = word2.offset(len as isize);
    }
    if (found == (0 as isize as *mut i8)) && (length >= 2) {
        *ph_out.offset(0) = 0;
        if ((end_flags & FLAG_SUFX_E_ADDED) != 0) && (((*a0(&raw mut word).offset((length - 1) as isize)) as i32) == (b'e' as i32)) {
            *a0(&raw mut word).offset((length - 1) as isize) = 0;
            found = LookupDict2(tr, a0(&raw mut word), word1, ph_out, flags, end_flags, wtab);
        } else if ((end_flags & SUFX_D) != 0) && (((*a0(&raw mut word).offset((length - 1) as isize)) as i32) == ((*a0(&raw mut word).offset((length - 2) as isize)) as i32)) {
            *a0(&raw mut word).offset((length - 1) as isize) = 0;
            found = LookupDict2(tr, a0(&raw mut word), word1, ph_out, flags, end_flags, wtab);
        }
    }
    if !found.is_null() {
        if (*tr).langopts.textmode {
            *flags ^= FLAG_TEXTMODE as u32;
        }
        if ((*flags) & (FLAG_TEXTMODE as u32)) != 0 {
            if (end_flags & FLAG_ALLOW_TEXTMODE) != 0 {
                word_replacement[0] = 0;
                word_replacement[1] = b' ' as i8;
                sprintf(a0(&raw mut word_replacement).offset(2), c!("%s "), &[arg_(ph_out)]);
                word1 = *wordptr;
                *wordptr = a0(&raw mut word_replacement).offset(2);
                if (option_phonemes & espeakPHONEMES_TRACE) != 0 {
                    len = dif(found, word1) as i32;
                    memcpy(a0(&raw mut word) as *mut u8, word1 as *mut u8, len as u64);
                    *a0(&raw mut word).offset(len as isize) = 0;
                    fprintf(f_trans, b"Replace: %s  %s\x0a\0".as_ptr() as *mut i8, &[arg_(a0(&raw mut word)), arg_(*wordptr)]);
                }
            }
            *ph_out.offset(0) = 0;
            return 0;
        }
        return 1;
    }
    *ph_out.offset(0) = 0;
    return 0;
}

/// dictionary.cpp:2828
pub unsafe fn Lookup(mut tr: *mut Translator, mut word: *mut i8, mut ph_out: *mut i8) -> i32 {
    let mut flags0: i32 = 0;
    let mut flags: [u32; 2] = [0; 2];
    let mut word1: *mut i8 = word;
    flags[0] = 0;
    flags[1] = FLAG_LOOKUP_SYMBOL as u32;
    if ({ let v_: i32 = LookupDictList(tr, &raw mut word1, ph_out, a0(&raw mut flags), FLAG_ALLOW_TEXTMODE, null_mut()); flags0 = v_; v_ }) != 0 {
        flags0 = flags[0] as i32;
    }
    if (flags[0] & (FLAG_TEXTMODE as u32)) != 0 {
        let mut say_as: i32 = option_sayas;
        option_sayas = 0;
        let mut text: [i8; 80] = [0; 80];
        text[0] = 0;
        text[1] = b' ' as i8;
        text[2] = b' ' as i8;
        strncpy0(a0(&raw mut text).offset(3), word1, (size_of::<[i8; 80]>() as u64).wrapping_sub(3) as i32);
        flags0 = TranslateWord(tr, a0(&raw mut text).offset(3), null_mut(), null_mut());
        strcpy(ph_out, a0(&raw mut word_phonemes));
        option_sayas = say_as;
    }
    return flags0;
}

/// dictionary.cpp:2860
unsafe fn LookupFlags(mut tr: *mut Translator, mut word: *mut i8, mut flags_out: *mut u32) -> i32 {
    let mut buf: [i8; 100] = [0; 100];
    static mut flags: [u32; 2] = [0; 2];
    let mut word1: *mut i8 = word;
    flags[0] = ({ let v_: u32 = 0; flags[1] = v_; v_ });
    LookupDictList(tr, &raw mut word1, a0(&raw mut buf), a0(&raw mut flags), 0, null_mut());
    *flags_out.offset(0) = flags[0];
    *flags_out.offset(1) = flags[1];
    return flags[0] as i32;
}

/// dictionary.cpp:2873
pub unsafe fn RemoveEnding(mut tr: *mut Translator, mut word: *mut i8, mut end_type: i32, mut word_copy: *mut i8) -> i32 {
    let mut i: i32 = 0;
    let mut word_end: *mut i8 = null_mut();
    let mut len_ending: i32 = 0;
    let mut end_flags: i32 = 0;
    let mut ending: [i8; 50] = [0; 50];
    static mut add_e_exceptions: [*mut i8; 2] = [c!("ion"), null_mut()];
    static mut add_e_additions: [*mut i8; 11] = [c!("c"), c!("rs"), c!("ir"), c!("ur"), c!("ath"), c!("ns"), c!("u"), c!("spong"), c!("rang"), c!("larg"), null_mut()];
    word_end = word;
    while ((*word_end) as i32) != (b' ' as i32) {
        if ((*word_end) as i32) == (REPLACED_E as i32) {
            *word_end = b'e' as i8;
        }
        word_end = word_end.offset(1);
    }
    i = dif(word_end, word) as i32;
    if i >= N_WORD_BYTES {
        i = N_WORD_BYTES - 1;
    }
    if !word_copy.is_null() {
        memcpy(word_copy as *mut u8, word as *mut u8, i as u64);
        *word_copy.offset(i as isize) = 0;
    }
    len_ending = ({ let v_: i32 = end_type & 0x3f; i = v_; v_ });
    while i > 0 {
        word_end = word_end.offset(-1);
        while (word_end >= word) && ((((*word_end) as i32) & 0xc0) == 0x80) {
            word_end = word_end.offset(-1);
            len_ending += 1;
        }
        i -= 1;
    }
    i = 0;
    while (i < len_ending) && (i < (((size_of::<[i8; 50]>() as u64) as i32) - 1)) {
        *a0(&raw mut ending).offset(i as isize) = *word_end.offset(i as isize);
        *word_end.offset(i as isize) = b' ' as i8;
        i += 1;
    }
    *a0(&raw mut ending).offset(i as isize) = 0;
    word_end = word_end.offset(-1);
    end_flags = (end_type & 0xfff0) | FLAG_SUFX;
    if (end_type & SUFX_I) != 0 {
        if ((*word_end.offset(0)) as i32) == (b'i' as i32) {
            *word_end.offset(0) = b'y' as i8;
        }
    }
    if (end_type & SUFX_E) != 0 {
        if (*tr).translator_name == (((b'n' as i32) << 8) + (b'l' as i32)) {
            if (((((((*word_end.offset(0)) as i32) & 0x80) == 0) && ((((*word_end.offset(-1)) as i32) & 0x80) == 0)) && (IsVowel(tr, (*word_end.offset(-1)) as i32) != 0)) && (IsLetter(tr, (*word_end.offset(0)) as i32, LETTERGP_C) != 0)) && (IsVowel(tr, (*word_end.offset(-2)) as i32) == 0) {
                *word_end.offset(1) = *word_end.offset(0);
                *word_end.offset(0) = *word_end.offset(-1);
                *word_end.offset(2) = b' ' as i8;
            }
        } else if (*tr).translator_name == (((b'e' as i32) << 8) + (b'n' as i32)) {
            if (IsLetter(tr, (*word_end.offset(-1)) as i32, LETTERGP_VOWEL2) != 0) && (IsLetter(tr, (*word_end.offset(0)) as i32, 1) != 0) {
                let mut p: *mut i8 = null_mut();
                i = 0;
                'l8: while !({ let v_: *mut i8 = *a0(&raw mut add_e_exceptions).offset(i as isize); p = v_; v_ }).is_null() {
                    let mut len: i32 = strlen(p) as i32;
                    if memcmp(p as *mut u8, word_end.offset((1 - len) as isize) as *mut u8, len as u64) == 0 {
                        break 'l8;
                    }
                    i += 1;
                }
                if p.is_null() {
                    end_flags |= FLAG_SUFX_E_ADDED;
                }
            } else {
                let mut p: *mut i8 = null_mut();
                i = 0;
                'l10: while !({ let v_: *mut i8 = *a0(&raw mut add_e_additions).offset(i as isize); p = v_; v_ }).is_null() {
                    let mut len: i32 = strlen(p) as i32;
                    if memcmp(p as *mut u8, word_end.offset((1 - len) as isize) as *mut u8, len as u64) == 0 {
                        end_flags |= FLAG_SUFX_E_ADDED;
                        break 'l10;
                    }
                    i += 1;
                }
            }
        } else if (*tr).langopts.suffix_add_e != 0 {
            end_flags |= FLAG_SUFX_E_ADDED;
        }
        if (end_flags & FLAG_SUFX_E_ADDED) != 0 {
            utf8_out((*tr).langopts.suffix_add_e as u32, word_end.offset(1));
            if (option_phonemes & espeakPHONEMES_TRACE) != 0 {
                fprintf(f_trans, b"add e\x0a\0".as_ptr() as *mut i8, &[]);
            }
        }
    }
    if ((end_type & SUFX_V) != 0) && ((*tr).expect_verb == 0) {
        (*tr).expect_verb = 1;
    }
    if (strcmp(a0(&raw mut ending), c!("s")) == 0) || (strcmp(a0(&raw mut ending), c!("es")) == 0) {
        end_flags |= FLAG_SUFX_S;
    }
    if (ending[0] as i32) == (b'\'' as i32) {
        end_flags &= !FLAG_SUFX;
    }
    return end_flags;
}

/// dictionary.cpp:2999
unsafe fn DollarRule(mut word: *mut *mut i8, mut word_start: *mut i8, mut consumed: i32, mut group_length: i32, mut word_buf: *mut i8, mut tr: *mut Translator, mut command: i32, mut failed: *mut i32, mut add_points: *mut i32) {
    let mut ix: i32 = (((dif(*word, word_start) + (consumed as i64)) + (group_length as i64)) + 1) as i32;
    memcpy(word_buf as *mut u8, word_start.offset(-1) as *mut u8, ix as u64);
    *word_buf.offset(ix as isize) = b' ' as i8;
    *word_buf.offset((ix + 1) as isize) = 0;
    let mut flags: [u32; 2] = [0; 2];
    LookupFlags(tr, word_buf.offset(1), a0(&raw mut flags));
    if ((command == DOLLAR_LIST) && ((flags[0] & FLAG_FOUND) != 0)) && ((flags[1] & (FLAG_ONLY as u32)) == 0) {
        *add_points = 23;
    } else if (flags[0] & ((1 << (BITNUM_FLAG_ALT + (command & 0xf))) as u32)) != 0 {
        *add_points = 23;
    } else {
        *failed = 1;
    }
}
