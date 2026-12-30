// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/speech.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2013 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2013-2017 Reece H. Dunn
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
#[allow(unused_imports)] use super::ssml::*;
#[allow(unused_imports)] use super::synthdata::*;
#[allow(unused_imports)] use super::synthesize::*;
#[allow(unused_imports)] use super::tr_languages::*;
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;


static mut outbuf: *mut u8 = null_mut();
static mut outbuf_size: i32 = 0;
static mut out_start: *mut u8 = null_mut();
pub static mut event_list: *mut espeak_EVENT = null_mut();
static mut event_list_ix: i32 = 0;
static mut n_event_list: i32 = 0;
static mut count_samples: i32 = 0;
static mut my_unique_identifier: u32 = 0;
static mut my_user_data: *mut u8 = null_mut();
static mut my_mode: i32 = ENOUTPUT_MODE_SYNCHRONOUS;
static mut out_samplerate: i32 = 0;
static mut voice_samplerate: i32 = 22050;
static mut min_buffer_length: i32 = 60;
static mut err: i32 = ENS_OK;
static mut synth_callback: Option<unsafe fn(*mut i16, i32, *mut espeak_EVENT) -> i32> = None;
pub static mut path_home: [i8; 230] = [0; 230];
pub static mut param_defaults: [i32; 15] = [0, espeakRATE_NORMAL, 100, 50, 50, 0, 0, 0, 0, 0, 100, 0, 0, 0, 0];
static mut version_string: [i8; 9] = [49, 46, 53, 50, 45, 100, 101, 118, 0];

/// speech.cpp:94
pub unsafe fn cancel_audio() {

}

/// speech.cpp:103
unsafe fn dispatch_audio(mut outbuff: *mut i16, mut length: i32, mut event: *mut espeak_EVENT) -> i32 {
    let mut a_wave_can_be_played: i32 = 1;
    match my_mode {
        ENOUTPUT_MODE_SPEAK_AUDIO | 3 => {
            let mut event_type: i32 = 0;
            if !event.is_null() {
                event_type = (*event).type_;
            }
            if event_type == espeakEVENT_SAMPLERATE {
                voice_samplerate = (*event).id.number;
                if out_samplerate != voice_samplerate {
                    out_samplerate = voice_samplerate;
                }
            }
        }
        0 => {
            if synth_callback.is_some() {
                synth_callback.unwrap()(outbuff, length, event);
            }
        }
        _ => {}
    }
    return (a_wave_can_be_played == 0) as i32;
}

/// speech.cpp:197
unsafe fn create_events(mut outbuff: *mut i16, mut length: i32, mut eventList: *mut espeak_EVENT) -> i32 {
    let mut finished: i32 = 0;
    let mut i: i32 = 0;
    loop {
        let mut event: *mut espeak_EVENT = null_mut();
        if event_list_ix == 0 {
            event = null_mut();
        } else {
            event = eventList.offset(i as isize);
        }
        finished = dispatch_audio(outbuff, length, event);
        length = 0;
        i += 1;
        if !((i < event_list_ix) && (finished == 0)) { break; }
    }
    return finished;
}

/// speech.cpp:269
pub unsafe fn espeak_ng_InitializeOutput(mut output_mode: i32, mut buffer_length: i32, mut device: *mut i8) -> i32 {
    my_mode = output_mode;
    out_samplerate = 0;
    if buffer_length < min_buffer_length {
        buffer_length = min_buffer_length;
    }
    let mut millisamples: i32 = buffer_length * samplerate;
    outbuf_size = ((millisamples + 1000) - (millisamples % 1000)) / 500;
    out_start = realloc(outbuf as *mut u8, outbuf_size as u64) as *mut u8;
    if out_start.is_null() {
        return ENOMEM;
    } else {
        outbuf = out_start;
    }
    n_event_list = ((buffer_length * 200) / 1000) + 20;
    let mut new_event_list: *mut espeak_EVENT = realloc(event_list as *mut u8, (size_of::<espeak_EVENT>() as u64).wrapping_mul(n_event_list as u64)) as *mut espeak_EVENT;
    if new_event_list.is_null() {
        return ENOMEM;
    }
    event_list = new_event_list;
    return ENS_OK;
}

