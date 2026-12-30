// external/lame/bitstream.c (Praat 7.0.04)
/*
 *      MP3 bitstream Output interface for LAME
 *
 *      Copyright (c) 1999-2000 Mark Taylor
 *      Copyright (c) 1999-2002 Takehiro Tominaga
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
 *
 * $Id: bitstream.c,v 1.99 2017/08/31 14:14:46 robert Exp $
 */
//! Sin DECODE_ON_THE_FLY, do_gain_analysis solo devuelve `minimum`. Los assert de C van como debug_assert!.
//! Los gr_info se toman prestados sacando l3_side de gfc mientras se escribe.
#![allow(non_snake_case)]
use super::takehiro::{slen1_tab, slen2_tab};
use super::tables::{bitrate_table, ht};
use super::tipos::*;
use super::util::lame_errorf;

const MAX_LENGTH: i32 = 32;

fn calcFrameLength(cfg: &SessionConfig_t, kbps: i32, pad: i32) -> i32 {
    8 * ((cfg.version + 1) * 72000 * kbps / cfg.samplerate_out + pad)
}

pub fn getframebits(gfc: &lame_internal_flags) -> i32 {
    let (cfg, eov) = (&gfc.cfg, &gfc.ov_enc);
    let bit_rate = if eov.bitrate_index != 0 { bitrate_table[cfg.version as usize][eov.bitrate_index as usize] } else { cfg.avg_bitrate };
    debug_assert!(8 <= bit_rate && bit_rate <= 640);
    calcFrameLength(cfg, bit_rate, eov.padding)
}

pub fn get_max_frame_buffer_size_by_constraint(cfg: &SessionConfig_t, constraint: i32) -> i32 {
    const ISO: i32 = buffer_constraint::MDB_STRICT_ISO as i32;
    const MAXIMO: i32 = buffer_constraint::MDB_MAXIMUM as i32;
    if cfg.avg_bitrate > 320 {
        if constraint == ISO { calcFrameLength(cfg, cfg.avg_bitrate, 0) } else { 7680 * (cfg.version + 1) }
    } else {
        let max_kbps = bitrate_table[cfg.version as usize][if cfg.samplerate_out < 16000 { 8 } else { 14 }];
        match constraint {
            ISO => calcFrameLength(cfg, max_kbps, 0),
            MAXIMO => 7680 * (cfg.version + 1),
            _ => 8 * 1440,
        }
    }
}

fn putheader_bits(gfc: &mut lame_internal_flags) {
    let n = gfc.cfg.sideinfo_len as usize;
    let (esv, bs) = (&mut gfc.sv_enc, &mut gfc.bs);
    let p = bs.buf_byte_idx as usize;
    for (d, &s) in bs.buf[p..p + n].iter_mut().zip(&esv.header[esv.w_ptr as usize].buf[..n]) { *d = s as u8; }
    bs.buf_byte_idx += n as i32;
    bs.totbit += n as i32 * 8;
    esv.w_ptr = (esv.w_ptr + 1) & (MAX_HEADER_BUF as i32 - 1);
}

#[inline]
fn putbits2(gfc: &mut lame_internal_flags, val: i32, mut j: i32) {
    debug_assert!(j < MAX_LENGTH - 2);
    while j > 0 {
        if gfc.bs.buf_bit_idx == 0 {
            gfc.bs.buf_bit_idx = 8;
            gfc.bs.buf_byte_idx += 1;
            debug_assert!((gfc.bs.buf_byte_idx as usize) < BUFFER_SIZE);
            let t = gfc.sv_enc.header[gfc.sv_enc.w_ptr as usize].write_timing;
            debug_assert!(t >= gfc.bs.totbit);
            if t == gfc.bs.totbit { putheader_bits(gfc); }
            let p = gfc.bs.buf_byte_idx as usize;
            gfc.bs.buf[p] = 0;
        }
        pon(&mut gfc.bs, val, &mut j);
    }
}

