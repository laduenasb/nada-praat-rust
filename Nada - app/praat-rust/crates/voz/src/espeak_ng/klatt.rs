// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/klatt.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2008 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2013-2016 Reece H. Dunn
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

const NUMBER_OF_SAMPLES: i32 = 100;
static mut nsamples: i32 = 0;
static mut sample_count: i32 = 0;
static mut kt_frame: klatt_frame_t = zeroed();
static mut kt_globals: klatt_global_t = zeroed();
static mut scale_wav_tab: [i32; 6] = [45, 38, 45, 45, 55, 45];
static mut natural_samples2: [i16; 256] = [2583, 2516, 2450, 2384, 2319, 2254, 2191, 2127, 2067, 2005, 1946, 1890, 1832, 1779, 1726, 1675, 1626, 1579, 1533, 1491, 1449, 1409, 1372, 1336, 1302, 1271, 1239, 1211, 1184, 1158, 1134, 1111, 1089, 1069, 1049, 1031, 1013, 996, 980, 965, 950, 936, 921, 909, 895, 881, 869, 855, 843, 830, 818, 804, 792, 779, 766, 754, 740, 728, 715, 702, 689, 676, 663, 651, 637, 626, 612, 601, 588, 576, 564, 552, 540, 530, 517, 507, 496, 485, 475, 464, 454, 443, 434, 424, 414, 404, 394, 385, 375, 366, 355, 347, 336, 328, 317, 308, 299, 288, 280, 269, 260, 250, 240, 231, 220, 212, 200, 192, 181, 172, 161, 152, 142, 133, 123, 113, 105, 94, 86, 76, 67, 57, 49, 39, 30, 22, 11, 4, (-5), (-14), (-23), (-32), (-41), (-50), (-60), (-69), (-78), (-87), (-96), (-107), (-115), (-126), (-134), (-144), (-154), (-164), (-174), (-183), (-193), (-203), (-213), (-222), (-233), (-242), (-252), (-262), (-271), (-281), (-291), (-301), (-310), (-320), (-330), (-339), (-349), (-357), (-368), (-377), (-387), (-397), (-406), (-417), (-426), (-436), (-446), (-456), (-467), (-477), (-487), (-499), (-509), (-521), (-532), (-543), (-555), (-567), (-579), (-591), (-603), (-616), (-628), (-641), (-653), (-666), (-679), (-692), (-705), (-717), (-732), (-743), (-758), (-769), (-783), (-795), (-808), (-820), (-834), (-845), (-860), (-872), (-885), (-898), (-911), (-926), (-939), (-955), (-968), (-986), (-999), (-1018), (-1034), (-1054), (-1072), (-1094), (-1115), (-1138), (-1162), (-1188), (-1215), (-1244), (-1274), (-1307), (-1340), (-1377), (-1415), (-1453), (-1496), (-1538), (-1584), (-1631), (-1680), (-1732), (-1783), (-1839), (-1894), (-1952), (-2010), (-2072), (-2133), (-2196), (-2260), (-2325), (-2390), (-2456), (-2522), (-2589)];
static mut natural_samples: [i16; 100] = [(-310), (-400), 530, 356, 224, 89, 23, (-10), (-58), (-16), 461, 599, 536, 701, 770, 605, 497, 461, 560, 404, 110, 224, 131, 104, (-97), 155, 278, (-154), (-1165), (-598), 737, 125, (-592), 41, 11, (-247), (-10), 65, 92, 80, (-304), 71, 167, (-1), 122, 233, 161, (-43), 278, 479, 485, 407, 266, 650, 134, 80, 236, 68, 260, 269, 179, 53, 140, 275, 293, 296, 104, 257, 152, 311, 182, 263, 245, 125, 314, 140, 44, 203, 230, (-235), (-286), 23, 107, 92, (-91), 38, 464, 443, 176, 98, (-784), (-2449), (-1891), (-1045), (-1600), (-1462), (-1384), (-1261), (-949), (-730)];
static mut peaks: [klatt_peaks_t; 9] = [zeroed(); 9];
static mut end_wave: i32 = 0;
static mut klattp: [i32; 10] = [0; 10];
static mut klattp1: [f64; 10] = [0.0; 10];
static mut klattp_inc: [f64; 10] = [0.0; 10];

/// klatt.cpp:125
unsafe fn resonator(mut r: *mut resonator_t, mut input: f64) -> f64 {
    let mut x: f64 = 0.0;
    x = (((*r).c)).mul_add((*r).p2, ((*r).a).mul_add(input, (*r).b * (*r).p1));
    (*r).p2 = (*r).p1;
    (*r).p1 = x;
    return x;
}

/// klatt.cpp:145
unsafe fn antiresonator(mut r: *mut resonator_t, mut input: f64) -> f64 {
    let mut x: f64 = (((*r).c)).mul_add((*r).p2, ((*r).a).mul_add(input, (*r).b * (*r).p1));
    (*r).p2 = (*r).p1;
    (*r).p1 = input;
    return x;
}

/// klatt.cpp:165
unsafe fn flutter(mut frame: *mut klatt_frame_t) {
    static mut time_count: i32 = 0;
    let mut delta_f0: f64 = 0.0;
    let mut fla: f64 = 0.0;
    let mut flb: f64 = 0.0;
    let mut flc: f64 = 0.0;
    let mut fld: f64 = 0.0;
    let mut fle: f64 = 0.0;
    fla = (kt_globals.f0_flutter as f64) / 50.0;
    flb = (kt_globals.original_f0 as f64) / 100.0;
    flc = sin((M_PI * 12.7) * (time_count as f64));
    fld = sin((M_PI * 7.1) * (time_count as f64));
    fle = sin((M_PI * 4.7) * (time_count as f64));
    delta_f0 = ((fla * flb) * ((flc + fld) + fle)) * 10.0;
    (*frame).F0hz10 = (*frame).F0hz10 + d2i32(delta_f0);
    time_count += 1;
}

