/*
 * MP3 quantization
 *
 * Copyright (c) 1999-2000 Mark Taylor
 * Copyright (c) 2000-2012 Robert Hegemann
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
 * Free Software Foundation, Inc., 59 Temple Place - Suite 330,
 * Boston, MA 02111-1307, USA.
 */
/* external/lame/vbrquantize.c
 * $Id: vbrquantize.c,v 1.142 2012/02/07 13:36:35 robert Exp $
 * external/lame/vbrquantize.h — MP3 VBR quantization
 * Copyright (c) 1999 Mark Taylor, misma licencia GNU Library GPL v2 o posterior.
 */
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use super::tipos::*;
#[allow(unused_imports)]
use super::tables;
use super::quantize_pvt::{adj43asm, ipow20, pow20, pow43, pretab};
use super::takehiro::{MAGIC_FLOAT, MAGIC_INT};

pub type alloc_sf_f = fn(&mut algo_t<'_>, &[i32], &[i32], i32);
pub type find_sf_f = fn(&[FLOAT], &[FLOAT], FLOAT, u32, u8) -> u8;

pub struct algo_t<'a> {
    pub alloc: alloc_sf_f,
    pub find: find_sf_f,
    pub xr34orig: &'a [FLOAT],
    pub gfc: &'a lame_internal_flags,
    pub cod_info: &'a mut gr_info,
    pub mingain_l: i32,
    pub mingain_s: [i32; 3],
}

#[inline]
pub fn vec_max_c(xr34: &[FLOAT], bw: u32) -> FLOAT {
    let mut xfsf = 0.0;
    let end = (bw & !3) as usize;
    for j in (0..end).step_by(4) {
        for i in j..j + 4 {
            if xfsf < xr34[i] { xfsf = xr34[i]; }
        }
    }
    for i in (end..bw as usize).rev() {
        if xfsf < xr34[i] { xfsf = xr34[i]; }
    }
    xfsf
}

#[inline]
pub fn find_lowest_scalefac(xr34: FLOAT) -> u8 {
    let (mut sf_ok, mut sf, mut delsf) = (255u8, 128u8, 64u8);
    for _ in 0..8 {
        if ipow20[sf as usize] * xr34 <= IXMAX_VAL as FLOAT {
            sf_ok = sf;
            sf = sf.wrapping_sub(delsf);
        } else {
            sf = sf.wrapping_add(delsf);
        }
        delsf >>= 1;
    }
    sf_ok
}

// TAKEHIRO_IEEE754_HACK. to_bits reproduce las lecturas de fi_union.
#[inline]
pub fn k_34_4(x: &mut [f64], l3: &mut [i32]) {
    let mut fi = [0f32; 4];
    debug_assert!(x[..4].iter().all(|&v| v <= IXMAX_VAL as f64));
    for i in 0..4 {
        x[i] += MAGIC_FLOAT;
        fi[i] = x[i] as f32;
    }
    for i in 0..4 {
        let index = (fi[i].to_bits() as i32).wrapping_sub(MAGIC_INT);
        fi[i] = (x[i] + adj43asm[index as usize] as f64) as f32;
    }
    for i in 0..4 {
        l3[i] = (fi[i].to_bits() as i32).wrapping_sub(MAGIC_INT);
    }
}

// Requiere sfpow34 * xr34 <= IXMAX_VAL.
pub fn calc_sfb_noise_x34(xr: &[FLOAT], xr34: &[FLOAT], bw: u32, sf: u8) -> FLOAT {
    let sfpow = pow20[sf as usize + Q_MAX2];
    let sfpow34 = ipow20[sf as usize];
    let mut xfsf = 0f32;
    for j in (0..bw as usize).step_by(4) {
        let n = Min(4, bw as usize - j);
        let mut x = [0f64; 4];
        let mut l3 = [0; 4];
        for i in 0..n {
            x[i] = (sfpow34 * xr34[j + i]) as f64;
        }
        k_34_4(&mut x, &mut l3);
        x.fill(0.0);
        for i in 0..n {
            x[i] = (xr[j + i].abs() - sfpow * pow43[l3[i] as usize]) as f64;
        }
        let noise = (x[0] * x[0] + x[1] * x[1]) + (x[2] * x[2] + x[3] * x[3]);
        xfsf = (xfsf as f64 + noise) as f32;
    }
    xfsf
}

#[derive(Clone, Copy, Default)]
pub struct calc_noise_cache_t {
    pub valid: i32,
    pub value: FLOAT,
}

