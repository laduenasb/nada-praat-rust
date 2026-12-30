/*
 * MP3 huffman table selecting and bit counting
 *
 * Copyright (c) 1999-2005 Takehiro TOMINAGA
 * Copyright (c) 2002-2005 Gabriel Bouvigne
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

/* external/lame/takehiro.c
 * $Id: takehiro.c,v 1.80 2017/09/06 15:07:30 robert Exp $ */
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types)]
use super::tipos::*;
use super::tables;
use super::quantize_pvt::{pretab, nr_of_sfb_block};

const subdv_table: [(i32, i32); 23] = [
    (0,0),(0,0),(0,0),(0,0),(0,0),(0,1),(1,1),(1,1),
    (1,2),(2,2),(2,3),(2,3),(3,4),(3,4),(3,4),(4,5),
    (4,5),(4,6),(5,6),(5,6),(5,7),(6,7),(6,7),
];

// Cuantización no lineal de Segher Boessenkool <segher@eastsite.nl>, 11/1999.
// Optimizaciones de Takehiro Tominaga (09/2000) y Gabriel Bouvigne (01/2004).
pub fn quantize_lines_xrpow_01(l: u32, istep: FLOAT, xr: &[FLOAT], ix: &mut [i32]) {
    let compareval0 = (1.0f32 - 0.4054f32) / istep;
    for i in (0..l as usize).step_by(2) {
        ix[i] = if compareval0 > xr[i] { 0 } else { 1 };
        ix[i+1] = if compareval0 > xr[i+1] { 0 } else { 1 };
    }
}

pub const MAGIC_FLOAT: f64 = (65536 * 128) as f64;
pub const MAGIC_INT: i32 = 0x4b000000;

// lame__config.h define TAKEHIRO_IEEE754_HACK: el redondeo lo hace la suma con MAGIC_FLOAT al pasar a f32.
pub fn quantize_lines_xrpow(l: u32, istep: FLOAT, xp: &[FLOAT], pi: &mut [i32]) {
    let adj43asm = &*super::quantize_pvt::adj43asm;
    debug_assert!(l > 0);
    let l = l >> 1;
    let n = ((l >> 1) * 4 + (l % 2) * 2) as usize;   // bloques de 4 y, si sobra, uno de 2
    for i in 0..n {
        let x = (istep * xp[i]) as f64 + MAGIC_FLOAT;
        let e = (x as f32).to_bits() as i32;
        pi[i] = ((x + adj43asm[e.wrapping_sub(MAGIC_INT) as usize] as f64) as f32).to_bits() as i32;
        pi[i] = pi[i].wrapping_sub(MAGIC_INT);
    }
}