/// klatt.cpp:188
unsafe fn sampled_source(mut source_num: i32) -> f64 {
    let mut itemp: i32 = 0;
    let mut ftemp: f64 = 0.0;
    let mut result: f64 = 0.0;
    let mut diff_value: f64 = 0.0;
    let mut current_value: i32 = 0;
    let mut next_value: i32 = 0;
    let mut temp_diff: f64 = 0.0;
    let mut samples: *mut i16 = null_mut();
    if source_num == 0 {
        samples = a0(&raw mut natural_samples);
        kt_globals.num_samples = 100;
    } else {
        samples = a0(&raw mut natural_samples2);
        kt_globals.num_samples = 256;
    }
    if kt_globals.T0 != 0 {
        ftemp = kt_globals.nper as f64;
        ftemp = ftemp / (kt_globals.T0 as f64);
        ftemp = ftemp * (kt_globals.num_samples as f64);
        itemp = d2i32(ftemp);
        temp_diff = ftemp - (itemp as f64);
        current_value = (*samples.offset((itemp % kt_globals.num_samples) as isize)) as i32;
        next_value = (*samples.offset(((itemp + 1) % kt_globals.num_samples) as isize)) as i32;
        diff_value = (next_value as f64) - (current_value as f64);
        diff_value = diff_value * temp_diff;
        result = ((*samples.offset((itemp % kt_globals.num_samples) as isize)) as f64) + diff_value;
        result = result * kt_globals.sample_factor;
    } else {
        result = 0.0;
    }
    return result;
}

/// klatt.cpp:234
unsafe fn parwave(mut frame: *mut klatt_frame_t, mut wdata: *mut WGEN_DATA) -> i32 {
    let mut temp: f64 = 0.0;
    let mut value: i32 = 0;
    let mut outbypas: f64 = 0.0;
    let mut out: f64 = 0.0;
    let mut n4: i32 = 0;
    let mut frics: f64 = 0.0;
    let mut glotout: f64 = 0.0;
    let mut aspiration: f64 = 0.0;
    let mut casc_next_in: f64 = 0.0;
    let mut par_glotout: f64 = 0.0;
    static mut noise: f64 = 0.0;
    static mut klattVoice: f64 = 0.0;
    static mut vlast: f64 = 0.0;
    static mut glotlast: f64 = 0.0;
    static mut sourc: f64 = 0.0;
    let mut ix: i32 = 0;
    flutter(frame);
    kt_globals.ns = 0;
    while kt_globals.ns < kt_globals.nspfr {
        noise = gen_noise(noise);
        if kt_globals.nper > kt_globals.nmod {
            noise *= 0.5;
        }
        frics = kt_globals.amp_frica * noise;
        n4 = 0;
        while n4 < 4 {
            match kt_globals.glsource {
                IMPULSIVE => {
                    klattVoice = impulsive_source();
                }
                NATURAL => {
                    klattVoice = natural_source();
                }
                SAMPLED => {
                    klattVoice = sampled_source(0);
                }
                SAMPLED2 => {
                    klattVoice = sampled_source(1);
                }
                _ => {}
            }
            if kt_globals.nper >= kt_globals.T0 {
                kt_globals.nper = 0;
                pitch_synch_par_reset(frame);
            }
            klattVoice = resonator(a0(&raw mut kt_globals.rsn).offset(RLP as isize), klattVoice);
            kt_globals.nper += 1;
            n4 += 1;
        }
        if kt_globals.glsource == 5 {
            let mut v: f64 = (kt_globals.nper as f64) / (kt_globals.T0 as f64);
            v = v.mul_add(2.0, -1.0);
            klattVoice = v * 6000.0;
        }
        klattVoice = klattVoice.mul_add(kt_globals.onemd, vlast * kt_globals.decay);
        vlast = klattVoice;
        if kt_globals.nper < kt_globals.nopen {
            klattVoice = (kt_globals.amp_breth).mul_add(kt_globals.nrand as f64, klattVoice);
        }
        glotout = kt_globals.amp_voice * klattVoice;
        par_glotout = kt_globals.par_amp_voice * klattVoice;
        aspiration = kt_globals.amp_aspir * noise;
        glotout += aspiration;
        par_glotout += aspiration;
        out = 0.0;
        if kt_globals.synthesis_model != ALL_PARALLEL {
            casc_next_in = antiresonator(a0(&raw mut kt_globals.rsn).offset(Rnz as isize), glotout);
            casc_next_in = resonator(a0(&raw mut kt_globals.rsn).offset(Rnpc as isize), casc_next_in);
            casc_next_in = resonator(a0(&raw mut kt_globals.rsn).offset(R8c as isize), casc_next_in);
            casc_next_in = resonator(a0(&raw mut kt_globals.rsn).offset(R7c as isize), casc_next_in);
            casc_next_in = resonator(a0(&raw mut kt_globals.rsn).offset(R6c as isize), casc_next_in);
            casc_next_in = resonator(a0(&raw mut kt_globals.rsn).offset(R5c as isize), casc_next_in);
            casc_next_in = resonator(a0(&raw mut kt_globals.rsn).offset(R4c as isize), casc_next_in);
            casc_next_in = resonator(a0(&raw mut kt_globals.rsn).offset(R3c as isize), casc_next_in);
            casc_next_in = resonator(a0(&raw mut kt_globals.rsn).offset(R2c as isize), casc_next_in);
            out = resonator(a0(&raw mut kt_globals.rsn).offset(R1c as isize), casc_next_in);
        }
        sourc = par_glotout;
        out += resonator(a0(&raw mut kt_globals.rsn).offset(R1p as isize), sourc);
        out += resonator(a0(&raw mut kt_globals.rsn).offset(Rnpp as isize), sourc);
        sourc = (frics + par_glotout) - glotlast;
        glotlast = par_glotout;
        ix = R2p;
        while ix <= R6p {
            out = resonator(a0(&raw mut kt_globals.rsn).offset(ix as isize), sourc) - out;
            ix += 1;
        }
        outbypas = kt_globals.amp_bypas * sourc;
        out = outbypas - out;
        out = resonator(a0(&raw mut kt_globals.rsn).offset(Rout as isize), out);
        temp = d2i32((out * ((*wdata).amplitude as f64)) * kt_globals.amp_gain0) as f64;
        let mut c: i8 = 0;
        let mut sample: i32 = 0;
        if (*wdata).mix_wavefile_ix < (*wdata).n_mix_wavefile {
            if (*wdata).mix_wave_scale == 0 {
                c = (*((*wdata).mix_wavefile).offset(((*wdata).mix_wavefile_ix + 1) as isize)) as i8;
                sample = ((*((*wdata).mix_wavefile).offset((*wdata).mix_wavefile_ix as isize)) as i32) + ((c as i32) * 256);
                (*wdata).mix_wavefile_ix += 2;
            } else {
                sample = (((*((*wdata).mix_wavefile).offset(post(&raw mut (*wdata).mix_wavefile_ix, 1) as isize)) as i8) as i32) * (*wdata).mix_wave_scale;
            }
            let mut z2: i32 = (sample * (*wdata).amplitude_v) / 1024;
            z2 = (z2 * (*wdata).mix_wave_amp) / 40;
            temp += z2 as f64;
        }
        if kt_globals.fadein < 64 {
            temp = (temp * (kt_globals.fadein as f64)) / 64.0;
            kt_globals.fadein += 1;
        }
        if kt_globals.fadeout > 0 {
            kt_globals.fadeout -= 1;
            temp = (temp * (kt_globals.fadeout as f64)) / 64.0;
            if kt_globals.fadeout == 0 {
                kt_globals.fadein = 0;
            }
        }
        value = d2i32(temp) + ((((*a0(&raw mut echo_buf).offset(post(&raw mut echo_tail, 1) as isize)) as i32) * echo_amp) >> 8);
        if echo_tail >= N_ECHO_BUF {
            echo_tail = 0;
        }
        if value < (-32768) {
            value = -32768;
        }
        if value > 32767 {
            value = 32767;
        }
        *post(&raw mut out_ptr, 1) = value as u8;
        *post(&raw mut out_ptr, 1) = (value >> 8) as u8;
        *a0(&raw mut echo_buf).offset(post(&raw mut echo_head, 1) as isize) = value as i16;
        if echo_head >= N_ECHO_BUF {
            echo_head = 0;
        }
        sample_count += 1;
        if out_ptr.offset(2) > out_end {
            return 1;
        }
        kt_globals.ns += 1;
    }
    return 0;
}

