// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/common.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2013 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2013-2017 Reece H. Dunn
use super::apoyo::*;
use super::tipos::*;
#[allow(unused_imports)] use super::case::*;
#[allow(unused_imports)] use super::categories::*;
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
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;


static mut brackets: [u16; 17] = [(b'(' as u16), (b')' as u16), (b'[' as u16), (b']' as u16), (b'{' as u16), (b'}' as u16), (b'<' as u16), (b'>' as u16), (b'"' as u16), (b'\'' as u16), (b'`' as u16), 0xab, 0xbb, 0x300a, 0x300b, 57404, 0];
static mut espeak_rand_state: u32 = 0;

/// common.cpp:45
pub unsafe fn GetFileLength(mut filename: *mut i8) -> i32 {
    let mut statbuf: stat = zeroed();
    if FileInMemorySet_stat(theEspeakPraatFileInMemorySet(), filename, &raw mut statbuf) != 0 {
        return -errno;
    }
    if (statbuf.st_mode & 0xf000) == 0x4000 {
        return -EISDIR;
    }
    return statbuf.st_size;
}

/// common.cpp:55
pub unsafe fn strncpy0(mut to: *mut i8, mut from: *mut i8, mut size: i32) {
    strncpy(to, from, size as u64);
    *to.offset((size - 1) as isize) = 0;
}

/// common.cpp:62
pub unsafe fn utf8_in(mut c: *mut i32, mut buf: *mut i8) -> i32 {
    return utf8_in2(c, buf, 0);
}

/// common.cpp:89
pub unsafe fn utf8_out(mut c: u32, mut buf: *mut i8) -> i32 {
    let mut n_bytes: i32 = 0;
    let mut j: i32 = 0;
    let mut shift: i32 = 0;
    static mut code: [u8; 4] = [0, 0xc0, 0xe0, 0xf0];
    if c < 0x80 {
        *buf.offset(0) = c as i8;
        return 1;
    }
    if c >= 0x110000 {
        *buf.offset(0) = b' ' as i8;
        return 1;
    }
    if c < 0x0800 {
        n_bytes = 1;
    } else if c < 0x10000 {
        n_bytes = 2;
    } else {
        n_bytes = 3;
    }
    shift = 6 * n_bytes;
    *buf.offset(0) = (((*a0(&raw mut code).offset(n_bytes as isize)) as u32) | (c >> (shift))) as i8;
    j = 0;
    while j < n_bytes {
        shift -= 6;
        *buf.offset((j + 1) as isize) = (0x80 as u32).wrapping_add((c >> (shift)) & 0x3f) as i8;
        j += 1;
    }
    return n_bytes + 1;
}

/// common.cpp:123
pub unsafe fn utf8_in2(mut c: *mut i32, mut buf: *mut i8, mut backwards: i32) -> i32 {
    let mut c1: i32 = 0;
    let mut n_bytes: i32 = 0;
    static mut mask: [u8; 4] = [0xff, 0x1f, 0x0f, 0x07];
    while (((*buf) as i32) & 0xc0) == 0x80 {
        if backwards != 0 {
            buf = buf.offset(-1);
        } else {
            buf = buf.offset(1);
        }
    }
    n_bytes = 0;
    if (({ let v_: i32 = (*post(&raw mut buf, 1)) as i32; c1 = v_; v_ }) & 0x80) != 0 {
        if (c1 & 0xe0) == 0xc0 {
            n_bytes = 1;
        } else if (c1 & 0xf0) == 0xe0 {
            n_bytes = 2;
        } else if (c1 & 0xf8) == 0xf0 {
            n_bytes = 3;
        }
        c1 &= (*a0(&raw mut mask).offset(n_bytes as isize)) as i32;
        let mut ix: i32 = 0;
        ix = 0;
        'l2: while ix < n_bytes {
            if (*buf) == 0 {
                break 'l2;
            }
            c1 = (c1 << 6) + (((*post(&raw mut buf, 1)) as i32) & 0x3f);
            ix += 1;
        }
        n_bytes = ix;
    }
    *c = c1;
    return n_bytes + 1;
}

