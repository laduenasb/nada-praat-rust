// external/lame/encoder.c (Praat 7.0.04)
/*
 *      LAME MP3 encoding engine
 *
 *      Copyright (c) 1999 Mark Taylor
 *      Copyright (c) 2000-2002 Takehiro Tominaga
 *      Copyright (c) 2000-2011 Robert Hegemann
 *      Copyright (c) 2001 Gabriel Bouvigne
 *      Copyright (c) 2001 John Dahlstrom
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
//! Sin análisis gráfico (cfg.analysis siempre va con pinfo nulo en Praat): se omiten esas dos ramas y set_frame_pinfo.
#![allow(non_snake_case)]
use super::bitstream::{copy_buffer, format_bitstream};
use super::newmdct::mdct_sub48;
use super::quantize::{ABR_iteration_loop, CBR_iteration_loop, VBR_new_iteration_loop, VBR_old_iteration_loop};
use super::tipos::*;

/* auto-adjust of ATH, useful for low volume. Gabriel Bouvigne 3 feb 2001
   modifies some values in gfc.ATH (gfc.ATH.adjust_factor) */
fn adjust_ATH(gfc: &mut lame_internal_flags) {
    let Some(ATH) = gfc.ATH.as_deref_mut() else { return };
    if ATH.use_adjust == 0 { ATH.adjust_factor = 1.0; return; }   // no adjustment
    // jd - 2001 mar 12, 27, jun 30. loudness based on equal loudness curve; use granule with maximum combined loudness
    let l = &gfc.ov_psy.loudness_sq;
    let mut max_pow = l[0][0];
    let mut gr2_max = l[1][0];
    if gfc.cfg.channels_out == 2 { max_pow += l[0][1]; gr2_max += l[1][1]; }
    else { max_pow += max_pow; gr2_max += gr2_max; }
    if gfc.cfg.mode_gr == 2 { max_pow = Max(max_pow, gr2_max); }
    max_pow = (max_pow as f64 * 0.5) as FLOAT;   // max_pow approaches 1.0 for full band noise
    // jd - 2001 mar 31, jun 30: user tuning of ATH adjustment region
    max_pow *= ATH.aa_sensitivity_p;
    /* adjust ATH depending on range of maximum value */
    if max_pow as f64 > 0.03125 {
        if ATH.adjust_factor as f64 >= 1.0 { ATH.adjust_factor = 1.0; }
        else if ATH.adjust_factor < ATH.adjust_limit { ATH.adjust_factor = ATH.adjust_limit; }   // preceding frame has lower ATH adjust
        ATH.adjust_limit = 1.0;
    } else {   // adjustment curve; about 32 dB maximum adjust (0.000625)
        let adj_lim_new = (31.98 * max_pow as f64 + 0.000625) as FLOAT;
        if ATH.adjust_factor >= adj_lim_new {   // descend gradually
            ATH.adjust_factor = (ATH.adjust_factor as f64 * (adj_lim_new as f64 * 0.075 + 0.925)) as FLOAT;
            if ATH.adjust_factor < adj_lim_new { ATH.adjust_factor = adj_lim_new; }   // stop descent
        } else if ATH.adjust_limit >= adj_lim_new { ATH.adjust_factor = adj_lim_new; }   // ascend
        else if ATH.adjust_factor < ATH.adjust_limit { ATH.adjust_factor = ATH.adjust_limit; }   // preceding frame has lower ATH adjust; ascend only to that
        ATH.adjust_limit = adj_lim_new;
    }
}

// some simple statistics: bitrate index 0: free bitrate -> not used in VBR mode; bitrate index, kbps: 1..14; 15 forbidden -> used for total sums
fn updateStats(gfc: &mut lame_internal_flags) {
    let eov = &mut gfc.ov_enc;
    debug_assert!(0 <= eov.bitrate_index && eov.bitrate_index < 16);
    debug_assert!(0 <= eov.mode_ext && eov.mode_ext < 4);
    let b = eov.bitrate_index as usize;
    // count bitrate indices
    eov.bitrate_channelmode_hist[b][4] += 1;
    eov.bitrate_channelmode_hist[15][4] += 1;
    // count 'em for every mode extension in case of 2 channel encoding
    if gfc.cfg.channels_out == 2 {
        eov.bitrate_channelmode_hist[b][eov.mode_ext as usize] += 1;
        eov.bitrate_channelmode_hist[15][eov.mode_ext as usize] += 1;
    }
    for gr in 0..gfc.cfg.mode_gr as usize {
        for ch in 0..gfc.cfg.channels_out as usize {
            let g = &gfc.l3_side.tt[gr][ch];
            let bt = if g.mixed_block_flag != 0 { 4 } else { g.block_type as usize };
            for f in [b, 15] { eov.bitrate_blocktype_hist[f][bt] += 1; eov.bitrate_blocktype_hist[f][5] += 1; }
        }
    }
}