/// klatt.cpp:432
pub unsafe fn KlattReset(mut control: i32) {
    let mut r_ix: i32 = 0;
    if control == 2 {
        kt_globals.FLPhz = (950 * kt_globals.samrate) / 10000;
        kt_globals.BLPhz = (630 * kt_globals.samrate) / 10000;
        kt_globals.minus_pi_t = (-M_PI) / (kt_globals.samrate as f64);
        kt_globals.two_pi_t = (-2.0) * kt_globals.minus_pi_t;
        setabc(kt_globals.FLPhz, kt_globals.BLPhz, a0(&raw mut kt_globals.rsn).offset(RLP as isize));
    }
    if control > 0 {
        kt_globals.nper = 0;
        kt_globals.T0 = 0;
        kt_globals.nopen = 0;
        kt_globals.nmod = 0;
        r_ix = RGL;
        while r_ix < N_RSN {
            (*a0(&raw mut kt_globals.rsn).offset(r_ix as isize)).p1 = 0.0;
            (*a0(&raw mut kt_globals.rsn).offset(r_ix as isize)).p2 = 0.0;
            r_ix += 1;
        }
    }
    r_ix = 0;
    while r_ix <= R6p {
        (*a0(&raw mut kt_globals.rsn).offset(r_ix as isize)).p1 = 0.0;
        (*a0(&raw mut kt_globals.rsn).offset(r_ix as isize)).p2 = 0.0;
        r_ix += 1;
    }
}

/// klatt.cpp:467
pub unsafe fn KlattFini() {

}