pub fn tri_calc_sfb_noise_x34(
    xr: &[FLOAT], xr34: &[FLOAT], l3_xmin: FLOAT, bw: u32, sf: u8,
    did_it: &mut [calc_noise_cache_t],
) -> u8 {
    for s in [Some(sf), sf.checked_add(1), sf.checked_sub(1)].into_iter().flatten() {
        let entry = &mut did_it[s as usize];
        if entry.valid == 0 {
            entry.valid = 1;
            entry.value = calc_sfb_noise_x34(xr, xr34, bw, s);
        }
        if l3_xmin < entry.value { return 1; }
    }
    0
}

// Robert Hegemann 2001-05-01. Paso determinado por el enmascaramiento permitido.
pub fn calc_scalefac(l3_xmin: FLOAT, bw: i32) -> i32 {
    let c = 5.799142446_f64 as FLOAT;
    let v = c * (l3_xmin / bw as FLOAT).log10() - 0.5f32;
    let n = if v.is_finite() && v < 2147483648.0f32 { v as i32 } else { i32::MIN };
    210i32.wrapping_add(n)
}

pub fn guess_scalefac_x34(
    _xr: &[FLOAT], _xr34: &[FLOAT], l3_xmin: FLOAT, bw: u32, sf_min: u8,
) -> u8 {
    calc_scalefac(l3_xmin, bw as i32).clamp(sf_min as i32, 255) as u8
}

pub fn find_scalefac_x34(
    xr: &[FLOAT], xr34: &[FLOAT], l3_xmin: FLOAT, bw: u32, sf_min: u8,
) -> u8 {
    let mut did_it = [calc_noise_cache_t::default(); 256];
    let (mut sf, mut sf_ok, mut delsf) = (128u8, 255u8, 128u8);
    let mut seen_good_one = false;
    for _ in 0..8 {
        delsf >>= 1;
        if sf <= sf_min {
            sf = sf.wrapping_add(delsf);
        } else if tri_calc_sfb_noise_x34(xr, xr34, l3_xmin, bw, sf, &mut did_it) != 0 {
            sf = sf.wrapping_sub(delsf);
        } else {
            sf_ok = sf;
            sf = sf.wrapping_add(delsf);
            seen_good_one = true;
        }
    }
    if seen_good_one { sf = sf_ok; }
    Max(sf, sf_min)
}

// Mark Taylor 2000, Robert Hegemann 2000-10-25. Variante vbr-mtrh.
pub fn block_sf(
    that: &mut algo_t<'_>, l3_xmin: &[FLOAT], vbrsf: &mut [i32], vbrsfmin: &mut [i32],
) -> i32 {
    let gi = &*that.cod_info;
    debug_assert!(gi.max_nonzero_coeff >= 0);
    let last = gi.max_nonzero_coeff as u32;
    let (mut maxsf, mut m_o) = (0, -1);
    let (mut sfb, mut j, mut i) = (0usize, 0u32, 0usize);
    that.mingain_l = 0;
    that.mingain_s = [0; 3];
    while j <= last {
        let w = gi.width[sfb] as u32;
        let l = Min(w, last.wrapping_sub(j).wrapping_add(1));
        let orig = &that.xr34orig[j as usize..];
        let m1 = find_lowest_scalefac(vec_max_c(orig, l)) as i32;
        vbrsfmin[sfb] = m1;
        that.mingain_l = Max(that.mingain_l, m1);
        that.mingain_s[i] = Max(that.mingain_s[i], m1);
        i = (i + 1) % 3;
        // MPEG 2.5 a 8 kHz deja bandas sin usar de ancho 2.
        vbrsf[sfb] = if (sfb as i32) < gi.psymax && w > 2 {
            if gi.energy_above_cutoff[sfb] != 0 {
                let m2 = (that.find)(&gi.xr[j as usize..], orig, l3_xmin[sfb], l, m1 as u8) as i32;
                maxsf = Max(maxsf, m2);
                if m_o < m2 && m2 < 255 { m_o = m2; }
                m2
            } else {
                maxsf = 255;
                255
            }
        } else {
            maxsf = Max(maxsf, m1);
            maxsf
        };
        sfb += 1;
        j = j.wrapping_add(w);
    }
    vbrsf[sfb..SFBMAX].fill(maxsf);
    vbrsfmin[sfb..SFBMAX].fill(0);
    if m_o > -1 {
        maxsf = m_o;
        for v in &mut vbrsf[..SFBMAX] {
            if *v == 255 { *v = m_o; }
        }
    }
    maxsf
}

