// external/lame/lame.c (Praat 7.0.04)
/*
 *      LAME MP3 encoding engine
 *
 *      Copyright (c) 1999-2000 Mark Taylor
 *      Copyright (c) 2000-2005 Takehiro Tominaga
 *      Copyright (c) 2000-2017 Robert Hegemann
 *      Copyright (c) 2000-2005 Gabriel Bouvigne
 *      Copyright (c) 2000-2004 Alexander Leidinger
 *
 * This library is free software; you can redistribute it and/or
 * modify it under the terms of the GNU Library General Public
 * License as published by the Free Software Foundation; either
 * version 2 of the License, or (at your option) any later version.
 *
 * This library is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
 * Library General Public License for more details.
 *
 * You should have received a copy of the GNU Library General Public
 * License along with this library; if not, write to the
 * Free Software Fhipoundation, Inc., 59 Temple Place - Suite 330,
 * Boston, MA 02111-1307, USA.
 */

//! gfc vive dentro de gfp, como en C; donde C usa los dos a la vez, aquí se llega a gfc con la macro gfc!.
#![allow(non_snake_case, non_camel_case_types, clippy::manual_range_contains, clippy::too_many_arguments)]
use std::io::{Read, Seek, SeekFrom, Write};

use super::bitstream::{copy_buffer, flush_bitstream, get_max_frame_buffer_size_by_constraint, init_bit_stream_w};
use super::encoder::lame_encode_mp3_frame;
use super::gain_analysis::{AnalyzeSamples, GetTitleGain, InitGainAnalysis, GAIN_ANALYSIS_ERROR, GAIN_NOT_ENOUGH_SAMPLES, INIT_GAIN_ANALYSIS_ERROR};
use super::id3tag::{id3tag_write_v1, id3tag_write_v2};
use super::presets::apply_preset;
use super::psymodel::psymodel_init;
use super::quantize_pvt::{iteration_init, sfBandIndex};
use super::set_get::*;
use super::tables::bitrate_table;
use super::tipos::*;
use super::util::*;
use super::version::{get_lame_os_bitness, get_lame_url, get_lame_version};
use super::VbrTag::{InitVbrTag, PutVbrTag};

const LAME_DEFAULT_QUALITY: i32 = 3;

macro_rules! gfc { ($gfp:ident) => { $gfp.internal_flags.as_deref_mut().unwrap() } }
macro_rules! MSGF { ($gfc:expr, $($t:tt)*) => { lame_msgf($gfc, &format!($($t)*)) } }
macro_rules! ERRORF { ($gfc:expr, $($t:tt)*) => { lame_errorf($gfc, &format!($($t)*)) } }

/// %g de C.
fn g(x: f64) -> String {
    if x == 0.0 { return if x.is_sign_negative() { "-0" } else { "0" }.into(); }
    if !x.is_finite() { return if x.is_nan() { "nan" } else if x > 0.0 { "inf" } else { "-inf" }.into(); }
    let s = format!("{x:.5e}");
    let (m, e) = s.split_once('e').unwrap();
    let e: i32 = e.parse().unwrap();
    let recorta = |s: &str| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() };
    if !(-4..6).contains(&e) { return format!("{}e{}{:02}", recorta(m), if e < 0 { '-' } else { '+' }, e.abs()); }
    recorta(&format!("{x:.*}", (5 - e) as usize))
}

pub fn is_lame_global_flags_valid(gfp: Option<&lame_global_flags>) -> i32 { gfp.is_some_and(|gfp| gfp.class_id == LAME_ID) as i32 }
pub fn is_lame_internal_flags_valid(gfc: Option<&lame_internal_flags>) -> i32 {
    gfc.is_some_and(|gfc| gfc.class_id == LAME_ID && gfc.lame_init_params_successful > 0) as i32
}
fn vale(gfp: &lame_global_flags) -> bool { is_lame_global_flags_valid(Some(gfp)) != 0 }
fn valen(gfp: &lame_global_flags) -> bool { vale(gfp) && is_lame_internal_flags_valid(gfp.internal_flags.as_deref()) != 0 }

fn filter_coef(x: FLOAT) -> FLOAT {
    if x > 1.0 { return 0.0; }
    if x <= 0.0 { return 1.0; }
    (PI / 2.0 * x as f64).cos() as FLOAT
}
fn lame_init_params_ppflt(gfc: &mut lame_internal_flags) {
    let cfg = &mut gfc.cfg;
    let mut lowpass_band = 32;
    let mut highpass_band = -1;
    if cfg.lowpass1 > 0.0 {
        let mut minband = 999;
        for band in 0..=31 {
            let freq = (band as f64 / 31.0) as FLOAT;
            // this band and above will be zeroed:
            if freq >= cfg.lowpass2 { lowpass_band = lowpass_band.min(band); }
            if cfg.lowpass1 < freq && freq < cfg.lowpass2 { minband = minband.min(band); }
        }
        // compute the *actual* transition band implemented by the polyphase filter
        cfg.lowpass1 = (((if minband == 999 { lowpass_band } else { minband }) as f64 - 0.75) / 31.0) as FLOAT;
        cfg.lowpass2 = (lowpass_band as f64 / 31.0) as FLOAT;
    }
    // make sure highpass filter is within 90% of what the effective highpass frequency will be
    let mut aviso = false;
    if cfg.highpass2 > 0.0 && (cfg.highpass2 as f64) < 0.9 * (0.75 / 31.0) {
        cfg.highpass1 = 0.0;
        cfg.highpass2 = 0.0;
        aviso = true;
    }
    if cfg.highpass2 > 0.0 {
        let mut maxband = -1;
        for band in 0..=31 {
            let freq = (band as f64 / 31.0) as FLOAT;
            // this band and below will be zereod
            if freq <= cfg.highpass1 { highpass_band = highpass_band.max(band); }
            if cfg.highpass1 < freq && freq < cfg.highpass2 { maxband = maxband.max(band); }
        }
        // compute the *actual* transition band implemented by the polyphase filter
        cfg.highpass1 = (highpass_band as f64 / 31.0) as FLOAT;
        cfg.highpass2 = (((if maxband == -1 { highpass_band } else { maxband }) as f64 + 0.75) / 31.0) as FLOAT;
    }
    for band in 0..32 {
        let freq = band as FLOAT / 31.0f32;
        let fc1 = if cfg.highpass2 > cfg.highpass1 { filter_coef(((cfg.highpass2 - freq) as f64 / ((cfg.highpass2 - cfg.highpass1) as f64 + 1e-20)) as FLOAT) } else { 1.0 };
        let fc2 = if cfg.lowpass2 > cfg.lowpass1 { filter_coef(((freq - cfg.lowpass1) as f64 / ((cfg.lowpass2 - cfg.lowpass1) as f64 + 1e-20)) as FLOAT) } else { 1.0 };
        gfc.sv_enc.amp_filter[band] = fc1 * fc2;
    }
    if aviso { MSGF!(gfc, "Warning: highpass filter disabled.  highpass frequency too small\n"); }
}
/// Devuelve lowerlimit; C no toca upperlimit.
fn optimum_bandwidth(bitrate: i32) -> f64 {
    // bitrates y frecuencias de corte: {8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320} kbps
    const lowpass: [i32; 17] = [2000, 3700, 3900, 5500, 7000, 7500, 10000, 11000, 13500, 15100, 15600, 17000, 17500, 18600, 19400, 19700, 20500];
    lowpass[nearestBitrateFullIndex(bitrate as u16) as usize] as f64
}
fn optimum_samplefreq(lowpassfreq: i32, input_samplefreq: i32) -> i32 {
    // Rules: - if possible, sfb21 should NOT be used
    let mut suggested_samplefreq = [48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000].into_iter().find(|&f| input_samplefreq >= f).unwrap_or(44100);
    if lowpassfreq == -1 { return suggested_samplefreq; }
    for (l, f) in [(15960, 44100), (15250, 32000), (11220, 24000), (9970, 22050), (7230, 16000), (5420, 12000), (4510, 11025), (3970, 8000)] {
        if lowpassfreq <= l { suggested_samplefreq = f; }
    }
    if input_samplefreq < suggested_samplefreq {
        // choose a valid MPEG sample frequency above the input sample frequency to avoid SFB21/12 bitrate bloat
        for (l, f) in [(44100, 48000), (32000, 44100), (24000, 32000), (22050, 24000), (16000, 22050), (12000, 16000), (11025, 12000), (8000, 11025)] {
            if input_samplefreq > l { return f; }
        }
        return 8000;
    }
    suggested_samplefreq
}