/// klatt.cpp:480
unsafe fn frame_init(mut frame: *mut klatt_frame_t) {
    let mut amp_par: [f64; 7] = [0.0; 7];
    static mut amp_par_factor: [f64; 7] = [0.6, 0.4, 0.15, 0.06, 0.04, 0.022, 0.03];
    let mut Gain0_tmp: i32 = 0;
    let mut ix: i32 = 0;
    kt_globals.original_f0 = (*frame).F0hz10 / 10;
    (*frame).AVdb_tmp = (*frame).AVdb - 7;
    if (*frame).AVdb_tmp < 0 {
        (*frame).AVdb_tmp = 0;
    }
    kt_globals.amp_aspir = DBtoLIN((*frame).ASP) * 0.05;
    kt_globals.amp_frica = DBtoLIN((*frame).AF) * 0.25;
    kt_globals.par_amp_voice = DBtoLIN((*frame).AVpdb);
    kt_globals.amp_bypas = DBtoLIN((*frame).AB) * 0.05;
    ix = 0;
    while ix <= 6 {
        *a0(&raw mut amp_par).offset(ix as isize) = DBtoLIN(*(a0(&raw mut (*frame).Ap)).offset(ix as isize)) * (*a0(&raw mut amp_par_factor).offset(ix as isize));
        ix += 1;
    }
    Gain0_tmp = (*frame).Gain0 - 3;
    if Gain0_tmp <= 0 {
        Gain0_tmp = 57;
    }
    kt_globals.amp_gain0 = DBtoLIN(Gain0_tmp) / (kt_globals.scale_wav as f64);
    ix = 1;
    while ix <= 9 {
        setabc(*(a0(&raw mut (*frame).Fhz)).offset(ix as isize), *(a0(&raw mut (*frame).Bhz)).offset(ix as isize), a0(&raw mut kt_globals.rsn).offset(ix as isize));
        if ix <= 5 {
            setabc(*(a0(&raw mut (*frame).Fhz_next)).offset(ix as isize), *(a0(&raw mut (*frame).Bhz_next)).offset(ix as isize), a0(&raw mut kt_globals.rsn_next).offset(ix as isize));
            (*a0(&raw mut kt_globals.rsn).offset(ix as isize)).a_inc = ((*a0(&raw mut kt_globals.rsn_next).offset(ix as isize)).a - (*a0(&raw mut kt_globals.rsn).offset(ix as isize)).a) / 64.0;
            (*a0(&raw mut kt_globals.rsn).offset(ix as isize)).b_inc = ((*a0(&raw mut kt_globals.rsn_next).offset(ix as isize)).b - (*a0(&raw mut kt_globals.rsn).offset(ix as isize)).b) / 64.0;
            (*a0(&raw mut kt_globals.rsn).offset(ix as isize)).c_inc = ((*a0(&raw mut kt_globals.rsn_next).offset(ix as isize)).c - (*a0(&raw mut kt_globals.rsn).offset(ix as isize)).c) / 64.0;
        }
        ix += 1;
    }
    setzeroabc((*frame).Fhz[F_NZ as usize], (*frame).Bhz[F_NZ as usize], a0(&raw mut kt_globals.rsn).offset(Rnz as isize));
    setzeroabc((*frame).Fhz_next[F_NZ as usize], (*frame).Bhz_next[F_NZ as usize], a0(&raw mut kt_globals.rsn_next).offset(Rnz as isize));
    kt_globals.rsn[F_NZ as usize].a_inc = (kt_globals.rsn_next[F_NZ as usize].a - kt_globals.rsn[F_NZ as usize].a) / 64.0;
    kt_globals.rsn[F_NZ as usize].b_inc = (kt_globals.rsn_next[F_NZ as usize].b - kt_globals.rsn[F_NZ as usize].b) / 64.0;
    kt_globals.rsn[F_NZ as usize].c_inc = (kt_globals.rsn_next[F_NZ as usize].c - kt_globals.rsn[F_NZ as usize].c) / 64.0;
    ix = 0;
    while ix <= 6 {
        setabc(*(a0(&raw mut (*frame).Fhz)).offset(ix as isize), *(a0(&raw mut (*frame).Bphz)).offset(ix as isize), a0(&raw mut kt_globals.rsn).offset((Rparallel + ix) as isize));
        (*a0(&raw mut kt_globals.rsn).offset((Rparallel + ix) as isize)).a *= *a0(&raw mut amp_par).offset(ix as isize);
        ix += 1;
    }
    setabc(d2i32(0.0), kt_globals.samrate / 2, a0(&raw mut kt_globals.rsn).offset(Rout as isize));
}

/// klatt.cpp:550
unsafe fn impulsive_source() -> f64 {
    static mut doublet: [f64; 3] = [0.0, 13000000.0, (-13000000.0)];
    static mut vwave: f64 = 0.0;
    if kt_globals.nper < 3 {
        vwave = *a0(&raw mut doublet).offset(kt_globals.nper as isize);
    } else {
        vwave = 0.0;
    }
    return resonator(a0(&raw mut kt_globals.rsn).offset(RGL as isize), vwave);
}

/// klatt.cpp:570
unsafe fn natural_source() -> f64 {
    let mut lgtemp: f64 = 0.0;
    static mut vwave: f64 = 0.0;
    if kt_globals.nper < kt_globals.nopen {
        kt_globals.pulse_shape_a -= kt_globals.pulse_shape_b;
        vwave += kt_globals.pulse_shape_a;
        lgtemp = vwave * 0.028;
        return lgtemp;
    }
    vwave = 0.0;
    return 0.0;
}

