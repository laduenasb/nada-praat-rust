/*
 * MP3 quantization
 *
 *      Copyright (c) 1999-2000 Mark Taylor
 *      Copyright (c) 1999-2003 Takehiro Tominaga
 *      Copyright (c) 2000-2011 Robert Hegemann
 *      Copyright (c) 2001-2005 Gabriel Bouvigne
 *
 * This library is free software; you can redistribute it and/or
 * modify it under the terms of the GNU Library General Public
 * License as published by the Free Software Foundation; either
 * version 2 of the License, or (at your option) any later version.
 *
 * This library is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.     See the GNU
 * Library General Public License for more details.
 *
 * You should have received a copy of the GNU Library General Public
 * License along with this library; if not, write to the
 * Free Software Foundation, Inc., 59 Temple Place - Suite 330,
 * Boston, MA 02111-1307, USA.
 */
/* $Id: quantize.c,v 1.219 2017/08/02 19:48:05 robert Exp $ */
// Praat 7.0.04, external/lame/quantize.c
#![allow(non_snake_case, non_camel_case_types)]
use super::tipos::*;
#[allow(unused_imports)]
use super::tables;

pub fn ms_convert(l3_side: &mut III_side_info_t, gr: i32) {
    let [left, right] = &mut l3_side.tt[gr as usize];
    for i in 0..576 {
        let l = left.xr[i];
        let r = right.xr[i];
        left.xr[i] = (l + r) * (SQRT2 * 0.5) as FLOAT;
        right.xr[i] = (l - r) * (SQRT2 * 0.5) as FLOAT;
    }
}

pub fn init_xrpow_core_c(cod_info: &mut gr_info, xrpow: &mut [FLOAT; 576], upper: i32, sum: &mut FLOAT) {
    *sum = 0.0;
    for i in 0..=upper {
        let i = i as usize;
        let tmp = cod_info.xr[i].abs();
        *sum += tmp;
        xrpow[i] = (tmp as f64 * (tmp as f64).sqrt()).sqrt() as FLOAT;
        if xrpow[i] > cod_info.xrpow_max {
            cod_info.xrpow_max = xrpow[i];
        }
    }
}

pub fn init_xrpow_core_init(gfc: &mut lame_internal_flags) {
    gfc.init_xrpow_core = Some(init_xrpow_core_c);
}

pub fn init_xrpow(gfc: &mut lame_internal_flags, cod_info: &mut gr_info, xrpow: &mut [FLOAT; 576])
    -> Result<i32, lame_errorcodes_t>
{
    let mut sum = 0.0;
    let upper = cod_info.max_nonzero_coeff;
    cod_info.xrpow_max = 0.0;
    debug_assert!((0..=575).contains(&upper));
    xrpow.get_mut(upper as usize..).ok_or(LAME_INTERNALERROR)?.fill(0.0);
    gfc.init_xrpow_core.ok_or(LAME_INTERNALERROR)?(cod_info, xrpow, upper, &mut sum);
    if sum > 1e-20_f32 {
        let j = i32::from(gfc.sv_qnt.substep_shaping & 2 != 0);
        gfc.sv_qnt.pseudohalf[..cod_info.psymax as usize].fill(j);
        return Ok(1);
    }
    cod_info.l3_enc.fill(0);
    Ok(0)
}

