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
//! external/flac/flac_stream_encoder_framing.c y flac_format.c
use super::{bitwriter::BitWriter, crc, StreamInfo};

pub fn metadata(i: StreamInfo) -> Vec<u8> {
    let mut w = BitWriter::default();
    w.bytes.extend_from_slice(b"fLaC\0\0\0\x22");
    w.put(i.min_block as i64, 16);
    w.put(i.max_block as i64, 16);
    w.put(i.min_frame as i64, 24);
    w.put(i.max_frame as i64, 24);
    w.put(i.rate as i64, 20);
    w.put(i.channels as i64 - 1, 3);
    w.put(i.bps as i64 - 1, 5);
    w.put(i.samples as i64, 36);
    w.bytes.extend_from_slice(&i.md5);
    let vendor = b"reference libFLAC 1.5.0 20250211";
    w.put(0x84, 8);
    w.put(vendor.len() as i64 + 8, 24);
    w.bytes.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
    w.bytes.extend_from_slice(vendor);
    w.put(0, 32);
    w.bytes
}

pub fn frame_header(info: StreamInfo, number: u32, size: usize, assignment: usize) -> BitWriter {
    let mut w = BitWriter::default();
    w.put(0xfff8, 16);
    let block = match size {
        192 => 1, 576 => 2, 1152 => 3, 2304 => 4, 4608 => 5,
        256..=32768 if size.is_power_of_two() => size.ilog2() as i64,
        ..=255 => 6,
        _ => 7,
    };
    w.put(block, 4);
    let rate = info.rate as i64;
    let code = match rate {
        88200 => 1, 176400 => 2, 192000 => 3, 8000 => 4,
        16000 => 5, 22050 => 6, 24000 => 7, 32000 => 8,
        44100 => 9, 48000 => 10, 96000 => 11,
        _ if rate <= 255000 && rate % 1000 == 0 => 12,
        _ if rate <= 655350 && rate % 10 == 0 => 14,
        _ if rate <= 65535 => 13,
        _ => 0,
    };
    w.put(code, 4);
    w.put(assignment as i64, 4);
    w.put(match info.bps {8=>1, 12=>2, 16=>4, 20=>5, 24=>6, 32=>7, _=>0}, 3);
    w.put(0, 1);
    w.utf8(number);
    match block {
        6 => w.put(size as i64 - 1, 8),
        7 => w.put(size as i64 - 1, 16),
        _ => {}
    }
    match code {
        12 => w.put(rate / 1000, 8),
        13 => w.put(rate, 16),
        14 => w.put(rate / 10, 16),
        _ => {}
    }
    w.bytes.push(crc::crc8(&w.bytes));
    w
}