/// klatt.cpp:618
unsafe fn pitch_synch_par_reset(mut frame: *mut klatt_frame_t) {
    let mut temp: i32 = 0;
    let mut temp1: f64 = 0.0;
    static mut skew: i32 = 0;
    static mut B0: [i16; 224] = [1200, 1142, 1088, 1038, 991, 948, 907, 869, 833, 799, 768, 738, 710, 683, 658, 634, 612, 590, 570, 551, 533, 515, 499, 483, 468, 454, 440, 427, 415, 403, 391, 380, 370, 360, 350, 341, 332, 323, 315, 307, 300, 292, 285, 278, 272, 265, 259, 253, 247, 242, 237, 231, 226, 221, 217, 212, 208, 204, 199, 195, 192, 188, 184, 180, 177, 174, 170, 167, 164, 161, 158, 155, 153, 150, 147, 145, 142, 140, 137, 135, 133, 131, 128, 126, 124, 122, 120, 119, 117, 115, 113, 111, 110, 108, 106, 105, 103, 102, 100, 99, 97, 96, 95, 93, 92, 91, 90, 88, 87, 86, 85, 84, 83, 82, 80, 79, 78, 77, 76, 75, 75, 74, 73, 72, 71, 70, 69, 68, 68, 67, 66, 65, 64, 64, 63, 62, 61, 61, 60, 59, 59, 58, 57, 57, 56, 56, 55, 55, 54, 54, 53, 53, 52, 52, 51, 51, 50, 50, 49, 49, 48, 48, 47, 47, 46, 46, 45, 45, 44, 44, 43, 43, 42, 42, 41, 41, 41, 41, 40, 40, 39, 39, 38, 38, 38, 38, 37, 37, 36, 36, 36, 36, 35, 35, 35, 35, 34, 34, 33, 33, 33, 33, 32, 32, 32, 32, 31, 31, 31, 31, 30, 30, 30, 30, 29, 29, 29, 29, 28, 28, 28, 28, 27, 27];
    if (*frame).F0hz10 > 0 {
        kt_globals.T0 = (40 * kt_globals.samrate) / (*frame).F0hz10;
        kt_globals.amp_voice = DBtoLIN((*frame).AVdb_tmp);
        kt_globals.nmod = kt_globals.T0;
        if (*frame).AVdb_tmp > 0 {
            kt_globals.nmod >>= 1;
        }
        kt_globals.amp_breth = DBtoLIN((*frame).Aturb) * 0.1;
        kt_globals.nopen = 4 * (*frame).Kopen;
        if (kt_globals.glsource == IMPULSIVE) && (kt_globals.nopen > 263) {
            kt_globals.nopen = 263;
        }
        if kt_globals.nopen >= (kt_globals.T0 - 1) {
            kt_globals.nopen = kt_globals.T0 - 2;
        }
        if kt_globals.nopen < 40 {
            kt_globals.nopen = 40;
        }
        kt_globals.pulse_shape_b = (*a0(&raw mut B0).offset((kt_globals.nopen - 40) as isize)) as f64;
        kt_globals.pulse_shape_a = (kt_globals.pulse_shape_b * (kt_globals.nopen as f64)) * 0.333;
        temp = kt_globals.samrate / kt_globals.nopen;
        setabc(0, temp, a0(&raw mut kt_globals.rsn).offset(RGL as isize));
        temp1 = (kt_globals.nopen as f64) * 0.00833;
        kt_globals.rsn[RGL as usize].a *= temp1 * temp1;
        temp = kt_globals.T0 - kt_globals.nopen;
        if (*frame).Kskew > temp {
            (*frame).Kskew = temp;
        }
        if skew >= 0 {
            skew = (*frame).Kskew;
        } else {
            skew = -((*frame).Kskew);
        }
        kt_globals.T0 = kt_globals.T0 + skew;
        skew = -skew;
    } else {
        kt_globals.T0 = 4;
        kt_globals.amp_voice = 0.0;
        kt_globals.nmod = kt_globals.T0;
        kt_globals.amp_breth = 0.0;
        kt_globals.pulse_shape_a = 0.0;
        kt_globals.pulse_shape_b = 0.0;
    }
    if (kt_globals.T0 != 4) || (kt_globals.ns == 0) {
        kt_globals.decay = 0.033 * ((*frame).TLTdb as f64);
        if kt_globals.decay > 0.0 {
            kt_globals.onemd = 1.0 - kt_globals.decay;
        } else {
            kt_globals.onemd = 1.0;
        }
    }
}

/// klatt.cpp:732
unsafe fn setabc(mut f: i32, mut bw: i32, mut rp: *mut resonator_t) {
    let mut r: f64 = 0.0;
    let mut arg: f64 = 0.0;
    arg = kt_globals.minus_pi_t * (bw as f64);
    r = exp(arg);
    (*rp).c = -(r * r);
    arg = kt_globals.two_pi_t * (f as f64);
    (*rp).b = (r * cos(arg)) * 2.0;
    (*rp).a = (1.0 - (*rp).b) - (*rp).c;
}

/// klatt.cpp:759
unsafe fn setzeroabc(mut f: i32, mut bw: i32, mut rp: *mut resonator_t) {
    let mut r: f64 = 0.0;
    let mut arg: f64 = 0.0;
    f = -f;
    arg = kt_globals.minus_pi_t * (bw as f64);
    r = exp(arg);
    (*rp).c = -(r * r);
    arg = kt_globals.two_pi_t * (f as f64);
    (*rp).b = (r * cos(arg)) * 2.0;
    (*rp).a = (1.0 - (*rp).b) - (*rp).c;
    if (*rp).a != 0.0 {
        (*rp).a = 1.0 / (*rp).a;
        (*rp).c *= -((*rp).a);
        (*rp).b *= -((*rp).a);
    }
}

/// klatt.cpp:802
unsafe fn gen_noise(mut noise: f64) -> f64 {
    let mut temp: i32 = 0;
    static mut nlast: f64 = 0.0;
    temp = espeak_rand(-8191, 8191);
    kt_globals.nrand = temp;
    noise = ((0.75 as f64)).mul_add(nlast, kt_globals.nrand as f64);
    nlast = noise;
    return noise;
}

