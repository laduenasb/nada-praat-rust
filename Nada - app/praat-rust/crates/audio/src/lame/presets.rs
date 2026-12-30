// external/lame/presets.c (Praat 7.0.04)
/*
 * presets.c -- Apply presets
 *
 *	Copyright (c) 2002-2008 Gabriel Bouvigne
 *	Copyright (c) 2007-2012 Robert Hegemann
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
 * License along with this library; if not, write to the Free Software
 * Foundation, Inc., 59 Temple Place, Suite 330, Boston, MA 02111-1307, USA.
 */
//! Las tablas salen de presets.c con un script; de las dos variantes de VBR 6 y 7, la de #else, que es la que compila.
#![allow(non_snake_case, non_camel_case_types)]
use super::set_get::*;
use super::tipos::*;
use super::util::nearestBitrateFullIndex;

/// SET_OPTION y SET__OPTION de C: con enforce, o si el ajuste sigue en su valor por defecto.
macro_rules! SET_OPTION { ($gfp:ident, $enforce:ident, $pon:ident, $lee:ident, $val:expr, $def:expr) => {
    if $enforce != 0 || !(($lee($gfp) as f64 - $def as f64).abs() > 0.0) { let _ = $pon($gfp, $val); }
} }

#[derive(Clone, Copy)]
struct vbr_presets_t { vbr_q: i32, quant_comp: i32, quant_comp_s: i32, expY: i32, st_lrm: FLOAT, st_s: FLOAT, masking_adj: FLOAT, masking_adj_short: FLOAT, ath_lower: FLOAT, ath_curve: FLOAT, ath_sensitivity: FLOAT, interch: FLOAT, safejoint: i32, sfb21mod: i32, msfix: FLOAT, minval: FLOAT, ath_fixpoint: FLOAT }
#[allow(clippy::too_many_arguments)]
const fn fila(vbr_q: i32, quant_comp: i32, quant_comp_s: i32, expY: i32, st_lrm: FLOAT, st_s: FLOAT, masking_adj: FLOAT, masking_adj_short: FLOAT, ath_lower: FLOAT, ath_curve: FLOAT, ath_sensitivity: FLOAT, interch: FLOAT, safejoint: i32, sfb21mod: i32, msfix: FLOAT, minval: FLOAT, ath_fixpoint: FLOAT) -> vbr_presets_t { vbr_presets_t { vbr_q, quant_comp, quant_comp_s, expY, st_lrm, st_s, masking_adj, masking_adj_short, ath_lower, ath_curve, ath_sensitivity, interch, safejoint, sfb21mod, msfix, minval, ath_fixpoint } }

/* Switch mappings for VBR mode VBR_RH */
#[rustfmt::skip]
const VBR_OLD_SWITCH_MAP: [vbr_presets_t; 11] = [
    fila(0, 9, 9, 0, 5.20, 125.0, -4.2, -6.3, 4.8, 1.0, 0.0, 0.0, 2, 21, 0.97, 5.0, 100.0),
    fila(1, 9, 9, 0, 5.30, 125.0, -3.6, -5.6, 4.5, 1.5, 0.0, 0.0, 2, 21, 1.35, 5.0, 100.0),
    fila(2, 9, 9, 0, 5.60, 125.0, -2.2, -3.5, 2.8, 2.0, 0.0, 0.0, 2, 21, 1.49, 5.0, 100.0),
    fila(3, 9, 9, 1, 5.80, 130.0, -1.8, -2.8, 2.6, 3.0, -4.0, 0.0, 2, 20, 1.64, 5.0, 100.0),
    fila(4, 9, 9, 1, 6.00, 135.0, -0.7, -1.1, 1.1, 3.5, -8.0, 0.0, 2, 0, 1.79, 5.0, 100.0),
    fila(5, 9, 9, 1, 6.40, 140.0, 0.5, 0.4, -7.5, 4.0, -12.0, 0.0002, 0, 0, 1.95, 5.0, 100.0),
    fila(6, 9, 9, 1, 6.60, 145.0, 0.67, 0.65, -14.7, 6.5, -19.0, 0.0004, 0, 0, 2.30, 5.0, 100.0),
    fila(7, 9, 9, 1, 6.60, 145.0, 0.8, 0.75, -19.7, 8.0, -22.0, 0.0006, 0, 0, 2.70, 5.0, 100.0),
    fila(8, 9, 9, 1, 6.60, 145.0, 1.2, 1.15, -27.5, 10.0, -23.0, 0.0007, 0, 0, 0.0, 5.0, 100.0),
    fila(9, 9, 9, 1, 6.60, 145.0, 1.6, 1.6, -36.0, 11.0, -25.0, 0.0008, 0, 0, 0.0, 5.0, 100.0),
    fila(10, 9, 9, 1, 6.60, 145.0, 2.0, 2.0, -36.0, 12.0, -25.0, 0.0008, 0, 0, 0.0, 5.0, 100.0),
];