/// set internal feature flags.  USER should not access these since some combinations will produce strange results
fn lame_init_qval(gfp: &mut lame_global_flags) {
    if gfp.quality == 8 { gfp.quality = 7; }
    let quality = gfp.quality;
    let gfc = gfc!(gfp);
    let cfg = &mut gfc.cfg;
    // (noise_shaping_amp, noise_shaping_stop, use_best_huffman, full_outer_loop)
    let ajustes = match quality {
        6 | 5 => (0, 0, 0, 0),
        4 => (0, 0, 1, 0),
        3 | 2 => (1, 1, 1, 0),
        1 => (2, 1, 1, 0),
        0 => (2, 1, 1, 1),   // some psymodel code; the usual outer loop; best Huffman coding
        _ => (0, 0, 0, 0),   // 7 y 9: no psymodel, no noise shaping
    };
    if (0..=6).contains(&quality) {
        if cfg.noise_shaping == 0 { cfg.noise_shaping = 1; }
        if quality <= 2 && gfc.sv_qnt.substep_shaping == 0 { gfc.sv_qnt.substep_shaping = 2; }
        if cfg.subblock_gain == -1 { cfg.subblock_gain = 1; }
    } else {
        cfg.noise_shaping = 0;
    }
    (cfg.noise_shaping_amp, cfg.noise_shaping_stop, cfg.use_best_huffman, cfg.full_outer_loop) = ajustes;
    if quality == 7 && (cfg.vbr == vbr_mode::vbr_mt || cfg.vbr == vbr_mode::vbr_mtrh) { cfg.full_outer_loop = -1; }
}

fn linear_int(a: f64, b: f64, m: f64) -> f64 { a + m * (b - a) }

