// external/lame/VbrTag.c (Praat 7.0.04)
/*
 *      Xing VBR tagging for LAME.
 *
 *      Copyright (c) 1999 A.L. Faber
 *      Copyright (c) 2001 Jonathan Dee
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
//! CheckVbrTag está en #if 0. Las trazas de DEBUG_VBRTAG y DEBUG_VBR_SEEKING_TABLE no se compilan en Praat.
#![allow(non_snake_case, non_camel_case_types)]
use super::bitstream::{add_dummy_byte, CRC_writeheader};
use super::tables::{bitrate_table, samplerate_table};
use super::tipos::*;
use super::util::BitrateIndex;
use std::io::{Read, Seek, SeekFrom, Write};

pub const FRAMES_FLAG: i32 = 0x0001;
pub const BYTES_FLAG: i32 = 0x0002;
pub const TOC_FLAG: i32 = 0x0004;
pub const VBR_SCALE_FLAG: i32 = 0x0008;
pub const NUMTOCENTRIES: usize = 100;

// structure to receive extracted header; toc may be NULL
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VBRTAGDATA {
    pub h_id: i32,          // from MPEG header, 0=MPEG2, 1=MPEG1
    pub samprate: i32,      // determined from MPEG header
    pub flags: i32,         // from Vbr header data
    pub frames: i32,        // total bit stream frames from Vbr header data
    pub bytes: i32,         // total bit stream bytes from Vbr header data
    pub vbr_scale: i32,     // encoded vbr scale from Vbr header data
    pub toc: Option<Vec<u8>>,   // may be NULL if toc not desired
    pub headersize: i32,    // size of VBR header, in bytes
    pub enc_delay: i32,     // encoder delay
    pub enc_padding: i32,   // encoder paddign added at end of stream
}

/* 4 bytes for Header Tag, 4 for Header Flags, 100 for entry (NUMTOCENTRIES), 4 for FRAME SIZE, 4 for STREAM_SIZE,
   4 for VBR SCALE (a VBR quality indicator: 0=best 100=worst), 20 bytes for LAME tag. */
const VBRHEADERSIZE: usize = NUMTOCENTRIES + 4 + 4 + 4 + 4 + 4;
const LAMEHEADERSIZE: usize = VBRHEADERSIZE + 9 + 1 + 1 + 8 + 1 + 1 + 3 + 1 + 1 + 2 + 4 + 2 + 2;
const MAXFRAMESIZE: usize = 2880;   // or 0xB40, the max freeformat 640 32kHz framesize
// the size of the Xing header (MPEG1 and MPEG2) in kbps
const XING_BITRATE1: i32 = 128;
const XING_BITRATE2: i32 = 64;
const XING_BITRATE25: i32 = 32;
#[allow(non_upper_case_globals)]
const VBRTag0: &[u8; 4] = b"Xing";
#[allow(non_upper_case_globals)]
const VBRTag1: &[u8; 4] = b"Info";

