/*
 *      psymodel.c
 *
 *      Copyright (c) 1999-2000 Mark Taylor
 *      Copyright (c) 2001-2002 Naoki Shibata
 *      Copyright (c) 2000-2003 Takehiro Tominaga
 *      Copyright (c) 2000-2012 Robert Hegemann
 *      Copyright (c) 2000-2005 Gabriel Bouvigne
 *      Copyright (c) 2000-2005 Alexander Leidinger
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

/* $Id: psymodel.c,v 1.216 2017/09/06 19:38:23 aleidinger Exp $ */
// Praat 7.0.04, external/lame/psymodel.c
#![allow(non_snake_case, non_upper_case_globals)]
use super::tipos::*;
#[allow(unused_imports)]
use super::tables;

const NSFIRLEN: usize = 21;
const LN_TO_LOG10: f64 = LOG10 / 10.0;

pub fn psycho_loudness_approx(energy: &[FLOAT], eql_w: &[FLOAT]) -> FLOAT {
    let mut loudness_power = 0.0f32;
    for i in 0..BLKSIZE/2 {
        loudness_power += energy[i] * eql_w[i];
    }
    (loudness_power as f64 * VO_SCALE) as FLOAT
}

const I1LIMIT: i32 = 8;
const I2LIMIT: i32 = 23;
const MLIMIT: i32 = 15;
const ma_max_i1: FLOAT = 3.6517412725483771;
const ma_max_i2: FLOAT = 31.622776601683793;
const ma_max_m: FLOAT = 31.622776601683793;
const tab: [FLOAT; 9] = [
    1.0, 0.79433, 0.63096, 0.63096, 0.63096, 0.63096, 0.63096, 0.25119, 0.11749
];
const tab_mask_add_delta: [i32; tab.len()] = [2, 2, 2, 1, 1, 1, 0, 0, -1];

#[inline]
pub fn mask_add_delta(i: i32) -> i32 {
    debug_assert!(i < tab.len() as i32);
    tab_mask_add_delta[i as usize]
}

pub fn init_mask_add_max_values() {
    let a = 10f64.powf((I1LIMIT+1) as f64/16.0) as FLOAT;
    let b = 10f64.powf((I2LIMIT+1) as f64/16.0) as FLOAT;
    let m = 10f64.powf(MLIMIT as f64/10.0) as FLOAT;
    debug_assert!((ma_max_i1-a).abs() <= FLOAT::EPSILON);
    debug_assert!((ma_max_i2-b).abs() <= FLOAT::EPSILON);
    debug_assert!((ma_max_m-m).abs() <= FLOAT::EPSILON);
}

// Suma de enmascaramientos simultáneos, Naoki Shibata, 2000/7.
#[inline]
pub fn vbrpsy_mask_add(mut m1: FLOAT, mut m2: FLOAT, b: i32, delta: i32) -> FLOAT {
    const table2: [FLOAT; 10] = [
        (1.33352f64*1.33352) as FLOAT, (1.35879f64*1.35879) as FLOAT,
        (1.38454f64*1.38454) as FLOAT, (1.39497f64*1.39497) as FLOAT,
        (1.40548f64*1.40548) as FLOAT, (1.3537f64*1.3537) as FLOAT,
        (1.30382f64*1.30382) as FLOAT, (1.22321f64*1.22321) as FLOAT,
        (1.14758f64*1.14758) as FLOAT, 1.0
    ];
    if m1 < 0.0 { m1 = 0.0; }
    if m2 < 0.0 { m2 = 0.0; }
    if m1 <= 0.0 { return m2; }
    if m2 <= 0.0 { return m1; }
    let ratio = if m2 > m1 { m2/m1 } else { m1/m2 };
    if b.wrapping_abs() <= delta {
        if ratio >= ma_max_i1 { return m1+m2; }
        let i = FAST_LOG10_X(ratio as f64, 16.0) as i32;
        return (m1+m2)*table2[i as usize];
    }
    if ratio < ma_max_i2 { return m1+m2; }
    if m1 < m2 { m1 = m2; }
    m1
}

pub fn convert_partition2scalefac(gd: &PsyConst_CB2SB_t, eb: &[FLOAT], thr: &[FLOAT],
    enn_out: &mut [FLOAT], thm_out: &mut [FLOAT]) {
    let (mut enn, mut thmm) = (0.0f32, 0.0f32);
    let mut b = 0;
    let n = gd.n_sb as usize;
    for sb in 0..n {
        let b_lim = Min(gd.bo[sb], gd.npart) as usize;
        while b < b_lim {
            debug_assert!(eb[b] >= 0.0);
            debug_assert!(thr[b] >= 0.0);
            enn += eb[b];
            thmm += thr[b];
            b += 1;
        }
        if b >= gd.npart as usize {
            enn_out[sb] = enn;
            thm_out[sb] = thmm;
            enn_out[sb+1..n].fill(0.0);
            thm_out[sb+1..n].fill(0.0);
            break;
        }
        debug_assert!(eb[b] >= 0.0);
        debug_assert!(thr[b] >= 0.0);
        // Repartir la banda de transición entre dos factores de escala.
        let w_curr = gd.bo_weight[sb];
        let w_next = 1.0f32-w_curr;
        enn += w_curr*eb[b];
        thmm += w_curr*thr[b];
        enn_out[sb] = enn;
        thm_out[sb] = thmm;
        enn = w_next*eb[b];
        thmm = w_next*thr[b];
        b += 1;
    }
}

pub fn convert_partition2scalefac_s(gfc: &mut lame_internal_flags, eb: &[FLOAT],
    thr: &[FLOAT], chn: i32, sblock: i32) {
    let psv = &mut gfc.sv_psy;
    let (mut enn, mut thm) = ([0.0; SBMAX_s], [0.0; SBMAX_s]);
    convert_partition2scalefac(&gfc.cd_psy.as_ref().unwrap().s, eb, thr, &mut enn, &mut thm);
    for sb in 0..SBMAX_s {
        psv.en[chn as usize].s[sb][sblock as usize] = enn[sb];
        psv.thm[chn as usize].s[sb][sblock as usize] = thm[sb];
    }
}

pub fn convert_partition2scalefac_l(gfc: &mut lame_internal_flags, eb: &[FLOAT],
    thr: &[FLOAT], chn: i32) {
    let psv = &mut gfc.sv_psy;
    convert_partition2scalefac(&gfc.cd_psy.as_ref().unwrap().l, eb, thr,
        &mut psv.en[chn as usize].l, &mut psv.thm[chn as usize].l);
}