/// initialize the parameters of LAME from the global flags
pub fn lame_init_params(gfp: &mut lame_global_flags) -> i32 {
    use vbr_mode::*;
    use MPEG_mode::*;
    if !vale(gfp) || gfp.internal_flags.is_none() { return -1; }
    if is_lame_internal_flags_valid(gfp.internal_flags.as_deref()) != 0 { return -1; }   // already initialized
    // start updating lame internal flags
    gfc!(gfp).class_id = LAME_ID;
    gfc!(gfp).lame_init_params_successful = 0;   // will be set to one, when we get through until the end
    if gfp.samplerate_in < 1 { return -1; }   // input sample rate makes no sense
    if gfp.num_channels < 1 || 2 < gfp.num_channels { return -1; }   // number of input channels makes no sense
    if gfp.samplerate_out != 0 { let mut v = 0; if SmpFrqIndex(gfp.samplerate_out, &mut v) < 0 { return -1; } }   // output sample rate makes no sense

    macro_rules! cfg { () => { gfc!(gfp).cfg } }
    cfg!().enforce_min_bitrate = gfp.VBR_hard_min;
    cfg!().analysis = gfp.analysis;
    if cfg!().analysis != 0 { gfp.write_lame_tag = 0; }
    // some file options not allowed if output is: not specified or stdout (gfc->pinfo no existe: LAME compila aquí sin el analizador)
    gfc!(gfp).report_msg = gfp.report.msgf;
    gfc!(gfp).report_dbg = gfp.report.debugf;
    gfc!(gfp).report_err = gfp.report.errorf;
    gfc!(gfp).CPU_features.AMD_3DNow = if gfp.asm_optimizations.amd3dnow != 0 { has_3DNow() } else { 0 } as _;
    gfc!(gfp).CPU_features.MMX = if gfp.asm_optimizations.mmx != 0 { has_MMX() } else { 0 } as _;
    gfc!(gfp).CPU_features.SSE = if gfp.asm_optimizations.sse != 0 { has_SSE() } else { 0 } as _;
    gfc!(gfp).CPU_features.SSE2 = if gfp.asm_optimizations.sse != 0 { has_SSE2() } else { 0 } as _;

    let vbr = gfp.VBR;
    cfg!().vbr = vbr;
    cfg!().error_protection = gfp.error_protection;
    cfg!().copyright = gfp.copyright;
    cfg!().original = gfp.original;
    cfg!().extension = gfp.extension;
    cfg!().emphasis = gfp.emphasis;
    cfg!().channels_in = gfp.num_channels;
    if gfp.num_channels == 1 { gfp.mode = MONO; }
    let channels_out = if gfp.mode == MONO { 1 } else { 2 };
    cfg!().channels_out = channels_out;
    if gfp.mode != JOINT_STEREO { gfp.force_ms = 0; }   // forced mid/side stereo for j-stereo only
    cfg!().force_ms = gfp.force_ms;

    if vbr == vbr_off && gfp.VBR_mean_bitrate_kbps != 128 && gfp.brate == 0 { gfp.brate = gfp.VBR_mean_bitrate_kbps; }
    if !matches!(vbr, vbr_off | vbr_mtrh | vbr_mt) { gfp.free_format = 0; }   // free format is not supported for ABR, VBR_rh
    cfg!().free_format = gfp.free_format;

    if vbr == vbr_off && gfp.brate == 0 {
        // no bitrate or compression ratio specified, use 11.025
        if gfp.compression_ratio == 0.0 { gfp.compression_ratio = 11.025; }   // rate to compress a CD down to exactly 128000 bps
    }
    // find bitrate if user specify a compression ratio
    if vbr == vbr_off && gfp.compression_ratio > 0.0 {
        if gfp.samplerate_out == 0 { gfp.samplerate_out = map2MP3Frequency((0.97 * gfp.samplerate_in as f64) as i32); }   // round up with a margin of 3%
        // choose a bitrate for the output samplerate which achieves specified compression ratio
        gfp.brate = ((gfp.samplerate_out * 16 * channels_out) as f64 / (1.0e3 * gfp.compression_ratio as f64)) as i32;
        // we need the version for the bitrate table look up
        let mut version = cfg!().version;
        cfg!().samplerate_index = SmpFrqIndex(gfp.samplerate_out, &mut version);
        cfg!().version = version;
        debug_assert!(cfg!().samplerate_index >= 0);
        if cfg!().free_format == 0 { gfp.brate = FindNearestBitrate(gfp.brate, version, gfp.samplerate_out); }   // for non Free Format find the nearest allowed bitrate
    }
    if gfp.samplerate_out != 0 {
        let (min, max) = if gfp.samplerate_out < 16000 { (8, 64) } else if gfp.samplerate_out < 32000 { (8, 160) } else { (32, 320) };
        gfp.VBR_mean_bitrate_kbps = gfp.VBR_mean_bitrate_kbps.max(min).min(max);
    }
    // WORK IN PROGRESS: mapping VBR scale to internal VBR quality settings
    if gfp.samplerate_out == 0 && (vbr == vbr_mt || vbr == vbr_mtrh) {
        let qval = gfp.VBR_q as f32 + gfp.VBR_q_frac;
        // (sr_a, qa, qb, ta, tb); lp no se usa
        const m: [(i32, f32, f32, f32, f32); 9] = [
            (48000, 0.0, 6.5, 0.0, 6.5), (44100, 0.0, 6.5, 0.0, 6.5), (32000, 6.5, 8.0, 5.2, 6.5),
            (24000, 8.0, 8.5, 5.2, 6.0), (22050, 8.5, 9.01, 5.2, 6.5), (16000, 9.01, 9.4, 4.9, 6.5),
            (12000, 9.4, 9.6, 4.5, 6.0), (11025, 9.6, 9.9, 5.1, 6.5), (8000, 9.9, 10.0, 4.9, 6.5),
        ];
        for &(sr_a, qa, qb, ta, tb) in &m[2..] {
            if gfp.samplerate_in == sr_a && qval < qa {
                let mut d = (qval / qa) as f64;
                d *= ta as f64;
                gfp.VBR_q = d as i32;
                gfp.VBR_q_frac = (d - gfp.VBR_q as f64) as f32;
            }
            if gfp.samplerate_in >= sr_a && qa <= qval && qval < qb {
                let q_ = qb - qa;
                let t_ = tb - ta;
                let d = (ta + t_ * (qval - qa) / q_) as f64;
                gfp.VBR_q = d as i32;
                gfp.VBR_q_frac = (d - gfp.VBR_q as f64) as f32;
                gfp.samplerate_out = sr_a;
                if gfp.lowpassfreq == 0 { gfp.lowpassfreq = -1; }
                break;
            }
        }
    }

    // if a filter has not been enabled, see if we should add one
    if gfp.lowpassfreq == 0 {
        let q = gfp.VBR_q;
        let tabla = |x: [i32; 11], otro: f64| if 0 <= q && q <= 9 { linear_int(x[q as usize] as f64, x[q as usize + 1] as f64, gfp.VBR_q_frac as f64) } else { otro };
        let mut lowpass = match vbr {
            vbr_off => optimum_bandwidth(gfp.brate),   // CBR
            vbr_abr => optimum_bandwidth(gfp.VBR_mean_bitrate_kbps),   // ABR
            vbr_rh => tabla([19500, 19000, 18600, 18000, 17500, 16000, 15600, 14900, 12500, 10000, 3950], 19500.0),
            vbr_mtrh | vbr_mt => tabla([24000, 19500, 18500, 18000, 17500, 17000, 16500, 15600, 15200, 7230, 3950], 21500.0),
            _ => tabla([19500, 19000, 18500, 18000, 17500, 16500, 15500, 14500, 12500, 9500, 3950], 19500.0),
        };
        if gfp.mode == MONO && (vbr == vbr_off || vbr == vbr_abr) { lowpass *= 1.5; }
        gfp.lowpassfreq = lowpass as i32;
    }
    if gfp.samplerate_out == 0 {
        if 2 * gfp.lowpassfreq > gfp.samplerate_in { gfp.lowpassfreq = gfp.samplerate_in / 2; }
        gfp.samplerate_out = optimum_samplefreq(gfp.lowpassfreq, gfp.samplerate_in);
    }
    gfp.lowpassfreq = gfp.lowpassfreq.min(if vbr == vbr_mt || vbr == vbr_mtrh { 24000 } else { 20500 });
    gfp.lowpassfreq = gfp.lowpassfreq.min(gfp.samplerate_out / 2);
    let razon = |samplerate_out: i32, kbps: i32| ((samplerate_out * 16 * channels_out) as f64 / (1.0e3 * kbps as f64)) as f32;
    if vbr == vbr_off { gfp.compression_ratio = razon(gfp.samplerate_out, gfp.brate); }
    if vbr == vbr_abr { gfp.compression_ratio = razon(gfp.samplerate_out, gfp.VBR_mean_bitrate_kbps); }

    let samplerate_out = gfp.samplerate_out;
    cfg!().disable_reservoir = gfp.disable_reservoir;
    cfg!().lowpassfreq = gfp.lowpassfreq;
    cfg!().highpassfreq = gfp.highpassfreq;
    cfg!().samplerate_in = gfp.samplerate_in;
    cfg!().samplerate_out = samplerate_out;
    cfg!().mode_gr = if samplerate_out <= 24000 { 1 } else { 2 };   // Number of granules per frame

    // sample freq       bitrate     compression ratio: at 16 kHz... (tabla de lame.c)
    gfp.compression_ratio = match vbr {
        vbr_mt | vbr_rh | vbr_mtrh => [5.7, 6.5, 7.3, 8.2, 10.0, 11.9, 13.0, 14.0, 15.0, 16.5][gfp.VBR_q as usize],
        vbr_abr => razon(samplerate_out, gfp.VBR_mean_bitrate_kbps),
        _ => razon(samplerate_out, gfp.brate),
    };
    // mode = -1 (not set by user) or mode = MONO (because of only 1 input channel). If mode has not been set, then select J-STEREO
    if gfp.mode == NOT_SET { gfp.mode = JOINT_STEREO; }
    cfg!().mode = gfp.mode;

    // apply user driven high pass filter
    {
        let (lowpasswidth, highpasswidth) = (gfp.lowpasswidth, gfp.highpasswidth);
        let cfg = &mut cfg!();
        if cfg.highpassfreq > 0 {
            cfg.highpass1 = (2.0 * cfg.highpassfreq as f64) as FLOAT;
            cfg.highpass2 = if highpasswidth >= 0 { (2.0 * (cfg.highpassfreq + highpasswidth) as f64) as FLOAT } else { ((1.0 + 0.00) * 2.0 * cfg.highpassfreq as f64) as FLOAT };   // 0% above on default
            cfg.highpass1 /= samplerate_out as FLOAT;
            cfg.highpass2 /= samplerate_out as FLOAT;
        } else {
            cfg.highpass1 = 0.0;
            cfg.highpass2 = 0.0;
        }
        // apply user driven low pass filter
        cfg.lowpass1 = 0.0;
        cfg.lowpass2 = 0.0;
        if cfg.lowpassfreq > 0 && cfg.lowpassfreq < samplerate_out / 2 {
            cfg.lowpass2 = (2.0 * cfg.lowpassfreq as f64) as FLOAT;
            if lowpasswidth >= 0 {
                cfg.lowpass1 = (2.0 * (cfg.lowpassfreq - lowpasswidth) as f64) as FLOAT;
                if cfg.lowpass1 < 0.0 { cfg.lowpass1 = 0.0; }   // has to be >= 0
            } else {
                cfg.lowpass1 = ((1.0 - 0.00) * 2.0 * cfg.lowpassfreq as f64) as FLOAT;   // 0% below on default
            }
            cfg.lowpass1 /= samplerate_out as FLOAT;
            cfg.lowpass2 /= samplerate_out as FLOAT;
        }
    }
    // compute info needed for polyphase filter (filter type==0, default)
    lame_init_params_ppflt(gfc!(gfp));

    // samplerate and bitrate index
    let mut version = cfg!().version;
    cfg!().samplerate_index = SmpFrqIndex(samplerate_out, &mut version);
    cfg!().version = version;
    debug_assert!(cfg!().samplerate_index >= 0);
    if vbr == vbr_off {
        if cfg!().free_format != 0 { gfc!(gfp).ov_enc.bitrate_index = 0; }
        else {
            gfp.brate = FindNearestBitrate(gfp.brate, version, samplerate_out);
            gfc!(gfp).ov_enc.bitrate_index = BitrateIndex(gfp.brate, version, samplerate_out);
            if gfc!(gfp).ov_enc.bitrate_index <= 0 {
                debug_assert!(false);   // This never should happen, because of using FindNearestBitrate
                gfc!(gfp).ov_enc.bitrate_index = 8;
            }
        }
    } else { gfc!(gfp).ov_enc.bitrate_index = 1; }
    init_bit_stream_w(gfc!(gfp));

    {
        let gfc = gfc!(gfp);
        let j = (gfc.cfg.samplerate_index + 3 * version + 6 * (samplerate_out < 16000) as i32) as usize;
        let sfb = &mut gfc.scalefac_band;
        sfb.l = sfBandIndex[j].l;
        for i in 0..=PSFB21 {
            let size = (sfb.l[22] - sfb.l[21]) / PSFB21 as i32;
            sfb.psfb21[i] = sfb.l[21] + i as i32 * size;
        }
        sfb.psfb21[PSFB21] = 576;
        sfb.s = sfBandIndex[j].s;
        for i in 0..=PSFB12 {
            let size = (sfb.s[13] - sfb.s[12]) / PSFB12 as i32;
            sfb.psfb12[i] = sfb.s[12] + i as i32 * size;
        }
        sfb.psfb12[PSFB12] = 192;
        // determine the mean bitrate for main data
        let cfg = &mut gfc.cfg;
        cfg.sideinfo_len = if cfg.mode_gr == 2 { if channels_out == 1 { 4 + 17 } else { 4 + 32 } } else if channels_out == 1 { 4 + 9 } else { 4 + 17 };   // MPEG 1 / MPEG 2
        if cfg.error_protection != 0 { cfg.sideinfo_len += 2; }
        gfc.sv_enc.pefirbuf = [(700 * cfg.mode_gr * channels_out) as FLOAT; 19];
    }
    if gfp.ATHtype == -1 { gfp.ATHtype = 4; }
    debug_assert!(gfp.VBR_q <= 9);
    debug_assert!(gfp.VBR_q >= 0);

    match vbr {
        vbr_mt | vbr_mtrh => {
            if gfp.strict_ISO < 0 { gfp.strict_ISO = buffer_constraint::MDB_MAXIMUM as i32; }
            if gfp.useTemporal < 0 { gfp.useTemporal = 0; }   // off by default for this VBR mode
            let _ = apply_preset(gfp, 500 - gfp.VBR_q * 10, 0);
            // The newer VBR code supports only a limited subset of quality levels: 9-5=5 are the same, uses x^3/4 quantization; 4-0=0 are the same  5 plus best huffman divide code
            if gfp.quality < 0 { gfp.quality = LAME_DEFAULT_QUALITY; }
            if gfp.quality < 5 { gfp.quality = 0; }
            if gfp.quality > 7 { gfp.quality = 7; }
            // sfb21 extra only with MPEG-1 at higher sampling rates
            gfc!(gfp).sv_qnt.sfb21_extra = if gfp.experimentalY != 0 { 0 } else { (samplerate_out > 44000) as i32 };
        }
        vbr_rh => {
            let _ = apply_preset(gfp, 500 - gfp.VBR_q * 10, 0);
            gfc!(gfp).sv_qnt.sfb21_extra = if gfp.experimentalY != 0 { 0 } else { (samplerate_out > 44000) as i32 };
            // VBR needs at least the output of GPSYCHO, so we have to garantee that by setting a minimum quality level, actually level 6 does it.
            if gfp.quality > 6 { gfp.quality = 6; }
            if gfp.quality < 0 { gfp.quality = LAME_DEFAULT_QUALITY; }
        }
        _ => {   // cbr/abr
            gfc!(gfp).sv_qnt.sfb21_extra = 0;   // no sfb21 extra with CBR code
            if gfp.quality < 0 { gfp.quality = LAME_DEFAULT_QUALITY; }
            if vbr == vbr_off { let _ = lame_set_VBR_mean_bitrate_kbps(gfp, gfp.brate); }
            let _ = apply_preset(gfp, gfp.VBR_mean_bitrate_kbps, 0);
            gfp.VBR = vbr;
        }
    }

    // initialize default values common for all modes
    gfc!(gfp).sv_qnt.mask_adjust = gfp.maskingadjust;
    gfc!(gfp).sv_qnt.mask_adjust_short = gfp.maskingadjust_short;
    if gfp.tune != 0 {   // just tuning
        gfc!(gfp).sv_qnt.mask_adjust += gfp.tune_value_a;
        gfc!(gfp).sv_qnt.mask_adjust_short += gfp.tune_value_a;
    }
    if vbr != vbr_off {   // choose a min/max bitrate for VBR
        // if the user didn't specify VBR_max_bitrate:
        let (mut min, mut max) = (1, if samplerate_out < 16000 { 8 } else { 14 });   // default: allow 8 kbps (MPEG-2) or 32 kbps (MPEG-1); 160/320 kbps, 64 kbps for MPEG-2.5
        if gfp.VBR_min_bitrate_kbps != 0 {
            gfp.VBR_min_bitrate_kbps = FindNearestBitrate(gfp.VBR_min_bitrate_kbps, version, samplerate_out);
            min = BitrateIndex(gfp.VBR_min_bitrate_kbps, version, samplerate_out);
            if min < 0 { debug_assert!(false); min = 1; }   // This never should happen, because of using FindNearestBitrate
        }
        if gfp.VBR_max_bitrate_kbps != 0 {
            gfp.VBR_max_bitrate_kbps = FindNearestBitrate(gfp.VBR_max_bitrate_kbps, version, samplerate_out);
            max = BitrateIndex(gfp.VBR_max_bitrate_kbps, version, samplerate_out);
            if max < 0 { debug_assert!(false); max = if samplerate_out < 16000 { 8 } else { 14 }; }
        }
        cfg!().vbr_min_bitrate_index = min;
        cfg!().vbr_max_bitrate_index = max;
        gfp.VBR_min_bitrate_kbps = bitrate_table[version as usize][min as usize];
        gfp.VBR_max_bitrate_kbps = bitrate_table[version as usize][max as usize];
        gfp.VBR_mean_bitrate_kbps = gfp.VBR_mean_bitrate_kbps.min(gfp.VBR_max_bitrate_kbps);
        gfp.VBR_mean_bitrate_kbps = gfp.VBR_mean_bitrate_kbps.max(gfp.VBR_min_bitrate_kbps);
    }

    cfg!().preset = gfp.preset;
    cfg!().write_lame_tag = gfp.write_lame_tag;
    gfc!(gfp).sv_qnt.substep_shaping = gfp.substep_shaping;
    cfg!().noise_shaping = gfp.noise_shaping;
    cfg!().subblock_gain = gfp.subblock_gain;
    cfg!().use_best_huffman = gfp.use_best_huffman;
    cfg!().avg_bitrate = gfp.brate;
    cfg!().vbr_avg_bitrate_kbps = gfp.VBR_mean_bitrate_kbps;
    cfg!().compression_ratio = gfp.compression_ratio;

    // initialize internal qval settings
    lame_init_qval(gfp);

    // automatic ATH adjustment on
    {
        let (tipo, sensibilidad) = (gfp.athaa_type, gfp.athaa_sensitivity);
        let ath = gfc!(gfp).ATH.as_deref_mut().unwrap();
        ath.use_adjust = if tipo < 0 { 3 } else { tipo };
        // initialize internal adaptive ATH settings
        ath.aa_sensitivity_p = 10.0f64.powf(sensibilidad as f64 / -10.0) as FLOAT;
    }
    if gfp.short_blocks == short_block_t::short_block_not_set { gfp.short_blocks = short_block_t::short_block_allowed; }
    // Note Jan/2003: Many hardware decoders cannot handle short blocks in regular stereo mode unless they are coupled (same type in both channels). It is a rare event (1 frame per min. or so) that LAME would use uncoupled short blocks, so lets turn them off until we decide how to handle this.
    if gfp.short_blocks == short_block_t::short_block_allowed && matches!(gfp.mode, JOINT_STEREO | STEREO) { gfp.short_blocks = short_block_t::short_block_coupled; }
    cfg!().short_blocks = gfp.short_blocks;

    if lame_get_quant_comp(gfp) < 0 { let _ = lame_set_quant_comp(gfp, 1); }
    if lame_get_quant_comp_short(gfp) < 0 { let _ = lame_set_quant_comp_short(gfp, 0); }
    if lame_get_msfix(gfp) < 0.0 { lame_set_msfix(gfp, 0.0); }
    // select psychoacoustic model
    let _ = lame_set_exp_nspsytune(gfp, lame_get_exp_nspsytune(gfp) | 1);
    if gfp.ATHtype < 0 { gfp.ATHtype = 4; }
    if gfp.ATHcurve < 0.0 { gfp.ATHcurve = 4.0; }
    if gfp.interChRatio < 0.0 { gfp.interChRatio = 0.0; }
    if gfp.useTemporal < 0 { gfp.useTemporal = 1; }   // on by default

    cfg!().interChRatio = gfp.interChRatio;
    cfg!().msfix = gfp.msfix;
    cfg!().ATH_offset_db = 0.0 - gfp.ATH_lower_db;
    cfg!().ATH_offset_factor = 10.0f32.powf(cfg!().ATH_offset_db * 0.1f32);
    cfg!().ATHcurve = gfp.ATHcurve;
    cfg!().ATHtype = gfp.ATHtype;
    cfg!().ATHonly = gfp.ATHonly;
    cfg!().ATHshort = gfp.ATHshort;
    cfg!().noATH = gfp.noATH;
    cfg!().quant_comp = gfp.quant_comp;
    cfg!().quant_comp_short = gfp.quant_comp_short;
    cfg!().use_temporal_masking_effect = gfp.useTemporal;
    cfg!().use_safe_joint_stereo = if gfp.mode == JOINT_STEREO { gfp.exp_nspsytune & 2 } else { 0 };
    {
        // The psymodel's bass, alto, treble and sfb21 corrections; bits 2-7, 8-13, 14-19 y 20-25 de exp_nspsytune, en cuartos de dB con signo
        let e = gfp.exp_nspsytune;
        let db = |d: i32| { let mut x = (e >> d & 63) as f32; if x >= 32.0 { x -= 64.0; } x * 0.25f32 };
        let cfg = &mut cfg!();
        cfg.adjust_bass_db = db(2);
        cfg.adjust_alto_db = db(8);
        cfg.adjust_treble_db = db(14);
        // to be compatible with Naoki's original code, the next 6 bits define only the amount of changing treble for sfb21
        cfg.adjust_sfb21_db = db(20) + cfg.adjust_treble_db;
    }
    // Setting up the PCM input data transform matrix, to apply user defined re-scaling, and or two-to-one channel downmix.
    {
        let mut m: [[FLOAT; 2]; 2] = [[1.0, 0.0], [0.0, 1.0]];
        for f in &mut m { for x in f { *x *= gfp.scale; } }   // user selected scaling of the samples
        for x in &mut m[0] { *x *= gfp.scale_left; }   // user selected scaling of the channel 0 (left) samples
        for x in &mut m[1] { *x *= gfp.scale_right; }
        if cfg!().channels_in == 2 && channels_out == 1 {   // Downsample to Mono if 2 channels in and 1 channel out
            m = [[0.5f32 * (m[0][0] + m[1][0]), 0.5f32 * (m[0][1] + m[1][1])], [0.0, 0.0]];
        }
        cfg!().pcm_transform = m;
    }
    // padding method as described in "MPEG-Layer3 / Bitstream Syntax and Decoding" by Martin Sieler, Ralph Sperschneider; note: there is no padding for the very first frame
    {
        let gfc = gfc!(gfp);
        gfc.sv_enc.frac_SpF = 0;
        if vbr == vbr_off { gfc.sv_enc.frac_SpF = ((gfc.cfg.version + 1) * 72000).wrapping_mul(gfc.cfg.avg_bitrate) % samplerate_out; }
        gfc.sv_enc.slot_lag = gfc.sv_enc.frac_SpF;
    }
    let _ = lame_init_bitstream(gfp);
    if iteration_init(gfc!(gfp)).is_err() { return -1; }
    let _ = psymodel_init(gfp);
    let restriccion = get_max_frame_buffer_size_by_constraint(&cfg!(), gfp.strict_ISO);
    cfg!().buffer_constraint = restriccion;
    cfg!().findReplayGain = gfp.findReplayGain;
    cfg!().decode_on_the_fly = gfp.decode_on_the_fly;
    if gfp.decode_on_the_fly != 0 { cfg!().findPeakSample = 1; }
    if gfp.findReplayGain != 0 && InitGainAnalysis(gfc!(gfp).sv_rpg.rgdata.as_deref_mut().unwrap(), samplerate_out) == INIT_GAIN_ANALYSIS_ERROR {
        debug_assert!(false);   // Actually this never should happen, our samplerates are the ones RG accepts
        cfg!().findReplayGain = 0;
    }
    gfc!(gfp).lame_init_params_successful = 1;   // updating lame internal flags finished successful
    0
}