pub fn quantize_xrpow(xp: &[FLOAT], pi: &mut [i32], istep: FLOAT,
                      cod_info: &gr_info, prev_noise: Option<&calc_noise_data>) {
    let prev_data_use = prev_noise.filter(|p| p.global_gain == cod_info.global_gain);
    let sfbmax = if cod_info.block_type == SHORT_TYPE { 38 } else { 21 };
    let mut j = 0usize;
    let mut acc = 0usize;
    let mut accumulate = 0u32;
    let mut accumulate01 = 0u32;
    let mut sfb = 0;
    while sfb <= sfbmax {
        let mut step = -1;
        if prev_data_use.is_some() || cod_info.block_type == NORM_TYPE {
            let pre = if cod_info.preflag != 0 { pretab[sfb] } else { 0 };
            let sf = cod_info.scalefac[sfb].wrapping_add(pre)
                .wrapping_shl(cod_info.scalefac_scale.wrapping_add(1) as u32);
            step = cod_info.global_gain.wrapping_sub(sf).wrapping_sub(
                cod_info.subblock_gain[cod_info.window[sfb] as usize].wrapping_mul(8));
        }
        if prev_data_use.is_some_and(|p| p.step[sfb] == step) {
            if accumulate != 0 {
                quantize_lines_xrpow(accumulate, istep, &xp[acc..], &mut pi[acc..]);
                accumulate = 0;
            }
            if accumulate01 != 0 {
                quantize_lines_xrpow_01(accumulate01, istep, &xp[acc..], &mut pi[acc..]);
                accumulate01 = 0;
            }
        } else {
            let mut l = cod_info.width[sfb];
            if (j as i32).wrapping_add(l) > cod_info.max_nonzero_coeff {
                let useful = cod_info.max_nonzero_coeff.wrapping_sub(j as i32).wrapping_add(1);
                pi[cod_info.max_nonzero_coeff as usize..576].fill(0);
                l = Max(useful, 0);
                sfb = sfbmax + 1;
            }
            if accumulate == 0 && accumulate01 == 0 {
                acc = j;
            }
            if prev_noise.is_some_and(|p| {
                if p.sfb_count1 <= 0 || (sfb as i32) < p.sfb_count1 { return false; }
                // En C, step[39] coincide en memoria con noise[0] en el último bloque corto.
                let old = if sfb == SFBMAX { p.noise[0].to_bits() as i32 } else { p.step[sfb] };
                old > 0 && step >= old
            }) {
                if accumulate != 0 {
                    quantize_lines_xrpow(accumulate, istep, &xp[acc..], &mut pi[acc..]);
                    accumulate = 0;
                    acc = j;
                }
                accumulate01 = accumulate01.wrapping_add(l as u32);
            } else {
                if accumulate01 != 0 {
                    quantize_lines_xrpow_01(accumulate01, istep, &xp[acc..], &mut pi[acc..]);
                    accumulate01 = 0;
                    acc = j;
                }
                accumulate = accumulate.wrapping_add(l as u32);
            }
            if l <= 0 {
                if accumulate01 != 0 {
                    quantize_lines_xrpow_01(accumulate01, istep, &xp[acc..], &mut pi[acc..]);
                    accumulate01 = 0;
                }
                if accumulate != 0 {
                    quantize_lines_xrpow(accumulate, istep, &xp[acc..], &mut pi[acc..]);
                    accumulate = 0;
                }
                break;
            }
        }
        if sfb <= sfbmax {
            j += cod_info.width[sfb] as usize;
        }
        sfb += 1;
    }
    if accumulate != 0 {
        quantize_lines_xrpow(accumulate, istep, &xp[acc..], &mut pi[acc..]);
    }
    if accumulate01 != 0 {
        quantize_lines_xrpow_01(accumulate01, istep, &xp[acc..], &mut pi[acc..]);
    }
}

// La longitud de ix representa también el puntero end del original.
pub fn ix_max(ix: &[i32]) -> i32 {
    let (mut max1, mut max2) = (0, 0);
    for pair in ix.chunks_exact(2) {
        max1 = Max(max1, pair[0]);
        max2 = Max(max2, pair[1]);
    }
    Max(max1, max2)
}

pub fn count_bit_ESC(ix: &[i32], mut t1: i32, t2: i32, s: &mut u32) -> i32 {
    let linbits = tables::ht[t1 as usize].xlen.wrapping_mul(65536)
        .wrapping_add(tables::ht[t2 as usize].xlen);
    let mut sum = 0u32;
    for pair in ix.chunks_exact(2) {
        let mut x = pair[0] as u32;
        let mut y = pair[1] as u32;
        if x >= 15 {
            x = 15;
            sum = sum.wrapping_add(linbits);
        }
        if y >= 15 {
            y = 15;
            sum = sum.wrapping_add(linbits);
        }
        sum = sum.wrapping_add(tables::largetbl[((x << 4) + y) as usize]);
    }
    let sum2 = sum & 0xffff;
    sum >>= 16;
    if sum > sum2 {
        sum = sum2;
        t1 = t2;
    }
    *s = s.wrapping_add(sum);
    t1
}

