// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_textencoding.cpp (Paul Boersma). Las cadenas del Rust ya son UTF-8, así que las
//! conversiones entre char8, char16 y char32 sobran casi todas; quedan las que cambian algo.

pub fn Melder_isValidAscii(text: &str) -> bool { text.is_ascii() }
pub fn Melder_str8IsValidAscii(text: &[u8]) -> bool { text.is_ascii() }

/// Melder_isEncodable: ASCII e ISO Latin-1 tienen tope; en UTF-8, UTF-16 y las dos «… then UTF-16» cabe todo.
/// `tope` es `None` para estas, Some(127) para ASCII y Some(255) para ISO Latin-1.
pub fn Melder_isEncodable(text: &str, tope: Option<u32>) -> bool { tope.is_none_or(|t| text.chars().all(|c| c as u32 <= t)) }

/// Más laxa que `std::str::from_utf8`: admite formas largas y sustitutos (E0 80 80, ED A0 80).
pub fn Melder_str8IsValidUtf8(string: &[u8]) -> bool {
    let mut i = 0;
    while i < string.len() && string[i] != 0 {
        let cola = match string[i] {
            0..=0x7F => 0,
            0x80..=0xC1 => return false,
            0xC2..=0xDF => 1,
            0xE0..=0xEF => 2,
            0xF0..=0xF4 => 3,
            _ => return false,
        };
        for _ in 0..cola {
            i += 1;
            if string.get(i).is_none_or(|b| b & 0xC0 != 0x80) { return false }
        }
        i += 1;
    }
    true
}

/// La rama UTF-8 de Melder_8to32_inplace_e, para texto que ya pasó Melder_str8IsValidUtf8.
/// Lo que no es un carácter de Unicode (un sustituto suelto) sale como U+FFFD.
pub fn decodifica_utf8(string: &[u8]) -> Vec<char> {
    let mut q = Vec::with_capacity(string.len());
    let mut p = string.iter().map(|b| *b as u32).take_while(|b| *b != 0);
    while let Some(kar1) = p.next() {
        let mut sigue = || p.next().unwrap_or(0) & 0x3F;
        let kar = match kar1 {
            0..=0x7F => kar1,
            0x80..=0xDF => { let k2 = sigue(); (kar1 & 0x1F) << 6 | k2 }
            0xE0..=0xEF => { let k2 = sigue(); let k3 = sigue(); (kar1 & 0x0F) << 12 | k2 << 6 | k3 }
            0xF0..=0xF4 => { let k2 = sigue(); let k3 = sigue(); let k4 = sigue(); (kar1 & 7) << 18 | k2 << 12 | k3 << 6 | k4 }
            _ => continue,
        };
        q.push(char::from_u32(kar).unwrap_or('\u{FFFD}'));
    }
    q
}

/// MelderString_8to32: convierte UTF-8 sin rechazar nada; los bytes malos dan U+FFFD y además lo que salga de ellos.
pub fn MelderString_8to32(textA: &[u8]) -> String {
    let byte = |i: usize| textA.get(i).map_or(0, |b| *b as u32);
    let mut r = String::new();
    let mut i = 0;
    while i < textA.len() && textA[i] != 0 {
        let kar1 = byte(i);
        let (cola, mascara) = match kar1 { 0xC2..=0xDF => (1, 0x1F), 0xE0..=0xEF => (2, 0x0F), 0xF0..=0xF4 => (3, 7), _ => (0, 0) };
        let mut kar = match kar1 { 0..=0x7F => kar1, _ if cola == 0 => 0xFFFD, _ => kar1 & mascara };
        for _ in 0..cola {
            i += 1;
            if byte(i) & 0xC0 != 0x80 { r.push('\u{FFFD}') }
            kar = kar << 6 | byte(i) & 0x3F;
        }
        r.push(char::from_u32(kar).unwrap_or('\u{FFFD}'));
        i += 1;
    }
    r
}

/// Melder_killReturns_inplace: CRLF y CR pasan a LF; devuelve la longitud.
pub fn Melder_killReturns_inplace(text: &mut Vec<u8>) -> usize {
    let n = text.iter().position(|b| *b == 0).unwrap_or(text.len());
    let (mut desde, mut hasta) = (0, 0);
    while desde < n {
        if text[desde] == 13 {
            if text.get(desde + 1) == Some(&b'\n') { desde += 1 }
            text[hasta] = b'\n';
        } else {
            text[hasta] = text[desde];
        }
        desde += 1;
        hasta += 1;
    }
    text.truncate(hasta);
    hasta
}

/// Con `nativizeNewlines`, en Windows cada LF cuenta como CR LF.
pub fn Melder_length_utf8(string: &str, nativizeNewlines: bool) -> i64 {
    string.len() as i64 + saltos(string, nativizeNewlines)
}
pub fn Melder_length_utf16(string: &str, nativizeNewlines: bool) -> i64 {
    string.encode_utf16().count() as i64 + saltos(string, nativizeNewlines)
}
fn saltos(s: &str, nativiza: bool) -> i64 { if nativiza && cfg!(windows) { s.matches('\n').count() as i64 } else { 0 } }

/// Melder_peek32to16 (y Melder_32to16), con el cero final.
pub fn Melder_peek32to16(text: &str, nativizeNewlines: bool) -> Vec<u16> {
    let mut r = Vec::with_capacity(text.len() + 1);
    for u in text.encode_utf16() {
        if u == 10 && nativizeNewlines && cfg!(windows) { r.push(13) }
        r.push(u);
    }
    r.push(0);
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validez_y_conversiones() {
        assert!(Melder_isValidAscii("a") && !Melder_str8IsValidAscii("ñ".as_bytes()));
        assert!(Melder_isEncodable("𝄞", None) && Melder_isEncodable("ñ", Some(255)) && !Melder_isEncodable("ñ", Some(127)));
        assert!(Melder_str8IsValidUtf8(b"\xe0\x80\x80\xed\xa0\x80") && std::str::from_utf8(b"\xe0\x80\x80").is_err());
        for malo in [&b"\x80"[..], b"\xc1\x80", b"\xc3", b"\xc3a", b"\xf5\x80\x80\x80"] { assert!(!Melder_str8IsValidUtf8(malo), "{malo:?}") }
        assert_eq!(decodifica_utf8(b"a\xc3\xb1\xe0\x81\x81\xed\xa0\x80\xf0\x9d\x84\x9e"), ['a', 'ñ', 'A', '\u{FFFD}', '𝄞']);
        assert_eq!(MelderString_8to32(b"a\x80\xc3b\xc3\xb1"), "a\u{FFFD}\u{FFFD}\u{E2}ñ");
        let mut t = b"a\r\nb\rc\r".to_vec();
        assert_eq!((Melder_killReturns_inplace(&mut t), t.as_slice()), (6, &b"a\nb\nc\n"[..]));
        assert_eq!((Melder_length_utf8("ñ\n", true), Melder_length_utf16("𝄞\n", true), Melder_length_utf16("𝄞\n", false)), (4, 4, 3));
        assert_eq!(Melder_peek32to16("a\n", true), [97, 13, 10, 0]);
    }
}