/// speech.cpp:311
pub unsafe fn espeak_ng_InitializePath(mut path: *mut i8) {
    Melder_assert(path.is_null());
    strcpy(a0(&raw mut path_home), c!("./data"));
}

/// speech.cpp:370
pub unsafe fn espeak_ng_Initialize(mut context: *mut *mut espeak_ng_ERROR_CONTEXT_) -> i32 {
    let mut param: i32 = 0;
    let mut srate: i32 = 22050;
    let mut result: i32 = LoadPhData(&raw mut srate, context);
    if result != ENS_OK {
        return result;
    }
    WavegenInit(srate, 0);
    LoadConfig();
    let mut current_voice_selected: *mut espeak_VOICE = espeak_GetCurrentVoice();
    memset(current_voice_selected as *mut u8, 0, size_of::<espeak_VOICE>() as u64);
    SetVoiceStack(null_mut(), c!(""));
    SynthesizeInit();
    InitNamedata();
    VoiceReset(0);
    param = 0;
    while param < N_SPEECH_PARAM {
        *(a0(&raw mut param_stack[0].parameter)).offset(param as isize) = ({ let v_: i32 = *a0(&raw mut param_defaults).offset(param as isize); *a0(&raw mut saved_parameters).offset(param as isize) = v_; v_ });
        param += 1;
    }
    SetParameter(espeakRATE, espeakRATE_NORMAL, 0);
    SetParameter(espeakVOLUME, 100, 0);
    SetParameter(espeakCAPITALS, option_capitals, 0);
    SetParameter(espeakPUNCTUATION, option_punctuation, 0);
    SetParameter(espeakWORDGAP, 0, 0);
    option_phonemes = 0;
    option_phoneme_events = 0;
    espeak_srand(time(null_mut()) as i32);
    return ENS_OK;
}

/// speech.cpp:430
pub unsafe fn espeak_ng_SetPhonemeEvents(mut enable: i32, mut ipa: i32) -> i32 {
    option_phoneme_events = 0;
    if enable != 0 {
        option_phoneme_events |= espeakINITIALIZE_PHONEME_EVENTS;
        if ipa != 0 {
            option_phoneme_events |= espeakINITIALIZE_PHONEME_IPA;
        }
    }
    return ENS_OK;
}

/// speech.cpp:441
pub unsafe fn espeak_ng_GetSampleRate() -> i32 {
    return samplerate;
}