pub fn count_bit_noESC(ix: &[i32], _mx: i32, s: &mut u32) -> i32 {
    let mut sum1 = 0u32;
    let hlen1 = tables::ht[1].hlen;
    for pair in ix.chunks_exact(2) {
        let x0 = pair[0] as u32;
        let x1 = pair[1] as u32;
        sum1 = sum1.wrapping_add(hlen1[x0.wrapping_add(x0).wrapping_add(x1) as usize] as u32);
    }
    *s = s.wrapping_add(sum1);
    1
}

const huf_tbl_noESC: [i32; 15] = [1,2,5,7,7,10,10,13,13,13,13,13,13,13,13];

pub fn count_bit_noESC_from2(ix: &[i32], max: i32, s: &mut u32) -> i32 {
    let mut t1 = huf_tbl_noESC[max as usize - 1];
    let xlen = tables::ht[t1 as usize].xlen;
    let table: &[u32] = if t1 == 2 { &tables::table23 } else { &tables::table56 };
    let mut sum = 0u32;
    for pair in ix.chunks_exact(2) {
        let x = (pair[0] as u32).wrapping_mul(xlen).wrapping_add(pair[1] as u32);
        sum = sum.wrapping_add(table[x as usize]);
    }
    let sum2 = sum & 0xffff;
    sum >>= 16;
    if sum > sum2 {
        sum = sum2;
        t1 += 1;
    }
    *s = s.wrapping_add(sum);
    t1
}

#[inline]
pub fn count_bit_noESC_from3(ix: &[i32], max: i32, s: &mut u32) -> i32 {
    let t1 = huf_tbl_noESC[max as usize - 1] as usize;
    let (mut sum1, mut sum2, mut sum3) = (0u32, 0u32, 0u32);
    let xlen = tables::ht[t1].xlen;
    let hlen1 = tables::ht[t1].hlen;
    let hlen2 = tables::ht[t1+1].hlen;
    let hlen3 = tables::ht[t1+2].hlen;
    for pair in ix.chunks_exact(2) {
        let x = (pair[0] as u32).wrapping_mul(xlen).wrapping_add(pair[1] as u32) as usize;
        sum1 = sum1.wrapping_add(hlen1[x] as u32);
        sum2 = sum2.wrapping_add(hlen2[x] as u32);
        sum3 = sum3.wrapping_add(hlen3[x] as u32);
    }
    let mut t = t1;
    if sum1 > sum2 {
        sum1 = sum2;
        t += 1;
    }
    if sum1 > sum3 {
        sum1 = sum3;
        t = t1 + 2;
    }
    *s = s.wrapping_add(sum1);
    t as i32
}

pub fn count_bit_null(_ix: &[i32], _max: i32, _s: &mut u32) -> i32 { 0 }

type count_fnc = fn(&[i32], i32, &mut u32) -> i32;
const count_fncs: [count_fnc; 16] = [
    count_bit_null, count_bit_noESC, count_bit_noESC_from2, count_bit_noESC_from2,
    count_bit_noESC_from3, count_bit_noESC_from3, count_bit_noESC_from3, count_bit_noESC_from3,
    count_bit_noESC_from3, count_bit_noESC_from3, count_bit_noESC_from3, count_bit_noESC_from3,
    count_bit_noESC_from3, count_bit_noESC_from3, count_bit_noESC_from3, count_bit_noESC_from3,
];

pub fn choose_table_nonMMX(ix: &[i32], bits: &mut i32) -> i32 {
    let mut s = *bits as u32;
    let mut max = ix_max(ix) as u32;
    let t = if max <= 15 {
        count_fncs[max as usize](ix, max as i32, &mut s)
    } else {
        if max > IXMAX_VAL as u32 {
            *bits = LARGE_BITS;
            return -1;
        }
        max -= 15;
        let mut choice2 = 24;
        while choice2 < 32 && tables::ht[choice2].linmax < max {
            choice2 += 1;
        }
        let mut choice = choice2 - 8;
        while choice < 24 && tables::ht[choice].linmax < max {
            choice += 1;
        }
        count_bit_ESC(ix, choice as i32, choice2 as i32, &mut s)
    };
    *bits = s as i32;
    t
}