/// Prints some selected information about the coding parameters via the macro command MSGF(), which is currently mapped to lame_errorf (reports via a error function?), which is a printf-like function for <stderr>.
pub fn lame_print_config(gfp: &lame_global_flags) {
    let gfc = gfp.internal_flags.as_deref().unwrap();
    let cfg = &gfc.cfg;
    let out_samplerate = cfg.samplerate_out as f64;
    let in_samplerate = cfg.samplerate_in as f64;
    MSGF!(gfc, "LAME {} {} ({})\n", get_lame_version(), get_lame_os_bitness(), get_lame_url());
    let cpu = &gfc.CPU_features;
    let usadas: Vec<&str> = [(cpu.MMX, "MMX"), (cpu.AMD_3DNow, "3DNow!"), (cpu.SSE, "SSE"), (cpu.SSE2, "SSE2")].iter().filter(|x| x.0 != 0).map(|x| x.1).collect();
    if !usadas.is_empty() { MSGF!(gfc, "CPU features: {}\n", usadas.join(", ")); }
    if cfg.channels_in == 2 && cfg.channels_out == 1 { MSGF!(gfc, "Autoconverting from stereo to mono. Setting encoding to mono mode.\n"); }
    if isResamplingNecessary(cfg) != 0 { MSGF!(gfc, "Resampling:  input {} kHz  output {} kHz\n", g(1.0e-3 * in_samplerate), g(1.0e-3 * out_samplerate)); }
    if cfg.highpass2 > 0.0 {
        MSGF!(gfc, "Using polyphase highpass filter, transition band: {:5.0} Hz - {:5.0} Hz\n", 0.5 * cfg.highpass1 as f64 * out_samplerate, 0.5 * cfg.highpass2 as f64 * out_samplerate);
    }
    if 0.0 < cfg.lowpass1 || 0.0 < cfg.lowpass2 {
        MSGF!(gfc, "Using polyphase lowpass filter, transition band: {:5.0} Hz - {:5.0} Hz\n", 0.5 * cfg.lowpass1 as f64 * out_samplerate, 0.5 * cfg.lowpass2 as f64 * out_samplerate);
    } else { MSGF!(gfc, "polyphase lowpass filter disabled\n"); }
    if cfg.free_format != 0 {
        MSGF!(gfc, "Warning: many decoders cannot handle free format bitstreams\n");
        if cfg.avg_bitrate > 320 { MSGF!(gfc, "Warning: many decoders cannot handle free format bitrates >320 kbps (see documentation)\n"); }
    }
}
/// rh: some pretty printing is very welcome at this point!
pub fn lame_print_internals(gfp: &lame_global_flags) {
    let gfc = gfp.internal_flags.as_deref().unwrap();
    let cfg = &gfc.cfg;
    MSGF!(gfc, "\nmisc:\n\n");
    MSGF!(gfc, "\tscaling: {}\n", g(gfp.scale as f64));
    MSGF!(gfc, "\tch0 (left) scaling: {}\n", g(gfp.scale_left as f64));
    MSGF!(gfc, "\tch1 (right) scaling: {}\n", g(gfp.scale_right as f64));
    MSGF!(gfc, "\thuffman search: {}\n", match cfg.use_best_huffman { 1 => "best (outside loop)", 2 => "best (inside loop, slow)", _ => "normal" });
    MSGF!(gfc, "\texperimental Y={}\n", gfp.experimentalY);
    MSGF!(gfc, "\t...\n");
    // everything controlling the stream format
    MSGF!(gfc, "\nstream format:\n\n");
    MSGF!(gfc, "\tMPEG-{} Layer 3\n", match cfg.version { 0 => "2.5", 1 => "1", 2 => "2", _ => "?" });
    MSGF!(gfc, "\t{} channel - {}\n", cfg.channels_out, match cfg.mode {
        MPEG_mode::JOINT_STEREO => "joint stereo", MPEG_mode::STEREO => "stereo", MPEG_mode::DUAL_CHANNEL => "dual channel", MPEG_mode::MONO => "mono",
        MPEG_mode::NOT_SET => "not set (error)", _ => "unknown (error)" });
    MSGF!(gfc, "\tpadding: {}\n", if cfg.vbr == vbr_mode::vbr_off { "off" } else { "all" });
    let pc = if vbr_default == cfg.vbr { "(default)" } else if cfg.free_format != 0 { "(free format)" } else { "" };
    match cfg.vbr {
        vbr_mode::vbr_off => MSGF!(gfc, "\tconstant bitrate - CBR {pc}\n"),
        vbr_mode::vbr_abr => MSGF!(gfc, "\tvariable bitrate - ABR {pc}\n"),
        vbr_mode::vbr_rh => MSGF!(gfc, "\tvariable bitrate - VBR rh {pc}\n"),
        vbr_mode::vbr_mt => MSGF!(gfc, "\tvariable bitrate - VBR mt {pc}\n"),
        vbr_mode::vbr_mtrh => MSGF!(gfc, "\tvariable bitrate - VBR mtrh {pc}\n"),
        _ => MSGF!(gfc, "\t ?? oops, some new one ?? \n"),
    }
    if cfg.write_lame_tag != 0 { MSGF!(gfc, "\tusing LAME Tag\n"); }
    MSGF!(gfc, "\t...\n");
    // everything controlling psychoacoustic settings, like ATH, etc.
    MSGF!(gfc, "\npsychoacoustic:\n\n");
    MSGF!(gfc, "\tusing short blocks: {}\n", match cfg.short_blocks {
        short_block_t::short_block_not_set => "?", short_block_t::short_block_allowed => "allowed", short_block_t::short_block_coupled => "channel coupled",
        short_block_t::short_block_dispensed => "dispensed", short_block_t::short_block_forced => "forced" });
    MSGF!(gfc, "\tsubblock gain: {}\n", cfg.subblock_gain);
    MSGF!(gfc, "\tadjust masking: {} dB\n", g(gfc.sv_qnt.mask_adjust as f64));
    MSGF!(gfc, "\tadjust masking short: {} dB\n", g(gfc.sv_qnt.mask_adjust_short as f64));
    MSGF!(gfc, "\tquantization comparison: {}\n", cfg.quant_comp);
    MSGF!(gfc, "\t ^ comparison short blocks: {}\n", cfg.quant_comp_short);
    MSGF!(gfc, "\tnoise shaping: {}\n", cfg.noise_shaping);
    MSGF!(gfc, "\t ^ amplification: {}\n", cfg.noise_shaping_amp);
    MSGF!(gfc, "\t ^ stopping: {}\n", cfg.noise_shaping_stop);
    let mut pc = "using";
    if cfg.ATHshort != 0 { pc = "the only masking for short blocks"; }
    if cfg.ATHonly != 0 { pc = "the only masking"; }
    if cfg.noATH != 0 { pc = "not used"; }
    MSGF!(gfc, "\tATH: {pc}\n");
    MSGF!(gfc, "\t ^ type: {}\n", cfg.ATHtype);
    MSGF!(gfc, "\t ^ shape: {}{}\n", g(cfg.ATHcurve as f64), " (only for type 4)");
    MSGF!(gfc, "\t ^ level adjustement: {} dB\n", g(cfg.ATH_offset_db as f64));
    let ath = gfc.ATH.as_deref().unwrap();
    MSGF!(gfc, "\t ^ adjust type: {}\n", ath.use_adjust);
    MSGF!(gfc, "\t ^ adjust sensitivity power: {:.6}\n", ath.aa_sensitivity_p as f64);
    MSGF!(gfc, "\texperimental psy tunings by Naoki Shibata\n");
    let db = |k: usize| g(10.0 * (gfc.sv_qnt.longfact[k] as f64).log10());
    MSGF!(gfc, "\t   adjust masking bass={} dB, alto={} dB, treble={} dB, sfb21={} dB\n", db(0), db(7), db(14), db(21));
    MSGF!(gfc, "\tusing temporal masking effect: {}\n", if cfg.use_temporal_masking_effect != 0 { "yes" } else { "no" });
    MSGF!(gfc, "\tinterchannel masking ratio: {}\n", g(cfg.interChRatio as f64));
    MSGF!(gfc, "\t...\n");
    // that's all ?
    MSGF!(gfc, "\n");
}

