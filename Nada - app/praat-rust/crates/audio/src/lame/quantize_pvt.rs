// external/lame/quantize_pvt.c
/*
 *      quantize_pvt source file
 *
 *      Copyright (c) 1999-2002 Takehiro Tominaga
 *      Copyright (c) 2000-2012 Robert Hegemann
 *      Copyright (c) 2001 Naoki Shibata
 *      Copyright (c) 2002-2005 Gabriel Bouvigne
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
/* $Id: quantize_pvt.c,v 1.175 2017/09/06 15:07:30 robert Exp $ */
#![allow(non_snake_case, non_upper_case_globals)]
use super::tipos::*;
#[allow(unused_imports)]
use super::tables;
use std::sync::LazyLock;

const NSATHSCALE: i32 = 100;

// MPEG-2, sección 2.4.3.2. Índices de tabla, fila y columna.
pub static nr_of_sfb_block: [[[i32; 4]; 3]; 6] = [
    [[6,5,5,5], [9,9,9,9], [6,9,9,9]],
    [[6,5,7,3], [9,9,12,6], [6,9,12,6]],
    [[11,10,0,0], [18,18,0,0], [15,18,0,0]],
    [[7,7,7,0], [12,12,12,0], [6,15,12,0]],
    [[6,6,6,3], [12,9,9,6], [6,12,9,6]],
    [[8,8,5,0], [15,12,9,0], [6,18,9,0]],
];

// Tabla B.6, preénfasis de la capa III.
pub static pretab: [i32; SBMAX_l] = [
    0,0,0,0,0,0,0,0,0,0,0, 1,1,1,1,2,2,3,3,3,2,0
];

// MPEG-1 B.8 y MPEG-2 B.1. Las pseudobandas se inicializan a cero.
pub static sfBandIndex: [scalefac_struct; 9] = [
    scalefac_struct { // 22,05 kHz
        l: [0,6,12,18,24,30,36,44,54,66,80,96,116,140,168,200,238,284,336,396,464,522,576],
        s: [0,4,8,12,18,24,32,42,56,74,100,132,174,192],
        psfb21: [0; 7], psfb12: [0; 7],
    },
    scalefac_struct { // 24 kHz, 332 según la documentación
        l: [0,6,12,18,24,30,36,44,54,66,80,96,114,136,162,194,232,278,332,394,464,540,576],
        s: [0,4,8,12,18,26,36,48,62,80,104,136,180,192],
        psfb21: [0; 7], psfb12: [0; 7],
    },
    scalefac_struct { // 16 kHz
        l: [0,6,12,18,24,30,36,44,54,66,80,96,116,140,168,200,238,284,336,396,464,522,576],
        s: [0,4,8,12,18,26,36,48,62,80,104,134,174,192],
        psfb21: [0; 7], psfb12: [0; 7],
    },
    scalefac_struct { // 44,1 kHz
        l: [0,4,8,12,16,20,24,30,36,44,52,62,74,90,110,134,162,196,238,288,342,418,576],
        s: [0,4,8,12,16,22,30,40,52,66,84,106,136,192],
        psfb21: [0; 7], psfb12: [0; 7],
    },
    scalefac_struct { // 48 kHz
        l: [0,4,8,12,16,20,24,30,36,42,50,60,72,88,106,128,156,190,230,276,330,384,576],
        s: [0,4,8,12,16,22,28,38,50,64,80,100,126,192],
        psfb21: [0; 7], psfb12: [0; 7],
    },
    scalefac_struct { // 32 kHz
        l: [0,4,8,12,16,20,24,30,36,44,54,66,82,102,126,156,194,240,296,364,448,550,576],
        s: [0,4,8,12,16,22,30,42,58,78,104,138,180,192],
        psfb21: [0; 7], psfb12: [0; 7],
    },
    scalefac_struct { // MPEG-2.5, 11,025 kHz
        l: [0,6,12,18,24,30,36,44,54,66,80,96,116,140,168,200,238,284,336,396,464,522,576],
        s: [0/3,12/3,24/3,36/3,54/3,78/3,108/3,144/3,186/3,240/3,312/3,402/3,522/3,576/3],
        psfb21: [0; 7], psfb12: [0; 7],
    },
    scalefac_struct { // MPEG-2.5, 12 kHz
        l: [0,6,12,18,24,30,36,44,54,66,80,96,116,140,168,200,238,284,336,396,464,522,576],
        s: [0/3,12/3,24/3,36/3,54/3,78/3,108/3,144/3,186/3,240/3,312/3,402/3,522/3,576/3],
        psfb21: [0; 7], psfb12: [0; 7],
    },
    scalefac_struct { // MPEG-2.5, 8 kHz
        l: [0,12,24,36,48,60,72,88,108,132,160,192,232,280,336,400,476,566,568,570,572,574,576],
        s: [0/3,24/3,48/3,72/3,108/3,156/3,216/3,288/3,372/3,480/3,486/3,492/3,498/3,576/3],
        psfb21: [0; 7], psfb12: [0; 7],
    },
];