#[rustfmt::skip]
const VBR_MT_PSY_SWITCH_MAP: [vbr_presets_t; 11] = [
    fila(0, 9, 9, 0, 4.20, 25.0, -6.8, -6.8, 7.1, 1.0, 0.0, 0.0, 2, 31, 1.000, 5.0, 100.0),
    fila(1, 9, 9, 0, 4.20, 25.0, -4.8, -4.8, 5.4, 1.4, -1.0, 0.0, 2, 27, 1.122, 5.0, 98.0),
    fila(2, 9, 9, 0, 4.20, 25.0, -2.6, -2.6, 3.7, 2.0, -3.0, 0.0, 2, 23, 1.288, 5.0, 97.0),
    fila(3, 9, 9, 1, 4.20, 25.0, -1.6, -1.6, 2.0, 2.0, -5.0, 0.0, 2, 18, 1.479, 5.0, 96.0),
    fila(4, 9, 9, 1, 4.20, 25.0, -0.0, -0.0, 0.0, 2.0, -8.0, 0.0, 2, 12, 1.698, 5.0, 95.0),
    fila(5, 9, 9, 1, 4.20, 25.0, 1.3, 1.3, -6.0, 3.5, -11.0, 0.0, 2, 8, 1.950, 5.0, 94.2),
    fila(6, 9, 9, 1, 4.50, 100.0, 2.2, 2.3, -12.0, 6.0, -14.0, 0.0, 2, 4, 2.239, 3.0, 93.9),
    fila(7, 9, 9, 1, 4.80, 200.0, 2.7, 2.7, -18.0, 9.0, -17.0, 0.0, 2, 0, 2.570, 1.0, 93.6),
    fila(8, 9, 9, 1, 5.30, 300.0, 2.8, 2.8, -21.0, 10.0, -23.0, 0.0002, 0, 0, 2.951, 0.0, 93.3),
    fila(9, 9, 9, 1, 6.60, 300.0, 2.8, 2.8, -23.0, 11.0, -25.0, 0.0006, 0, 0, 3.388, 0.0, 93.3),
    fila(10, 9, 9, 1, 25.00, 300.0, 2.8, 2.8, -25.0, 12.0, -27.0, 0.0025, 0, 0, 3.500, 0.0, 93.3),
];

fn get_vbr_preset(v: vbr_mode) -> &'static [vbr_presets_t; 11] {
    match v { vbr_mtrh | vbr_mt => &VBR_MT_PSY_SWITCH_MAP, _ => &VBR_OLD_SWITCH_MAP }
}