fn save_gain_values(gfc: &mut lame_internal_flags) {
    let rov = &mut gfc.ov_rpg;
    // save the ReplayGain value
    if gfc.cfg.findReplayGain != 0 {
        let RadioGain = GetTitleGain(gfc.sv_rpg.rgdata.as_deref_mut().unwrap());
        rov.RadioGain = if RadioGain != GAIN_NOT_ENOUGH_SAMPLES as FLOAT { (RadioGain as f64 * 10.0 + 0.5).floor() as i32 } else { 0 };   // round to nearest
    }
    // find the gain and scale change required for no clipping
    if gfc.cfg.findPeakSample != 0 {
        rov.noclipGainChange = ((rov.PeakSample as f64 / 32767.0).log10() * 20.0 * 10.0).ceil() as i32;   // round up
        rov.noclipScale = if rov.noclipGainChange > 0 { (((32767.0f32 / rov.PeakSample * 100.0f32) as f64).floor() / 100.0) as FLOAT } else { -1.0 };   // clipping occurs; round down / no clipping
    }
}

fn update_inbuffer_size(gfc: &mut lame_internal_flags, nsamples: i32) -> i32 {
    let esv = &mut gfc.sv_enc;
    if esv.in_buffer_0.is_empty() || esv.in_buffer_nsamples < nsamples {
        esv.in_buffer_0 = vec![0.0; nsamples as usize];
        esv.in_buffer_1 = vec![0.0; nsamples as usize];
        esv.in_buffer_nsamples = nsamples;
    }
    0
}
fn calcNeeded(cfg: &SessionConfig_t) -> i32 {
    let pcm_samples_per_frame = 576 * cfg.mode_gr;
    // some sanity checks
    const { assert!(ENCDELAY >= MDCTDELAY && FFTOFFSET <= BLKSIZE) };
    let mut mf_needed = BLKSIZE as i32 + pcm_samples_per_frame - FFTOFFSET as i32;   // amount needed for FFT
    mf_needed = mf_needed.max(512 + pcm_samples_per_frame - 32);
    debug_assert!(MFSIZE as i32 >= mf_needed);
    mf_needed
}