pub fn convert_partition2scalefac_l_to_s(gfc: &mut lame_internal_flags, eb: &[FLOAT],
    thr: &[FLOAT], chn: i32) {
    let psv = &mut gfc.sv_psy;
    let (mut enn, mut thm) = ([0.0; SBMAX_s], [0.0; SBMAX_s]);
    convert_partition2scalefac(&gfc.cd_psy.as_ref().unwrap().l_to_s, eb, thr, &mut enn, &mut thm);
    for sb in 0..SBMAX_s {
        let scale = (1.0f64/64.0) as FLOAT;
        psv.en[chn as usize].s[sb] = [enn[sb]; 3];
        psv.thm[chn as usize].s[sb] = [thm[sb]*scale; 3];
    }
}

#[inline]
pub fn NS_INTERP(x: FLOAT, y: FLOAT, r: FLOAT) -> FLOAT {
    if r >= 1.0 { return x; }
    if r <= 0.0 { return y; }
    if y > 0.0 { return (x/y).powf(r)*y; }
    0.0
}

#[inline]
fn acumular_pe(pe: &mut FLOAT, thm: FLOAT, en: FLOAT, masking_lower: FLOAT, coef: FLOAT) {
    if thm > 0.0 {
        let x = thm*masking_lower;
        if en > x {
            let log = if en > x*1e10f32 {
                10.0*LOG10
            } else {
                debug_assert!(x > 0.0);
                FAST_LOG10((en/x) as f64)
            };
            *pe = (*pe as f64 + coef as f64*log) as FLOAT;
        }
    }
}

pub fn pecalc_s(mr: &III_psy_ratio, masking_lower: FLOAT) -> FLOAT {
    const regcoef_s: [FLOAT; 12] = [
        11.8,13.6,17.2,32.0,46.5,51.3,57.5,67.1,71.5,84.6,97.6,130.0
    ];
    let mut pe_s = 1236.28f32/4.0;
    for sb in 0..SBMAX_s-1 {
        for sblock in 0..3 {
            debug_assert!(sb < regcoef_s.len());
            acumular_pe(&mut pe_s, mr.thm.s[sb][sblock], mr.en.s[sb][sblock],
                masking_lower, regcoef_s[sb]);
        }
    }
    pe_s
}

pub fn pecalc_l(mr: &III_psy_ratio, masking_lower: FLOAT) -> FLOAT {
    const regcoef_l: [FLOAT; 21] = [
        6.8,5.8,5.8,6.4,6.5,9.9,12.1,14.4,15.0,18.9,21.6,26.9,34.2,40.2,
        46.8,56.5,60.7,73.9,85.7,93.4,126.1
    ];
    let mut pe_l = 1124.23f32/4.0;
    for sb in 0..SBMAX_l-1 {
        debug_assert!(sb < regcoef_l.len());
        acumular_pe(&mut pe_l, mr.thm.l[sb], mr.en.l[sb], masking_lower, regcoef_l[sb]);
    }
    pe_l
}

pub fn calc_energy(l: &PsyConst_CB2SB_t, fftenergy: &[FLOAT], eb: &mut [FLOAT],
    max: &mut [FLOAT], avg: &mut [FLOAT]) {
    let mut j = 0;
    for b in 0..l.npart as usize {
        let (mut ebb, mut m) = (0.0f32, 0.0f32);
        for _ in 0..l.numlines[b] {
            let el = fftenergy[j];
            debug_assert!(el >= 0.0);
            ebb += el;
            if m < el { m = el; }
            j += 1;
        }
        eb[b] = ebb;
        max[b] = m;
        avg[b] = ebb*l.rnumlines[b];
        debug_assert!(l.rnumlines[b] >= 0.0);
        debug_assert!(ebb >= 0.0 && eb[b] >= 0.0 && max[b] >= 0.0 && avg[b] >= 0.0);
    }
}

// Las dos ventanas emplean dos bandas en los extremos y tres en el interior.
fn indices_mascara(gd: &PsyConst_CB2SB_t, max: &[FLOAT], avg: &[FLOAT], mask_idx: &mut [u8]) {
    let n = gd.npart as usize;
    debug_assert!(n > 1);
    for b in 0..n {
        let lo = b.saturating_sub(1);
        let hi = Min(b+1, n-1);
        let mut a = avg[lo]+avg[lo+1];
        if hi == lo+2 {
            debug_assert!(b+1 < n);
            a += avg[hi];
        }
        debug_assert!(a >= 0.0);
        if a > 0.0 {
            let mut m = max[lo];
            let mut nl = gd.numlines[lo];
            for k in lo+1..=hi {
                if m < max[k] { m = max[k]; }
                nl = nl.wrapping_add(gd.numlines[k]);
            }
            nl = nl.wrapping_sub(1);
            debug_assert!(nl > 0);
            a = 20.0f32*(m*(hi-lo+1) as FLOAT-a)/(a*nl as FLOAT);
            mask_idx[b] = Min(a as i32, tab.len() as i32-1) as u8;
        } else {
            mask_idx[b] = 0;
        }
        if b == n-1 {
            debug_assert!(b > 0);
            debug_assert_eq!(b as i32, gd.npart-1);
        }
    }
}

pub fn calc_mask_index_l(gfc: &lame_internal_flags, max: &[FLOAT], avg: &[FLOAT], mask_idx: &mut [u8]) {
    indices_mascara(&gfc.cd_psy.as_ref().unwrap().l, max, avg, mask_idx);
}

fn energia_fft(wsamp: &[FLOAT], fftenergy: &mut [FLOAT]) {
    let half = wsamp.len()/2;
    fftenergy[0] = wsamp[0]*wsamp[0];
    for j in (0..half).rev() {
        let re = wsamp[half-j];
        let im = wsamp[half+j];
        fftenergy[half-j] = (re*re+im*im)*0.5f32;
    }
}

pub fn vbrpsy_compute_fft_l(gfc: &mut lame_internal_flags, buffer: &[&[sample_t]], chn: i32,
    _gr_out: i32, fftenergy: &mut [FLOAT], wsamp_l: &mut [[FLOAT; BLKSIZE]])
    -> Result<(), lame_errorcodes_t> {
    if chn < 2 {
        super::fft::fft_long(gfc, &mut wsamp_l[0], chn, buffer)?;
    } else if chn == 2 {
        let sqrt2_half = (SQRT2*0.5) as FLOAT;
        for j in (0..BLKSIZE).rev() {
            let l = wsamp_l[0][j];
            let r = wsamp_l[1][j];
            wsamp_l[0][j] = (l+r)*sqrt2_half;
            wsamp_l[1][j] = (l-r)*sqrt2_half;
        }
    }
    energia_fft(&wsamp_l[0], fftenergy);
    let mut totalenergy = 0.0f32;
    for j in 11..HBLKSIZE { totalenergy += fftenergy[j]; }
    gfc.sv_psy.tot_ener[chn as usize] = totalenergy;
    Ok(())
}

