// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/wavegen.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2013 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2015-2016 Reece H. Dunn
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
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;

const N_LOWHARM: i32 = 30;
const MAX_HARMONIC: i32 = 400;
const N_ROUGHNESS: i32 = 8;
const N_FLUTTER: i32 = 0x170;
const N_WAVEMULT: i32 = 128;
const MAX_PITCH_VALUE: i32 = 101;
const PEAKSHAPEW: i32 = 256;
static mut wvoice: *mut voice_t = null_mut();
static mut option_harmonic1: i32 = 10;
static mut flutter_amp: i32 = 64;
static mut general_amplitude: i32 = 60;
static mut consonant_amp: i32 = 26;
pub static mut embedded_value: [i32; 15] = [0; 15];
static mut PHASE_INC_FACTOR: i32 = 0;
pub static mut samplerate: i32 = 0;
static mut peaks: [wavegen_peaks_t; 9] = [zeroed(); 9];
static mut peak_harmonic: [i32; 9] = [0; 9];
static mut peak_height: [i32; 9] = [0; 9];
pub static mut echo_head: i32 = 0;
pub static mut echo_tail: i32 = 0;
pub static mut echo_amp: i32 = 0;
pub static mut echo_buf: [i16; 5500] = [0; 5500];
static mut echo_length: i32 = 0;
static mut voicing: i32 = 0;
static mut rbreath: [RESONATOR; 9] = [zeroed(); 9];
static mut harm_inc: [i32; 30] = [0; 30];
static mut harmspect: *mut i32 = null_mut();
static mut hswitch: i32 = 0;
static mut hspect: [[i32; 400]; 2] = [[0; 400]; 2];
static mut nsamples: i32 = 0;
static mut modulation_type: i32 = 0;
static mut glottal_flag: i32 = 0;
static mut glottal_reduce: i32 = 0;
static mut wdata: WGEN_DATA = zeroed();
static mut amp_ix: i32 = 0;
static mut amp_inc: i32 = 0;
static mut amplitude_env: *mut u8 = null_mut();
static mut samplecount: i32 = 0;
static mut samplecount_start: i32 = 0;
static mut end_wave: i32 = 0;
static mut wavephase: i32 = 0;
static mut phaseinc: i32 = 0;
static mut cycle_samples: i32 = 0;
static mut cbytes: i32 = 0;
static mut hf_factor: i32 = 0;
static mut minus_pi_t: f64 = 0.0;
static mut two_pi_t: f64 = 0.0;
pub static mut out_ptr: *mut u8 = null_mut();
pub static mut out_end: *mut u8 = null_mut();
pub static mut output_hooks: *mut espeak_ng_OUTPUT_HOOKS = null_mut();
static mut const_f0: i32 = 0;
pub static mut wcmdq: [[i64; 4]; 170] = [[0; 4]; 170];
pub static mut wcmdq_head: i32 = 0;
pub static mut wcmdq_tail: i32 = 0;
pub static mut embedded_default: [i32; 15] = [0, 50, espeakRATE_NORMAL, 100, 50, 0, 0, 0, espeakRATE_NORMAL, 0, 0, 0, 0, 0, 0];
static mut embedded_max: [i32; 15] = [0, 0x7fff, 2000, 300, 99, 99, 99, 0, 2000, 0, 0, 0, 0, 4, 0];
static mut modulation_tab: [[u8; 8]; 8] = [[0, 0x00, 0x00, 0x00, 0, 0x46, 0xf2, 0x29], [0, 0x2f, 0x00, 0x2f, 0, 0x45, 0xf2, 0x29], [0, 0x2f, 0x00, 0x2e, 0, 0x45, 0xf2, 0x28], [0, 0x2e, 0x00, 0x2d, 0, 0x34, 0xf2, 0x28], [0, 0x2d, 0x2d, 0x2c, 0, 0x34, 0xf2, 0x28], [0, 0x2b, 0x2b, 0x2b, 0, 0x34, 0xf2, 0x28], [0, 0x2a, 0x2a, 0x2a, 0, 0x34, 0xf2, 0x28], [0, 0x29, 0x29, 0x29, 0, 0x34, 0xf2, 0x28]];
static mut Flutter_inc: i32 = 0;
static mut Flutter_tab: [u8; 368] = [0x80, 0x9b, 0xb5, 0xcb, 0xdc, 0xe8, 0xed, 0xec, 0xe6, 0xdc, 0xce, 0xbf, 0xb0, 0xa3, 0x98, 0x90, 0x8c, 0x8b, 0x8c, 0x8f, 0x92, 0x94, 0x95, 0x92, 0x8c, 0x83, 0x78, 0x69, 0x59, 0x49, 0x3c, 0x31, 0x2a, 0x29, 0x2d, 0x36, 0x44, 0x56, 0x69, 0x7d, 0x8f, 0x9f, 0xaa, 0xb1, 0xb2, 0xad, 0xa4, 0x96, 0x87, 0x78, 0x69, 0x5c, 0x53, 0x4f, 0x4f, 0x55, 0x5e, 0x6b, 0x7a, 0x88, 0x96, 0xa2, 0xab, 0xb0, 0xb1, 0xae, 0xa8, 0xa0, 0x98, 0x91, 0x8b, 0x88, 0x89, 0x8d, 0x94, 0x9d, 0xa8, 0xb2, 0xbb, 0xc0, 0xc1, 0xbd, 0xb4, 0xa5, 0x92, 0x7c, 0x63, 0x4a, 0x32, 0x1e, 0x0e, 0x05, 0x02, 0x05, 0x0f, 0x1e, 0x30, 0x44, 0x59, 0x6d, 0x7f, 0x8c, 0x96, 0x9c, 0x9f, 0x9f, 0x9d, 0x9b, 0x99, 0x99, 0x9c, 0xa1, 0xa9, 0xb3, 0xbf, 0xca, 0xd5, 0xdc, 0xe0, 0xde, 0xd8, 0xcc, 0xbb, 0xa6, 0x8f, 0x77, 0x60, 0x4b, 0x3a, 0x2e, 0x28, 0x29, 0x2f, 0x3a, 0x48, 0x59, 0x6a, 0x7a, 0x86, 0x90, 0x94, 0x95, 0x91, 0x89, 0x80, 0x75, 0x6b, 0x62, 0x5c, 0x5a, 0x5c, 0x61, 0x69, 0x74, 0x80, 0x8a, 0x94, 0x9a, 0x9e, 0x9d, 0x98, 0x90, 0x86, 0x7c, 0x71, 0x68, 0x62, 0x60, 0x63, 0x6b, 0x78, 0x88, 0x9b, 0xaf, 0xc2, 0xd2, 0xdf, 0xe6, 0xe7, 0xe2, 0xd7, 0xc6, 0xb2, 0x9c, 0x84, 0x6f, 0x5b, 0x4b, 0x40, 0x39, 0x37, 0x38, 0x3d, 0x43, 0x4a, 0x50, 0x54, 0x56, 0x55, 0x52, 0x4d, 0x48, 0x42, 0x3f, 0x3e, 0x41, 0x49, 0x56, 0x67, 0x7c, 0x93, 0xab, 0xc3, 0xd9, 0xea, 0xf6, 0xfc, 0xfb, 0xf4, 0xe7, 0xd5, 0xc0, 0xaa, 0x94, 0x80, 0x71, 0x64, 0x5d, 0x5a, 0x5c, 0x61, 0x68, 0x70, 0x77, 0x7d, 0x7f, 0x7f, 0x7b, 0x74, 0x6b, 0x61, 0x57, 0x4e, 0x48, 0x46, 0x48, 0x4e, 0x59, 0x66, 0x75, 0x84, 0x93, 0x9f, 0xa7, 0xab, 0xaa, 0xa4, 0x99, 0x8b, 0x7b, 0x6a, 0x5b, 0x4e, 0x46, 0x43, 0x45, 0x4d, 0x5a, 0x6b, 0x7f, 0x92, 0xa6, 0xb8, 0xc5, 0xcf, 0xd3, 0xd2, 0xcd, 0xc4, 0xb9, 0xad, 0xa1, 0x96, 0x8e, 0x89, 0x87, 0x87, 0x8a, 0x8d, 0x91, 0x92, 0x91, 0x8c, 0x84, 0x78, 0x68, 0x55, 0x41, 0x2e, 0x1c, 0x0e, 0x05, 0x01, 0x05, 0x0f, 0x1f, 0x34, 0x4d, 0x68, 0x81, 0x9a, 0xb0, 0xc1, 0xcd, 0xd3, 0xd3, 0xd0, 0xc8, 0xbf, 0xb5, 0xab, 0xa4, 0x9f, 0x9c, 0x9d, 0xa0, 0xa5, 0xaa, 0xae, 0xb1, 0xb0, 0xab, 0xa3, 0x96, 0x87, 0x76, 0x63, 0x51, 0x42, 0x36, 0x2f, 0x2d, 0x31, 0x3a, 0x48, 0x59, 0x6b, 0x7e, 0x8e, 0x9c, 0xa6, 0xaa, 0xa9, 0xa3, 0x98, 0x8a, 0x7b, 0x6c, 0x5d, 0x52, 0x4a, 0x48, 0x4a, 0x50, 0x5a, 0x67, 0x75, 0x82];
static mut wavemult_offset: i32 = 0;
static mut wavemult_max: i32 = 0;
static mut wavemult: [u8; 128] = [0, 0, 0, 2, 3, 5, 8, 11, 14, 18, 22, 27, 32, 37, 43, 49, 55, 62, 69, 76, 83, 90, 98, 105, 113, 121, 128, 136, 144, 152, 159, 166, 174, 181, 188, 194, 201, 207, 213, 218, 224, 228, 233, 237, 240, 244, 246, 249, 251, 252, 253, 253, 253, 253, 252, 251, 249, 246, 244, 240, 237, 233, 228, 224, 218, 213, 207, 201, 194, 188, 181, 174, 166, 159, 152, 144, 136, 128, 121, 113, 105, 98, 90, 83, 76, 69, 62, 55, 49, 43, 37, 32, 27, 22, 18, 14, 11, 8, 5, 3, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
static mut pitch_adjust_tab: [u8; 102] = [64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 86, 87, 88, 89, 91, 92, 93, 94, 96, 97, 98, 100, 101, 103, 104, 105, 107, 108, 110, 111, 113, 115, 116, 118, 119, 121, 123, 124, 126, 128, 130, 132, 133, 135, 137, 139, 141, 143, 145, 147, 149, 151, 153, 155, 158, 160, 162, 164, 167, 169, 171, 174, 176, 179, 181, 184, 186, 189, 191, 194, 197, 199, 202, 205, 208, 211, 214, 217, 220, 223, 226, 229, 232, 236, 239, 242, 246, 249, 252, 254, 255];
static mut pk_shape1: [u8; 257] = [255, 254, 254, 254, 254, 254, 253, 253, 252, 251, 251, 250, 249, 248, 247, 246, 245, 244, 242, 241, 239, 238, 236, 234, 233, 231, 229, 227, 225, 223, 220, 218, 216, 213, 211, 209, 207, 205, 203, 201, 199, 197, 195, 193, 191, 189, 187, 185, 183, 180, 178, 176, 173, 171, 169, 166, 164, 161, 159, 156, 154, 151, 148, 146, 143, 140, 138, 135, 132, 129, 126, 123, 120, 118, 115, 112, 108, 105, 102, 99, 96, 95, 93, 91, 90, 88, 86, 85, 83, 82, 80, 79, 77, 76, 74, 73, 72, 70, 69, 68, 67, 66, 64, 63, 62, 61, 60, 59, 58, 57, 56, 55, 55, 54, 53, 52, 52, 51, 50, 50, 49, 48, 48, 47, 47, 46, 46, 46, 45, 45, 45, 44, 44, 44, 44, 44, 44, 44, 43, 43, 43, 43, 44, 43, 42, 42, 41, 40, 40, 39, 38, 38, 37, 36, 36, 35, 35, 34, 33, 33, 32, 32, 31, 30, 30, 29, 29, 28, 28, 27, 26, 26, 25, 25, 24, 24, 23, 23, 22, 22, 21, 21, 20, 20, 19, 19, 18, 18, 18, 17, 17, 16, 16, 15, 15, 15, 14, 14, 13, 13, 13, 12, 12, 11, 11, 11, 10, 10, 10, 9, 9, 9, 8, 8, 8, 7, 7, 7, 7, 6, 6, 6, 5, 5, 5, 5, 4, 4, 4, 4, 4, 3, 3, 3, 3, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
static mut pk_shape2: [u8; 257] = [255, 254, 254, 254, 254, 254, 254, 254, 254, 254, 253, 253, 253, 253, 252, 252, 252, 251, 251, 251, 250, 250, 249, 249, 248, 248, 247, 247, 246, 245, 245, 244, 243, 243, 242, 241, 239, 237, 235, 233, 231, 229, 227, 225, 223, 221, 218, 216, 213, 211, 208, 205, 203, 200, 197, 194, 191, 187, 184, 181, 178, 174, 171, 167, 163, 160, 156, 152, 148, 144, 140, 136, 132, 127, 123, 119, 114, 110, 105, 100, 96, 94, 91, 88, 86, 83, 81, 78, 76, 74, 71, 69, 66, 64, 62, 60, 57, 55, 53, 51, 49, 47, 44, 42, 40, 38, 36, 34, 32, 30, 29, 27, 25, 23, 21, 19, 18, 16, 14, 12, 11, 9, 7, 6, 4, 3, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
static mut pk_shape: *mut u8 = null_mut();

/// wavegen.cpp:239
pub unsafe fn WcmdqStop() {
    wcmdq_head = 0;
    wcmdq_tail = 0;
}

/// wavegen.cpp:257
pub unsafe fn WcmdqFree() -> i32 {
    let mut i: i32 = 0;
    i = wcmdq_head - wcmdq_tail;
    if i <= 0 {
        i += N_WCMDQ;
    }
    return i;
}

/// wavegen.cpp:265
pub unsafe fn WcmdqUsed() -> i32 {
    return N_WCMDQ - WcmdqFree();
}

/// wavegen.cpp:270
pub unsafe fn WcmdqInc() {
    wcmdq_tail += 1;
    if wcmdq_tail >= N_WCMDQ {
        wcmdq_tail = 0;
    }
}

/// wavegen.cpp:278
unsafe fn WcmdqIncHead() {
    wcmdq_head += 1;
    if wcmdq_head >= N_WCMDQ {
        wcmdq_head = 0;
    }
}

/// wavegen.cpp:331
pub unsafe fn WavegenInit(mut rate: i32, mut wavemult_fact: i32) {
    let mut ix: i32 = 0;
    let mut x: f64 = 0.0;
    if wavemult_fact == 0 {
        wavemult_fact = 60;
    }
    wvoice = null_mut();
    samplerate = rate;
    PHASE_INC_FACTOR = 0x8000000 / samplerate;
    Flutter_inc = (64 * samplerate) / rate;
    samplecount = 0;
    nsamples = 0;
    wavephase = 0x7fffffff;
    wdata.amplitude = 32;
    wdata.amplitude_fmt = 100;
    ix = 0;
    while ix < N_EMBEDDED_VALUES {
        *a0(&raw mut embedded_value).offset(ix as isize) = *a0(&raw mut embedded_default).offset(ix as isize);
        ix += 1;
    }
    wavemult_max = (samplerate * wavemult_fact) / (256 * 50);
    if wavemult_max > N_WAVEMULT {
        wavemult_max = N_WAVEMULT;
    }
    wavemult_offset = wavemult_max / 2;
    if samplerate != 22050 {
        ix = 0;
        while ix < wavemult_max {
            x = 127.0 * (1.0 - cos(((M_PI * 2.0) * (ix as f64)) / (wavemult_max as f64)));
            *a0(&raw mut wavemult).offset(ix as isize) = d2i32(x) as u8;
            ix += 1;
        }
    }
    pk_shape = a0(&raw mut pk_shape2);
    KlattInit();
}

/// wavegen.cpp:376
pub unsafe fn WavegenFini() {
    KlattFini();
}

/// wavegen.cpp:383
pub unsafe fn GetAmplitude() -> i32 {
    let mut amp: i32 = 0;
    static mut amp_emphasis: [u8; 5] = [16, 16, 10, 16, 22];
    amp = (embedded_value[EMBED_A as usize] * 55) / 100;
    general_amplitude = (amp * ((*a0(&raw mut amp_emphasis).offset(embedded_value[EMBED_F as usize] as isize)) as i32)) / 16;
    return general_amplitude;
}

/// wavegen.cpp:395
unsafe fn WavegenSetEcho() {
    if wvoice.is_null() {
        return;
    }
    let mut delay: i32 = 0;
    let mut amp: i32 = 0;
    voicing = (*wvoice).voicing;
    delay = (*wvoice).echo_delay;
    amp = (*wvoice).echo_amp;
    if delay >= N_ECHO_BUF {
        delay = N_ECHO_BUF - 1;
    }
    if amp > 100 {
        amp = 100;
    }
    memset(a0(&raw mut echo_buf) as *mut u8, 0, size_of::<[i16; 5500]>() as u64);
    echo_tail = 0;
    if embedded_value[EMBED_H as usize] > 0 {
        amp = embedded_value[EMBED_H as usize];
        delay = 130;
    }
    if delay == 0 {
        amp = 0;
    }
    echo_head = (delay * samplerate) / 1000;
    echo_length = echo_head;
    if amp == 0 {
        echo_length = 0;
    }
    if amp > 20 {
        echo_length = echo_head * 2;
    }
    echo_amp = amp;
    general_amplitude = GetAmplitude();
    general_amplitude = (general_amplitude * (500 - amp)) / 500;
}

/// wavegen.cpp:438
pub unsafe fn PeaksToHarmspect(mut wavegenPeaks: *mut wavegen_peaks_t, mut pitch: i32, mut htab: *mut i32, mut control: i32) -> i32 {
    if wvoice.is_null() {
        return 1;
    }
    let mut f: i32 = 0;
    let mut p: *mut wavegen_peaks_t = null_mut();
    let mut fp: i32 = 0;
    let mut fhi: i32 = 0;
    let mut h: i32 = 0;
    let mut pk: i32 = 0;
    let mut hmax: i32 = 0;
    let mut hmax_samplerate: i32 = 0;
    let mut x: i32 = 0;
    let mut h1: i32 = 0;
    hmax = ((*wavegenPeaks.offset((*wvoice).n_harmonic_peaks as isize)).freq + (*wavegenPeaks.offset((*wvoice).n_harmonic_peaks as isize)).right) / pitch;
    if hmax >= MAX_HARMONIC {
        hmax = MAX_HARMONIC - 1;
    }
    hmax_samplerate = (((samplerate * 19) / 40) << 16) / pitch;
    if hmax > hmax_samplerate {
        hmax = hmax_samplerate;
    }
    h = 0;
    while h <= hmax {
        *htab.offset(h as isize) = 0;
        h += 1;
    }
    pk = 0;
    while pk <= (*wvoice).n_harmonic_peaks {
        'c4: {
            p = wavegenPeaks.offset(pk as isize);
            if ((*p).height == 0) || (({ let v_: i32 = (*p).freq; fp = v_; v_ }) == 0) {
                break 'c4;
            }
            fhi = (*p).freq + (*p).right;
            h = (((*p).freq - (*p).left) / pitch) + 1;
            if h <= 0 {
                h = 1;
            }
            f = pitch * h;
            while f < fp {
                { let q_ = htab.offset(post(&raw mut h, 1) as isize); *q_ += ((*pk_shape.offset(((fp - f) / ((*p).left >> 8)) as isize)) as i32) * (*p).height; }
                f += pitch;
            }
            while f < fhi {
                { let q_ = htab.offset(post(&raw mut h, 1) as isize); *q_ += ((*pk_shape.offset(((f - fp) / ((*p).right >> 8)) as isize)) as i32) * (*p).height; }
                f += pitch;
            }
        }
        pk += 1;
    }
    let mut y: i32 = 0;
    let mut h2: i32 = 0;
    y = (*wavegenPeaks.offset(1)).height * 10;
    h2 = (1000 << 16) / pitch;
    if h2 > 0 {
        x = y / h2;
        h = 1;
        while y > 0 {
            { let q_ = htab.offset(post(&raw mut h, 1) as isize); *q_ += y; }
            y -= x;
        }
    }
    while pk < N_PEAKS {
        x = (*wavegenPeaks.offset(pk as isize)).height >> 14;
        *a0(&raw mut peak_height).offset(pk as isize) = ((x * x) * 5) / 2;
        if control == 0 {
            *a0(&raw mut peak_harmonic).offset(pk as isize) = (*wavegenPeaks.offset(pk as isize)).freq / pitch;
        }
        if (*a0(&raw mut peak_harmonic).offset(pk as isize)) >= hmax_samplerate {
            *a0(&raw mut peak_height).offset(pk as isize) = 0;
        }
        pk += 1;
    }
    f = 0;
    h = 0;
    while h <= hmax {
        x = (*htab.offset(h as isize)) >> 15;
        *htab.offset(h as isize) = (x * x) >> 8;
        let mut ix: i32 = 0;
        if ({ let v_: i32 = f >> 19; ix = v_; v_ }) < N_TONE_ADJUST {
            *htab.offset(h as isize) = ((*htab.offset(h as isize)) * ((*(a0(&raw mut (*wvoice).tone_adjust)).offset(ix as isize)) as i32)) >> 13;
        }
        h += 1; f += pitch;
    }
    h1 = (*htab.offset(1)) * option_harmonic1;
    *htab.offset(1) = h1 / 8;
    if (control & 1) != 0 {
        h = 1;
        while h < N_LOWHARM {
            *a0(&raw mut harm_inc).offset(h as isize) = ((*htab.offset(h as isize)) - (*harmspect.offset(h as isize))) >> 3;
            h += 1;
        }
    }
    return hmax;
}

/// wavegen.cpp:543
unsafe fn AdvanceParameters() {
    if wvoice.is_null() {
        return;
    }
    let mut x: i32 = 0;
    let mut ix: i32 = 0;
    static mut Flutter_ix: i32 = 0;
    wdata.pitch_ix += wdata.pitch_inc;
    if ({ let v_: i32 = wdata.pitch_ix >> 8; ix = v_; v_ }) > 127 {
        ix = 127;
    }
    x = ((*wdata.pitch_env.offset(ix as isize)) as i32) * wdata.pitch_range;
    if !wdata.pitch_env.is_null() {
        x = ((*wdata.pitch_env.offset(ix as isize)) as i32) * wdata.pitch_range;
    }
    wdata.pitch = (x >> 8) + wdata.pitch_base;
    amp_ix += amp_inc;
    if Flutter_ix >= (N_FLUTTER * 64) {
        Flutter_ix = 0;
    }
    x = (((*a0(&raw mut Flutter_tab).offset((Flutter_ix >> 6) as isize)) as i32) - 0x80) * flutter_amp;
    Flutter_ix += Flutter_inc;
    wdata.pitch += x;
    if const_f0 != 0 {
        wdata.pitch = const_f0 << 12;
    }
    if wdata.pitch < 102400 {
        wdata.pitch = 102400;
    }
    if samplecount == samplecount_start {
        return;
    }
    ix = 0;
    while ix <= (*wvoice).n_harmonic_peaks {
        (*a0(&raw mut peaks).offset(ix as isize)).freq1 += (*a0(&raw mut peaks).offset(ix as isize)).freq_inc;
        (*a0(&raw mut peaks).offset(ix as isize)).freq = d2i32((*a0(&raw mut peaks).offset(ix as isize)).freq1);
        (*a0(&raw mut peaks).offset(ix as isize)).height1 += (*a0(&raw mut peaks).offset(ix as isize)).height_inc;
        if ({ let v_: i32 = d2i32((*a0(&raw mut peaks).offset(ix as isize)).height1); (*a0(&raw mut peaks).offset(ix as isize)).height = v_; v_ }) < 0 {
            (*a0(&raw mut peaks).offset(ix as isize)).height = 0;
        }
        (*a0(&raw mut peaks).offset(ix as isize)).left1 += (*a0(&raw mut peaks).offset(ix as isize)).left_inc;
        (*a0(&raw mut peaks).offset(ix as isize)).left = d2i32((*a0(&raw mut peaks).offset(ix as isize)).left1);
        if ix < 3 {
            (*a0(&raw mut peaks).offset(ix as isize)).right1 += (*a0(&raw mut peaks).offset(ix as isize)).right_inc;
            (*a0(&raw mut peaks).offset(ix as isize)).right = d2i32((*a0(&raw mut peaks).offset(ix as isize)).right1);
        } else {
            (*a0(&raw mut peaks).offset(ix as isize)).right = (*a0(&raw mut peaks).offset(ix as isize)).left;
        }
        ix += 1;
    }
    while ix < 8 {
        if ix < 7 {
            (*a0(&raw mut peaks).offset(ix as isize)).freq1 += (*a0(&raw mut peaks).offset(ix as isize)).freq_inc;
            (*a0(&raw mut peaks).offset(ix as isize)).freq = d2i32((*a0(&raw mut peaks).offset(ix as isize)).freq1);
        }
        (*a0(&raw mut peaks).offset(ix as isize)).height1 += (*a0(&raw mut peaks).offset(ix as isize)).height_inc;
        if ({ let v_: i32 = d2i32((*a0(&raw mut peaks).offset(ix as isize)).height1); (*a0(&raw mut peaks).offset(ix as isize)).height = v_; v_ }) < 0 {
            (*a0(&raw mut peaks).offset(ix as isize)).height = 0;
        }
        ix += 1;
    }
}

/// wavegen.cpp:606
unsafe fn resonator(mut r: *mut RESONATOR, mut input: f64) -> f64 {
    let mut x: f64 = 0.0;
    x = (((*r).c)).mul_add((*r).x2, ((*r).a).mul_add(input, (*r).b * (*r).x1));
    (*r).x2 = (*r).x1;
    (*r).x1 = x;
    return x;
}

/// wavegen.cpp:617
unsafe fn setresonator(mut rp: *mut RESONATOR, mut freq: i32, mut bwidth: i32, mut init: i32) {
    let mut x: f64 = 0.0;
    let mut arg: f64 = 0.0;
    if init != 0 {
        (*rp).x1 = 0.0;
        (*rp).x2 = 0.0;
    }
    arg = minus_pi_t * (bwidth as f64);
    x = exp(arg);
    (*rp).c = -(x * x);
    arg = two_pi_t * (freq as f64);
    (*rp).b = (x * cos(arg)) * 2.0;
    (*rp).a = (1.0 - (*rp).b) - (*rp).c;
}

/// wavegen.cpp:642
pub unsafe fn InitBreath() {
    let mut ix: i32 = 0;
    minus_pi_t = (-M_PI) / (samplerate as f64);
    two_pi_t = (-2.0) * minus_pi_t;
    ix = 0;
    while ix < N_PEAKS {
        setresonator(a0(&raw mut rbreath).offset(ix as isize), 2000, 200, 1);
        ix += 1;
    }
}

/// wavegen.cpp:653
unsafe fn SetBreath() {
    let mut pk: i32 = 0;
    if wvoice.is_null() || ((*wvoice).breath[0] == 0) {
        return;
    }
    pk = 1;
    while pk < N_PEAKS {
        if (*(a0(&raw mut (*wvoice).breath)).offset(pk as isize)) != 0 {
            setresonator(a0(&raw mut rbreath).offset(pk as isize), (*a0(&raw mut peaks).offset(pk as isize)).freq >> 16, *(a0(&raw mut (*wvoice).breathw)).offset(pk as isize), 0);
        }
        pk += 1;
    }
}

/// wavegen.cpp:669
unsafe fn ApplyBreath() -> i32 {
    if wvoice.is_null() {
        return 0;
    }
    let mut value: i32 = 0;
    let mut noise: i32 = 0;
    let mut ix: i32 = 0;
    noise = espeak_rand(-8192, 0x1fff);
    ix = 1;
    while ix < N_PEAKS {
        let mut amp: i32 = 0;
        if ({ let v_: i32 = *(a0(&raw mut (*wvoice).breath)).offset(ix as isize); amp = v_; v_ }) != 0 {
            amp *= (*a0(&raw mut peaks).offset(ix as isize)).height >> 14;
            value += d2i32(resonator(a0(&raw mut rbreath).offset(ix as isize), noise as f64)) * amp;
        }
        ix += 1;
    }
    return value;
}

/// wavegen.cpp:691
unsafe fn Wavegen(mut length: i32, mut modulation: i32, mut resume: bool, mut fr1: *mut frame_t, mut fr2: *mut frame_t, mut wavegenVoice: *mut voice_t) -> i32 {
    if resume == false {
        SetSynth(length, modulation, fr1, fr2, wavegenVoice);
    }
    if wavegenVoice.is_null() {
        return 0;
    }
    let mut waveph: u16 = 0;
    let mut theta: u16 = 0;
    let mut total: i32 = 0;
    let mut h: i32 = 0;
    let mut ix: i32 = 0;
    let mut z: i32 = 0;
    let mut z1: i32 = 0;
    let mut z2: i32 = 0;
    let mut echo: i32 = 0;
    let mut ov: i32 = 0;
    static mut maxh: i32 = 0;
    static mut maxh2: i32 = 0;
    let mut pk: i32 = 0;
    let mut c: i8 = 0;
    let mut sample: i32 = 0;
    let mut amp: i32 = 0;
    let mut modn_amp: i32 = 1;
    let mut modn_period: i32 = 0;
    static mut agc: i32 = 256;
    static mut h_switch_sign: i32 = 0;
    static mut cycle_count: i32 = 0;
    static mut amplitude2: i32 = 0;
    loop {
        if (end_wave == 0) && (samplecount == nsamples) {
            return 0;
        }
        if (samplecount & 0x3f) == 0 {
            if samplecount == 0 {
                hswitch = 0;
                harmspect = a0(&raw mut hspect[0]);
                maxh2 = PeaksToHarmspect(a0(&raw mut peaks), wdata.pitch << 4, a0(&raw mut hspect[0]), 0);
                amplitude2 = ((wdata.amplitude * (wdata.pitch >> 8)) * wdata.amplitude_fmt) / (10000 << 3);
                h_switch_sign = 890 / (wdata.pitch >> 12);
            } else {
                AdvanceParameters();
            }
            phaseinc = (wdata.pitch >> 7) * PHASE_INC_FACTOR;
            cycle_samples = samplerate / (wdata.pitch >> 12);
            hf_factor = wdata.pitch >> 11;
            maxh = maxh2;
            harmspect = a0(&raw mut (*a0(&raw mut hspect).offset(hswitch as isize)));
            hswitch ^= 1;
            maxh2 = PeaksToHarmspect(a0(&raw mut peaks), wdata.pitch << 4, a0(&raw mut (*a0(&raw mut hspect).offset(hswitch as isize))), 1);
            SetBreath();
        } else if (samplecount & 0x07) == 0 {
            h = 1;
            while ((h < N_LOWHARM) && (h <= maxh2)) && (h <= maxh) {
                *harmspect.offset(h as isize) += *a0(&raw mut harm_inc).offset(h as isize);
                h += 1;
            }
            if agc < 256 {
                agc += 1;
            }
        }
        samplecount += 1;
        if wavephase > 0 {
            wavephase += phaseinc;
            if wavephase < 0 {
                cbytes = wavemult_offset - (cycle_samples / 2);
                if samplecount > nsamples {
                    return 0;
                }
                cycle_count += 1;
                pk = (*wavegenVoice).n_harmonic_peaks + 1;
                while pk < N_PEAKS {
                    *a0(&raw mut peak_harmonic).offset(pk as isize) = (((*a0(&raw mut peaks).offset(pk as isize)).freq / (wdata.pitch * 8)) + 1) / 2;
                    pk += 1;
                }
                amplitude2 = ((wdata.amplitude * (wdata.pitch >> 8)) * wdata.amplitude_fmt) / (10000 << 3);
                if glottal_flag > 0 {
                    if glottal_flag == 3 {
                        if (nsamples - samplecount) < (cycle_samples * 2) {
                            glottal_flag = 2;
                            amplitude2 = (amplitude2 * glottal_reduce) / 256;
                        }
                    } else if glottal_flag == 4 {
                        glottal_flag = 2;
                        amplitude2 = (amplitude2 * glottal_reduce) / 256;
                    } else {
                        glottal_flag -= 1;
                    }
                }
                if !amplitude_env.is_null() {
                    if ({ let v_: i32 = amp_ix >> 8; ix = v_; v_ }) > 127 {
                        ix = 127;
                    }
                    amp = (*amplitude_env.offset(ix as isize)) as i32;
                    amplitude2 = (amplitude2 * amp) / 128;
                }
                modn_period = 0;
                if (*voice).roughness < N_ROUGHNESS {
                    modn_period = (*(a0(&raw mut (*a0(&raw mut modulation_tab).offset((*voice).roughness as isize)))).offset(modulation_type as isize)) as i32;
                    modn_amp = modn_period & 0xf;
                    modn_period = modn_period >> 4;
                }
                if modn_period != 0 {
                    if modn_period == 0xf {
                        amplitude2 = (amplitude2 * modn_amp) / 16;
                        modulation_type = 0;
                    } else {
                        if (cycle_count % modn_period) == 0 {
                            amplitude2 = (amplitude2 * modn_amp) / 16;
                        }
                    }
                }
            }
        } else {
            wavephase += phaseinc;
        }
        waveph = (wavephase >> 16) as u16;
        total = 0;
        cbytes += 1;
        if (cbytes >= 0) && (cbytes < wavemult_max) {
            pk = (*wavegenVoice).n_harmonic_peaks + 1;
            while pk < N_PEAKS {
                theta = ((*a0(&raw mut peak_harmonic).offset(pk as isize)) * (waveph as i32)) as u16;
                total += ((*a0(&raw mut sin_tab).offset(((theta as i32) >> 5) as isize)) as i32) * (*a0(&raw mut peak_height).offset(pk as isize));
                pk += 1;
            }
            total = (total / hf_factor) * ((*a0(&raw mut wavemult).offset(cbytes as isize)) as i32);
        }
        theta = waveph;
        h = 1;
        while h <= h_switch_sign {
            total += ((*a0(&raw mut sin_tab).offset(((theta as i32) >> 5) as isize)) as i32) * (*harmspect.offset(h as isize));
            theta = ((theta as i32) + (waveph as i32)) as u16;
            h += 1;
        }
        while h <= maxh {
            total -= ((*a0(&raw mut sin_tab).offset(((theta as i32) >> 5) as isize)) as i32) * (*harmspect.offset(h as isize));
            theta = ((theta as i32) + (waveph as i32)) as u16;
            h += 1;
        }
        if voicing != 64 {
            total = (total >> 6) * voicing;
        }
        if (*wavegenVoice).breath[0] != 0 {
            total += ApplyBreath();
        }
        z2 = 0;
        if wdata.mix_wavefile_ix < wdata.n_mix_wavefile {
            if wdata.mix_wave_scale == 0 {
                c = (*wdata.mix_wavefile.offset(((wdata.mix_wavefile_ix + wdata.mix_wavefile_offset) + 1) as isize)) as i8;
                sample = ((*wdata.mix_wavefile.offset((wdata.mix_wavefile_ix + wdata.mix_wavefile_offset) as isize)) as i32) + ((c as i32) * 256);
                wdata.mix_wavefile_ix += 2;
            } else {
                sample = (((*wdata.mix_wavefile.offset((wdata.mix_wavefile_offset + post(&raw mut wdata.mix_wavefile_ix, 1)) as isize)) as i8) as i32) * wdata.mix_wave_scale;
            }
            z2 = (sample * wdata.amplitude_v) >> 10;
            z2 = (z2 * wdata.mix_wave_amp) / 32;
            if (wdata.mix_wavefile_ix + wdata.mix_wavefile_offset) >= wdata.mix_wavefile_max {
                wdata.mix_wavefile_offset -= (wdata.mix_wavefile_max * 3) / 4;
            }
        }
        z1 = z2 + (((total >> 8) * amplitude2) >> 13);
        echo = ((*a0(&raw mut echo_buf).offset(post(&raw mut echo_tail, 1) as isize)) as i32) * echo_amp;
        z1 += echo >> 8;
        if echo_tail >= N_ECHO_BUF {
            echo_tail = 0;
        }
        z = (z1 * agc) >> 8;
        if z >= 32768 {
            ov = (8388608 / z1) - 1;
            if ov < agc {
                agc = ov;
            }
            z = (z1 * agc) >> 8;
        } else if z <= (-32768) {
            ov = ((-8388608) / z1) - 1;
            if ov < agc {
                agc = ov;
            }
            z = (z1 * agc) >> 8;
        }
        *post(&raw mut out_ptr, 1) = z as u8;
        *post(&raw mut out_ptr, 1) = (z >> 8) as u8;
        if (!output_hooks.is_null()) && ((*output_hooks).outputVoiced).is_some() {
            ((*output_hooks).outputVoiced).unwrap()(z as i16);
        }
        *a0(&raw mut echo_buf).offset(post(&raw mut echo_head, 1) as isize) = z as i16;
        if echo_head >= N_ECHO_BUF {
            echo_head = 0;
        }
        if out_ptr.offset(2) > out_end {
            return 1;
        }
    }
    0
}

/// wavegen.cpp:913
unsafe fn PlaySilence(mut length: i32, mut resume: bool) -> i32 {
    static mut n_samples: i32 = 0;
    nsamples = 0;
    samplecount = 0;
    wavephase = 0x7fffffff;
    if length == 0 {
        return 0;
    }
    if resume == false {
        n_samples = length;
    }
    let mut value: i32 = 0;
    while post(&raw mut n_samples, -1) > 0 {
        value = (((*a0(&raw mut echo_buf).offset(post(&raw mut echo_tail, 1) as isize)) as i32) * echo_amp) >> 8;
        if echo_tail >= N_ECHO_BUF {
            echo_tail = 0;
        }
        *post(&raw mut out_ptr, 1) = value as u8;
        *post(&raw mut out_ptr, 1) = (value >> 8) as u8;
        if (!output_hooks.is_null()) && ((*output_hooks).outputSilence).is_some() {
            ((*output_hooks).outputSilence).unwrap()(value as i16);
        }
        *a0(&raw mut echo_buf).offset(post(&raw mut echo_head, 1) as isize) = value as i16;
        if echo_head >= N_ECHO_BUF {
            echo_head = 0;
        }
        if out_ptr.offset(2) > out_end {
            return 1;
        }
    }
    return 0;
}

/// wavegen.cpp:948
unsafe fn PlayWave(mut length: i32, mut resume: bool, mut data: *mut u8, mut scale: i32, mut amp: i32) -> i32 {
    static mut n_samples: i32 = 0;
    static mut ix: i32 = 0;
    let mut value: i32 = 0;
    let mut c: i8 = 0;
    if resume == false {
        n_samples = length;
        ix = 0;
    }
    nsamples = 0;
    samplecount = 0;
    while post(&raw mut n_samples, -1) > 0 {
        if scale == 0 {
            c = (*data.offset((ix + 1) as isize)) as i8;
            value = ((*data.offset(ix as isize)) as i32) + ((c as i32) * 256);
            ix += 2;
        } else {
            value = (((*data.offset(post(&raw mut ix, 1) as isize)) as i8) as i32) * scale;
        }
        value *= consonant_amp * general_amplitude;
        value = value >> 10;
        value = (value * amp) / 32;
        value += (((*a0(&raw mut echo_buf).offset(post(&raw mut echo_tail, 1) as isize)) as i32) * echo_amp) >> 8;
        if value > 32767 {
            value = 32767;
        } else if value < (-32768) {
            value = -32768;
        }
        if echo_tail >= N_ECHO_BUF {
            echo_tail = 0;
        }
        *out_ptr.offset(0) = value as u8;
        *out_ptr.offset(1) = (value >> 8) as u8;
        if (!output_hooks.is_null()) && ((*output_hooks).outputUnvoiced).is_some() {
            ((*output_hooks).outputUnvoiced).unwrap()(value as i16);
        }
        out_ptr = out_ptr.offset(2);
        *a0(&raw mut echo_buf).offset(post(&raw mut echo_head, 1) as isize) = ((value * 3) / 4) as i16;
        if echo_head >= N_ECHO_BUF {
            echo_head = 0;
        }
        if out_ptr.offset(2) > out_end {
            return 1;
        }
    }
    return 0;
}

/// wavegen.cpp:1002
unsafe fn SetWithRange0(mut value: i32, mut max: i32) -> i32 {
    if value < 0 {
        return 0;
    }
    if value > max {
        return max;
    }
    return value;
}

/// wavegen.cpp:1011
unsafe fn SetPitchFormants() {
    if wvoice.is_null() {
        return;
    }
    let mut ix: i32 = 0;
    let mut factor: i32 = 256;
    let mut pitch_value: i32 = 0;
    if ({ let v_: i32 = embedded_value[EMBED_P as usize]; pitch_value = v_; v_ }) > MAX_PITCH_VALUE {
        pitch_value = MAX_PITCH_VALUE;
    }
    if pitch_value > 50 {
        factor = 256 + ((25 * (pitch_value - 50)) / 50);
    }
    ix = 0;
    while ix <= 5 {
        *(a0(&raw mut (*wvoice).freq)).offset(ix as isize) = ((((*(a0(&raw mut (*wvoice).freq2)).offset(ix as isize)) as i32) * factor) / 256) as i16;
        ix += 1;
    }
    factor = embedded_value[EMBED_T as usize] * 3;
    (*wvoice).height[0] = ((((*wvoice).height2[0] as i32) * (256 - (factor * 2))) / 256) as i16;
    (*wvoice).height[1] = ((((*wvoice).height2[1] as i32) * (256 - factor)) / 256) as i16;
}

/// wavegen.cpp:1037
pub unsafe fn SetEmbedded(mut control: i32, mut value: i32) {
    let mut sign: i32 = 0;
    let mut command: i32 = 0;
    command = control & 0x1f;
    if (control & 0x60) == 0x60 {
        sign = -1;
    } else if (control & 0x60) == 0x40 {
        sign = 1;
    }
    if command < N_EMBEDDED_VALUES {
        if sign == 0 {
            *a0(&raw mut embedded_value).offset(command as isize) = value;
        } else {
            *a0(&raw mut embedded_value).offset(command as isize) += value * sign;
        }
        *a0(&raw mut embedded_value).offset(command as isize) = SetWithRange0(*a0(&raw mut embedded_value).offset(command as isize), *a0(&raw mut embedded_max).offset(command as isize));
    }
    's1: {
        'k6: {
        'k5: {
        'k4: {
        'k3: {
        'k2: {
        match command {
            EMBED_T => break 'k2,
            EMBED_P => break 'k3,
            EMBED_A => break 'k4,
            EMBED_F => break 'k5,
            EMBED_H => break 'k6,
            _ => break 's1,
        }
        }
        // EMBED_T
        WavegenSetEcho();
        }
        // EMBED_P
        SetPitchFormants();
        break 's1;
        }
        // EMBED_A
        general_amplitude = GetAmplitude();
        break 's1;
        }
        // EMBED_F
        general_amplitude = GetAmplitude();
        break 's1;
        }
        // EMBED_H
        WavegenSetEcho();
        break 's1;
    }
}

