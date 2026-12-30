// external/lame/id3tag.c (Praat 7.0.04)
/*
 * id3tag.c -- Write ID3 version 1 and 2 tags.
 *
 * Copyright (C) 2000 Don Melton
 * Copyright (C) 2011-2017 Robert Hegemann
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
 * License along with this library; if not, write to the Free Software
 * Foundation, Inc., 59 Temple Place, Suite 330, Boston, MA 02111-1307, USA.
 */
//! Los punteros de C a texto son aquí Option<&[u8]> (Latin-1) y Option<&[u16]> (UCS-2 con marca de orden), sin el cero final.
//! La lista enlazada de marcos vive en tag_spec.frames y sus punteros son índices.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::manual_range_contains)]
use super::bitstream::add_dummy_byte;
use super::tipos::*;
use super::version::{get_lame_os_bitness, get_lame_url, get_lame_version};

// id3tag.h
pub const CHANGED_FLAG: u32 = 1 << 0;
pub const ADD_V2_FLAG: u32 = 1 << 1;
pub const V1_ONLY_FLAG: u32 = 1 << 2;
pub const V2_ONLY_FLAG: u32 = 1 << 3;
pub const SPACE_V1_FLAG: u32 = 1 << 4;
pub const PAD_V2_FLAG: u32 = 1 << 5;
pub const MIMETYPE_NONE: i32 = 0;
pub const MIMETYPE_JPEG: i32 = 1;
pub const MIMETYPE_PNG: i32 = 2;
pub const MIMETYPE_GIF: i32 = 3;

#[rustfmt::skip]
static genre_names: [&str; 148] = [
    "Blues", "Classic Rock", "Country", "Dance", "Disco", "Funk", "Grunge", "Hip-Hop",
    "Jazz", "Metal", "New Age", "Oldies", "Other", "Pop", "R&B", "Rap",
    "Reggae", "Rock", "Techno", "Industrial", "Alternative", "Ska", "Death Metal", "Pranks",
    "Soundtrack", "Euro-Techno", "Ambient", "Trip-Hop", "Vocal", "Jazz+Funk", "Fusion", "Trance",
    "Classical", "Instrumental", "Acid", "House", "Game", "Sound Clip", "Gospel", "Noise",
    "Alternative Rock", "Bass", "Soul", "Punk", "Space", "Meditative", "Instrumental Pop", "Instrumental Rock",
    "Ethnic", "Gothic", "Darkwave", "Techno-Industrial", "Electronic", "Pop-Folk", "Eurodance", "Dream",
    "Southern Rock", "Comedy", "Cult", "Gangsta", "Top 40", "Christian Rap", "Pop/Funk", "Jungle",
    "Native US", "Cabaret", "New Wave", "Psychedelic", "Rave", "Showtunes", "Trailer", "Lo-Fi",
    "Tribal", "Acid Punk", "Acid Jazz", "Polka", "Retro", "Musical", "Rock & Roll", "Hard Rock",
    "Folk", "Folk-Rock", "National Folk", "Swing", "Fast Fusion", "Bebob", "Latin", "Revival",
    "Celtic", "Bluegrass", "Avantgarde", "Gothic Rock", "Progressive Rock", "Psychedelic Rock", "Symphonic Rock", "Slow Rock",
    "Big Band", "Chorus", "Easy Listening", "Acoustic", "Humour", "Speech", "Chanson", "Opera",
    "Chamber Music", "Sonata", "Symphony", "Booty Bass", "Primus", "Porn Groove", "Satire", "Slow Jam",
    "Club", "Tango", "Samba", "Folklore", "Ballad", "Power Ballad", "Rhythmic Soul", "Freestyle",
    "Duet", "Punk Rock", "Drum Solo", "A Cappella", "Euro-House", "Dance Hall", "Goa", "Drum & Bass",
    "Club-House", "Hardcore", "Terror", "Indie", "BritPop", "Negerpunk", "Polsk Punk", "Beat",
    "Christian Gangsta", "Heavy Metal", "Black Metal", "Crossover", "Contemporary Christian", "Christian Rock", "Merengue", "Salsa",
    "Thrash Metal", "Anime", "JPop", "SynthPop",
];
const GENRE_NAME_COUNT: i32 = genre_names.len() as i32;
#[rustfmt::skip]
static genre_alpha_map: [i32; 148] = [
    123, 34, 74, 73, 99, 20, 40, 26, 145, 90, 116, 41, 135, 85, 96, 138, 89, 0, 107, 132,
    65, 88, 104, 102, 97, 136, 61, 141, 32, 1, 112, 128, 57, 140, 2, 139, 58, 3, 125, 50,
    22, 4, 55, 127, 122, 120, 98, 52, 48, 54, 124, 25, 84, 80, 115, 81, 119, 5, 30, 36,
    59, 126, 38, 49, 91, 6, 129, 79, 137, 7, 35, 100, 131, 19, 33, 46, 47, 8, 29, 146,
    63, 86, 71, 45, 142, 9, 77, 82, 64, 133, 10, 66, 39, 11, 103, 12, 75, 134, 13, 53,
    62, 109, 117, 23, 108, 92, 67, 93, 43, 121, 15, 68, 14, 16, 76, 87, 118, 17, 78, 143,
    114, 110, 69, 21, 111, 95, 105, 42, 37, 24, 56, 44, 101, 83, 94, 106, 147, 113, 18, 51,
    130, 144, 60, 70, 31, 72, 27, 28,
];
const GENRE_INDEX_OTHER: i32 = 12;