/* Lookup table for fast CRC computation. See 'CRC_update_lookup'. Uses the polynomial x^16+x^15+x^2+1 */
#[allow(non_upper_case_globals)]
static crc16_lookup: [u16; 256] = [
    0x0000, 0xC0C1, 0xC181, 0x0140, 0xC301, 0x03C0, 0x0280, 0xC241,
    0xC601, 0x06C0, 0x0780, 0xC741, 0x0500, 0xC5C1, 0xC481, 0x0440,
    0xCC01, 0x0CC0, 0x0D80, 0xCD41, 0x0F00, 0xCFC1, 0xCE81, 0x0E40,
    0x0A00, 0xCAC1, 0xCB81, 0x0B40, 0xC901, 0x09C0, 0x0880, 0xC841,
    0xD801, 0x18C0, 0x1980, 0xD941, 0x1B00, 0xDBC1, 0xDA81, 0x1A40,
    0x1E00, 0xDEC1, 0xDF81, 0x1F40, 0xDD01, 0x1DC0, 0x1C80, 0xDC41,
    0x1400, 0xD4C1, 0xD581, 0x1540, 0xD701, 0x17C0, 0x1680, 0xD641,
    0xD201, 0x12C0, 0x1380, 0xD341, 0x1100, 0xD1C1, 0xD081, 0x1040,
    0xF001, 0x30C0, 0x3180, 0xF141, 0x3300, 0xF3C1, 0xF281, 0x3240,
    0x3600, 0xF6C1, 0xF781, 0x3740, 0xF501, 0x35C0, 0x3480, 0xF441,
    0x3C00, 0xFCC1, 0xFD81, 0x3D40, 0xFF01, 0x3FC0, 0x3E80, 0xFE41,
    0xFA01, 0x3AC0, 0x3B80, 0xFB41, 0x3900, 0xF9C1, 0xF881, 0x3840,
    0x2800, 0xE8C1, 0xE981, 0x2940, 0xEB01, 0x2BC0, 0x2A80, 0xEA41,
    0xEE01, 0x2EC0, 0x2F80, 0xEF41, 0x2D00, 0xEDC1, 0xEC81, 0x2C40,
    0xE401, 0x24C0, 0x2580, 0xE541, 0x2700, 0xE7C1, 0xE681, 0x2640,
    0x2200, 0xE2C1, 0xE381, 0x2340, 0xE101, 0x21C0, 0x2080, 0xE041,
    0xA001, 0x60C0, 0x6180, 0xA141, 0x6300, 0xA3C1, 0xA281, 0x6240,
    0x6600, 0xA6C1, 0xA781, 0x6740, 0xA501, 0x65C0, 0x6480, 0xA441,
    0x6C00, 0xACC1, 0xAD81, 0x6D40, 0xAF01, 0x6FC0, 0x6E80, 0xAE41,
    0xAA01, 0x6AC0, 0x6B80, 0xAB41, 0x6900, 0xA9C1, 0xA881, 0x6840,
    0x7800, 0xB8C1, 0xB981, 0x7940, 0xBB01, 0x7BC0, 0x7A80, 0xBA41,
    0xBE01, 0x7EC0, 0x7F80, 0xBF41, 0x7D00, 0xBDC1, 0xBC81, 0x7C40,
    0xB401, 0x74C0, 0x7580, 0xB541, 0x7700, 0xB7C1, 0xB681, 0x7640,
    0x7200, 0xB2C1, 0xB381, 0x7340, 0xB101, 0x71C0, 0x7080, 0xB041,
    0x5000, 0x90C1, 0x9181, 0x5140, 0x9301, 0x53C0, 0x5280, 0x9241,
    0x9601, 0x56C0, 0x5780, 0x9741, 0x5500, 0x95C1, 0x9481, 0x5440,
    0x9C01, 0x5CC0, 0x5D80, 0x9D41, 0x5F00, 0x9FC1, 0x9E81, 0x5E40,
    0x5A00, 0x9AC1, 0x9B81, 0x5B40, 0x9901, 0x59C0, 0x5880, 0x9841,
    0x8801, 0x48C0, 0x4980, 0x8941, 0x4B00, 0x8BC1, 0x8A81, 0x4A40,
    0x4E00, 0x8EC1, 0x8F81, 0x4F40, 0x8D01, 0x4DC0, 0x4C80, 0x8C41,
    0x4400, 0x84C1, 0x8581, 0x4540, 0x8701, 0x47C0, 0x4680, 0x8641,
    0x8201, 0x42C0, 0x4380, 0x8341, 0x4100, 0x81C1, 0x8081, 0x4040,
];

// robert 2000-11-29: Xing seek table; the bag holds the cumulative sum of bitrates
fn addVbr(v: &mut VBR_seek_info_t, bitrate: i32) {
    v.nVbrNumFrames = v.nVbrNumFrames.wrapping_add(1);
    v.sum = v.sum.wrapping_add(bitrate);
    v.seen += 1;
    if v.seen < v.want { return; }
    if v.pos < v.size {
        v.bag[v.pos as usize] = v.sum;
        v.pos += 1;
        v.seen = 0;
    }
    if v.pos == v.size {
        for i in (1..v.size as usize).step_by(2) { v.bag[i / 2] = v.bag[i]; }
        v.want *= 2;
        v.pos /= 2;
    }
}