/// wavegen.cpp:1076
pub unsafe fn WavegenSetVoice(mut v: *mut voice_t) {
    static mut v2: voice_t = zeroed();
    memcpy((&raw mut v2) as *mut u8, v as *mut u8, size_of::<voice_t>() as u64);
    wvoice = &raw mut v2;
    if (*v).peak_shape == 0 {
        pk_shape = a0(&raw mut pk_shape1);
    } else {
        pk_shape = a0(&raw mut pk_shape2);
    }
    consonant_amp = ((*v).consonant_amp * 26) / 100;
    if samplerate <= 11000 {
        consonant_amp = consonant_amp * 2;
        option_harmonic1 = 6;
    }
    WavegenSetEcho();
    SetPitchFormants();
    MarkerEvent(espeakEVENT_SAMPLERATE, 0, (*wvoice).samplerate, 0, out_ptr);
}

/// wavegen.cpp:1098
unsafe fn SetAmplitude(mut length: i32, mut amp_env: *mut u8, mut value: i32) {
    if wvoice.is_null() {
        return;
    }
    amp_ix = 0;
    if length == 0 {
        amp_inc = 0;
    } else {
        amp_inc = ((256 * ENV_LEN) * STEPSIZE) / length;
    }
    wdata.amplitude = (value * general_amplitude) / 16;
    wdata.amplitude_v = ((wdata.amplitude * (*wvoice).consonant_ampv) * 15) / 100;
    amplitude_env = amp_env;
}