const fn FRAME_ID(s: &[u8; 4]) -> u32 { u32::from_be_bytes(*s) }
const ID_TITLE: u32 = FRAME_ID(b"TIT2");
const ID_ARTIST: u32 = FRAME_ID(b"TPE1");
const ID_ALBUM: u32 = FRAME_ID(b"TALB");
const ID_GENRE: u32 = FRAME_ID(b"TCON");
const ID_ENCODER: u32 = FRAME_ID(b"TSSE");
const ID_PLAYLENGTH: u32 = FRAME_ID(b"TLEN");
const ID_COMMENT: u32 = FRAME_ID(b"COMM");   // full text string
const ID_TRACK: u32 = FRAME_ID(b"TRCK");   // "xxx/yyy"
const ID_YEAR: u32 = FRAME_ID(b"TYER");   // "YYYY"
const ID_TXXX: u32 = FRAME_ID(b"TXXX");
const ID_WXXX: u32 = FRAME_ID(b"WXXX");
const ID_SYLT: u32 = FRAME_ID(b"SYLT");
const ID_APIC: u32 = FRAME_ID(b"APIC");
const ID_GEOB: u32 = FRAME_ID(b"GEOB");
const ID_PCNT: u32 = FRAME_ID(b"PCNT");
const ID_AENC: u32 = FRAME_ID(b"AENC");
const ID_LINK: u32 = FRAME_ID(b"LINK");
const ID_ENCR: u32 = FRAME_ID(b"ENCR");
const ID_GRID: u32 = FRAME_ID(b"GRID");
const ID_PRIV: u32 = FRAME_ID(b"PRIV");
const ID_USER: u32 = FRAME_ID(b"USER");
const ID_PCST: u32 = FRAME_ID(b"PCST");   // iTunes Podcast indicator, only presence important
const ID_WFED: u32 = FRAME_ID(b"WFED");   // iTunes Podcast URL as TEXT FRAME !!! violates standard

fn frame_id_matches(id: u32, mask: u32) -> u32 {
    let mut result = 0;
    let mut window = 0xffu32;
    for _ in 0..4 {
        let (mw, iw) = (mask & window, id & window);
        if mw != 0 && mw != iw { result |= iw; }
        window <<= 8;
    }
    result
}
fn isFrameIdMatching(id: u32, mask: u32) -> bool { frame_id_matches(id, mask) == 0 }
fn test_tag_spec_flags(gfc: &lame_internal_flags, tst: u32) -> bool { gfc.tag_spec.flags & tst != 0 }

fn copyV1ToV2(gfp: &mut lame_global_flags, frame_id: u32, s: &[u8]) {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return };
    let flags = gfc.tag_spec.flags;
    id3v2_add_latin1_lng(gfp, frame_id, None, Some(s));
    gfp.internal_flags.as_deref_mut().unwrap().tag_spec.flags = flags;
}
fn id3v2AddLameVersion(gfp: &mut lame_global_flags) {
    let (b, v, u) = (get_lame_os_bitness(), get_lame_version(), get_lame_url());
    let buffer = if !b.is_empty() { format!("LAME {b} version {v} ({u})") } else { format!("LAME version {v} ({u})") };
    copyV1ToV2(gfp, ID_ENCODER, buffer.as_bytes());
}
fn id3v2AddAudioDuration(gfp: &mut lame_global_flags, mut ms: f64) {
    let Some(gfc) = gfp.internal_flags.as_deref() else { return };
    ms *= 1000.0;
    ms /= gfc.cfg.samplerate_in as f64;
    let playlength_ms = if ms > MAX_U_32_NUM as f64 { MAX_U_32_NUM } else if ms < 0.0 { 0 } else { ms as u32 };
    copyV1ToV2(gfp, ID_PLAYLENGTH, playlength_ms.to_string().as_bytes());
}

pub fn id3tag_genre_list(mut handler: impl FnMut(i32, &str)) { for j in genre_alpha_map { handler(j, genre_names[j as usize]); } }

const GENRE_NUM_UNKNOWN: i32 = 255;
pub fn id3tag_init(gfp: &mut lame_global_flags) {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return };
    gfc.tag_spec = id3tag_spec::nuevo();
    gfc.tag_spec.genre_id3v1 = GENRE_NUM_UNKNOWN;
    gfc.tag_spec.padding_size = 128;
    id3v2AddLameVersion(gfp);
}
pub fn id3tag_add_v2(gfp: &mut lame_global_flags) {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return };
    gfc.tag_spec.flags &= !V1_ONLY_FLAG;
    gfc.tag_spec.flags |= ADD_V2_FLAG;
}
pub fn id3tag_v1_only(gfp: &mut lame_global_flags) {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return };
    gfc.tag_spec.flags &= !(ADD_V2_FLAG | V2_ONLY_FLAG);
    gfc.tag_spec.flags |= V1_ONLY_FLAG;
}
pub fn id3tag_v2_only(gfp: &mut lame_global_flags) {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return };
    gfc.tag_spec.flags &= !V1_ONLY_FLAG;
    gfc.tag_spec.flags |= V2_ONLY_FLAG;
}
pub fn id3tag_space_v1(gfp: &mut lame_global_flags) {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return };
    gfc.tag_spec.flags &= !V2_ONLY_FLAG;
    gfc.tag_spec.flags |= SPACE_V1_FLAG;
}
pub fn id3tag_pad_v2(gfp: &mut lame_global_flags) { id3tag_set_pad(gfp, 128) }
pub fn id3tag_set_pad(gfp: &mut lame_global_flags, n: usize) {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return };
    gfc.tag_spec.flags &= !V1_ONLY_FLAG;
    gfc.tag_spec.flags |= PAD_V2_FLAG;
    gfc.tag_spec.flags |= ADD_V2_FLAG;
    gfc.tag_spec.padding_size = n as u32;
}