pub fn vbrpsy_compute_fft_s(gfc: &lame_internal_flags, buffer: &[&[sample_t]], chn: i32,
    sblock: i32, fftenergy_s: &mut [[FLOAT; HBLKSIZE_s]], wsamp_s: &mut [[[FLOAT; BLKSIZE_s]; 3]])
    -> Result<(), lame_errorcodes_t> {
    let s = sblock as usize;
    if s == 0 && chn < 2 {
        super::fft::fft_short(gfc, &mut wsamp_s[0], chn, buffer)?;
    }
    if chn == 2 {
        let sqrt2_half = (SQRT2*0.5) as FLOAT;
        for j in (0..BLKSIZE_s).rev() {
            let l = wsamp_s[0][s][j];
            let r = wsamp_s[1][s][j];
            wsamp_s[0][s][j] = (l+r)*sqrt2_half;
            wsamp_s[1][s][j] = (l-r)*sqrt2_half;
        }
    }
    energia_fft(&wsamp_s[0][s], &mut fftenergy_s[s]);
    Ok(())
}

pub fn vbrpsy_compute_loudness_approximation_l(gfc: &mut lame_internal_flags,
    gr_out: i32, chn: i32, fftenergy: &[FLOAT]) {
    if chn < 2 {
        let c = chn as usize;
        let psv = &mut gfc.sv_psy;
        gfc.ov_psy.loudness_sq[gr_out as usize][c] = psv.loudness_sq_save[c];
        psv.loudness_sq_save[c] = psycho_loudness_approx(fftenergy, &gfc.ATH.as_ref().unwrap().eql_w[..]);
    }
}

pub fn vbrpsy_attack_detection(gfc: &mut lame_internal_flags, buffer: &[&[sample_t]], gr_out: i32,
    masking_ratio: &mut [[III_psy_ratio; 2]], masking_MS_ratio: &mut [[III_psy_ratio; 2]],
    energy: &mut [FLOAT], sub_short_factor: &mut [[FLOAT; 3]], ns_attacks: &mut [[i32; 4]],
    uselongblock: &mut [i32]) {
    let mut ns_hpfsmpl = [[0.0f32; 576]; 2];
    let cfg = &gfc.cfg;
    let psv = &mut gfc.sv_psy;
    let n_chn_out = cfg.channels_out as usize;
    let n_chn_psy = if cfg.mode == JOINT_STEREO { 4 } else { n_chn_out };
    let gr = gr_out as usize;
    const fircoef: [FLOAT; 10] = [
        -8.65163e-18*2.0, -0.00851586*2.0, -6.74764e-18*2.0, 0.0209036*2.0,
        -3.36639e-17*2.0, -0.0438162*2.0, -1.54175e-17*2.0, 0.0931738*2.0,
        -5.52212e-17*2.0, -0.313819*2.0
    ];
    for chn in 0..n_chn_out {
        let firbuf = &buffer[chn][576-350-NSFIRLEN+192..];
        debug_assert_eq!(fircoef.len(), (NSFIRLEN-1)/2);
        for i in 0..576 {
            let mut sum1 = firbuf[i+10];
            let mut sum2 = 0.0f32;
            for j in (0..(NSFIRLEN-1)/2-1).step_by(2) {
                sum1 += fircoef[j]*(firbuf[i+j]+firbuf[i+NSFIRLEN-j]);
                sum2 += fircoef[j+1]*(firbuf[i+j+1]+firbuf[i+NSFIRLEN-j-1]);
            }
            ns_hpfsmpl[chn][i] = sum1+sum2;
        }
        masking_ratio[gr][chn].en = psv.en[chn];
        masking_ratio[gr][chn].thm = psv.thm[chn];
        if n_chn_psy > 2 {
            masking_MS_ratio[gr][chn].en = psv.en[chn+2];
            masking_MS_ratio[gr][chn].thm = psv.thm[chn+2];
        }
    }
    for chn in 0..n_chn_psy {
        let mut attack_intensity = [0.0f32; 12];
        let mut en_subshort = [0.0f32; 12];
        let mut en_short = [0.0f32; 4];
        let mut ns_uselongblock = 1;
        if chn == 2 {
            for i in 0..576 {
                let l = ns_hpfsmpl[0][i];
                let r = ns_hpfsmpl[1][i];
                ns_hpfsmpl[0][i] = l+r;
                ns_hpfsmpl[1][i] = l-r;
            }
        }
        for i in 0..3 {
            en_subshort[i] = psv.last_en_subshort[chn][i+6];
            debug_assert!(psv.last_en_subshort[chn][i+4] > 0.0);
            attack_intensity[i] = en_subshort[i]/psv.last_en_subshort[chn][i+4];
            en_short[0] += en_subshort[i];
        }
        for (i, pf) in ns_hpfsmpl[chn & 1].chunks_exact(576/9).enumerate() {
            let mut p = 1.0f32;
            for &v in pf {
                if p < v.abs() { p = v.abs(); }
            }
            en_subshort[i+3] = p;
            psv.last_en_subshort[chn][i] = p;
            en_short[1+i/3] += p;
            if p > en_subshort[i+1] {
                debug_assert!(en_subshort[i+1] > 0.0);
                p /= en_subshort[i+1];
            } else if en_subshort[i+1] > p*10.0 {
                debug_assert!(p > 0.0);
                p = en_subshort[i+1]/(p*10.0);
            } else {
                p = 0.0;
            }
            attack_intensity[i+3] = p;
        }
        for i in 0..3 {
            let enn = en_subshort[i*3+3]+en_subshort[i*3+4]+en_subshort[i*3+5];
            let mut factor = 1.0f32;
            if en_subshort[i*3+5]*6.0 < enn {
                factor *= 0.5;
                if en_subshort[i*3+4]*6.0 < enn { factor *= 0.5; }
            }
            sub_short_factor[chn][i] = factor;
        }
        let x = gfc.cd_psy.as_ref().unwrap().attack_threshold[chn];
        let a = &mut ns_attacks[chn];
        for i in 0..12 {
            if a[i/3] == 0 && attack_intensity[i] > x { a[i/3] = (i%3+1) as i32; }
        }
        // Descartar señales periódicas sin suficiente cambio de energía.
        for i in 1..4 {
            let u = en_short[i-1];
            let v = en_short[i];
            if Max(u,v) < 40000.0 && u < 1.7f32*v && v < 1.7f32*u {
                if i == 1 && a[0] <= a[i] { a[0] = 0; }
                a[i] = 0;
            }
        }
        if a[0] <= psv.last_attacks[chn] { a[0] = 0; }
        if psv.last_attacks[chn] == 3 || a[0]+a[1]+a[2]+a[3] != 0 {
            ns_uselongblock = 0;
            for i in 1..4 {
                if a[i] != 0 && a[i-1] != 0 { a[i] = 0; }
            }
        }
        if chn < 2 {
            uselongblock[chn] = ns_uselongblock;
        } else if ns_uselongblock == 0 {
            uselongblock[..2].fill(0);
        }
        energy[chn] = psv.tot_ener[chn];
    }
}