#[inline]
fn band_gain(gi: &gr_info, sfb: usize) -> i32 {
    let ifqstep = if gi.scalefac_scale == 0 { 2 } else { 4 };
    let pre = if gi.preflag != 0 { pretab[sfb] } else { 0 };
    let s = gi.scalefac[sfb].wrapping_add(pre).wrapping_mul(ifqstep)
        .wrapping_add(gi.subblock_gain[gi.window[sfb] as usize].wrapping_mul(8));
    gi.global_gain.wrapping_sub(s)
}

// Mark Taylor 2000, Robert Hegemann 2000-10-20.
pub fn quantize_x34(that: &mut algo_t<'_>) {
    let gi = &mut *that.cod_info;
    debug_assert!(gi.max_nonzero_coeff >= 0);
    debug_assert!(gi.max_nonzero_coeff < 576);
    let last = gi.max_nonzero_coeff as u32;
    let (mut j, mut sfb) = (0u32, 0usize);
    while j <= last {
        let gain = band_gain(gi, sfb);
        let sfpow34 = ipow20[gain as u8 as usize];
        let w = gi.width[sfb] as u32;
        let m = last - j + 1;
        debug_assert!(gain >= 0);
        debug_assert!(gi.width[sfb] >= 0);
        let start = j as usize;
        j = j.wrapping_add(w);
        sfb += 1;
        let end = start + Min(w, m) as usize;
        for pos in (start..end).step_by(4) {
            let n = Min(4, end - pos);
            let mut x = [0f64; 4];
            for i in 0..n {
                x[i] = (sfpow34 * that.xr34orig[pos + i]) as f64;
            }
            if n == 4 {
                k_34_4(&mut x, &mut gi.l3_enc[pos..]);
            } else {
                let mut tmp_l3 = [0; 4];
                k_34_4(&mut x, &mut tmp_l3);
                gi.l3_enc[pos..end].copy_from_slice(&tmp_l3[..n]);
            }
        }
    }
}

