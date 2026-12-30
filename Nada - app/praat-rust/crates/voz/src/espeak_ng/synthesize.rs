// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/synthesize.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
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
#[allow(unused_imports)] use super::tr_languages::*;
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;

const N_FRAME_POOL: i32 = 170;
const N_VCOLOUR: i32 = 2;
const VOWEL_FRONT_LENGTH: i32 = 50;
const RMS_START: i32 = 28;
const RMS_GLOTTAL1: i32 = 35;
pub static mut n_phoneme_list: i32 = 0;
pub static mut phoneme_list: [PHONEME_LIST; 1001] = [zeroed(); 1001];
pub static mut speed: SPEED_FACTORS = zeroed();
static mut last_pitch_cmd: i32 = 0;
static mut last_amp_cmd: i32 = 0;
static mut last_frame: *mut frame_t = null_mut();
static mut last_wcmdq: i32 = 0;
static mut pitch_length: i32 = 0;
static mut amp_length: i32 = 0;
static mut modn_flags: i32 = 0;
static mut fmt_amplitude: i32 = 0;
static mut syllable_start: i32 = 0;
static mut syllable_end: i32 = 0;
static mut syllable_centre: i32 = 0;
static mut new_voice: *mut voice_t = null_mut();
static mut phoneme_callback: Option<unsafe fn(*mut i8) -> i32> = None;

/// synthesize.cpp:77
pub unsafe fn WordToString(mut buf: *mut i8, mut word: u32) -> *mut i8 {
    let mut ix: i32 = 0;
    ix = 0;
    while ix < 4 {
        *buf.offset(ix as isize) = (word >> (ix * 8)) as i8;
        ix += 1;
    }
    *buf.offset(4) = 0;
    return buf;
}

/// synthesize.cpp:88
pub unsafe fn SynthesizeInit() {
    last_pitch_cmd = 0;
    last_amp_cmd = 0;
    last_frame = null_mut();
    syllable_centre = -1;
}

/// synthesize.cpp:96
unsafe fn EndAmplitude() {
    if amp_length > 0 {
        if (*a0(&raw mut wcmdq).offset(last_amp_cmd as isize))[1] == 0 {
            (*a0(&raw mut wcmdq).offset(last_amp_cmd as isize))[1] = amp_length as i64;
        }
        amp_length = 0;
    }
}

/// synthesize.cpp:105
unsafe fn EndPitch(mut voice_break: i32) {
    if (pitch_length > 0) && (last_pitch_cmd >= 0) {
        if (*a0(&raw mut wcmdq).offset(last_pitch_cmd as isize))[1] == 0 {
            (*a0(&raw mut wcmdq).offset(last_pitch_cmd as isize))[1] = pitch_length as i64;
        }
        pitch_length = 0;
    }
    if voice_break != 0 {
        last_wcmdq = -1;
        last_frame = null_mut();
        syllable_end = wcmdq_tail;
        SmoothSpect();
        syllable_centre = -1;
    }
}

/// synthesize.cpp:123
unsafe fn DoAmplitude(mut amp: i32, mut amp_env: *mut u8) {
    let mut q: *mut i64 = null_mut();
    last_amp_cmd = wcmdq_tail;
    amp_length = 0;
    q = a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize)));
    *q.offset(0) = WCMD_AMPLITUDE as i64;
    *q.offset(1) = 0;
    *q.offset(2) = amp_env as i64;
    *q.offset(3) = amp as i64;
    WcmdqInc();
}

/// synthesize.cpp:138
unsafe fn DoPhonemeAlignment(mut pho: *mut i8, mut type_: i32) {
    (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[0] = WCMD_PHONEME_ALIGNMENT as i64;
    (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[1] = pho as i64;
    (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[2] = type_ as i64;
    WcmdqInc();
}

/// synthesize.cpp:146
unsafe fn DoPitch(mut env: *mut u8, mut pitch1: i32, mut pitch2: i32) {
    let mut q: *mut i64 = null_mut();
    EndPitch(0);
    if pitch1 == 255 {
        pitch1 = 55;
        pitch2 = 76;
        env = envelope_data[PITCHfall as usize];
    }
    last_pitch_cmd = wcmdq_tail;
    pitch_length = 0;
    if pitch2 < 0 {
        pitch2 = 0;
    }
    q = a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize)));
    *q.offset(0) = WCMD_PITCH as i64;
    *q.offset(1) = 0;
    *q.offset(2) = env as i64;
    *q.offset(3) = ((pitch1 << 16) + pitch2) as i64;
    WcmdqInc();
}

/// synthesize.cpp:172
pub unsafe fn PauseLength(mut pause: i32, mut control: i32) -> i32 {
    let mut len: u32 = 0;
    if control == 0 {
        if pause >= 200 {
            len = ((pause * speed.clause_pause_factor) / 256) as u32;
        } else {
            len = ((pause * speed.pause_factor) / 256) as u32;
        }
    } else {
        len = ((pause * speed.wav_factor) / 256) as u32;
    }
    if len < speed.min_pause {
        len = speed.min_pause;
    }
    return len as i32;
}

/// synthesize.cpp:189
unsafe fn DoPause(mut length: i32, mut control: i32) {
    let mut len: u32 = 0;
    if length == 0 {
        len = 0;
    } else {
        len = PauseLength(length, control) as u32;
        if len < 90000 {
            len = len.wrapping_mul(samplerate as u32) / 1000;
        } else {
            let mut srate2: i32 = samplerate / 25;
            len = len.wrapping_mul(srate2 as u32) / 40;
        }
    }
    EndPitch(1);
    (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[0] = WCMD_PAUSE as i64;
    (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[1] = len as i64;
    WcmdqInc();
    last_frame = null_mut();
    if fmt_amplitude != 0 {
        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[0] = WCMD_FMT_AMPLITUDE as i64;
        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[1] = ({ let v_: i32 = 0; fmt_amplitude = v_; v_ }) as i64;
        WcmdqInc();
    }
}

/// synthesize.cpp:224
unsafe fn DoSample2(mut index: i32, mut which: i32, mut std_length: i32, mut control: i32, mut length_mod: i32, mut amp: i32) -> i32 {
    let mut length: i32 = 0;
    let mut wav_length: i32 = 0;
    let mut wav_scale: i32 = 0;
    let mut min_length: i32 = 0;
    let mut x: i32 = 0;
    let mut len4: i32 = 0;
    let mut q: *mut i64 = null_mut();
    let mut p: *mut u8 = null_mut();
    index = index & 0x7fffff;
    p = wavefile_data.offset(index as isize);
    wav_scale = (*p.offset(2)) as i32;
    wav_length = ((*p.offset(1)) as i32) * 256;
    wav_length += (*p.offset(0)) as i32;
    if wav_length == 0 {
        return 0;
    }
    min_length = speed.min_sample_len;
    if wav_scale == 0 {
        min_length *= 2;
    }
    if std_length > 0 {
        std_length = (std_length * samplerate) / 1000;
        if wav_scale == 0 {
            std_length *= 2;
        }
        x = (min_length * std_length) / wav_length;
        if x > min_length {
            min_length = x;
        }
    } else {
        std_length = wav_length;
    }
    if length_mod > 0 {
        std_length = (std_length * length_mod) / 256;
    }
    length = (std_length * speed.wav_factor) / 256;
    if (control & pd_DONTLENGTHEN) != 0 {
        if length > std_length {
            length = std_length;
        }
    }
    if length < min_length {
        length = min_length;
    }
    if wav_scale == 0 {
        length /= 2;
        wav_length /= 2;
    }
    if amp < 0 {
        return length;
    }
    len4 = wav_length / 4;
    index += 4;
    if (which & 0x100) != 0 {
        last_wcmdq = wcmdq_tail;
        q = a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize)));
        *q.offset(0) = WCMD_WAVE2 as i64;
        *q.offset(1) = (length | (wav_length << 16)) as i64;
        *q.offset(2) = wavefile_data.offset(index as isize) as i64;
        *q.offset(3) = (wav_scale + (amp << 8)) as i64;
        WcmdqInc();
        return length;
    }
    if length > wav_length {
        x = len4 * 3;
        length -= x;
    } else {
        x = length;
        length = 0;
    }
    last_wcmdq = wcmdq_tail;
    q = a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize)));
    *q.offset(0) = WCMD_WAVE as i64;
    *q.offset(1) = x as i64;
    *q.offset(2) = wavefile_data.offset(index as isize) as i64;
    *q.offset(3) = (wav_scale + (amp << 8)) as i64;
    WcmdqInc();
    while length > (len4 * 3) {
        x = len4;
        if wav_scale == 0 {
            x *= 2;
        }
        last_wcmdq = wcmdq_tail;
        q = a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize)));
        *q.offset(0) = WCMD_WAVE as i64;
        *q.offset(1) = (len4 * 2) as i64;
        *q.offset(2) = wavefile_data.offset((index + x) as isize) as i64;
        *q.offset(3) = (wav_scale + (amp << 8)) as i64;
        WcmdqInc();
        length -= len4 * 2;
    }
    if length > 0 {
        x = wav_length - length;
        if wav_scale == 0 {
            x *= 2;
        }
        last_wcmdq = wcmdq_tail;
        q = a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize)));
        *q.offset(0) = WCMD_WAVE as i64;
        *q.offset(1) = length as i64;
        *q.offset(2) = wavefile_data.offset((index + x) as isize) as i64;
        *q.offset(3) = (wav_scale + (amp << 8)) as i64;
        WcmdqInc();
    }
    return length;
}

