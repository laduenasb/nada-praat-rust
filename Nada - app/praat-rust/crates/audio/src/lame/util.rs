// external/lame/util.c (Praat 7.0.04)
/*
 *	lame utility library source file
 *
 *	Copyright (c) 1999 Albert L Faber
 *	Copyright (c) 2000-2005 Alexander Leidinger
 *
 * This library is free software; you can redistribute it and/or
 * modify it under the terms of the GNU Library General Public
 * License as published by the Free Software Foundation; either
 * version 2 of the License, or (at your option) any later version.
 *
 * This library is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.	 See the GNU
 * Library General Public License for more details.
 *
 * You should have received a copy of the GNU Library General Public
 * License along with this library; if not, write to the
 * Free Software Foundation, Inc., 59 Temple Place - Suite 330,
 * Boston, MA 02111-1307, USA.
 */
//! Sin equivalente en Rust: free_id3tag, free_global_data, freegfc, calloc_aligned y free_aligned
//! (la memoria tiene dueño) y disable_FPE (vacía en Windows sin ABORTFP). freq2cbw está en #if 0.
//! lame__config.h define USE_FAST_LOG. La tabla se calcula sola la primera vez que se usa.
#![allow(non_snake_case, non_upper_case_globals)]
use super::tables::bitrate_table;
use super::tipos::*;

fn ATHformula_GB(mut f: FLOAT, value: FLOAT, f_min: FLOAT, f_max: FLOAT) -> FLOAT {
    if (f as f64) < -0.3 { f = 3410.0; }
    f /= 1000.0;
    f = Max(f_min, f);
    f = Min(f_max, f);
    let f = f as f64;
    (3.640 * f.powf(-0.8)
        - 6.800 * (-0.6 * (f - 3.4).powf(2.0)).exp()
        + 6.000 * (-0.15 * (f - 8.7).powf(2.0)).exp()
        + (0.6 + 0.04 * value as f64) * 0.001 * f.powf(4.0)) as FLOAT
}

pub fn ATHformula(cfg: &SessionConfig_t, f: FLOAT) -> FLOAT {
    match cfg.ATHtype {
        0 => ATHformula_GB(f, 9.0, 0.1, 24.0),
        1 => ATHformula_GB(f, -1.0, 0.1, 24.0),
        2 => ATHformula_GB(f, 0.0, 0.1, 24.0),
        3 => ATHformula_GB(f, 1.0, 0.1, 24.0) + 6.0,
        4 => ATHformula_GB(f, cfg.ATHcurve, 0.1, 24.0),
        5 => ATHformula_GB(f, cfg.ATHcurve, 3.41, 16.1),
        _ => ATHformula_GB(f, 0.0, 0.1, 24.0),
    }
}

pub fn freq2bark(mut freq: FLOAT) -> FLOAT {
    if freq < 0.0 { freq = 0.0; }
    freq = (freq as f64 * 0.001) as FLOAT;
    (13.0 * (0.76 * freq as f64).atan() + 3.5 * ((freq * freq) as f64 / (7.5 * 7.5)).atan()) as FLOAT
}

pub fn FindNearestBitrate(bRate: i32, mut version: i32, samplerate: i32) -> i32 {
    if samplerate < 16000 { version = 2; }
    let t = &bitrate_table[version as usize];
    let mut bitrate = t[1];
    for i in 2..=14 {
        if t[i] > 0 && t[i].wrapping_sub(bRate).wrapping_abs() < bitrate.wrapping_sub(bRate).wrapping_abs() { bitrate = t[i]; }
    }
    bitrate
}

pub fn nearestBitrateFullIndex(bitrate: u16) -> i32 {
    const FULL: [i32; 17] = [8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320];
    let bitrate = bitrate as i32;
    let (mut upper_range_kbps, mut upper_range) = (FULL[16], 16);
    let (mut lower_range_kbps, mut lower_range) = (FULL[16], 16);
    for b in 0..16 {
        if Max(bitrate, FULL[b + 1]) != bitrate {
            upper_range_kbps = FULL[b + 1];
            upper_range = b + 1;
            lower_range_kbps = FULL[b];
            lower_range = b;
            break;
        }
    }
    if upper_range_kbps - bitrate > bitrate - lower_range_kbps { return lower_range as i32; }
    upper_range as i32
}

pub fn map2MP3Frequency(freq: i32) -> i32 {
    for f in [8000, 11025, 12000, 16000, 22050, 24000, 32000, 44100] { if freq <= f { return f; } }
    48000
}

