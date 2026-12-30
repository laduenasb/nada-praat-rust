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
 * $Id: layer3.c,v 1.43 2004/01/23 09:41:32 rob Exp $
 */
//! external/mp3/mad_layer3.c. Decodificación síncrona MPEG Layer III.
use super::{mad_bands::*, mad_bit::Bits, mad_frame::Header, mad_huffman::*,
            mad_layer12::Subbands, mad_rq::RQ, mad_transform::hybrid, mul};

#[derive(Clone,Copy)]
struct Channel {
    length: usize,
    big: usize,
    gain: i32,
    compress: usize,
    flags: usize,
    block: usize,
    tables: [usize;3],
    subgain: [i32;3],
    region: [usize;2],
    sf: [usize;39],
    illegal: [bool;39],
}

impl Channel {
    fn sideinfo(b: &mut Bits, lsf: bool, scfsi: usize) -> Option<Self> {
        let mut c = Self {
            length: b.read(12)?, big: b.read(9)?, gain: b.read(8)? as i32,
            compress: b.read(if lsf {9} else {4})?, flags: 0, block: 0,
            tables: [0;3], subgain: [0;3], region: [7,36],
            sf: [0;39], illegal: [false;39],
        };
        if c.big > 288 { return None; }
        if b.read(1)? != 0 {
            c.block = b.read(2)?;
            if c.block == 0 || (c.block == 2 && scfsi != 0) { return None; }
            if b.read(1)? != 0 { c.flags |= 8; }
            else if c.block == 2 { c.region[0] = 8; }
            c.tables[0] = b.read(5)?;
            c.tables[1] = b.read(5)?;
            for gain in &mut c.subgain { *gain = b.read(3)? as i32; }
        } else {
            for table in &mut c.tables { *table = b.read(5)?; }
            c.region = [b.read(4)?, b.read(3)?];
        }
        c.flags |= b.read(if lsf {2} else {3})?;
        Some(c)
    }

    fn mixed(&self) -> bool { self.flags & 8 != 0 }

    fn index(&self) -> usize {
        if self.block == 2 { 1 + self.mixed() as usize } else { 0 }
    }

    fn scalefactors(&mut self, b: &mut Bits, prev: &[usize;39], scfsi: usize) -> Option<()> {
        let a = SFLEN_TABLE[2*self.compress];
        let d = SFLEN_TABLE[2*self.compress+1];
        if self.block == 2 {
            let n = if self.mixed() {17} else {18};
            for i in 0..n+18 { self.sf[i] = b.read(if i<n {a} else {d})?; }
        } else {
            for (j,range) in [0..6,6..11,11..16,16..21].into_iter().enumerate() {
                for i in range {
                    self.sf[i] = if scfsi & (8>>j) != 0 { prev[i] }
                        else { b.read(if i<11 {a} else {d})? };
                }
            }
        }
        Some(())
    }

    fn scalefactors_lsf(&mut self, b: &mut Bits, intensity: bool) -> Option<()> {
        let mut v = self.compress;
        let (row,slen) = if intensity {
            v >>= 1;
            if v < 180 { (3,[v/36,v%36/6,v%6,0]) }
            else if v < 244 {
                v -= 180;
                (4,[v>>4,(v>>2)%4,v%4,0])
            } else {
                v -= 244;
                (5,[v/3,v%3,0,0])
            }
        } else if v < 400 {
            (0,[(v>>4)/5,(v>>4)%5,(v>>2)%4,v%4])
        } else if v < 500 {
            v -= 400;
            (1,[(v>>2)/5,(v>>2)%5,v%4,0])
        } else {
            v -= 500;
            self.flags |= 4;
            (2,[v/3,v%3,0,0])
        };
        let mut n = 0;
        for (part,len) in slen.into_iter().enumerate() {
            for _ in 0..NSFB_TABLE[row*12+self.index()*4+part] {
                self.sf[n] = b.read(len)?;
                self.illegal[n] = intensity && self.sf[n] == (1<<len)-1;
                n += 1;
            }
        }
        Some(())
    }

    fn long_bands(&self, widths: &[usize]) -> usize {
        if self.block != 2 { return widths.len(); }
        if !self.mixed() { return 0; }
        let mut n = 0;
        let mut lines = 0;
        while lines < 36 { lines += widths[n]; n += 1; }
        n
    }