/// speech.cpp:448
unsafe fn Synthesize(mut unique_identifier: u32, mut text: *mut u8, mut flags: i32) -> i32 {
    let mut length: i32 = 0;
    let mut finished: i32 = 0;
    if outbuf.is_null() || event_list.is_null() {
        return ENS_NOT_INITIALIZED;
    }
    option_ssml = flags & espeakSSML;
    option_phoneme_input = flags & espeakPHONEMES;
    option_endpause = flags & espeakENDPAUSE;
    count_samples = 0;
    let mut status: i32 = 0;
    if translator.is_null() {
        status = espeak_ng_SetVoiceByName(c!("en"));
        if status != ENS_OK {
            return status;
        }
    }
    if p_decoder.is_null() {
        p_decoder = create_text_decoder();
    }
    status = text_decoder_decode_string_multibyte(p_decoder, text, (*translator).encoding, flags);
    if status != ENS_OK {
        return status;
    }
    SpeakNextClause(0);
    loop {
        out_ptr = outbuf;
        out_end = outbuf.offset(outbuf_size as isize);
        event_list_ix = 0;
        WavegenFill();
        length = (dif(out_ptr, outbuf) / 2) as i32;
        count_samples += length;
        (*event_list.offset(event_list_ix as isize)).type_ = espeakEVENT_LIST_TERMINATED;
        (*event_list.offset(event_list_ix as isize)).unique_identifier = unique_identifier;
        (*event_list.offset(event_list_ix as isize)).user_data = my_user_data;
        if (my_mode & ENOUTPUT_MODE_SPEAK_AUDIO) == ENOUTPUT_MODE_SPEAK_AUDIO {
            finished = create_events(outbuf as *mut i16, length, event_list);
            if finished < 0 {
                return ENS_AUDIO_ERROR;
            }
        } else if synth_callback.is_some() {
            finished = synth_callback.unwrap()(outbuf as *mut i16, length, event_list);
        }
        if finished != 0 {
            SpeakNextClause(2);
            return ENS_SPEECH_STOPPED;
        }
        if Generate(a0(&raw mut phoneme_list), &raw mut n_phoneme_list, true) == 0 {
            if WcmdqUsed() == 0 {
                (*event_list.offset(0)).type_ = espeakEVENT_LIST_TERMINATED;
                (*event_list.offset(0)).unique_identifier = my_unique_identifier;
                (*event_list.offset(0)).user_data = my_user_data;
                if SpeakNextClause(1) == 0 {
                    finished = 0;
                    if (my_mode & ENOUTPUT_MODE_SPEAK_AUDIO) == ENOUTPUT_MODE_SPEAK_AUDIO {
                        if dispatch_audio(null_mut(), 0, null_mut()) < 0 {
                            return ENS_AUDIO_ERROR;
                        }
                    } else if synth_callback.is_some() {
                        finished = synth_callback.unwrap()(null_mut(), 0, event_list);
                    }
                    if finished != 0 {
                        SpeakNextClause(2);
                        return ENS_SPEECH_STOPPED;
                    }
                    return ENS_OK;
                }
            }
        }
    }
    0
}

/// speech.cpp:529
pub unsafe fn MarkerEvent(mut type_: i32, mut char_position: u32, mut value: i32, mut value2: i32, mut outptr: *mut u8) {
    let mut ep: *mut espeak_EVENT = null_mut();
    let mut time: f64 = 0.0;
    if event_list.is_null() || (event_list_ix >= (n_event_list - 2)) {
        return;
    }
    ep = event_list.offset(post(&raw mut event_list_ix, 1) as isize);
    (*ep).type_ = type_;
    (*ep).unique_identifier = my_unique_identifier;
    (*ep).user_data = my_user_data;
    (*ep).text_position = (char_position & 0xffffff) as i32;
    (*ep).length = (char_position >> 24) as i32;
    static mut mbrola_delay: i32 = 0;
    time = (((((count_samples + mbrola_delay) as i64) + (dif(outptr, out_start) / 2)) as f64) * 1000.0) / (samplerate as f64);
    (*ep).audio_position = d2i32(time);
    (*ep).sample = (((count_samples + mbrola_delay) as i64) + (dif(outptr, out_start) / 2)) as i32;
    if (type_ == espeakEVENT_MARK) || (type_ == espeakEVENT_PLAY) {
        (*ep).id.name = namedata.offset(value as isize);
    } else if type_ == espeakEVENT_PHONEME {
        let mut p: *mut i32 = null_mut();
        p = a0(&raw mut (*ep).id.string) as *mut i32;
        *p.offset(0) = value;
        *p.offset(1) = value2;
    } else {
        (*ep).id.number = value;
    }
}

/// speech.cpp:576
pub unsafe fn sync_espeak_Synth(mut unique_identifier: u32, mut text: *mut u8, mut position: u32, mut position_type: i32, mut end_position: u32, mut flags: u32, mut user_data: *mut u8) -> i32 {
    InitText(flags as i32);
    my_unique_identifier = unique_identifier;
    my_user_data = user_data;
    {
        let mut i: i32 = 0;
        while i < N_SPEECH_PARAM {
            *a0(&raw mut saved_parameters).offset(i as isize) = *(a0(&raw mut param_stack[0].parameter)).offset(i as isize);
            i += 1;
        }
    }
    match position_type {
        POS_CHARACTER => {
            skip_characters = position as i32;
        }
        POS_WORD => {
            skip_words = position as i32;
        }
        POS_SENTENCE => {
            skip_sentences = position as i32;
        }
        _ => {}
    }
    if ((skip_characters != 0) || (skip_words != 0)) || (skip_sentences != 0) {
        skipping_text = true;
    }
    end_character_position = end_position as i32;
    let mut aStatus: i32 = Synthesize(unique_identifier, text, flags as i32);
    return aStatus;
}