/// klatt.cpp:834
unsafe fn DBtoLIN(mut dB: i32) -> f64 {
    static mut amptable: [i16; 88] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 7, 8, 9, 10, 11, 13, 14, 16, 18, 20, 22, 25, 28, 32, 35, 40, 45, 51, 57, 64, 71, 80, 90, 101, 114, 128, 142, 159, 179, 202, 227, 256, 284, 318, 359, 405, 455, 512, 568, 638, 719, 881, 911, 1024, 1137, 1276, 1438, 1622, 1823, 2048, 2273, 2552, 2875, 3244, 3645, 4096, 4547, 5104, 5751, 6488, 7291, 8192, 9093, 10207, 11502, 12976, 14582, 16384, 18350, 20644, 23429, 26214, 29491, 32767];
    if (dB < 0) || (dB > 87) {
        return 0.0;
    }
    return ((*a0(&raw mut amptable).offset(dB as isize)) as f64) * 0.001;
}

/// klatt.cpp:860
pub unsafe fn Wavegen_Klatt(mut length: i32, mut resume: i32, mut fr1: *mut frame_t, mut fr2: *mut frame_t, mut wdata: *mut WGEN_DATA, mut wvoice: *mut voice_t) -> i32 {
    if resume == 0 {
        SetSynth_Klatt(length, fr1, fr2, wvoice, 1);
    }
    let mut pk: i32 = 0;
    let mut x: i32 = 0;
    let mut ix: i32 = 0;
    let mut fade: i32 = 0;
    if resume == 0 {
        sample_count = 0;
    }
    while sample_count < nsamples {
        kt_frame.F0hz10 = ((*wdata).pitch * 10) / 4096;
        ix = 0;
        while ix < 6 {
            *a0(&raw mut kt_frame.Fhz).offset(ix as isize) = (*a0(&raw mut peaks).offset(ix as isize)).freq;
            if ix < 4 {
                *a0(&raw mut kt_frame.Bhz).offset(ix as isize) = (*a0(&raw mut peaks).offset(ix as isize)).bw;
            }
            ix += 1;
        }
        ix = 1;
        while ix < 7 {
            *a0(&raw mut kt_frame.Ap).offset(ix as isize) = (*a0(&raw mut peaks).offset(ix as isize)).ap;
            ix += 1;
        }
        kt_frame.AVdb = klattp[KLATT_AV as usize];
        kt_frame.AVpdb = klattp[KLATT_AVp as usize];
        kt_frame.AF = klattp[KLATT_Fric as usize];
        kt_frame.AB = klattp[KLATT_FricBP as usize];
        kt_frame.ASP = klattp[KLATT_Aspr as usize];
        kt_frame.Aturb = klattp[KLATT_Turb as usize];
        kt_frame.Kskew = klattp[KLATT_Skew as usize];
        kt_frame.TLTdb = klattp[KLATT_Tilt as usize];
        kt_frame.Kopen = klattp[KLATT_Kopen as usize];
        pk = 0;
        while pk < N_PEAKS {
            (*a0(&raw mut peaks).offset(pk as isize)).freq1 += (*a0(&raw mut peaks).offset(pk as isize)).freq_inc;
            (*a0(&raw mut peaks).offset(pk as isize)).freq = d2i32((*a0(&raw mut peaks).offset(pk as isize)).freq1);
            (*a0(&raw mut peaks).offset(pk as isize)).bw1 += (*a0(&raw mut peaks).offset(pk as isize)).bw_inc;
            (*a0(&raw mut peaks).offset(pk as isize)).bw = d2i32((*a0(&raw mut peaks).offset(pk as isize)).bw1);
            (*a0(&raw mut peaks).offset(pk as isize)).bp1 += (*a0(&raw mut peaks).offset(pk as isize)).bp_inc;
            (*a0(&raw mut peaks).offset(pk as isize)).bp = d2i32((*a0(&raw mut peaks).offset(pk as isize)).bp1);
            (*a0(&raw mut peaks).offset(pk as isize)).ap1 += (*a0(&raw mut peaks).offset(pk as isize)).ap_inc;
            (*a0(&raw mut peaks).offset(pk as isize)).ap = d2i32((*a0(&raw mut peaks).offset(pk as isize)).ap1);
            pk += 1;
        }
        ix = 0;
        while ix < N_KLATTP {
            *a0(&raw mut klattp1).offset(ix as isize) += *a0(&raw mut klattp_inc).offset(ix as isize);
            *a0(&raw mut klattp).offset(ix as isize) = d2i32(*a0(&raw mut klattp1).offset(ix as isize));
            ix += 1;
        }
        ix = 0;
        while ix <= 6 {
            *a0(&raw mut kt_frame.Fhz_next).offset(ix as isize) = (*a0(&raw mut peaks).offset(ix as isize)).freq;
            if ix < 4 {
                *a0(&raw mut kt_frame.Bhz_next).offset(ix as isize) = (*a0(&raw mut peaks).offset(ix as isize)).bw;
            }
            ix += 1;
        }
        (*wdata).pitch_ix += (*wdata).pitch_inc;
        if ({ let v_: i32 = (*wdata).pitch_ix >> 8; ix = v_; v_ }) > 127 {
            ix = 127;
        }
        x = ((*((*wdata).pitch_env).offset(ix as isize)) as i32) * (*wdata).pitch_range;
        (*wdata).pitch = (x >> 8) + (*wdata).pitch_base;
        kt_globals.nspfr = nsamples - sample_count;
        if kt_globals.nspfr > STEPSIZE {
            kt_globals.nspfr = STEPSIZE;
        }
        frame_init(&raw mut kt_frame);
        if parwave(&raw mut kt_frame, wdata) == 1 {
            return 1;
        }
    }
    if end_wave > 0 {
        fade = 64;
        kt_globals.fadeout = fade;
        end_wave = 0;
        sample_count -= fade;
        kt_globals.nspfr = fade;
        if parwave(&raw mut kt_frame, wdata) == 1 {
            return 1;
        }
    }
    return 0;
}