fn Xing_seek_table(v: &VBR_seek_info_t, t: &mut [u8]) {
    if v.pos <= 0 { return; }
    for i in 1..NUMTOCENTRIES {
        let j = i as f32 / NUMTOCENTRIES as f32;
        let indx = Min(((j * v.pos as f32) as f64).floor() as i32, v.pos - 1);
        let act = v.bag[indx as usize] as f32;
        let sum = v.sum as f32;
        t[i] = Min((256.0 * act as f64 / sum as f64) as i32, 255) as u8;
    }
}

// AddVbrFrame: Add VBR entry, used to fill the VBR the TOC entries
pub fn AddVbrFrame(gfc: &mut lame_internal_flags) {
    let kbps = bitrate_table[gfc.cfg.version as usize][gfc.ov_enc.bitrate_index as usize];
    debug_assert!(!gfc.VBR_seek_table.bag.is_empty());
    addVbr(&mut gfc.VBR_seek_table, kbps);
}

// big endian
fn ExtractI4(buf: &[u8]) -> i32 { i32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) }
fn CreateI4(buf: &mut [u8], nValue: u32) { buf[..4].copy_from_slice(&nValue.to_be_bytes()) }
fn CreateI2(buf: &mut [u8], nValue: i32) { buf[..2].copy_from_slice(&(nValue as u16).to_be_bytes()) }

fn IsVbrTag(buf: &[u8]) -> bool { buf[..4] == *VBRTag0 || buf[..4] == *VBRTag1 }

// Same as GetVbrTag below, but only checks for the Xing tag. requires buf to contain only 40 bytes
fn setLameTagFrameHeader(gfc: &lame_internal_flags, buffer: &mut [u8]) {
    let (cfg, eov) = (&gfc.cfg, &gfc.ov_enc);
    let mut pon = |b: usize, n: u32, v: i32| buffer[b] = ((buffer[b] as i32) << n | v & !(-1 << n)) as u8;
    pon(0, 8, 0xff);
    pon(1, 3, 7);
    pon(1, 1, if cfg.samplerate_out < 16000 { 0 } else { 1 });
    pon(1, 1, cfg.version);
    pon(1, 2, 4 - 3);
    pon(1, 1, if cfg.error_protection == 0 { 1 } else { 0 });
    pon(2, 4, eov.bitrate_index);
    pon(2, 2, cfg.samplerate_index);
    pon(2, 1, 0);
    pon(2, 1, cfg.extension);
    pon(3, 2, cfg.mode as i32);
    pon(3, 2, eov.mode_ext);
    pon(3, 1, cfg.copyright);
    pon(3, 1, cfg.original);
    pon(3, 2, cfg.emphasis);
    /* the default VBR header. 48 kbps layer III, no padding, no crc; but sampling freq, mode and copyright/copy protection taken from first valid frame */
    buffer[0] = 0xff;
    let abyte = buffer[1] & 0xf1;
    let bitrate = if cfg.vbr == vbr_off { cfg.avg_bitrate } else { kbps_de_Xing(cfg) };
    let bbyte = if cfg.free_format != 0 { 0 } else { (16 * BitrateIndex(bitrate, cfg.version, cfg.samplerate_out)) as u8 };
    // Use as much of the info from the real frames in the Xing header: samplerate, channels, crc, etc...
    if cfg.version == 1 { buffer[1] = abyte | 0x0a; }   // MPEG1
    else { buffer[1] = abyte | 0x02; }   // MPEG2
    // AF keep also private bit
    buffer[2] = bbyte | buffer[2] & 0x0d;   // 64kbs MPEG1 frame / MPEG2 frame
}

/// Elección de la velocidad de la trama de Xing, repetida en setLameTagFrameHeader e InitVbrTag.
fn kbps_de_Xing(cfg: &SessionConfig_t) -> i32 {
    if cfg.version == 1 { XING_BITRATE1 } else if cfg.samplerate_out < 16000 { XING_BITRATE25 } else { XING_BITRATE2 }
}