fn apply_vbr_preset(gfp: &mut lame_global_flags, a: usize, enforce: i32) {
    let vbr_preset = get_vbr_preset(lame_get_VBR(gfp));
    let x = gfp.VBR_q_frac;
    let mut p = vbr_preset[a];
    let q = vbr_preset[a + 1];
    macro_rules! LERP { ($($m:ident)*) => { $(p.$m = p.$m + x * (q.$m - p.$m);)* } }
    LERP!(st_lrm st_s masking_adj masking_adj_short ath_lower ath_curve ath_sensitivity interch);
    p.sfb21mod = (p.sfb21mod as f32 + x * (q.sfb21mod - p.sfb21mod) as f32) as i32;
    LERP!(msfix minval ath_fixpoint);
    let set = p;
    let _ = lame_set_VBR_q(gfp, set.vbr_q);
    SET_OPTION!(gfp, enforce, lame_set_quant_comp, lame_get_quant_comp, set.quant_comp, -1);
    SET_OPTION!(gfp, enforce, lame_set_quant_comp_short, lame_get_quant_comp_short, set.quant_comp_s, -1);
    if set.expY != 0 { let _ = lame_set_experimentalY(gfp, set.expY); }
    SET_OPTION!(gfp, enforce, lame_set_short_threshold_lrm, lame_get_short_threshold_lrm, set.st_lrm, -1);
    SET_OPTION!(gfp, enforce, lame_set_short_threshold_s, lame_get_short_threshold_s, set.st_s, -1);
    SET_OPTION!(gfp, enforce, lame_set_maskingadjust, lame_get_maskingadjust, set.masking_adj, 0);
    SET_OPTION!(gfp, enforce, lame_set_maskingadjust_short, lame_get_maskingadjust_short, set.masking_adj_short, 0);
    if lame_get_VBR(gfp) == vbr_mt || lame_get_VBR(gfp) == vbr_mtrh { let _ = lame_set_ATHtype(gfp, 5); }
    SET_OPTION!(gfp, enforce, lame_set_ATHlower, lame_get_ATHlower, set.ath_lower, 0);
    SET_OPTION!(gfp, enforce, lame_set_ATHcurve, lame_get_ATHcurve, set.ath_curve, -1);
    SET_OPTION!(gfp, enforce, lame_set_athaa_sensitivity, lame_get_athaa_sensitivity, set.ath_sensitivity, 0);
    if set.interch > 0.0 { SET_OPTION!(gfp, enforce, lame_set_interChRatio, lame_get_interChRatio, set.interch, -1); }
    // parameters for which there is no proper set/get interface
    if set.safejoint > 0 { let v = lame_get_exp_nspsytune(gfp) | 2; let _ = lame_set_exp_nspsytune(gfp, v); }
    if set.sfb21mod > 0 {
        let nsp = lame_get_exp_nspsytune(gfp);
        if (nsp >> 20) & 63 == 0 { let _ = lame_set_exp_nspsytune(gfp, set.sfb21mod << 20 | nsp); }
    }
    SET_OPTION!(gfp, enforce, lame_set_msfix, lame_get_msfix, set.msfix as f64, -1);
    if enforce == 0 {
        gfp.VBR_q = a as i32;
        gfp.VBR_q_frac = x;
    }
    let x = (gfp.scale as f64).abs();
    let y = if x > 0.0 { 10.0 * x.log10() } else { 0.0 };
    if let Some(gfc) = gfp.internal_flags.as_deref_mut() {
        gfc.cfg.minval = set.minval;
        // take care of gain adjustments
        gfc.cfg.ATHfixpoint = (set.ath_fixpoint as f64 - y) as f32;
    }
}

#[derive(Clone, Copy)]
struct abr_presets_t { abr_kbps: i32, quant_comp: i32, quant_comp_s: i32, safejoint: i32, nsmsfix: FLOAT, st_lrm: FLOAT, st_s: FLOAT, scale: FLOAT, masking_adj: FLOAT, ath_lower: FLOAT, ath_curve: FLOAT, interch: FLOAT, sfscale: i32 }
#[allow(clippy::too_many_arguments)]
const fn fila_abr(abr_kbps: i32, quant_comp: i32, quant_comp_s: i32, safejoint: i32, nsmsfix: FLOAT, st_lrm: FLOAT, st_s: FLOAT, scale: FLOAT, masking_adj: FLOAT, ath_lower: FLOAT, ath_curve: FLOAT, interch: FLOAT, sfscale: i32) -> abr_presets_t { abr_presets_t { abr_kbps, quant_comp, quant_comp_s, safejoint, nsmsfix, st_lrm, st_s, scale, masking_adj, ath_lower, ath_curve, interch, sfscale } }