/// synthesize.cpp:353
pub unsafe fn DoSample3(mut phdata: *mut PHONEME_DATA, mut length_mod: i32, mut amp: i32) -> i32 {
    let mut amp2: i32 = 0;
    let mut len: i32 = 0;
    EndPitch(1);
    if amp == (-1) {
        amp2 = amp;
    } else {
        amp2 = (*phdata).sound_param[pd_WAV as usize];
        if amp2 == 0 {
            amp2 = 100;
        }
        amp2 = (amp2 * 32) / 100;
    }
    seq_len_adjust = 0;
    if (*phdata).sound_addr[pd_WAV as usize] == 0 {
        len = 0;
    } else {
        len = DoSample2((*phdata).sound_addr[pd_WAV as usize], 2, (*phdata).pd_param[pd_LENGTHMOD as usize] * 2, (*phdata).pd_control, length_mod, amp2);
    }
    last_frame = null_mut();
    return len;
}

/// synthesize.cpp:379
unsafe fn AllocFrame() -> *mut frame_t {
    static mut ix: i32 = 0;
    static mut frame_pool: [frame_t; 170] = [zeroed(); 170];
    ix += 1;
    if ix >= N_FRAME_POOL {
        ix = 0;
    }
    return a0(&raw mut frame_pool).offset(ix as isize);
}

/// synthesize.cpp:397
unsafe fn set_frame_rms(mut fr: *mut frame_t, mut new_rms: i32) {
    let mut x: i32 = 0;
    let mut ix: i32 = 0;
    static mut sqrt_tab: [i16; 200] = [0, 64, 90, 110, 128, 143, 156, 169, 181, 192, 202, 212, 221, 230, 239, 247, 256, 263, 271, 278, 286, 293, 300, 306, 313, 320, 326, 332, 338, 344, 350, 356, 362, 367, 373, 378, 384, 389, 394, 399, 404, 409, 414, 419, 424, 429, 434, 438, 443, 448, 452, 457, 461, 465, 470, 474, 478, 483, 487, 491, 495, 499, 503, 507, 512, 515, 519, 523, 527, 531, 535, 539, 543, 546, 550, 554, 557, 561, 565, 568, 572, 576, 579, 583, 586, 590, 593, 596, 600, 603, 607, 610, 613, 617, 620, 623, 627, 630, 633, 636, 640, 643, 646, 649, 652, 655, 658, 662, 665, 668, 671, 674, 677, 680, 683, 686, 689, 692, 695, 698, 701, 704, 706, 709, 712, 715, 718, 721, 724, 726, 729, 732, 735, 738, 740, 743, 746, 749, 751, 754, 757, 759, 762, 765, 768, 770, 773, 775, 778, 781, 783, 786, 789, 791, 794, 796, 799, 801, 804, 807, 809, 812, 814, 817, 819, 822, 824, 827, 829, 832, 834, 836, 839, 841, 844, 846, 849, 851, 853, 856, 858, 861, 863, 865, 868, 870, 872, 875, 877, 879, 882, 884, 886, 889, 891, 893, 896, 898, 900, 902];
    if (*voice).klattv[0] != 0 {
        if new_rms == (-1) {
            (*fr).klattp[KLATT_AV as usize] = 50;
        }
        return;
    }
    if ((*fr).rms as i32) == 0 {
        return;
    }
    x = (new_rms * 64) / ((*fr).rms as i32);
    if x >= 200 {
        x = 199;
    }
    x = (*a0(&raw mut sqrt_tab).offset(x as isize)) as i32;
    ix = 0;
    while ix < 8 {
        let mut h: i32 = 0;
        h = ((*(a0(&raw mut (*fr).fheight)).offset(ix as isize)) as i32) * x;
        *(a0(&raw mut (*fr).fheight)).offset(ix as isize) = (h / 0x200) as u8;
        ix += 1;
    }
}

/// synthesize.cpp:440
unsafe fn formants_reduce_hf(mut fr: *mut frame_t, mut level: i32) {
    if (*voice).klattv[0] != 0 {
        return;
    }
    {
        let mut ix: i32 = 2;
        while ix < 8 {
            let mut x: i32 = 0;
            x = ((*(a0(&raw mut (*fr).fheight)).offset(ix as isize)) as i32) * level;
            *(a0(&raw mut (*fr).fheight)).offset(ix as isize) = (x / 100) as u8;
            ix += 1;
        }
    }
}

/// synthesize.cpp:453
unsafe fn CopyFrame(mut frame1: *mut frame_t, mut copy: i32) -> *mut frame_t {
    let mut frame2: *mut frame_t = null_mut();
    if (copy == 0) && ((((*frame1).frflags as i32) & FRFLAG_COPIED) != 0) {
        return frame1;
    }
    frame2 = AllocFrame();
    if !frame2.is_null() {
        memcpy(frame2 as *mut u8, frame1 as *mut u8, size_of::<frame_t>() as u64);
        (*frame2).length = 0;
        (*frame2).frflags = (((*frame2).frflags as i32) | FRFLAG_COPIED) as i16;
    }
    return frame2;
}

/// synthesize.cpp:473
unsafe fn DuplicateLastFrame(mut seq: *mut frameref_t, mut n_frames: i32, mut length: i32) -> *mut frame_t {
    let mut fr: *mut frame_t = null_mut();
    (*seq.offset((n_frames - 1) as isize)).length = length as i16;
    fr = CopyFrame((*seq.offset((n_frames - 1) as isize)).frame, 1);
    (*seq.offset(n_frames as isize)).frame = fr;
    (*seq.offset(n_frames as isize)).length = 0;
    return fr;
}