/// speech.cpp:619
pub unsafe fn sync_espeak_Synth_Mark(mut unique_identifier: u32, mut text: *mut u8, mut index_mark: *mut i8, mut end_position: u32, mut flags: u32, mut user_data: *mut u8) -> i32 {
    InitText(flags as i32);
    my_unique_identifier = unique_identifier;
    my_user_data = user_data;
    if !index_mark.is_null() {
        strncpy0(a0(&raw mut skip_marker), index_mark, (size_of::<[i8; 50]>() as u64) as i32);
        skipping_text = true;
    }
    end_character_position = end_position as i32;
    return Synthesize(unique_identifier, text, (flags | (espeakSSML as u32)) as i32);
}

/// speech.cpp:638
unsafe fn sync_espeak_Char(mut character: u16) -> i32 {
    let mut buf: [i8; 80] = [0; 80];
    my_unique_identifier = 0;
    my_user_data = null_mut();
    sprintf(a0(&raw mut buf), c!("<say-as interpret-as=\"tts:char\">&#%d;</say-as>"), &[V::I(character as i64)]);
    return Synthesize(0, a0(&raw mut buf) as *mut u8, espeakSSML);
}

/// speech.cpp:650
unsafe fn sync_espeak_Key(mut key: *mut i8) -> i32 {
    let mut letter: i32 = 0;
    let mut ix: i32 = 0;
    ix = utf8_in(&raw mut letter, key);
    if ((*key.offset(ix as isize)) as i32) == 0 {
        return sync_espeak_Char(letter as u16);
    }
    my_unique_identifier = 0;
    my_user_data = null_mut();
    return Synthesize(0, key as *mut u8, 0);
}

/// speech.cpp:666
unsafe fn sync_espeak_SetPunctuationList(mut punctlist: *mut u16) {
    my_unique_identifier = 0;
    my_user_data = null_mut();
    option_punctlist[0] = 0;
    if !punctlist.is_null() {
        wcsncpy(a0(&raw mut option_punctlist), punctlist, N_PUNCTLIST as u64);
        *a0(&raw mut option_punctlist).offset((N_PUNCTLIST - 1) as isize) = 0;
    }
}

/// speech.cpp:682
pub unsafe fn espeak_SetSynthCallback(mut SynthCallback: Option<unsafe fn(*mut i16, i32, *mut espeak_EVENT) -> i32>) {
    synth_callback = SynthCallback;
}

/// speech.cpp:690
pub unsafe fn espeak_ng_Synthesize(mut text: *mut u8, mut size: u64, mut position: u32, mut position_type: i32, mut end_position: u32, mut flags: u32, mut unique_identifier: *mut u32, mut user_data: *mut u8) -> i32 {
    let mut temp_identifier: u32 = 0;
    if unique_identifier.is_null() {
        unique_identifier = &raw mut temp_identifier;
    }
    *unique_identifier = 0;
    if (my_mode & ENOUTPUT_MODE_SYNCHRONOUS) != 0 {
        return sync_espeak_Synth(0, text, position, position_type, end_position, flags, user_data);
    }
    return sync_espeak_Synth(0, text, position, position_type, end_position, flags, user_data);
}

/// speech.cpp:737
pub unsafe fn espeak_ng_SynthesizeMark(mut text: *mut u8, mut size: u64, mut index_mark: *mut i8, mut end_position: u32, mut flags: u32, mut unique_identifier: *mut u32, mut user_data: *mut u8) -> i32 {
    let mut temp_identifier: u32 = 0;
    if unique_identifier.is_null() {
        unique_identifier = &raw mut temp_identifier;
    }
    *unique_identifier = 0;
    if (my_mode & ENOUTPUT_MODE_SYNCHRONOUS) != 0 {
        return sync_espeak_Synth_Mark(0, text, index_mark, end_position, flags, user_data);
    }
    return sync_espeak_Synth_Mark(0, text, index_mark, end_position, flags, user_data);
}