pub fn GetVbrTag(pTagData: &mut VBRTAGDATA, buf: &[u8]) -> i32 {
    // get Vbr header data
    pTagData.flags = 0;
    // get selected MPEG header data
    let h_layer = (buf[1] >> 1) & 3;
    if h_layer != 0x01 { return 0; }   // the following code assumes Layer-3, so give up here
    let h_id = ((buf[1] >> 3) & 1) as usize;
    let h_sr_index = ((buf[2] >> 2) & 3) as usize;
    let h_mode = (buf[3] >> 6) & 3;
    let h_bitrate = bitrate_table[h_id][((buf[2] >> 4) & 0xf) as usize];
    // check for FFE syncword
    pTagData.samprate = if buf[1] >> 4 == 0xE { samplerate_table[2][h_sr_index] } else { samplerate_table[h_id][h_sr_index] };
    // determine offset of header
    let mut p = if h_id != 0 { if h_mode != 3 { 32 + 4 } else { 17 + 4 } }   // mpeg1
        else if h_mode != 3 { 17 + 4 } else { 9 + 4 };   // mpeg2
    if !IsVbrTag(&buf[p..]) { return 0; }
    p += 4;
    pTagData.h_id = h_id as i32;
    let head_flags = ExtractI4(&buf[p..]);   // get flags
    pTagData.flags = head_flags;
    p += 4;
    if head_flags & FRAMES_FLAG != 0 { pTagData.frames = ExtractI4(&buf[p..]); p += 4; }
    if head_flags & BYTES_FLAG != 0 { pTagData.bytes = ExtractI4(&buf[p..]); p += 4; }
    if head_flags & TOC_FLAG != 0 {
        if let Some(t) = &mut pTagData.toc { t[..NUMTOCENTRIES].copy_from_slice(&buf[p..p + NUMTOCENTRIES]); }
        p += NUMTOCENTRIES;
    }
    pTagData.vbr_scale = -1;
    if head_flags & VBR_SCALE_FLAG != 0 { pTagData.vbr_scale = ExtractI4(&buf[p..]); p += 4; }
    pTagData.headersize = (h_id as i32 + 1) * 72000 * h_bitrate / pTagData.samprate;
    p += 21;
    let mut enc_delay = ((buf[p] as i32) << 4) + (buf[p + 1] >> 4) as i32;
    let mut enc_padding = (((buf[p + 1] & 0x0F) as i32) << 8) + buf[p + 2] as i32;
    // check for reasonable values (this may be an old Xing header, not a INFO tag)
    if enc_delay < 0 || enc_delay > 3000 { enc_delay = -1; }
    if enc_padding < 0 || enc_padding > 3000 { enc_padding = -1; }
    pTagData.enc_delay = enc_delay;
    pTagData.enc_padding = enc_padding;
    1   // success
}

// InitVbrTag: Initializes the header, and write empty frame to stream
pub fn InitVbrTag(gfp: &mut lame_global_flags) -> i32 {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return -1 };
    /* we shold really allocate the size of the frame needed: 32kbs is enough for MPEG2.5 / 64 for MPEG2 / 128 for MPEG1.
       TOC shouldn't take into account the size of the VBR header itself, too */
    let cfg = gfc.cfg;
    let kbps_header = if cfg.vbr == vbr_off { cfg.avg_bitrate } else { kbps_de_Xing(&cfg) };
    // make sure LAME Header fits into Frame
    let total_frame_size = (cfg.version + 1) * 72000 * kbps_header / cfg.samplerate_out;
    let header_size = cfg.sideinfo_len + LAMEHEADERSIZE as i32;
    gfc.VBR_seek_table.TotalFrameSize = total_frame_size as u32;
    if total_frame_size < header_size || total_frame_size > MAXFRAMESIZE as i32 {
        gfc.cfg.write_lame_tag = 0;   // disable tag, it wont fit
        return 0;
    }
    let v = &mut gfc.VBR_seek_table;
    v.nVbrNumFrames = 0;
    v.nBytesWritten = 0;
    v.sum = 0;
    v.seen = 0;
    v.want = 1;
    v.pos = 0;
    if v.bag.is_empty() { v.bag = vec![0; 400]; v.size = 400; }
    // write dummy VBR tag of all 0's into bitstream
    let mut buffer = [0u8; MAXFRAMESIZE];
    setLameTagFrameHeader(gfc, &mut buffer);
    let n = gfc.VBR_seek_table.TotalFrameSize as usize;
    for &b in &buffer[..n] { add_dummy_byte(gfc, b, 1); }
    0   // Success
}