/// synthesize.cpp:484
unsafe fn AdjustFormants(mut fr: *mut frame_t, mut target: i32, mut min: i32, mut max: i32, mut f1_adj: i32, mut f3_adj: i32, mut hf_reduce: i32, mut flags: i32) {
    let mut x: i32 = 0;
    target = (target * (*voice).formant_factor) / 256;
    x = (target - ((*fr).ffreq[2] as i32)) / 2;
    if x > max {
        x = max;
    }
    if x < min {
        x = min;
    }
    (*fr).ffreq[2] = (((*fr).ffreq[2] as i32) + x) as i16;
    (*fr).ffreq[3] = (((*fr).ffreq[3] as i32) + f3_adj) as i16;
    if (flags & 0x20) != 0 {
        f3_adj = -f3_adj;
    }
    (*fr).ffreq[4] = (((*fr).ffreq[4] as i32) + f3_adj) as i16;
    (*fr).ffreq[5] = (((*fr).ffreq[5] as i32) + f3_adj) as i16;
    if f1_adj == 1 {
        x = 235 - ((*fr).ffreq[1] as i32);
        if x < (-100) {
            x = -100;
        }
        if x > (-60) {
            x = -60;
        }
        (*fr).ffreq[1] = (((*fr).ffreq[1] as i32) + x) as i16;
    }
    if f1_adj == 2 {
        x = 235 - ((*fr).ffreq[1] as i32);
        if x < (-300) {
            x = -300;
        }
        if x > (-150) {
            x = -150;
        }
        (*fr).ffreq[1] = (((*fr).ffreq[1] as i32) + x) as i16;
        (*fr).ffreq[0] = (((*fr).ffreq[0] as i32) + x) as i16;
    }
    if f1_adj == 3 {
        x = 100 - ((*fr).ffreq[1] as i32);
        if x < (-400) {
            x = -400;
        }
        if x > (-300) {
            x = -400;
        }
        (*fr).ffreq[1] = (((*fr).ffreq[1] as i32) + x) as i16;
        (*fr).ffreq[0] = (((*fr).ffreq[0] as i32) + x) as i16;
    }
    formants_reduce_hf(fr, hf_reduce);
}

/// synthesize.cpp:524
unsafe fn VowelCloseness(mut fr: *mut frame_t) -> i32 {
    let mut f1: i32 = 0;
    if ({ let v_: i32 = (*fr).ffreq[1] as i32; f1 = v_; v_ }) < 300 {
        return 3;
    }
    if f1 < 400 {
        return 2;
    }
    if f1 < 500 {
        return 1;
    }
    return 0;
}

/// synthesize.cpp:538
pub unsafe fn FormantTransition2(mut seq: *mut frameref_t, mut n_frames: *mut i32, mut data1: u32, mut data2: u32, mut other_ph: *mut PHONEME_TAB, mut which: i32) -> i32 {
    let mut len: i32 = 0;
    let mut rms: i32 = 0;
    let mut f1: i32 = 0;
    let mut f2: i32 = 0;
    let mut f2_min: i32 = 0;
    let mut f2_max: i32 = 0;
    let mut f3_adj: i32 = 0;
    let mut f3_amp: i32 = 0;
    let mut flags: i32 = 0;
    let mut vcolour: i32 = 0;
    static mut vcolouring: [[i16; 5]; 2] = [[243, 272, 256, 256, 256], [256, 256, 240, 240, 240]];
    let mut fr: *mut frame_t = null_mut();
    if (*n_frames) < 2 {
        return 0;
    }
    len = (data1 & 0x3f).wrapping_mul(2) as i32;
    rms = ((data1 >> 6) & 0x3f) as i32;
    flags = (data1 >> 12) as i32;
    f2 = (data2 & 0x3f).wrapping_mul(50) as i32;
    f2_min = (((data2 >> 6) & 0x1f).wrapping_sub(15)).wrapping_mul(50) as i32;
    f2_max = (((data2 >> 11) & 0x1f).wrapping_sub(15)).wrapping_mul(50) as i32;
    f3_adj = (((data2 >> 16) & 0x1f).wrapping_sub(15)).wrapping_mul(50) as i32;
    f3_amp = ((data2 >> 21) & 0x1f).wrapping_mul(8) as i32;
    f1 = ((data2 >> 26) & 0x7) as i32;
    vcolour = (data2 >> 29) as i32;
    if (!other_ph.is_null()) && ((*other_ph).mnemonic == (b'?' as u32)) {
        flags |= 8;
    }
    if which == 1 {
        fr = CopyFrame((*seq.offset(0)).frame, 0);
        (*seq.offset(0)).frame = fr;
        (*seq.offset(0)).length = VOWEL_FRONT_LENGTH as i16;
        if len > 0 {
            (*seq.offset(0)).length = len as i16;
        }
        (*seq.offset(0)).frflags = (((*seq.offset(0)).frflags as i32) | FRFLAG_LEN_MOD2) as i16;
        (*fr).frflags = (((*fr).frflags as i32) | FRFLAG_LEN_MOD2) as i16;
        let mut next_rms: i32 = (*(*seq.offset(1)).frame).rms as i32;
        if (*voice).klattv[0] != 0 {
            (*fr).klattp[KLATT_AV as usize] = (((*(*seq.offset(1)).frame).klattp[KLATT_AV as usize] as i32) - 4) as u8;
        }
        if f2 != 0 {
            if (rms & 0x20) != 0 {
                set_frame_rms(fr, (next_rms * (rms & 0x1f)) / 30);
            }
            AdjustFormants(fr, f2, f2_min, f2_max, f1, f3_adj, f3_amp, flags);
            if (rms & 0x20) == 0 {
                set_frame_rms(fr, rms * 2);
            }
        } else {
            if (flags & 8) != 0 {
                set_frame_rms(fr, (next_rms * 24) / 32);
            } else {
                set_frame_rms(fr, RMS_START);
            }
        }
        if (flags & 8) != 0 {
            modn_flags = 0x800 + (VowelCloseness(fr) << 8);
        }
    } else {
        rms = rms * 2;
        if (f2 != 0) || (flags != 0) {
            if (flags & 8) != 0 {
                fr = CopyFrame((*seq.offset(((*n_frames) - 1) as isize)).frame, 0);
                (*seq.offset(((*n_frames) - 1) as isize)).frame = fr;
                rms = RMS_GLOTTAL1;
                modn_flags = 0x400 + (VowelCloseness(fr) << 8);
            } else {
                fr = DuplicateLastFrame(seq, post(n_frames, 1), len);
                if len > 36 {
                    seq_len_adjust += len - 36;
                }
                if f2 != 0 {
                    AdjustFormants(fr, f2, f2_min, f2_max, f1, f3_adj, f3_amp, flags);
                }
            }
            set_frame_rms(fr, rms);
            if (vcolour > 0) && (vcolour <= N_VCOLOUR) {
                {
                    let mut ix: i32 = 0;
                    while ix < (*n_frames) {
                        fr = CopyFrame((*seq.offset(ix as isize)).frame, 0);
                        (*seq.offset(ix as isize)).frame = fr;
                        {
                            let mut formant: i32 = 1;
                            while formant <= 5 {
                                let mut x: i32 = 0;
                                x = ((*(a0(&raw mut (*fr).ffreq)).offset(formant as isize)) as i32) * ((*(a0(&raw mut (*a0(&raw mut vcolouring).offset((vcolour - 1) as isize)))).offset((formant - 1) as isize)) as i32);
                                *(a0(&raw mut (*fr).ffreq)).offset(formant as isize) = (x / 256) as i16;
                                formant += 1;
                            }
                        }
                        ix += 1;
                    }
                }
            }
        }
    }
    if !fr.is_null() {
        if (flags & 4) != 0 {
            (*fr).frflags = (((*fr).frflags as i32) | FRFLAG_FORMANT_RATE) as i16;
        }
        if (flags & 2) != 0 {
            (*fr).frflags = (((*fr).frflags as i32) | FRFLAG_BREAK) as i16;
        }
    }
    if (flags & 0x40) != 0 {
        DoPause(20, 0);
    }
    if (flags & 16) != 0 {
        return len;
    }
    return 0;
}