fn hasUcs2ByteOrderMarker(bom: u16) -> bool { bom == 0xFFFE || bom == 0xFEFF }
fn toLittleEndian(bom: u16, c: u16) -> u16 { if bom == 0xFFFE { c.swap_bytes() } else { c } }
fn fromLatin1Char(s: &[u16], c: u16) -> u16 { if letra(s, 0) == 0xFFFE { c.swap_bytes() } else { c } }
/// s[i], con el cero final de C.
fn letra<T: Copy + Default>(s: &[T], i: usize) -> T { s.get(i).copied().unwrap_or_default() }

fn local_strdup(src: Option<&[u8]>) -> FrameDataText {
    match src { Some(s) if !s.is_empty() => FrameDataText { ptr: FrameDataPtr::l(s.iter().map(|&c| c as i8).collect()), dim: s.len(), enc: 0 }, _ => FrameDataText::nuevo() }
}
fn local_ucs2_strdup(src: Option<&[u16]>) -> FrameDataText {
    match src { Some(s) if !s.is_empty() => FrameDataText { ptr: FrameDataPtr::u(s.to_vec()), dim: s.len(), enc: 1 }, _ => FrameDataText { enc: 1, ..FrameDataText::nuevo() } }
}
fn local_ucs2_substr(src: &[u16], mut start: usize, end: usize) -> Vec<u16> {
    let mut dst = Vec::new();
    if hasUcs2ByteOrderMarker(letra(src, 0)) {
        dst.push(src[0]);
        if start == 0 { start += 1; }
    }
    if start < end { dst.extend_from_slice(&src[start..end]); }
    dst
}
fn maybeLatin1(text: &[u16]) -> bool { let bom = letra(text, 0); text.iter().skip(1).all(|&c| toLittleEndian(bom, c) <= 0x00fe) }

fn strtol(s: &[u8]) -> (i32, &[u8]) {
    let mut i = s.iter().take_while(|c| matches!(c, b' ' | 9..=13)).count();
    let negativo = letra(s, i) == b'-';
    if matches!(letra(s, i), b'-' | b'+') { i += 1; }
    let n = s[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    if n == 0 { return (0, s); }
    let v = s[i..i + n].iter().fold(0i64, |v, &c| (v * 10 + (c - b'0') as i64).min(1 << 40));
    ((if negativo { -v } else { v }).clamp(i32::MIN as i64, i32::MAX as i64) as i32, &s[i + n..])
}
fn lookupGenre(genre: &[u8]) -> i32 {
    let (mut num, str) = strtol(genre);
    if !str.is_empty() {   // is the input a string or a valid number?
        num = searchGenre(genre);
        if num == GENRE_NAME_COUNT { num = sloppySearchGenre(genre); }
        if num == GENRE_NAME_COUNT { return -2; }   // no common genre text found
    } else if num < 0 || num >= GENRE_NAME_COUNT { return -1; }   // number unknown
    num
}
fn id3tag_set_genre_utf16(gfp: &mut lame_global_flags, text: &[u16]) -> i32 {
    if !hasUcs2ByteOrderMarker(letra(text, 0)) { return -3; }
    if maybeLatin1(text) {
        let mut latin1 = Vec::new();
        writeLoBytes(&mut latin1, text);
        let num = lookupGenre(&latin1);
        if num == -1 { return -1; }
        if num >= 0 {   // common genre found
            let tag = &mut gfp.internal_flags.as_deref_mut().unwrap().tag_spec;
            tag.flags |= CHANGED_FLAG;
            tag.genre_id3v1 = num;
            copyV1ToV2(gfp, ID_GENRE, genre_names[num as usize].as_bytes());
            return 0;
        }
    }
    let ret = id3v2_add_ucs2_lng(gfp, ID_GENRE, None, Some(text));
    if ret == 0 {
        let tag = &mut gfp.internal_flags.as_deref_mut().unwrap().tag_spec;
        tag.flags |= CHANGED_FLAG;
        tag.genre_id3v1 = GENRE_INDEX_OTHER;
    }
    ret
}

pub fn id3tag_set_albumart(gfp: &mut lame_global_flags, image: Option<&[u8]>) -> i32 {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return 0 };
    let mut mimetype = MIMETYPE_NONE;
    let data = image.unwrap_or(&[]);
    if image.is_some() {   // determine MIME type from the actual image data
        mimetype = if 2 < data.len() && data[0] == 0xFF && data[1] == 0xD8 { MIMETYPE_JPEG }
            else if 4 < data.len() && data[0] == 0x89 && &data[1..4] == b"PNG" { MIMETYPE_PNG }
            else if 4 < data.len() && &data[..4] == b"GIF8" { MIMETYPE_GIF }
            else { return -1 };
    }
    if !gfc.tag_spec.albumart.is_empty() {
        gfc.tag_spec.albumart.clear();
        gfc.tag_spec.albumart_size = 0;
        gfc.tag_spec.albumart_mimetype = MIMETYPE_NONE;
    }
    if data.is_empty() || mimetype == MIMETYPE_NONE { return 0; }
    gfc.tag_spec.albumart = data.to_vec();
    gfc.tag_spec.albumart_size = data.len() as u32;
    gfc.tag_spec.albumart_mimetype = mimetype;
    gfc.tag_spec.flags |= CHANGED_FLAG;
    id3tag_add_v2(gfp);
    0
}

