// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/MelderReadText.cpp y MelderFile_readText de melder/melder_files.cpp.
use crate::error::{throw, Context, R};
use crate::{gzip, tablas};
use std::path::Path;
use std::sync::atomic::{AtomicI32, Ordering};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum InputEncoding {
    Utf8 = 1,
    Utf8ThenIsoLatin1,
    IsoLatin1,
    Utf8ThenWindowsLatin1,
    WindowsLatin1,
    Utf8ThenMacRoman,
    MacRoman,
}

impl InputEncoding {
    pub const ALL: [Self; 7] = [
        Self::Utf8,
        Self::Utf8ThenIsoLatin1,
        Self::IsoLatin1,
        Self::Utf8ThenWindowsLatin1,
        Self::WindowsLatin1,
        Self::Utf8ThenMacRoman,
        Self::MacRoman,
    ];

    pub const DEFAULT: Self = if cfg!(windows) {
        Self::Utf8ThenWindowsLatin1
    } else if cfg!(target_os = "macos") {
        Self::Utf8ThenMacRoman
    } else {
        Self::Utf8ThenIsoLatin1
    };

    pub fn from_number(number: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| *mode as i32 == number)
    }

    pub fn from_text(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.text() == text)
    }

    pub const fn text(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf8ThenIsoLatin1 => "try UTF-8, then ISO Latin-1",
            Self::IsoLatin1 => "ISO Latin-1",
            Self::Utf8ThenWindowsLatin1 => "try UTF-8, then Windows Latin-1",
            Self::WindowsLatin1 => "Windows Latin-1",
            Self::Utf8ThenMacRoman => "try UTF-8, then MacRoman",
            Self::MacRoman => "MacRoman",
        }
    }
}

impl Default for InputEncoding {
    fn default() -> Self { Self::DEFAULT }
}

static INPUT_ENCODING: AtomicI32 = AtomicI32::new(InputEncoding::DEFAULT as i32);

#[allow(non_snake_case)]
pub fn Melder_getInputEncoding() -> InputEncoding {
    InputEncoding::from_number(INPUT_ENCODING.load(Ordering::Relaxed)).unwrap()
}

#[allow(non_snake_case)]
pub fn Melder_setInputEncoding(encoding: InputEncoding) {
    INPUT_ENCODING.store(encoding as i32, Ordering::Relaxed);
}

pub fn is_space(c: char) -> bool { tablas::SEPARATORS.contains(&(c as u32)) }
fn to_char(x: u32) -> char { char::from_u32(x).unwrap_or('\u{fffd}') }

pub struct MelderReadText { text: Vec<char>, pub position: usize, previousPointerStep: usize }

fn kill_returns(text: Vec<char>) -> Vec<char> {
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        if text[i] == '\r' {
            if text.get(i + 1) == Some(&'\n') { i += 1; }
            out.push('\n');
        } else {
            out.push(text[i]);
        }
        i += 1;
    }
    out
}
fn decode8(bytes: &[u8], encoding: InputEncoding) -> R<Vec<char>> {
    use InputEncoding::*;
    if matches!(encoding, Utf8 | Utf8ThenIsoLatin1 | Utf8ThenWindowsLatin1 | Utf8ThenMacRoman) {
        // Melder_str8IsValidUtf8 admite más que from_utf8 (formas largas, sustitutos).
        if crate::textencoding::Melder_str8IsValidUtf8(bytes) {
            return Ok(crate::textencoding::decodifica_utf8(bytes));
        }
    }
    match encoding {
        IsoLatin1 | Utf8ThenIsoLatin1 => Ok(bytes.iter().copied().map(char::from).collect()),
        WindowsLatin1 | Utf8ThenWindowsLatin1 => Ok(decode_table(bytes, &tablas::WINDOWS_LATIN1)),
        MacRoman | Utf8ThenMacRoman => Ok(decode_table(bytes, &tablas::MACROMAN)),
        Utf8 => throw("Text is not valid UTF-8; please try a different text input encoding."),
    }
}

fn decode_table(bytes: &[u8], table: &[u32; 256]) -> Vec<char> {
    bytes.iter().map(|b| to_char(table[*b as usize])).collect()
}

pub fn decode(data: &[u8]) -> R<Vec<char>> {
    decode_with_encoding(data, Melder_getInputEncoding())
}

pub fn decode_with_encoding(data: &[u8], encoding: InputEncoding) -> R<Vec<char>> {
    if data.starts_with(&[0x1f, 0x8b]) {
        // MelderReadText_createFromFile fija Windows Latin-1 para gzip y conserva los retornos.
        let mut text = decode_table(&gzip::gunzip(data)?, &tablas::WINDOWS_LATIN1);
        if let Some(n) = text.iter().position(|c| *c == '\0') { text.truncate(n); }
        return Ok(text);
    }
    let big = data.starts_with(&[0xfe, 0xff]);
    if big || data.starts_with(&[0xff, 0xfe]) {
        let units: Vec<u16> = data[2..].chunks_exact(2).map(|b| if big { u16::from_be_bytes([b[0], b[1]]) } else { u16::from_le_bytes([b[0], b[1]]) }).collect();
        let mut out = Vec::with_capacity(units.len());
        let mut i = 0;
        while i < units.len() {
            let u = units[i] as u32;
            i += 1;
            out.push(if (0xd800..0xdc00).contains(&u) {
                let v = units.get(i).copied().unwrap_or(0) as u32;
                i += 1;   // Praat consume la segunda mitad aunque no sea válida
                if (0xdc00..=0xdfff).contains(&v) { to_char(0x10000 + ((u & 0x3ff) << 10) + (v & 0x3ff)) } else { '\u{fffd}' }
            } else {
                to_char(u)
            });
        }
        if let Some(n) = out.iter().position(|c| *c == '\0') { out.truncate(n); }
        return Ok(kill_returns(out));
    }
    let data = data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(data);
    let bytes: Vec<u8> = data.iter().copied().filter(|b| *b != 0).collect();   // «Ignored … null bytes»
    Ok(kill_returns(decode8(&bytes, encoding)?))
}

