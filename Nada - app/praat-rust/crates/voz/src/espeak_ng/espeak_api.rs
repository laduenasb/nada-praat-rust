// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/espeak_api.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2013 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2016 Reece H. Dunn
use super::apoyo::*;
use super::tipos::*;
#[allow(unused_imports)] use super::case::*;
#[allow(unused_imports)] use super::categories::*;
#[allow(unused_imports)] use super::common::*;
#[allow(unused_imports)] use super::compiledict::*;
#[allow(unused_imports)] use super::dictionary::*;
#[allow(unused_imports)] use super::encoding::*;
#[allow(unused_imports)] use super::error::*;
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




/// espeak_api.cpp:35
unsafe fn status_to_espeak_error(mut status: i32) -> i32 {
    match status {
        ENS_OK => {
            return EE_OK;
        }
        ENS_SPEECH_STOPPED => {
            return EE_OK;
        }
        ENS_VOICE_NOT_FOUND => {
            return EE_NOT_FOUND;
        }
        ENS_MBROLA_NOT_FOUND => {
            return EE_NOT_FOUND;
        }
        ENS_MBROLA_VOICE_NOT_FOUND => {
            return EE_NOT_FOUND;
        }
        ENS_FIFO_BUFFER_FULL => {
            return EE_BUFFER_FULL;
        }
        _ => {
            return EE_INTERNAL_ERROR;
        }
    }
    0
}

/// espeak_api.cpp:86
pub unsafe fn espeak_Synth(mut text: *mut u8, mut size: u64, mut position: u32, mut position_type: i32, mut end_position: u32, mut flags: u32, mut unique_identifier: *mut u32, mut user_data: *mut u8) -> i32 {
    return status_to_espeak_error(espeak_ng_Synthesize(text, size, position, position_type, end_position, flags, unique_identifier, user_data));
}

/// espeak_api.cpp:95
pub unsafe fn espeak_Synth_Mark(mut text: *mut u8, mut size: u64, mut index_mark: *mut i8, mut end_position: u32, mut flags: u32, mut unique_identifier: *mut u32, mut user_data: *mut u8) -> i32 {
    return status_to_espeak_error(espeak_ng_SynthesizeMark(text, size, index_mark, end_position, flags, unique_identifier, user_data));
}

/// espeak_api.cpp:105
pub unsafe fn espeak_Key(mut key_name: *mut i8) -> i32 {
    return status_to_espeak_error(espeak_ng_SpeakKeyName(key_name));
}

/// espeak_api.cpp:110
pub unsafe fn espeak_Char(mut character: u16) -> i32 {
    return status_to_espeak_error(espeak_ng_SpeakCharacter(character));
}

/// espeak_api.cpp:115
pub unsafe fn espeak_SetParameter(mut parameter: i32, mut value: i32, mut relative: i32) -> i32 {
    return status_to_espeak_error(espeak_ng_SetParameter(parameter, value, relative));
}

/// espeak_api.cpp:120
pub unsafe fn espeak_SetPunctuationList(mut punctlist: *mut u16) -> i32 {
    return status_to_espeak_error(espeak_ng_SetPunctuationList(punctlist));
}

/// espeak_api.cpp:125
pub unsafe fn espeak_SetVoiceByName(mut name: *mut i8) -> i32 {
    return status_to_espeak_error(espeak_ng_SetVoiceByName(name));
}

/// espeak_api.cpp:137
pub unsafe fn espeak_SetVoiceByProperties(mut voice_selector: *mut espeak_VOICE) -> i32 {
    return status_to_espeak_error(espeak_ng_SetVoiceByProperties(voice_selector));
}

/// espeak_api.cpp:142
pub unsafe fn espeak_Cancel() -> i32 {
    return status_to_espeak_error(espeak_ng_Cancel());
}

/// espeak_api.cpp:147
pub unsafe fn espeak_Synchronize() -> i32 {
    return status_to_espeak_error(espeak_ng_Synchronize());
}

/// espeak_api.cpp:152
pub unsafe fn espeak_Terminate() -> i32 {
    return status_to_espeak_error(espeak_ng_Terminate());
}