/// Final común de los bucles de putbits2 y putbits_noheaders.
#[inline]
fn pon(bs: &mut Bit_stream_struc, val: i32, j: &mut i32) {
    let k = Min(*j, bs.buf_bit_idx);
    *j -= k;
    bs.buf_bit_idx -= k;
    debug_assert!(*j < MAX_LENGTH && bs.buf_bit_idx < MAX_LENGTH);
    bs.buf[bs.buf_byte_idx as usize] |= ((val >> *j) << bs.buf_bit_idx) as u8;
    bs.totbit += k;
}

fn putbits_noheaders(gfc: &mut lame_internal_flags, val: i32, mut j: i32) {
    let bs = &mut gfc.bs;
    debug_assert!(j < MAX_LENGTH - 2);
    while j > 0 {
        if bs.buf_bit_idx == 0 {
            bs.buf_bit_idx = 8;
            bs.buf_byte_idx += 1;
            debug_assert!((bs.buf_byte_idx as usize) < BUFFER_SIZE);
            bs.buf[bs.buf_byte_idx as usize] = 0;
        }
        pon(bs, val, &mut j);
    }
}

// (jo) this wrapper function for BF_addEntry() updates also the crc
fn drain_into_ancillary(gfc: &mut lame_internal_flags, mut remainingBits: i32) {
    debug_assert!(remainingBits >= 0);
    for c in [0x4c, 0x41, 0x4d, 0x45] {   // LAME
        if remainingBits >= 8 { putbits2(gfc, c, 8); remainingBits -= 8; }
    }
    if remainingBits >= 32 {
        for &c in super::version::get_lame_short_version().as_bytes() {
            if remainingBits < 8 { break; }
            remainingBits -= 8;
            putbits2(gfc, c as i32, 8);
        }
    }
    while remainingBits >= 1 {
        putbits2(gfc, gfc.sv_enc.ancillary_flag, 1);
        gfc.sv_enc.ancillary_flag ^= (gfc.cfg.disable_reservoir == 0) as i32;
        remainingBits -= 1;
    }
}

// write N bits into the header
#[inline]
fn writeheader(gfc: &mut lame_internal_flags, val: i32, mut j: i32) {
    let esv = &mut gfc.sv_enc;
    let h = &mut esv.header[esv.h_ptr as usize];
    let mut ptr = h.ptr;
    while j > 0 {
        let k = Min(j, 8 - (ptr & 7));
        j -= k;
        debug_assert!(j < MAX_LENGTH);
        h.buf[(ptr >> 3) as usize] |= ((val >> j) << (8 - (ptr & 7) - k)) as i8;
        ptr += k;
    }
    h.ptr = ptr;
}

fn CRC_update(mut value: i32, mut crc: i32) -> i32 {
    value <<= 8;
    for _ in 0..8 {
        value <<= 1;
        crc <<= 1;
        if (crc ^ value) & 0x10000 != 0 { crc ^= CRC16_POLYNOMIAL; }
    }
    crc
}

pub fn CRC_writeheader(cfg: &SessionConfig_t, header: &mut [i8]) {
    let mut crc = 0xffff;
    crc = CRC_update(header[2] as u8 as i32, crc);
    crc = CRC_update(header[3] as u8 as i32, crc);
    for i in 6..cfg.sideinfo_len as usize { crc = CRC_update(header[i] as u8 as i32, crc); }
    header[4] = (crc >> 8) as i8;
    header[5] = (crc & 255) as i8;
}