pub fn vbrpsy_skip_masking_s(gfc: &mut lame_internal_flags, chn: i32, sblock: i32) {
    if sblock == 0 {
        let n = gfc.cd_psy.as_ref().unwrap().s.npart as usize;
        let psv = &mut gfc.sv_psy;
        psv.nb_s2[chn as usize][..n].copy_from_slice(&psv.nb_s1[chn as usize][..n]);
    }
}

pub fn vbrpsy_calc_mask_index_s(gfc: &lame_internal_flags, max: &[FLOAT], avg: &[FLOAT], mask_idx: &mut [u8]) {
    indices_mascara(&gfc.cd_psy.as_ref().unwrap().s, max, avg, mask_idx);
}

#[inline]
fn convolucion(gd: &PsyConst_CB2SB_t, eb: &[FLOAT], mask_idx: &[u8], b: usize,
    j: &mut usize) -> (FLOAT, FLOAT) {
    let [first, last] = gd.s3ind[b];
    let mut kk = first as usize;
    let delta = mask_add_delta(mask_idx[b] as i32);
    let mut dd = mask_idx[kk] as usize;
    let mut dd_n = 1;
    let mut ecb = gd.s3[*j]*eb[kk]*tab[mask_idx[kk] as usize];
    *j += 1;
    kk += 1;
    while kk as i32 <= last {
        dd += mask_idx[kk] as usize;
        dd_n += 1;
        let x = gd.s3[*j]*eb[kk]*tab[mask_idx[kk] as usize];
        ecb = vbrpsy_mask_add(ecb, x, kk as i32-b as i32, delta);
        *j += 1;
        kk += 1;
    }
    dd = (1+2*dd)/(2*dd_n);
    let avg_mask = tab[dd]*0.5f32;
    (ecb*avg_mask, avg_mask)
}

#[inline]
fn limitar_umbral(thr: &mut FLOAT, x: FLOAT, masking_lower: FLOAT, eb: FLOAT) {
    if *thr > x { *thr = x; }
    if masking_lower > 1.0 { *thr *= masking_lower; }
    if *thr > eb { *thr = eb; }
    if masking_lower < 1.0 { *thr *= masking_lower; }
    debug_assert!(*thr >= 0.0);
}

pub fn vbrpsy_compute_masking_s(gfc: &mut lame_internal_flags, fftenergy_s: &[[FLOAT; HBLKSIZE_s]],
    eb: &mut [FLOAT], thr: &mut [FLOAT], chn: i32, sblock: i32) {
    let gd = &gfc.cd_psy.as_ref().unwrap().s;
    let mut max = [0.0f32; CBANDS];
    let mut avg = [0.0f32; CBANDS];
    let mut mask_idx_s = [0u8; CBANDS];
    let mut j = 0;
    let npart = gd.npart as usize;
    for b in 0..npart {
        let (mut ebb, mut m) = (0.0f32, 0.0f32);
        let n = gd.numlines[b];
        for _ in 0..n {
            let el = fftenergy_s[sblock as usize][j];
            ebb += el;
            if m < el { m = el; }
            j += 1;
        }
        eb[b] = ebb;
        debug_assert!(ebb >= 0.0);
        max[b] = m;
        debug_assert!(n > 0);
        avg[b] = ebb*gd.rnumlines[b];
        debug_assert!(avg[b] >= 0.0);
    }
    debug_assert_eq!(npart as i32, gd.npart);
    debug_assert_eq!(j, 129);
    vbrpsy_calc_mask_index_s(gfc, &max, &avg, &mut mask_idx_s);
    let psv = &mut gfc.sv_psy;
    let c = chn as usize;
    j = 0;
    for b in 0..npart {
        let masking_lower = gd.masking_lower[b]*gfc.sv_qnt.masking_lower;
        let (ecb, avg_mask) = convolucion(gd, eb, &mask_idx_s, b, &mut j);
        thr[b] = ecb;
        psv.nb_s2[c][b] = psv.nb_s1[c][b];
        psv.nb_s1[c][b] = ecb;
        limitar_umbral(&mut thr[b], max[b]*gd.minval[b]*avg_mask, masking_lower, eb[b]);
    }
    eb[npart..CBANDS].fill(0.0);
    thr[npart..CBANDS].fill(0.0);
}

pub fn vbrpsy_compute_masking_l(gfc: &mut lame_internal_flags, fftenergy: &[FLOAT],
    eb_l: &mut [FLOAT], thr: &mut [FLOAT], chn: i32) {
    let gd = &gfc.cd_psy.as_ref().unwrap().l;
    let mut max = [0.0f32; CBANDS];
    let mut avg = [0.0f32; CBANDS];
    let mut mask_idx_l = [0u8; CBANDS+2];
    calc_energy(gd, fftenergy, eb_l, &mut max, &mut avg);
    calc_mask_index_l(gfc, &max, &avg, &mut mask_idx_l);
    let psv = &mut gfc.sv_psy;
    let c = chn as usize;
    let mut k = 0;
    let npart = gd.npart as usize;
    for b in 0..npart {
        let masking_lower = gd.masking_lower[b]*gfc.sv_qnt.masking_lower;
        let (ecb, avg_mask) = convolucion(gd, eb_l, &mask_idx_l, b, &mut k);
        let old = psv.blocktype_old[c & 1];
        if old == SHORT_TYPE {
            let limit = rpelev as FLOAT*psv.nb_l1[c][b];
            thr[b] = if limit > 0.0 { Min(ecb,limit) }
                else { Min(ecb as f64, eb_l[b] as f64*NS_PREECHO_ATT2) as FLOAT };
        } else {
            let mut limit2 = rpelev2 as FLOAT*psv.nb_l2[c][b];
            let mut limit1 = rpelev as FLOAT*psv.nb_l1[c][b];
            if limit2 <= 0.0 { limit2 = ecb; }
            if limit1 <= 0.0 { limit1 = ecb; }
            let limit = if old == NORM_TYPE { Min(limit1,limit2) } else { limit1 };
            thr[b] = Min(ecb,limit);
        }
        psv.nb_l2[c][b] = psv.nb_l1[c][b];
        psv.nb_l1[c][b] = ecb;
        limitar_umbral(&mut thr[b], max[b]*gd.minval[b]*avg_mask, masking_lower, eb_l[b]);
    }
    eb_l[npart..CBANDS].fill(0.0);
    thr[npart..CBANDS].fill(0.0);
}