pub fn noquant_count_bits(gfc: &lame_internal_flags, gi: &mut gr_info,
                          mut prev_noise: Option<&mut calc_noise_data>) -> i32 {
    let ix = &gi.l3_enc;
    let mut i = Min(576, (gi.max_nonzero_coeff.wrapping_add(2) >> 1) << 1);
    if let Some(p) = prev_noise.as_deref_mut() { p.sfb_count1 = 0; }
    while i > 1 && (ix[i as usize-1] | ix[i as usize-2]) == 0 {
        i -= 2;
    }
    gi.count1 = i;
    let (mut a1, mut a2) = (0, 0);
    while i > 3 {
        let n = i as usize;
        let (x4,x3,x2,x1) = (ix[n-4],ix[n-3],ix[n-2],ix[n-1]);
        if (x4 | x3 | x2 | x1) as u32 > 1 { break; }
        let p = (((x4*2+x3)*2+x2)*2+x1) as usize;
        a1 += tables::t32l[p] as i32;
        a2 += tables::t33l[p] as i32;
        i -= 4;
    }
    let mut bits = Min(a1, a2);
    gi.count1table_select = (a1 > a2) as i32;
    gi.count1bits = bits;
    gi.big_values = i;
    if i == 0 { return bits; }
    let Some(choose) = gfc.choose_table else { return LARGE_BITS };
    if gi.block_type == SHORT_TYPE {
        a1 = Min(3 * gfc.scalefac_band.s[3], gi.big_values);
        a2 = gi.big_values;
    } else if gi.block_type == NORM_TYPE {
        a1 = gfc.sv_qnt.bv_scf[i as usize-2] as i32;
        a2 = gfc.sv_qnt.bv_scf[i as usize-1] as i32;
        gi.region0_count = a1;
        gi.region1_count = a2;
        a2 = gfc.scalefac_band.l[(a1+a2+2) as usize];
        a1 = gfc.scalefac_band.l[(a1+1) as usize];
        if a2 < i {
            gi.table_select[2] = choose(&ix[a2 as usize..i as usize], &mut bits);
        }
    } else {
        gi.region0_count = 7;
        gi.region1_count = SBMAX_l as i32 - 1 - 7 - 1;
        a2 = i;
        a1 = Min(gfc.scalefac_band.l[8], a2);
    }
    a1 = Min(a1, i);
    a2 = Min(a2, i);
    if a1 > 0 {
        gi.table_select[0] = choose(&ix[..a1 as usize], &mut bits);
    }
    if a1 < a2 {
        gi.table_select[1] = choose(&ix[a1 as usize..a2 as usize], &mut bits);
    }
    if gfc.cfg.use_best_huffman == 2 {
        gi.part2_3_length = bits;
        best_huffman_divide(gfc, gi);
        bits = gi.part2_3_length;
    }
    if let Some(p) = prev_noise {
        if gi.block_type == NORM_TYPE {
            let mut sfb = 0;
            while gfc.scalefac_band.l[sfb] < gi.big_values { sfb += 1; }
            p.sfb_count1 = sfb as i32;
        }
    }
    bits
}