/// wavegen.cpp:1115
pub unsafe fn SetPitch2(mut voicet: *mut voice_t, mut pitch1: i32, mut pitch2: i32, mut pitch_base: *mut i32, mut pitch_range: *mut i32) {
    let mut base: i32 = 0;
    let mut range: i32 = 0;
    let mut pitch_value: i32 = 0;
    if pitch1 > pitch2 {
        let mut x: i32 = 0;
        x = pitch1;
        pitch1 = pitch2;
        pitch2 = x;
    }
    if ({ let v_: i32 = embedded_value[EMBED_P as usize]; pitch_value = v_; v_ }) > MAX_PITCH_VALUE {
        pitch_value = MAX_PITCH_VALUE;
    }
    pitch_value -= embedded_value[EMBED_T as usize];
    if pitch_value < 0 {
        pitch_value = 0;
    }
    base = ((*voicet).pitch_base * ((*a0(&raw mut pitch_adjust_tab).offset(pitch_value as isize)) as i32)) / 128;
    range = ((*voicet).pitch_range * embedded_value[EMBED_R as usize]) / 50;
    base -= (range - (*voicet).pitch_range) * 18;
    *pitch_base = base + ((pitch1 * range) / 2);
    *pitch_range = (base + ((pitch2 * range) / 2)) - (*pitch_base);
}