    fn exponents(&self, widths: &[usize]) -> [i32;39] {
        let mut exps = [0;39];
        let long = self.long_bands(widths);
        let shift = if self.flags & 2 != 0 { 2 } else { 1 };
        for i in 0..widths.len() {
            let pre = if i < long && self.flags & 4 != 0 { PRETAB[i] } else { 0 };
            let gain = if i < long { 0 } else { 8*self.subgain[(i-long)%3] };
            exps[i] = self.gain - 210 - gain - (((self.sf[i]+pre)<<shift) as i32);
        }
        exps
    }

    fn huffdecode(&self, b: &mut Bits, end: usize, widths: &[usize], xr: &mut [i32;576]) -> Option<()> {
        let exps = self.exponents(widths);
        let mut band = 0;
        let mut bound = widths[0];
        let mut pos = 0;
        let mut region = 0;
        let mut entry = pair_table(self.tables[0])?;
        for _ in 0..self.big {
            if b.pos >= end { break; }
            if pos == bound {
                band += 1;
                bound += widths[band];
                if band == self.region[0]+1 || band == self.region[0]+self.region[1]+2 {
                    region += 1;
                    entry = pair_table(self.tables[region])?;
                }
            }
            let (table,lin,start) = entry;
            let pair = symbol(b,table,start)?;
            for mut v in [pair>>4,pair&15] {
                if v == 15 { v += b.read(lin)?; }
                if v != 0 { xr[pos] = signed(b,requantize(v,exps[band]))?; }
                pos += 1;
            }
        }
        if b.pos > end { return None; }
        let table: &[Entry] = if self.flags & 1 == 0 { &TA } else { &TB };
        while b.pos < end && pos <= 572 {
            let quad = symbol(b,table,4)?;
            for mask in [8,4,2,1] {
                if pos == bound { band += 1; bound += widths[band]; }
                if quad & mask != 0 { xr[pos] = signed(b,requantize(1,exps[band]))?; }
                pos += 1;
            }
            if b.pos > end { xr[pos-4..pos].fill(0); }
        }
        b.pos = end;
        Some(())
    }

    fn reorder(&self, x: &mut [i32;576], widths: &[usize]) -> Option<()> {
        let start = self.long_bands(widths);
        let mut cursor = if self.mixed() { 36 } else { 0 };
        let mut next = [cursor/3;3];
        let orig = *x;
        for (band,&width) in widths[start..].iter().enumerate() {
            let w = band%3;
            for _ in 0..width {
                let i = next[w];
                *x.get_mut(i/6*18 + w*6 + i%6)? = orig[cursor];
                cursor += 1;
                next[w] += 1;
            }
        }
        Some(())
    }
}

fn signed(b: &mut Bits, v: i32) -> Option<i32> {
    Some(if b.read(1)? == 0 { v } else { -v })
}

fn symbol(b: &mut Bits, table: &[Entry], mut bits: usize) -> Option<usize> {
    let mut base = 0;
    loop {
        let mut peek = *b;
        match *table.get(base + peek.read(bits)?)? {
            Entry::Ptr(offset,n) => { b.pos += bits; base = offset; bits = n; }
            Entry::Value(v,n) => { b.pos += n; return Some(v); }
        }
    }
}

fn requantize(value: usize, exp: i32) -> i32 {
    let frac = exp%4;
    let (mut v, power) = RQ[value];
    let shift = exp/4 + power;
    v = match shift {
        ..=-32 => 0,
        -31..=-1 => (v+(1<<(-shift-1))) >> -shift,
        0..=4 => v << shift,
        _ => i32::MAX,
    };
    if frac == 0 { v } else { mul(v,ROOT_TABLE[(3+frac) as usize]) }
}

