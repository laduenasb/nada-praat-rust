// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/soundicon.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2015 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2015-2017 Reece H. Dunn
//! Copyright (C) 2021 Juho Hiltunen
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
#[allow(unused_imports)] use super::speech::*;
#[allow(unused_imports)] use super::ssml::*;
#[allow(unused_imports)] use super::synthdata::*;
#[allow(unused_imports)] use super::synthesize::*;
#[allow(unused_imports)] use super::tr_languages::*;
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;


pub static mut n_soundicon_tab: i32 = 0;
pub static mut soundicon_tab: [SOUND_ICON; 80] = [zeroed(); 80];

/// soundicon.cpp:49
unsafe fn LoadSoundFile(mut fname: *mut i8, mut index: i32, mut context: *mut *mut espeak_ng_ERROR_CONTEXT_) -> i32 {
    let mut f: *mut structFileInMemory = null_mut();
    let mut p: *mut u8 = null_mut();
    let mut length: i32 = 0;
    let mut fname_temp: [i8; 100] = [0; 100];
    let mut fname2: [i8; 283] = [0; 283];
    if fname.is_null() {
        fname = (*a0(&raw mut soundicon_tab).offset(index as isize)).filename;
    }
    if fname.is_null() {
        return EINVAL;
    }
    if ((*fname.offset(0)) as i32) != (b'/' as i32) {
        sprintf(a0(&raw mut fname2), c!("%s%csoundicons%c%s"), &[arg_(a0(&raw mut path_home)), V::I(PATHSEP as i64), V::I(PATHSEP as i64), arg_(fname)]);
        fname = a0(&raw mut fname2);
    }
    fname_temp[0] = 0;
    f = null_mut();
    if !({ let v_: *mut structFileInMemory = FileInMemorySet_fopen(theEspeakPraatFileInMemorySet(), fname, c!("rb")); f = v_; v_ }).is_null() {
        let mut ix: i32 = 0;
        let mut header: [i32; 3] = [0; 3];
        if FileInMemory_fseek(f, 20, SEEK_SET) == (-1) {
            let mut error: i32 = errno;
            FileInMemory_fclose(f);
            return create_file_error_context(context, error, fname);
        }
        ix = 0;
        while ix < 3 {
            *a0(&raw mut header).offset(ix as isize) = Read4Bytes(f);
            ix += 1;
        }
        if ((header[0] != 0x10001) || (header[1] != samplerate)) || (header[2] != (samplerate * 2)) {
            FileInMemory_fclose(f);
            f = null_mut();
            strcpy(a0(&raw mut fname_temp), tmpnam(null_mut()));
            fname = a0(&raw mut fname_temp);
        }
    }
    if f.is_null() {
        f = FileInMemorySet_fopen(theEspeakPraatFileInMemorySet(), fname, c!("rb"));
        if f.is_null() {
            return create_file_error_context(context, errno, fname);
        }
    }
    length = GetFileLength(fname);
    if length < 0 {
        FileInMemory_fclose(f);
        return create_file_error_context(context, -length, fname);
    }
    if FileInMemory_fseek(f, 0, SEEK_SET) == (-1) {
        let mut error: i32 = errno;
        FileInMemory_fclose(f);
        return create_file_error_context(context, error, fname);
    }
    if ({ let v_: *mut u8 = realloc((*a0(&raw mut soundicon_tab).offset(index as isize)).data as *mut u8, length as u64) as *mut u8; p = v_; v_ }).is_null() {
        FileInMemory_fclose(f);
        return ENOMEM;
    }
    if FileInMemory_fread(p as *mut u8, 1, length as u64, f) != (length as u64) {
        let mut error: i32 = errno;
        FileInMemory_fclose(f);
        if fname_temp[0] != 0 {
            remove(a0(&raw mut fname_temp));
        }
        free(p as *mut u8);
        return create_file_error_context(context, error, fname);
    }
    FileInMemory_fclose(f);
    if fname_temp[0] != 0 {
        remove(a0(&raw mut fname_temp));
    }
    length = ((((*p.offset(40)) as i32) | (((*p.offset(41)) as i32) << 8)) | (((*p.offset(42)) as i32) << 16)) | (((*p.offset(43)) as i32) << 24);
    (*a0(&raw mut soundicon_tab).offset(index as isize)).length = length / 2;
    (*a0(&raw mut soundicon_tab).offset(index as isize)).data = p as *mut i8;
    return ENS_OK;
}

/// soundicon.cpp:145
pub unsafe fn LookupSoundicon(mut c: i32) -> i32 {
    let mut ix: i32 = 0;
    ix = 0;
    while ix < n_soundicon_tab {
        if (*a0(&raw mut soundicon_tab).offset(ix as isize)).name == c {
            if (*a0(&raw mut soundicon_tab).offset(ix as isize)).length == 0 {
                if LoadSoundFile(null_mut(), ix, null_mut()) != ENS_OK {
                    return -1;
                }
            }
            return ix;
        }
        ix += 1;
    }
    return -1;
}

/// soundicon.cpp:163
pub unsafe fn LoadSoundFile2(mut fname: *mut i8) -> i32 {
    let mut ix: i32 = 0;
    ix = 0;
    while ix < n_soundicon_tab {
        if (!((*a0(&raw mut soundicon_tab).offset(ix as isize)).filename).is_null()) && (strcmp(fname, (*a0(&raw mut soundicon_tab).offset(ix as isize)).filename) == 0) {
            if (*a0(&raw mut soundicon_tab).offset(ix as isize)).length == 0 {
                if LoadSoundFile(null_mut(), ix, null_mut()) != ENS_OK {
                    return -1;
                }
            }
            return ix;
        }
        ix += 1;
    }
    if LoadSoundFile(fname, n_soundicon_tab, null_mut()) != ENS_OK {
        return -1;
    }
    (*a0(&raw mut soundicon_tab).offset(n_soundicon_tab as isize)).filename = realloc((*a0(&raw mut soundicon_tab).offset(n_soundicon_tab as isize)).filename as *mut u8, (strlen(fname)).wrapping_add(1)) as *mut i8;
    strcpy((*a0(&raw mut soundicon_tab).offset(n_soundicon_tab as isize)).filename, fname);
    n_soundicon_tab += 1;
    return n_soundicon_tab - 1;
}
