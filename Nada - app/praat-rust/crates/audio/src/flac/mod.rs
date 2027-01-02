/* libFLAC - Free Lossless Audio Codec library
 * Copyright (C) 2000-2009  Josh Coalson
 * Copyright (C) 2011-2025  Xiph.Org Foundation
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions
 * are met:
 *
 * - Redistributions of source code must retain the above copyright
 * notice, this list of conditions and the following disclaimer.
 *
 * - Redistributions in binary form must reproduce the above copyright
 * notice, this list of conditions and the following disclaimer in the
 * documentation and/or other materials provided with the distribution.
 *
 * - Neither the name of the Xiph.org Foundation nor the names of its
 * contributors may be used to endorse or promote products derived from
 * this software without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
 * ``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
 * LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
 * A PARTICULAR PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL THE FOUNDATION OR
 * CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
 * EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
 * PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
 * PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
 * LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
 * NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
 * SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
 */
//! external/flac/flac_stream_decoder.c, flujo FLAC nativo con callback de escritura.
mod bitreader;
mod crc;
mod fixed;
mod lpc;
mod metadata;
pub use metadata::{seektable_is_legal, seektable_sort, CueTrack, Metadata, SeekPoint};

// external/flac/flac_format.c, FLAC__format_*.
pub fn sample_rate_is_valid(rate: u32) -> bool { rate <= 1_048_575 }

pub fn blocksize_is_subset(block: u32, rate: u32) -> bool {
    block <= 16384 && (rate > 48000 || block <= 4608)
}

pub fn sample_rate_is_subset(rate: u32) -> bool {
    sample_rate_is_valid(rate) && rate < 655360 && (rate < 65536 || rate % 10 == 0)
}
use bitreader::Bits;
use Error::*;
type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Error {
    Rewind,
    RewindSeek,
    Eof,
    LostSync,
    BadHeader,
    FrameCrcMismatch,
    UnparseableStream,
    BadMetadata,
    OutOfBounds,
    MissingFrame
}