/// common.cpp:170
pub unsafe fn IsAlpha(mut c: u32) -> i32 {
    static mut extra_indic_alphas: [u16; 3] = [0xa70, 0xa71, 0];
    if iswalpha_portable(c as u16) != 0 {
        return 1;
    }
    if c < 0x300 {
        return 0;
    }
    if (c >= 0x901) && (c <= 0xdf7) {
        if (c & 0x7f) < 0x64 {
            return 1;
        }
        if lookupwchar(a0(&raw mut extra_indic_alphas), c as i32) != 0 {
            return 1;
        }
        if (c >= 0xd7a) && (c <= 0xd7f) {
            return 1;
        }
        return 0;
    }
    if (c >= 0x5b0) && (c <= 0x5c2) {
        return 1;
    }
    if c == 0x0605 {
        return 1;
    }
    if (c == 0x670) || ((c >= 0x64b) && (c <= 0x65e)) {
        return 1;
    }
    if (c >= 0x300) && (c <= 0x36f) {
        return 1;
    }
    if (c >= 0xf40) && (c <= 0xfbc) {
        return 1;
    }
    if (c >= 0x1100) && (c <= 0x11ff) {
        return 1;
    }
    if (c >= 0x2800) && (c <= 0x28ff) {
        return 1;
    }
    if (c > 0x3040) && (c <= 0xa700) {
        return 1;
    }
    return 0;
}

/// common.cpp:233
pub unsafe fn IsBracket(mut c: i32) -> i32 {
    if (c >= 0x2014) && (c <= 0x201f) {
        return 1;
    }
    return lookupwchar(a0(&raw mut brackets), c);
}

/// common.cpp:240
pub unsafe fn IsDigit09(mut c: u32) -> i32 {
    if (c >= (b'0' as u32)) && (c <= (b'9' as u32)) {
        return 1;
    }
    return 0;
}

/// common.cpp:247
pub unsafe fn IsDigit(mut c: u32) -> i32 {
    if iswdigit_portable(c as u16) != 0 {
        return 1;
    }
    if (c >= 0x966) && (c <= 0x96f) {
        return 1;
    }
    return 0;
}

/// common.cpp:258
pub unsafe fn IsSpace(mut c: u32) -> i32 {
    if c == 0 {
        return 0;
    }
    if (c >= 0x2500) && (c < 0x25a0) {
        return 1;
    }
    if (c >= 0xfff9) && (c <= 0xffff) {
        return 1;
    }
    return iswspace_portable(c as u16);
}

/// common.cpp:269
pub unsafe fn isspace2(mut c: u32) -> i32 {
    if ((c & 0xff) == 0) || (c > (b' ' as u32)) {
        return 0;
    }
    return 1;
}

/// common.cpp:277
pub unsafe fn is_str_totally_null(mut str: *mut i8, mut size: i32) -> i32 {
    return ((((*str) as i32) == 0) && (memcmp(str as *mut u8, str.offset(1) as *mut u8, (size - 1) as u64) == 0)) as i32;
}

/// common.cpp:285
pub unsafe fn Read4Bytes(mut f: *mut structFileInMemory) -> i32 {
    let mut ix: i32 = 0;
    let mut acc: i32 = 0;
    ix = 0;
    while ix < 4 {
        let mut c: u8 = 0;
        c = (FileInMemory_fgetc(f) & 0xff) as u8;
        acc += (c as i32) << (ix * 8);
        ix += 1;
    }
    return acc;
}

/// common.cpp:299
pub unsafe fn StringToWord(mut string: *mut i8) -> u32 {
    let mut ix: i32 = 0;
    let mut c: u8 = 0;
    let mut word: u32 = 0;
    if string.is_null() {
        return 0;
    }
    word = 0;
    ix = 0;
    'l1: while ix < 4 {
        if ((*string.offset(ix as isize)) as i32) == 0 {
            break 'l1;
        }
        c = (*string.offset(ix as isize)) as u8;
        word |= ((c as i32) << (ix * 8)) as u32;
        ix += 1;
    }
    return word;
}

/// common.cpp:318
pub unsafe fn towlower2(mut c: u32, mut trans: *mut Translator) -> i32 {
    if (c == (b'I' as u32)) && ((*trans).langopts.dotless_i != 0) {
        return 0x131;
    }
    return ucd_tolower(c) as i32;
}

/// common.cpp:329
pub unsafe fn espeak_rand(mut min: i32, mut max: i32) -> i32 {
    espeak_rand_state = (((espeak_rand_state as u64).wrapping_mul(1103515245)).wrapping_add(12345) % 0x7fffffff) as u32;
    let mut res: i32 = espeak_rand_state as i32;
    return (res % ((max - min) + 1)) - min;
}

/// common.cpp:338
pub unsafe fn espeak_srand(mut seed: i32) {
    espeak_rand_state = seed as u32;
    espeak_rand(0, 1);
}

/// common.cpp:346
pub unsafe fn espeak_ng_SetRandSeed(mut seed: i32) -> i32 {
    espeak_srand(seed);
    return ENS_OK;
}
