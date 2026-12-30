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
 * $Id: frame.c,v 1.29 2004/02/04 22:59:19 rob Exp $
 */
//! external/mp3/mad_frame.c. Cabecera y longitud de cuadro de libmad.
const BITRATE: [[usize; 15]; 5] = [
    [0,32,64,96,128,160,192,224,256,288,320,352,384,416,448],
    [0,32,48,56,64,80,96,112,128,160,192,224,256,320,384],
    [0,32,40,48,56,64,80,96,112,128,160,192,224,256,320],
    [0,32,48,56,64,80,96,112,128,144,160,176,192,224,256],
    [0,8,16,24,32,40,48,56,64,80,96,112,128,144,160],
];
const GUARD: usize = 8;

#[derive(Debug, Clone, Copy)]
pub struct Header {
    pub offset: usize,
    pub layer: usize,
    pub rate: usize,
    pub channels: usize,
    pub bitrate: usize,
    pub samples: usize,
    pub padding: usize,
    pub protected: bool,
    pub lsf: bool,
    pub mode: u8,
    pub mode_extension: u8,
}

fn sync(data: &[u8]) -> bool {
    data.len() >= 2 && data[0] == 255 && data[1] & 0xe0 == 0xe0
}

fn decode_header(data: &[u8], offset: usize) -> Option<Header> {
    let d = data.get(offset..offset+4)?;
    if !sync(d) { return None; }
    let version = (d[1] >> 3) & 3;
    let lsf = version != 3;
    let layer = 4 - ((d[1] >> 1) & 3) as usize;
    if version == 1 || layer == 4 { return None; }
    let row = if lsf { 3 + (layer >> 1) } else { layer-1 };
    let bitrate = BITRATE[row].get((d[2] >> 4) as usize)? * 1000;
    let mut rate = *[44100,48000,32000].get(((d[2] >> 2) & 3) as usize)?;
    if lsf { rate /= 2; }
    if version == 0 { rate /= 2; }
    let mode = 3 - (d[3] >> 6);
    Some(Header {
        offset, layer, rate, bitrate, mode, lsf,
        channels: if mode == 0 { 1 } else { 2 },
        samples: match layer { 1 => 384, 3 if lsf => 576, _ => 1152 },
        padding: ((d[2] >> 1) & 1) as usize,
        protected: d[1] & 1 == 0,
        mode_extension: (d[3] >> 4) & 3,
    })
}

impl Header {
    fn slots(self) -> usize {
        if self.layer == 3 && self.lsf { 72 } else { 144 }
    }
    pub fn length(self) -> usize {
        if self.layer == 1 {
            (12*self.bitrate/self.rate + self.padding)*4
        } else {
            self.slots()*self.bitrate/self.rate + self.padding
        }
    }
    fn free_bitrate(self, data: &[u8]) -> Option<usize> {
        let start = self.offset + 4 + 2*self.protected as usize;
        for i in start..data.len().min(self.offset + 8192).saturating_sub(GUARD-1) {
            let Some(next) = decode_header(data, i) else { continue };
            if next.layer != self.layer || next.rate != self.rate { continue; }
            let n = i-self.offset;
            let rate = if self.layer == 1 {
                self.rate * (n - 4*self.padding + 4) / 48 / 1000
            } else {
                self.rate * (n - self.padding + 1) / self.slots() / 1000
            };
            if self.layer == 3 && rate > 640 { return None; }
            if rate >= 8 { return Some(rate*1000); }
        }
        None
    }
}

pub(super) struct Headers<'a> {
    data: &'a [u8],
    pos: usize,
    synced: bool,
    freerate: usize,
}
impl<'a> Headers<'a> {
    pub fn new(data: &'a [u8], pos: usize) -> Self {
        Self { data, pos, synced: true, freerate: 0 }
    }
}
impl Iterator for Headers<'_> {
    type Item = Header;
    fn next(&mut self) -> Option<Header> {
        while self.pos + GUARD <= self.data.len() {
            let start = self.pos;
            self.pos += 1;
            let Some(mut h) = decode_header(self.data,start) else {
                self.synced = false;
                continue;
            };
            if h.bitrate == 0 {
                if !self.synced || self.freerate == 0 || (h.layer == 3 && self.freerate > 640000) {
                    let Some(rate) = h.free_bitrate(self.data) else {
                        self.synced = false;
                        continue;
                    };
                    self.freerate = rate;
                }
                h.bitrate = self.freerate;
            }
            let next = start + h.length();
            if next + GUARD > self.data.len() { return None; }
            if !self.synced && !sync(&self.data[next..]) { continue; }
            self.synced = true;
            self.pos = next;
            return Some(h);
        }
        None
    }
}