fn stereo(h: Header, channels: &[Channel], widths: &[usize], xr: &mut [[i32;576];2]) -> Option<()> {
    let right = &channels[1];
    if channels[0].block != right.block || channels[0].mixed() != right.mixed() { return None; }
    let mut modes = [h.mode_extension;39];
    if h.mode_extension & 1 != 0 {
        let long = right.long_bands(widths);
        let mut lower = 0;
        let mut bound = [0;3];
        let mut pos = 0;
        for (i,&n) in widths.iter().enumerate() {
            if xr[1][pos..pos+n].iter().any(|&v| v != 0) {
                if i < long { lower = i+1; }
                else { lower = long; bound[(i-long)%3] = i+1; }
            }
            pos += n;
        }
        for i in 0..widths.len() {
            if i < lower || (i >= long && i < bound[(i-long)%3]) { modes[i] &= !1; }
        }
    }
    let mut pos = 0;
    for (i,&n) in widths.iter().enumerate() {
        let k = right.sf[i];
        if (h.lsf && right.illegal[i]) || (!h.lsf && k >= 7) { modes[i] &= !1; }
        for j in pos..pos+n {
            let (a,b) = (xr[0][j],xr[1][j]);
            if modes[i] & 1 != 0 {
                if !h.lsf {
                    xr[0][j] = mul(a,IS_TABLE[k]);
                    xr[1][j] = mul(a,IS_TABLE[6-k]);
                } else if k == 0 { xr[1][j] = a; }
                else {
                    let opposite = mul(a,*IS_LSF_TABLE.get((right.compress&1)*15+(k-1)/2)?);
                    if k&1 != 0 { xr[0][j] = opposite; xr[1][j] = a; }
                    else { xr[1][j] = opposite; }
                }
            } else if modes[i] == 2 {
                xr[0][j] = mul(a+b,ROOT_TABLE[1]);
                xr[1][j] = mul(a-b,ROOT_TABLE[1]);
            }
        }
        pos += n;
    }
    Some(())
}

#[derive(Default)]
pub(super) struct Layer3 {
    reservoir: Vec<u8>,
    overlap: [[[i32;18];32];2],
}

impl Layer3 {
    pub fn decode(&mut self, h: Header, data: &[u8], out: &mut Subbands) -> Option<()> {
        let side = match (h.lsf,h.channels) { (true,1)=>9, (false,2)=>32, _=>17 };
        let start = 4 + 2*h.protected as usize;
        let payload = data.get(start+side..h.length())?;
        let mut b = Bits { data, pos: start*8 };
        let back = b.read(if h.lsf {8} else {9})?;
        let next = &data[h.length()..];
        let mut keep = 0;
        if next[0] == 255 && next[1] & 0xe6 == 0xe2 {
            let mut peek = Bits { data: next, pos: if next[1]&1 == 0 {48} else {32} };
            keep = peek.read(if next[1]&8 != 0 {9} else {8})?;
        }
        if keep > back + payload.len() { keep = 0; }
        let valid = back <= self.reservoir.len();
        let mut main = self.reservoir[self.reservoir.len().saturating_sub(back)..].to_vec();
        main.extend_from_slice(payload);
        self.reservoir = main[main.len().saturating_sub(keep)..].to_vec();
        if !valid { return None; }
        if h.protected {
            let crc = Bits { data, pos: 16 }.crc(16,0xffff)?;
            if (Bits { data, pos: 48 }).crc(side*8,crc)? != u16::from_be_bytes([data[4],data[5]]) {
                return None;
            }
        }
        b.read(if h.lsf { h.channels } else if h.channels == 1 {5} else {3})?;
        let mut scfsi = [0;2];
        if !h.lsf {
            for s in &mut scfsi[..h.channels] { *s = b.read(4)?; }
        }
        let mut channels = Vec::new();
        for _ in 0..if h.lsf {1} else {2} {
            for &s in &scfsi[..h.channels] { channels.push(Channel::sideinfo(&mut b,h.lsf,s)?); }
        }
        let freq = [48000,44100,32000,24000,22050,16000,12000,11025,8000]
            .iter().position(|&r| r == h.rate)?;
        main.extend_from_slice(&[0;8]);
        let mut ptr = Bits { data: &main, pos: 0 };
        let mut prev = [[0;39];2];
        for (gr,group) in channels.chunks_mut(h.channels).enumerate() {
            let mut xr = [[0;576];2];
            for (ch,c) in group.iter_mut().enumerate() {
                let end = ptr.pos+c.length;
                if end > (main.len()-8)*8 { return None; }
                if h.lsf {
                    c.scalefactors_lsf(&mut ptr,ch==1 && h.mode_extension&1 != 0)?;
                } else {
                    c.scalefactors(&mut ptr,&prev[ch],if gr==0 {0} else {scfsi[ch]})?;
                    prev[ch] = c.sf;
                }
                c.huffdecode(&mut ptr,end,WIDTHS[freq][c.index()],&mut xr[ch])?;
            }
            if h.mode == 2 && h.mode_extension != 0 {
                stereo(h,group,WIDTHS[freq][group[0].index()],&mut xr)?;
            }
            for (ch,c) in group.iter().enumerate() {
                if c.block == 2 { c.reorder(&mut xr[ch],WIDTHS[freq][c.index()])?; }
                hybrid(&mut xr[ch],c.block,c.mixed(),&mut self.overlap[ch],&mut out[ch][18*gr..]);
            }
        }
        Some(())
    }
}