pub fn count_bits(gfc: &lame_internal_flags, xr: &[FLOAT], gi: &mut gr_info,
                  prev_noise: Option<&mut calc_noise_data>) -> i32 {
    let ipow20 = &*super::quantize_pvt::ipow20;
    let Some(istep) = IPOW20(ipow20, gi.global_gain) else { return LARGE_BITS };
    let w = IXMAX_VAL as FLOAT / istep;
    if gi.xrpow_max > w { return LARGE_BITS; }
    // Las bandas reutilizadas conservan sus valores previos.
    let mut ix = *gi.l3_enc;
    quantize_xrpow(xr, &mut ix, istep, gi, prev_noise.as_deref());
    *gi.l3_enc = ix;
    if gfc.sv_qnt.substep_shaping & 2 != 0 {
        let gain = gi.global_gain.wrapping_add(gi.scalefac_scale);
        let Some(inv) = IPOW20(ipow20, gain) else { return LARGE_BITS };
        let roundfac = (0.634521682242439f64 / inv as f64) as FLOAT;
        let mut j = 0;
        for sfb in 0..gi.sfbmax as usize {
            let k0 = j;
            j += gi.width[sfb] as usize;
            if gfc.sv_qnt.pseudohalf[sfb] != 0 {
                for k in k0..j {
                    if !(xr[k] >= roundfac) { gi.l3_enc[k] = 0; }
                }
            }
        }
    }
    noquant_count_bits(gfc, gi, prev_noise)
}

#[inline]
pub fn recalc_divide_init(gfc: &lame_internal_flags, cod_info: &gr_info, ix: &[i32],
                          r01_bits: &mut [i32], r01_div: &mut [i32],
                          r0_tbl: &mut [i32], r1_tbl: &mut [i32]) {
    let bigv = cod_info.big_values;
    r01_bits[..23].fill(LARGE_BITS);
    let Some(choose) = gfc.choose_table else { return };
    for r0 in 0..16 {
        let a1 = gfc.scalefac_band.l[r0+1];
        if a1 >= bigv { break; }
        let mut r0bits = 0;
        let r0t = choose(&ix[..a1 as usize], &mut r0bits);
        for r1 in 0..8 {
            let r = r0+r1;
            let a2 = gfc.scalefac_band.l[r+2];
            if a2 >= bigv { break; }
            let mut bits = r0bits;
            let r1t = choose(&ix[a1 as usize..a2 as usize], &mut bits);
            if r01_bits[r] > bits {
                r01_bits[r] = bits;
                r01_div[r] = r0 as i32;
                r0_tbl[r] = r0t;
                r1_tbl[r] = r1t;
            }
        }
    }
}

#[inline]
pub fn recalc_divide_sub(gfc: &lame_internal_flags, cod_info2: &gr_info, gi: &mut gr_info,
                         ix: &[i32], r01_bits: &[i32], r01_div: &[i32],
                         r0_tbl: &[i32], r1_tbl: &[i32]) {
    let bigv = cod_info2.big_values;
    let Some(choose) = gfc.choose_table else { return };
    for r2 in 2..=SBMAX_l {
        let a2 = gfc.scalefac_band.l[r2];
        if a2 >= bigv { break; }
        let r = r2-2;
        let mut bits = r01_bits[r].wrapping_add(cod_info2.count1bits);
        if gi.part2_3_length <= bits { break; }
        let r2t = choose(&ix[a2 as usize..bigv as usize], &mut bits);
        if gi.part2_3_length <= bits { continue; }
        gi.clone_from(cod_info2);
        gi.part2_3_length = bits;
        gi.region0_count = r01_div[r];
        gi.region1_count = r as i32 - r01_div[r];
        gi.table_select = [r0_tbl[r], r1_tbl[r], r2t];
    }
}

