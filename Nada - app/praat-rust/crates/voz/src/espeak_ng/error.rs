// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/error.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2016 Reece H. Dunn
use super::apoyo::*;
use super::tipos::*;
#[allow(unused_imports)] use super::case::*;
#[allow(unused_imports)] use super::categories::*;
#[allow(unused_imports)] use super::common::*;
#[allow(unused_imports)] use super::compiledict::*;
#[allow(unused_imports)] use super::dictionary::*;
#[allow(unused_imports)] use super::encoding::*;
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




/// error.cpp:33
pub unsafe fn create_file_error_context(mut context: *mut *mut espeak_ng_ERROR_CONTEXT_, mut status: i32, mut filename: *mut i8) -> i32 {
    if !context.is_null() {
        if !(*context).is_null() {
            free((*(*context)).name as *mut u8);
        } else {
            *context = malloc(size_of::<espeak_ng_ERROR_CONTEXT_>() as u64) as *mut espeak_ng_ERROR_CONTEXT_;
            if (*context).is_null() {
                return ENOMEM;
            }
        }
        (*(*context)).type_ = ERROR_CONTEXT_FILE;
        (*(*context)).name = strdup(filename);
        (*(*context)).version = 0;
        (*(*context)).expected_version = 0;
    }
    return status;
}

/// error.cpp:54
pub unsafe fn create_version_mismatch_error_context(mut context: *mut *mut espeak_ng_ERROR_CONTEXT_, mut path_home_: *mut i8, mut version: i32, mut expected_version: i32) -> i32 {
    if !context.is_null() {
        if !(*context).is_null() {
            free((*(*context)).name as *mut u8);
        } else {
            *context = malloc(size_of::<espeak_ng_ERROR_CONTEXT_>() as u64) as *mut espeak_ng_ERROR_CONTEXT_;
            if (*context).is_null() {
                return ENOMEM;
            }
        }
        (*(*context)).type_ = ERROR_CONTEXT_VERSION;
        (*(*context)).name = strdup(path_home_);
        (*(*context)).version = version;
        (*(*context)).expected_version = expected_version;
    }
    return ENS_VERSION_MISMATCH;
}

/// error.cpp:78
pub unsafe fn espeak_ng_ClearErrorContext(mut context: *mut *mut espeak_ng_ERROR_CONTEXT_) {
    if (!context.is_null()) && (!(*context).is_null()) {
        free((*(*context)).name as *mut u8);
        free((*context) as *mut u8);
        *context = null_mut();
    }
}

/// error.cpp:88
pub unsafe fn espeak_ng_GetStatusCodeMessage(mut status: i32, mut buffer: *mut i8, mut length: u64) {
    match status {
        ENS_COMPILE_ERROR => {
            strncpy0(buffer, c!("Compile error"), length as i32);
        }
        ENS_VERSION_MISMATCH => {
            strncpy0(buffer, c!("Wrong version of espeak-ng-data"), length as i32);
        }
        ENS_FIFO_BUFFER_FULL => {
            strncpy0(buffer, c!("The FIFO buffer is full"), length as i32);
        }
        ENS_NOT_INITIALIZED => {
            strncpy0(buffer, c!("The espeak-ng library has not been initialized"), length as i32);
        }
        ENS_AUDIO_ERROR => {
            strncpy0(buffer, c!("Cannot initialize the audio device"), length as i32);
        }
        ENS_VOICE_NOT_FOUND => {
            strncpy0(buffer, c!("The specified espeak-ng voice does not exist"), length as i32);
        }
        ENS_MBROLA_NOT_FOUND => {
            strncpy0(buffer, c!("Could not load the mbrola.dll file"), length as i32);
        }
        ENS_MBROLA_VOICE_NOT_FOUND => {
            strncpy0(buffer, c!("Could not load the specified mbrola voice file"), length as i32);
        }
        ENS_EVENT_BUFFER_FULL => {
            strncpy0(buffer, c!("The event buffer is full"), length as i32);
        }
        ENS_NOT_SUPPORTED => {
            strncpy0(buffer, c!("The requested functionality has not been built into espeak-ng"), length as i32);
        }
        ENS_UNSUPPORTED_PHON_FORMAT => {
            strncpy0(buffer, c!("The phoneme file is not in a supported format"), length as i32);
        }
        ENS_NO_SPECT_FRAMES => {
            strncpy0(buffer, c!("The spectral file does not contain any frame data"), length as i32);
        }
        ENS_EMPTY_PHONEME_MANIFEST => {
            strncpy0(buffer, c!("The phoneme manifest file does not contain any phonemes"), length as i32);
        }
        ENS_UNKNOWN_PHONEME_FEATURE => {
            strncpy0(buffer, c!("The phoneme feature is not recognised"), length as i32);
        }
        ENS_UNKNOWN_TEXT_ENCODING => {
            strncpy0(buffer, c!("The text encoding is not supported"), length as i32);
        }
        _ => {
            if (status & ENS_GROUP_MASK) == ENS_GROUP_ERRNO {
                strerror_s(buffer, length, status);
            } else {
                snprintf(buffer, length, c!("Unspecified error 0x%x"), &[V::I(status as i64)]);
            }
        }
    }
}