/// Parte igual en MPEG-1 y MPEG-2 de la descripción de cada gránulo.
fn escribe_tablas(gfc: &mut lame_internal_flags, gi: &mut gr_info) {
    if gi.block_type != NORM_TYPE {
        writeheader(gfc, 1, 1);
        writeheader(gfc, gi.block_type, 2);
        writeheader(gfc, gi.mixed_block_flag, 1);
        for t in &mut gi.table_select[..2] { if *t == 14 { *t = 16; } writeheader(gfc, *t, 5); }
        for s in 0..3 { writeheader(gfc, gi.subblock_gain[s], 3); }
    } else {
        writeheader(gfc, 0, 1);
        for t in &mut gi.table_select { if *t == 14 { *t = 16; } writeheader(gfc, *t, 5); }
        debug_assert!(0 <= gi.region0_count && gi.region0_count < 16);
        debug_assert!(0 <= gi.region1_count && gi.region1_count < 8);
        writeheader(gfc, gi.region0_count, 4);
        writeheader(gfc, gi.region1_count, 3);
    }
}

fn encodeSideInfo2(gfc: &mut lame_internal_flags, l3_side: &mut III_side_info_t, bitsPerFrame: i32) {
    let cfg = gfc.cfg;
    let eov = gfc.ov_enc;
    let h = gfc.sv_enc.h_ptr as usize;
    gfc.sv_enc.header[h].ptr = 0;
    gfc.sv_enc.header[h].buf[..cfg.sideinfo_len as usize].fill(0);
    writeheader(gfc, if cfg.samplerate_out < 16000 { 0xffe } else { 0xfff }, 12);
    writeheader(gfc, cfg.version, 1);
    writeheader(gfc, 4 - 3, 2);
    writeheader(gfc, (cfg.error_protection == 0) as i32, 1);
    writeheader(gfc, eov.bitrate_index, 4);
    writeheader(gfc, cfg.samplerate_index, 2);
    writeheader(gfc, eov.padding, 1);
    writeheader(gfc, cfg.extension, 1);
    writeheader(gfc, cfg.mode as i32, 2);
    writeheader(gfc, eov.mode_ext, 2);
    writeheader(gfc, cfg.copyright, 1);
    writeheader(gfc, cfg.original, 1);
    writeheader(gfc, cfg.emphasis, 2);
    if cfg.error_protection != 0 { writeheader(gfc, 0, 16); }   // dummy
    let canales = cfg.channels_out as usize;
    debug_assert!(l3_side.main_data_begin >= 0);
    if cfg.version == 1 {   // MPEG1
        writeheader(gfc, l3_side.main_data_begin, 9);
        writeheader(gfc, l3_side.private_bits, if canales == 2 { 3 } else { 5 });
        for ch in 0..canales { for band in 0..4 { writeheader(gfc, l3_side.scfsi[ch][band], 1); } }
        for gr in 0..2 {
            for ch in 0..canales {
                let gi = &mut l3_side.tt[gr][ch];
                writeheader(gfc, gi.part2_3_length + gi.part2_length, 12);
                writeheader(gfc, gi.big_values / 2, 9);
                writeheader(gfc, gi.global_gain, 8);
                writeheader(gfc, gi.scalefac_compress, 4);
                escribe_tablas(gfc, gi);
                writeheader(gfc, gi.preflag, 1);
                writeheader(gfc, gi.scalefac_scale, 1);
                writeheader(gfc, gi.count1table_select, 1);
            }
        }
    } else {   // MPEG2
        writeheader(gfc, l3_side.main_data_begin, 8);
        writeheader(gfc, l3_side.private_bits, cfg.channels_out);
        for ch in 0..canales {
            let gi = &mut l3_side.tt[0][ch];
            writeheader(gfc, gi.part2_3_length + gi.part2_length, 12);
            writeheader(gfc, gi.big_values / 2, 9);
            writeheader(gfc, gi.global_gain, 8);
            writeheader(gfc, gi.scalefac_compress, 9);
            escribe_tablas(gfc, gi);
            writeheader(gfc, gi.scalefac_scale, 1);
            writeheader(gfc, gi.count1table_select, 1);
        }
    }
    if cfg.error_protection != 0 { CRC_writeheader(&cfg, &mut gfc.sv_enc.header[h].buf); }   // (jo) error_protection: add crc16 information to header
    let esv = &mut gfc.sv_enc;
    debug_assert!(esv.header[h].ptr == cfg.sideinfo_len * 8);
    esv.h_ptr = (h as i32 + 1) & (MAX_HEADER_BUF as i32 - 1);
    esv.header[esv.h_ptr as usize].write_timing = esv.header[h].write_timing + bitsPerFrame;
    if esv.h_ptr == esv.w_ptr { lame_errorf(gfc, "Error: MAX_HEADER_BUF too small in bitstream.c \n"); }   // yikes! we are out of header buffer space
}