// Tablas globales compartidas, inicializadas una sola vez en iteration_init.
pub static pow43: LazyLock<[FLOAT; PRECALC_SIZE]> = LazyLock::new(|| {
    let mut a = [0.0; PRECALC_SIZE];
    for i in 1..PRECALC_SIZE {
        a[i] = (i as FLOAT as f64).powf(4.0 / 3.0) as FLOAT;
    }
    a
});
// TAKEHIRO_IEEE754_HACK definido: adj43asm en lugar de adj43.
pub static adj43asm: LazyLock<[FLOAT; PRECALC_SIZE]> = LazyLock::new(|| {
    let mut a = [0.0; PRECALC_SIZE];
    for i in 1..PRECALC_SIZE {
        a[i] = (i as f64 - 0.5 - (0.5f64 * (pow43[i - 1] + pow43[i]) as f64).powf(0.75)) as FLOAT;
    }
    a
});
pub static ipow20: LazyLock<[FLOAT; Q_MAX]> = LazyLock::new(|| {
    std::array::from_fn(|i| 2.0f64.powf((i as i32 - 210) as f64 * -0.1875) as FLOAT)
});
pub static pow20: LazyLock<[FLOAT; Q_MAX + Q_MAX2 + 1]> = LazyLock::new(|| {
    std::array::from_fn(|i| 2.0f64.powf((i as i32 - 210 - Q_MAX2 as i32) as f64 * 0.25) as FLOAT)
});

pub fn ATHmdct(cfg: &SessionConfig_t, f: FLOAT) -> FLOAT {
    let mut ath = super::util::ATHformula(cfg, f) as FLOAT;
    ath -= if cfg.ATHfixpoint > 0.0 { cfg.ATHfixpoint } else { NSATHSCALE as FLOAT };
    ath += cfg.ATH_offset_db;
    10.0f32.powf(ath * 0.1f32)
}

pub fn compute_ath(gfc: &mut lame_internal_flags) -> Result<(), lame_errorcodes_t> {
    let cfg = &gfc.cfg;
    let band = &gfc.scalefac_band;
    let ath = gfc.ATH.as_deref_mut().ok_or(LAME_INTERNALERROR)?;
    let samp_freq = cfg.samplerate_out as FLOAT;
    let minimo = |start: i32, end: i32, n: i32| {
        let mut v = FLOAT_MAX;
        for i in start..end {
            let freq = i as FLOAT * samp_freq / (2 * n) as FLOAT;
            v = Min(v, ATHmdct(cfg, freq));
        }
        v
    };
    for sfb in 0..SBMAX_l {
        ath.l[sfb] = minimo(band.l[sfb], band.l[sfb+1], 576);
    }
    for sfb in 0..PSFB21 {
        ath.psfb21[sfb] = minimo(band.psfb21[sfb], band.psfb21[sfb+1], 576);
    }
    for sfb in 0..SBMAX_s {
        ath.s[sfb] = minimo(band.s[sfb], band.s[sfb+1], 192);
        ath.s[sfb] *= band.s[sfb+1].wrapping_sub(band.s[sfb]) as FLOAT;
    }
    for sfb in 0..PSFB12 {
        ath.psfb12[sfb] = minimo(band.psfb12[sfb], band.psfb12[sfb+1], 192);
        ath.psfb12[sfb] *= band.s[13].wrapping_sub(band.s[12]) as FLOAT;
    }
    if cfg.noATH != 0 {
        ath.l.fill(1e-20);
        ath.psfb21.fill(1e-20);
        ath.s.fill(1e-20);
        ath.psfb12.fill(1e-20);
    }
    ath.floor = (10.0 * (ATHmdct(cfg, -1.0) as f64).log10()) as FLOAT;
    Ok(())
}