/// speech.cpp:787
pub unsafe fn espeak_ng_SpeakKeyName(mut key_name: *mut i8) -> i32 {
    if (my_mode & ENOUTPUT_MODE_SYNCHRONOUS) != 0 {
        return sync_espeak_Key(key_name);
    }
    return sync_espeak_Key(key_name);
}

/// speech.cpp:805
pub unsafe fn espeak_ng_SpeakCharacter(mut character: u16) -> i32 {
    return sync_espeak_Char(character);
}

/// speech.cpp:823
pub unsafe fn espeak_GetParameter(mut parameter: i32, mut current: i32) -> i32 {
    if current != 0 {
        return *(a0(&raw mut param_stack[0].parameter)).offset(parameter as isize);
    }
    return *a0(&raw mut param_defaults).offset(parameter as isize);
}

/// speech.cpp:831
pub unsafe fn espeak_ng_SetParameter(mut parameter: i32, mut value: i32, mut relative: i32) -> i32 {
    return SetParameter(parameter, value, relative);
}

/// speech.cpp:848
pub unsafe fn espeak_ng_SetPunctuationList(mut punctlist: *mut u16) -> i32 {
    sync_espeak_SetPunctuationList(punctlist);
    return ENS_OK;
}

/// speech.cpp:869
pub unsafe fn espeak_SetPhonemeTrace(mut phonememode: i32, mut stream: *mut FILE_) {
    option_phonemes = phonememode;
    f_trans = stream;
    if stream.is_null() {
        f_trans = null_mut();
    }
}

/// speech.cpp:890
pub unsafe fn espeak_TextToPhonemes(mut textptr: *mut *mut u8, mut textmode: i32, mut phonememode: i32) -> *mut i8 {
    if p_decoder.is_null() {
        p_decoder = create_text_decoder();
    }
    if text_decoder_decode_string_multibyte(p_decoder, *textptr, (*translator).encoding, textmode) != ENS_OK {
        return null_mut();
    }
    TranslateClause(translator, null_mut(), null_mut());
    *textptr = text_decoder_get_buffer(p_decoder);
    return GetTranslatedPhonemeString(phonememode);
}

/// speech.cpp:910
pub unsafe fn espeak_ng_Cancel() -> i32 {
    embedded_value[EMBED_T as usize] = 0;
    {
        let mut i: i32 = 0;
        while i < N_SPEECH_PARAM {
            SetParameter(i, *a0(&raw mut saved_parameters).offset(i as isize), 0);
            i += 1;
        }
    }
    return ENS_OK;
}

/// speech.cpp:929
pub unsafe fn espeak_IsPlaying() -> i32 {
    return 0;
}

/// speech.cpp:938
pub unsafe fn espeak_ng_Synchronize() -> i32 {
    let mut berr: i32 = err;
    err = ENS_OK;
    return berr;
}

/// speech.cpp:949
pub unsafe fn espeak_ng_Terminate() -> i32 {
    if (my_mode & ENOUTPUT_MODE_SPEAK_AUDIO) == ENOUTPUT_MODE_SPEAK_AUDIO {
        out_samplerate = 0;
    }
    free(event_list as *mut u8);
    event_list = null_mut();
    free(outbuf as *mut u8);
    outbuf = null_mut();
    FreePhData();
    FreeVoiceList();
    DeleteTranslator(translator);
    translator = null_mut();
    if !p_decoder.is_null() {
        destroy_text_decoder(p_decoder);
        p_decoder = null_mut();
    }
    WavegenFini();
    return ENS_OK;
}

/// speech.cpp:989
pub unsafe fn espeak_Info(mut ptr_: *mut *mut i8) -> *mut i8 {
    if !ptr_.is_null() {
        *ptr_ = a0(&raw mut path_home);
    }
    return a0(&raw mut version_string);
}