impl MelderReadText {
    pub fn from_file(path: &Path) -> R<Self> {
        match std::fs::read(path) {
            Ok(data) => Self::from_bytes(&data).context(|| format!("Error reading file “{}”.", path.display())),
            Err(_) => throw(format!("Cannot open file “{}”.", path.display())),
        }
    }
    pub fn from_bytes(data: &[u8]) -> R<Self> { Ok(Self { text: decode(data)?, position: 0, previousPointerStep: 0 }) }
    pub fn from_text(text: &str) -> Self { Self { text: text.chars().collect(), position: 0, previousPointerStep: 0 } }
    /// '\0' al final, sin avanzar.
    pub fn get_char(&mut self) -> char {
        match self.text.get(self.position) {
            Some(c) => { self.position += 1; self.previousPointerStep = 1; *c }
            None => { self.previousPointerStep = 0; '\0' }
        }
    }
    /// MelderReadText_ungetChar: deshace el último get_char (una sola vez).
    pub fn unget_char(&mut self) {
        self.position -= self.previousPointerStep;
        self.previousPointerStep = 0;
    }
    pub fn read_line(&mut self) -> Option<String> {
        self.previousPointerStep = 0;
        if self.position >= self.text.len() { return None; }
        let rest = &self.text[self.position..];
        let n = rest.iter().position(|c| *c == '\n');
        let line = rest[..n.unwrap_or(rest.len())].iter().collect();
        self.position += n.map_or(rest.len(), |n| n + 1);
        Some(line)
    }
    pub fn line_number(&self) -> usize { 1 + self.text[..self.position].iter().filter(|c| **c == '\n').count() }
    pub fn number_of_lines(&self) -> usize {
        let n = self.text.iter().filter(|c| **c == '\n').count();
        n + usize::from(self.text.len() > 1 && self.text.last() != Some(&'\n'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use InputEncoding::*;

    #[test]
    fn deshacer_un_caracter() {
        let mut t = MelderReadText::from_text("ab");
        t.unget_char();
        assert_eq!((t.get_char(), t.get_char()), ('a', 'b'));
        t.unget_char();
        t.unget_char();
        assert_eq!((t.get_char(), t.get_char()), ('b', '\0'));
        t.unget_char();
        assert_eq!(t.position, 2);
    }

    #[test]
    fn nombres_y_numeros_de_codificacion() {
        for (index, mode) in InputEncoding::ALL.into_iter().enumerate() {
            assert_eq!(InputEncoding::from_number(index as i32 + 1), Some(mode));
            assert_eq!(InputEncoding::from_text(mode.text()), Some(mode));
        }
        assert_eq!(InputEncoding::from_number(0), None);
        assert_eq!(InputEncoding::from_number(8), None);
        assert_eq!(InputEncoding::from_text("UTF-16"), None);
    }

    #[test]
    fn codificaciones_de_ocho_bits() {
        let decode = |data: &[u8], encoding| -> String {
            decode_with_encoding(data, encoding).unwrap().into_iter().collect()
        };
        for mode in [Utf8, Utf8ThenIsoLatin1, Utf8ThenWindowsLatin1, Utf8ThenMacRoman] {
            assert_eq!(decode("é".as_bytes(), mode), "é");
        }
        for (fixed, fallback, original, utf8_bytes) in [
            (IsoLatin1, Utf8ThenIsoLatin1, '\u{80}', "Ã©"),
            (WindowsLatin1, Utf8ThenWindowsLatin1, '€', "Ã©"),
            (MacRoman, Utf8ThenMacRoman, 'Ä', "√©"),
        ] {
            for mode in [fixed, fallback] {
                assert_eq!(decode(&[0x80], mode), original.to_string());
            }
            assert_eq!(decode("é".as_bytes(), fixed), utf8_bytes);
        }
        assert_eq!(
            decode_with_encoding(&[0x80], Utf8).unwrap_err().0,
            "Text is not valid UTF-8; please try a different text input encoding."
        );
    }

    #[test]
    fn marcas_de_orden_y_retornos() {
        let decode = |data: &[u8], encoding| -> String {
            decode_with_encoding(data, encoding).unwrap().into_iter().collect()
        };
        for mode in InputEncoding::ALL {
            assert_eq!(decode(b"\xff\xfe\xe9\x00\x0d\x00", mode), "é\n");
            assert_eq!(decode(b"\xfe\xff\x00\xe9\x00\x0d", mode), "é\n");
        }
        assert_eq!(decode(b"\xef\xbb\xbf\xc3\xa9\r\n", MacRoman), "√©\n");
        assert_eq!(decode(b"\xc3\0\xa9\r", Utf8), "é\n");
    }
}