fn lame_encode_frame_init(gfc: &mut lame_internal_flags, inbuf: [&[sample_t]; 2]) -> Result<(), lame_errorcodes_t> {
    if gfc.lame_encode_frame_init == 0 {
        // prime the MDCT/polyphase filterbank with a short block
        let mut primebuff = [[0.0 as sample_t; 286 + 1152 + 576]; 2];
        let mode_gr = gfc.cfg.mode_gr as usize;
        let framesize = 576 * mode_gr;
        gfc.lame_encode_frame_init = 1;
        let fin = 286 + 576 * (1 + mode_gr);
        for ch in 0..Min(gfc.cfg.channels_out, 2) as usize {
            primebuff[ch][framesize..fin].copy_from_slice(&inbuf[ch][..fin - framesize]);
        }
        // polyphase filtering / mdct
        for gr in 0..mode_gr { for ch in 0..gfc.cfg.channels_out as usize { gfc.l3_side.tt[gr][ch].block_type = SHORT_TYPE; } }
        mdct_sub48(gfc, &primebuff[0], &primebuff[1])?;
        // check FFT will not use a negative starting offset; check if we have enough data for FFT and for polyphase filterbank
        debug_assert!(gfc.sv_enc.mf_size as usize >= BLKSIZE + framesize - FFTOFFSET);
        debug_assert!(gfc.sv_enc.mf_size as usize >= 512 + framesize - 32);
    }
    Ok(())
}

/* encodeframe(). Layer 3: encode a single frame.
   lame_encode_frame():
                       gr 0            gr 1
   inbuf:           |--------------|--------------|--------------|
   Polyphase (18 windows, each shifted 32), MDCT, FFT's and psychoacoustics: see encoder.c for the diagram. */