fn huffman_coder_count1(gfc: &mut lame_internal_flags, gi: &gr_info) -> i32 {
    // Write count1 area
    let h = &ht[(gi.count1table_select + 32) as usize];
    let mut bits = 0;
    let mut b = gi.big_values as usize;
    debug_assert!(gi.count1table_select < 2);
    for _ in 0..(gi.count1 - gi.big_values) / 4 {
        let mut huffbits = 0;
        let mut p = 0;
        for k in 0..4 {
            let v = gi.l3_enc[b + k];
            if v != 0 {
                p += 8 >> k;
                huffbits *= 2;   // en el primero vale 0 y no cambia
                if gi.xr[b + k] < 0.0 { huffbits += 1; }
                debug_assert!(v <= 1);
            }
        }
        b += 4;
        putbits2(gfc, huffbits + h.table[p] as i32, h.hlen[p] as i32);
        bits += h.hlen[p] as i32;
    }
    bits
}

// Implements the pseudocode of page 98 of the IS
fn Huffmancode(gfc: &mut lame_internal_flags, tableindex: u32, start: i32, end: i32, gi: &gr_info) -> i32 {
    let mut bits = 0;
    debug_assert!(tableindex < 32);
    if tableindex == 0 { return bits; }
    let h = &ht[tableindex as usize];
    let linbits = h.xlen;
    let mut i = start;
    while i < end {
        let n = i as usize;
        let mut cbits: i16 = 0;
        let mut xbits: u16 = 0;
        let mut xlen = h.xlen;
        let mut ext: u32 = 0;
        let mut x1 = gi.l3_enc[n] as u32;
        let mut x2 = gi.l3_enc[n + 1] as u32;
        if x1 != 0 {
            if gi.xr[n] < 0.0 { ext += 1; }
            cbits -= 1;
        }
        if tableindex > 15 {
            // use ESC-words
            if x1 >= 15 {
                let linbits_x1 = (x1 - 15) as u16;
                debug_assert!(linbits_x1 as u32 <= h.linmax);
                ext |= (linbits_x1 as u32) << 1;
                xbits = linbits as u16;
                x1 = 15;
            }
            if x2 >= 15 {
                let linbits_x2 = (x2 - 15) as u16;
                debug_assert!(linbits_x2 as u32 <= h.linmax);
                ext <<= linbits;
                ext |= linbits_x2 as u32;
                xbits += linbits as u16;
                x2 = 15;
            }
            xlen = 16;
        }
        if x2 != 0 {
            ext <<= 1;
            if gi.xr[n + 1] < 0.0 { ext += 1; }
            cbits -= 1;
        }
        debug_assert!((x1 | x2) < 16);
        let x = (x1 * xlen + x2) as usize;
        xbits = xbits.wrapping_sub(cbits as u16);
        cbits += h.hlen[x] as i16;
        debug_assert!(cbits as i32 <= MAX_LENGTH && xbits as i32 <= MAX_LENGTH);
        putbits2(gfc, h.table[x] as i32, cbits as i32);
        putbits2(gfc, ext as i32, xbits as i32);
        bits += cbits as i32 + xbits as i32;
        i += 2;
    }
    bits
}

// Note the discussion of huffmancodebits() on pages 28 and 29 of the IS, as well as the definitions of the side information on pages 26 and 27.
fn ShortHuffmancodebits(gfc: &mut lame_internal_flags, gi: &gr_info) -> i32 {
    let region1Start = Min(3 * gfc.scalefac_band.s[3], gi.big_values);
    // short blocks do not have a region2
    Huffmancode(gfc, gi.table_select[0] as u32, 0, region1Start, gi)
        + Huffmancode(gfc, gi.table_select[1] as u32, region1Start, gi.big_values, gi)
}