fn vale_en_id(c: u32) -> bool { (65..=90).contains(&c) || (48..=57).contains(&c) }
fn toID3v2TagId(s: &[u8]) -> u32 {
    let mut x = 0u32;
    for &c in s.iter().take(4) {
        x = x << 8 | c as u32;
        if !vale_en_id(c as u32) { return 0; }
    }
    x
}
fn toID3v2TagId_ucs2(s: &[u16]) -> u32 {
    let bom = letra(s, 0);
    let mut x = 0u32;
    for &c in s.iter().skip(hasUcs2ByteOrderMarker(bom) as usize).take(4) {
        let c = toLittleEndian(bom, c) as u32;
        if !vale_en_id(c) { return 0; }
        x = x << 8 | c;
    }
    x
}
fn isMultiFrame(frame_id: u32) -> bool {
    matches!(frame_id, ID_TXXX | ID_WXXX | ID_COMMENT | ID_SYLT | ID_APIC | ID_GEOB | ID_PCNT | ID_AENC | ID_LINK | ID_ENCR | ID_GRID | ID_PRIV)
}
fn findNode(tag: &id3tag_spec, frame_id: u32, last: Option<usize>) -> Option<usize> {
    let mut node = match last { Some(k) => tag.frames[k].nxt, None => tag.v2_head };
    while let Some(k) = node {
        if tag.frames[k].fid == frame_id { return node; }
        node = tag.frames[k].nxt;
    }
    None
}
fn appendNode(tag: &mut id3tag_spec) -> usize {
    let k = tag.frames.len();
    tag.frames.push(FrameDataNode::default());
    match tag.v2_tail { Some(t) if tag.v2_head.is_some() => tag.frames[t].nxt = Some(k), _ => tag.v2_head = Some(k) }
    tag.v2_tail = Some(k);
    k
}
fn setLang(src: &[u8]) -> [i8; 4] {
    if letra(src, 0) == 0 { return [b'e' as i8, b'n' as i8, b'g' as i8, 0]; }
    [letra(src, 0) as i8, letra(src, 1) as i8, letra(src, 2) as i8, 0]
}
fn isSameLang(l1: &[i8; 4], l2: &[i8; 4]) -> bool {
    let d = setLang(&l2.map(|c| c as u8));
    let f = |c: i8| ((c as u8).to_ascii_lowercase() as i8).max(b' ' as i8);
    (0..3).all(|i| f(l1[i]) == f(d[i]))
}
fn isSameDescriptor(node: &FrameDataNode, dsc: Option<&[u8]>) -> bool {
    match &node.dsc.ptr {
        _ if node.dsc.dim == 0 => true,
        FrameDataPtr::l(l) => dsc.is_some_and(|d| l.iter().enumerate().all(|(i, &c)| c == letra(d, i) as i8)),
        _ => false,
    }
}
fn isSameDescriptorUcs2(node: &FrameDataNode, dsc: Option<&[u16]>) -> bool {
    match &node.dsc.ptr {
        _ if node.dsc.dim == 0 => true,
        FrameDataPtr::u(u) => dsc.is_some_and(|d| u.iter().enumerate().all(|(i, &c)| c == letra(d, i))),
        _ => false,
    }
}
fn pon_marco(gfp: &mut lame_global_flags, frame_id: u32, lng: &[u8], mismo: impl Fn(&FrameDataNode) -> bool, dsc: FrameDataText, txt: FrameDataText) -> i32 {
    let Some(gfc) = gfp.internal_flags.as_deref_mut() else { return -255 };
    let tag = &mut gfc.tag_spec;
    let mut node = findNode(tag, frame_id, None);
    let lang = setLang(lng);
    if isMultiFrame(frame_id) {
        while let Some(k) = node {
            if isSameLang(&tag.frames[k].lng, &lang) && mismo(&tag.frames[k]) { break; }
            node = findNode(tag, frame_id, node);
        }
    }
    let k = node.unwrap_or_else(|| appendNode(tag));
    let node = &mut tag.frames[k];
    node.fid = frame_id;
    node.lng = setLang(&lang.map(|c| c as u8));
    node.dsc = dsc;
    node.txt = txt;
    tag.flags |= CHANGED_FLAG | ADD_V2_FLAG;
    0
}
fn id3v2_add_ucs2(gfp: &mut lame_global_flags, frame_id: u32, lng: &[u8], desc: Option<&[u16]>, text: Option<&[u16]>) -> i32 {
    pon_marco(gfp, frame_id, lng, |n| isSameDescriptorUcs2(n, desc), local_ucs2_strdup(desc), local_ucs2_strdup(text))
}
fn id3v2_add_latin1(gfp: &mut lame_global_flags, frame_id: u32, lng: &[u8], desc: Option<&[u8]>, text: Option<&[u8]>) -> i32 {
    pon_marco(gfp, frame_id, lng, |n| isSameDescriptor(n, desc), local_strdup(desc), local_strdup(text))
}
fn id3v2_get_language(gfp: &lame_global_flags) -> [u8; 4] { gfp.internal_flags.as_deref().map_or([0; 4], |gfc| gfc.tag_spec.language.map(|c| c as u8)) }
fn id3v2_add_ucs2_lng(gfp: &mut lame_global_flags, frame_id: u32, desc: Option<&[u16]>, text: Option<&[u16]>) -> i32 {
    let lang = id3v2_get_language(gfp);
    id3v2_add_ucs2(gfp, frame_id, &lang, desc, text)
}
fn id3v2_add_latin1_lng(gfp: &mut lame_global_flags, frame_id: u32, desc: Option<&[u8]>, text: Option<&[u8]>) -> i32 {
    let lang = id3v2_get_language(gfp);
    id3v2_add_latin1(gfp, frame_id, &lang, desc, text)
}
fn id3tag_set_userinfo_latin1(gfp: &mut lame_global_flags, id: u32, fieldvalue: &[u8]) -> i32 {
    match fieldvalue.iter().position(|&c| c == b'=') {
        Some(a) => id3v2_add_latin1_lng(gfp, id, Some(&fieldvalue[..a]), Some(&fieldvalue[a + 1..])),
        None => -7,
    }
}
fn id3tag_set_userinfo_ucs2(gfp: &mut lame_global_flags, id: u32, fieldvalue: &[u16]) -> i32 {
    let separator = fromLatin1Char(fieldvalue, b'=' as u16);
    match fieldvalue.iter().position(|&c| c == separator) {
        Some(a) => {
            let dsc = local_ucs2_substr(fieldvalue, 0, a);
            let val = local_ucs2_substr(fieldvalue, a + 1, fieldvalue.len());
            id3v2_add_ucs2_lng(gfp, id, Some(&dsc), Some(&val))
        }
        None => -7,
    }
}
pub fn id3tag_set_textinfo_utf16(gfp: &mut lame_global_flags, id: &[u8], text: Option<&[u16]>) -> i32 {
    let frame_id = toID3v2TagId(id);
    if frame_id == 0 { return -1; }
    if gfp.internal_flags.is_none() { return 0; }
    let Some(t) = text else { return 0 };
    if !hasUcs2ByteOrderMarker(letra(t, 0)) { return -3; }   // BOM missing
    match frame_id {
        ID_TXXX | ID_WXXX | ID_COMMENT => id3tag_set_userinfo_ucs2(gfp, frame_id, t),
        ID_GENRE => id3tag_set_genre_utf16(gfp, t),
        ID_PCST => id3v2_add_ucs2_lng(gfp, frame_id, None, text),
        ID_USER | ID_WFED => id3v2_add_ucs2_lng(gfp, frame_id, text, None),
        _ if isFrameIdMatching(frame_id, FRAME_ID(b"T\0\0\0")) || isFrameIdMatching(frame_id, FRAME_ID(b"W\0\0\0")) => id3v2_add_ucs2_lng(gfp, frame_id, None, text),
        _ => -255,   // not supported by now
    }
}
pub fn id3tag_set_textinfo_ucs2(gfp: &mut lame_global_flags, id: &[u8], text: Option<&[u16]>) -> i32 { id3tag_set_textinfo_utf16(gfp, id, text) }
pub fn id3tag_set_textinfo_latin1(gfp: &mut lame_global_flags, id: &[u8], text: Option<&[u8]>) -> i32 {
    let frame_id = toID3v2TagId(id);
    if frame_id == 0 { return -1; }
    if gfp.internal_flags.is_none() { return 0; }
    let Some(t) = text else { return 0 };
    match frame_id {
        ID_TXXX | ID_WXXX | ID_COMMENT => id3tag_set_userinfo_latin1(gfp, frame_id, t),
        ID_GENRE => id3tag_set_genre(gfp, text),
        ID_PCST => id3v2_add_latin1_lng(gfp, frame_id, None, text),
        ID_USER | ID_WFED => id3v2_add_latin1_lng(gfp, frame_id, text, None),
        _ if isFrameIdMatching(frame_id, FRAME_ID(b"T\0\0\0")) || isFrameIdMatching(frame_id, FRAME_ID(b"W\0\0\0")) => id3v2_add_latin1_lng(gfp, frame_id, None, text),
        _ => -255,   // not supported by now
    }
}
pub fn id3tag_set_comment_latin1(gfp: &mut lame_global_flags, lang: &[u8], desc: Option<&[u8]>, text: Option<&[u8]>) -> i32 {
    if gfp.internal_flags.is_none() { return 0; }
    id3v2_add_latin1(gfp, ID_COMMENT, lang, desc, text)
}
pub fn id3tag_set_comment_utf16(gfp: &mut lame_global_flags, lang: &[u8], desc: Option<&[u16]>, text: Option<&[u16]>) -> i32 {
    if gfp.internal_flags.is_none() { return 0; }
    id3v2_add_ucs2(gfp, ID_COMMENT, lang, desc, text)
}
pub fn id3tag_set_comment_ucs2(gfp: &mut lame_global_flags, lang: &[u8], desc: Option<&[u16]>, text: Option<&[u16]>) -> i32 { id3tag_set_comment_utf16(gfp, lang, desc, text) }