/// wavegen.cpp:1144
unsafe fn SetPitch(mut length: i32, mut env: *mut u8, mut pitch1: i32, mut pitch2: i32) {
    if wvoice.is_null() {
        return;
    }
    if ({ let v_: *mut u8 = env; wdata.pitch_env = v_; v_ }).is_null() {
        wdata.pitch_env = a0(&raw mut env_fall);
    }
    wdata.pitch_ix = 0;
    if length == 0 {
        wdata.pitch_inc = 0;
    } else {
        wdata.pitch_inc = ((256 * ENV_LEN) * STEPSIZE) / length;
    }
    SetPitch2(wvoice, pitch1, pitch2, &raw mut wdata.pitch_base, &raw mut wdata.pitch_range);
    wdata.pitch = ((((*wdata.pitch_env.offset(0)) as i32) * wdata.pitch_range) >> 8) + wdata.pitch_base;
    flutter_amp = (*wvoice).flutter;
}

/// wavegen.cpp:1167
unsafe fn SetSynth(mut length: i32, mut modn: i32, mut fr1: *mut frame_t, mut fr2: *mut frame_t, mut v: *mut voice_t) {
    if wvoice.is_null() || v.is_null() {
        return;
    }
    let mut ix: i32 = 0;
    let mut next: f64 = 0.0;
    let mut length2: i32 = 0;
    let mut length4: i32 = 0;
    let mut qix: i32 = 0;
    static mut glottal_reduce_tab1: [i32; 4] = [0x30, 0x30, 0x40, 0x50];
    static mut glottal_reduce_tab2: [i32; 4] = [0x90, 0xa0, 0xb0, 0xc0];
    end_wave = 1;
    modulation_type = modn & 0xff;
    glottal_flag = 0;
    if (modn & 0x400) != 0 {
        glottal_flag = 3;
        glottal_reduce = *a0(&raw mut glottal_reduce_tab1).offset(((modn >> 8) & 3) as isize);
    }
    if (modn & 0x800) != 0 {
        glottal_flag = 4;
        glottal_reduce = *a0(&raw mut glottal_reduce_tab2).offset(((modn >> 8) & 3) as isize);
    }
    qix = wcmdq_head + 1;
    'l1: loop {
        if qix >= N_WCMDQ {
            qix = 0;
        }
        if qix == wcmdq_tail {
            break 'l1;
        }
        let mut cmd: i32 = (*a0(&raw mut wcmdq).offset(qix as isize))[0] as i32;
        if cmd == WCMD_SPECT {
            end_wave = 0;
            break 'l1;
        }
        if (cmd == WCMD_WAVE) || (cmd == WCMD_PAUSE) {
            break 'l1;
        }
        qix += 1;
    }
    length2 = (length + (STEPSIZE / 2)) & (!0x3f);
    if length2 == 0 {
        length2 = STEPSIZE;
    }
    samplecount_start = samplecount;
    nsamples += length2;
    length4 = length2 / 4;
    peaks[7].freq = ((7800 * ((*v).freq[7] as i32)) + (((*v).freqadd[7] as i32) * 256)) << 8;
    peaks[8].freq = ((9000 * ((*v).freq[8] as i32)) + (((*v).freqadd[8] as i32) * 256)) << 8;
    ix = 0;
    while ix < 8 {
        if ix < 7 {
            (*a0(&raw mut peaks).offset(ix as isize)).freq1 = (((((*(a0(&raw mut (*fr1).ffreq)).offset(ix as isize)) as i32) * ((*(a0(&raw mut (*v).freq)).offset(ix as isize)) as i32)) + (((*(a0(&raw mut (*v).freqadd)).offset(ix as isize)) as i32) * 256)) << 8) as f64;
            (*a0(&raw mut peaks).offset(ix as isize)).freq = d2i32((*a0(&raw mut peaks).offset(ix as isize)).freq1);
            next = (((((*(a0(&raw mut (*fr2).ffreq)).offset(ix as isize)) as i32) * ((*(a0(&raw mut (*v).freq)).offset(ix as isize)) as i32)) + (((*(a0(&raw mut (*v).freqadd)).offset(ix as isize)) as i32) * 256)) << 8) as f64;
            (*a0(&raw mut peaks).offset(ix as isize)).freq_inc = ((next - (*a0(&raw mut peaks).offset(ix as isize)).freq1) * ((STEPSIZE / 4) as f64)) / (length4 as f64);
        }
        (*a0(&raw mut peaks).offset(ix as isize)).height1 = ((((*(a0(&raw mut (*fr1).fheight)).offset(ix as isize)) as i32) * ((*(a0(&raw mut (*v).height)).offset(ix as isize)) as i32)) << 6) as f64;
        (*a0(&raw mut peaks).offset(ix as isize)).height = d2i32((*a0(&raw mut peaks).offset(ix as isize)).height1);
        next = ((((*(a0(&raw mut (*fr2).fheight)).offset(ix as isize)) as i32) * ((*(a0(&raw mut (*v).height)).offset(ix as isize)) as i32)) << 6) as f64;
        (*a0(&raw mut peaks).offset(ix as isize)).height_inc = ((next - (*a0(&raw mut peaks).offset(ix as isize)).height1) * (STEPSIZE as f64)) / (length2 as f64);
        if (ix <= 5) && (ix <= (*wvoice).n_harmonic_peaks) {
            (*a0(&raw mut peaks).offset(ix as isize)).left1 = ((((*(a0(&raw mut (*fr1).fwidth)).offset(ix as isize)) as i32) * ((*(a0(&raw mut (*v).width)).offset(ix as isize)) as i32)) << 10) as f64;
            (*a0(&raw mut peaks).offset(ix as isize)).left = d2i32((*a0(&raw mut peaks).offset(ix as isize)).left1);
            next = ((((*(a0(&raw mut (*fr2).fwidth)).offset(ix as isize)) as i32) * ((*(a0(&raw mut (*v).width)).offset(ix as isize)) as i32)) << 10) as f64;
            (*a0(&raw mut peaks).offset(ix as isize)).left_inc = ((next - (*a0(&raw mut peaks).offset(ix as isize)).left1) * (STEPSIZE as f64)) / (length2 as f64);
            if ix < 3 {
                (*a0(&raw mut peaks).offset(ix as isize)).right1 = ((((*(a0(&raw mut (*fr1).fright)).offset(ix as isize)) as i32) * ((*(a0(&raw mut (*v).width)).offset(ix as isize)) as i32)) << 10) as f64;
                (*a0(&raw mut peaks).offset(ix as isize)).right = d2i32((*a0(&raw mut peaks).offset(ix as isize)).right1);
                next = ((((*(a0(&raw mut (*fr2).fright)).offset(ix as isize)) as i32) * ((*(a0(&raw mut (*v).width)).offset(ix as isize)) as i32)) << 10) as f64;
                (*a0(&raw mut peaks).offset(ix as isize)).right_inc = ((next - (*a0(&raw mut peaks).offset(ix as isize)).right1) * (STEPSIZE as f64)) / (length2 as f64);
            } else {
                (*a0(&raw mut peaks).offset(ix as isize)).right = (*a0(&raw mut peaks).offset(ix as isize)).left;
            }
        }
        ix += 1;
    }
}