fn LongHuffmancodebits(gfc: &mut lame_internal_flags, gi: &gr_info) -> i32 {
    let bigvalues = gi.big_values;
    debug_assert!(0 <= bigvalues && bigvalues <= 576);
    debug_assert!(gi.region0_count >= -1 && gi.region1_count >= -1);
    let mut i = gi.region0_count + 1;
    let region1Start = Min(gfc.scalefac_band.l[i as usize], bigvalues);
    i += gi.region1_count + 1;
    let region2Start = Min(gfc.scalefac_band.l[i as usize], bigvalues);
    Huffmancode(gfc, gi.table_select[0] as u32, 0, region1Start, gi)
        + Huffmancode(gfc, gi.table_select[1] as u32, region1Start, region2Start, gi)
        + Huffmancode(gfc, gi.table_select[2] as u32, region2Start, bigvalues, gi)
}

fn writeMainData(gfc: &mut lame_internal_flags, l3_side: &III_side_info_t) -> i32 {
    let canales = gfc.cfg.channels_out as usize;
    let mut tot_bits = 0;
    if gfc.cfg.version == 1 {
        // MPEG 1
        for gr in 0..2 {
            for ch in 0..canales {
                let gi = &l3_side.tt[gr][ch];
                let slen1 = slen1_tab[gi.scalefac_compress as usize];
                let slen2 = slen2_tab[gi.scalefac_compress as usize];
                let mut data_bits = 0;
                for sfb in 0..Max(gi.sfbdivide, gi.sfbmax) {
                    let sf = gi.scalefac[sfb as usize];
                    if sf == -1 { continue; }   // scfsi is used
                    let slen = if sfb < gi.sfbdivide { slen1 } else { slen2 };
                    putbits2(gfc, sf, slen);
                    data_bits += slen;
                }
                debug_assert!(data_bits == gi.part2_length);
                data_bits += if gi.block_type == SHORT_TYPE { ShortHuffmancodebits(gfc, gi) } else { LongHuffmancodebits(gfc, gi) };
                data_bits += huffman_coder_count1(gfc, gi);
                debug_assert!(data_bits == gi.part2_3_length + gi.part2_length);   // does bitcount in quantize.c agree with actual bit count?
                tot_bits += data_bits;
            }
        }
    } else {
        // MPEG 2
        for ch in 0..canales {
            let gi = &l3_side.tt[0][ch];
            let particion = gi.sfb_partition_table.expect("sfb_partition_table");
            let (mut data_bits, mut scale_bits, mut sfb) = (0, 0, 0usize);
            let corto = gi.block_type == SHORT_TYPE;
            let n = if corto { 3 } else { 1 };
            for p in 0..4 {
                let slen = gi.slen[p];
                for _ in 0..particion[p] / n as i32 {
                    for k in 0..n { putbits2(gfc, Max(gi.scalefac[sfb * n + k], 0), slen); }
                    scale_bits += n as i32 * slen;
                    sfb += 1;
                }
            }
            data_bits += if corto { ShortHuffmancodebits(gfc, gi) } else { LongHuffmancodebits(gfc, gi) };
            data_bits += huffman_coder_count1(gfc, gi);
            debug_assert!(data_bits == gi.part2_3_length);
            debug_assert!(scale_bits == gi.part2_length);
            tot_bits += scale_bits + data_bits;
        }
    }
    tot_bits
}

/* compute the number of bits required to flush all mp3 frames currently in the buffer.
   This should be the same as the reservoir size. Only call this routine between frames - i.e.
   only after all headers and data have been added to the buffer by format_bitstream().
   Also compute total_bits_output = size of mp3 buffer (including frame headers which may not have yet
   been sent to the mp3 buffer) + number of bits needed to flush all mp3 frames. */