/// THE MAIN LAME ENCODING INTERFACE: input pcm data, output (maybe) mp3 frames. This routine handles all buffering, resampling and filtering for you.
/// return code = number of bytes output in mp3buffer.  can be 0; -1 si no cabe, -3 sin iniciar, -6 si falla el análisis de volumen. Con mp3buf_size == 0 no se comprueba el tamaño.
fn lame_encode_buffer_sample_t(gfc: &mut lame_internal_flags, mut nsamples: i32, mp3buf: &mut [u8], mp3buf_size: i32) -> i32 {
    let pcm_samples_per_frame = 576 * gfc.cfg.mode_gr;
    if gfc.class_id != LAME_ID { return -3; }
    if nsamples == 0 { return 0; }
    // copy out any tags that may have been written into bitstream
    let mp3out = copy_buffer(gfc, mp3buf, if mp3buf_size == 0 { i32::MAX } else { mp3buf_size }, 0);
    if mp3out < 0 { return mp3out; }   // not enough buffer space
    let mut mp3size = mp3out;
    let in_buffer = [std::mem::take(&mut gfc.sv_enc.in_buffer_0), std::mem::take(&mut gfc.sv_enc.in_buffer_1)];
    let ret = codifica(gfc, &in_buffer, &mut nsamples, mp3buf, mp3buf_size, &mut mp3size, pcm_samples_per_frame);
    let [a, b] = in_buffer;
    gfc.sv_enc.in_buffer_0 = a;
    gfc.sv_enc.in_buffer_1 = b;
    if ret < 0 { return ret; }
    debug_assert!(nsamples == 0);
    mp3size
}
/// El bucle de lame_encode_buffer_sample_t, con los búferes de entrada fuera de gfc.
fn codifica(gfc: &mut lame_internal_flags, in_buffer: &[Vec<sample_t>; 2], nsamples: &mut i32, mp3buf: &mut [u8], mp3buf_size: i32, mp3size: &mut i32, pcm_samples_per_frame: i32) -> i32 {
    let mf_needed = calcNeeded(&gfc.cfg);
    let channels_out = gfc.cfg.channels_out;
    let mut leidas = [0usize; 2];
    while *nsamples > 0 {
        let (mut n_in, mut n_out) = (0, 0);   // number of input samples processed with fill_buffer; number of samples output with fill_buffer
        // copy in new samples into mfbuf, with resampling
        fill_buffer(gfc, [&in_buffer[0][leidas[0]..], &in_buffer[1][leidas[1]..]], *nsamples, &mut n_in, &mut n_out);
        // compute ReplayGain of resampled input if requested
        if gfc.cfg.findReplayGain != 0 && gfc.cfg.decode_on_the_fly == 0 {
            let esv = &gfc.sv_enc;
            let k = esv.mf_size as usize;
            if AnalyzeSamples(gfc.sv_rpg.rgdata.as_deref_mut().unwrap(), &esv.mfbuf[0][k..], &esv.mfbuf[1][k..], n_out as usize, channels_out) == GAIN_ANALYSIS_ERROR { return -6; }
        }
        // update in_buffer counters
        *nsamples -= n_in;
        leidas[0] += n_in as usize;
        if channels_out == 2 { leidas[1] += n_in as usize; }
        // update mfbuf[] counters
        let esv = &mut gfc.sv_enc;
        esv.mf_size += n_out;
        debug_assert!(esv.mf_size <= MFSIZE as i32);
        // lame_encode_flush may have set gfc->mf_sample_to_encode to 0 so we have to reinitialize it here when that happened.
        if esv.mf_samples_to_encode < 1 { esv.mf_samples_to_encode = (ENCDELAY + POSTDELAY) as i32; }
        esv.mf_samples_to_encode += n_out;
        if esv.mf_size >= mf_needed {
            // encode the frame.
            let buf_size = if mp3buf_size == 0 { i32::MAX } else { mp3buf_size - *mp3size };   // space available
            let mfbuf = esv.mfbuf.clone();
            let ret = lame_encode_mp3_frame(gfc, &mfbuf[0], &mfbuf[1], &mut mp3buf[*mp3size as usize..], buf_size).unwrap_or_else(|e| e as i32);
            if ret < 0 { return ret; }
            *mp3size += ret;
            // shift out old samples
            let esv = &mut gfc.sv_enc;
            esv.mf_size -= pcm_samples_per_frame;
            esv.mf_samples_to_encode -= pcm_samples_per_frame;
            let (p, n) = (pcm_samples_per_frame as usize, esv.mf_size as usize);
            for ch in 0..channels_out as usize { esv.mfbuf[ch].copy_within(p..p + n, 0); }
        }
    }
    0
}

/// Los tipos de PCMSampleType: short, int, long (32 bits en Windows), float y double.
pub trait PCMSampleType: Copy { fn a_sample_t(self) -> sample_t; }
impl PCMSampleType for i16 { fn a_sample_t(self) -> sample_t { self as sample_t } }
impl PCMSampleType for i32 { fn a_sample_t(self) -> sample_t { self as sample_t } }
impl PCMSampleType for f32 { fn a_sample_t(self) -> sample_t { self } }
impl PCMSampleType for f64 { fn a_sample_t(self) -> sample_t { self as sample_t } }