/// wavegen.cpp:1252
pub unsafe fn Write4Bytes(mut f: *mut FILE_, mut value: i32) {
    let mut ix: i32 = 0;
    ix = 0;
    while ix < 4 {
        fputc(value & 0xff, f);
        value = value >> 8;
        ix += 1;
    }
}

/// wavegen.cpp:1263
unsafe fn WavegenFill2() -> i32 {
    let mut q: *mut i64 = null_mut();
    let mut length: i32 = 0;
    let mut result: i32 = 0;
    let mut marker_type: i32 = 0;
    static mut resume: bool = false;
    static mut echo_complete: i32 = 0;
    if wdata.pitch < 102400 {
        wdata.pitch = 102400;
    }
    while out_ptr < out_end {
        if WcmdqUsed() <= 0 {
            if echo_complete > 0 {
                resume = PlaySilence(echo_complete, resume) != 0;
                if resume == true {
                    return 0;
                }
            }
            return 1;
        }
        result = 0;
        q = a0(&raw mut (*a0(&raw mut wcmdq).offset(wcmdq_head as isize)));
        length = (*q.offset(1)) as i32;
        's2: {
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
            'k5: {
            'k4: {
            'k3: {
            match (*q.offset(0)) & 0xff {
                9 /* WCMD_PITCH */ => break 'k3,
                16 /* WCMD_PHONEME_ALIGNMENT */ => break 'k4,
                5 /* WCMD_PAUSE */ => break 'k5,
                6 /* WCMD_WAVE */ => break 'k6,
                7 /* WCMD_WAVE2 */ => break 'k7,
                4 /* WCMD_SPECT2 */ => break 'k8,
                3 /* WCMD_SPECT */ => break 'k9,
                2 /* WCMD_KLATT2 */ => break 'k10,
                1 /* WCMD_KLATT */ => break 'k11,
                10 /* WCMD_MARKER */ => break 'k12,
                8 /* WCMD_AMPLITUDE */ => break 'k13,
                11 /* WCMD_VOICE */ => break 'k14,
                12 /* WCMD_EMBEDDED */ => break 'k15,
                14 /* WCMD_FMT_AMPLITUDE */ => break 'k16,
                _ => break 's2,
            }
            }
            // 9 /* WCMD_PITCH */
            SetPitch(length, (*q.offset(2)) as isize as *mut u8, ((*q.offset(3)) >> 16) as i32, ((*q.offset(3)) & 0xffff) as i32);
            break 's2;
            }
            // 16 /* WCMD_PHONEME_ALIGNMENT */
             {
                let mut data: *mut i8 = (*q.offset(1)) as isize as *mut i8;
                ((*output_hooks).outputPhoSymbol).unwrap()(data, (*q.offset(2)) as i32);
                free(data as *mut u8);
            }
            break 's2;
            }
            // 5 /* WCMD_PAUSE */
            if resume == false {
                echo_complete -= length;
            }
            wdata.n_mix_wavefile = 0;
            wdata.amplitude_fmt = 100;
            KlattReset(1);
            result = PlaySilence(length, resume);
            break 's2;
            }
            // 6 /* WCMD_WAVE */
            echo_complete = echo_length;
            wdata.n_mix_wavefile = 0;
            KlattReset(1);
            result = PlayWave(length, resume, (*q.offset(2)) as isize as *mut u8, ((*q.offset(3)) & 0xff) as i32, ((*q.offset(3)) >> 8) as i32);
            break 's2;
            }
            // 7 /* WCMD_WAVE2 */
            wdata.mix_wave_amp = ((*q.offset(3)) >> 8) as i32;
            wdata.mix_wave_scale = ((*q.offset(3)) & 0xff) as i32;
            wdata.n_mix_wavefile = length & 0xffff;
            wdata.mix_wavefile_max = (length >> 16) & 0xffff;
            if wdata.mix_wave_scale == 0 {
                wdata.n_mix_wavefile *= 2;
                wdata.mix_wavefile_max *= 2;
            }
            wdata.mix_wavefile_ix = 0;
            wdata.mix_wavefile_offset = 0;
            wdata.mix_wavefile = (*q.offset(2)) as isize as *mut u8;
            break 's2;
            }
            // 4 /* WCMD_SPECT2 */
            wdata.n_mix_wavefile = 0;
            }
            // 3 /* WCMD_SPECT */
            echo_complete = echo_length;
            result = Wavegen(length & 0xffff, ((*q.offset(1)) >> 16) as i32, resume, (*q.offset(2)) as isize as *mut frame_t, (*q.offset(3)) as isize as *mut frame_t, wvoice);
            break 's2;
            }
            // 2 /* WCMD_KLATT2 */
            wdata.n_mix_wavefile = 0;
            }
            // 1 /* WCMD_KLATT */
            echo_complete = echo_length;
            result = Wavegen_Klatt(length & 0xffff, resume as i32, (*q.offset(2)) as isize as *mut frame_t, (*q.offset(3)) as isize as *mut frame_t, &raw mut wdata, wvoice);
            break 's2;
            }
            // 10 /* WCMD_MARKER */
             {
                marker_type = ((*q.offset(0)) >> 8) as i32;
                Melder_assert((*q.offset(1)) >= 0);
                Melder_assert((*q.offset(1)) <= (INT32_MAX as i64));
                let mut position: u32 = (*q.offset(1)) as u32;
                if marker_type == espeakEVENT_PHONEME {
                    MarkerEvent(marker_type, position, *(q.offset(2) as *mut i32), *(q.offset(2) as *mut i32).offset(1), out_ptr);
                } else if marker_type == espeakEVENT_SENTENCE {
                    MarkerEvent(marker_type, position, 12345, 123456, out_ptr);
                } else if marker_type == espeakEVENT_WORD {
                    MarkerEvent(marker_type, position, 1234567, 12345678, out_ptr);
                } else if marker_type == espeakEVENT_END {
                    MarkerEvent(marker_type, position, 123456789, 1234567890, out_ptr);
                } else {
                    Melder_crash_marcador(marker_type);
                }
                break 's2;
            }
            }
            // 8 /* WCMD_AMPLITUDE */
            SetAmplitude(length, (*q.offset(2)) as isize as *mut u8, (*q.offset(3)) as i32);
            break 's2;
            }
            // 11 /* WCMD_VOICE */
            WavegenSetVoice((*q.offset(2)) as isize as *mut voice_t);
            free(((*q.offset(2)) as isize as *mut voice_t) as *mut u8);
            break 's2;
            }
            // 12 /* WCMD_EMBEDDED */
            SetEmbedded((*q.offset(1)) as i32, (*q.offset(2)) as i32);
            break 's2;
            }
            // 14 /* WCMD_FMT_AMPLITUDE */
            if ({ let v_: i32 = (*q.offset(1)) as i32; wdata.amplitude_fmt = v_; v_ }) == 0 {
                wdata.amplitude_fmt = 100;
            }
            break 's2;
        }
        if result == 0 {
            WcmdqIncHead();
            resume = false;
        } else {
            resume = true;
        }
    }
    return 0;
}

/// wavegen.cpp:1476
pub unsafe fn WavegenFill() -> i32 {
    let mut finished: i32 = 0;
    finished = WavegenFill2();
    return finished;
}

/// wavegen.cpp:1505
pub unsafe fn espeak_ng_SetOutputHooks(mut hooks: *mut espeak_ng_OUTPUT_HOOKS) -> i32 {
    output_hooks = hooks;
    return 0;
}

/// wavegen.cpp:1512
pub unsafe fn espeak_ng_SetConstF0(mut f0: i32) -> i32 {
    const_f0 = f0;
    return ENS_OK;
}