macro_rules! PON_TEXTO { ($($n:ident $c:ident $id:ident;)*) => { $(pub fn $n(gfp: &mut lame_global_flags, $c: Option<&[u8]>) {
    if let (Some(gfc), Some(s)) = (gfp.internal_flags.as_deref_mut(), $c.filter(|s| !s.is_empty())) {
        gfc.tag_spec.$c = s.to_vec();
        gfc.tag_spec.flags |= CHANGED_FLAG;
        copyV1ToV2(gfp, $id, s);
    }
})* } }
PON_TEXTO! {
    id3tag_set_title title ID_TITLE;
    id3tag_set_artist artist ID_ARTIST;
    id3tag_set_album album ID_ALBUM;
}
pub fn id3tag_set_year(gfp: &mut lame_global_flags, year: Option<&[u8]>) {
    if let (Some(gfc), Some(s)) = (gfp.internal_flags.as_deref_mut(), year.filter(|s| !s.is_empty())) {
        let num = strtol(s).0.clamp(0, 9999);   // limit a year to 4 digits so it fits in a version 1 tag
        if num != 0 { gfc.tag_spec.year = num; gfc.tag_spec.flags |= CHANGED_FLAG; }
        copyV1ToV2(gfp, ID_YEAR, s);
    }
}
pub fn id3tag_set_comment(gfp: &mut lame_global_flags, comment: Option<&[u8]>) {
    if let (Some(gfc), Some(s)) = (gfp.internal_flags.as_deref_mut(), comment.filter(|s| !s.is_empty())) {
        gfc.tag_spec.comment = s.to_vec();
        gfc.tag_spec.flags |= CHANGED_FLAG;
        let flags = gfc.tag_spec.flags;
        id3v2_add_latin1_lng(gfp, ID_COMMENT, Some(b""), Some(s));
        gfp.internal_flags.as_deref_mut().unwrap().tag_spec.flags = flags;
    }
}
pub fn id3tag_set_track(gfp: &mut lame_global_flags, track: Option<&[u8]>) -> i32 {
    let mut ret = 0;
    if let (Some(gfc), Some(s)) = (gfp.internal_flags.as_deref_mut(), track.filter(|s| !s.is_empty())) {
        let mut num = strtol(s).0;
        if num < 1 || num > 255 {   // check for valid ID3v1 track number range
            num = 0;
            ret = -1;   // track number out of ID3v1 range, ignored for ID3v1
            gfc.tag_spec.flags |= CHANGED_FLAG | ADD_V2_FLAG;
        }
        if num != 0 { gfc.tag_spec.track_id3v1 = num; gfc.tag_spec.flags |= CHANGED_FLAG; }
        if s.contains(&b'/') { gfc.tag_spec.flags |= CHANGED_FLAG | ADD_V2_FLAG; }   // Look for the total track count after a "/", same restrictions
        copyV1ToV2(gfp, ID_TRACK, s);
    }
    ret
}