pub fn best_huffman_divide(gfc: &lame_internal_flags, gi: &mut gr_info) {
    if gi.block_type == SHORT_TYPE && gfc.cfg.mode_gr == 1 { return; }
    let mut cod_info2 = gi.clone();
    let (mut r01_bits, mut r01_div, mut r0_tbl, mut r1_tbl) =
        ([0;23], [0;23], [0;23], [0;23]);
    if gi.block_type == NORM_TYPE {
        let ix = &cod_info2.l3_enc[..];
        recalc_divide_init(gfc, gi, ix, &mut r01_bits, &mut r01_div, &mut r0_tbl, &mut r1_tbl);
        recalc_divide_sub(gfc, &cod_info2, gi, ix, &r01_bits, &r01_div, &r0_tbl, &r1_tbl);
    }
    let n = cod_info2.big_values as usize;
    if n == 0 || (gi.l3_enc[n-2] | gi.l3_enc[n-1]) as u32 > 1 { return; }
    let mut i = gi.count1 + 2;
    if i > 576 { return; }
    cod_info2.clone_from(gi);
    cod_info2.count1 = i;
    let ix = &cod_info2.l3_enc[..];
    let (mut a1, mut a2) = (0, 0);
    while i > cod_info2.big_values {
        let n = i as usize;
        let p = (((ix[n-4]*2+ix[n-3])*2+ix[n-2])*2+ix[n-1]) as usize;
        a1 += tables::t32l[p] as i32;
        a2 += tables::t33l[p] as i32;
        i -= 4;
    }
    cod_info2.big_values = i;
    cod_info2.count1table_select = (a1 > a2) as i32;
    cod_info2.count1bits = Min(a1,a2);
    if cod_info2.block_type == NORM_TYPE {
        recalc_divide_sub(gfc, &cod_info2, gi, ix, &r01_bits, &r01_div, &r0_tbl, &r1_tbl);
    } else {
        let Some(choose) = gfc.choose_table else { return };
        cod_info2.part2_3_length = cod_info2.count1bits;
        a1 = Min(gfc.scalefac_band.l[8], i);
        if a1 > 0 {
            cod_info2.table_select[0] = choose(&ix[..a1 as usize], &mut cod_info2.part2_3_length);
        }
        if i > a1 {
            cod_info2.table_select[1] = choose(&ix[a1 as usize..i as usize], &mut cod_info2.part2_3_length);
        }
        if gi.part2_3_length > cod_info2.part2_3_length { *gi = cod_info2; }
    }
}

const slen1_n: [i32;16] = [1,1,1,1,8,2,2,2,4,4,4,8,8,8,16,16];
const slen2_n: [i32;16] = [1,2,4,8,1,2,4,8,2,4,8,2,4,8,4,8];
pub const slen1_tab: [i32;16] = [0,0,0,0,3,1,1,1,2,2,2,3,3,3,4,4];
pub const slen2_tab: [i32;16] = [0,1,2,3,0,1,2,3,1,2,3,1,2,3,2,3];

pub fn scfsi_calc(ch: i32, l3_side: &mut III_side_info_t) {
    let ch = ch as usize;
    let [first, second] = &mut l3_side.tt;
    let gi = &mut second[ch];
    let g0 = &first[ch];
    for i in 0..tables::scfsi_band.len()-1 {
        let range = tables::scfsi_band[i] as usize..tables::scfsi_band[i+1] as usize;
        if range.clone().all(|sfb| g0.scalefac[sfb] == gi.scalefac[sfb] || gi.scalefac[sfb] < 0) {
            gi.scalefac[range].fill(-1);
            l3_side.scfsi[ch][i] = 1;
        }
    }
    let (mut s1, mut c1, mut s2, mut c2) = (0,0,0,0);
    for sfb in 0..11 {
        if gi.scalefac[sfb] == -1 { continue; }
        c1 += 1;
        s1 = Max(s1, gi.scalefac[sfb]);
    }
    for sfb in 11..SBPSY_l {
        if gi.scalefac[sfb] == -1 { continue; }
        c2 += 1;
        s2 = Max(s2, gi.scalefac[sfb]);
    }
    for i in 0..16 {
        if s1 < slen1_n[i] && s2 < slen2_n[i] {
            let c = slen1_tab[i]*c1 + slen2_tab[i]*c2;
            if gi.part2_length > c {
                gi.part2_length = c;
                gi.scalefac_compress = i as i32;
            }
        }
    }
}