fn lame_copy_inbuffer<T: PCMSampleType>(gfc: &mut lame_internal_flags, l: &[T], r: &[T], nsamples: i32, jump: usize, s: FLOAT) {
    // Apply user defined re-scaling
    let m = gfc.cfg.pcm_transform.map(|f| f.map(|x| s * x));
    // make a copy of input buffer, changing type to sample_t
    for i in 0..nsamples as usize {
        let xl = l[i * jump].a_sample_t();
        let xr = r[i * jump].a_sample_t();
        gfc.sv_enc.in_buffer_0[i] = xl * m[0][0] + xr * m[0][1];
        gfc.sv_enc.in_buffer_1[i] = xl * m[1][0] + xr * m[1][1];
    }
}
fn lame_encode_buffer_template<T: PCMSampleType>(gfp: &mut lame_global_flags, buffer_l: Option<&[T]>, buffer_r: Option<&[T]>, nsamples: i32, mp3buf: &mut [u8], mp3buf_size: i32, aa: usize, norm: FLOAT) -> i32 {
    if !valen(gfp) { return -3; }
    let gfc = gfc!(gfp);
    if nsamples == 0 { return 0; }
    if update_inbuffer_size(gfc, nsamples) != 0 { return -2; }
    // make a copy of input buffer, changing type to sample_t
    let Some(l) = buffer_l else { return 0 };
    let r = if gfc.cfg.channels_in > 1 { let Some(r) = buffer_r else { return 0 }; r } else { l };
    lame_copy_inbuffer(gfc, l, r, nsamples, aa, norm);
    lame_encode_buffer_sample_t(gfc, nsamples, mp3buf, mp3buf_size)
}
macro_rules! ENCODE { ($($n:ident $t:ty, $norm:expr;)*) => { $(pub fn $n(gfp: &mut lame_global_flags, pcm_l: Option<&[$t]>, pcm_r: Option<&[$t]>, nsamples: i32, mp3buf: &mut [u8], mp3buf_size: i32) -> i32 {
    lame_encode_buffer_template(gfp, pcm_l, pcm_r, nsamples, mp3buf, mp3buf_size, 1, $norm)
})* } }
macro_rules! ENCODE_INTERLEAVED { ($($n:ident $t:ty, $norm:expr;)*) => { $(pub fn $n(gfp: &mut lame_global_flags, pcm: &[$t], nsamples: i32, mp3buf: &mut [u8], mp3buf_size: i32) -> i32 {
    // input is assumed to be interleaved
    lame_encode_buffer_template(gfp, Some(pcm), Some(pcm.get(1..).unwrap_or(&[])), nsamples, mp3buf, mp3buf_size, 2, $norm)
})* } }
ENCODE! {
    lame_encode_buffer i16, 1.0;
    lame_encode_buffer_float f32, 1.0;   // input is assumed to be normalized to +/- 32768 for full scale
    lame_encode_buffer_ieee_float f32, 32767.0;   // input is assumed to be normalized to +/- 1.0 for full scale
    lame_encode_buffer_ieee_double f64, 32767.0;
    lame_encode_buffer_int i32, 1.0 / (1i64 << (8 * 4 - 16)) as f32;   // input is assumed to be normalized to +/- MAX_INT for full scale
    lame_encode_buffer_long2 i32, 1.0 / (1i64 << (8 * 4 - 16)) as f32;   // input is assumed to be normalized to +/- MAX_LONG for full scale
    lame_encode_buffer_long i32, 1.0;   // input is assumed to be normalized to +/- 32768 for full scale
}
ENCODE_INTERLEAVED! {
    lame_encode_buffer_interleaved_ieee_float f32, 32767.0;
    lame_encode_buffer_interleaved_ieee_double f64, 32767.0;
    lame_encode_buffer_interleaved i16, 1.0;
    lame_encode_buffer_interleaved_int i32, 1.0 / (1i64 << (8 * 4 - 16)) as f32;
}

/// Flush mp3 buffer, pad with ancillary data so last frame is complete. Reset reservoir size to 0, but keep all PCM samples and MDCT data in memory.
/// This option is used to break a large file into several mp3 files that when concatenated together will decode with no gaps. Because we set the reservoir=0, they will also decode seperately with no errors.
pub fn lame_encode_flush_nogap(gfp: &mut lame_global_flags, mp3buffer: &mut [u8], mp3buffer_size: i32) -> i32 {
    if !valen(gfp) { return -3; }
    let gfc = gfc!(gfp);
    flush_bitstream(gfc);
    let rc = copy_buffer(gfc, mp3buffer, if mp3buffer_size == 0 { i32::MAX } else { mp3buffer_size }, 1);
    save_gain_values(gfc);
    rc
}
/// called by lame_init_params.  You can also call this after flush_nogap if you want to write new id3v2 and Xing VBR tags into the bitstream
pub fn lame_init_bitstream(gfp: &mut lame_global_flags) -> i32 {
    if !vale(gfp) || gfp.internal_flags.is_none() { return -3; }
    gfc!(gfp).ov_enc.frame_number = 0;
    if gfp.write_id3tag_automatic != 0 { let _ = id3tag_write_v2(gfp); }
    // initialize histogram data optionally used by frontend
    let gfc = gfc!(gfp);
    gfc.ov_enc.bitrate_channelmode_hist = Default::default();
    gfc.ov_enc.bitrate_blocktype_hist = Default::default();
    gfc.ov_rpg.PeakSample = 0.0;
    // Write initial VBR Header to bitstream and init VBR data
    if gfc.cfg.write_lame_tag != 0 { let _ = InitVbrTag(gfp); }
    0
}

/// flush internal PCM sample buffers, then mp3 buffers; then write id3 v1 tags into bitstream.
pub fn lame_encode_flush(gfp: &mut lame_global_flags, mp3buffer: &mut [u8], mp3buffer_size: i32) -> i32 {
    if !valen(gfp) { return -3; }
    // Was flush already called?
    if gfc!(gfp).sv_enc.mf_samples_to_encode < 1 { return 0; }
    let buffer = [[0i16; 1152]; 2];
    let pcm_samples_per_frame = 576 * gfc!(gfp).cfg.mode_gr;
    let mf_needed = calcNeeded(&gfc!(gfp).cfg);
    let mut samples_to_encode = gfc!(gfp).sv_enc.mf_samples_to_encode - POSTDELAY as i32;
    let mut mp3count = 0i32;
    let mut resample_ratio = 1.0f64;
    if isResamplingNecessary(&gfc!(gfp).cfg) != 0 {
        resample_ratio = gfc!(gfp).cfg.samplerate_in as f64 / gfc!(gfp).cfg.samplerate_out as f64;
        // delay due to resampling; needs to be fixed, if resampling code gets changed
        samples_to_encode = (samples_to_encode as f64 + 16.0 / resample_ratio) as i32;
    }
    let mut end_padding = pcm_samples_per_frame - samples_to_encode % pcm_samples_per_frame;
    if end_padding < 576 { end_padding += pcm_samples_per_frame; }
    gfc!(gfp).ov_enc.encoder_padding = end_padding;
    let mut frames_left = (samples_to_encode + end_padding) / pcm_samples_per_frame;
    let mut imp3 = 0;
    while frames_left > 0 && imp3 >= 0 {
        let frame_num = gfc!(gfp).ov_enc.frame_number;
        let bunch = (((mf_needed - gfc!(gfp).sv_enc.mf_size) as f64 * resample_ratio) as i32).min(1152).max(1);
        let remaining = if mp3buffer_size == 0 { 0 } else { mp3buffer_size - mp3count };
        // send in a frame of 0 padding until all internal sample buffers are flushed
        imp3 = lame_encode_buffer(gfp, Some(&buffer[0]), Some(&buffer[1]), bunch, &mut mp3buffer[mp3count as usize..], remaining);
        if imp3 >= 0 { mp3count += imp3; }
        // even a single pcm sample can produce several frames! for example: 1 Hz input file resampled to 8 kHz mpeg2.5
        let new_frames = gfc!(gfp).ov_enc.frame_number - frame_num;
        if new_frames > 0 { frames_left -= new_frames; }
    }
    // Set esv->mf_samples_to_encode to 0, so we may detect and break loops calling it more than once in a row.
    gfc!(gfp).sv_enc.mf_samples_to_encode = 0;
    if imp3 < 0 { return imp3; }   // some type of fatal error
    let queda = |mp3count: i32| if mp3buffer_size == 0 { i32::MAX } else { mp3buffer_size - mp3count };
    // mp3 related stuff.  bit buffer might still contain some mp3 data
    flush_bitstream(gfc!(gfp));
    imp3 = copy_buffer(gfc!(gfp), &mut mp3buffer[mp3count as usize..], queda(mp3count), 1);
    save_gain_values(gfc!(gfp));
    if imp3 < 0 { return imp3; }
    mp3count += imp3;
    if gfp.write_id3tag_automatic != 0 {
        // write a id3 tag to the bitstream
        let _ = id3tag_write_v1(gfp);
        imp3 = copy_buffer(gfc!(gfp), &mut mp3buffer[mp3count as usize..], queda(mp3count), 0);
        if imp3 < 0 { return imp3; }
        mp3count += imp3;
    }
    mp3count
}