/// synthesize.cpp:661
unsafe fn SmoothSpect() {
    let mut q: *mut i64 = null_mut();
    let mut frame: *mut frame_t = null_mut();
    let mut frame2: *mut frame_t = null_mut();
    let mut frame1: *mut frame_t = null_mut();
    let mut frame_centre: *mut frame_t = null_mut();
    let mut ix: i32 = 0;
    let mut len: i32 = 0;
    let mut pk: i32 = 0;
    let mut modified: bool = false;
    let mut allowed: i32 = 0;
    let mut diff: i32 = 0;
    if syllable_start == syllable_end {
        return;
    }
    if (syllable_centre < 0) || (syllable_centre == syllable_start) {
        syllable_start = syllable_end;
        return;
    }
    q = a0(&raw mut (*a0(&raw mut wcmdq).offset(syllable_centre as isize)));
    frame_centre = (*q.offset(2)) as isize as *mut frame_t;
    ix = syllable_centre - 1;
    frame = ({ let v_: *mut frame_t = frame_centre; frame2 = v_; v_ });
    'l1: loop {
        if ix < 0 {
            ix = N_WCMDQ - 1;
        }
        q = a0(&raw mut (*a0(&raw mut wcmdq).offset(ix as isize)));
        if ((*q.offset(0)) == (WCMD_PAUSE as i64)) || ((*q.offset(0)) == (WCMD_WAVE as i64)) {
            break 'l1;
        }
        if (*q.offset(0)) <= (WCMD_SPECT2 as i64) {
            len = ((*q.offset(1)) & 0xffff) as i32;
            frame1 = (*q.offset(3)) as isize as *mut frame_t;
            if frame1 == frame {
                *q.offset(3) = frame2 as i64;
                frame1 = frame2;
            } else {
                break 'l1;
            }
            frame = ({ let v_: *mut frame_t = (*q.offset(2)) as isize as *mut frame_t; frame2 = v_; v_ });
            modified = false;
            if (((*frame).frflags as i32) & FRFLAG_BREAK) != 0 {
                break 'l1;
            }
            if (((*frame).frflags as i32) & FRFLAG_FORMANT_RATE) != 0 {
                len = (len * 12) / 10;
            }
            pk = 0;
            while pk < 6 {
                'c3: {
                    let mut f1: i32 = 0;
                    let mut f2: i32 = 0;
                    if ((((*frame).frflags as i32) & FRFLAG_BREAK_LF) != 0) && (pk < 3) {
                        break 'c3;
                    }
                    f1 = (*(a0(&raw mut (*frame1).ffreq)).offset(pk as isize)) as i32;
                    f2 = (*(a0(&raw mut (*frame).ffreq)).offset(pk as isize)) as i32;
                    if ({ let v_: i32 = f2 - f1; diff = v_; v_ }) > 0 {
                        allowed = (f1 * 2) + f2;
                    } else {
                        allowed = f1 + (f2 * 2);
                    }
                    allowed = (allowed * (*a0(&raw mut formant_rate).offset(pk as isize))) / 3000;
                    allowed = (allowed * len) / 256;
                    if diff > allowed {
                        if modified == false {
                            frame2 = CopyFrame(frame, 0);
                            modified = true;
                        }
                        *(a0(&raw mut (*frame2).ffreq)).offset(pk as isize) = (((*(a0(&raw mut (*frame1).ffreq)).offset(pk as isize)) as i32) + allowed) as i16;
                        *q.offset(2) = frame2 as i64;
                    } else if diff < (-allowed) {
                        if modified == false {
                            frame2 = CopyFrame(frame, 0);
                            modified = true;
                        }
                        *(a0(&raw mut (*frame2).ffreq)).offset(pk as isize) = (((*(a0(&raw mut (*frame1).ffreq)).offset(pk as isize)) as i32) - allowed) as i16;
                        *q.offset(2) = frame2 as i64;
                    }
                }
                pk += 1;
            }
        }
        if ix == syllable_start {
            break 'l1;
        }
        ix -= 1;
    }
    ix = syllable_centre;
    frame = null_mut();
    'l4: loop {
        q = a0(&raw mut (*a0(&raw mut wcmdq).offset(ix as isize)));
        if ((*q.offset(0)) == (WCMD_PAUSE as i64)) || ((*q.offset(0)) == (WCMD_WAVE as i64)) {
            break 'l4;
        }
        if (*q.offset(0)) <= (WCMD_SPECT2 as i64) {
            len = ((*q.offset(1)) & 0xffff) as i32;
            frame1 = (*q.offset(2)) as isize as *mut frame_t;
            if !frame.is_null() {
                if frame1 == frame {
                    *q.offset(2) = frame2 as i64;
                    frame1 = frame2;
                } else {
                    break 'l4;
                }
            }
            frame = ({ let v_: *mut frame_t = (*q.offset(3)) as isize as *mut frame_t; frame2 = v_; v_ });
            modified = false;
            if (((*frame1).frflags as i32) & FRFLAG_BREAK) != 0 {
                break 'l4;
            }
            if (((*frame1).frflags as i32) & FRFLAG_FORMANT_RATE) != 0 {
                len = (len * 6) / 5;
            }
            pk = 0;
            while pk < 6 {
                let mut f1: i32 = 0;
                let mut f2: i32 = 0;
                f1 = (*(a0(&raw mut (*frame1).ffreq)).offset(pk as isize)) as i32;
                f2 = (*(a0(&raw mut (*frame).ffreq)).offset(pk as isize)) as i32;
                if ({ let v_: i32 = f2 - f1; diff = v_; v_ }) > 0 {
                    allowed = (f1 * 2) + f2;
                } else {
                    allowed = f1 + (f2 * 2);
                }
                allowed = (allowed * (*a0(&raw mut formant_rate).offset(pk as isize))) / 3000;
                allowed = (allowed * len) / 256;
                if diff > allowed {
                    if modified == false {
                        frame2 = CopyFrame(frame, 0);
                        modified = true;
                    }
                    *(a0(&raw mut (*frame2).ffreq)).offset(pk as isize) = (((*(a0(&raw mut (*frame1).ffreq)).offset(pk as isize)) as i32) + allowed) as i16;
                    *q.offset(3) = frame2 as i64;
                } else if diff < (-allowed) {
                    if modified == false {
                        frame2 = CopyFrame(frame, 0);
                        modified = true;
                    }
                    *(a0(&raw mut (*frame2).ffreq)).offset(pk as isize) = (((*(a0(&raw mut (*frame1).ffreq)).offset(pk as isize)) as i32) - allowed) as i16;
                    *q.offset(3) = frame2 as i64;
                }
                pk += 1;
            }
        }
        ix += 1;
        if ix >= N_WCMDQ {
            ix = 0;
        }
        if ix == syllable_end {
            break 'l4;
        }
    }
    syllable_start = syllable_end;
}

/// synthesize.cpp:831
unsafe fn StartSyllable() {
    if syllable_end == syllable_start {
        syllable_end = wcmdq_tail;
    }
}