// fast CRC-16 computation - uses table crc16_lookup 8*2*256=4096 bits
fn CRC_update_lookup(value: u16, crc: u16) -> u16 { (crc >> 8) ^ crc16_lookup[((crc ^ value) & 0xff) as usize] }

pub fn UpdateMusicCRC(crc: &mut u16, buffer: &[u8], size: i32) {
    for &b in &buffer[..Max(size, 0) as usize] { *crc = CRC_update_lookup(b as u16, *crc); }
}

/* Write LAME info: mini version + info on various switches used (Jonathan Dee 2001/08/31).
   Returns number of bytes written to the stream. */
fn PutLameVBR(gfp: &lame_global_flags, gfc: &lame_internal_flags, nMusicLength: usize, pbtStreamBuffer: &mut [u8], mut crc: u16) -> usize {
    let cfg = &gfc.cfg;
    let enc_delay = gfc.ov_enc.encoder_delay;       // encoder delay
    let enc_padding = gfc.ov_enc.encoder_padding;   // encoder padding
    // recall: cfg->vbr_q is for example set by the switch -V, gfp->quality by -q, -h, -f, etc
    let nQuality = Max(100 - 10 * gfp.VBR_q - gfp.quality, 0);
    /* NOTE: Even though the specification for the LAME VBR tag did explicitly mention other encoders than LAME, many SW/HW decoder
       seem to make use of this tag only, if the encoder version starts with LAME. */
    let szVersion = super::version::get_lame_tag_encoder_short_version().as_bytes();
    let nRevision = 0x00;
    let vbr_type_translator = [1u8, 5, 3, 2, 4, 0, 3];   // numbering different in vbr_mode vs. Lame tag
    let l = cfg.lowpassfreq as f64 / 100.0 + 0.5;
    let nLowpass = if l > 255.0 { 255 } else { l as i32 as u8 };
    let mut nPeakSignalAmplitude = 0;
    let mut nRadioReplayGain = 0u16;
    let nAudiophileReplayGain = 0;   // TODO en el original
    let nNoiseShaping = cfg.noise_shaping as u8;
    let bExpNPsyTune = 1;
    let bSafeJoint = (cfg.use_safe_joint_stereo != 0) as i32;
    let mut bNoGapMore = 0;
    let mut bNoGapPrevious = 0;
    let nAthType = cfg.ATHtype as u8 as i32;   // 4 bits
    // if ABR, {store bitrate <=255} else { store "-b"}
    let nABRBitrate = match cfg.vbr {
        vbr_abr => cfg.vbr_avg_bitrate_kbps,
        vbr_off => cfg.avg_bitrate,
        _ => bitrate_table[cfg.version as usize][cfg.vbr_min_bitrate_index as usize],
    };
    // revision and vbr method
    let nVBR = vbr_type_translator.get(cfg.vbr as usize).copied().unwrap_or(0);   // 0 = unknown
    let nRevMethod = 0x10 * nRevision + nVBR;
    // ReplayGain
    if cfg.findReplayGain != 0 {
        let RadioGain = Max(Min(gfc.ov_rpg.RadioGain, 0x1FE), -0x1FE);
        nRadioReplayGain = 0x2000 | 0xC00;   // set name code, originator code
        nRadioReplayGain |= if RadioGain >= 0 { RadioGain as u16 } else { 0x200 | -RadioGain as u16 };   // gain adjustment, sign bit
    }
    // peak sample
    if cfg.findPeakSample != 0 {
        nPeakSignalAmplitude = ((gfc.ov_rpg.PeakSample as f64 / 32767.0 * 2.0f64.powf(23.0) + 0.5) as i32).wrapping_abs() as u32;
    }
    // nogap
    if gfp.nogap_total != -1 {
        if gfp.nogap_current > 0 { bNoGapPrevious = 1; }
        if gfp.nogap_current < gfp.nogap_total - 1 { bNoGapMore = 1; }
    }
    // flags
    let nFlags = (nAthType + (bExpNPsyTune << 4) + (bSafeJoint << 5) + (bNoGapMore << 6) + (bNoGapPrevious << 7)) as u8;
    // stereo mode field... a bit ugly
    let nStereoMode = match cfg.mode {
        MONO => 0,
        STEREO => 1,
        DUAL_CHANNEL => 2,
        JOINT_STEREO => if cfg.force_ms != 0 { 4 } else { 3 },
        _ => 7,
    };
    // Intensity stereo : nStereoMode = 6. IS is not implemented
    let nSourceFreq = if cfg.samplerate_in <= 32000 { 0 } else if cfg.samplerate_in == 48000 { 2 } else if cfg.samplerate_in > 48000 { 3 } else { 1 };
    // Check if the user overrided the default LAME behaviour with some nasty options
    let bNonOptimal = (cfg.short_blocks == short_block_forced || cfg.short_blocks == short_block_dispensed
        || (cfg.lowpassfreq == -1 && cfg.highpassfreq == -1)   // "-k"
        || (cfg.disable_reservoir != 0 && cfg.avg_bitrate < 320)
        || cfg.noATH != 0 || cfg.ATHonly != 0 || nAthType == 0 || cfg.samplerate_in <= 32000) as i32;
    let nMisc = (nNoiseShaping as i32 + (nStereoMode << 2) + (bNonOptimal << 5) + (nSourceFreq << 6)) as u8;
    let nMusicCRC = gfc.nMusicCRC;
    // Write all this information into the stream
    let b = pbtStreamBuffer;
    CreateI4(b, nQuality as u32);
    let mut n = 4;
    b[n..n + 9].copy_from_slice(&szVersion[..9]);
    n += 9;
    b[n] = nRevMethod;
    b[n + 1] = nLowpass;
    CreateI4(&mut b[n + 2..], nPeakSignalAmplitude);
    CreateI2(&mut b[n + 6..], nRadioReplayGain as i32);
    CreateI2(&mut b[n + 8..], nAudiophileReplayGain);
    b[n + 10] = nFlags;
    b[n + 11] = if nABRBitrate >= 255 { 0xFF } else { nABRBitrate as u8 };
    b[n + 12] = (enc_delay >> 4) as u8;   // works for win32, does it for unix?
    b[n + 13] = ((enc_delay << 4) + (enc_padding >> 8)) as u8;
    b[n + 14] = enc_padding as u8;
    b[n + 15] = nMisc;
    b[n + 16] = 0;   // unused in rev0
    CreateI2(&mut b[n + 17..], cfg.preset);
    CreateI4(&mut b[n + 19..], nMusicLength as u32);
    CreateI2(&mut b[n + 23..], nMusicCRC as i32);
    n += 25;
    // Calculate tag CRC.... must be done here, since it includes previous information
    for &x in &b[..n] { crc = CRC_update_lookup(x as u16, crc); }
    CreateI2(&mut b[n..], crc as i32);
    n + 2
}