static payload_long: [[f32; 4]; 2] = [
    [-0.000, -0.000, -0.000, 0.000],
    [-0.500, -0.250, -0.025, 0.500],
];
static payload_short: [[f32; 4]; 2] = [
    [-0.000, -0.000, -0.000, 0.000],
    [-2.000, -1.000, -0.050, 0.500],
];

pub fn iteration_init(gfc: &mut lame_internal_flags) -> Result<(), lame_errorcodes_t> {
    if gfc.iteration_init_init == 0 {
        gfc.iteration_init_init = 1;
        gfc.l3_side.main_data_begin = 0;
        compute_ath(gfc)?;
        LazyLock::force(&pow43);
        LazyLock::force(&adj43asm);
        LazyLock::force(&ipow20);
        LazyLock::force(&pow20);
        super::takehiro::huffman_init(gfc);
        super::quantize::init_xrpow_core_init(gfc);

        let cfg = &gfc.cfg;
        let sel = 1;
        let db = [cfg.adjust_bass_db, cfg.adjust_alto_db, cfg.adjust_treble_db, cfg.adjust_sfb21_db];
        let mut i = 0;
        for (k, end) in [7, 14, 21, SBMAX_l].into_iter().enumerate() {
            let adjust = 10.0f32.powf((db[k] + payload_long[sel][k]) * 0.1f32);
            gfc.sv_qnt.longfact[i..end].fill(adjust);
            i = end;
        }
        i = 0;
        for (k, end) in [3, 7, 12, SBMAX_s].into_iter().enumerate() {
            let adjust = 10.0f32.powf((db[k] + payload_short[sel][k]) * 0.1f32);
            gfc.sv_qnt.shortfact[i..end].fill(adjust);
            i = end;
        }
    }
    Ok(())
}

// Reparto de bits según la entropía perceptual (mt 6/99, rh 8/01).
pub fn on_pe(gfc: &mut lame_internal_flags, pe: &[[FLOAT; 2]], targ_bits: &mut [i32],
             mean_bits: i32, gr: i32, cbr: i32) -> i32 {
    let mut extra_bits = 0i32;
    let mut tbits = 0i32;
    let mut add_bits = [0i32; 2];
    super::reservoir::ResvMaxBits(gfc, mean_bits, &mut tbits, &mut extra_bits, cbr);
    let max_bits = Min(tbits.wrapping_add(extra_bits), MAX_BITS_PER_GRANULE);
    let channels = gfc.cfg.channels_out;
    if !(0..=2).contains(&channels) || targ_bits.len() < channels as usize
        || (channels > 0 && gr as usize >= pe.len()) { return -1; }
    let mut bits = 0i32;
    for ch in 0..channels as usize {
        targ_bits[ch] = Min(MAX_BITS_PER_CHANNEL, tbits / channels);
        add_bits[ch] = ((targ_bits[ch] as FLOAT * pe[gr as usize][ch]) as f64 / 700.0
                        - targ_bits[ch] as f64) as i32;
        if add_bits[ch] > mean_bits.wrapping_mul(3) / 4 {
            add_bits[ch] = mean_bits.wrapping_mul(3) / 4;
        }
        if add_bits[ch] < 0 { add_bits[ch] = 0; }
        if add_bits[ch].wrapping_add(targ_bits[ch]) > MAX_BITS_PER_CHANNEL {
            add_bits[ch] = Max(0, MAX_BITS_PER_CHANNEL.wrapping_sub(targ_bits[ch]));
        }
        bits = bits.wrapping_add(add_bits[ch]);
    }
    if bits > extra_bits && bits > 0 {
        for ch in 0..channels as usize {
            add_bits[ch] = extra_bits.wrapping_mul(add_bits[ch]) / bits;
        }
    }
    for ch in 0..channels as usize {
        targ_bits[ch] = targ_bits[ch].wrapping_add(add_bits[ch]);
        extra_bits = extra_bits.wrapping_sub(add_bits[ch]);
    }
    bits = 0;
    for ch in 0..channels as usize {
        bits = bits.wrapping_add(targ_bits[ch]);
    }
    if bits > MAX_BITS_PER_GRANULE {
        let mut sum = 0i32;
        for ch in 0..channels as usize {
            targ_bits[ch] = targ_bits[ch].wrapping_mul(MAX_BITS_PER_GRANULE) / bits;
            sum = sum.wrapping_add(targ_bits[ch]);
        }
        if sum > MAX_BITS_PER_GRANULE { return -1; }
    }
    max_bits
}