impl Error {
    pub fn status(self) -> &'static str {
        match self {
            Rewind => "Rewinding, seeking not necessary",
            RewindSeek => "Rewinding, seeking necessary",
            Eof => "END_OF_STREAM",
            LostSync => "LOST_SYNC",
            BadHeader => "BAD_HEADER",
            FrameCrcMismatch => "FRAME_CRC_MISMATCH",
            UnparseableStream => "UNPARSEABLE_STREAM",
            BadMetadata => "BAD_METADATA",
            OutOfBounds => "OUT_OF_BOUNDS",
            MissingFrame => "MISSING_FRAME"
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct StreamInfo {
    pub min_block: usize, pub max_block: usize, pub min_frame: usize, pub max_frame: usize,
    pub rate: u32, pub channels: usize, pub bps: usize, pub samples: u64, pub md5: [u8;16]
}

pub fn stream_info(data: &[u8]) -> Result<StreamInfo> {
    if !data.starts_with(b"fLaC") { return Err(BadMetadata) }
    let mut b = Bits { data, pos: 32 };
    loop {
        let last = b.raw(1)?;
        let kind = b.raw(7)?;
        let len = b.raw(24)? as usize;
        if kind == 0 {
            if len<34 { return Err(BadMetadata) }
            let start = b.pos/8;
            return parse_info(data.get(start..start + len).ok_or(Eof)?);
        }
        if last != 0 { return Err(BadMetadata) }
        if len > data.len() - b.pos/8 { return Err(Eof); }
        b.pos += 8*len;
    }
}

fn parse_info(data: &[u8]) -> Result<StreamInfo> {
    if data.len() < 34 { return Err(BadMetadata); }
    let mut b = Bits { data, pos: 0 };
    let mut info = StreamInfo {
        min_block: b.raw(16)? as usize,
        max_block: b.raw(16)? as usize,
        min_frame: b.raw(24)? as usize,
        max_frame: b.raw(24)? as usize,
        rate: b.raw(20)? as u32,
        channels: b.raw(3)? as usize+1,
        bps: b.raw(5)? as usize+1,
        samples: b.raw(36)?,
        md5: [0;16]
    };
    for byte in &mut info.md5 { *byte = b.raw(8)? as u8 }
    Ok(info)
}

fn skip_metadata(data: &[u8]) -> Result<usize> {
    metadata::visit(data, |_, _, _| Ok(()))
}

#[derive(Clone, Copy, Debug)]
pub struct Header {
    pub sample: u64,
    pub block: usize,
    pub rate: u32,
    pub channels: usize,
    pub assignment: usize,
    pub bps: usize
}

fn read_frame_header(b: &mut Bits, info: StreamInfo) -> Result<Header> {
    let start = b.pos/8;
    let variable = b.raw(16)?&1 != 0 || info.min_block != info.max_block;
    let size = b.raw(4)? as usize;
    let freq = b.raw(4)? as usize;
    let assignment = b.raw(4)? as usize;
    let precision = b.raw(3)? as usize;
    let reserved = b.raw(1)?;
    if freq == 15 { return Err(BadHeader) }
    let number = b.utf8(variable)?;
    let block = match size {
        1 => 192, 2..=5 => 576<<(size-2),
        6 => b.raw(8)? as usize+1,
        7 => b.raw(16)? as usize+1, 8..=15 => 256<<(size-8),
        _ => 0
    };
    if block>65535 { return Err(BadHeader) }
    let rate = match freq {
        12 => b.raw(8)? as u32*1000, 13 => b.raw(16)? as u32, 14 => b.raw(16)? as u32*10,
        _ => [info.rate, 88200, 176400, 192000, 8000, 16000, 22050, 24000, 32000, 44100, 48000, 96000][freq]
    };
    if crc::crc8(&b.data[start..b.pos/8]) != b.raw(8)? as u8 { return Err(BadHeader) }
    if size == 0 || assignment>10 || precision == 3 || reserved != 0 { return Err(UnparseableStream) }
    Ok(Header {
        sample: if variable { number } else { number * info.min_block as u64 },
        block,
        rate,
        channels: if assignment < 8 { assignment + 1 } else { 2 },
        assignment,
        bps: [info.bps, 8, 12, 0, 16, 20, 24, 32][precision],
    })
}

fn read_residual_partitioned_rice(b: &mut Bits, x: &mut[i64], order: usize) -> Result<()> {
    let plen = match b.raw(2)? { 0 => 4, 1 => 5, _ => return Err(UnparseableStream) };
    let parts = 1usize<<b.raw(4)?;
    let n = x.len()/parts;
    if n<order || x.len()%parts != 0 { return Err(LostSync) }
    for p in 0..parts {
        let k = b.raw(plen)? as usize;
        let dst = &mut x[(p*n).max(order)..(p+1)*n];
        if k == (1<<plen)-1 {
            let width = b.raw(5)? as usize;
            for v in dst { *v = b.signed(width)? }
        } else { for v in dst { *v = b.rice(k)? } }
    }
    Ok(())
}

fn read_subframe(b: &mut Bits, n: usize, bps: usize) -> Result<Vec<i64>> {
    let kind = b.raw(7)? as usize;
    let wasted = if b.raw(1)? != 0 { b.unary()?+1 } else { 0 };
    if wasted >= bps || kind >= 64 { return Err(LostSync) }
    let width = bps-wasted;
    let mut x = vec![0;n];
    match kind {
        0 => x.fill(b.signed(width)?),
        1 => for v in &mut x { *v = b.signed(width)? },
        8..=12|32..=63 => {
            let order = if kind<32 { kind-8 } else { kind-31 };
            if order >= n { return Err(LostSync) }
            for v in &mut x[..order] { *v = b.signed(width)? }
            if kind<32 {
                read_residual_partitioned_rice(b, &mut x, order)?;
                fixed::restore_signal(&mut x, order);
            } else {
                let prec = b.raw(4)? as usize+1;
                if prec == 16 { return Err(LostSync) }
                let shift = b.signed(5)?;
                if shift<0 { return Err(LostSync) }
                let mut coeff = vec![0;order];
                for v in &mut coeff { *v = b.signed(prec)? }
                read_residual_partitioned_rice(b, &mut x, order)?;
                lpc::restore_signal(&mut x, &coeff, shift as u64);
            }
        }
        _ => return Err(UnparseableStream)
    }
    for v in &mut x { *v <<= wasted }
    Ok(x)
}

fn undo_channel_coding(h: Header, x: &mut[Vec<i64>]) {
    if h.assignment<8 { return }
    for i in 0..h.block {
        let (a, b) = (x[0][i], x[1][i]);
        (x[0][i], x[1][i]) = match h.assignment {
            8 => (a, a.wrapping_sub(b)),
            9 => (a.wrapping_add(b), b),
            _ => { let mid = (a<<1)|(b&1);(mid.wrapping_add(b)>>1, mid.wrapping_sub(b)>>1) }
        };
    }
}

fn read_frame(b: &mut Bits, start: usize, h: Header) -> Result<Vec<Vec<i64>>> {
    let mut x = Vec::new();
    for c in 0..h.channels {
        let side = matches!((h.assignment, c), (8|10, 1)|(9, 0));
        x.push(read_subframe(b, h.block, h.bps+side as usize)?);
    }
    if b.raw((8-b.pos%8)%8)? != 0 { return Err(LostSync) }
    if crc::crc16(&b.data[start..b.pos/8]) != b.raw(16)? as u16 { return Err(FrameCrcMismatch) }
    undo_channel_coding(h, &mut x);
    for v in x.iter_mut().flatten() {
        *v = *v as i32 as i64;
        if !matches!(*v>>(h.bps-1), -1|0) { return Err(OutOfBounds) }
    }
    Ok(x)
}

pub struct StreamDecoder<'a> { data: &'a[u8], pub info: StreamInfo }

impl<'a> StreamDecoder<'a> {
    /// FLAC__stream_decoder_finish: devuelve None si STREAMINFO no proporciona
    /// una suma. No se aplica a lecturas parciales ni cambia la ruta por defecto.
    pub fn process_with_md5<E>(
        &self,
        abort: E,
        mut write: impl FnMut(Header, &[Vec<i64>]) -> std::result::Result<(), E>,
        warn: impl FnMut(Error),
    ) -> std::result::Result<Option<bool>, E> {
        if self.info.md5 == [0; 16] {
            self.process_until_end_of_stream(abort, write, warn)?;
            return Ok(None);
        }
        let mut digest = md5::Md5::new();
        self.process_until_end_of_stream(abort, |h, channels| {
            // write_audio_frame_to_client_ y FLAC__MD5Accumulate. En huecos,
            // el bloque de silencio puede ser más largo que h.block.
            let width = h.bps.div_ceil(8);
            for i in 0..h.block {
                for channel in channels {
                    digest.update(&channel[i].to_le_bytes()[..width]);
                }
            }
            write(h, channels)
        }, warn)?;
        Ok(Some(digest.finish() == self.info.md5))
    }
    pub fn new(data: &'a[u8]) -> Result<Self> { Ok(Self { data, info: stream_info(data)? }) }
    /// Para FLAC__stream_decoder_seek_absolute: muestra y byte en que empieza cada bloque. libFLAC busca por tanteo; en un archivo sano el bloque hallado es el mismo.
    pub fn index(&self) -> Vec<(u64, usize)> {
        let (data, mut v, mut next) = (self.data, Vec::new(), 0);
        let Ok(mut i) = skip_metadata(data) else { return v };
        while i+1<data.len() {
            if data[i] == 255 && data[i+1]>>1 == 124 {
                if let Ok(h) = read_frame_header(&mut Bits { data, pos: i*8 }, self.info) {
                    if h.sample == next && h.channels == self.info.channels && h.bps == self.info.bps {
                        v.push((h.sample, i));
                        next += h.block as u64;
                    }
                }
            }
            i += 1;
        }
        v
    }
    /// FLAC__stream_decoder_seek_absolute (la muestra se cuenta desde 0) y después FLAC__stream_decoder_process_single mientras `write` devuelva true.
    /// El primer bloque llega recortado por delante. None: no se puede ir a esa muestra; Some(false): el archivo se acaba antes.
    pub fn seek_and_process(&self, index: &[(u64, usize)], sample: u64, mut write: impl FnMut(Header, &[&[i64]]) -> bool) -> Option<bool> {
        if self.info.samples > 0 && sample >= self.info.samples { return None }
        let k = index.partition_point(|x| x.0 <= sample).checked_sub(1)?;
        for &(_, i) in &index[k..] {
            let mut b = Bits { data: self.data, pos: i*8 };
            let Ok(h) = read_frame_header(&mut b, self.info) else { continue };
            let Ok(x) = read_frame(&mut b, i, h) else { continue };
            let skip = sample.saturating_sub(h.sample) as usize;
            if skip >= h.block { continue }
            let x: Vec<&[i64]> = x.iter().map(|c| &c[skip..]).collect();
            if !write(Header { sample: h.sample+skip as u64, block: h.block-skip, ..h }, &x) { return Some(true) }
        }
        Some(false)
    }
    pub fn process_until_end_of_stream<E>(
        &self,
        abort: E,
        mut write: impl FnMut(Header, &[Vec<i64>]) -> std::result::Result<(), E>,
        mut warn: impl FnMut(Error),
    ) -> std::result::Result<(), E> {
        let data = self.data;
        let Ok(mut i) = skip_metadata(data) else { return Ok(()) };
        let mut last: Option<Header> = None;
        let mut error_sent = false;
        while i<data.len() {
            let start = i;
            while i+1<data.len() && !(data[i] == 255 && data[i+1]>>1 == 124) { i += 1 }
            if i != start || data[i] != 255 { warn(LostSync);error_sent = true }
            if i+1 >= data.len() { break }
            let mut b = Bits { data, pos: i*8 };
            let h = match read_frame_header(&mut b, self.info) {
                Ok(h) => h,
                Err(Eof) => return Err(abort),
                Err(e) => { warn(e);error_sent = true;i = b.pos/8;continue }
            };
            match read_frame(&mut b, i, h) {
                Err(e) => {
                    if e != Eof {
                        warn(e);
                        if b.pos%8 != 0 && b.raw(8-b.pos%8).unwrap_or(0) != 0 { warn(LostSync) }
                    }
                    // bitreader_read_from_client_ descarta las palabras completas ya consumidas.
                    let consumed = b.pos/8;
                    if e == Eof || consumed>i+8192 {
                        warn(RewindSeek);
                        i = consumed/4*4;
                    } else {
                        warn(Rewind);
                        i += 3;
                    }
                    error_sent = true;
                }
                Ok(x) => {
                    if let Some(mut prev) = last {
                        let end = prev.sample+prev.block as u64;
                        if h.sample>end {
                            if !error_sent { warn(MissingFrame) }
                            if prev.rate == h.rate && prev.channels == h.channels && prev.bps == h.bps && prev.block >= 16 {
                                let mut gap = ((h.sample-end) as u32 as usize).min(5*h.rate as usize).min(50*prev.block);
                                let silence = vec![vec![0;prev.block];prev.channels];
                                while gap>0 {
                                    prev.sample += prev.block as u64;
                                    prev.block = gap.min(prev.block);
                                    write(prev, &silence)?;
                                    gap -= prev.block;
                                }
                            }
                        }
                    }
                    write(h, &x)?;
                    last = Some(h);error_sent = false;i = b.pos/8;
                }
            }
        }
        Ok(())
    }
}

mod bitwriter;
mod encoder;
mod framing;
mod md5;
mod window;
pub use encoder::StreamEncoder;