pub fn vbrpsy_compute_block_type(cfg: &SessionConfig_t, uselongblock: &mut [i32]) {
    if cfg.short_blocks == short_block_coupled && !(uselongblock[0] != 0 && uselongblock[1] != 0) {
        uselongblock[..2].fill(0);
    }
    for chn in 0..cfg.channels_out as usize {
        if cfg.short_blocks == short_block_dispensed { uselongblock[chn] = 1; }
        if cfg.short_blocks == short_block_forced { uselongblock[chn] = 0; }
    }
}

pub fn vbrpsy_apply_block_type(psv: &mut PsyStateVar_t, nch: i32, uselongblock: &[i32],
    blocktype_d: &mut [i32]) {
    for chn in 0..nch as usize {
        let mut blocktype = NORM_TYPE;
        let old = &mut psv.blocktype_old[chn];
        if uselongblock[chn] != 0 {
            debug_assert_ne!(*old, START_TYPE);
            if *old == SHORT_TYPE { blocktype = STOP_TYPE; }
        } else {
            blocktype = SHORT_TYPE;
            if *old == NORM_TYPE { *old = START_TYPE; }
            if *old == STOP_TYPE { *old = SHORT_TYPE; }
        }
        blocktype_d[chn] = *old;
        *old = blocktype;
    }
}

// Umbrales M/S de Johnston y Ferreira, ICASSP 1992.
pub fn vbrpsy_compute_MS_thresholds(eb: &[[FLOAT; CBANDS]], thr: &mut [[FLOAT; CBANDS]],
    cb_mld: &[FLOAT], ath_cb: &[FLOAT], athlower: FLOAT, msfix: FLOAT, n: i32) {
    let msfix2 = msfix*2.0f32;
    for b in 0..n as usize {
        let (ebM, ebS) = (eb[2][b], eb[3][b]);
        let (thmL, thmR) = (thr[0][b], thr[1][b]);
        let (mut thmM, mut thmS) = (thr[2][b], thr[3][b]);
        let (mut rmid, mut rside) = if thmL <= 1.58f32*thmR && thmR <= 1.58f32*thmL {
            let tmp_m = Min(thmS, cb_mld[b]*ebS);
            let tmp_s = Min(thmM, cb_mld[b]*ebM);
            (Max(thmM,tmp_m), Max(thmS,tmp_s))
        } else {
            (thmM, thmS)
        };
        if msfix > 0.0 {
            let ath = ath_cb[b]*athlower;
            let thmLR = Min(Max(thmL,ath), Max(thmR,ath));
            thmM = Max(rmid,ath);
            thmS = Max(rside,ath);
            let thmMS = thmM+thmS;
            if thmMS > 0.0 && thmLR*msfix2 < thmMS {
                let f = thmLR*msfix2/thmMS;
                thmM *= f;
                thmS *= f;
                debug_assert!(thmMS > 0.0);
            }
            rmid = Min(thmM,rmid);
            rside = Min(thmS,rside);
        }
        if rmid > ebM { rmid = ebM; }
        if rside > ebS { rside = ebS; }
        thr[2][b] = rmid;
        thr[3][b] = rside;
    }
}