pub fn reduce_side(targ_bits: &mut [i32], ms_ener_ratio: FLOAT, mean_bits: i32,
                   max_bits: i32) -> Result<(), lame_errorcodes_t> {
    if targ_bits.len() < 2 || max_bits > MAX_BITS_PER_GRANULE
        || targ_bits[0].wrapping_add(targ_bits[1]) > MAX_BITS_PER_GRANULE {
        return Err(LAME_INTERNALERROR);
    }
    let mut fac = (0.33 * (0.5 - ms_ener_ratio as f64) / 0.5) as FLOAT;
    if fac < 0.0 { fac = 0.0; }
    if fac > 0.5 { fac = 0.5; }
    let mut move_bits = (fac as f64 * 0.5 * targ_bits[0].wrapping_add(targ_bits[1]) as f64) as i32;
    if move_bits > MAX_BITS_PER_CHANNEL.wrapping_sub(targ_bits[0]) {
        move_bits = MAX_BITS_PER_CHANNEL.wrapping_sub(targ_bits[0]);
    }
    if move_bits < 0 { move_bits = 0; }
    if targ_bits[1] >= 125 {
        if targ_bits[1].wrapping_sub(move_bits) > 125 {
            if targ_bits[0] < mean_bits {
                targ_bits[0] = targ_bits[0].wrapping_add(move_bits);
            }
            targ_bits[1] = targ_bits[1].wrapping_sub(move_bits);
        } else {
            targ_bits[0] = targ_bits[0].wrapping_add(targ_bits[1] - 125);
            targ_bits[1] = 125;
        }
    }
    move_bits = targ_bits[0].wrapping_add(targ_bits[1]);
    if move_bits > max_bits {
        if move_bits == 0 { return Err(LAME_INTERNALERROR); }
        targ_bits[0] = max_bits.wrapping_mul(targ_bits[0]).wrapping_div(move_bits);
        targ_bits[1] = max_bits.wrapping_mul(targ_bits[1]).wrapping_div(move_bits);
    }
    if targ_bits[0] > MAX_BITS_PER_CHANNEL || targ_bits[1] > MAX_BITS_PER_CHANNEL
        || targ_bits[0].wrapping_add(targ_bits[1]) > MAX_BITS_PER_GRANULE {
        return Err(LAME_INTERNALERROR);
    }
    Ok(())
}

// Robert Hegemann, 2001-04-27. Conserva el piso de ruido original.
pub fn athAdjust(a: FLOAT, x: FLOAT, athFloor: FLOAT, ATHfixpoint: f32) -> FLOAT {
    let o = 90.30873362f32;
    let p = if ATHfixpoint < 1.0 { 94.82444863f32 } else { ATHfixpoint };
    let mut u = FAST_LOG10_X(x as f64, 10.0) as FLOAT;
    let v = a * a;
    let mut w = 0.0f32;
    u -= athFloor;
    if v > 1e-20f32 {
        w = (1.0 + FAST_LOG10_X(v as f64, (10.0f32 / o) as f64)) as FLOAT;
    }
    if w < 0.0 { w = 0.0; }
    u *= w;
    u += athFloor + o - p;
    10.0f32.powf(0.1f32 * u)
}