/// Avanza hasta la siguiente letra distinta de x (en mayúsculas).
fn nextUpperAlpha(p: &[u8], x: u8) -> &[u8] {
    let n = p.iter().position(|&c| { let c = c.to_ascii_uppercase(); c.is_ascii_uppercase() && c != x }).unwrap_or(p.len());
    &p[n..]
}
fn sloppyCompared(p: &[u8], q: &[u8]) -> bool {
    let (mut p, mut q) = (nextUpperAlpha(p, 0), nextUpperAlpha(q, 0));
    let (mut cp, mut cq) = (letra(p, 0).to_ascii_uppercase(), letra(q, 0).to_ascii_uppercase());
    while cp == cq {
        if cp == 0 { return true; }
        if letra(p, 1) == b'.' {   // some abbrevation
            q = match q.iter().position(|&c| c == b' ') { Some(n) => &q[n + 1..], None => &q[q.len()..] };
        }
        p = nextUpperAlpha(p, cp);
        q = nextUpperAlpha(q, cq);
        cp = letra(p, 0).to_ascii_uppercase();
        cq = letra(q, 0).to_ascii_uppercase();
    }
    false
}
fn sloppySearchGenre(genre: &[u8]) -> i32 { genre_names.iter().position(|g| sloppyCompared(genre, g.as_bytes())).map_or(GENRE_NAME_COUNT, |i| i as i32) }
fn searchGenre(genre: &[u8]) -> i32 { genre_names.iter().position(|g| genre.eq_ignore_ascii_case(g.as_bytes())).map_or(GENRE_NAME_COUNT, |i| i as i32) }

pub fn id3tag_set_genre(gfp: &mut lame_global_flags, genre: Option<&[u8]>) -> i32 {
    if let (Some(gfc), Some(mut s)) = (gfp.internal_flags.as_deref_mut(), genre.filter(|s| !s.is_empty())) {
        let num = lookupGenre(s);
        if num == -1 { return num; }
        gfc.tag_spec.flags |= CHANGED_FLAG;
        if num >= 0 {
            gfc.tag_spec.genre_id3v1 = num;
            s = genre_names[num as usize].as_bytes();
        } else {
            gfc.tag_spec.genre_id3v1 = GENRE_INDEX_OTHER;
            gfc.tag_spec.flags |= ADD_V2_FLAG;
        }
        copyV1ToV2(gfp, ID_GENRE, s);
    }
    0
}