pub fn best_scalefac_store(gfc: &lame_internal_flags, gr: i32, ch: i32,
                           l3_side: &mut III_side_info_t) {
    let (g,c) = (gr as usize, ch as usize);
    let gi = &mut l3_side.tt[g][c];
    let mut recalc = 0;
    let mut j = 0;
    for sfb in 0..gi.sfbmax as usize {
        let start = j;
        j += gi.width[sfb] as usize;
        if gi.l3_enc[start..j].iter().all(|&x| x == 0) {
            gi.scalefac[sfb] = -2;
            recalc = -2;
        }
    }
    if gi.scalefac_scale == 0 && gi.preflag == 0 {
        let mut s = 0;
        for &sf in &gi.scalefac[..gi.sfbmax as usize] {
            if sf > 0 { s |= sf; }
        }
        if s & 1 == 0 && s != 0 {
            for sf in &mut gi.scalefac[..gi.sfbmax as usize] {
                if *sf > 0 { *sf >>= 1; }
            }
            gi.scalefac_scale = 1;
            recalc = 1;
        }
    }
    if gi.preflag == 0 && gi.block_type != SHORT_TYPE && gfc.cfg.mode_gr == 2 {
        if (11..SBPSY_l).all(|b| gi.scalefac[b] >= pretab[b] || gi.scalefac[b] == -2) {
            for b in 11..SBPSY_l {
                if gi.scalefac[b] > 0 { gi.scalefac[b] -= pretab[b]; }
            }
            gi.preflag = 1;
            recalc = 1;
        }
    }
    l3_side.scfsi[c].fill(0);
    if gfc.cfg.mode_gr == 2 && gr == 1 && l3_side.tt[0][c].block_type != SHORT_TYPE
        && l3_side.tt[1][c].block_type != SHORT_TYPE {
        scfsi_calc(ch, l3_side);
        recalc = 0;
    }
    let gi = &mut l3_side.tt[g][c];
    for sf in &mut gi.scalefac[..gi.sfbmax as usize] {
        if *sf == -2 { *sf = 0; }
    }
    if recalc != 0 { let _ = scale_bitcount(gfc, gi); }
}

#[cfg(debug_assertions)]
pub fn all_scalefactors_not_negative(scalefac: &[i32], n: i32) -> i32 {
    (0..n).all(|i| scalefac[i as usize] >= 0) as i32
}

const scale_short: [i32;16] = [0,18,36,54,54,36,54,72,54,72,90,72,90,108,108,126];
const scale_mixed: [i32;16] = [0,18,36,54,51,35,53,71,52,70,88,69,87,105,104,122];
const scale_long: [i32;16] = [0,10,20,30,33,21,31,41,32,42,52,43,53,63,64,74];

pub fn mpeg1_scale_bitcount(_gfc: &lame_internal_flags, cod_info: &mut gr_info) -> i32 {
    let scalefac = &mut cod_info.scalefac;
    #[cfg(debug_assertions)]
    if all_scalefactors_not_negative(scalefac, cod_info.sfbmax) == 0 { return 1; }
    let tab = if cod_info.block_type == SHORT_TYPE {
        if cod_info.mixed_block_flag != 0 { &scale_mixed } else { &scale_short }
    } else {
        if cod_info.preflag == 0 && (11..SBPSY_l).all(|b| scalefac[b] >= pretab[b]) {
            cod_info.preflag = 1;
            for b in 11..SBPSY_l { scalefac[b] -= pretab[b]; }
        }
        &scale_long
    };
    let (mut max_slen1, mut max_slen2) = (0,0);
    for b in 0..cod_info.sfbdivide as usize {
        max_slen1 = Max(max_slen1, scalefac[b]);
    }
    for b in cod_info.sfbdivide as usize..cod_info.sfbmax as usize {
        max_slen2 = Max(max_slen2, scalefac[b]);
    }
    // Takehiro TOMINAGA, 10/99. Se examinan los 16 índices posibles.
    cod_info.part2_length = LARGE_BITS;
    for k in 0..16 {
        if max_slen1 < slen1_n[k] && max_slen2 < slen2_n[k] && cod_info.part2_length > tab[k] {
            cod_info.part2_length = tab[k];
            cod_info.scalefac_compress = k as i32;
        }
    }
    (cod_info.part2_length == LARGE_BITS) as i32
}