const max_range_short: [u8; SBMAX_s * 3] = [
    15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7,
    0, 0, 0,
];
const max_range_long: [u8; SBMAX_l] = [
    15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 0,
];
const max_range_long_lsf_pretab: [u8; SBMAX_l] = [
    7, 7, 7, 7, 7, 7, 3, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

pub fn set_subblock_gain(cod_info: &mut gr_info, mingain_s: &[i32], sf: &mut [i32]) {
    let shift = if cod_info.scalefac_scale == 0 { 1 } else { 2 };
    let sbg = &mut cod_info.subblock_gain;
    let psydiv = Min(18, cod_info.psymax as u32) as usize;
    let mut min_sbg = 7;
    for i in 0..3 {
        let (mut maxsf1, mut maxsf2, mut minsf) = (0, 0, 1000);
        let mut sfb = i;
        while sfb < psydiv {
            let v = sf[sfb].wrapping_neg();
            maxsf1 = Max(maxsf1, v);
            minsf = Min(minsf, v);
            sfb += 3;
        }
        while sfb < SFBMAX {
            let v = sf[sfb].wrapping_neg();
            maxsf2 = Max(maxsf2, v);
            minsf = Min(minsf, v);
            sfb += 3;
        }
        maxsf1 = Max(maxsf1 - (15 << shift), maxsf2 - (7 << shift));
        sbg[i] = if minsf > 0 { minsf >> 3 } else { 0 };
        if maxsf1 > 0 { sbg[i] = Max(sbg[i], (maxsf1 + 7) >> 3); }
        if sbg[i] > 0 && mingain_s[i] > cod_info.global_gain - sbg[i] * 8 {
            sbg[i] = (cod_info.global_gain - mingain_s[i]) >> 3;
        }
        sbg[i] = Min(sbg[i], 7);
        min_sbg = Min(min_sbg, sbg[i]);
    }
    for sfb in (0..SFBMAX).step_by(3) {
        for i in 0..3 { sf[sfb + i] += sbg[i] * 8; }
    }
    if min_sbg > 0 {
        for v in &mut sbg[..3] { *v -= min_sbg; }
        cod_info.global_gain -= min_sbg * 8;
    }
}

pub fn set_scalefacs(
    cod_info: &mut gr_info, vbrsfmin: &[i32], sf: &mut [i32], max_range: &[u8],
) {
    let (step, shift) = if cod_info.scalefac_scale == 0 { (2, 1) } else { (4, 2) };
    let end = cod_info.sfbmax as usize;
    let preflag = cod_info.preflag != 0;
    if preflag {
        for sfb in 11..end { sf[sfb] += pretab[sfb] * step; }
    }
    for sfb in 0..end {
        let gain = cod_info.global_gain - cod_info.subblock_gain[cod_info.window[sfb] as usize] * 8
            - (if preflag { pretab[sfb] } else { 0 }) * step;
        let sc = &mut cod_info.scalefac[sfb];
        if sf[sfb] < 0 {
            let m = gain - vbrsfmin[sfb];
            *sc = (step - 1 - sf[sfb]) >> shift;
            *sc = Min(*sc, max_range[sfb] as i32);
            if *sc > 0 && (*sc << shift) > m { *sc = m >> shift; }
        } else {
            *sc = 0;
        }
    }
    cod_info.scalefac[end..].fill(0);
}

pub fn checkScalefactor(cod_info: &gr_info, vbrsfmin: &[i32]) -> i32 {
    for sfb in 0..cod_info.psymax as usize {
        if band_gain(cod_info, sfb) < vbrsfmin[sfb] { return 0; }
    }
    1
}

pub fn short_block_constrain(
    that: &mut algo_t<'_>, vbrsf: &[i32], vbrsfmin: &[i32], mut vbrmax: i32,
) {
    let gi = &mut *that.cod_info;
    let (mut maxover0, mut maxover1, mut delta) = (0, 0, 0);
    for sfb in 0..gi.psymax as usize {
        debug_assert!(vbrsf[sfb] >= vbrsfmin[sfb]);
        let v = vbrmax - vbrsf[sfb];
        delta = Max(delta, v);
        maxover0 = Max(maxover0, v - (4 * 14 + 2 * max_range_short[sfb] as i32));
        maxover1 = Max(maxover1, v - (4 * 14 + 4 * max_range_short[sfb] as i32));
    }
    let mover = if that.gfc.cfg.noise_shaping == 2 { Min(maxover0, maxover1) } else { maxover0 };
    delta = Min(delta, mover);
    vbrmax -= delta;
    maxover0 -= mover;
    maxover1 -= mover;
    if maxover0 == 0 {
        gi.scalefac_scale = 0;
    } else if maxover1 == 0 {
        gi.scalefac_scale = 1;
    }
    vbrmax = Max(vbrmax, that.mingain_l);
    gi.global_gain = vbrmax.clamp(0, 255);
    let mut sf_temp: [i32; SFBMAX] = std::array::from_fn(|i| vbrsf[i] - vbrmax);
    set_subblock_gain(gi, &that.mingain_s, &mut sf_temp);
    set_scalefacs(gi, vbrsfmin, &mut sf_temp, &max_range_short);
    debug_assert!(checkScalefactor(gi, vbrsfmin) != 0);
}

pub fn long_block_constrain(
    that: &mut algo_t<'_>, vbrsf: &[i32], vbrsfmin: &[i32], mut vbrmax: i32,
) {
    let gi = &mut *that.cod_info;
    let cfg = &that.gfc.cfg;
    let psymax = gi.psymax as usize;
    let mut max_rangep = if cfg.mode_gr == 2 { &max_range_long } else { &max_range_long_lsf_pretab };
    let (mut maxover0, mut maxover1, mut maxover0p, mut maxover1p) = (0, 0, 0, 0);
    let (mut delta, mut vm0p, mut vm1p) = (0, true, true);
    for sfb in 0..psymax {
        debug_assert!(vbrsf[sfb] >= vbrsfmin[sfb]);
        let v = vbrmax - vbrsf[sfb];
        delta = Max(delta, v);
        maxover0 = Max(maxover0, v - 2 * max_range_long[sfb] as i32);
        maxover1 = Max(maxover1, v - 4 * max_range_long[sfb] as i32);
        maxover0p = Max(maxover0p, v - 2 * (max_rangep[sfb] as i32 + pretab[sfb]));
        maxover1p = Max(maxover1p, v - 4 * (max_rangep[sfb] as i32 + pretab[sfb]));
    }
    let gain = Max(vbrmax - maxover0p, that.mingain_l);
    for sfb in 0..psymax {
        if (gain - vbrsfmin[sfb]) - 2 * pretab[sfb] <= 0 {
            vm0p = false;
            vm1p = false;
            break;
        }
    }
    if vm1p {
        let gain = Max(vbrmax - maxover1p, that.mingain_l);
        for sfb in 0..psymax {
            if (gain - vbrsfmin[sfb]) - 4 * pretab[sfb] <= 0 {
                vm1p = false;
                break;
            }
        }
    }
    if !vm0p { maxover0p = maxover0; }
    if !vm1p { maxover1p = maxover1; }
    if cfg.noise_shaping != 2 {
        maxover1 = maxover0;
        maxover1p = maxover0p;
    }
    let mover = Min(Min(Min(maxover0, maxover0p), maxover1), maxover1p);
    delta = Min(delta, mover);
    vbrmax -= delta;
    vbrmax = Max(vbrmax, that.mingain_l);
    maxover0 -= mover;
    maxover0p -= mover;
    maxover1 -= mover;
    maxover1p -= mover;
    if maxover0 == 0 {
        gi.scalefac_scale = 0;
        gi.preflag = 0;
        max_rangep = &max_range_long;
    } else if maxover0p == 0 {
        gi.scalefac_scale = 0;
        gi.preflag = 1;
    } else if maxover1 == 0 {
        gi.scalefac_scale = 1;
        gi.preflag = 0;
        max_rangep = &max_range_long;
    } else if maxover1p == 0 {
        gi.scalefac_scale = 1;
        gi.preflag = 1;
    } else {
        debug_assert!(false);
    }
    gi.global_gain = vbrmax.clamp(0, 255);
    let mut sf_temp: [i32; SFBMAX] = std::array::from_fn(|i| vbrsf[i] - vbrmax);
    set_scalefacs(gi, vbrsfmin, &mut sf_temp, max_rangep);
    debug_assert!(checkScalefactor(gi, vbrsfmin) != 0);
}

pub fn bitcount(that: &mut algo_t<'_>) -> Result<(), lame_errorcodes_t> {
    if super::takehiro::scale_bitcount(that.gfc, that.cod_info) == 0 { return Ok(()); }
    super::util::lame_errorf(that.gfc, "INTERNAL ERROR IN VBR NEW CODE (986), please send bug report\n");
    Err(LAME_INTERNALERROR)
}

pub fn quantizeAndCountBits(that: &mut algo_t<'_>) -> i32 {
    quantize_x34(that);
    that.cod_info.part2_3_length = super::takehiro::noquant_count_bits(that.gfc, that.cod_info, None);
    that.cod_info.part2_3_length
}

pub fn tryGlobalStepsize(
    that: &mut algo_t<'_>, sfwork: &[i32], vbrsfmin: &[i32], delta: i32,
) -> Result<i32, lame_errorcodes_t> {
    let xrpow_max = that.cod_info.xrpow_max;
    let mut sftemp = [0; SFBMAX];
    let mut vbrmax = 0;
    for i in 0..SFBMAX {
        let gain = Min(Max(sfwork[i].wrapping_add(delta), vbrsfmin[i]), 255);
        vbrmax = Max(vbrmax, gain);
        sftemp[i] = gain;
    }
    (that.alloc)(that, &sftemp, vbrsfmin, vbrmax);
    bitcount(that)?;
    let nbits = quantizeAndCountBits(that);
    that.cod_info.xrpow_max = xrpow_max;
    Ok(nbits)
}

pub fn searchGlobalStepsizeMax(
    that: &mut algo_t<'_>, sfwork: &[i32], vbrsfmin: &[i32], target: i32,
) -> Result<(), lame_errorcodes_t> {
    let gain = that.cod_info.global_gain;
    let (mut curr, mut gain_ok, mut l, mut r) = (gain, 1024, gain, 512);
    debug_assert!(gain >= 0);
    while l <= r {
        curr = (l + r) >> 1;
        let nbits = tryGlobalStepsize(that, sfwork, vbrsfmin, curr - gain)?;
        if nbits == 0 || nbits + that.cod_info.part2_length < target {
            r = curr - 1;
            gain_ok = curr;
        } else {
            l = curr + 1;
            if gain_ok == 1024 { gain_ok = curr; }
        }
    }
    if gain_ok != curr {
        tryGlobalStepsize(that, sfwork, vbrsfmin, gain_ok - gain)?;
    }
    Ok(())
}

pub fn sfDepth(sfwork: &[i32]) -> i32 {
    let mut m = 0;
    for &sf in &sfwork[..SFBMAX] {
        m = Max(m, 255i32.wrapping_sub(sf));
        debug_assert!(sf >= 0);
        debug_assert!(sf <= 255);
    }
    debug_assert!(m >= 0);
    debug_assert!(m <= 255);
    m
}

pub fn cutDistribution(sfwork: &[i32], sf_out: &mut [i32], cut: i32) {
    for i in 0..SFBMAX { sf_out[i] = Min(sfwork[i], cut); }
}

pub fn flattenDistribution(sfwork: &[i32], sf_out: &mut [i32], dm: i32, k: i32, p: i32) -> i32 {
    let mut sfmax = 0;
    for i in 0..SFBMAX {
        let x = if dm > 0 {
            let di = p.wrapping_sub(sfwork[i]);
            sfwork[i].wrapping_add(k.wrapping_mul(di) / dm).clamp(0, 255)
        } else {
            sfwork[i]
        };
        sf_out[i] = x;
        sfmax = Max(sfmax, x);
    }
    sfmax
}

pub fn tryThatOne(
    that: &mut algo_t<'_>, sftemp: &[i32], vbrsfmin: &[i32], vbrmax: i32,
) -> Result<i32, lame_errorcodes_t> {
    let xrpow_max = that.cod_info.xrpow_max;
    (that.alloc)(that, sftemp, vbrsfmin, vbrmax);
    bitcount(that)?;
    let nbits = quantizeAndCountBits(that) + that.cod_info.part2_length;
    that.cod_info.xrpow_max = xrpow_max;
    Ok(nbits)
}

pub fn outOfBitsStrategy(
    that: &mut algo_t<'_>, sfwork: &[i32], vbrsfmin: &[i32], target: i32,
) -> Result<(), lame_errorcodes_t> {
    let mut wrk = [0; SFBMAX];
    let dm = sfDepth(sfwork);
    let p = that.cod_info.global_gain;
    // Primero se varía k con p fijo. Después se varía p con k = dm.
    for part in 1..=2 {
        let (mut bu, mut bo) = if part == 1 { (0, dm) } else { (p, 255) };
        let mut bi = (bu + bo) / 2;
        let mut bi_ok = -1;
        let flatten = |wrk: &mut [i32], b| {
            if part == 1 {
                flattenDistribution(sfwork, wrk, dm, b, p)
            } else {
                flattenDistribution(sfwork, wrk, dm, dm, b)
            }
        };
        loop {
            let sfmax = flatten(&mut wrk, bi);
            let nbits = tryThatOne(that, &wrk, vbrsfmin, sfmax)?;
            if nbits <= target {
                bi_ok = bi;
                bo = bi - 1;
            } else {
                bu = bi + 1;
            }
            if bu > bo { break; }
            bi = (bu + bo) / 2;
        }
        if bi_ok >= 0 {
            if bi != bi_ok {
                let sfmax = flatten(&mut wrk, bi_ok);
                tryThatOne(that, &wrk, vbrsfmin, sfmax)?;
            }
            return Ok(());
        }
    }
    searchGlobalStepsizeMax(that, &wrk, vbrsfmin, target)
}

pub fn reduce_bit_usage(gfc: &mut lame_internal_flags, gr: i32, ch: i32) -> i32 {
    let mut side = gfc.l3_side.clone();
    super::takehiro::best_scalefac_store(gfc, gr, ch, &mut side);
    gfc.l3_side = side;
    let mut gi = gfc.l3_side.tt[gr as usize][ch as usize].clone();
    if gfc.cfg.use_best_huffman == 1 {
        super::takehiro::best_huffman_divide(gfc, &mut gi);
    }
    let bits = gi.part2_3_length.wrapping_add(gi.part2_length);
    gfc.l3_side.tt[gr as usize][ch as usize] = gi;
    bits
}

// sqrt opera en double. Los pesos, su suma y el reparto se redondean en float.
fn distribute(bits: &mut [i32], total: i32, fourth_root: bool) {
    let mut f = [0f32; 2];
    let mut s = 0f32;
    for i in 0..bits.len() {
        if bits[i] > 0 {
            let root = (bits[i] as f64).sqrt();
            f[i] = if fourth_root { root.sqrt() } else { root } as f32;
            s += f[i];
        }
    }
    for i in 0..bits.len() {
        bits[i] = if s > 0.0 { (total as f32 * f[i] / s) as i32 } else { 0 };
    }
}

fn redistribute(bits: &mut [i32; 2], used: &[i32; 2], margin: i32, limit: i32) {
    for i in 0..2 {
        let cap = used[i].wrapping_add(margin);
        if bits[i] > cap {
            bits[1 - i] = bits[1 - i].wrapping_add(bits[i]).wrapping_sub(cap);
            bits[i] = cap;
        }
    }
    for v in bits { *v = Min(*v, limit); }
}

pub fn VBR_encode_frame(
    gfc: &mut lame_internal_flags,
    xr34orig: &[[[FLOAT; 576]; 2]; 2],
    l3_xmin: &[[[FLOAT; SFBMAX]; 2]; 2],
    max_bits: &[[i32; 2]; 2],
) -> i32 {
    let ngr = gfc.cfg.mode_gr as usize;
    let nch = gfc.cfg.channels_out as usize;
    if ngr > 2 || nch > 2 { return LAME_INTERNALERROR as i32; }
    let mut sfwork_ = [[[0; SFBMAX]; 2]; 2];
    let mut vbrsfmin_ = [[[0; SFBMAX]; 2]; 2];
    let mut max_nbits_ch = [[0; 2]; 2];
    let mut max_nbits_gr = [0i32; 2];
    let mut max_nbits_fr = 0i32;
    let mut use_nbits_ch = [[MAX_BITS_PER_CHANNEL + 1; 2]; 2];
    let mut use_nbits_gr = [MAX_BITS_PER_GRANULE + 1; 2];
    let mut use_nbits_fr = 0i32;
    let find: find_sf_f = if gfc.cfg.full_outer_loop < 0 { guess_scalefac_x34 } else { find_scalefac_x34 };
    let mut alloc = [[long_block_constrain as alloc_sf_f; 2]; 2];
    let mut mingain_l = [[0; 2]; 2];
    let mut mingain_s = [[[0; 3]; 2]; 2];
    for gr in 0..ngr {
        for ch in 0..nch {
            max_nbits_ch[gr][ch] = max_bits[gr][ch];
            use_nbits_ch[gr][ch] = 0;
            max_nbits_gr[gr] = max_nbits_gr[gr].wrapping_add(max_bits[gr][ch]);
            max_nbits_fr = max_nbits_fr.wrapping_add(max_bits[gr][ch]);
            if gfc.l3_side.tt[gr][ch].block_type == SHORT_TYPE {
                alloc[gr][ch] = short_block_constrain;
            }
        }
    }

    // Los préstamos duran una pasada. Se conservan las ganancias entre pasadas.
    for gr in 0..ngr {
        for ch in 0..nch {
            if max_bits[gr][ch] <= 0 { continue; }
            let mut gi = gfc.l3_side.tt[gr][ch].clone();
            if !(0..576).contains(&gi.max_nonzero_coeff) { return LAME_INTERNALERROR as i32; }
            let mut that = algo_t {
                alloc: alloc[gr][ch], find, xr34orig: &xr34orig[gr][ch], gfc,
                cod_info: &mut gi, mingain_l: 0, mingain_s: [0; 3],
            };
            let sfwork = &mut sfwork_[gr][ch];
            let vbrsfmin = &mut vbrsfmin_[gr][ch];
            let vbrmax = block_sf(&mut that, &l3_xmin[gr][ch], sfwork, vbrsfmin);
            mingain_l[gr][ch] = that.mingain_l;
            mingain_s[gr][ch] = that.mingain_s;
            (that.alloc)(&mut that, sfwork, vbrsfmin, vbrmax);
            let result = bitcount(&mut that);
            gfc.l3_side.tt[gr][ch] = gi;
            if let Err(e) = result { return e as i32; }
        }
    }

    for gr in 0..ngr {
        use_nbits_gr[gr] = 0;
        for ch in 0..nch {
            if max_bits[gr][ch] > 0 {
                let mut gi = gfc.l3_side.tt[gr][ch].clone();
                gi.l3_enc.fill(0);
                let mut that = algo_t {
                    alloc: alloc[gr][ch], find, xr34orig: &xr34orig[gr][ch], gfc,
                    cod_info: &mut gi, mingain_l: mingain_l[gr][ch], mingain_s: mingain_s[gr][ch],
                };
                quantizeAndCountBits(&mut that);
                gfc.l3_side.tt[gr][ch] = gi;
            }
            use_nbits_ch[gr][ch] = reduce_bit_usage(gfc, gr as i32, ch as i32);
            use_nbits_gr[gr] = use_nbits_gr[gr].wrapping_add(use_nbits_ch[gr][ch]);
        }
        use_nbits_fr = use_nbits_fr.wrapping_add(use_nbits_gr[gr]);
    }

    if use_nbits_fr <= max_nbits_fr {
        let mut ok = true;
        for gr in 0..ngr {
            if use_nbits_gr[gr] > MAX_BITS_PER_GRANULE { ok = false; }
            for ch in 0..nch {
                // El campo part2_3_length solo tiene 12 bits.
                if use_nbits_ch[gr][ch] > MAX_BITS_PER_CHANNEL { ok = false; }
            }
        }
        if ok { return use_nbits_fr; }
    }

    let mut sum_fr = 0i32;
    for gr in 0..ngr {
        max_nbits_gr[gr] = 0;
        for ch in 0..nch {
            max_nbits_ch[gr][ch] = Min(use_nbits_ch[gr][ch], MAX_BITS_PER_CHANNEL);
            max_nbits_gr[gr] = max_nbits_gr[gr].wrapping_add(max_nbits_ch[gr][ch]);
        }
        if max_nbits_gr[gr] > MAX_BITS_PER_GRANULE {
            distribute(&mut max_nbits_ch[gr][..nch], MAX_BITS_PER_GRANULE, true);
            if nch > 1 {
                redistribute(&mut max_nbits_ch[gr], &use_nbits_ch[gr], 32, MAX_BITS_PER_CHANNEL);
            }
            max_nbits_gr[gr] = 0;
            for ch in 0..nch {
                max_nbits_gr[gr] += max_nbits_ch[gr][ch];
            }
        }
        sum_fr = sum_fr.wrapping_add(max_nbits_gr[gr]);
    }
    if sum_fr > max_nbits_fr {
        distribute(&mut max_nbits_gr[..ngr], max_nbits_fr, false);
        if ngr > 1 {
            redistribute(&mut max_nbits_gr, &use_nbits_gr, 125, MAX_BITS_PER_GRANULE);
        }
        for gr in 0..ngr {
            distribute(&mut max_nbits_ch[gr][..nch], max_nbits_gr[gr], false);
            if nch > 1 {
                redistribute(&mut max_nbits_ch[gr], &use_nbits_ch[gr], 32, MAX_BITS_PER_CHANNEL);
            }
        }
    }
    let mut ok = true;
    sum_fr = 0;
    for gr in 0..ngr {
        let mut sum_gr = 0i32;
        for ch in 0..nch {
            sum_gr = sum_gr.wrapping_add(max_nbits_ch[gr][ch]);
            if max_nbits_ch[gr][ch] > MAX_BITS_PER_CHANNEL { ok = false; }
        }
        sum_fr = sum_fr.wrapping_add(sum_gr);
        if sum_gr > MAX_BITS_PER_GRANULE { ok = false; }
    }
    if sum_fr > max_nbits_fr { ok = false; }
    if !ok {
        for gr in 0..ngr {
            for ch in 0..nch { max_nbits_ch[gr][ch] = max_bits[gr][ch]; }
        }
    }

    // Restablecer el estado antes de repetir best_scalefac_store.
    for ch in 0..nch { gfc.l3_side.scfsi[ch].fill(0); }
    for gr in 0..ngr {
        for ch in 0..nch { gfc.l3_side.tt[gr][ch].scalefac_compress = 0; }
    }
    use_nbits_fr = 0;
    for gr in 0..ngr {
        use_nbits_gr[gr] = 0;
        for ch in 0..nch {
            use_nbits_ch[gr][ch] = 0;
            if max_bits[gr][ch] > 0 {
                let mut gi = gfc.l3_side.tt[gr][ch].clone();
                let mut that = algo_t {
                    alloc: alloc[gr][ch], find, xr34orig: &xr34orig[gr][ch], gfc,
                    cod_info: &mut gi, mingain_l: mingain_l[gr][ch], mingain_s: mingain_s[gr][ch],
                };
                let original = sfwork_[gr][ch];
                let sfwork = &mut sfwork_[gr][ch];
                cutDistribution(&original, sfwork, that.cod_info.global_gain);
                let result = outOfBitsStrategy(&mut that, sfwork, &vbrsfmin_[gr][ch], max_nbits_ch[gr][ch]);
                gfc.l3_side.tt[gr][ch] = gi;
                if let Err(e) = result { return e as i32; }
            }
            use_nbits_ch[gr][ch] = reduce_bit_usage(gfc, gr as i32, ch as i32);
            debug_assert!(use_nbits_ch[gr][ch] <= max_nbits_ch[gr][ch]);
            use_nbits_gr[gr] = use_nbits_gr[gr].wrapping_add(use_nbits_ch[gr][ch]);
        }
        use_nbits_fr = use_nbits_fr.wrapping_add(use_nbits_gr[gr]);
    }
    if use_nbits_fr <= max_nbits_fr { return use_nbits_fr; }
    super::util::lame_errorf(gfc, &format!(
        "INTERNAL ERROR IN VBR NEW CODE (1313), please send bug report\nmaxbits={} usedbits={}\n",
        max_nbits_fr, use_nbits_fr
    ));
    LAME_INTERNALERROR as i32
}