/// klatt.cpp:957
unsafe fn SetSynth_Klatt(mut length: i32, mut fr1: *mut frame_t, mut fr2: *mut frame_t, mut wvoice: *mut voice_t, mut control: i32) {
    let mut ix: i32 = 0;
    let mut next: f64 = 0.0;
    let mut qix: i32 = 0;
    let mut cmd: i32 = 0;
    let mut fr3: *mut frame_t = null_mut();
    static mut prev_fr: frame_t = zeroed();
    if !wvoice.is_null() {
        if ((*wvoice).klattv[0] > 0) && ((*wvoice).klattv[0] <= 5) {
            kt_globals.glsource = (*wvoice).klattv[0];
            kt_globals.scale_wav = *a0(&raw mut scale_wav_tab).offset(kt_globals.glsource as isize);
        }
        kt_globals.f0_flutter = (*wvoice).flutter / 32;
    }
    end_wave = 0;
    if (control & 2) != 0 {
        end_wave = 1;
    }
    if (control & 1) != 0 {
        end_wave = 1;
        qix = wcmdq_head + 1;
        'l1: loop {
            if qix >= N_WCMDQ {
                qix = 0;
            }
            if qix == wcmdq_tail {
                break 'l1;
            }
            cmd = (*a0(&raw mut wcmdq).offset(qix as isize))[0] as i32;
            if cmd == WCMD_KLATT {
                end_wave = 0;
                fr3 = (*a0(&raw mut wcmdq).offset(qix as isize))[2] as isize as *mut frame_t;
                ix = 1;
                'l3: while ix < 6 {
                    if ((*(a0(&raw mut (*fr3).ffreq)).offset(ix as isize)) as i32) != ((*(a0(&raw mut (*fr2).ffreq)).offset(ix as isize)) as i32) {
                        end_wave = 2;
                        break 'l3;
                    }
                    ix += 1;
                }
                break 'l1;
            }
            if (cmd == WCMD_WAVE) || (cmd == WCMD_PAUSE) {
                break 'l1;
            }
            qix += 1;
        }
        ix = 1;
        'l5: while ix < 6 {
            if ((*a0(&raw mut prev_fr.ffreq).offset(ix as isize)) as i32) != ((*(a0(&raw mut (*fr1).ffreq)).offset(ix as isize)) as i32) {
                KlattReset(0);
                break 'l5;
            }
            ix += 1;
        }
        memcpy((&raw mut prev_fr) as *mut u8, fr2 as *mut u8, size_of::<frame_t>() as u64);
    }
    ix = 0;
    while ix < N_KLATTP {
        if (ix >= 5) || ((((*fr1).frflags as i32) & FRFLAG_KLATT) == 0) {
            *a0(&raw mut klattp1).offset(ix as isize) = ({ let v_: i32 = 0; *a0(&raw mut klattp).offset(ix as isize) = v_; v_ }) as f64;
            *a0(&raw mut klattp_inc).offset(ix as isize) = 0.0;
        } else {
            *a0(&raw mut klattp1).offset(ix as isize) = ({ let v_: i32 = (*(a0(&raw mut (*fr1).klattp)).offset(ix as isize)) as i32; *a0(&raw mut klattp).offset(ix as isize) = v_; v_ }) as f64;
            *a0(&raw mut klattp_inc).offset(ix as isize) = (((((*(a0(&raw mut (*fr2).klattp)).offset(ix as isize)) as i32) - (*a0(&raw mut klattp).offset(ix as isize))) * STEPSIZE) as f64) / (length as f64);
        }
        ix += 1;
    }
    nsamples = length;
    ix = 1;
    while ix < 6 {
        (*a0(&raw mut peaks).offset(ix as isize)).freq1 = (((((*(a0(&raw mut (*fr1).ffreq)).offset(ix as isize)) as i32) * ((*(a0(&raw mut (*wvoice).freq)).offset(ix as isize)) as i32)) as f64) / 256.0) + ((*(a0(&raw mut (*wvoice).freqadd)).offset(ix as isize)) as f64);
        (*a0(&raw mut peaks).offset(ix as isize)).freq = d2i32((*a0(&raw mut peaks).offset(ix as isize)).freq1);
        next = (((((*(a0(&raw mut (*fr2).ffreq)).offset(ix as isize)) as i32) * ((*(a0(&raw mut (*wvoice).freq)).offset(ix as isize)) as i32)) as f64) / 256.0) + ((*(a0(&raw mut (*wvoice).freqadd)).offset(ix as isize)) as f64);
        (*a0(&raw mut peaks).offset(ix as isize)).freq_inc = ((next - (*a0(&raw mut peaks).offset(ix as isize)).freq1) * (STEPSIZE as f64)) / (length as f64);
        if ix < 4 {
            (*a0(&raw mut peaks).offset(ix as isize)).bw1 = ((((*(a0(&raw mut (*fr1).bw)).offset(ix as isize)) as i32) * 2) as f64) * (((*(a0(&raw mut (*wvoice).width)).offset(ix as isize)) as f64) / 256.0);
            (*a0(&raw mut peaks).offset(ix as isize)).bw = d2i32((*a0(&raw mut peaks).offset(ix as isize)).bw1);
            next = (((*(a0(&raw mut (*fr2).bw)).offset(ix as isize)) as i32) * 2) as f64;
            (*a0(&raw mut peaks).offset(ix as isize)).bw_inc = ((next - (*a0(&raw mut peaks).offset(ix as isize)).bw1) * (STEPSIZE as f64)) / (length as f64);
        }
        ix += 1;
    }
    peaks[0].freq1 = (((*fr1).klattp[KLATT_FNZ as usize] as i32) * 2) as f64;
    if peaks[0].freq1 == 0.0 {
        peaks[0].freq1 = kt_frame.Fhz[F_NP as usize] as f64;
    }
    peaks[0].freq = d2i32(peaks[0].freq1);
    next = (((*fr2).klattp[KLATT_FNZ as usize] as i32) * 2) as f64;
    if next == 0.0 {
        next = kt_frame.Fhz[F_NP as usize] as f64;
    }
    peaks[0].freq_inc = ((next - peaks[0].freq1) * (STEPSIZE as f64)) / (length as f64);
    peaks[0].bw1 = 89.0;
    peaks[0].bw = 89;
    peaks[0].bw_inc = 0.0;
    if (((*fr1).frflags as i32) & FRFLAG_KLATT) != 0 {
        ix = 1;
        while ix < 7 {
            (*a0(&raw mut peaks).offset(ix as isize)).bp1 = (((*(a0(&raw mut (*fr1).klatt_bp)).offset(ix as isize)) as i32) * 4) as f64;
            (*a0(&raw mut peaks).offset(ix as isize)).bp = d2i32((*a0(&raw mut peaks).offset(ix as isize)).bp1);
            next = (((*(a0(&raw mut (*fr2).klatt_bp)).offset(ix as isize)) as i32) * 4) as f64;
            (*a0(&raw mut peaks).offset(ix as isize)).bp_inc = ((next - (*a0(&raw mut peaks).offset(ix as isize)).bp1) * (STEPSIZE as f64)) / (length as f64);
            (*a0(&raw mut peaks).offset(ix as isize)).ap1 = (*(a0(&raw mut (*fr1).klatt_ap)).offset(ix as isize)) as f64;
            (*a0(&raw mut peaks).offset(ix as isize)).ap = d2i32((*a0(&raw mut peaks).offset(ix as isize)).ap1);
            next = (*(a0(&raw mut (*fr2).klatt_ap)).offset(ix as isize)) as f64;
            (*a0(&raw mut peaks).offset(ix as isize)).ap_inc = ((next - (*a0(&raw mut peaks).offset(ix as isize)).ap1) * (STEPSIZE as f64)) / (length as f64);
            ix += 1;
        }
    }
}