pub fn compute_flushbits(gfc: &lame_internal_flags, total_bytes_output: &mut i32) -> i32 {
    let esv = &gfc.sv_enc;
    let first_ptr = esv.w_ptr;   // first header to add to bitstream
    let mut last_ptr = esv.h_ptr - 1;   // last header to add to bitstream
    if last_ptr == -1 { last_ptr = MAX_HEADER_BUF as i32 - 1; }
    // add this many bits to bitstream so we can flush all headers
    let mut flushbits = esv.header[last_ptr as usize].write_timing - gfc.bs.totbit;
    *total_bytes_output = flushbits;
    if flushbits >= 0 {
        // if flushbits >= 0, some headers have not yet been written. reduce flushbits by the size of the headers
        let mut remaining_headers = 1 + last_ptr - first_ptr;
        if last_ptr < first_ptr { remaining_headers = 1 + last_ptr - first_ptr + MAX_HEADER_BUF as i32; }
        flushbits -= remaining_headers * 8 * gfc.cfg.sideinfo_len;
    }
    // finally, add some bits so that the last frame is complete; these bits are not necessary to decode the last frame, but some decoders will ignore last frame if these bits are missing
    let bitsPerFrame = getframebits(gfc);
    flushbits += bitsPerFrame;
    *total_bytes_output += bitsPerFrame;
    // round up
    *total_bytes_output = if *total_bytes_output % 8 != 0 { 1 + *total_bytes_output / 8 } else { *total_bytes_output / 8 };
    *total_bytes_output += gfc.bs.buf_byte_idx + 1;
    if flushbits < 0 { lame_errorf(gfc, "strange error flushing buffer ... \n"); }
    flushbits
}

pub fn flush_bitstream(gfc: &mut lame_internal_flags) {
    let mut last_ptr = gfc.sv_enc.h_ptr - 1;   // last header to add to bitstream
    if last_ptr == -1 { last_ptr = MAX_HEADER_BUF as i32 - 1; }
    let mut nbytes = 0;
    let flushbits = compute_flushbits(gfc, &mut nbytes);
    if flushbits < 0 { return; }
    drain_into_ancillary(gfc, flushbits);
    // check that the 100% of the last frame has been written to bitstream
    debug_assert!(gfc.sv_enc.header[last_ptr as usize].write_timing + getframebits(gfc) == gfc.bs.totbit);
    // we have padded out all frames with ancillary data, which is the same as filling the bitreservoir with ancillary data, so all have been reset
    gfc.sv_enc.ResvSize = 0;
    gfc.l3_side.main_data_begin = 0;
}

pub fn add_dummy_byte(gfc: &mut lame_internal_flags, val: u8, n: u32) {
    for _ in 0..n {
        putbits_noheaders(gfc, val as i32, 8);
        for h in gfc.sv_enc.header.iter_mut() { h.write_timing += 8; }
    }
}

/* This is called after a frame of audio has been quantized and coded. It will write the encoded audio to the bitstream.
   Note that from a layer3 encoder's perspective the bit stream is primarily a series of main_data() blocks,
   with header and side information inserted at the proper locations to maintain framing. (See Figure A.7 in the IS). */