// Gabriel Bouvigne, febrero/abril de 2003. Se detiene en el primer coeficiente
// que alcanza el umbral, por separado en cada ventana corta.
pub fn psfb21_analogsilence(gfc: &lame_internal_flags, cod_info: &mut gr_info)
    -> Result<(), lame_errorcodes_t>
{
    let ath = gfc.ATH.as_ref().ok_or(LAME_INTERNALERROR)?;
    let b = &gfc.scalefac_band;
    let xr = &mut cod_info.xr;
    if cod_info.block_type != SHORT_TYPE {
        'bands: for gsfb in (0..PSFB21).rev() {
            let mut ath21 = super::quantize_pvt::athAdjust(ath.adjust_factor, ath.psfb21[gsfb], ath.floor, 0.0);
            if gfc.sv_qnt.longfact[21] > 1e-12_f32 {
                ath21 *= gfc.sv_qnt.longfact[21];
            }
            for j in (b.psfb21[gsfb]..b.psfb21[gsfb + 1]).rev() {
                if xr[j as usize].abs() < ath21 {
                    xr[j as usize] = 0.0;
                } else {
                    break 'bands;
                }
            }
        }
    } else {
        for block in 0..3 {
            'bands: for gsfb in (0..PSFB12).rev() {
                let start = b.s[12] * 3 + (b.s[13] - b.s[12]) * block
                    + (b.psfb12[gsfb] - b.psfb12[0]);
                let end = start + (b.psfb12[gsfb + 1] - b.psfb12[gsfb]);
                let mut ath12 = super::quantize_pvt::athAdjust(ath.adjust_factor, ath.psfb12[gsfb], ath.floor, 0.0);
                if gfc.sv_qnt.shortfact[12] > 1e-12_f32 {
                    ath12 *= gfc.sv_qnt.shortfact[12];
                }
                for j in (start..end).rev() {
                    if xr[j as usize].abs() < ath12 {
                        xr[j as usize] = 0.0;
                    } else {
                        break 'bands;
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn init_outer_loop(gfc: &lame_internal_flags, cod_info: &mut gr_info) -> Result<(), lame_errorcodes_t> {
    let cfg = &gfc.cfg;
    let b = &gfc.scalefac_band;
    let extra = gfc.sv_qnt.sfb21_extra != 0;
    cod_info.part2_3_length = 0;
    cod_info.big_values = 0;
    cod_info.count1 = 0;
    cod_info.global_gain = 210;
    cod_info.scalefac_compress = 0;
    cod_info.table_select = [0; 3];
    cod_info.subblock_gain = [0; 4];
    cod_info.region0_count = 0;
    cod_info.region1_count = 0;
    cod_info.preflag = 0;
    cod_info.scalefac_scale = 0;
    cod_info.count1table_select = 0;
    cod_info.part2_length = 0;
    if cfg.samplerate_out <= 8000 {
        cod_info.sfb_lmax = 17;
        cod_info.sfb_smin = 9;
        cod_info.psy_lmax = 17;
    } else {
        cod_info.sfb_lmax = SBPSY_l as i32;
        cod_info.sfb_smin = SBPSY_s as i32;
        cod_info.psy_lmax = if extra { SBMAX_l } else { SBPSY_l } as i32;
    }
    cod_info.psymax = cod_info.psy_lmax;
    cod_info.sfbmax = cod_info.sfb_lmax;
    cod_info.sfbdivide = 11;
    for sfb in 0..SBMAX_l {
        cod_info.width[sfb] = b.l[sfb + 1] - b.l[sfb];
        cod_info.window[sfb] = 3;
    }
    if cod_info.block_type == SHORT_TYPE {
        cod_info.sfb_smin = 0;
        cod_info.sfb_lmax = 0;
        if cod_info.mixed_block_flag != 0 {
            cod_info.sfb_smin = 3;
            cod_info.sfb_lmax = cfg.mode_gr * 2 + 4;
        }
        let lo = cod_info.sfb_lmax;
        let first = cod_info.sfb_smin;
        if cfg.samplerate_out <= 8000 {
            cod_info.psymax = lo + 3 * (9 - first);
            cod_info.sfbmax = lo + 3 * (9 - first);
        } else {
            let last = if extra { SBMAX_s } else { SBPSY_s } as i32;
            cod_info.psymax = lo + 3 * (last - first);
            cod_info.sfbmax = lo + 3 * (SBPSY_s as i32 - first);
        }
        cod_info.sfbdivide = cod_info.sfbmax - 18;
        cod_info.psy_lmax = lo;
        // Takehiro Tominaga. Orden por banda, ventana y frecuencia.
        let mut ix = b.l[lo as usize] as usize;
        let ixwork = *cod_info.xr;
        for sfb in first as usize..SBMAX_s {
            for window in 0..3 {
                for l in b.s[sfb]..b.s[sfb + 1] {
                    *cod_info.xr.get_mut(ix).ok_or(LAME_INTERNALERROR)? =
                        *ixwork.get((3 * l + window) as usize).ok_or(LAME_INTERNALERROR)?;
                    ix += 1;
                }
            }
        }
        let mut j = lo as usize;
        for sfb in first as usize..SBMAX_s {
            cod_info.width[j..j + 3].fill(b.s[sfb + 1] - b.s[sfb]);
            cod_info.window[j..j + 3].copy_from_slice(&[0, 1, 2]);
            j += 3;
        }
    }
    cod_info.count1bits = 0;
    cod_info.sfb_partition_table = Some(&super::quantize_pvt::nr_of_sfb_block[0][0]);
    cod_info.slen = [0; 4];
    cod_info.max_nonzero_coeff = 575;
    cod_info.scalefac.fill(0);
    if !matches!(cfg.vbr, vbr_mt | vbr_mtrh | vbr_abr | vbr_off) {
        psfb21_analogsilence(gfc, cod_info)?;
    }
    Ok(())
}

#[derive(PartialEq)]
enum binsearchDirection_t { BINSEARCH_NONE, BINSEARCH_UP, BINSEARCH_DOWN }

pub fn bin_search_StepSize(gfc: &mut lame_internal_flags, cod_info: &mut gr_info,
    mut desired_rate: i32, ch: i32, xrpow: &[FLOAT]) -> i32
{
    use self::binsearchDirection_t::*;
    let ch = ch as usize;
    let mut nBits;
    let mut CurrentStep = gfc.sv_qnt.CurrentStep[ch];
    let mut flag_GoneOver = false;
    let start = gfc.sv_qnt.OldValue[ch];
    let mut Direction = BINSEARCH_NONE;
    cod_info.global_gain = start;
    desired_rate = desired_rate.wrapping_sub(cod_info.part2_length);
    debug_assert_ne!(CurrentStep, 0);
    loop {
        nBits = super::takehiro::count_bits(gfc, xrpow, cod_info, None);
        if CurrentStep == 1 || nBits == desired_rate { break; }
        let step;
        if nBits > desired_rate {
            if Direction == BINSEARCH_DOWN { flag_GoneOver = true; }
            if flag_GoneOver { CurrentStep /= 2; }
            Direction = BINSEARCH_UP;
            step = CurrentStep;
        } else {
            if Direction == BINSEARCH_UP { flag_GoneOver = true; }
            if flag_GoneOver { CurrentStep /= 2; }
            Direction = BINSEARCH_DOWN;
            step = CurrentStep.wrapping_neg();
        }
        cod_info.global_gain = cod_info.global_gain.wrapping_add(step);
        if cod_info.global_gain < 0 {
            cod_info.global_gain = 0;
            flag_GoneOver = true;
        }
        if cod_info.global_gain > 255 {
            cod_info.global_gain = 255;
            flag_GoneOver = true;
        }
    }
    debug_assert!(cod_info.global_gain >= 0);
    debug_assert!(cod_info.global_gain < 256);
    while nBits > desired_rate && cod_info.global_gain < 255 {
        cod_info.global_gain += 1;
        nBits = super::takehiro::count_bits(gfc, xrpow, cod_info, None);
    }
    gfc.sv_qnt.CurrentStep[ch] = if start - cod_info.global_gain >= 4 { 4 } else { 2 };
    gfc.sv_qnt.OldValue[ch] = cod_info.global_gain;
    cod_info.part2_3_length = nBits;
    nBits
}

pub fn floatcompare(v1: &FLOAT, v2: &FLOAT) -> i32 {
    if v1 > v2 { 1 } else if v1 < v2 { -1 } else { 0 }
}

const ZERO_NOISE: calc_noise_result = calc_noise_result {
    over_noise: 0.0, tot_noise: 0.0, max_noise: 0.0, over_count: 0, over_SSD: 0, bits: 0,
};

// Takehiro Tominaga, 2002-07-21. El índice j empieza en cero incluso al saltar bandas.
pub fn trancate_smallspectrums(gfc: &lame_internal_flags, gi: &mut gr_info,
    l3_xmin: &[FLOAT], work: &mut [FLOAT])
{
    let shaping = gfc.sv_qnt.substep_shaping;
    if (shaping & 4 == 0 && gi.block_type == SHORT_TYPE) || shaping & 0x80 != 0 { return; }
    let mut distort = [0.0; SFBMAX];
    let mut dummy = ZERO_NOISE;
    super::quantize_pvt::calc_noise(gi, l3_xmin, &mut distort, &mut dummy, None);
    for j in 0..576 {
        work[j] = if gi.l3_enc[j] != 0 { gi.xr[j].abs() } else { 0.0 };
    }
    let mut j = 0;
    let first = if gi.block_type == SHORT_TYPE { 6 } else { 8 };
    for sfb in first..gi.psymax as usize {
        let width = gi.width[sfb] as usize;
        j += width;
        if distort[sfb] >= 1.0 { continue; }
        let band = &mut work[j - width..j];
        band.sort_unstable_by(|a, b| floatcompare(a, b).cmp(&0));
        if EQ(band[width - 1] as f64, 0.0) { continue; }
        let mut allowedNoise = ((1.0 - distort[sfb] as f64) * l3_xmin[sfb] as f64) as FLOAT;
        let mut trancateThreshold = 0.0;
        let mut start = 0;
        while start < width {
            let mut nsame = 1;
            while start + nsame < width {
                if NEQ(band[start] as f64, band[start + nsame] as f64) { break; }
                nsame += 1;
            }
            let noise = band[start] * band[start] * nsame as FLOAT;
            if allowedNoise < noise {
                if start != 0 { trancateThreshold = band[start - 1]; }
                break;
            }
            allowedNoise -= noise;
            start += nsame;
        }
        if EQ(trancateThreshold as f64, 0.0) { continue; }
        for k in j - width..j {
            if gi.xr[k].abs() <= trancateThreshold { gi.l3_enc[k] = 0; }
        }
    }
    gi.part2_3_length = super::takehiro::noquant_count_bits(gfc, gi, None);
}

#[inline]
pub fn loop_break(cod_info: &gr_info) -> i32 {
    for sfb in 0..cod_info.sfbmax as usize {
        if cod_info.scalefac[sfb].wrapping_add(cod_info.subblock_gain[cod_info.window[sfb] as usize]) == 0 {
            return 0;
        }
    }
    1
}

pub fn penalties(noise: f64) -> f64 {
    FAST_LOG10(0.368 + 0.632 * noise * noise * noise)
}

pub fn get_klemm_noise(distort: &[FLOAT], gi: &gr_info) -> f64 {
    let mut klemm_noise = 1e-37;
    for sfb in 0..gi.psymax as usize {
        klemm_noise += penalties(distort[sfb] as f64);
    }
    Max(1e-20, klemm_noise)
}

#[inline]
pub fn quant_compare(quant_comp: i32, best: &calc_noise_result, calc: &mut calc_noise_result,
    gi: &gr_info, distort: &[FLOAT]) -> i32
{
    let better = match quant_comp {
        0 => calc.over_count < best.over_count
            || (calc.over_count == best.over_count && calc.over_noise < best.over_noise)
            || (calc.over_count == best.over_count && EQ(calc.over_noise as f64, best.over_noise as f64)
                && calc.tot_noise < best.tot_noise),
        8 | 1 => {
            if quant_comp == 8 { calc.max_noise = get_klemm_noise(distort, gi) as FLOAT; }
            calc.max_noise < best.max_noise
        }
        2 => calc.tot_noise < best.tot_noise,
        3 => calc.tot_noise < best.tot_noise && calc.max_noise < best.max_noise,
        4 => {
            let c = calc.max_noise as f64;
            let b = best.max_noise as f64;
            (c <= 0.0 && b > 0.2)
                || (c <= 0.0 && b < 0.0 && b > c - 0.2 && calc.tot_noise < best.tot_noise)
                || (c <= 0.0 && b > 0.0 && b > c - 0.2 && calc.tot_noise < best.tot_noise + best.over_noise)
                || (c > 0.0 && b > -0.05 && b > c - 0.1
                    && calc.tot_noise + calc.over_noise < best.tot_noise + best.over_noise)
                || (c > 0.0 && b > -0.1 && b > c - 0.15
                    && calc.tot_noise + calc.over_noise + calc.over_noise
                        < best.tot_noise + best.over_noise + best.over_noise)
        }
        5 => calc.over_noise < best.over_noise
            || (EQ(calc.over_noise as f64, best.over_noise as f64) && calc.tot_noise < best.tot_noise),
        6 => calc.over_noise < best.over_noise
            || (EQ(calc.over_noise as f64, best.over_noise as f64)
                && (calc.max_noise < best.max_noise
                    || (EQ(calc.max_noise as f64, best.max_noise as f64) && calc.tot_noise <= best.tot_noise))),
        7 => calc.over_count < best.over_count || calc.over_noise < best.over_noise,
        _ => {
            if best.over_count > 0 {
                if calc.over_SSD == best.over_SSD { calc.bits < best.bits }
                else { calc.over_SSD <= best.over_SSD }
            } else {
                calc.max_noise < 0.0 && calc.max_noise * 10.0 + calc.bits as FLOAT
                    <= best.max_noise * 10.0 + best.bits as FLOAT
            }
        }
    };
    i32::from(better && (best.over_count != 0 || calc.bits < best.bits))
}

fn amplify(cod_info: &mut gr_info, xrpow: &mut [FLOAT], j: usize, width: usize, amp: FLOAT) {
    for x in &mut xrpow[j - width..j] {
        *x *= amp;
        if *x > cod_info.xrpow_max { cod_info.xrpow_max = *x; }
    }
}

pub fn amp_scalefac_bands(gfc: &mut lame_internal_flags, cod_info: &mut gr_info,
    distort: &[FLOAT], xrpow: &mut [FLOAT], bRefine: i32)
{
    let cfg = &gfc.cfg;
    let ifqstep34 = if cod_info.scalefac_scale == 0 {
        1.29683955465100964055_f64 as FLOAT
    } else {
        1.68179283050742922612_f64 as FLOAT
    };
    let mut trigger = 0.0;
    for sfb in 0..cod_info.sfbmax as usize {
        if trigger < distort[sfb] { trigger = distort[sfb]; }
    }
    let mut noise_shaping_amp = cfg.noise_shaping_amp;
    if noise_shaping_amp == 3 { noise_shaping_amp = if bRefine == 1 { 2 } else { 1 }; }
    match noise_shaping_amp {
        2 => {}
        1 if trigger > 1.0 => trigger = (trigger as f64).powf(0.5) as FLOAT,
        _ if trigger > 1.0 => trigger = 1.0,
        _ => trigger = (trigger as f64 * 0.95) as FLOAT,
    }
    let mut j = 0;
    for sfb in 0..cod_info.sfbmax as usize {
        let width = cod_info.width[sfb] as usize;
        j += width;
        if distort[sfb] < trigger { continue; }
        if gfc.sv_qnt.substep_shaping & 2 != 0 {
            let half = &mut gfc.sv_qnt.pseudohalf[sfb];
            *half = i32::from(*half == 0);
            if *half == 0 && cfg.noise_shaping_amp == 2 { return; }
        }
        cod_info.scalefac[sfb] = cod_info.scalefac[sfb].wrapping_add(1);
        amplify(cod_info, xrpow, j, width, ifqstep34);
        if cfg.noise_shaping_amp == 2 { return; }
    }
}

pub fn inc_scalefac_scale(cod_info: &mut gr_info, xrpow: &mut [FLOAT]) {
    let ifqstep34 = 1.29683955465100964055_f64 as FLOAT;
    let mut j = 0;
    for sfb in 0..cod_info.sfbmax as usize {
        let width = cod_info.width[sfb] as usize;
        let mut s = cod_info.scalefac[sfb];
        if cod_info.preflag != 0 { s = s.wrapping_add(super::quantize_pvt::pretab[sfb]); }
        j += width;
        if s & 1 != 0 {
            s = s.wrapping_add(1);
            amplify(cod_info, xrpow, j, width, ifqstep34);
        }
        cod_info.scalefac[sfb] = s >> 1;
    }
    cod_info.preflag = 0;
    cod_info.scalefac_scale = 1;
}

pub fn inc_subblock_gain(gfc: &lame_internal_flags, cod_info: &mut gr_info, xrpow: &mut [FLOAT]) -> i32 {
    let lo = cod_info.sfb_lmax as usize;
    for sfb in 0..lo {
        if cod_info.scalefac[sfb] >= 16 { return 1; }
    }
    for window in 0..3 {
        let (mut s1, mut s2) = (0, 0);
        let mut sfb = lo + window;
        while (sfb as i32) < cod_info.sfbdivide {
            s1 = Max(s1, cod_info.scalefac[sfb]);
            sfb += 3;
        }
        while sfb < cod_info.sfbmax as usize {
            s2 = Max(s2, cod_info.scalefac[sfb]);
            sfb += 3;
        }
        if s1 < 16 && s2 < 8 { continue; }
        if cod_info.subblock_gain[window] >= 7 { return 1; }
        cod_info.subblock_gain[window] += 1;
        let mut j = gfc.scalefac_band.l[lo] as usize;
        sfb = lo + window;
        while sfb < cod_info.sfbmax as usize {
            let width = cod_info.width[sfb] as usize;
            let mut s = cod_info.scalefac[sfb];
            debug_assert!(s >= 0);
            s -= 4 >> cod_info.scalefac_scale;
            if s >= 0 {
                cod_info.scalefac[sfb] = s;
                j += width * 3;
            } else {
                cod_info.scalefac[sfb] = 0;
                let gain = 210i32.wrapping_add(s.wrapping_shl((cod_info.scalefac_scale + 1) as u32));
                debug_assert!((0..Q_MAX as i32).contains(&gain));
                let Some(amp) = IPOW20(&super::quantize_pvt::ipow20, gain) else { return 1; };
                j += width * (window + 1);
                amplify(cod_info, xrpow, j, width, amp);
                j += width * (3 - window - 1);
            }
            sfb += 3;
        }
        // La ganancia también afecta a sfb12, aunque carezca de factor de escala.
        let Some(amp) = IPOW20(&super::quantize_pvt::ipow20, 202) else { return 1; };
        let width = cod_info.width[sfb] as usize;
        j += width * (window + 1);
        amplify(cod_info, xrpow, j, width, amp);
    }
    0
}

#[inline]
pub fn balance_noise(gfc: &mut lame_internal_flags, cod_info: &mut gr_info,
    distort: &[FLOAT], xrpow: &mut [FLOAT], bRefine: i32) -> i32
{
    amp_scalefac_bands(gfc, cod_info, distort, xrpow, bRefine);
    if loop_break(cod_info) != 0 { return 0; }
    let mut status = super::takehiro::scale_bitcount(gfc, cod_info);
    if status == 0 { return 1; }
    if gfc.cfg.noise_shaping > 1 {
        gfc.sv_qnt.pseudohalf.fill(0);
        if cod_info.scalefac_scale == 0 {
            inc_scalefac_scale(cod_info, xrpow);
            status = 0;
        } else if cod_info.block_type == SHORT_TYPE && gfc.cfg.subblock_gain > 0 {
            status = i32::from(inc_subblock_gain(gfc, cod_info, xrpow) != 0 || loop_break(cod_info) != 0);
        }
    }
    if status == 0 { status = super::takehiro::scale_bitcount(gfc, cod_info); }
    i32::from(status == 0)
}

pub fn outer_loop(gfc: &mut lame_internal_flags, cod_info: &mut gr_info, l3_xmin: &[FLOAT],
    xrpow: &mut [FLOAT; 576], ch: i32, targ_bits: i32) -> i32
{
    let cfg = gfc.cfg;
    let mut best_part2_3_length = 9999999;
    let mut bRefine = 0;
    let mut best_ggain_pass1 = 0;
    bin_search_StepSize(gfc, cod_info, targ_bits, ch, xrpow);
    if cfg.noise_shaping == 0 { return 100; }
    let mut prev_noise = calc_noise_data {
        global_gain: 0, sfb_count1: 0, step: [0; 39], noise: [0.0; 39], noise_log: [0.0; 39],
    };
    let mut distort = [0.0; SFBMAX];
    let mut best_noise_info = ZERO_NOISE;
    super::quantize_pvt::calc_noise(cod_info, l3_xmin, &mut distort, &mut best_noise_info, Some(&mut prev_noise));
    best_noise_info.bits = cod_info.part2_3_length;
    let mut w = cod_info.clone();
    let mut age = 0;
    let mut save_xrpow = *xrpow;
    loop {
        loop {
            let search_limit = if gfc.sv_qnt.substep_shaping & 2 != 0 { 20 } else { 3 };
            if gfc.sv_qnt.sfb21_extra != 0 {
                let n = w.sfbmax as usize;
                if distort[n] > 1.0 { break; }
                if w.block_type == SHORT_TYPE && (distort[n + 1] > 1.0 || distort[n + 2] > 1.0) {
                    break;
                }
            }
            if balance_noise(gfc, &mut w, &distort, xrpow, bRefine) == 0 { break; }
            let maxggain = if w.scalefac_scale != 0 { 254 } else { 255 };
            let huff_bits = targ_bits.wrapping_sub(w.part2_length);
            if huff_bits <= 0 { break; }
            loop {
                w.part2_3_length = super::takehiro::count_bits(gfc, xrpow, &mut w, Some(&mut prev_noise));
                if w.part2_3_length <= huff_bits || w.global_gain > maxggain { break; }
                w.global_gain += 1;
            }
            if w.global_gain > maxggain { break; }
            if best_noise_info.over_count == 0 {
                loop {
                    w.part2_3_length = super::takehiro::count_bits(gfc, xrpow, &mut w, Some(&mut prev_noise));
                    if w.part2_3_length <= best_part2_3_length || w.global_gain > maxggain { break; }
                    w.global_gain += 1;
                }
                if w.global_gain > maxggain { break; }
            }
            let mut noise_info = ZERO_NOISE;
            super::quantize_pvt::calc_noise(&w, l3_xmin, &mut distort, &mut noise_info, Some(&mut prev_noise));
            noise_info.bits = w.part2_3_length;
            let comp = if cod_info.block_type != SHORT_TYPE { cfg.quant_comp } else { cfg.quant_comp_short };
            if quant_compare(comp, &best_noise_info, &mut noise_info, &w, &distort) != 0 {
                best_part2_3_length = cod_info.part2_3_length;
                best_noise_info = noise_info;
                cod_info.clone_from(&w);
                age = 0;
                save_xrpow = *xrpow;
            } else if cfg.full_outer_loop == 0 {
                age += 1;
                if age > search_limit && best_noise_info.over_count == 0 { break; }
                if cfg.noise_shaping_amp == 3 && bRefine != 0 && age > 30 { break; }
                if cfg.noise_shaping_amp == 3 && bRefine != 0 && w.global_gain - best_ggain_pass1 > 15 { break; }
            }
            if w.global_gain + w.scalefac_scale >= 255 { break; }
        }
        if cfg.noise_shaping_amp != 3 || bRefine != 0 { break; }
        w.clone_from(cod_info);
        *xrpow = save_xrpow;
        age = 0;
        best_ggain_pass1 = w.global_gain;
        bRefine = 1;
    }
    debug_assert!(cod_info.global_gain + cod_info.scalefac_scale <= 255);
    if matches!(cfg.vbr, vbr_rh | vbr_mtrh | vbr_mt) {
        *xrpow = save_xrpow;
    } else if gfc.sv_qnt.substep_shaping & 1 != 0 {
        trancate_smallspectrums(gfc, cod_info, l3_xmin, xrpow);
    }
    best_noise_info.over_count
}

pub fn iteration_finish_one(gfc: &mut lame_internal_flags, gr: i32, ch: i32) {
    let mut side = gfc.l3_side.clone();
    super::takehiro::best_scalefac_store(gfc, gr, ch, &mut side);
    let cod_info = &mut side.tt[gr as usize][ch as usize];
    if gfc.cfg.use_best_huffman == 1 {
        super::takehiro::best_huffman_divide(gfc, cod_info);
    }
    super::reservoir::ResvAdjust(gfc, cod_info);
    gfc.l3_side = side;
}

pub fn VBR_encode_granule(gfc: &mut lame_internal_flags, cod_info: &mut gr_info,
    l3_xmin: &[FLOAT], xrpow: &mut [FLOAT; 576], ch: i32, mut min_bits: i32, mut max_bits: i32)
{
    let Max_bits = max_bits;
    let mut this_bits = max_bits.wrapping_add(min_bits) / 2;
    let mut found = 0;
    let sfb21_extra = gfc.sv_qnt.sfb21_extra;
    debug_assert!(Max_bits <= MAX_BITS_PER_CHANNEL);
    let mut bst_cod_info = cod_info.clone();
    bst_cod_info.l3_enc.fill(0);
    let mut bst_xrpow = [0.0; 576];
    loop {
        debug_assert!(this_bits >= min_bits);
        debug_assert!(this_bits <= max_bits);
        debug_assert!(min_bits <= max_bits);
        gfc.sv_qnt.sfb21_extra = if this_bits > Max_bits - 42 { 0 } else { sfb21_extra };
        let over = outer_loop(gfc, cod_info, l3_xmin, xrpow, ch, this_bits);
        if over <= 0 {
            found = 1;
            let real_bits = cod_info.part2_3_length;
            bst_cod_info.clone_from(cod_info);
            bst_xrpow = *xrpow;
            max_bits = real_bits - 32;
        } else {
            min_bits = this_bits + 32;
            if found != 0 {
                found = 2;
                cod_info.clone_from(&bst_cod_info);
                *xrpow = bst_xrpow;
            }
        }
        let dbits = max_bits.wrapping_sub(min_bits);
        this_bits = max_bits.wrapping_add(min_bits) / 2;
        if dbits <= 12 { break; }
    }
    gfc.sv_qnt.sfb21_extra = sfb21_extra;
    if found == 2 { *cod_info.l3_enc = *bst_cod_info.l3_enc; }
    debug_assert!(cod_info.part2_3_length <= Max_bits);
}

pub fn get_framebits(gfc: &mut lame_internal_flags, frameBits: &mut [i32]) {
    gfc.ov_enc.bitrate_index = gfc.cfg.vbr_min_bitrate_index;
    let _ = super::bitstream::getframebits(gfc);
    gfc.ov_enc.bitrate_index = 1;
    let mut bitsPerFrame = super::bitstream::getframebits(gfc);
    for i in 1..=gfc.cfg.vbr_max_bitrate_index {
        gfc.ov_enc.bitrate_index = i;
        frameBits[i as usize] = super::reservoir::ResvFrameBegin(gfc, &mut bitsPerFrame);
    }
}

pub fn VBR_old_prepare(gfc: &mut lame_internal_flags, pe: &[[FLOAT; 2]; 2],
    ms_ener_ratio: &[FLOAT; 2], ratio: &[[III_psy_ratio; 2]; 2],
    l3_xmin: &mut [[[FLOAT; SFBMAX]; 2]; 2], frameBits: &mut [i32],
    min_bits: &mut [[i32; 2]; 2], max_bits: &mut [[i32; 2]; 2], bands: &mut [[i32; 2]; 2])
    -> Result<i32, lame_errorcodes_t>
{
    let cfg = gfc.cfg;
    let mut analog_silence = 1;
    let mut bits = 0i32;
    gfc.ov_enc.bitrate_index = cfg.vbr_max_bitrate_index;
    let mut avg = 0;
    avg = super::reservoir::ResvFrameBegin(gfc, &mut avg) / cfg.mode_gr;
    get_framebits(gfc, frameBits);
    for gr in 0..cfg.mode_gr as usize {
        let mxb = super::quantize_pvt::on_pe(gfc, pe, &mut max_bits[gr], avg, gr as i32, 0);
        if gfc.ov_enc.mode_ext == MPG_MD_MS_LR as i32 {
            ms_convert(&mut gfc.l3_side, gr as i32);
            super::quantize_pvt::reduce_side(&mut max_bits[gr], ms_ener_ratio[gr], avg, mxb)?;
        }
        for ch in 0..cfg.channels_out as usize {
            let mut gi = gfc.l3_side.tt[gr][ch].clone();
            let denom = 1.0 + (3.5 - pe[gr][ch] as f64 / 300.0).exp();
            let masking_lower_db = if gi.block_type != SHORT_TYPE {
                let adjust = (1.28 / denom - 0.05) as FLOAT;
                gfc.sv_qnt.mask_adjust - adjust
            } else {
                let adjust = (2.56 / denom - 0.14) as FLOAT;
                gfc.sv_qnt.mask_adjust_short - adjust
            };
            gfc.sv_qnt.masking_lower = 10.0_f64.powf(masking_lower_db as f64 * 0.1) as FLOAT;
            init_outer_loop(gfc, &mut gi)?;
            bands[gr][ch] = super::quantize_pvt::calc_xmin(gfc, &ratio[gr][ch], &mut gi, &mut l3_xmin[gr][ch]);
            gfc.l3_side.tt[gr][ch] = gi;
            if bands[gr][ch] != 0 { analog_silence = 0; }
            min_bits[gr][ch] = 126;
            bits = bits.wrapping_add(max_bits[gr][ch]);
        }
    }
    let limit = frameBits[cfg.vbr_max_bitrate_index as usize];
    for gr in 0..cfg.mode_gr as usize {
        for ch in 0..cfg.channels_out as usize {
            if bits > limit && bits > 0 {
                max_bits[gr][ch] = max_bits[gr][ch].wrapping_mul(limit) / bits;
            }
            if min_bits[gr][ch] > max_bits[gr][ch] { min_bits[gr][ch] = max_bits[gr][ch]; }
        }
    }
    Ok(analog_silence)
}

pub fn bitpressure_strategy(gfc: &lame_internal_flags, l3_xmin: &mut [[[FLOAT; SFBMAX]; 2]; 2],
    min_bits: &[[i32; 2]; 2], max_bits: &mut [[i32; 2]; 2])
{
    for gr in 0..gfc.cfg.mode_gr as usize {
        for ch in 0..gfc.cfg.channels_out as usize {
            let gi = &gfc.l3_side.tt[gr][ch];
            let pxmin = &mut l3_xmin[gr][ch];
            let mut j = 0;
            for sfb in 0..gi.psy_lmax {
                let factor = 1.0 + 0.029 * sfb as f64 * sfb as f64 / SBMAX_l as f64 / SBMAX_l as f64;
                pxmin[j] = (pxmin[j] as f64 * factor) as FLOAT;
                j += 1;
            }
            if gi.block_type == SHORT_TYPE {
                for sfb in gi.sfb_smin as usize..SBMAX_s {
                    let factor = 1.0 + 0.029 * sfb as f64 * sfb as f64 / SBMAX_s as f64 / SBMAX_s as f64;
                    for _ in 0..3 {
                        pxmin[j] = (pxmin[j] as f64 * factor) as FLOAT;
                        j += 1;
                    }
                }
            }
            max_bits[gr][ch] = Max(min_bits[gr][ch] as f64, 0.9 * max_bits[gr][ch] as f64) as i32;
        }
    }
}

pub fn VBR_old_iteration_loop(gfc: &mut lame_internal_flags, pe: &[[FLOAT; 2]; 2],
    ms_ener_ratio: &[FLOAT; 2], ratio: &[[III_psy_ratio; 2]; 2]) -> Result<(), lame_errorcodes_t>
{
    let cfg = gfc.cfg;
    let mut l3_xmin = [[[0.0; SFBMAX]; 2]; 2];
    let mut xrpow = [0.0; 576];
    let mut bands = [[0; 2]; 2];
    let mut frameBits = [0; 15];
    let mut min_bits = [[0; 2]; 2];
    let mut max_bits = [[0; 2]; 2];
    let mut mean_bits = 0;
    let analog_silence = VBR_old_prepare(gfc, pe, ms_ener_ratio, ratio, &mut l3_xmin,
        &mut frameBits, &mut min_bits, &mut max_bits, &mut bands)?;
    loop {
        let mut used_bits = 0i32;
        for gr in 0..cfg.mode_gr as usize {
            for ch in 0..cfg.channels_out as usize {
                let mut gi = gfc.l3_side.tt[gr][ch].clone();
                if init_xrpow(gfc, &mut gi, &mut xrpow)? != 0 && max_bits[gr][ch] != 0 {
                    VBR_encode_granule(gfc, &mut gi, &l3_xmin[gr][ch], &mut xrpow,
                        ch as i32, min_bits[gr][ch], max_bits[gr][ch]);
                    if gfc.sv_qnt.substep_shaping & 1 != 0 {
                        trancate_smallspectrums(gfc, &mut gi, &l3_xmin[gr][ch], &mut xrpow);
                    }
                    used_bits = used_bits.wrapping_add(gi.part2_3_length.wrapping_add(gi.part2_length));
                }
                gfc.l3_side.tt[gr][ch] = gi;
            }
        }
        gfc.ov_enc.bitrate_index = if analog_silence != 0 && cfg.enforce_min_bitrate == 0 {
            1
        } else { cfg.vbr_min_bitrate_index };
        while gfc.ov_enc.bitrate_index < cfg.vbr_max_bitrate_index {
            if used_bits <= frameBits[gfc.ov_enc.bitrate_index as usize] { break; }
            gfc.ov_enc.bitrate_index += 1;
        }
        let bits = super::reservoir::ResvFrameBegin(gfc, &mut mean_bits);
        if used_bits <= bits { break; }
        bitpressure_strategy(gfc, &mut l3_xmin, &min_bits, &mut max_bits);
    }
    for gr in 0..cfg.mode_gr {
        for ch in 0..cfg.channels_out {
            iteration_finish_one(gfc, gr, ch);
        }
    }
    super::reservoir::ResvFrameEnd(gfc, mean_bits);
    Ok(())
}

pub fn VBR_new_prepare(gfc: &mut lame_internal_flags, pe: &[[FLOAT; 2]; 2],
    ratio: &[[III_psy_ratio; 2]; 2], l3_xmin: &mut [[[FLOAT; SFBMAX]; 2]; 2],
    frameBits: &mut [i32], max_bits: &mut [[i32; 2]; 2], max_resv: &mut i32)
    -> Result<i32, lame_errorcodes_t>
{
    let cfg = gfc.cfg;
    let mut analog_silence = 1;
    let mut avg = 0;
    let mut bits = 0i32;
    let maximum_framebits;
    if cfg.free_format == 0 {
        gfc.ov_enc.bitrate_index = cfg.vbr_max_bitrate_index;
        super::reservoir::ResvFrameBegin(gfc, &mut avg);
        *max_resv = gfc.sv_enc.ResvMax;
        get_framebits(gfc, frameBits);
        maximum_framebits = frameBits[cfg.vbr_max_bitrate_index as usize];
    } else {
        gfc.ov_enc.bitrate_index = 0;
        maximum_framebits = super::reservoir::ResvFrameBegin(gfc, &mut avg);
        frameBits[0] = maximum_framebits;
        *max_resv = gfc.sv_enc.ResvMax;
    }
    for gr in 0..cfg.mode_gr as usize {
        super::quantize_pvt::on_pe(gfc, pe, &mut max_bits[gr], avg, gr as i32, 0);
        if gfc.ov_enc.mode_ext == MPG_MD_MS_LR as i32 {
            ms_convert(&mut gfc.l3_side, gr as i32);
        }
        for ch in 0..cfg.channels_out as usize {
            let mut gi = gfc.l3_side.tt[gr][ch].clone();
            gfc.sv_qnt.masking_lower = 10.0_f64.powf(gfc.sv_qnt.mask_adjust as f64 * 0.1) as FLOAT;
            init_outer_loop(gfc, &mut gi)?;
            if super::quantize_pvt::calc_xmin(gfc, &ratio[gr][ch], &mut gi, &mut l3_xmin[gr][ch]) != 0 {
                analog_silence = 0;
            }
            gfc.l3_side.tt[gr][ch] = gi;
            bits = bits.wrapping_add(max_bits[gr][ch]);
        }
    }
    for gr in 0..cfg.mode_gr as usize {
        for ch in 0..cfg.channels_out as usize {
            if bits > maximum_framebits && bits > 0 {
                max_bits[gr][ch] = max_bits[gr][ch].wrapping_mul(maximum_framebits) / bits;
            }
        }
    }
    if analog_silence != 0 { *max_resv = 0; }
    Ok(analog_silence)
}

pub fn VBR_new_iteration_loop(gfc: &mut lame_internal_flags, pe: &[[FLOAT; 2]; 2],
    ms_ener_ratio: &[FLOAT; 2], ratio: &[[III_psy_ratio; 2]; 2]) -> Result<(), lame_errorcodes_t>
{
    let cfg = gfc.cfg;
    let _ = ms_ener_ratio;
    let mut l3_xmin = [[[0.0; SFBMAX]; 2]; 2];
    let mut xrpow = [[[0.0; 576]; 2]; 2];
    let mut frameBits = [0; 15];
    let mut max_bits = [[0; 2]; 2];
    let mut pad = 0;
    let analog_silence = VBR_new_prepare(gfc, pe, ratio, &mut l3_xmin, &mut frameBits, &mut max_bits, &mut pad)?;
    for gr in 0..cfg.mode_gr as usize {
        for ch in 0..cfg.channels_out as usize {
            let mut gi = gfc.l3_side.tt[gr][ch].clone();
            if init_xrpow(gfc, &mut gi, &mut xrpow[gr][ch])? == 0 {
                max_bits[gr][ch] = 0;
            }
            gfc.l3_side.tt[gr][ch] = gi;
        }
    }
    let used_bits = super::vbrquantize::VBR_encode_frame(gfc, &xrpow, &l3_xmin, &max_bits);
    if cfg.free_format == 0 {
        let mut i = if analog_silence != 0 && cfg.enforce_min_bitrate == 0 {
            1
        } else { cfg.vbr_min_bitrate_index };
        while i < cfg.vbr_max_bitrate_index {
            if used_bits <= frameBits[i as usize] { break; }
            i += 1;
        }
        if i > cfg.vbr_max_bitrate_index { i = cfg.vbr_max_bitrate_index; }
        if pad > 0 {
            let mut j = cfg.vbr_max_bitrate_index;
            while j > i {
                let unused = frameBits[j as usize].wrapping_sub(used_bits);
                if unused <= pad { break; }
                j -= 1;
            }
            gfc.ov_enc.bitrate_index = j;
        } else {
            gfc.ov_enc.bitrate_index = i;
        }
    } else {
        gfc.ov_enc.bitrate_index = 0;
    }
    if used_bits <= frameBits[gfc.ov_enc.bitrate_index as usize] {
        let mut mean_bits = 0;
        let fullframebits = super::reservoir::ResvFrameBegin(gfc, &mut mean_bits);
        debug_assert!(used_bits <= fullframebits);
        for gr in 0..cfg.mode_gr as usize {
            for ch in 0..cfg.channels_out as usize {
                let gi = gfc.l3_side.tt[gr][ch].clone();
                super::reservoir::ResvAdjust(gfc, &gi);
            }
        }
        super::reservoir::ResvFrameEnd(gfc, mean_bits);
        Ok(())
    } else {
        super::util::lame_errorf(gfc, "INTERNAL ERROR IN VBR NEW CODE, please send bug report\n");
        Err(LAME_INTERNALERROR)
    }
}

pub fn calc_target_bits(gfc: &mut lame_internal_flags, pe: &[[FLOAT; 2]; 2],
    ms_ener_ratio: &[FLOAT; 2], targ_bits: &mut [[i32; 2]; 2],
    analog_silence_bits: &mut i32, max_frame_bits: &mut i32) -> Result<(), lame_errorcodes_t>
{
    let cfg = gfc.cfg;
    let framesize = 576i32.wrapping_mul(cfg.mode_gr);
    let mut mean_bits = 0;
    gfc.ov_enc.bitrate_index = cfg.vbr_max_bitrate_index;
    *max_frame_bits = super::reservoir::ResvFrameBegin(gfc, &mut mean_bits);
    gfc.ov_enc.bitrate_index = 1;
    mean_bits = super::bitstream::getframebits(gfc).wrapping_sub(cfg.sideinfo_len.wrapping_mul(8));
    let divisor = cfg.mode_gr.wrapping_mul(cfg.channels_out);
    *analog_silence_bits = mean_bits.checked_div(divisor).ok_or(LAME_INTERNALERROR)?;
    mean_bits = cfg.vbr_avg_bitrate_kbps.wrapping_mul(framesize).wrapping_mul(1000);
    if gfc.sv_qnt.substep_shaping & 1 != 0 { mean_bits = (mean_bits as f64 * 1.09) as i32; }
    mean_bits = mean_bits.checked_div(cfg.samplerate_out).ok_or(LAME_INTERNALERROR)?;
    mean_bits = mean_bits.wrapping_sub(cfg.sideinfo_len.wrapping_mul(8));
    mean_bits = mean_bits.checked_div(divisor).ok_or(LAME_INTERNALERROR)?;
    let mut res_factor = (0.93 + 0.07 * (11.0 - cfg.compression_ratio as f64) / (11.0 - 5.5)) as FLOAT;
    if (res_factor as f64) < 0.90 { res_factor = 0.90; }
    if res_factor > 1.0 { res_factor = 1.0; }
    for gr in 0..cfg.mode_gr as usize {
        let mut sum = 0i32;
        for ch in 0..cfg.channels_out as usize {
            let target = &mut targ_bits[gr][ch];
            *target = (res_factor * mean_bits as FLOAT) as i32;
            if pe[gr][ch] > 700.0 {
                let mut add_bits = ((pe[gr][ch] - 700.0) as f64 / 1.4) as i32;
                let gi = &gfc.l3_side.tt[gr][ch];
                *target = (res_factor * mean_bits as FLOAT) as i32;
                if gi.block_type == SHORT_TYPE && add_bits < mean_bits / 2 {
                    add_bits = mean_bits / 2;
                }
                if add_bits > mean_bits.wrapping_mul(3) / 2 {
                    add_bits = mean_bits.wrapping_mul(3) / 2;
                } else if add_bits < 0 {
                    add_bits = 0;
                }
                *target = target.wrapping_add(add_bits);
            }
            if *target > MAX_BITS_PER_CHANNEL { *target = MAX_BITS_PER_CHANNEL; }
            sum = sum.wrapping_add(*target);
        }
        if sum > MAX_BITS_PER_GRANULE {
            for ch in 0..cfg.channels_out as usize {
                targ_bits[gr][ch] = targ_bits[gr][ch].wrapping_mul(MAX_BITS_PER_GRANULE) / sum;
            }
        }
    }
    if gfc.ov_enc.mode_ext == MPG_MD_MS_LR as i32 {
        for gr in 0..cfg.mode_gr as usize {
            super::quantize_pvt::reduce_side(&mut targ_bits[gr], ms_ener_ratio[gr],
                mean_bits.wrapping_mul(cfg.channels_out), MAX_BITS_PER_GRANULE)?;
        }
    }
    let mut totbits = 0i32;
    for gr in 0..cfg.mode_gr as usize {
        for ch in 0..cfg.channels_out as usize {
            if targ_bits[gr][ch] > MAX_BITS_PER_CHANNEL { targ_bits[gr][ch] = MAX_BITS_PER_CHANNEL; }
            totbits = totbits.wrapping_add(targ_bits[gr][ch]);
        }
    }
    if totbits > *max_frame_bits && totbits > 0 {
        for gr in 0..cfg.mode_gr as usize {
            for ch in 0..cfg.channels_out as usize {
                targ_bits[gr][ch] = targ_bits[gr][ch].wrapping_mul(*max_frame_bits) / totbits;
            }
        }
    }
    Ok(())
}

pub fn ABR_iteration_loop(gfc: &mut lame_internal_flags, pe: &[[FLOAT; 2]; 2],
    ms_ener_ratio: &[FLOAT; 2], ratio: &[[III_psy_ratio; 2]; 2]) -> Result<(), lame_errorcodes_t>
{
    let cfg = gfc.cfg;
    let mut l3_xmin = [0.0; SFBMAX];
    let mut xrpow = [0.0; 576];
    let mut targ_bits = [[0; 2]; 2];
    let mut mean_bits = 0;
    let mut max_frame_bits = 0;
    let mut analog_silence_bits = 0;
    calc_target_bits(gfc, pe, ms_ener_ratio, &mut targ_bits, &mut analog_silence_bits, &mut max_frame_bits)?;
    for gr in 0..cfg.mode_gr as usize {
        if gfc.ov_enc.mode_ext == MPG_MD_MS_LR as i32 {
            ms_convert(&mut gfc.l3_side, gr as i32);
        }
        for ch in 0..cfg.channels_out as usize {
            let mut gi = gfc.l3_side.tt[gr][ch].clone();
            let adjust = 0.0_f32;
            let masking_lower_db = if gi.block_type != SHORT_TYPE {
                gfc.sv_qnt.mask_adjust - adjust
            } else { gfc.sv_qnt.mask_adjust_short - adjust };
            gfc.sv_qnt.masking_lower = 10.0_f64.powf(masking_lower_db as f64 * 0.1) as FLOAT;
            init_outer_loop(gfc, &mut gi)?;
            if init_xrpow(gfc, &mut gi, &mut xrpow)? != 0 {
                let ath_over = super::quantize_pvt::calc_xmin(gfc, &ratio[gr][ch], &mut gi, &mut l3_xmin);
                if ath_over == 0 { targ_bits[gr][ch] = analog_silence_bits; }
                outer_loop(gfc, &mut gi, &l3_xmin, &mut xrpow, ch as i32, targ_bits[gr][ch]);
            }
            gfc.l3_side.tt[gr][ch] = gi;
            iteration_finish_one(gfc, gr as i32, ch as i32);
        }
    }
    gfc.ov_enc.bitrate_index = cfg.vbr_min_bitrate_index;
    while gfc.ov_enc.bitrate_index <= cfg.vbr_max_bitrate_index {
        if super::reservoir::ResvFrameBegin(gfc, &mut mean_bits) >= 0 { break; }
        gfc.ov_enc.bitrate_index += 1;
    }
    debug_assert!(gfc.ov_enc.bitrate_index <= cfg.vbr_max_bitrate_index);
    super::reservoir::ResvFrameEnd(gfc, mean_bits);
    Ok(())
}

pub fn CBR_iteration_loop(gfc: &mut lame_internal_flags, pe: &[[FLOAT; 2]; 2],
    ms_ener_ratio: &[FLOAT; 2], ratio: &[[III_psy_ratio; 2]; 2]) -> Result<(), lame_errorcodes_t>
{
    let cfg = gfc.cfg;
    let mut l3_xmin = [0.0; SFBMAX];
    let mut xrpow = [0.0; 576];
    let mut targ_bits = [0; 2];
    let mut mean_bits = 0;
    super::reservoir::ResvFrameBegin(gfc, &mut mean_bits);
    for gr in 0..cfg.mode_gr as usize {
        let max_bits = super::quantize_pvt::on_pe(gfc, pe, &mut targ_bits, mean_bits, gr as i32, gr as i32);
        if gfc.ov_enc.mode_ext == MPG_MD_MS_LR as i32 {
            ms_convert(&mut gfc.l3_side, gr as i32);
            super::quantize_pvt::reduce_side(&mut targ_bits, ms_ener_ratio[gr], mean_bits, max_bits)?;
        }
        for ch in 0..cfg.channels_out as usize {
            let mut gi = gfc.l3_side.tt[gr][ch].clone();
            let adjust = 0.0_f32;
            let masking_lower_db = if gi.block_type != SHORT_TYPE {
                gfc.sv_qnt.mask_adjust - adjust
            } else { gfc.sv_qnt.mask_adjust_short - adjust };
            gfc.sv_qnt.masking_lower = 10.0_f64.powf(masking_lower_db as f64 * 0.1) as FLOAT;
            init_outer_loop(gfc, &mut gi)?;
            if init_xrpow(gfc, &mut gi, &mut xrpow)? != 0 {
                super::quantize_pvt::calc_xmin(gfc, &ratio[gr][ch], &mut gi, &mut l3_xmin);
                outer_loop(gfc, &mut gi, &l3_xmin, &mut xrpow, ch as i32, targ_bits[ch]);
            }
            gfc.l3_side.tt[gr][ch] = gi;
            iteration_finish_one(gfc, gr as i32, ch as i32);
            let gi = &gfc.l3_side.tt[gr][ch];
            debug_assert!(gi.part2_3_length <= MAX_BITS_PER_CHANNEL);
            debug_assert!(gi.part2_3_length <= targ_bits[ch]);
        }
    }
    super::reservoir::ResvFrameEnd(gfc, mean_bits);
    Ok(())
}
