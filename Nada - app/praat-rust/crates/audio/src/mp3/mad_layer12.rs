/*
 * libmad - MPEG audio decoder library
 * Copyright (C) 2000-2004 Underbit Technologies, Inc.
 *
 * This program is free software; you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation; either version 2 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program; if not, write to the Free Software
 * Foundation, Inc., 59 Temple Place, Suite 330, Boston, MA  02111-1307  USA
 *
 * $Id: layer12.c,v 1.17 2004/02/05 09:02:39 rob Exp $
 */
//! external/mp3/mad_layer12.c
pub(super) const LINEAR: [i32;14] = [
    0x15555555, 0x12492492, 0x11111111, 0x10842108, 0x10410410, 0x10204081,
    0x10101010, 0x10080402, 0x10040100, 0x10020040, 0x10010010, 0x10008004,
    0x10004001, 0x10002000,
];

use super::{mad_bit::Bits, mad_frame::Header, mad_qc::QC, mad_sf::SF, mul};

const SBQUANT: [&[usize];5] = [
    &[7,7,7,6,6,6,6,6,6,6,6,3,3,3,3,3,3,3,3,3,3,3,3,0,0,0,0],
    &[7,7,7,6,6,6,6,6,6,6,6,3,3,3,3,3,3,3,3,3,3,3,3,0,0,0,0,0,0,0],
    &[5,5,2,2,2,2,2,2],
    &[5,5,2,2,2,2,2,2,2,2,2,2],
    &[4,4,4,4,2,2,2,2,2,2,2,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
];
const BITALLOC: [(usize,usize);8] = [(2,0),(2,3),(3,3),(3,1),(4,2),(4,3),(4,4),(4,5)];
const OFFSET: [&[usize];6] = [
    &[0,1,16],
    &[0,1,2,3,4,5,16],
    &[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14],
    &[0,1,3,4,5,6,7,8,9,10,11,12,13,14,15],
    &[0,1,2,3,4,5,6,7,8,9,10,11,12,13,16],
    &[0,2,4,5,6,7,8,9,10,11,12,13,14,15,16],
];

fn sample(v: usize, nb: usize) -> i32 {
    let sign = 1 << (nb-1);
    let x = v as i32 ^ sign;
    (x | -(x & sign)) << (29-nb)
}

fn ii_samples(b: &mut Bits, class: usize) -> Option<[i32;3]> {
    let (levels,group,bits,c,d) = QC[class];
    let mut out = [0;3];
    let mut packed = if group != 0 { b.read(bits)? } else { 0 };
    for value in &mut out {
        let x = if group != 0 {
            let v = packed % levels;
            packed /= levels;
            sample(v,group)
        } else { sample(b.read(bits)?,bits) };
        *value = mul(x+d,c);
    }
    Some(out)
}

fn layer_ii_table(h: Header, free: bool) -> Option<usize> {
    if h.lsf { return Some(4); }
    if !free {
        let rate = h.bitrate/h.channels;
        if h.channels == 1 && rate > 192000 { return None; }
        if rate <= 48000 { return Some(if h.rate == 32000 { 3 } else { 2 }); }
        if rate <= 80000 { return Some(0); }
    }
    Some(if h.rate == 48000 { 0 } else { 1 })
}

pub(super) type Subbands = [[[i32;32];36];2];

pub(super) fn decode(h: Header, data: &[u8], out: &mut Subbands) -> Option<()> {
    let first = h.layer == 1;
    let offsets = if first { &[0usize;32][..] } else { SBQUANT[layer_ii_table(h,data[2]>>4 == 0)?] };
    let bound = if h.mode == 2 { 4+4*h.mode_extension as usize } else { 32 };
    let mut b = Bits { data, pos: if h.protected { 48 } else { 32 } };
    let start = b;
    let mut allocation = [[0;32];2];
    let mut scfsi = [[0;32];2];
    let mut sf = [[[0;3];32];2];
    for (sb,&off) in offsets.iter().enumerate() {
        let width = if first { 4 } else { BITALLOC[off].0 };
        for ch in 0..h.channels {
            let nb = if sb >= bound && ch == 1 { allocation[0][sb] } else { b.read(width)? };
            if first && nb == 15 { return None; }
            allocation[ch][sb] = nb;
        }
    }
    if !first {
        for sb in 0..offsets.len() {
            for ch in 0..h.channels {
                if allocation[ch][sb] != 0 { scfsi[ch][sb] = b.read(2)?; }
            }
        }
    }
    if h.protected {
        let crc = Bits { data, pos: 16 }.crc(16,0xffff)?;
        if start.crc(b.pos-start.pos,crc)? != u16::from_be_bytes([data[4],data[5]]) {
            return None;
        }
    }
    for sb in 0..offsets.len() {
        for ch in 0..h.channels {
            if allocation[ch][sb] == 0 { continue; }
            let a = b.read(6)?;
            sf[ch][sb] = match if first { 2 } else { scfsi[ch][sb] } {
                0 => [a,b.read(6)?,b.read(6)?],
                1 => [a,a,b.read(6)?],
                2 => [a;3],
                _ => { let c = b.read(6)?; [a,c,c] }
            };
        }
    }
    let count = if first { 1 } else { 3 };
    for group in 0..12 {
        for (sb,&off) in offsets.iter().enumerate() {
            let mut values = [0;3];
            for ch in 0..h.channels {
                let index = allocation[ch][sb];
                if index == 0 { continue; }
                if ch == 0 || sb < bound {
                    if first {
                        let nb = index+1;
                        let x = sample(b.read(nb)?,nb) + (1 << (29-nb));
                        values[0] = mul(x,LINEAR[nb-2]);
                    } else {
                        values = ii_samples(&mut b,OFFSET[BITALLOC[off].1][index-1])?;
                    }
                }
                let scale = SF[sf[ch][sb][group/4]];
                for s in 0..count {
                    out[ch][group*count+s][sb] = mul(values[s],scale);
                }
            }
        }
    }
    Some(())
}