/* Switch mappings for ABR mode */
#[rustfmt::skip]
const ABR_SWITCH_MAP: [abr_presets_t; 17] = [
    fila_abr(8, 9, 9, 0, 0.0, 6.60, 145.0, 0.95, 0.0, -30.0, 11.0, 0.0012, 1),
    fila_abr(16, 9, 9, 0, 0.0, 6.60, 145.0, 0.95, 0.0, -25.0, 11.0, 0.0010, 1),
    fila_abr(24, 9, 9, 0, 0.0, 6.60, 145.0, 0.95, 0.0, -20.0, 11.0, 0.0010, 1),
    fila_abr(32, 9, 9, 0, 0.0, 6.60, 145.0, 0.95, 0.0, -15.0, 11.0, 0.0010, 1),
    fila_abr(40, 9, 9, 0, 0.0, 6.60, 145.0, 0.95, 0.0, -10.0, 11.0, 0.0009, 1),
    fila_abr(48, 9, 9, 0, 0.0, 6.60, 145.0, 0.95, 0.0, -10.0, 11.0, 0.0009, 1),
    fila_abr(56, 9, 9, 0, 0.0, 6.60, 145.0, 0.95, 0.0, -6.0, 11.0, 0.0008, 1),
    fila_abr(64, 9, 9, 0, 0.0, 6.60, 145.0, 0.95, 0.0, -2.0, 11.0, 0.0008, 1),
    fila_abr(80, 9, 9, 0, 0.0, 6.60, 145.0, 0.95, 0.0, 0.0, 8.0, 0.0007, 1),
    fila_abr(96, 9, 9, 0, 2.50, 6.60, 145.0, 0.95, 0.0, 1.0, 5.5, 0.0006, 1),
    fila_abr(112, 9, 9, 0, 2.25, 6.60, 145.0, 0.95, 0.0, 2.0, 4.5, 0.0005, 1),
    fila_abr(128, 9, 9, 0, 1.95, 6.40, 140.0, 0.95, 0.0, 3.0, 4.0, 0.0002, 1),
    fila_abr(160, 9, 9, 1, 1.79, 6.00, 135.0, 0.95, -2.0, 5.0, 3.5, 0.0, 1),
    fila_abr(192, 9, 9, 1, 1.49, 5.60, 125.0, 0.97, -4.0, 7.0, 3.0, 0.0, 0),
    fila_abr(224, 9, 9, 1, 1.25, 5.20, 125.0, 0.98, -6.0, 9.0, 2.0, 0.0, 0),
    fila_abr(256, 9, 9, 1, 0.97, 5.20, 125.0, 1.00, -8.0, 10.0, 1.0, 0.0, 0),
    fila_abr(320, 9, 9, 1, 0.90, 5.20, 125.0, 1.00, -10.0, 12.0, 0.0, 0.0, 0),
];