/// synthesize.cpp:838
pub unsafe fn DoSpect2(mut this_ph: *mut PHONEME_TAB, mut which: i32, mut fmt_params: *mut FMT_PARAMS, mut plist: *mut PHONEME_LIST, mut modulation: i32) -> i32 {
    let mut n_frames: i32 = 0;
    let mut frames: *mut frameref_t = null_mut();
    let mut frameix: i32 = 0;
    let mut frame1: *mut frame_t = null_mut();
    let mut frame2: *mut frame_t = null_mut();
    let mut q: *mut i64 = null_mut();
    let mut len: i32 = 0;
    let mut length_mod: i32 = 0;
    let mut length_sum: i32 = 0;
    let mut length_min: i32 = 0;
    let mut total_len: i32 = 0;
    static mut wave_flag: i32 = 0;
    let mut wcmd_spect: i32 = WCMD_SPECT;
    let mut frame_lengths: [i32; 25] = [0; 25];
    if (*fmt_params).fmt_addr == 0 {
        return 0;
    }
    length_mod = (*plist).length as i32;
    if length_mod == 0 {
        length_mod = 256;
    }
    length_min = samplerate / 70;
    if which == 2 {
        if ((*translator).langopts.param[LOPT_LONG_VOWEL_THRESHOLD as usize] > 0) && (((((*this_ph).std_length as i32) >= (*translator).langopts.param[LOPT_LONG_VOWEL_THRESHOLD as usize]) || ((((*plist).synthflags as i32) & SFLAG_LENGTHEN) != 0)) || (((*this_ph).phflags & phLONG) != 0)) {
            length_min *= 2;
        }
    }
    if which == 1 {
        if ((((*this_ph).type_ as i32) == phLIQUID) || (((*plist.offset(-1)).type_ as i32) == phLIQUID)) || (((*plist.offset(-1)).type_ as i32) == phNASAL) {
            if length_mod < ({ let v_: i32 = (*translator).langopts.param[LOPT_SONORANT_MIN as usize]; len = v_; v_ }) {
                length_mod = len;
            }
        }
    }
    modn_flags = 0;
    frames = LookupSpect(this_ph, which, fmt_params, &raw mut n_frames, plist);
    if frames.is_null() {
        return 0;
    }
    if (*fmt_params).fmt_amp != fmt_amplitude {
        q = a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize)));
        *q.offset(0) = WCMD_FMT_AMPLITUDE as i64;
        *q.offset(1) = ({ let v_: i32 = (*fmt_params).fmt_amp; fmt_amplitude = v_; v_ }) as i64;
        WcmdqInc();
    }
    frame1 = (*frames.offset(0)).frame;
    if (*voice).klattv[0] != 0 {
        wcmd_spect = WCMD_KLATT;
    }
    if (*fmt_params).wav_addr == 0 {
        if wave_flag != 0 {
            wcmd_spect = WCMD_SPECT2;
            if (*voice).klattv[0] != 0 {
                wcmd_spect = WCMD_KLATT2;
            }
            wave_flag = 0;
        } else {
            wcmd_spect = WCMD_SPECT;
            if (*voice).klattv[0] != 0 {
                wcmd_spect = WCMD_KLATT;
            }
        }
    }
    if !last_frame.is_null() {
        if ((((*last_frame).length as i32) < 2) || ((((*last_frame).frflags as i32) & FRFLAG_VOWEL_CENTRE) != 0)) && ((((*last_frame).frflags as i32) & FRFLAG_BREAK) == 0) {
            (*a0(&raw mut wcmdq).offset(last_wcmdq as isize))[3] = frame1 as i64;
            if (((*last_frame).frflags as i32) & FRFLAG_BREAK_LF) != 0 {
                let mut fr: *mut frame_t = null_mut();
                fr = CopyFrame(frame1, 1);
                {
                    let mut ix: i32 = 3;
                    while ix < 8 {
                        if ix < 7 {
                            *(a0(&raw mut (*fr).ffreq)).offset(ix as isize) = *(a0(&raw mut (*last_frame).ffreq)).offset(ix as isize);
                        }
                        *(a0(&raw mut (*fr).fheight)).offset(ix as isize) = *(a0(&raw mut (*last_frame).fheight)).offset(ix as isize);
                        ix += 1;
                    }
                }
                (*a0(&raw mut wcmdq).offset(last_wcmdq as isize))[3] = fr as i64;
            }
        }
    }
    if (((*this_ph).type_ as i32) == phVOWEL) && (which == 2) {
        SmoothSpect();
        syllable_centre = wcmdq_tail;
    }
    length_sum = 0;
    frameix = 1;
    while frameix < n_frames {
        let mut length_factor: i32 = length_mod;
        if (((*frames.offset((frameix - 1) as isize)).frflags as i32) & FRFLAG_LEN_MOD) != 0 {
            length_factor = ((length_mod * (256 - speed.lenmod_factor)) + (256 * speed.lenmod_factor)) / 256;
        } else if (((*frames.offset((frameix - 1) as isize)).frflags as i32) & FRFLAG_LEN_MOD2) != 0 {
            length_factor = ((length_mod * (256 - speed.lenmod2_factor)) + (256 * speed.lenmod2_factor)) / 256;
        }
        let mut frame_length: i32 = (*frames.offset((frameix - 1) as isize)).length as i32;
        len = (frame_length * samplerate) / 1000;
        len = (len * length_factor) / 256;
        length_sum += len;
        *a0(&raw mut frame_lengths).offset(frameix as isize) = len;
        frameix += 1;
    }
    if (length_sum > 0) && (length_sum < length_min) {
        frameix = 1;
        while frameix < n_frames {
            *a0(&raw mut frame_lengths).offset(frameix as isize) = ((*a0(&raw mut frame_lengths).offset(frameix as isize)) * length_min) / length_sum;
            frameix += 1;
        }
    }
    frameix = 1;
    while frameix < n_frames {
        frame2 = (*frames.offset(frameix as isize)).frame;
        if ((*fmt_params).wav_addr != 0) && ((((*frame1).frflags as i32) & FRFLAG_DEFER_WAV) == 0) {
            seq_len_adjust = 0;
            let mut wavefile_amp: i32 = 0;
            if (*fmt_params).wav_amp == 0 {
                wavefile_amp = 32;
            } else {
                wavefile_amp = ((*fmt_params).wav_amp * 32) / 100;
            }
            DoSample2((*fmt_params).wav_addr, which + 0x100, 0, (*fmt_params).fmt_control, 0, wavefile_amp);
            wave_flag = 1;
            (*fmt_params).wav_addr = 0;
        }
        if modulation >= 0 {
            if (((*frame1).frflags as i32) & FRFLAG_MODULATE) != 0 {
                modulation = 6;
            }
            if (frameix == (n_frames - 1)) && ((modn_flags & 0xf00) != 0) {
                modulation |= modn_flags;
            }
        }
        len = *a0(&raw mut frame_lengths).offset(frameix as isize);
        pitch_length += len;
        amp_length += len;
        if len == 0 {
            last_frame = null_mut();
            frame1 = frame2;
        } else {
            last_wcmdq = wcmdq_tail;
            if modulation >= 0 {
                q = a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize)));
                *q.offset(0) = wcmd_spect as i64;
                *q.offset(1) = (len + (modulation << 16)) as i64;
                *q.offset(2) = frame1 as i64;
                *q.offset(3) = frame2 as i64;
                WcmdqInc();
            }
            last_frame = ({ let v_: *mut frame_t = frame2; frame1 = v_; v_ });
            total_len += len;
        }
        frameix += 1;
    }
    if (which != 1) && (fmt_amplitude != 0) {
        q = a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize)));
        *q.offset(0) = WCMD_FMT_AMPLITUDE as i64;
        *q.offset(1) = ({ let v_: i32 = 0; fmt_amplitude = v_; v_ }) as i64;
        WcmdqInc();
    }
    return total_len;
}

/// synthesize.cpp:1017
pub unsafe fn DoMarker(mut type_: i32, mut char_posn: i32, mut length: i32, mut value: i32) {
    if WcmdqFree() > 5 {
        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[0] = (WCMD_MARKER + (type_ << 8)) as i64;
        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[1] = ((char_posn & 0xffffff) | (length << 24)) as i64;
        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[2] = value as i64;
        WcmdqInc();
    }
}

/// synthesize.cpp:1030
pub unsafe fn DoPhonemeMarker(mut type_: i32, mut char_posn: i32, mut length: i32, mut name: *mut i8) {
    if WcmdqFree() > 5 {
        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[0] = (WCMD_MARKER + (type_ << 8)) as i64;
        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[1] = ((char_posn & 0xffffff) | (length << 24)) as i64;
        memcpy((a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize)))).offset(2) as *mut u8, name as *mut u8, 8);
        WcmdqInc();
    }
}