pub fn format_bitstream(gfc: &mut lame_internal_flags) -> i32 {
    let bitsPerFrame = getframebits(gfc);
    drain_into_ancillary(gfc, gfc.l3_side.resvDrain_pre);
    let mut l3_side = std::mem::replace(&mut gfc.l3_side, III_side_info_t::nuevo());
    encodeSideInfo2(gfc, &mut l3_side, bitsPerFrame);
    let mut bits = 8 * gfc.cfg.sideinfo_len;
    bits += writeMainData(gfc, &l3_side);
    gfc.l3_side = l3_side;
    drain_into_ancillary(gfc, gfc.l3_side.resvDrain_post);
    bits += gfc.l3_side.resvDrain_post;
    gfc.l3_side.main_data_begin += (bitsPerFrame - bits) / 8;
    // compare number of bits needed to clear all mp3 frames in buffer with what we think the resvsize is:
    let mut nbytes = 0;
    if compute_flushbits(gfc, &mut nbytes) != gfc.sv_enc.ResvSize { lame_errorf(gfc, "Internal buffer inconsistency. flushbits <> ResvSize"); }
    // compare main_data_begin for the next frame with what we think the resvsize is:
    let begin = gfc.l3_side.main_data_begin * 8;
    if begin != gfc.sv_enc.ResvSize {
        let (post, pre, lado) = (gfc.l3_side.resvDrain_post, gfc.l3_side.resvDrain_pre, 8 * gfc.cfg.sideinfo_len);
        lame_errorf(gfc, &format!("bit reservoir error: \nl3_side->main_data_begin: {begin} \nResvoir size:             {} \nresv drain (post)         {post} \nresv drain (pre)          {pre} \nheader and sideinfo:      {lado} \ndata bits:                {} \ntotal bits:               {bits} (remainder: {}) \nbitsperframe:             {bitsPerFrame} \n", gfc.sv_enc.ResvSize, bits - post - lado, bits % 8));
        lame_errorf(gfc, "This is a fatal error.  It has several possible causes:");
        lame_errorf(gfc, "90%  LAME compiled with buggy version of gcc using advanced optimizations");
        lame_errorf(gfc, " 9%  Your system is overclocked");
        lame_errorf(gfc, " 1%  bug in LAME encoding library");
        gfc.sv_enc.ResvSize = begin;
    }
    debug_assert!(gfc.bs.totbit % 8 == 0);
    if gfc.bs.totbit > 1000000000 {
        // to avoid totbit overflow, (at 8h encoding at 128kbs) lets reset bit counter
        for h in gfc.sv_enc.header.iter_mut() { h.write_timing -= gfc.bs.totbit; }
        gfc.bs.totbit = 0;
    }
    0
}

fn do_gain_analysis(_gfc: &mut lame_internal_flags, _buffer: &[u8], minimum: i32) -> i32 { minimum }

fn do_copy_buffer(gfc: &mut lame_internal_flags, buffer: &mut [u8], size: i32) -> i32 {
    let bs = &mut gfc.bs;
    let minimum = bs.buf_byte_idx + 1;
    if minimum <= 0 { return 0; }
    if minimum > size { return -1; }   // buffer is too small
    buffer[..minimum as usize].copy_from_slice(&bs.buf[..minimum as usize]);
    bs.buf_byte_idx = -1;
    bs.buf_bit_idx = 0;
    minimum
}

/* copy data out of the internal MP3 bit buffer into a user supplied unsigned char buffer.
   mp3data=0 indicates data in buffer is an id3tags and VBR tags; mp3data=1 data is real mp3 frame data. */
pub fn copy_buffer(gfc: &mut lame_internal_flags, buffer: &mut [u8], size: i32, mp3data: i32) -> i32 {
    let minimum = do_copy_buffer(gfc, buffer, size);
    if minimum > 0 && mp3data != 0 {
        super::VbrTag::UpdateMusicCRC(&mut gfc.nMusicCRC, buffer, minimum);
        // sum number of bytes belonging to the mp3 stream; this info will be written into the Xing/LAME header for seeking
        gfc.VBR_seek_table.nBytesWritten = gfc.VBR_seek_table.nBytesWritten.wrapping_add(minimum as u32);
        return do_gain_analysis(gfc, buffer, minimum);
    }
    minimum
}

pub fn init_bit_stream_w(gfc: &mut lame_internal_flags) {
    gfc.sv_enc.h_ptr = 0;
    gfc.sv_enc.w_ptr = 0;
    gfc.sv_enc.header[0].write_timing = 0;
    gfc.bs = Bit_stream_struc { buf: vec![0; BUFFER_SIZE], buf_size: BUFFER_SIZE as i32, totbit: 0, buf_byte_idx: -1, buf_bit_idx: 0 };
}