/// klatt.cpp:1071
pub unsafe fn KlattInit() {
    static mut formant_hz: [i16; 10] = [280, 688, 1064, 2806, 3260, 3700, 6500, 7000, 8000, 280];
    static mut bandwidth: [i16; 10] = [89, 160, 70, 160, 200, 200, 500, 500, 500, 89];
    static mut parallel_amp: [i16; 10] = [0, 59, 59, 59, 59, 59, 59, 0, 0, 0];
    static mut parallel_bw: [i16; 10] = [59, 59, 89, 149, 200, 200, 500, 0, 0, 0];
    let mut ix: i32 = 0;
    sample_count = 0;
    kt_globals.synthesis_model = CASCADE_PARALLEL;
    kt_globals.samrate = 22050;
    kt_globals.glsource = IMPULSIVE;
    kt_globals.scale_wav = *a0(&raw mut scale_wav_tab).offset(kt_globals.glsource as isize);
    kt_globals.natural_samples = a0(&raw mut natural_samples);
    kt_globals.num_samples = NUMBER_OF_SAMPLES;
    kt_globals.sample_factor = 3.0;
    kt_globals.nspfr = (kt_globals.samrate * 10) / 1000;
    kt_globals.outsl = 0;
    kt_globals.f0_flutter = 20;
    KlattReset(2);
    ix = 0;
    while ix <= 9 {
        *a0(&raw mut kt_frame.Fhz).offset(ix as isize) = (*a0(&raw mut formant_hz).offset(ix as isize)) as i32;
        *a0(&raw mut kt_frame.Bhz).offset(ix as isize) = (*a0(&raw mut bandwidth).offset(ix as isize)) as i32;
        *a0(&raw mut kt_frame.Ap).offset(ix as isize) = (*a0(&raw mut parallel_amp).offset(ix as isize)) as i32;
        *a0(&raw mut kt_frame.Bphz).offset(ix as isize) = (*a0(&raw mut parallel_bw).offset(ix as isize)) as i32;
        ix += 1;
    }
    kt_frame.Bhz_next[F_NZ as usize] = bandwidth[F_NZ as usize] as i32;
    kt_frame.F0hz10 = 1000;
    kt_frame.AVdb = 59;
    kt_frame.ASP = 0;
    kt_frame.Kopen = 40;
    kt_frame.Aturb = 0;
    kt_frame.TLTdb = 0;
    kt_frame.AF = 50;
    kt_frame.Kskew = 0;
    kt_frame.AB = 0;
    kt_frame.AVpdb = 0;
    kt_frame.Gain0 = 62;
}