// Las dos clases de bloque acumulan en el mismo orden y con el mismo epsilon.
pub fn calc_xmin(gfc: &lame_internal_flags, ratio: &III_psy_ratio,
                 cod_info: &mut gr_info, pxmin: &mut [FLOAT]) -> i32 {
    let cfg = &gfc.cfg;
    let Some(ath) = gfc.ATH.as_deref() else { return -1 };
    let xr = &cod_info.xr;
    let mut j = 0usize;
    let mut ath_over = 0;
    let mut banda = |width: i32, umbral: FLOAT, e: FLOAT, thm: FLOAT, factor: FLOAT| {
        let rh1 = umbral / width as FLOAT;
        let mut rh2 = f64::EPSILON as FLOAT;
        let mut en0 = 0.0f32;
        for _ in 0..width {
            let xa = *xr.get(j)?;
            j += 1;
            let x2 = xa * xa;
            en0 += x2;
            rh2 += if x2 < rh1 { x2 } else { rh1 };
        }
        if en0 > umbral { ath_over += 1; }
        let mut xmin = if en0 < umbral { en0 } else if rh2 < umbral { umbral } else { rh2 };
        if e > 1e-12f32 {
            let mut x = en0 * thm / e;
            x *= factor;
            if xmin < x { xmin = x; }
        }
        xmin = Max(xmin as f64, f64::EPSILON) as FLOAT;
        Some((xmin, (en0 > xmin + 1e-14f32) as i8))
    };
    let mut gsfb = 0usize;
    while (gsfb as i32) < cod_info.psy_lmax {
        if gsfb >= SBMAX_l || gsfb >= pxmin.len() { return -1; }
        let factor = gfc.sv_qnt.longfact[gsfb];
        let mut xmin = athAdjust(ath.adjust_factor, ath.l[gsfb], ath.floor, cfg.ATHfixpoint);
        xmin *= factor;
        let Some((valor, corte)) = banda(cod_info.width[gsfb], xmin, ratio.en.l[gsfb],
                                        ratio.thm.l[gsfb], factor) else { return -1 };
        cod_info.energy_above_cutoff[gsfb] = corte;
        pxmin[gsfb] = valor;
        gsfb += 1;
    }

    let mut max_nonzero = 0i32;
    for k in (1..=575).rev() {
        if (xr[k] as f64).abs() > 1e-12f32 as f64 {
            max_nonzero = k as i32;
            break;
        }
    }
    if cod_info.block_type != SHORT_TYPE {
        max_nonzero |= 1;
    } else {
        max_nonzero = max_nonzero / 6 * 6 + 5;
    }
    if gfc.sv_qnt.sfb21_extra == 0 && cfg.samplerate_out < 44000 {
        let (sfb_l, sfb_s) = if cfg.samplerate_out <= 8000 { (17, 9) } else { (21, 12) };
        let limit = if cod_info.block_type != SHORT_TYPE {
            gfc.scalefac_band.l[sfb_l].wrapping_sub(1)
        } else {
            gfc.scalefac_band.s[sfb_s].wrapping_mul(3).wrapping_sub(1)
        };
        if max_nonzero > limit { max_nonzero = limit; }
    }
    cod_info.max_nonzero_coeff = max_nonzero;

    let mut sfb = cod_info.sfb_smin as usize;
    while (gsfb as i32) < cod_info.psymax {
        if sfb >= SBMAX_s || gsfb + 3 > SFBMAX || gsfb + 3 > pxmin.len() { return -1; }
        let factor = gfc.sv_qnt.shortfact[sfb];
        let mut tmpATH = athAdjust(ath.adjust_factor, ath.s[sfb], ath.floor, cfg.ATHfixpoint);
        tmpATH *= factor;
        let width = cod_info.width[gsfb];
        for b in 0..3 {
            let Some((valor, corte)) = banda(width, tmpATH, ratio.en.s[sfb][b],
                                            ratio.thm.s[sfb][b], factor) else { return -1 };
            cod_info.energy_above_cutoff[gsfb+b] = corte;
            pxmin[gsfb+b] = valor;
        }
        if cfg.use_temporal_masking_effect != 0 {
            for i in gsfb..gsfb+2 {
                if pxmin[i] > pxmin[i+1] {
                    let Some(psy) = gfc.cd_psy.as_deref() else { return -1 };
                    pxmin[i+1] += (pxmin[i] - pxmin[i+1]) * psy.decay;
                }
            }
        }
        sfb += 1;
        gsfb += 3;
    }
    ath_over
}

