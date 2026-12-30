/*
 * Praat wrappers for libMAD (MPEG Audio Decoder) Copyright 2007 Erez Volk
 *
 * This code is free software; you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation; either version 2 of the License, or (at
 * your option) any later version.
 *
 * This code is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
 * See the GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this work. If not, see <http://www.gnu.org/licenses/>.
 *
 *
 *
 * Exact seeking in an MP3 file turns out to be quite complex.
 *
 * For constant bit rate (CBR) files, frame size is fixed and we can calculate
 * in advance the location of every frame.
 *
 * For variable bit rate (VBR) files, no option gives us more than a rough
 * estimate of where every percent of the file is lcoated, with no way of
 * checking (after we make a seek) where we ended up.  The only reliable way we
 * have, then, is to scan the entire file in advance and keep a table with the
 * offsets of all (or some) frames.  In the worst case, we will have to scan
 * the file *twice*, since we can't know the exact number of frames.
 *
 * What's worse, there is no guaranteed standard way of checking whether an MP3
 * file is CBR or VBR.  We therefore use the following compromise, which is
 * guaranteed to work on all files:
 *
 * - If there is a Xing header, read it to get the number of frames.
 * - Otherwise *estimate* the number of frames.
 * - Keep a reasonably (?) sized table of "key" offsets.
 * - Scan all the headers and keep required offsets in the table.
 * - After the scan, we also know the precise number of frames and samples.
 *
 * TODO: Find exactly what the encoder delay is.
 *       (see http://mp3decoders.mp3-tech.org/decoders_lame.html)
 * TODO: Compensate for end padding.
 * TODO: Better conversion to short.
 *
 */
//! external/mp3/mp3.cpp, Erez Volk. Salto de ID3v2 de David Weenink (2015).
pub mod mad_frame;
use mad_frame::{Header, Headers};
const MAX_LOCATIONS: usize = 1024;
const DELAY: usize = 529 + 96;

pub fn recognize(data: &[u8]) -> bool {
    data.len() >= 3 && (data.starts_with(b"ID3") || (data[0] == 255 &&
        matches!(data[1] & 0xfe, 0xfa|0xfc|0xfe|0xf2|0xf4|0xf6|0xe2)))
}

fn id3_size(data: &[u8]) -> usize {
    if data.len() >= 10 && data.starts_with(b"ID3") && data[3] != 255 && data[4] != 255
        && data[6..10].iter().all(|&x| x < 128) {
        10 + data[6..10].iter().fold(0, |size,&x| (size << 7) | x as usize)
    } else { 0 }
}

fn check_xing(data: &[u8], h: Header) -> Option<usize> {
    if h.layer != 3 { return None; }
    let side = match (h.lsf,h.channels) {
        (true,1) => 9, (false,2) => 32, _ => 17,
    };
    let offset = h.offset + 4 + 2*h.protected as usize + side;
    let anc = data.get(offset..offset+12)?;
    if !matches!(&anc[..4], b"Xing"|b"Info") || anc[7] & 1 == 0 { return None; }
    Some(u32::from_be_bytes(anc[8..12].try_into().ok()?) as usize)
}

#[derive(Debug)]
pub struct Mp3File {
    pub channels: usize,
    pub frequency: usize,
    pub samples_per_frame: usize,
    pub frames: usize,
    pub frames_per_location: usize,
    pub locations: Vec<usize>,
    pub id3_size: usize,
    pub xing: bool,
}

impl Mp3File {
    pub fn analyze(data: &[u8]) -> Option<Self> {
        let id3_size = id3_size(data);
        let mut headers = Headers::new(data, id3_size);
        let mut h = headers.next()?;
        let xing = check_xing(data, h);
        let estimate = if let Some(count) = xing {
            count
        } else {
            let first = h.offset;
            h = headers.next()?;
            // mp3f_analyze hace fseek(+id3TagSize_bytes, SEEK_END).
            (data.len() + id3_size) / (h.offset - first)
        };
        let mut file = Self {
            channels: h.channels, frequency: h.rate, samples_per_frame: h.samples,
            frames: 0, frames_per_location: estimate.div_ceil(MAX_LOCATIONS).max(1),
            locations: Vec::new(), id3_size, xing: xing.is_some(),
        };
        for frame in Headers::new(data, id3_size) {
            if (frame.channels, frame.rate, frame.samples) != (h.channels, h.rate, h.samples) {
                return None;
            }
            if file.frames % file.frames_per_location == 0 && file.locations.len() < MAX_LOCATIONS {
                file.locations.push(frame.offset);
            }
            file.frames += 1;
        }
        (file.frames * file.samples_per_frame >= DELAY).then_some(file)
    }

    pub fn samples(&self) -> usize { self.frames*self.samples_per_frame - DELAY }

    /// Posición en bytes y muestras a descartar en mp3f_seek.
    pub fn seek(&self, sample: usize) -> Option<(usize,usize)> {
        let target = sample.checked_add(DELAY)?;
        let frame = (target/self.samples_per_frame).saturating_sub(2);
        let index = (frame/self.frames_per_location).min(self.locations.len().checked_sub(1)?);
        let base = index*self.frames_per_location*self.samples_per_frame;
        Some((self.locations[index],target-base))
    }
}

mod mad_bands;
mod mad_layer3;
mod mad_transform;
mod mad_huffman;
mod mad_rq;
mod mad_imdct;
mod mad_bit;
mod mad_fixed;
mod mad_layer12;
mod mad_d;
mod mad_qc;
mod mad_sf;
mod mad_synth;
use mad_fixed::mul;

impl Mp3File {
    /// mp3f_read y mp3f_mad_report_samples para el camino síncrono.
    pub fn read(&self, data: &[u8], start: usize, count: usize,
                mut callback: impl FnMut(usize, &[i32])) -> Option<()> {
        let (offset,mut skip) = self.seek(start)?;
        let mut remaining = count;
        let mut synth = [mad_synth::Synth::default(),mad_synth::Synth::default()];
        let mut layer3 = mad_layer3::Layer3::default();
        let mut first = offset != 0;
        for h in Headers::new(data,offset) {
            if h.channels != self.channels { return None; }
            let mut sub = [[[0;32];36];2];
            let decoded = if h.layer == 3 {
                layer3.decode(h,&data[h.offset..],&mut sub)
            } else {
                mad_layer12::decode(h,&data[h.offset..h.offset+h.length()],&mut sub)
            };
            if decoded.is_none() { continue; }
            if first && h.offset > offset { skip = skip.saturating_sub(h.samples); }
            first = false;
            let begin = skip.min(h.samples);
            let n = remaining.min(h.samples-begin);
            for ch in 0..h.channels {
                let mut pcm = [0;1152];
                for s in 0..h.samples/32 {
                    pcm[s*32..s*32+32].copy_from_slice(&synth[ch].full(&sub[ch][s]));
                }
                if n > 0 { callback(ch,&pcm[begin..begin+n]); }
            }
            remaining -= n;
            skip -= begin;
            if remaining == 0 { break; }
        }
        Some(())
    }
}

pub fn sample_to_short(sample: i32) -> i16 {
    (sample.wrapping_add(1<<12).clamp(-(1<<28),(1<<28)-1) >> 13) as i16
}