// El tipo definitivo del gránulo anterior depende de los ataques del actual.
pub fn L3psycho_anal_vbr(gfc: &mut lame_internal_flags, buffer: [&[sample_t]; 2], gr_out: i32,
    masking_ratio: &mut [[III_psy_ratio; 2]; 2], masking_MS_ratio: &mut [[III_psy_ratio; 2]; 2],
    percep_entropy: &mut [FLOAT; 2], percep_MS_entropy: &mut [FLOAT; 2],
    energy: &mut [FLOAT; 4], blocktype_d: &mut [i32; 2]) -> i32 {
    let cfg = gfc.cfg;
    let Some(ath) = gfc.ATH.as_ref() else { return LAME_INTERNALERROR as i32; };
    if gfc.cd_psy.is_none() || !(0..2).contains(&gr_out) || !(1..=2).contains(&cfg.channels_out)
        || buffer[..cfg.channels_out as usize].iter().any(|ch| ch.len() < BLKSIZE) {
        return LAME_INTERNALERROR as i32;
    }
    let mut fftenergy = [0.0; HBLKSIZE];
    let mut fftenergy_s = [[0.0; HBLKSIZE_s]; 3];
    let mut wsamp_L = [[0.0; BLKSIZE]; 2];
    let mut wsamp_S = [[[0.0; BLKSIZE_s]; 3]; 2];
    let mut eb = [[0.0; CBANDS]; 4];
    let mut thr = [[0.0; CBANDS]; 4];
    let mut sub_short_factor = [[0.0; 3]; 4];
    let pcfact = 0.6f32;
    let ath_factor = if cfg.msfix > 0.0 { cfg.ATH_offset_factor*ath.adjust_factor } else { 1.0 };
    let mut ns_attacks = [[0; 4]; 4];
    let mut uselongblock = [1; 2];
    let n_chn_psy = if cfg.mode == JOINT_STEREO { 4 } else { cfg.channels_out as usize };
    let last_thm = gfc.sv_psy.thm;
    vbrpsy_attack_detection(gfc, &buffer, gr_out, masking_ratio, masking_MS_ratio, energy,
        &mut sub_short_factor, &mut ns_attacks, &mut uselongblock);
    vbrpsy_compute_block_type(&cfg, &mut uselongblock);

    for chn in 0..n_chn_psy {
        let c = chn as i32;
        if let Err(e) = vbrpsy_compute_fft_l(gfc, &buffer, c, gr_out, &mut fftenergy,
            &mut wsamp_L[chn & 1..]) { return e as i32; }
        vbrpsy_compute_loudness_approximation_l(gfc, gr_out, c, &fftenergy);
        vbrpsy_compute_masking_l(gfc, &fftenergy, &mut eb[chn], &mut thr[chn], c);
    }
    if cfg.mode == JOINT_STEREO && uselongblock[0]+uselongblock[1] == 2 {
        let gdl = &gfc.cd_psy.as_ref().unwrap().l;
        vbrpsy_compute_MS_thresholds(&eb, &mut thr, &gdl.mld_cb, &gfc.ATH.as_ref().unwrap().cb_l,
            ath_factor, cfg.msfix, gdl.npart);
    }
    for chn in 0..n_chn_psy {
        convert_partition2scalefac_l(gfc, &eb[chn], &thr[chn], chn as i32);
        convert_partition2scalefac_l_to_s(gfc, &eb[chn], &thr[chn], chn as i32);
    }

    let force_short_block_calc = gfc.cd_psy.as_ref().unwrap().force_short_block_calc != 0;
    for sblock in 0..3 {
        for chn in 0..n_chn_psy {
            let ch01 = chn & 1;
            if uselongblock[ch01] != 0 && !force_short_block_calc {
                vbrpsy_skip_masking_s(gfc, chn as i32, sblock);
            } else {
                if let Err(e) = vbrpsy_compute_fft_s(gfc, &buffer, chn as i32, sblock,
                    &mut fftenergy_s, &mut wsamp_S[ch01..]) { return e as i32; }
                vbrpsy_compute_masking_s(gfc, &fftenergy_s, &mut eb[chn], &mut thr[chn],
                    chn as i32, sblock);
            }
        }
        if cfg.mode == JOINT_STEREO && uselongblock[0]+uselongblock[1] == 0 {
            let gds = &gfc.cd_psy.as_ref().unwrap().s;
            vbrpsy_compute_MS_thresholds(&eb, &mut thr, &gds.mld_cb, &gfc.ATH.as_ref().unwrap().cb_s,
                ath_factor, cfg.msfix, gds.npart);
        }
        for chn in 0..n_chn_psy {
            if uselongblock[chn & 1] == 0 || force_short_block_calc {
                convert_partition2scalefac_s(gfc, &eb[chn], &thr[chn], chn as i32, sblock);
            }
        }
    }

    // Control de preeco de los bloques cortos.
    let psv = &mut gfc.sv_psy;
    for chn in 0..n_chn_psy {
        let a = &ns_attacks[chn];
        for sb in 0..SBMAX_s {
            let mut new_thmm = [0.0; 3];
            for sblock in 0..3 {
                let mut thmm = (psv.thm[chn].s[sb][sblock] as f64*NS_PREECHO_ATT0) as FLOAT;
                let (mut t1, mut t2) = (thmm, thmm);
                let mut prev_thm = if sblock > 0 { new_thmm[sblock-1] } else { last_thm[chn].s[sb][2] };
                if a[sblock] >= 2 || a[sblock+1] == 1 {
                    t1 = NS_INTERP(prev_thm, thmm, (NS_PREECHO_ATT1*pcfact as f64) as FLOAT);
                }
                thmm = Min(t1,thmm);
                if a[sblock] == 1 {
                    t2 = NS_INTERP(prev_thm, thmm, (NS_PREECHO_ATT2*pcfact as f64) as FLOAT);
                } else if (sblock == 0 && psv.last_attacks[chn] == 3)
                    || (sblock > 0 && a[sblock-1] == 3) {
                    prev_thm = match sblock {
                        0 => last_thm[chn].s[sb][1],
                        1 => last_thm[chn].s[sb][2],
                        _ => new_thmm[0],
                    };
                    t2 = NS_INTERP(prev_thm, thmm, (NS_PREECHO_ATT2*pcfact as f64) as FLOAT);
                }
                thmm = Min(t1,thmm);
                thmm = Min(t2,thmm);
                thmm *= sub_short_factor[chn][sblock];
                new_thmm[sblock] = thmm;
            }
            psv.thm[chn].s[sb] = new_thmm;
        }
    }
    for chn in 0..n_chn_psy { psv.last_attacks[chn] = ns_attacks[chn][2]; }
    vbrpsy_apply_block_type(psv, cfg.channels_out, &uselongblock, blocktype_d);
    let gr = gr_out as usize;
    for chn in 0..n_chn_psy {
        let (ppe, short, mr) = if chn > 1 {
            (&mut percep_MS_entropy[chn-2], blocktype_d[0] == SHORT_TYPE || blocktype_d[1] == SHORT_TYPE,
                &masking_MS_ratio[gr][chn-2])
        } else {
            (&mut percep_entropy[chn], blocktype_d[chn] == SHORT_TYPE, &masking_ratio[gr][chn])
        };
        *ppe = if short { pecalc_s(mr, gfc.sv_qnt.masking_lower) }
            else { pecalc_l(mr, gfc.sv_qnt.masking_lower) };
    }
    0
}

pub fn s3_func(bark: FLOAT) -> FLOAT {
    let mut tempx = bark;
    if tempx >= 0.0 { tempx *= 3.0; }
    else { tempx = (tempx as f64*1.5) as FLOAT; }
    let x = if tempx >= 0.5 && tempx <= 2.5 {
        let temp = (tempx as f64-0.5) as FLOAT;
        (8.0*((temp*temp) as f64-2.0*temp as f64)) as FLOAT
    } else { 0.0 };
    tempx = (tempx as f64+0.474) as FLOAT;
    let tempy = (15.811389+7.5*tempx as f64-17.5*(1.0+(tempx*tempx) as f64).sqrt()) as FLOAT;
    if tempy <= -60.0 { return 0.0; }
    tempx = ((x+tempy) as f64*LN_TO_LOG10).exp() as FLOAT;
    (tempx as f64/0.6609193) as FLOAT
}

pub fn stereo_demask(f: f64) -> FLOAT {
    let arg = super::util::freq2bark(f as FLOAT) as f64;
    let arg = Min(arg,15.5)/15.5;
    10f64.powf(1.25*(1.0-(PI*arg).cos())-2.5) as FLOAT
}

pub fn init_numline(gd: &mut PsyConst_CB2SB_t, mut sfreq: FLOAT, fft_size: i32,
    mdct_size: i32, sbmax: i32, scalepos: &[i32]) {
    let mut b_frq = [0.0; CBANDS+1];
    let mdct_freq_frac = sfreq/(2.0f32*mdct_size as FLOAT);
    let deltafreq = fft_size as FLOAT/(2.0f32*mdct_size as FLOAT);
    let mut partition = [0i32; HBLKSIZE];
    sfreq /= fft_size as FLOAT;
    let mut j = 0i32;
    let mut ni = 0;
    for i in 0..CBANDS {
        let bark1 = super::util::freq2bark(sfreq*j as FLOAT);
        b_frq[i] = sfreq*j as FLOAT;
        let mut j2 = j;
        while ((super::util::freq2bark(sfreq*j2 as FLOAT)-bark1) as f64) < DELBARK && j2 <= fft_size/2 {
            j2 += 1;
        }
        let nl = j2-j;
        gd.numlines[i] = nl;
        gd.rnumlines[i] = if nl > 0 { 1.0f32/nl as FLOAT } else { 0.0 };
        ni = i+1;
        while j < j2 {
            debug_assert!(j < HBLKSIZE as i32);
            partition[j as usize] = i as i32;
            j += 1;
        }
        if j > fft_size/2 {
            j = fft_size/2;
            break;
        }
    }
    debug_assert!(ni < CBANDS);
    b_frq[ni] = sfreq*j as FLOAT;
    gd.n_sb = sbmax;
    gd.npart = ni as i32;
    j = 0;
    for i in 0..ni {
        let nl = gd.numlines[i];
        let freq = sfreq*(j+nl/2) as FLOAT;
        gd.mld_cb[i] = stereo_demask(freq as f64);
        j += nl;
    }
    gd.mld_cb[ni..].fill(1.0);
    for sfb in 0..sbmax as usize {
        let start = scalepos[sfb];
        let end = scalepos[sfb+1];
        let mut i1 = (0.5+deltafreq as f64*(start as f64-0.5)).floor() as i32;
        if i1 < 0 { i1 = 0; }
        let mut i2 = (0.5+deltafreq as f64*(end as f64-0.5)).floor() as i32;
        if i2 > fft_size/2 { i2 = fft_size/2; }
        let bo = partition[i2 as usize] as usize;
        gd.bm[sfb] = (partition[i1 as usize]+partition[i2 as usize])/2;
        gd.bo[sfb] = bo as i32;
        let f_tmp = mdct_freq_frac*end as FLOAT;
        let mut bo_w = (f_tmp-b_frq[bo])/(b_frq[bo+1]-b_frq[bo]);
        if bo_w < 0.0 { bo_w = 0.0; }
        else if bo_w > 1.0 { bo_w = 1.0; }
        gd.bo_weight[sfb] = bo_w;
        gd.mld[sfb] = stereo_demask((mdct_freq_frac*start as FLOAT) as f64);
    }
}