/// synthesize.cpp:1053
pub unsafe fn DoVoiceChange(mut v: *mut voice_t) -> i32 {
    let mut v2: *mut voice_t = null_mut();
    if ({ let v_: *mut voice_t = malloc(size_of::<voice_t>() as u64) as *mut voice_t; v2 = v_; v_ }).is_null() {
        return ENOMEM;
    }
    memcpy(v2 as *mut u8, v as *mut u8, size_of::<voice_t>() as u64);
    (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[0] = WCMD_VOICE as i64;
    (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[2] = v2 as i64;
    WcmdqInc();
    return ENS_OK;
}

/// synthesize.cpp:1066
pub unsafe fn DoEmbedded(mut embix: *mut i32, mut sourceix: i32) {
    let mut word: u32 = 0;
    loop {
        let mut value: u32 = 0;
        let mut command: i32 = 0;
        word = *a0(&raw mut embedded_list).offset((*embix) as isize);
        value = word >> 8;
        command = (word & 0x7f) as i32;
        if command == 0 {
            return;
        }
        *embix += 1;
        match command & 0x1f {
            EMBED_S => {
                SetEmbedded((command & 0x60) + EMBED_S2, value as i32);
                SetSpeed(2);
            }
            EMBED_I => {
                if (value as i32) < n_soundicon_tab {
                    if (*a0(&raw mut soundicon_tab).offset(value as isize)).length != 0 {
                        DoPause(10, 0);
                        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[0] = WCMD_WAVE as i64;
                        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[1] = (*a0(&raw mut soundicon_tab).offset(value as isize)).length as i64;
                        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[2] = ((*a0(&raw mut soundicon_tab).offset(value as isize)).data as i64) + 44;
                        (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[3] = 0x1500;
                        WcmdqInc();
                    }
                }
            }
            EMBED_M => {
                DoMarker(espeakEVENT_MARK, (sourceix & 0x7ff) + clause_start_char, 0, value as i32);
            }
            EMBED_U => {
                DoMarker(espeakEVENT_PLAY, count_characters + 1, 0, value as i32);
            }
            _ => {
                DoPause(10, 0);
                (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[0] = WCMD_EMBEDDED as i64;
                (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[1] = command as i64;
                (*a0(&raw mut wcmdq).offset(wcmdq_tail as isize))[2] = value as i64;
                WcmdqInc();
            }
        }
        if !((word & 0x80) == 0) { break; }
    }
}

/// synthesize.cpp:1121
pub unsafe fn Generate(mut phonemeList: *mut PHONEME_LIST, mut n_ph: *mut i32, mut resume: bool) -> i32 {
    static mut ix: i32 = 0;
    static mut embedded_ix: i32 = 0;
    static mut word_count: i32 = 0;
    let mut p: *mut PHONEME_LIST = null_mut();
    let mut released: bool = false;
    let mut stress: i32 = 0;
    let mut modulation: i32 = 0;
    let mut pre_voiced: bool = false;
    let mut free_min: i32 = 0;
    let mut value: i32 = 0;
    let mut pitch_env: *mut u8 = null_mut();
    let mut amp_env: *mut u8 = null_mut();
    let mut ph: *mut PHONEME_TAB = null_mut();
    let mut use_ipa: i32 = 0;
    let mut vowelstart_prev: i32 = 0;
    let mut phoneme_name: [i8; 16] = [0; 16];
    static mut sourceix: i32 = 0;
    let mut phdata: PHONEME_DATA = zeroed();
    let mut phdata_prev: PHONEME_DATA = zeroed();
    let mut phdata_next: PHONEME_DATA = zeroed();
    let mut phdata_tone: PHONEME_DATA = zeroed();
    let mut fmtp: FMT_PARAMS = zeroed();
    static mut worddata: WORD_PH_DATA = zeroed();
    if (option_phoneme_events & espeakINITIALIZE_PHONEME_IPA) != 0 {
        use_ipa = 1;
    }
    if resume == false {
        ix = 1;
        embedded_ix = 0;
        word_count = 0;
        pitch_length = 0;
        amp_length = 0;
        last_frame = null_mut();
        last_wcmdq = -1;
        syllable_start = wcmdq_tail;
        syllable_end = wcmdq_tail;
        syllable_centre = -1;
        last_pitch_cmd = -1;
        memset((&raw mut worddata) as *mut u8, 0, size_of::<WORD_PH_DATA>() as u64);
        DoPause(0, 0);
    }
    while (ix < (*n_ph)) && (ix < (N_PHONEME_LIST - 2)) {
        p = phonemeList.offset(ix as isize);
        if (!output_hooks.is_null()) && ((*output_hooks).outputPhoSymbol).is_some() {
            let mut buf: [i8; 30] = [0; 30];
            let mut dummy: i32 = 0;
            WritePhMnemonic(a0(&raw mut buf), (*p).ph, p, 0, &raw mut dummy);
            DoPhonemeAlignment(strdup(a0(&raw mut buf)), (*p).type_ as i32);
        }
        if ((*p).type_ as i32) == phPAUSE {
            free_min = 10;
        } else if ((*p).type_ as i32) != phVOWEL {
            free_min = 15;
        } else {
            free_min = MIN_WCMDQ;
        }
        if WcmdqFree() <= free_min {
            return 1;
        }
        let mut prev: *mut PHONEME_LIST = null_mut();
        let mut next: *mut PHONEME_LIST = null_mut();
        let mut next2: *mut PHONEME_LIST = null_mut();
        prev = phonemeList.offset((ix - 1) as isize);
        next = phonemeList.offset((ix + 1) as isize);
        next2 = phonemeList.offset((ix + 2) as isize);
        if (((*p).synthflags as i32) & SFLAG_EMBEDDED) != 0 {
            DoEmbedded(&raw mut embedded_ix, (*p).sourceix as i32);
        }
        if (*p).newword != 0 {
            if ((((*p).type_ as i32) == phVOWEL) && (((*translator).langopts.param[LOPT_WORD_MERGE as usize] & 1) != 0)) || (((*(*p).ph).phflags & phNOPAUSE) != 0) {
            } else {
                last_frame = null_mut();
            }
            sourceix = (((*p).sourceix as i32) & 0x7ff) + clause_start_char;
            if (((*p).newword as i32) & PHLIST_START_OF_SENTENCE) != 0 {
                DoMarker(espeakEVENT_SENTENCE, sourceix, 0, count_sentences);
            }
            if (((*p).newword as i32) & PHLIST_START_OF_WORD) != 0 {
                DoMarker(espeakEVENT_WORD, sourceix, ((*p).sourceix as i32) >> 11, clause_start_word + post(&raw mut word_count, 1));
            }
        }
        EndAmplitude();
        if (((*p).prepause as i32) > 0) && (((*(*p).ph).phflags & phPREVOICE) == 0) {
            DoPause((*p).prepause as i32, 1);
        }
        let mut done_phoneme_marker: bool = false;
        if (option_phoneme_events != 0) && (((*(*p).ph).code as i32) != phonEND_WORD) {
            if (((*p).type_ as i32) == phVOWEL) && ((((*prev).type_ as i32) == phLIQUID) || (((*prev).type_ as i32) == phNASAL)) {
            } else {
                WritePhMnemonic(a0(&raw mut phoneme_name), (*p).ph, p, use_ipa, null_mut());
                DoPhonemeMarker(espeakEVENT_PHONEME, sourceix, 0, a0(&raw mut phoneme_name));
                done_phoneme_marker = true;
            }
        }
        match (*p).type_ as i32 {
            phPAUSE => {
                DoPause((*p).length as i32, 0);
                (*p).std_length = (*(*p).ph).std_length;
            }
            phSTOP => {
                released = false;
                ph = (*p).ph;
                if ((*next).type_ as i32) == phVOWEL {
                    released = true;
                } else if (*next).newword == 0 {
                    if ((*next).type_ as i32) == phLIQUID {
                        released = true;
                    }
                }
                if released == false {
                    (*p).synthflags = (((*p).synthflags as i32) | SFLAG_NEXT_PAUSE) as u16;
                }
                if ((*ph).phflags & phPREVOICE) != 0 {
                    memset((&raw mut fmtp) as *mut u8, 0, size_of::<FMT_PARAMS>() as u64);
                    InterpretPhoneme(null_mut(), 0x01, p, &raw mut phdata, &raw mut worddata);
                    fmtp.fmt_addr = phdata.sound_addr[pd_FMT as usize];
                    fmtp.fmt_amp = phdata.sound_param[pd_FMT as usize];
                    if last_pitch_cmd < 0 {
                        DoAmplitude((*next).amp as i32, null_mut());
                        DoPitch(*a0(&raw mut envelope_data).offset((*p).env as isize), (*next).pitch1 as i32, (*next).pitch2 as i32);
                    }
                    DoSpect2(ph, 0, &raw mut fmtp, p, 0);
                }
                InterpretPhoneme(null_mut(), 0, p, &raw mut phdata, &raw mut worddata);
                phdata.pd_control |= pd_DONTLENGTHEN;
                DoSample3(&raw mut phdata, 0, 0);
            }
            phFRICATIVE => {
                InterpretPhoneme(null_mut(), 0, p, &raw mut phdata, &raw mut worddata);
                if (((*p).synthflags as i32) & SFLAG_LENGTHEN) != 0 {
                    DoSample3(&raw mut phdata, (*p).length as i32, 0);
                }
                DoSample3(&raw mut phdata, (*p).length as i32, 0);
            }
            phVSTOP => {
                ph = (*p).ph;
                memset((&raw mut fmtp) as *mut u8, 0, size_of::<FMT_PARAMS>() as u64);
                fmtp.fmt_control = pd_DONTLENGTHEN;
                pre_voiced = false;
                if ((*next).type_ as i32) == phVOWEL {
                    DoAmplitude((*p).amp as i32, null_mut());
                    DoPitch(*a0(&raw mut envelope_data).offset((*p).env as isize), (*p).pitch1 as i32, (*p).pitch2 as i32);
                    pre_voiced = true;
                } else if (((*next).type_ as i32) == phLIQUID) && ((*next).newword == 0) {
                    DoAmplitude((*next).amp as i32, null_mut());
                    DoPitch(*a0(&raw mut envelope_data).offset((*next).env as isize), (*next).pitch1 as i32, (*next).pitch2 as i32);
                    pre_voiced = true;
                } else {
                    if last_pitch_cmd < 0 {
                        DoAmplitude((*next).amp as i32, null_mut());
                        DoPitch(*a0(&raw mut envelope_data).offset((*p).env as isize), (*p).pitch1 as i32, (*p).pitch2 as i32);
                    }
                }
                if (((*prev).type_ as i32) == phVOWEL) || (((*ph).phflags & phPREVOICE) != 0) {
                    InterpretPhoneme(null_mut(), 0x01, p, &raw mut phdata, &raw mut worddata);
                    fmtp.fmt_addr = phdata.sound_addr[pd_FMT as usize];
                    fmtp.fmt_amp = phdata.sound_param[pd_FMT as usize];
                    DoSpect2(ph, 0, &raw mut fmtp, p, 0);
                    if (((*p).synthflags as i32) & SFLAG_LENGTHEN) != 0 {
                        DoPause(25, 1);
                        DoSpect2(ph, 0, &raw mut fmtp, p, 0);
                    }
                } else {
                    if (((*p).synthflags as i32) & SFLAG_LENGTHEN) != 0 {
                        DoPause(50, 0);
                    }
                }
                if pre_voiced {
                    StartSyllable();
                } else {
                    (*p).synthflags = (((*p).synthflags as i32) | SFLAG_NEXT_PAUSE) as u16;
                }
                InterpretPhoneme(null_mut(), 0, p, &raw mut phdata, &raw mut worddata);
                fmtp.fmt_addr = phdata.sound_addr[pd_FMT as usize];
                fmtp.fmt_amp = phdata.sound_param[pd_FMT as usize];
                fmtp.wav_addr = phdata.sound_addr[pd_ADDWAV as usize];
                fmtp.wav_amp = phdata.sound_param[pd_ADDWAV as usize];
                DoSpect2(ph, 0, &raw mut fmtp, p, 0);
                if (((*p).newword as i32) == 0) && (((*next2).newword as i32) == 0) {
                    if ((*next).type_ as i32) == phVFRICATIVE {
                        DoPause(20, 0);
                    }
                    if ((*next).type_ as i32) == phFRICATIVE {
                        DoPause(12, 0);
                    }
                }
            }
            phVFRICATIVE => {
                if ((*next).type_ as i32) == phVOWEL {
                    DoAmplitude((*p).amp as i32, null_mut());
                    DoPitch(*a0(&raw mut envelope_data).offset((*p).env as isize), (*p).pitch1 as i32, (*p).pitch2 as i32);
                } else if ((*next).type_ as i32) == phLIQUID {
                    DoAmplitude((*next).amp as i32, null_mut());
                    DoPitch(*a0(&raw mut envelope_data).offset((*next).env as isize), (*next).pitch1 as i32, (*next).pitch2 as i32);
                } else {
                    if last_pitch_cmd < 0 {
                        DoAmplitude((*p).amp as i32, null_mut());
                        DoPitch(*a0(&raw mut envelope_data).offset((*p).env as isize), (*p).pitch1 as i32, (*p).pitch2 as i32);
                    }
                }
                if (((*next).type_ as i32) == phVOWEL) || ((((*next).type_ as i32) == phLIQUID) && (((*next).newword as i32) == 0)) {
                    StartSyllable();
                } else {
                    (*p).synthflags = (((*p).synthflags as i32) | SFLAG_NEXT_PAUSE) as u16;
                }
                InterpretPhoneme(null_mut(), 0, p, &raw mut phdata, &raw mut worddata);
                memset((&raw mut fmtp) as *mut u8, 0, size_of::<FMT_PARAMS>() as u64);
                fmtp.std_length = phdata.pd_param[i_SET_LENGTH as usize] * 2;
                fmtp.fmt_addr = phdata.sound_addr[pd_FMT as usize];
                fmtp.fmt_amp = phdata.sound_param[pd_FMT as usize];
                fmtp.wav_addr = phdata.sound_addr[pd_ADDWAV as usize];
                fmtp.wav_amp = phdata.sound_param[pd_ADDWAV as usize];
                if (((*p).synthflags as i32) & SFLAG_LENGTHEN) != 0 {
                    DoSpect2((*p).ph, 0, &raw mut fmtp, p, 0);
                }
                DoSpect2((*p).ph, 0, &raw mut fmtp, p, 0);
            }
            phNASAL => {
                memset((&raw mut fmtp) as *mut u8, 0, size_of::<FMT_PARAMS>() as u64);
                if (((*p).synthflags as i32) & SFLAG_SEQCONTINUE) == 0 {
                    DoAmplitude((*p).amp as i32, null_mut());
                    DoPitch(*a0(&raw mut envelope_data).offset((*p).env as isize), (*p).pitch1 as i32, (*p).pitch2 as i32);
                }
                if ((*prev).type_ as i32) == phNASAL {
                    last_frame = null_mut();
                }
                InterpretPhoneme(null_mut(), 0, p, &raw mut phdata, &raw mut worddata);
                fmtp.std_length = phdata.pd_param[i_SET_LENGTH as usize] * 2;
                fmtp.fmt_addr = phdata.sound_addr[pd_FMT as usize];
                fmtp.fmt_amp = phdata.sound_param[pd_FMT as usize];
                if ((*next).type_ as i32) == phVOWEL {
                    StartSyllable();
                    DoSpect2((*p).ph, 0, &raw mut fmtp, p, 0);
                } else if (((*prev).type_ as i32) == phVOWEL) && ((((*p).synthflags as i32) & SFLAG_SEQCONTINUE) != 0) {
                    DoSpect2((*p).ph, 0, &raw mut fmtp, p, 0);
                } else {
                    last_frame = null_mut();
                    DoSpect2((*p).ph, 0, &raw mut fmtp, p, 0);
                    last_frame = null_mut();
                }
            }
            phLIQUID => {
                memset((&raw mut fmtp) as *mut u8, 0, size_of::<FMT_PARAMS>() as u64);
                modulation = 0;
                if ((*(*p).ph).phflags & phTRILL) != 0 {
                    modulation = 5;
                }
                if (((*p).synthflags as i32) & SFLAG_SEQCONTINUE) == 0 {
                    DoAmplitude((*p).amp as i32, null_mut());
                    DoPitch(*a0(&raw mut envelope_data).offset((*p).env as isize), (*p).pitch1 as i32, (*p).pitch2 as i32);
                }
                if ((*prev).type_ as i32) == phNASAL {
                    last_frame = null_mut();
                }
                if ((*next).type_ as i32) == phVOWEL {
                    StartSyllable();
                }
                InterpretPhoneme(null_mut(), 0, p, &raw mut phdata, &raw mut worddata);
                if ({ let v_: i32 = phdata.pd_param[i_PAUSE_BEFORE as usize] - ((*p).prepause as i32); value = v_; v_ }) > 0 {
                    DoPause(value, 1);
                }
                fmtp.std_length = phdata.pd_param[i_SET_LENGTH as usize] * 2;
                fmtp.fmt_addr = phdata.sound_addr[pd_FMT as usize];
                fmtp.fmt_amp = phdata.sound_param[pd_FMT as usize];
                fmtp.wav_addr = phdata.sound_addr[pd_ADDWAV as usize];
                fmtp.wav_amp = phdata.sound_param[pd_ADDWAV as usize];
                DoSpect2((*p).ph, 0, &raw mut fmtp, p, modulation);
            }
            phVOWEL => {
                ph = (*p).ph;
                stress = ((*p).stresslevel as i32) & 0xf;
                memset((&raw mut fmtp) as *mut u8, 0, size_of::<FMT_PARAMS>() as u64);
                InterpretPhoneme(null_mut(), 0, p, &raw mut phdata, &raw mut worddata);
                fmtp.std_length = phdata.pd_param[i_SET_LENGTH as usize] * 2;
                vowelstart_prev = 0;
                if (({ let v_: i32 = phdata.sound_addr[pd_VWLSTART as usize]; fmtp.fmt_addr = v_; v_ }) != 0) && ((phdata.pd_control & pd_FORNEXTPH) == 0) {
                    fmtp.fmt_length = phdata.sound_param[pd_VWLSTART as usize];
                } else if ((*prev).type_ as i32) != phPAUSE {
                    InterpretPhoneme(null_mut(), 0, prev, &raw mut phdata_prev, null_mut());
                    if (({ let v_: i32 = phdata_prev.sound_addr[pd_VWLSTART as usize]; fmtp.fmt_addr = v_; v_ }) != 0) && ((phdata_prev.pd_control & pd_FORNEXTPH) != 0) {
                        vowelstart_prev = 1;
                        fmtp.fmt2_lenadj = phdata_prev.sound_param[pd_VWLSTART as usize];
                    }
                    fmtp.transition0 = phdata_prev.vowel_transition[0];
                    fmtp.transition1 = phdata_prev.vowel_transition[1];
                }
                if fmtp.fmt_addr == 0 {
                    fmtp.use_vowelin = 1;
                    fmtp.fmt_control = 1;
                    fmtp.fmt_addr = phdata.sound_addr[pd_FMT as usize];
                }
                fmtp.fmt_amp = phdata.sound_param[pd_FMT as usize];
                pitch_env = *a0(&raw mut envelope_data).offset((*p).env as isize);
                amp_env = null_mut();
                if ((*p).tone_ph as i32) != 0 {
                    InterpretPhoneme2((*p).tone_ph as i32, &raw mut phdata_tone);
                    pitch_env = GetEnvelope(phdata_tone.pitch_env);
                    if phdata_tone.amp_env > 0 {
                        amp_env = GetEnvelope(phdata_tone.amp_env);
                    }
                }
                StartSyllable();
                modulation = 2;
                if stress <= 1 {
                    modulation = 1;
                } else if stress >= 7 {
                    modulation = 3;
                }
                if (((*prev).type_ as i32) == phVSTOP) || (((*prev).type_ as i32) == phVFRICATIVE) {
                    DoAmplitude((*p).amp as i32, amp_env);
                    DoPitch(pitch_env, (*p).pitch1 as i32, (*p).pitch2 as i32);
                    DoSpect2(ph, 1, &raw mut fmtp, p, modulation);
                } else if (((*prev).type_ as i32) == phLIQUID) || (((*prev).type_ as i32) == phNASAL) {
                    DoAmplitude((*p).amp as i32, amp_env);
                    DoSpect2(ph, 1, &raw mut fmtp, p, modulation);
                    DoPitch(pitch_env, (*p).pitch1 as i32, (*p).pitch2 as i32);
                } else if vowelstart_prev != 0 {
                    DoPitch(envelope_data[PITCHrise as usize], ((*p).pitch2 as i32) - 15, (*p).pitch2 as i32);
                    DoAmplitude(((*p).amp as i32) - 1, amp_env);
                    DoSpect2(ph, 1, &raw mut fmtp, p, modulation);
                    DoPitch(pitch_env, (*p).pitch1 as i32, (*p).pitch2 as i32);
                } else {
                    if (((*p).synthflags as i32) & SFLAG_SEQCONTINUE) == 0 {
                        DoAmplitude((*p).amp as i32, amp_env);
                        DoPitch(pitch_env, (*p).pitch1 as i32, (*p).pitch2 as i32);
                    }
                    DoSpect2(ph, 1, &raw mut fmtp, p, modulation);
                }
                if (option_phoneme_events != 0) && (done_phoneme_marker == false) {
                    WritePhMnemonic(a0(&raw mut phoneme_name), (*p).ph, p, use_ipa, null_mut());
                    DoPhonemeMarker(espeakEVENT_PHONEME, sourceix, 0, a0(&raw mut phoneme_name));
                }
                fmtp.fmt_addr = phdata.sound_addr[pd_FMT as usize];
                fmtp.fmt_amp = phdata.sound_param[pd_FMT as usize];
                fmtp.transition0 = 0;
                fmtp.transition1 = 0;
                if ({ let v_: i32 = phdata.sound_addr[pd_VWLEND as usize]; fmtp.fmt2_addr = v_; v_ }) != 0 {
                    fmtp.fmt2_lenadj = phdata.sound_param[pd_VWLEND as usize];
                } else if ((*next).type_ as i32) != phPAUSE {
                    fmtp.fmt2_lenadj = 0;
                    InterpretPhoneme(null_mut(), 0, next, &raw mut phdata_next, null_mut());
                    fmtp.use_vowelin = 1;
                    fmtp.transition0 = phdata_next.vowel_transition[2];
                    fmtp.transition1 = phdata_next.vowel_transition[3];
                    if ({ let v_: i32 = phdata_next.sound_addr[pd_VWLEND as usize]; fmtp.fmt2_addr = v_; v_ }) != 0 {
                        fmtp.fmt2_lenadj = phdata_next.sound_param[pd_VWLEND as usize];
                    }
                }
                DoSpect2(ph, 2, &raw mut fmtp, p, modulation);
            }
            _ => {}
        }
        ix += 1;
    }
    EndPitch(1);
    if (*n_ph) > 0 {
        DoMarker(espeakEVENT_END, count_characters, 0, count_sentences);
        *n_ph = 0;
    }
    return 0;
}

/// synthesize.cpp:1530
pub unsafe fn SpeakNextClause(mut control: i32) -> i32 {
    let mut clause_tone: i32 = 0;
    let mut voice_change: *mut i8 = null_mut();
    if control == 2 {
        n_phoneme_list = 0;
        WcmdqStop();
        return 0;
    }
    if text_decoder_eof(p_decoder) != 0 {
        skipping_text = false;
        return 0;
    }
    SelectPhonemeTable((*voice).phoneme_tab_ix);
    TranslateClause(translator, &raw mut clause_tone, &raw mut voice_change);
    CalcPitches(translator, clause_tone);
    CalcLengths(translator);
    if ((option_phonemes & 0xf) != 0) || (!phoneme_callback.is_none()) {
        let mut phon_out: *mut i8 = null_mut();
        phon_out = GetTranslatedPhonemeString(option_phonemes);
        if (option_phonemes & 0xf) != 0 {
            fprintf(f_trans, b"%s\x0a\0".as_ptr() as *mut i8, &[arg_(phon_out)]);
        }
        if !phoneme_callback.is_none() {
            phoneme_callback.unwrap()(phon_out);
        }
    }
    if skipping_text {
        n_phoneme_list = 0;
        return 1;
    }
    Generate(a0(&raw mut phoneme_list), &raw mut n_phoneme_list, false);
    if !voice_change.is_null() {
        new_voice = LoadVoiceVariant(voice_change, 0);
    }
    if !new_voice.is_null() {
        DoVoiceChange(voice);
        new_voice = null_mut();
    }
    return 1;
}

/// synthesize.cpp:1597
pub unsafe fn espeak_SetPhonemeCallback(mut PhonemeCallback: Option<unsafe fn(*mut i8) -> i32>) {
    phoneme_callback = PhonemeCallback;
}