fn apply_abr_preset(gfp: &mut lame_global_flags, preset: i32, enforce: i32) -> i32 {
    // Variables for the ABR stuff
    let actual_bitrate = preset;
    let t = ABR_SWITCH_MAP[nearestBitrateFullIndex(preset as u16) as usize];
    let _ = lame_set_VBR(gfp, vbr_abr);
    let _ = lame_set_VBR_mean_bitrate_kbps(gfp, actual_bitrate);
    let k = Min(lame_get_VBR_mean_bitrate_kbps(gfp), 320); let _ = lame_set_VBR_mean_bitrate_kbps(gfp, k);
    let k = Max(lame_get_VBR_mean_bitrate_kbps(gfp), 8); let _ = lame_set_VBR_mean_bitrate_kbps(gfp, k);
    let k = lame_get_VBR_mean_bitrate_kbps(gfp); let _ = lame_set_brate(gfp, k);
    // parameters for which there is no proper set/get interface
    if t.safejoint > 0 { let v = lame_get_exp_nspsytune(gfp) | 2; let _ = lame_set_exp_nspsytune(gfp, v); }   // safejoint
    if t.sfscale > 0 { let _ = lame_set_sfscale(gfp, 1); }
    SET_OPTION!(gfp, enforce, lame_set_quant_comp, lame_get_quant_comp, t.quant_comp, -1);
    SET_OPTION!(gfp, enforce, lame_set_quant_comp_short, lame_get_quant_comp_short, t.quant_comp_s, -1);
    SET_OPTION!(gfp, enforce, lame_set_msfix, lame_get_msfix, t.nsmsfix as f64, -1);
    SET_OPTION!(gfp, enforce, lame_set_short_threshold_lrm, lame_get_short_threshold_lrm, t.st_lrm, -1);
    SET_OPTION!(gfp, enforce, lame_set_short_threshold_s, lame_get_short_threshold_s, t.st_s, -1);
    // ABR seems to have big problems with clipping, especially at low bitrates, so we compensate for that here by using a scale value depending on bitrate
    let e = lame_get_scale(gfp) * t.scale; let _ = lame_set_scale(gfp, e);
    SET_OPTION!(gfp, enforce, lame_set_maskingadjust, lame_get_maskingadjust, t.masking_adj, 0);
    let corto = (t.masking_adj as f64 * if t.masking_adj > 0.0 { 0.9 } else { 1.1 }) as f32;
    SET_OPTION!(gfp, enforce, lame_set_maskingadjust_short, lame_get_maskingadjust_short, corto, 0);
    SET_OPTION!(gfp, enforce, lame_set_ATHlower, lame_get_ATHlower, t.ath_lower, 0);
    SET_OPTION!(gfp, enforce, lame_set_ATHcurve, lame_get_ATHcurve, t.ath_curve, -1);
    SET_OPTION!(gfp, enforce, lame_set_interChRatio, lame_get_interChRatio, t.interch, -1);
    if let Some(gfc) = gfp.internal_flags.as_deref_mut() { gfc.cfg.minval = (5.0 * (t.abr_kbps as f64 / 320.0)) as FLOAT; }
    preset
}

pub fn apply_preset(gfp: &mut lame_global_flags, mut preset: i32, enforce: i32) -> i32 {
    // translate legacy presets
    const T: [(preset_mode, preset_mode); 7] = [(R3MIX, V3), (MEDIUM, V4), (MEDIUM_FAST, V4), (STANDARD, V2), (STANDARD_FAST, V2), (EXTREME, V0), (EXTREME_FAST, V0)];
    if preset == INSANE as i32 {
        preset = 320;
        gfp.preset = preset;
        let _ = apply_abr_preset(gfp, preset, enforce);
        let _ = lame_set_VBR(gfp, vbr_off);
        return preset;
    }
    if let Some(&(_, v)) = T.iter().find(|t| t.0 as i32 == preset) {
        preset = v as i32;
        let _ = lame_set_VBR(gfp, vbr_mtrh);
    }
    gfp.preset = preset;
    for (a, v) in [V0, V1, V2, V3, V4, V5, V6, V7, V8, V9].into_iter().enumerate() {
        if preset == v as i32 { apply_vbr_preset(gfp, a, enforce); return preset; }
    }
    if 8 <= preset && preset <= 320 { return apply_abr_preset(gfp, preset, enforce); }
    gfp.preset = 0;   // no corresponding preset found
    preset
}