pub fn lame_encode_mp3_frame(gfc: &mut lame_internal_flags, inbuf_l: &[sample_t], inbuf_r: &[sample_t],
                             mp3buf: &mut [u8], mp3buf_size: i32) -> Result<i32, lame_errorcodes_t> {
    let cfg = gfc.cfg;
    let (mode_gr, canales) = (cfg.mode_gr as usize, cfg.channels_out as usize);
    let mut masking_LR = [[III_psy_ratio::nuevo(); 2]; 2];   // LR masking & energy
    let mut masking_MS = [[III_psy_ratio::nuevo(); 2]; 2];   // MS masking & energy
    let inbuf = [inbuf_l, inbuf_r];
    let mut tot_ener = [[0.0 as FLOAT; 4]; 2];
    let mut ms_ener_ratio: [FLOAT; 2] = [0.5, 0.5];
    let mut pe = [[0.0 as FLOAT; 2]; 2];
    let mut pe_MS = [[0.0 as FLOAT; 2]; 2];
    if gfc.lame_encode_frame_init == 0 { lame_encode_frame_init(gfc, inbuf)?; }   // first run?

    /********************** padding *****************************/
    // padding method as described in "MPEG-Layer3 / Bitstream Syntax and Decoding" by Martin Sieler, Ralph Sperschneider. Robert Hegemann 2000-06-22
    gfc.ov_enc.padding = FALSE;
    gfc.sv_enc.slot_lag -= gfc.sv_enc.frac_SpF;
    if gfc.sv_enc.slot_lag < 0 {
        gfc.sv_enc.slot_lag += cfg.samplerate_out;
        gfc.ov_enc.padding = TRUE;
    }

    /****************************************
    *   Stage 1: psychoacoustic model       *
    ****************************************/
    {
        // psychoacoustic model: psy model has a 1 granule (576) delay that we must compensate for (mt 6/99).
        let mut blocktype = [0; 2];
        for gr in 0..mode_gr {
            let bufp = std::array::from_fn(|ch| if ch < canales { &inbuf[ch][576 + gr * 576 - FFTOFFSET..] } else { &[][..] });
            let ret = super::psymodel::L3psycho_anal_vbr(gfc, bufp, gr as i32, &mut masking_LR, &mut masking_MS,
                                                         &mut pe[gr], &mut pe_MS[gr], &mut tot_ener[gr], &mut blocktype);
            if ret != 0 { return Ok(-4); }
            if cfg.mode == JOINT_STEREO {
                ms_ener_ratio[gr] = tot_ener[gr][2] + tot_ener[gr][3];
                if ms_ener_ratio[gr] > 0.0 { ms_ener_ratio[gr] = tot_ener[gr][3] / ms_ener_ratio[gr]; }
            }
            // block type flags
            for ch in 0..canales {
                gfc.l3_side.tt[gr][ch].block_type = blocktype[ch];
                gfc.l3_side.tt[gr][ch].mixed_block_flag = 0;
            }
        }
    }
    // auto-adjust of ATH, useful for low volume
    adjust_ATH(gfc);

    /****************************************
    *   Stage 2: MDCT                       *
    ****************************************/
    mdct_sub48(gfc, inbuf[0], inbuf[1])?;

    /****************************************
    *   Stage 3: MS/LR decision             *
    ****************************************/
    // Here will be selected MS or LR coding of the 2 stereo channels
    gfc.ov_enc.mode_ext = MPG_MD_LR_LR as i32;
    if cfg.force_ms != 0 { gfc.ov_enc.mode_ext = MPG_MD_MS_LR as i32; }
    else if cfg.mode == JOINT_STEREO {
        /* ms_ratio = is scaled, for historical reasons, to look like a ratio of side_channel / total.
           0 = signal is 100% mono; .5 = L & R uncorrelated */
        let (mut sum_pe_MS, mut sum_pe_LR): (FLOAT, FLOAT) = (0.0, 0.0);
        for gr in 0..mode_gr { for ch in 0..canales { sum_pe_MS += pe_MS[gr][ch]; sum_pe_LR += pe[gr][ch]; } }
        // based on PE: M/S coding would not use much more bits than L/R
        if sum_pe_MS as f64 <= 1.00 * sum_pe_LR as f64 {
            let (gi0, gi1) = (&gfc.l3_side.tt[0], &gfc.l3_side.tt[mode_gr - 1]);
            if gi0[0].block_type == gi0[1].block_type && gi1[0].block_type == gi1[1].block_type { gfc.ov_enc.mode_ext = MPG_MD_MS_LR as i32; }
        }
    }
    // bit and noise allocation
    let (masking, pe_use) = if gfc.ov_enc.mode_ext == MPG_MD_MS_LR as i32 { (&masking_MS, &mut pe_MS) } else { (&masking_LR, &mut pe) };

    /****************************************
    *   Stage 4: quantization loop          *
    ****************************************/
    if cfg.vbr == vbr_off || cfg.vbr == vbr_abr {
        const FIRCOEF: [FLOAT; 9] = [(-0.0207887 * 5.0) as FLOAT, (-0.0378413 * 5.0) as FLOAT, (-0.0432472 * 5.0) as FLOAT, (-0.031183 * 5.0) as FLOAT,
            (7.79609e-18 * 5.0) as FLOAT, (0.0467745 * 5.0) as FLOAT, (0.10091 * 5.0) as FLOAT, (0.151365 * 5.0) as FLOAT, (0.187098 * 5.0) as FLOAT];
        let b = &mut gfc.sv_enc.pefirbuf;
        b.copy_within(1..19, 0);
        let mut f: FLOAT = 0.0;
        for gr in 0..mode_gr { for ch in 0..canales { f += pe_use[gr][ch]; } }
        b[18] = f;
        f = b[9];
        for i in 0..9 { f += (b[i] + b[18 - i]) * FIRCOEF[i]; }
        f = (670 * 5 * cfg.mode_gr * cfg.channels_out) as FLOAT / f;
        for gr in 0..mode_gr { for ch in 0..canales { pe_use[gr][ch] *= f; } }
    }
    match cfg.vbr {
        vbr_abr => ABR_iteration_loop(gfc, pe_use, &ms_ener_ratio, masking)?,
        vbr_rh => VBR_old_iteration_loop(gfc, pe_use, &ms_ener_ratio, masking)?,
        vbr_mt | vbr_mtrh => VBR_new_iteration_loop(gfc, pe_use, &ms_ener_ratio, masking)?,
        _ => CBR_iteration_loop(gfc, pe_use, &ms_ener_ratio, masking)?,
    }

    /****************************************
    *   Stage 5: bitstream formatting       *
    ****************************************/
    // write the frame to the bitstream
    format_bitstream(gfc);
    // copy mp3 bit buffer into array
    let mp3count = copy_buffer(gfc, mp3buf, mp3buf_size, 1);
    if cfg.write_lame_tag != 0 { super::VbrTag::AddVbrFrame(gfc); }
    gfc.ov_enc.frame_number += 1;
    updateStats(gfc);
    Ok(mp3count)
}