pub fn calc_noise_core_c(cod_info: &gr_info, startline: &mut i32, l: i32, step: FLOAT) -> FLOAT {
    let mut noise = 0.0f32;
    let mut j = *startline;
    let ix = &cod_info.l3_enc;
    if l < 0 || (l > 0 && (j < 0 || j as i64 + 2 * l as i64 > 576)) { return -1.0; }
    // La región se elige una sola vez para todas las parejas de la banda.
    if j > cod_info.count1 {
        for _ in 0..l {
            for _ in 0..2 {
                let temp = cod_info.xr[j as usize];
                j += 1;
                noise += temp * temp;
            }
        }
    } else if j > cod_info.big_values {
        let ix01 = [0.0, step];
        for _ in 0..l {
            for _ in 0..2 {
                let Some(&v) = ix01.get(ix[j as usize] as usize) else { return -1.0 };
                let temp = ((cod_info.xr[j as usize] as f64).abs() - v as f64) as FLOAT;
                j += 1;
                noise += temp * temp;
            }
        }
    } else {
        for _ in 0..l {
            for _ in 0..2 {
                let Some(&v) = pow43.get(ix[j as usize] as usize) else { return -1.0 };
                let temp = ((cod_info.xr[j as usize] as f64).abs() - (v * step) as f64) as FLOAT;
                j += 1;
                noise += temp * temp;
            }
        }
    }
    *startline = j;
    noise
}

pub fn calc_noise(cod_info: &gr_info, l3_xmin: &[FLOAT], distort: &mut [FLOAT],
                  res: &mut calc_noise_result, mut prev_noise: Option<&mut calc_noise_data>) -> i32 {
    let mut over = 0;
    let mut over_noise_db = 0.0f32;
    let mut tot_noise_db = 0.0f32;
    let mut max_noise = -20.0f32;
    let mut j = 0i32;
    res.over_SSD = 0;
    for sfb in 0..cod_info.psymax.max(0) as usize {
        if sfb >= SFBMAX || sfb >= l3_xmin.len() || sfb >= distort.len() { return -1; }
        let pre = if cod_info.preflag != 0 {
            let Some(&p) = pretab.get(sfb) else { return -1 };
            p
        } else { 0 };
        let Some(&gain) = cod_info.subblock_gain.get(cod_info.window[sfb] as usize) else { return -1 };
        let s = cod_info.global_gain.wrapping_sub(cod_info.scalefac[sfb].wrapping_add(pre)
            .wrapping_shl(cod_info.scalefac_scale.wrapping_add(1) as u32))
            .wrapping_sub(gain.wrapping_mul(8));
        let r_l3_xmin = 1.0f32 / l3_xmin[sfb];
        let distort_;
        let mut noise;
        if let Some(prev) = prev_noise.as_deref().filter(|p| p.step[sfb] == s) {
            j = j.wrapping_add(cod_info.width[sfb]);
            distort_ = r_l3_xmin * prev.noise[sfb];
            noise = prev.noise_log[sfb];
        } else {
            let Some(step) = POW20(&pow20, s) else { return -1 };
            let mut l = cod_info.width[sfb] >> 1;
            if j.wrapping_add(cod_info.width[sfb]) > cod_info.max_nonzero_coeff {
                let usefullsize = cod_info.max_nonzero_coeff.wrapping_sub(j).wrapping_add(1);
                l = if usefullsize > 0 { usefullsize >> 1 } else { 0 };
            }
            noise = calc_noise_core_c(cod_info, &mut j, l, step);
            if noise < 0.0 { return -1; }
            if let Some(prev) = prev_noise.as_deref_mut() {
                prev.step[sfb] = s;
                prev.noise[sfb] = noise;
            }
            distort_ = r_l3_xmin * noise;
            noise = FAST_LOG10(Max(distort_, 1e-20f32) as f64) as FLOAT;
            if let Some(prev) = prev_noise.as_deref_mut() {
                prev.noise_log[sfb] = noise;
            }
        }
        distort[sfb] = distort_;
        if let Some(prev) = prev_noise.as_deref_mut() {
            prev.global_gain = cod_info.global_gain;
        }
        tot_noise_db += noise;
        if noise > 0.0 {
            let tmp = Max(((noise * 10.0f32) as f64 + 0.5) as i32, 1);
            res.over_SSD = res.over_SSD.wrapping_add(tmp.wrapping_mul(tmp));
            over += 1;
            over_noise_db += noise;
        }
        max_noise = Max(max_noise, noise);
    }
    res.over_count = over;
    res.tot_noise = tot_noise_db;
    res.over_noise = over_noise_db;
    res.max_noise = max_noise;
    over
}

// set_pinfo y set_frame_pinfo (Mark Taylor y Robert Hegemann, 2000)
// pertenecen al análisis gráfico excluido de esta compilación.