pub fn BitrateIndex(bRate: i32, mut version: i32, samplerate: i32) -> i32 {
    if samplerate < 16000 { version = 2; }
    for i in 0..=14 {
        let b = bitrate_table[version as usize][i];
        if b > 0 && b == bRate { return i as i32; }
    }
    -1
}

pub fn SmpFrqIndex(sample_freq: i32, version: &mut i32) -> i32 {
    let (v, i) = match sample_freq {
        44100 => (1, 0), 48000 => (1, 1), 32000 => (1, 2),
        22050 => (0, 0), 24000 => (0, 1), 16000 => (0, 2),
        11025 => (0, 0), 12000 => (0, 1), 8000 => (0, 2),
        _ => (0, -1),
    };
    *version = v;
    i
}

fn blackman(mut x: FLOAT, fcn: FLOAT, l: i32) -> FLOAT {
    let wcn = (PI * fcn as f64) as FLOAT;
    x /= l as FLOAT;
    if x < 0.0 { x = 0.0; }
    if x > 1.0 { x = 1.0; }
    let x2 = (x as f64 - 0.5) as FLOAT;
    let bkwn = (0.42 - 0.5 * ((2.0 * x) as f64 * PI).cos() + 0.08 * ((4.0 * x) as f64 * PI).cos()) as FLOAT;
    if (x2 as f64).abs() < 1e-9 { (wcn as f64 / PI) as FLOAT }
    else {
        ((bkwn as f64 * ((l as FLOAT * wcn * x2) as f64).sin()) / (PI * l as f64 * x2 as f64)) as FLOAT
    }
}

fn gcd(i: i32, j: i32) -> i32 { if j != 0 { gcd(j, i % j) } else { i } }

/// outbuf: el tramo de mfbuf que empieza en mf_size, ya separado de gfc.
fn fill_buffer_resample(gfc: &mut lame_internal_flags, outbuf: &mut [sample_t], desired_len: i32,
                        inbuf: &[sample_t], len: i32, num_used: &mut i32, ch: usize) -> i32 {
    let cfg = gfc.cfg;
    let resample_ratio = cfg.samplerate_in as f64 / cfg.samplerate_out as f64;
    let mut bpc = cfg.samplerate_out / gcd(cfg.samplerate_out, cfg.samplerate_in);
    if bpc > BPC as i32 { bpc = BPC as i32; }
    let intratio = ((resample_ratio - (0.5 + resample_ratio).floor()).abs() < f32::EPSILON as f64) as i32 as FLOAT;
    let mut fcn = (1.00 / resample_ratio) as FLOAT;
    if fcn > 1.00 { fcn = 1.00; }
    let mut filter_l = 31;
    filter_l = (filter_l as FLOAT + intratio) as i32;
    let BLACKSIZE = filter_l + 1;
    let esv = &mut gfc.sv_enc;
    if gfc.fill_buffer_resample_init == 0 {
        esv.inbuf_old[0] = vec![0.0; BLACKSIZE as usize];
        esv.inbuf_old[1] = vec![0.0; BLACKSIZE as usize];
        esv.itime = [0.0; 2];
        for j in 0..=2 * bpc {
            let mut sum: FLOAT = 0.0;
            let offset = ((j - bpc) as f64 / (2.0 * bpc as f64)) as FLOAT;
            let mut fila = vec![0.0; BLACKSIZE as usize];
            for i in 0..=filter_l {
                let v = blackman(i as FLOAT - offset, fcn, filter_l);
                fila[i as usize] = v;
                sum += v;
            }
            for v in &mut fila { *v /= sum; }
            esv.blackfilt[j as usize] = fila;
        }
        gfc.fill_buffer_resample_init = 1;
    }
    let itime = esv.itime[ch];
    let inbuf_old = &mut esv.inbuf_old[ch];
    let mut j = 0;
    let mut k = 0;
    while k < desired_len {
        let time0 = k as f64 * resample_ratio;
        j = (time0 - itime).floor() as i32;
        if filter_l + j - filter_l / 2 >= len { break; }
        let offset = (time0 - itime - (j as f64 + 0.5 * (filter_l % 2) as f64)) as FLOAT;
        debug_assert!((offset as f64).abs() <= 0.501);
        let joff = ((offset * 2.0 * bpc as FLOAT + bpc as FLOAT) as f64 + 0.5).floor() as usize;
        // PRECOMPUTE está definido justo encima de la función en util.c.
        let filtro = &esv.blackfilt[joff];
        let mut xvalue: FLOAT = 0.0;
        for i in 0..=filter_l {
            let j2 = i + j - filter_l / 2;
            let y = if j2 < 0 { inbuf_old[(BLACKSIZE + j2) as usize] } else { inbuf[j2 as usize] };
            xvalue += y * filtro[i as usize];
        }
        outbuf[k as usize] = xvalue;
        k += 1;
    }
    *num_used = Min(len, filter_l + j - filter_l / 2);
    esv.itime[ch] += *num_used as f64 - k as f64 * resample_ratio;
    let (n, b) = (*num_used as usize, BLACKSIZE as usize);
    if n >= b { inbuf_old[..b].copy_from_slice(&inbuf[n - b..n]); }
    else {
        inbuf_old.copy_within(n..b, 0);
        inbuf_old[b - n..b].copy_from_slice(&inbuf[..n]);
    }
    k
}

