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
//! external/flac/flac_stream_decoder.c, read_metadata_* sobre bloques acotados.
use super::{Error::{BadMetadata, Eof}, Result, StreamDecoder, StreamInfo};

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct SeekPoint {
    pub sample_number: u64,
    pub stream_offset: u64,
    pub frame_samples: u16,
}

// external/flac/flac_format.c, FLAC__format_seektable_is_legal.
pub fn seektable_is_legal(points: &[SeekPoint]) -> bool {
    points.len() <= 0xff_ffff / 18 && points.windows(2).all(|pair| {
        pair[1].sample_number == u64::MAX || pair[1].sample_number > pair[0].sample_number
    })
}

/// FLAC__format_seektable_sort. Mantiene las reservas existentes y devuelve
/// el tamaño sin duplicados, antes de rellenar las posiciones libres.
pub fn seektable_sort(points: &mut [SeekPoint]) -> usize {
    points.sort_unstable_by_key(|p| p.sample_number);
    let mut used = 0;
    for i in 0..points.len() {
        let sample = points[i].sample_number;
        if sample != u64::MAX && used > 0 && points[used - 1].sample_number == sample {
            continue;
        }
        points[used] = points[i];
        used += 1;
    }
    points[used..].fill(SeekPoint { sample_number: u64::MAX, stream_offset: 0, frame_samples: 0 });
    used
}

#[derive(Debug)]
pub struct CueTrack<'a> {
    pub offset: u64,
    pub number: u8,
    pub isrc: &'a [u8],
    pub non_audio: bool,
    pub pre_emphasis: bool,
    pub indices: Vec<(u64, u8)>,
}

#[derive(Debug)]
pub enum Metadata<'a> {
    StreamInfo(StreamInfo),
    Padding(usize),
    Application([u8; 4], &'a [u8]),
    SeekTable(Vec<SeekPoint>),
    VorbisComment { vendor: &'a [u8], entries: Vec<&'a [u8]> },
    CueSheet { catalog: &'a [u8], lead_in: u64, is_cd: bool, tracks: Vec<CueTrack<'a>> },
    Picture {
        kind: u32, mime: &'a [u8], description: &'a [u8],
        width: u32, height: u32, depth: u32, colors: u32, data: &'a [u8],
    },
    Raw(u8, &'a [u8]),
}

pub(super) fn visit<'a>(
    data: &'a [u8], mut callback: impl FnMut(bool, u8, &'a [u8]) -> Result<()>,
) -> Result<usize> {
    let mut rest = data.strip_prefix(b"fLaC").ok_or(BadMetadata)?;
    loop {
        let header = rest.get(..4).ok_or(Eof)?;
        let last = header[0] & 128 != 0;
        let len = u32::from_be_bytes([0, header[1], header[2], header[3]]) as usize;
        callback(last, header[0] & 127, rest.get(4..4 + len).ok_or(Eof)?)?;
        rest = &rest[4 + len..];
        if last { return Ok(data.len() - rest.len()); }
    }
}

fn take<'a>(data: &mut &'a [u8], len: usize) -> Result<&'a [u8]> {
    let part = data.get(..len).ok_or(BadMetadata)?;
    *data = &data[len..];
    Ok(part)
}

fn word(data: &mut &[u8]) -> Result<u32> {
    Ok(u32::from_be_bytes(take(data, 4)?.try_into().unwrap()))
}

fn comments(mut data: &[u8]) -> Result<Metadata<'_>> {
    let mut entries = Vec::new();
    if data.len() < 8 { return Err(BadMetadata); }
    let len = word(&mut data)?.swap_bytes() as usize;
    if len > data.len() - 4 { return Err(BadMetadata); }
    let vendor = take(&mut data, len)?;
    let count = word(&mut data)?.swap_bytes();
    if count > 100_000 { return Err(BadMetadata); }
    for _ in 0..count {
        if data.len() < 4 { break; }
        let size = word(&mut data)?.swap_bytes() as usize;
        entries.push(take(&mut data, size)?);
    }
    if !data.is_empty() { return Err(BadMetadata); }
    Ok(Metadata::VorbisComment { vendor, entries })
}

fn cuesheet(mut data: &[u8]) -> Result<Metadata<'_>> {
    let header = take(&mut data, 396)?;
    let count = header[395];
    if count == 0 { return Err(BadMetadata); }
    let mut tracks = Vec::new();
    for _ in 0..count {
        let track = take(&mut data, 36)?;
        let mut indices = Vec::new();
        for _ in 0..track[35] {
            let index = take(&mut data, 12)?;
            indices.push((u64::from_be_bytes(index[..8].try_into().unwrap()), index[8]));
        }
        tracks.push(CueTrack {
            offset: u64::from_be_bytes(track[..8].try_into().unwrap()),
            number: track[8], isrc: &track[9..21], non_audio: track[21] & 128 != 0,
            pre_emphasis: track[21] & 64 != 0, indices,
        });
    }
    if !data.is_empty() { return Err(BadMetadata); }
    Ok(Metadata::CueSheet {
        catalog: &header[..128], lead_in: u64::from_be_bytes(header[128..136].try_into().unwrap()),
        is_cd: header[136] & 128 != 0, tracks,
    })
}

fn picture(mut data: &[u8]) -> Result<Metadata<'_>> {
    let kind = word(&mut data)?;
    let len = word(&mut data)? as usize;
    let mime = take(&mut data, len)?;
    let len = word(&mut data)? as usize;
    let description = take(&mut data, len)?;
    let width = word(&mut data)?;
    let height = word(&mut data)?;
    let depth = word(&mut data)?;
    let colors = word(&mut data)?;
    let len = word(&mut data)? as usize;
    let bytes = take(&mut data, len)?;
    if !data.is_empty() { return Err(BadMetadata); }
    Ok(Metadata::Picture {
        kind: if kind < 21 { kind } else { 0 }, mime, description,
        width, height, depth, colors, data: bytes,
    })
}

impl<'a> StreamDecoder<'a> {
    /// Solicita todos los bloques. Devuelve el desplazamiento del primer cuadro.
    pub fn read_metadata(&self, mut callback: impl FnMut(bool, Metadata<'a>)) -> Result<usize> {
        visit(self.data, |last, kind, mut data| {
            let block = match kind {
                0 => Metadata::StreamInfo(super::parse_info(data)?),
                1 => Metadata::Padding(data.len()),
                2 => Metadata::Application(take(&mut data, 4)?.try_into().unwrap(), data),
                3 if data.is_empty() => return Ok(()),
                3 => {
                    if data.len() % 18 != 0 { return Err(BadMetadata); }
                    Metadata::SeekTable(data.chunks_exact(18).map(|p| SeekPoint {
                        sample_number: u64::from_be_bytes(p[..8].try_into().unwrap()),
                        stream_offset: u64::from_be_bytes(p[8..16].try_into().unwrap()),
                        frame_samples: u16::from_be_bytes(p[16..].try_into().unwrap()),
                    }).collect())
                }
                4 => comments(data)?,
                5 => cuesheet(data)?,
                6 => picture(data)?,
                _ => Metadata::Raw(kind, data),
            };
            callback(last, block);
            Ok(())
        })
    }
}