const max_range_sfac_tab: [[i32;4];6] = [
    [15,15,7,7], [15,15,7,0], [7,3,0,0], [15,31,31,0], [7,7,7,0], [3,3,0,0],
];

pub fn mpeg2_scale_bitcount(gfc: &lame_internal_flags, cod_info: &mut gr_info) -> i32 {
    let table_number = if cod_info.preflag != 0 { 2 } else { 0 };
    let row_in_table = (cod_info.block_type == SHORT_TYPE) as usize;
    let partition_table = &nr_of_sfb_block[table_number][row_in_table];
    let mut max_sfac = [0;4];
    let mut sfb = 0;
    let scalefac = &cod_info.scalefac;
    if cod_info.block_type == SHORT_TYPE {
        for partition in 0..4 {
            let nr_sfb = partition_table[partition] / 3;
            for _ in 0..nr_sfb {
                for window in 0..3 {
                    max_sfac[partition] = Max(max_sfac[partition], scalefac[sfb*3+window]);
                }
                sfb += 1;
            }
        }
    } else {
        for partition in 0..4 {
            for _ in 0..partition_table[partition] {
                max_sfac[partition] = Max(max_sfac[partition], scalefac[sfb]);
                sfb += 1;
            }
        }
    }
    let mut over = 0;
    for partition in 0..4 {
        if max_sfac[partition] > max_range_sfac_tab[table_number][partition] { over += 1; }
    }
    if over == 0 {
        const log2tab: [i32;16] = [0,1,2,2,3,3,3,3,4,4,4,4,4,4,4,4];
        cod_info.sfb_partition_table = Some(partition_table);
        for partition in 0..4 {
            cod_info.slen[partition] = log2tab[max_sfac[partition] as usize];
        }
        let [slen1,slen2,slen3,slen4] = cod_info.slen;
        match table_number {
            0 => cod_info.scalefac_compress = ((slen1*5+slen2)<<4) + (slen3<<2) + slen4,
            1 => cod_info.scalefac_compress = 400 + ((slen1*5+slen2)<<2) + slen3,
            2 => cod_info.scalefac_compress = 500 + slen1*3 + slen2,
            _ => if let Some(error) = gfc.report_err { error("intensity stereo not implemented yet\n"); },
        }
        cod_info.part2_length = 0;
        for partition in 0..4 {
            cod_info.part2_length += cod_info.slen[partition] * partition_table[partition];
        }
    }
    over
}

pub fn scale_bitcount(gfc: &lame_internal_flags, cod_info: &mut gr_info) -> i32 {
    if gfc.cfg.mode_gr == 2 { mpeg1_scale_bitcount(gfc, cod_info) }
    else { mpeg2_scale_bitcount(gfc, cod_info) }
}

pub fn huffman_init(gfc: &mut lame_internal_flags) {
    gfc.choose_table = Some(choose_table_nonMMX);
    let l = &gfc.scalefac_band.l;
    for i in (2..=576).step_by(2) {
        let mut scfb_anz = 1;
        while l[scfb_anz] < i { scfb_anz += 1; }
        let (region0_count, region1_count) = subdv_table[scfb_anz];
        let mut bv_index = region0_count;
        while l[(bv_index+1) as usize] > i { bv_index -= 1; }
        if bv_index < 0 { bv_index = region0_count; }
        gfc.sv_qnt.bv_scf[i as usize-2] = bv_index as i8;
        bv_index = region1_count;
        while l[(bv_index + gfc.sv_qnt.bv_scf[i as usize-2] as i32 + 2) as usize] > i {
            bv_index -= 1;
        }
        if bv_index < 0 { bv_index = region1_count; }
        gfc.sv_qnt.bv_scf[i as usize-1] = bv_index as i8;
    }
}