fn skipId3v2(fpStream: &mut (impl Read + Seek)) -> i64 {
    // seek to the beginning of the stream
    if fpStream.seek(SeekFrom::Start(0)).is_err() { return -2; }   // not seekable, abort
    // read 10 bytes in case there's an ID3 version 2 header here
    let mut h = [0u8; 10];
    if fpStream.read_exact(&mut h).is_err() { return -3; }   // not readable, maybe opened Write-Only
    // does the stream begin with the ID3 version 2 file identifier?
    if h[..3] == *b"ID3" {
        /* the tag size (minus the 10-byte header) is encoded into four bytes where the most significant bit is clear in each byte */
        (((h[6] & 0x7f) as i64) << 21 | ((h[7] & 0x7f) as i64) << 14 | ((h[8] & 0x7f) as i64) << 7 | (h[9] & 0x7f) as i64) + 10
    } else { 0 }   // no ID3 version 2 tag in this stream
}

/// Con `buffer` más corto que la trama devuelve el tamaño necesario, como en C.
pub fn lame_get_lametag_frame(gfp: &lame_global_flags, buffer: &mut [u8]) -> usize {
    let Some(gfc) = gfp.internal_flags.as_deref() else { return 0 };
    if super::lame::is_lame_internal_flags_valid(Some(gfc)) == 0 { return 0; }
    let cfg = &gfc.cfg;
    let v = &gfc.VBR_seek_table;
    if cfg.write_lame_tag == 0 { return 0; }
    if v.pos <= 0 { return 0; }
    let total = v.TotalFrameSize as usize;
    if buffer.len() < total { return total; }
    buffer[..total].fill(0);
    // 4 bytes frame header
    setLameTagFrameHeader(gfc, buffer);
    // Clear all TOC entries; create TOC entries
    let mut btToc = [0u8; NUMTOCENTRIES];
    if cfg.free_format != 0 { for i in 1..NUMTOCENTRIES { btToc[i] = (255 * i / 100) as u8; } }
    else { Xing_seek_table(v, &mut btToc); }
    // Start writing the tag after the zero frame; note: Xing header specifies that Xing data goes in the ancillary data with NO ERROR PROTECTION.
    let mut n = cfg.sideinfo_len as usize;
    if cfg.error_protection != 0 { n -= 2; }
    // Put Vbr tag
    buffer[n..n + 4].copy_from_slice(if cfg.vbr == vbr_off { VBRTag1 } else { VBRTag0 });
    n += 4;
    // Put header flags
    CreateI4(&mut buffer[n..], (FRAMES_FLAG + BYTES_FLAG + TOC_FLAG + VBR_SCALE_FLAG) as u32);
    n += 4;
    // Put Total Number of frames
    CreateI4(&mut buffer[n..], v.nVbrNumFrames);
    n += 4;
    // Put total audio stream size, including Xing/LAME Header
    let stream_size = v.nBytesWritten.wrapping_add(v.TotalFrameSize);
    CreateI4(&mut buffer[n..], stream_size);
    n += 4;
    // Put TOC
    buffer[n..n + NUMTOCENTRIES].copy_from_slice(&btToc);
    n += NUMTOCENTRIES;
    if cfg.error_protection != 0 {   // (jo) error_protection: add crc16 information to header
        let mut h: Vec<i8> = buffer[..cfg.sideinfo_len as usize].iter().map(|&x| x as i8).collect();
        CRC_writeheader(cfg, &mut h);
        buffer[4] = h[4] as u8;
        buffer[5] = h[5] as u8;
    }
    // work out CRC so far: initially crc = 0
    let mut crc = 0u16;
    for &x in &buffer[..n] { crc = CRC_update_lookup(x as u16, crc); }
    // Put LAME VBR info
    PutLameVBR(gfp, gfc, stream_size as usize, &mut buffer[n..], crc);
    total
}

