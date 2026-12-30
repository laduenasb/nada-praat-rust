// SPDX-License-Identifier: GPL-3.0-or-later
//! Escritura de texto de melder/MelderFile.cpp y las funciones texput de melder/abcio.cpp.
use crate::ftoa;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum OutputEncoding { Utf8, Utf16, AsciiThenUtf16, IsoLatin1ThenUtf16 }

/// Texto en memoria; la codificación y los finales de línea de Windows se aplican en `into_bytes`.
pub struct TextOut { pub text: String, pub verbose: bool, indent: usize }

/// Praat quita el prefijo `d_` de los nombres de campo al escribir.
fn part(s: &str) -> &str { s.strip_prefix("d_").unwrap_or(s) }

impl TextOut {
    pub fn new(verbose: bool) -> Self { Self { text: String::new(), verbose, indent: 0 } }
    pub fn write(&mut self, s: &str) { self.text.push_str(s); }
    fn leader(&mut self, name: &[&str]) {
        self.text.push('\n');
        if self.verbose {
            self.text.extend(std::iter::repeat(' ').take(self.indent));
            for s in name { self.text.push_str(part(s)); }
        }
    }
    pub fn intro(&mut self, name: &[&str]) {
        if self.verbose { self.leader(name); }
        self.indent += 4;
    }
    pub fn exdent(&mut self) { self.indent -= 4; }
    fn value(&mut self, name: &[&str], equals: &str, value: &str) {
        self.leader(name);
        if self.verbose { self.text.push_str(equals); }
        self.text.push_str(value);
        if self.verbose { self.text.push(' '); }
    }
    pub fn integer(&mut self, x: i64, name: &[&str]) { self.value(name, " = ", &ftoa::integer(x)); }
    pub fn r32(&mut self, x: f64, name: &[&str]) { self.value(name, " = ", &ftoa::single(x)); }
    pub fn r64(&mut self, x: f64, name: &[&str]) { self.value(name, " = ", &ftoa::double(x)); }
    pub fn complex(&mut self, z: (f64, f64), name: &[&str]) { self.value(name, " = ", &ftoa::dcomplex(z)); }
    pub fn enumerated(&mut self, text: &str, name: &[&str]) { self.value(name, " = ", &format!("<{text}>")); }
    pub fn eb(&mut self, x: bool, name: &[&str]) { self.value(name, " = ", if x { "<true>" } else { "<false>" }); }
    pub fn eq(&mut self, x: bool, name: &[&str]) { self.value(name, "? ", if x { "<yes>" } else { "<no>" }); }
    pub fn ex(&mut self, x: bool, name: &[&str]) { self.value(name, "? ", if x { "<exists>" } else { "<absent>" }); }
    pub fn string(&mut self, s: &Option<String>, name: &[&str]) {
        self.value(name, " = ", &format!("\"{}\"", s.as_deref().unwrap_or("").replace('"', "\"\"")));
    }
    pub fn into_bytes(self, encoding: OutputEncoding, crlf: bool) -> Vec<u8> {
        use OutputEncoding::*;
        let limit = match encoding { AsciiThenUtf16 => 127, IsoLatin1ThenUtf16 => 255, _ => 0 };
        let text = if crlf { self.text.replace('\n', "\r\n") } else { self.text };
        match encoding {
            Utf8 => text.into_bytes(),
            AsciiThenUtf16 | IsoLatin1ThenUtf16 if text.chars().all(|c| c as u32 <= limit) => text.chars().map(|c| c as u8).collect(),
            _ => [0xfe, 0xff].into_iter().chain(text.encode_utf16().flat_map(u16::to_be_bytes)).collect(),
        }
    }
}