pub fn compute_bark_values(gd: &PsyConst_CB2SB_t, mut sfreq: FLOAT, fft_size: i32,
    bval: &mut [FLOAT], bval_width: &mut [FLOAT]) {
    let mut j = 0;
    sfreq /= fft_size as FLOAT;
    for k in 0..gd.npart as usize {
        let w = gd.numlines[k];
        let bark1 = super::util::freq2bark(sfreq*j as FLOAT);
        let bark2 = super::util::freq2bark(sfreq*(j+w-1) as FLOAT);
        bval[k] = (0.5*(bark1+bark2) as f64) as FLOAT;
        let bark1 = super::util::freq2bark((sfreq as f64*(j as f64-0.5)) as FLOAT);
        let bark2 = super::util::freq2bark((sfreq as f64*((j+w) as f64-0.5)) as FLOAT);
        bval_width[k] = bark2-bark1;
        j += w;
    }
}

pub fn init_s3_values(p: &mut Vec<FLOAT>, s3ind: &mut [[i32; 2]], npart: i32,
    bval: &[FLOAT], bval_width: &[FLOAT], norm: &[FLOAT]) -> i32 {
    let mut s3 = [[0.0f32; CBANDS]; CBANDS];
    let mut numberOfNoneZero = 0i32;
    let n = npart as usize;
    for i in 0..n {
        for j in 0..n {
            let v = s3_func(bval[i]-bval[j])*bval_width[j];
            s3[i][j] = v*norm[i];
        }
    }
    for i in 0..n {
        let mut j = 0;
        while j < n {
            if s3[i][j] > 0.0 { break; }
            j += 1;
        }
        s3ind[i][0] = j as i32;
        j = n-1;
        while j > 0 {
            if s3[i][j] > 0.0 { break; }
            j -= 1;
        }
        s3ind[i][1] = j as i32;
        numberOfNoneZero += s3ind[i][1]-s3ind[i][0]+1;
    }
    *p = Vec::new();
    if p.try_reserve_exact(numberOfNoneZero as usize).is_err() { return -1; }
    for i in 0..n {
        for j in s3ind[i][0]..=s3ind[i][1] { p.push(s3[i][j as usize]); }
    }
    0
}

fn bandas_vacias() -> PsyConst_CB2SB_t {
    PsyConst_CB2SB_t {
        masking_lower: [0.0; CBANDS], minval: [0.0; CBANDS], rnumlines: [0.0; CBANDS],
        mld_cb: [0.0; CBANDS], mld: [0.0; SBMAX_l], bo_weight: [0.0; SBMAX_l],
        attack_threshold: 0.0, s3ind: [[0; 2]; CBANDS], numlines: [0; CBANDS],
        bm: [0; SBMAX_l], bo: [0; SBMAX_l], npart: 0, n_sb: 0, s3: Vec::new(),
    }
}

fn normalizacion(bark: FLOAT, snr_a: FLOAT, snr_b: FLOAT) -> FLOAT {
    let (bvl_a, bvl_b) = (13.0f32, 24.0f32);
    let mut snr = snr_a as f64;
    if bark >= bvl_a {
        snr = (snr_b*(bark-bvl_a)/(bvl_b-bvl_a)
            + snr_a*(bvl_b-bark)/(bvl_b-bvl_a)) as f64;
    }
    10f64.powf(snr/10.0) as FLOAT
}

fn ath_banda(cfg: &SessionConfig_t, sfreq: FLOAT, size: usize, nl: i32, j: &mut i32) -> FLOAT {
    let mut x = FLOAT_MAX as f64;
    for _ in 0..nl {
        let freq = ((sfreq*(*j as FLOAT)) as f64/(1000.0*size as f64)) as FLOAT;
        let mut level = super::util::ATHformula(cfg, freq*1000.0)-20.0;
        level = 10f64.powf(0.1*level as f64) as FLOAT;
        level *= nl as FLOAT;
        if x > level as f64 { x = level as f64; }
        *j += 1;
    }
    x as FLOAT
}

fn minval_banda(mut x: f64, minval_low: FLOAT, samplerate_out: i32, nl: i32) -> FLOAT {
    if x > 6.0 { x = 30.0; }
    if x < minval_low as f64 { x = minval_low as f64; }
    if samplerate_out < 44000 { x = 30.0; }
    x -= 8.0;
    (10f64.powf(x/10.0)*nl as f64) as FLOAT
}