pub fn isResamplingNecessary(cfg: &SessionConfig_t) -> i32 {
    let l = (cfg.samplerate_out as f32 * 0.9995f32) as i32;
    let h = (cfg.samplerate_out as f32 * 1.0005f32) as i32;
    (cfg.samplerate_in < l || h < cfg.samplerate_in) as i32
}

/// mfbuf es siempre gfc.sv_enc.mfbuf (única llamada, en lame.c), así que no se pasa aparte.
pub fn fill_buffer(gfc: &mut lame_internal_flags, in_buffer: [&[sample_t]; 2], nsamples: i32, n_in: &mut i32, n_out: &mut i32) {
    let mf_size = gfc.sv_enc.mf_size as usize;
    let framesize = 576 * gfc.cfg.mode_gr;
    let nch = Max(gfc.cfg.channels_out, 1) as usize;   // do … while: al menos una vez
    if isResamplingNecessary(&gfc.cfg) != 0 {
        let mut nout = 0;
        let mut out = vec![0.0; framesize as usize];
        for ch in 0..nch {
            nout = fill_buffer_resample(gfc, &mut out, framesize, in_buffer[ch], nsamples, n_in, ch);
            gfc.sv_enc.mfbuf[ch][mf_size..mf_size + nout as usize].copy_from_slice(&out[..nout as usize]);
        }
        *n_out = nout;
    } else {
        let nout = Min(framesize, nsamples);
        for ch in 0..nch {
            gfc.sv_enc.mfbuf[ch][mf_size..mf_size + nout as usize].copy_from_slice(&in_buffer[ch][..nout as usize]);
        }
        *n_out = nout;
        *n_in = nout;
    }
}

pub fn lame_report_def(texto: &str) { eprint!("{texto}"); }

/// Los formatos de C llegan ya convertidos en texto.
pub fn lame_report_fnc(print_f: lame_report_function, texto: &str) { if let Some(f) = print_f { f(texto) } }
pub fn lame_debugf(gfc: &lame_internal_flags, texto: &str) { lame_report_fnc(gfc.report_dbg, texto) }
pub fn lame_msgf(gfc: &lame_internal_flags, texto: &str) { lame_report_fnc(gfc.report_msg, texto) }
pub fn lame_errorf(gfc: &lame_internal_flags, texto: &str) { lame_report_fnc(gfc.report_err, texto) }

pub fn has_MMX() -> i32 { 0 }
pub fn has_3DNow() -> i32 { 0 }
/// Solo _M_X64 (de MSVC) o MIN_ARCH_SSE dan 1; Praat se compila con MinGW, que no define ninguno.
pub fn has_SSE() -> i32 { 0 }
pub fn has_SSE2() -> i32 { 0 }

const LOG2_SIZE: usize = 512;
const LOG2_SIZE_L2: i32 = 9;
static log_table: std::sync::LazyLock<[f32; LOG2_SIZE + 1]> = std::sync::LazyLock::new(||
    std::array::from_fn(|j| (((1.0f32 + j as f32 / LOG2_SIZE as f32) as f64).ln() / 2.0f64.ln()) as f32));

pub fn init_log_table() { std::sync::LazyLock::force(&log_table); }

pub fn fast_log2(x: f32) -> f32 {
    let i = x.to_bits() as i32;
    let mut mantisse = i & 0x7fffff;
    let mut log2val = (((i >> 23) & 0xFF) - 0x7f) as f32;
    let mut partial = (mantisse & ((1 << (23 - LOG2_SIZE_L2)) - 1)) as f32;
    partial *= 1.0f32 / (1 << (23 - LOG2_SIZE_L2)) as f32;
    mantisse >>= 23 - LOG2_SIZE_L2;
    let m = mantisse as usize;
    log2val += log_table[m] * (1.0f32 - partial) + log_table[m + 1] * partial;
    log2val
}