/* PutVbrTag: Write final VBR tag to the file. Returns 0 on success, -1 otherwise. */
pub fn PutVbrTag(gfp: &lame_global_flags, fpStream: &mut (impl Read + Write + Seek)) -> i32 {
    let Some(gfc) = gfp.internal_flags.as_deref() else { return -1 };
    let mut buffer = [0u8; MAXFRAMESIZE];
    if gfc.VBR_seek_table.pos <= 0 { return -1; }
    // Get file size; abort if file has zero length. Overwrite the first frame.
    if fpStream.seek(SeekFrom::End(0)).unwrap_or(0) == 0 { return -1; }
    /* The VBR tag may NOT be located at the beginning of the stream. If an ID3 version 2 tag was added, then it must be skipped to write the VBR tag data. */
    let id3v2TagSize = skipId3v2(fpStream);
    if id3v2TagSize < 0 { return id3v2TagSize as i32; }
    let _ = fpStream.seek(SeekFrom::Start(id3v2TagSize as u64));   // Seek to the beginning of the stream
    let nbytes = lame_get_lametag_frame(gfp, &mut buffer);
    if nbytes > buffer.len() { return -1; }
    if nbytes < 1 { return 0; }
    // Put it all to disk again
    if fpStream.write_all(&buffer[..nbytes]).is_err() { return -1; }
    0   // success
}