/// frees internal buffers
pub fn lame_close(gfp: &mut lame_global_flags) -> i32 {
    let mut ret = 0;
    if gfp.class_id == LAME_ID {
        gfp.class_id = 0;
        if gfp.internal_flags.as_deref().is_none_or(|gfc| gfc.class_id != LAME_ID) { ret = -3; }
        gfp.internal_flags = None;
        gfp.lame_allocated_gfp = 0;
    }
    ret
}
/// flush internal mp3 buffers, and free internal buffers
pub fn lame_encode_finish(gfp: &mut lame_global_flags, mp3buffer: &mut [u8], mp3buffer_size: i32) -> i32 {
    let ret = lame_encode_flush(gfp, mp3buffer, mp3buffer_size);
    let _ = lame_close(gfp);
    ret
}
/// write VBR Xing header, and ID3 version 1 tag, if asked for
pub fn lame_mp3_tags_fid(gfp: &lame_global_flags, fpStream: &mut (impl Read + Write + Seek)) {
    if !valen(gfp) { return; }
    let gfc = gfp.internal_flags.as_deref().unwrap();
    if gfc.cfg.write_lame_tag == 0 { return; }
    // Write Xing header again
    if fpStream.seek(SeekFrom::Start(0)).is_ok() {
        match PutVbrTag(gfp, fpStream) {
            -1 => ERRORF!(gfc, "Error: could not update LAME tag.\n"),
            -2 => ERRORF!(gfc, "Error: could not update LAME tag, file not seekable.\n"),
            -3 => ERRORF!(gfc, "Error: could not update LAME tag, file not readable.\n"),
            _ => {}
        }
    }
}

fn lame_init_internal_flags(gfc: &mut lame_internal_flags) {
    gfc.cfg.vbr_min_bitrate_index = 1;   // not  0 ?????
    gfc.cfg.vbr_max_bitrate_index = 13;   // not 14 ?????
    gfc.cfg.decode_on_the_fly = 0;
    gfc.cfg.findReplayGain = 0;
    gfc.cfg.findPeakSample = 0;
    gfc.sv_qnt.OldValue = [180, 180];
    gfc.sv_qnt.CurrentStep = [4, 4];
    gfc.sv_qnt.masking_lower = 1.0;
    // The reason for int mf_samples_to_encode = ENCDELAY + POSTDELAY; ENCDELAY = internal encoder delay. And then we have to add POSTDELAY=288 because of the 50% MDCT overlap. A 576 MDCT granule decodes to 1152 samples. To synthesize the 576 samples centered under this granule we need the previous granule for the first 288 samples (no problem), and the next granule for the next 288 samples (not possible if this is last granule). So we need to pad with 288 samples to make sure we can encode the 576 samples we are interested in.
    gfc.sv_enc.mf_samples_to_encode = (ENCDELAY + POSTDELAY) as i32;
    gfc.sv_enc.mf_size = (ENCDELAY - MDCTDELAY) as i32;   // we pad input with this many 0's
    gfc.ov_enc.encoder_padding = 0;
    gfc.ov_enc.encoder_delay = ENCDELAY as i32;
    gfc.ov_rpg.RadioGain = 0;
    gfc.ov_rpg.noclipGainChange = 0;
    gfc.ov_rpg.noclipScale = -1.0;
    gfc.ATH = Some(Box::new(ATH_t::nuevo()));
    gfc.sv_rpg.rgdata = Some(Box::new(replaygain_t::nuevo()));
}

/// initialize mp3 encoder
pub fn lame_init_old(gfp: &mut lame_global_flags) -> i32 {
    *gfp = lame_global_flags::nuevo();
    gfp.class_id = LAME_ID;
    // Global flags.  set defaults here for non-zero values; see lame.h for description; set integer values to -1 to mean that LAME will compute the best value, UNLESS the calling program as set it (and the value is no longer -1)
    gfp.strict_ISO = buffer_constraint::MDB_MAXIMUM as i32;
    gfp.mode = MPEG_mode::NOT_SET;
    gfp.original = 1;
    gfp.samplerate_in = 44100;
    gfp.num_channels = 2;
    gfp.num_samples = MAX_U_32_NUM;
    gfp.write_lame_tag = 1;
    gfp.quality = -1;
    gfp.short_blocks = short_block_t::short_block_not_set;
    gfp.subblock_gain = -1;
    gfp.lowpasswidth = -1;
    gfp.highpasswidth = -1;
    gfp.VBR = vbr_mode::vbr_off;
    gfp.VBR_q = 4;
    gfp.VBR_mean_bitrate_kbps = 128;
    gfp.quant_comp = -1;
    gfp.quant_comp_short = -1;
    gfp.msfix = -1.0;
    gfp.attackthre = -1.0;
    gfp.attackthre_s = -1.0;
    gfp.scale = 1.0;
    gfp.scale_left = 1.0;
    gfp.scale_right = 1.0;
    gfp.ATHcurve = -1.0;
    gfp.ATHtype = -1;   // default = -1 = set in lame_init_params
    gfp.athaa_type = -1;
    gfp.useTemporal = -1;
    gfp.interChRatio = -1.0;
    gfp.asm_optimizations = asm_optimizations_t { mmx: 1, amd3dnow: 1, sse: 1 };
    gfp.write_id3tag_automatic = 1;
    gfp.report = report_t { msgf: Some(lame_report_def), debugf: Some(lame_report_def), errorf: Some(lame_report_def) };
    let mut gfc = Box::new(lame_internal_flags::nuevo());
    lame_init_internal_flags(&mut gfc);
    gfp.internal_flags = Some(gfc);
    0
}
pub fn lame_init() -> lame_t {
    init_log_table();
    let mut gfp = Box::new(lame_global_flags::nuevo());
    lame_init_old(&mut gfp);
    gfp.lame_allocated_gfp = 1;
    gfp
}

/***********************************************************************
 *  some simple statistics
 *
 *  Robert Hegemann 2000-10-11
 ***********************************************************************/
// bitrate index 0: free bitrate -> not allowed in VBR mode; index 15 -> not allowed.
/// La fila de arriba, o la 0 y ceros con formato libre.
fn fila_del_histograma(cfg: &SessionConfig_t, j: usize) -> Option<usize> { if cfg.free_format != 0 { (j == 0).then_some(0) } else { Some(j + 1) } }

pub fn lame_bitrate_kbps(gfp: &lame_global_flags, bitrate_kbps: &mut [i32; 14]) {
    if !valen(gfp) { return; }
    let cfg = &gfp.internal_flags.as_deref().unwrap().cfg;
    if cfg.free_format != 0 {
        bitrate_kbps.fill(-1);
        bitrate_kbps[0] = cfg.avg_bitrate;
    } else { bitrate_kbps.copy_from_slice(&bitrate_table[cfg.version as usize][1..15]); }
}
pub fn lame_bitrate_hist(gfp: &lame_global_flags, bitrate_count: &mut [i32; 14]) {
    if !valen(gfp) { return; }
    let gfc = gfp.internal_flags.as_deref().unwrap();
    for (i, x) in bitrate_count.iter_mut().enumerate() { *x = fila_del_histograma(&gfc.cfg, i).map_or(0, |j| gfc.ov_enc.bitrate_channelmode_hist[j][4]); }
}
pub fn lame_stereo_mode_hist(gfp: &lame_global_flags, stmode_count: &mut [i32; 4]) {
    if !valen(gfp) { return; }
    stmode_count.copy_from_slice(&gfp.internal_flags.as_deref().unwrap().ov_enc.bitrate_channelmode_hist[15][..4]);
}
pub fn lame_bitrate_stereo_mode_hist(gfp: &lame_global_flags, bitrate_stmode_count: &mut [[i32; 4]; 14]) {
    if !valen(gfp) { return; }
    let gfc = gfp.internal_flags.as_deref().unwrap();
    for (j, f) in bitrate_stmode_count.iter_mut().enumerate() { for (i, x) in f.iter_mut().enumerate() { *x = fila_del_histograma(&gfc.cfg, j).map_or(0, |k| gfc.ov_enc.bitrate_channelmode_hist[k][i]); } }
}
pub fn lame_block_type_hist(gfp: &lame_global_flags, btype_count: &mut [i32; 6]) {
    if !valen(gfp) { return; }
    *btype_count = gfp.internal_flags.as_deref().unwrap().ov_enc.bitrate_blocktype_hist[15];
}
pub fn lame_bitrate_block_type_hist(gfp: &lame_global_flags, bitrate_btype_count: &mut [[i32; 6]; 14]) {
    if !valen(gfp) { return; }
    let gfc = gfp.internal_flags.as_deref().unwrap();
    for (j, f) in bitrate_btype_count.iter_mut().enumerate() { *f = fila_del_histograma(&gfc.cfg, j).map_or([0; 6], |k| gfc.ov_enc.bitrate_blocktype_hist[k]); }
}