pub fn psymodel_init(gfp: &mut lame_global_flags) -> i32 {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return -1; };
    if gfc.cd_psy.is_some() { return 0; }
    let cfg = &gfc.cfg;
    let sfreq = cfg.samplerate_out as FLOAT;
    let minval_low = 0.0f32-cfg.minval;
    let Some(ath) = gfc.ATH.as_deref_mut() else { return -1; };
    if cfg.samplerate_out <= 0 || gfp.VBR_q > 9 { return -1; }
    let mut bval = [0.0; CBANDS];
    let mut bval_width = [0.0; CBANDS];
    let mut norm = [0.0; CBANDS];
    let gd = gfc.cd_psy.insert(Box::new(PsyConst_t {
        window: Box::new([0.0; BLKSIZE]), window_s: Box::new([0.0; BLKSIZE_s/2]),
        l: bandas_vacias(), s: bandas_vacias(), l_to_s: bandas_vacias(),
        attack_threshold: [0.0; 4], decay: 0.0, force_short_block_calc: gfp.experimentalZ,
    }));
    let psv = &mut gfc.sv_psy;
    psv.blocktype_old = [NORM_TYPE; 2];
    for i in 0..4 {
        psv.nb_l1[i].fill(1e20);
        psv.nb_l2[i].fill(1e20);
        psv.nb_s1[i].fill(1.0);
        psv.nb_s2[i].fill(1.0);
        psv.en[i].l.fill(1e20);
        psv.thm[i].l.fill(1e20);
        psv.en[i].s.fill([1e20; 3]);
        psv.thm[i].s.fill([1e20; 3]);
        psv.last_attacks[i] = 0;
        psv.last_en_subshort[i].fill(10.0);
    }
    psv.loudness_sq_save.fill(0.0);

    init_numline(&mut gd.l, sfreq, BLKSIZE as i32, 576, SBMAX_l as i32, &gfc.scalefac_band.l);
    debug_assert!(gd.l.npart < CBANDS as i32);
    compute_bark_values(&gd.l, sfreq, BLKSIZE as i32, &mut bval, &mut bval_width);
    for i in 0..gd.l.npart as usize {
        norm[i] = normalizacion(bval[i], 0.0, 0.0);
    }
    let rc = init_s3_values(&mut gd.l.s3, &mut gd.l.s3ind, gd.l.npart, &bval, &bval_width, &norm);
    if rc != 0 { return rc; }
    let mut j = 0;
    let xav = 10.0f32;
    for i in 0..gd.l.npart as usize {
        let nl = gd.l.numlines[i];
        ath.cb_l[i] = ath_banda(cfg, sfreq, BLKSIZE, nl, &mut j);
        let x = 20.0*((bval[i]/xav) as f64-1.0);
        gd.l.minval[i] = minval_banda(x, minval_low, cfg.samplerate_out, nl);
    }

    init_numline(&mut gd.s, sfreq, BLKSIZE_s as i32, 192, SBMAX_s as i32, &gfc.scalefac_band.s);
    debug_assert!(gd.s.npart < CBANDS as i32);
    compute_bark_values(&gd.s, sfreq, BLKSIZE_s as i32, &mut bval, &mut bval_width);
    j = 0;
    let xbv = 12.0f32;
    for i in 0..gd.s.npart as usize {
        norm[i] = normalizacion(bval[i], -8.25, -4.5);
        let nl = gd.s.numlines[i];
        ath.cb_s[i] = ath_banda(cfg, sfreq, BLKSIZE_s, nl, &mut j);
        let mut x = 7.0*((bval[i]/xbv) as f64-1.0);
        if bval[i] > xbv { x *= 1.0+(1.0+x).ln()*3.1; }
        if bval[i] < xbv { x *= 1.0+(1.0-x).ln()*2.3; }
        gd.s.minval[i] = minval_banda(x, minval_low, cfg.samplerate_out, nl);
    }
    let rc = init_s3_values(&mut gd.s.s3, &mut gd.s.s3ind, gd.s.npart, &bval, &bval_width, &norm);
    if rc != 0 { return rc; }

    init_mask_add_max_values();
    if let Err(e) = super::fft::init_fft(gfc) { return e as i32; }
    let Some(gd) = gfc.cd_psy.as_deref_mut() else { return -1; };
    let Some(ath) = gfc.ATH.as_deref_mut() else { return -1; };
    let cfg = &mut gfc.cfg;
    gd.decay = (-LOG10/(temporalmask_sustain_sec*sfreq as f64/192.0)).exp() as FLOAT;
    let mut msfix = NS_MSFIX as FLOAT;
    if cfg.use_safe_joint_stereo != 0 { msfix = 1.0; }
    if cfg.msfix.abs() > 0.0 { msfix = cfg.msfix; }
    cfg.msfix = msfix;
    for b in 0..gd.l.npart as usize {
        if gd.l.s3ind[b][1] > gd.l.npart-1 { gd.l.s3ind[b][1] = gd.l.npart-1; }
    }
    let frame_duration = 576.0*cfg.mode_gr as f64/sfreq as f64;
    ath.decay = 10f64.powf(-12.0/10.0*frame_duration) as FLOAT;
    ath.adjust_factor = 0.01;
    ath.adjust_limit = 1.0;
    debug_assert!(gd.l.bo[SBMAX_l-1] <= gd.l.npart);
    debug_assert!(gd.s.bo[SBMAX_s-1] <= gd.s.npart);
    if cfg.ATHtype != -1 {
        let freq_inc = cfg.samplerate_out as FLOAT/BLKSIZE as FLOAT;
        let mut eql_balance = 0.0f32;
        let mut freq = 0.0f32;
        for i in 0..BLKSIZE/2 {
            freq += freq_inc;
            ath.eql_w[i] = (1.0/10f64.powf((super::util::ATHformula(cfg, freq)/10.0f32) as f64)) as FLOAT;
            eql_balance += ath.eql_w[i];
        }
        eql_balance = (1.0/eql_balance as f64) as FLOAT;
        for i in (0..BLKSIZE/2).rev() { ath.eql_w[i] *= eql_balance; }
    }
    debug_assert_eq!(gd.s.numlines[..gd.s.npart as usize].iter().sum::<i32>(), 129);
    debug_assert_eq!(gd.l.numlines[..gd.l.npart as usize].iter().sum::<i32>(), 513);
    let mut x = gfp.attackthre;
    let mut y = gfp.attackthre_s;
    if x < 0.0 { x = NSATTACKTHRE as FLOAT; }
    if y < 0.0 { y = NSATTACKTHRE_S as FLOAT; }
    gd.attack_threshold = [x,x,x,y];

    const sk: [FLOAT; 11] = [-7.4,-7.4,-7.4,-9.5,-7.4,-6.1,-5.5,-4.7,-4.7,-4.7,-4.7];
    let sk_s = if gfp.VBR_q < 4 { sk[0] } else {
        let q = gfp.VBR_q as usize;
        sk[q]+gfp.VBR_q_frac*(sk[q]-sk[q+1])
    };
    let sk_l = sk_s;
    for (bandas, pendiente) in [(&mut gd.s, sk_s), (&mut gd.l, sk_l)] {
        for b in 0..bandas.npart {
            let m = (bandas.npart-b) as FLOAT/bandas.npart as FLOAT;
            bandas.masking_lower[b as usize] = 10f32.powf(pendiente*m*0.1f32);
        }
        bandas.masking_lower[bandas.npart as usize..].fill(1.0);
    }
    gd.l_to_s = gd.l.clone();
    init_numline(&mut gd.l_to_s, sfreq, BLKSIZE as i32, 192, SBMAX_s as i32, &gfc.scalefac_band.s);
    0
}