fn sizeOfNode(node: &FrameDataNode) -> usize {
    let mut n = 10;   // header size
    n += 1;   // text encoding flag
    if node.txt.enc != 1 {
        if node.dsc.dim > 0 { n += node.dsc.dim + 1; }
        n += node.txt.dim;
    } else {
        if node.dsc.dim > 0 { n += (node.dsc.dim + 1) * 2; }
        n += node.txt.dim * 2;
    }
    n
}
fn sizeOfCommentNode(node: &FrameDataNode) -> usize {
    let mut n = 10 + 1 + 3;   // header size, text encoding flag, language
    n += if node.dsc.enc != 1 { 1 + node.dsc.dim } else { 2 + node.dsc.dim * 2 };
    n += if node.txt.enc != 1 { node.txt.dim } else { node.txt.dim * 2 };
    n
}
fn sizeOfWxxxNode(node: &FrameDataNode) -> usize {
    let mut n = 10;
    if node.dsc.dim > 0 {
        n += 1;
        n += if node.dsc.enc != 1 { 1 + node.dsc.dim } else { 2 + node.dsc.dim * 2 };
    }
    if node.txt.dim > 0 { n += if node.txt.enc != 1 { node.txt.dim } else { node.txt.dim - 1 }; }   // UCS2: byte order marker omitted
    n
}
fn writeUcs2s(frame: &mut Vec<u8>, str: &[u16]) {
    let bom = letra(str, 0);
    for &c in str { frame.extend_from_slice(&toLittleEndian(bom, c).to_le_bytes()); }
}
fn writeLoBytes(frame: &mut Vec<u8>, str: &[u16]) {
    let bom = letra(str, 0);
    for &c in str.iter().skip(hasUcs2ByteOrderMarker(bom) as usize) {
        let c = toLittleEndian(bom, c);
        frame.push(if c < 0x0020 || 0x00ff < c { 0x20 } else { c as u8 });
    }
}
/// writeChars o writeUcs2s, y con `fin` el cero que cierra la descripción.
fn escribe(frame: &mut Vec<u8>, t: &FrameDataText, fin: bool) {
    match &t.ptr {
        FrameDataPtr::l(l) => frame.extend(l.iter().map(|&c| c as u8)),
        FrameDataPtr::u(u) => writeUcs2s(frame, u),
        _ => {}
    }
    if fin { frame.push(0); if t.enc == 1 { frame.push(0); } }
}
fn cabecera(frame: &mut Vec<u8>, fid: u32, n: usize) {
    frame.extend_from_slice(&fid.to_be_bytes());
    frame.extend_from_slice(&(n as u32).to_be_bytes());
    frame.extend_from_slice(&[0, 0]);   // clear 2-byte header flags
}
fn set_frame_comment(frame: &mut Vec<u8>, node: &FrameDataNode) {
    let n = sizeOfCommentNode(node);
    if n > 10 {
        cabecera(frame, node.fid, n - 10);
        frame.push((node.txt.enc == 1) as u8);   // encoding descriptor byte
        frame.extend(node.lng[..3].iter().map(|&c| c as u8));
        escribe(frame, &node.dsc, true);
        escribe(frame, &node.txt, false);
    }
}
fn set_frame_custom2(frame: &mut Vec<u8>, node: &FrameDataNode) {
    let n = sizeOfNode(node);
    if n > 10 {
        cabecera(frame, node.fid, n - 10);
        frame.push((node.txt.enc == 1) as u8);
        if node.dsc.dim > 0 { escribe(frame, &node.dsc, true); }
        escribe(frame, &node.txt, false);
    }
}
fn set_frame_wxxx(frame: &mut Vec<u8>, node: &FrameDataNode) {
    let n = sizeOfWxxxNode(node);
    if n > 10 {
        cabecera(frame, node.fid, n - 10);
        if node.dsc.dim > 0 {
            frame.push((node.dsc.enc == 1) as u8);
            escribe(frame, &node.dsc, true);
        }
        match &node.txt.ptr { FrameDataPtr::u(u) => writeLoBytes(frame, u), _ => escribe(frame, &node.txt, false) }
    }
}
fn set_frame_apic(frame: &mut Vec<u8>, mimetype: &str, data: &[u8]) {
    // Frame header, encoding descriptor, MIME type, picture type, description, picture data
    if !data.is_empty() {
        cabecera(frame, ID_APIC, 4 + mimetype.len() + data.len());
        frame.push(0);
        frame.extend_from_slice(mimetype.as_bytes());
        frame.extend_from_slice(&[0, 0, 0]);
        frame.extend_from_slice(data);
    }
}
pub fn id3tag_set_fieldvalue(gfp: &mut lame_global_flags, fieldvalue: Option<&[u8]>) -> i32 {
    if gfp.internal_flags.is_none() { return 0; }
    if let Some(f) = fieldvalue.filter(|f| !f.is_empty()) {
        if f.len() < 5 || f[4] != b'=' { return -1; }
        return id3tag_set_textinfo_latin1(gfp, f, Some(&f[5..]));
    }
    0
}
pub fn id3tag_set_fieldvalue_utf16(gfp: &mut lame_global_flags, fieldvalue: Option<&[u16]>) -> i32 {
    if gfp.internal_flags.is_none() { return 0; }
    if let Some(f) = fieldvalue.filter(|f| !f.is_empty()) {
        let dx = hasUcs2ByteOrderMarker(f[0]) as usize;
        let separator = fromLatin1Char(f, b'=' as u16);
        let frame_id = toID3v2TagId_ucs2(f);
        if f.len() < 5 + dx || f[4 + dx] != separator { return -1; }
        if frame_id != 0 {
            let txt = local_ucs2_substr(f, dx + 5, f.len());
            return id3tag_set_textinfo_utf16(gfp, &frame_id.to_be_bytes(), Some(&txt));
        }
    }
    -1
}
pub fn id3tag_set_fieldvalue_ucs2(gfp: &mut lame_global_flags, fieldvalue: Option<&[u16]>) -> i32 { id3tag_set_fieldvalue_utf16(gfp, fieldvalue) }

