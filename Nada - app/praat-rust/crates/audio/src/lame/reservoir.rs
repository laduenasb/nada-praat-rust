/*
 *      bit reservoir source file
 *
 *      Copyright (c) 1999-2000 Mark Taylor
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

/* external/lame/reservoir.c
 * $Id: reservoir.c,v 1.45 2011/05/07 16:05:17 rbrito Exp $ */
#![allow(non_snake_case)]
use super::tipos::*;
#[allow(unused_imports)]
use super::tables;

pub fn ResvFrameBegin(gfc: &mut lame_internal_flags, mean_bits: &mut i32) -> i32 {
    let frameLength = super::bitstream::getframebits(gfc);
    let cfg = &gfc.cfg;
    let esv = &mut gfc.sv_enc;
    let Some(meanBits) = frameLength.wrapping_sub(cfg.sideinfo_len.wrapping_mul(8))
        .checked_div(cfg.mode_gr) else { return -1 };

    // main_data_begin tiene 9 bits en MPEG-1 y 8 en MPEG-2.
    let resvLimit = (8 * 256i32).wrapping_mul(cfg.mode_gr).wrapping_sub(8);
    let maxmp3buf = cfg.buffer_constraint;
    esv.ResvMax = Min(maxmp3buf.wrapping_sub(frameLength), resvLimit);
    if esv.ResvMax < 0 || cfg.disable_reservoir != 0 {
        esv.ResvMax = 0;
    }
    let fullFrameBits = meanBits.wrapping_mul(cfg.mode_gr)
        .wrapping_add(Min(esv.ResvSize, esv.ResvMax));
    gfc.l3_side.resvDrain_pre = 0;
    *mean_bits = meanBits;
    Min(fullFrameBits, maxmp3buf)
}

pub fn ResvMaxBits(gfc: &mut lame_internal_flags, mean_bits: i32,
                   targ_bits: &mut i32, extra_bits: &mut i32, cbr: i32) {
    let esv = &gfc.sv_enc;
    let mut ResvSize = esv.ResvSize;
    let mut ResvMax = esv.ResvMax;
    if cbr != 0 {
        ResvSize = ResvSize.wrapping_add(mean_bits);
    }
    if gfc.sv_qnt.substep_shaping & 1 != 0 {
        ResvMax = (ResvMax as f64 * 0.9) as i32;
    }
    let mut targBits = mean_bits;
    let add_bits;
    if ResvSize.wrapping_mul(10) > ResvMax.wrapping_mul(9) {
        add_bits = ResvSize.wrapping_sub(ResvMax.wrapping_mul(9) / 10);
        targBits = targBits.wrapping_add(add_bits);
        gfc.sv_qnt.substep_shaping |= 0x80;
    } else {
        add_bits = 0;
        gfc.sv_qnt.substep_shaping &= 0x7f;
        if gfc.cfg.disable_reservoir == 0 && gfc.sv_qnt.substep_shaping & 1 == 0 {
            targBits = (targBits as f64 - 0.1 * mean_bits as f64) as i32;
        }
    }
    // El límite de 6/10 usa el máximo original.
    let extraBits = Min(ResvSize, esv.ResvMax.wrapping_mul(6) / 10).wrapping_sub(add_bits);
    *targ_bits = targBits;
    *extra_bits = Max(extraBits, 0);
}

pub fn ResvAdjust(gfc: &mut lame_internal_flags, gi: &gr_info) {
    gfc.sv_enc.ResvSize = gfc.sv_enc.ResvSize
        .wrapping_sub(gi.part2_3_length.wrapping_add(gi.part2_length));
}

pub fn ResvFrameEnd(gfc: &mut lame_internal_flags, mean_bits: i32) {
    let esv = &mut gfc.sv_enc;
    let side = &mut gfc.l3_side;
    esv.ResvSize = esv.ResvSize.wrapping_add(mean_bits.wrapping_mul(gfc.cfg.mode_gr));
    side.resvDrain_post = 0;
    side.resvDrain_pre = 0;
    let mut stuffingBits = esv.ResvSize % 8;
    let over_bits = esv.ResvSize.wrapping_sub(stuffingBits).wrapping_sub(esv.ResvMax);
    if over_bits > 0 {
        stuffingBits = stuffingBits.wrapping_add(over_bits);
    }
    // NEW_DRAIN de Robert Hegemann (2010-02-13), para el decodificador FhG.
    let mdb_bytes = Min(side.main_data_begin.wrapping_mul(8), stuffingBits) / 8;
    let pre = mdb_bytes.wrapping_mul(8);
    side.resvDrain_pre = pre;
    stuffingBits = stuffingBits.wrapping_sub(pre);
    esv.ResvSize = esv.ResvSize.wrapping_sub(pre);
    side.main_data_begin = side.main_data_begin.wrapping_sub(mdb_bytes);
    side.resvDrain_post = stuffingBits;
    esv.ResvSize = esv.ResvSize.wrapping_sub(stuffingBits);
}