/// Recorre los marcos en el orden de la lista.
fn marcos(tag: &id3tag_spec) -> impl Iterator<Item = &FrameDataNode> {
    std::iter::successors(tag.v2_head, |&k| tag.frames[k].nxt).map(|k| &tag.frames[k])
}
pub fn lame_get_id3v2_tag(gfp: &mut lame_global_flags, buffer: Option<&mut [u8]>, size: usize) -> usize {
    let num_samples = gfp.num_samples;
    let Some(gfc) = gfp.internal_flags.as_deref() else { return 0 };
    if test_tag_spec_flags(gfc, V1_ONLY_FLAG) { return 0; }
    let tag = &gfc.tag_spec;
    let mut usev2 = test_tag_spec_flags(gfc, ADD_V2_FLAG | V2_ONLY_FLAG);
    // calculate length of four fields which may not fit in verion 1 tag; write tag if explicitly requested or if fields overflow
    if tag.title.len() > 30 || tag.artist.len() > 30 || tag.album.len() > 30 || tag.comment.len() > 30 || (tag.track_id3v1 != 0 && tag.comment.len() > 28) { usev2 = true; }
    if !usev2 { return 0; }
    if num_samples != MAX_U_32_NUM { id3v2AddAudioDuration(gfp, num_samples as f64); }
    let gfc = gfp.internal_flags.as_deref().unwrap();
    let tag = &gfc.tag_spec;
    let mut tag_size = 10usize;   // calulate size of tag starting with 10-byte tag header
    let mut albumart_mime = None;
    if !tag.albumart.is_empty() && tag.albumart_size != 0 {
        albumart_mime = match tag.albumart_mimetype { MIMETYPE_JPEG => Some("image/jpeg"), MIMETYPE_PNG => Some("image/png"), MIMETYPE_GIF => Some("image/gif"), _ => None };
        if let Some(m) = albumart_mime { tag_size += 10 + 4 + m.len() + tag.albumart_size as usize; }
    }
    let es_w = |n: &FrameDataNode| isFrameIdMatching(n.fid, FRAME_ID(b"W\0\0\0"));
    for node in marcos(tag) {
        tag_size += if node.fid == ID_COMMENT || node.fid == ID_USER { sizeOfCommentNode(node) } else if es_w(node) { sizeOfWxxxNode(node) } else { sizeOfNode(node) };
    }
    if test_tag_spec_flags(gfc, PAD_V2_FLAG) { tag_size += tag.padding_size as usize; }   // add some bytes of padding
    if size < tag_size { return tag_size; }
    let Some(buffer) = buffer else { return 0 };
    let mut p: Vec<u8> = Vec::with_capacity(tag_size);
    p.extend_from_slice(b"ID3");   // set tag header starting with file identifier
    p.extend_from_slice(&[3, 0, 0]);   // version number word, flags byte
    let adjusted_tag_size = tag_size - 10;   // tag size as 28-bit synchsafe integer
    for d in [21, 14, 7, 0] { p.push((adjusted_tag_size >> d & 0x7f) as u8); }
    for node in marcos(tag) {
        if node.fid == ID_COMMENT || node.fid == ID_USER { set_frame_comment(&mut p, node); } else if es_w(node) { set_frame_wxxx(&mut p, node); } else { set_frame_custom2(&mut p, node); }
    }
    if let Some(m) = albumart_mime { set_frame_apic(&mut p, m, &tag.albumart[..tag.albumart_size as usize]); }
    p.resize(tag_size, 0);   // clear any padding bytes
    buffer[..tag_size].copy_from_slice(&p);
    tag_size
}
pub fn id3tag_write_v2(gfp: &mut lame_global_flags) -> i32 {
    let Some(gfc) = gfp.internal_flags.as_deref() else { return 0 };
    if test_tag_spec_flags(gfc, V1_ONLY_FLAG) { return 0; }
    if test_tag_spec_flags(gfc, CHANGED_FLAG) {
        let n = lame_get_id3v2_tag(gfp, None, 0);
        let mut tag = vec![0u8; n];
        let tag_size = lame_get_id3v2_tag(gfp, Some(&mut tag), n);
        if tag_size > n { return -1; }
        let gfc = gfp.internal_flags.as_deref_mut().unwrap();
        for &c in &tag[..tag_size] { add_dummy_byte(gfc, c, 1); }   // write tag directly into bitstream at current position
        return tag_size as i32;   // ok, tag should not exceed 2GB
    }
    0
}

fn set_text_field(field: &mut Vec<u8>, text: &[u8], size: usize, pad: u8) { field.extend((0..size).map(|i| *text.get(i).unwrap_or(&pad))); }
pub fn lame_get_id3v1_tag(gfp: &lame_global_flags, buffer: Option<&mut [u8]>, size: usize) -> usize {
    let tag_size = 128;
    if size < tag_size { return tag_size; }
    let (Some(gfc), Some(buffer)) = (gfp.internal_flags.as_deref(), buffer) else { return 0 };
    if test_tag_spec_flags(gfc, V2_ONLY_FLAG) { return 0; }
    if test_tag_spec_flags(gfc, CHANGED_FLAG) {
        let tag = &gfc.tag_spec;
        let pad = if test_tag_spec_flags(gfc, SPACE_V1_FLAG) { b' ' } else { 0 };
        let mut p = b"TAG".to_vec();
        set_text_field(&mut p, &tag.title, 30, pad);
        set_text_field(&mut p, &tag.artist, 30, pad);
        set_text_field(&mut p, &tag.album, 30, pad);
        let year = if tag.year != 0 { tag.year.to_string() } else { String::new() };
        set_text_field(&mut p, year.as_bytes(), 4, pad);
        set_text_field(&mut p, &tag.comment, if tag.track_id3v1 != 0 { 28 } else { 30 }, pad);   // limit comment field to 28 bytes if a track is specified
        if tag.track_id3v1 != 0 { p.extend_from_slice(&[0, tag.track_id3v1 as u8]); }   // clear the next byte to indicate a version 1.1 tag
        p.push(tag.genre_id3v1 as u8);
        buffer[..tag_size].copy_from_slice(&p);
        return tag_size;
    }
    0
}
pub fn id3tag_write_v1(gfp: &mut lame_global_flags) -> i32 {
    if gfp.internal_flags.is_none() { return 0; }
    let mut tag = [0u8; 128];
    let n = lame_get_id3v1_tag(gfp, Some(&mut tag), 128);
    if n > 128 { return 0; }
    let gfc = gfp.internal_flags.as_deref_mut().unwrap();
    for &c in &tag[..n] { add_dummy_byte(gfc, c, 1); }   // write tag directly into bitstream at current position
    n as i32   // ok, tag has fixed size of 128 bytes, well below 2GB
}
