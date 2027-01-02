// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/MelderFile.cpp (Paul Boersma): un archivo abierto. El resto del Rust suele leer el archivo entero
//! y componer la salida en memoria; esto conserva el comportamiento del original byte a byte.
//! La salida FLAC la cierra quien codifica.
use crate::error::{throw, R};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Salida { #[default] Ascii, IsoLatin1, Utf8, Utf16 }

#[derive(Default)]
pub struct MelderFile {
    pub path: String,
    filePointer: Option<File>,
    feof: bool,
    pub openForReading: bool,
    pub openForWriting: bool,
    pub outputEncoding: Salida,
    pub requiresCRLF: bool,
    pub indent: i32,
}

impl MelderFile {
    pub fn new(path: &str) -> Self { Self { path: path.into(), ..Self::default() } }

    /// MelderFile_open, con los mensajes de Melder_fopen.
    pub fn MelderFile_open(&mut self) -> R<()> {
        self.filePointer = Some(self.abre(std::fs::OpenOptions::new().read(true), "open")?);
        self.feof = false;
        self.openForReading = true;
        Ok(())
    }
    /// MelderFile_create.
    pub fn MelderFile_create(&mut self) -> R<()> {
        self.filePointer = Some(self.abre(std::fs::OpenOptions::new().write(true).create(true).truncate(true), "create")?);
        self.feof = false;
        self.openForWriting = true;
        Ok(())
    }
    fn abre(&self, como: &std::fs::OpenOptions, que: &str) -> R<File> {
        if self.path.is_empty() { return throw("Cannot open null file.") }
        como.open(&self.path).or_else(|e| {
            let no = if e.kind() == std::io::ErrorKind::PermissionDenied { "No permission to " } else { "Cannot " };
            throw(format!("{no}{que} file “{}”.", self.path))
        })
    }

    fn fgetc(&mut self) -> Option<u8> {
        let mut b = [0u8];
        match self.filePointer.as_mut()?.read(&mut b) {
            Ok(1) => Some(b[0]),
            _ => { self.feof = true; None }
        }
    }
    fn ungetc(&mut self) { if let Some(f) = &mut self.filePointer { let _ = f.seek(SeekFrom::Current(-1)); } }

    /// MelderFile_readLine8: una línea sin su fin (LF, CR o CRLF); `None` cerrado o al final.
    pub fn MelderFile_readLine8(&mut self) -> Option<Vec<u8>> {
        if self.filePointer.is_none() || self.feof { return None }
        let mut linea = Vec::new();
        loop {
            let Some(c) = self.fgetc() else { break };
            if c == b'\n' {
                if self.fgetc().is_some() { self.ungetc() }   // si no hay más, la última línea vacía se ignora
                break;
            }
            if c == b'\r' {
                match self.fgetc() {
                    None => {}
                    Some(b'\n') => { if self.fgetc().is_some() { self.ungetc() } }
                    Some(_) => self.ungetc(),
                }
                break;
            }
            linea.push(c);
        }
        if let Some(n) = linea.iter().position(|b| *b == 0) { linea.truncate(n) }   // cadena de C
        Some(linea)
    }

    fn pon(&self, kar: char, truncado: bool, b: &mut Vec<u8>) {
        match self.outputEncoding {
            Salida::Ascii | Salida::IsoLatin1 => {
                // Al escribir una cadena se trunca a 8 bits antes de mirar si es un salto de línea.
                let k = kar as u32 as u8;
                let salto = if truncado { k == b'\n' } else { kar == '\n' };
                if salto && self.requiresCRLF { b.push(13) }
                b.push(k);
            }
            Salida::Utf8 => {
                if kar == '\n' && self.requiresCRLF { b.push(13) }
                b.extend_from_slice(kar.encode_utf8(&mut [0; 4]).as_bytes());
            }
            Salida::Utf16 => {
                if kar == '\n' && self.requiresCRLF { b.extend_from_slice(&[0, 13]) }
                for u in kar.encode_utf16(&mut [0; 2]) { b.extend_from_slice(&u.to_be_bytes()) }
            }
        }
    }
    fn escribe(&mut self, b: &[u8]) { if let Some(f) = &mut self.filePointer { let _ = f.write_all(b); } }

    /// MelderFile__writeOneStringPart.
    pub fn MelderFile__writeOneStringPart(&mut self, string: &str) {
        let mut b = Vec::new();
        for c in string.chars() { self.pon(c, true, &mut b) }
        self.escribe(&b);
    }
    pub fn MelderFile_writeCharacter(&mut self, kar: char) {
        let mut b = Vec::new();
        self.pon(kar, false, &mut b);
        self.escribe(&b);
    }

    pub fn MelderFile_seek(&mut self, position: SeekFrom) -> R<()> {
        let Some(f) = &mut self.filePointer else { return Ok(()) };
        if f.seek(position).is_err() {
            self.filePointer = None;
            return throw(format!("Cannot seek in file “{}”.", self.path));
        }
        self.feof = false;
        Ok(())
    }
    pub fn MelderFile_tell(&mut self) -> R<u64> {
        let Some(f) = &mut self.filePointer else { return Ok(0) };
        match f.stream_position() {
            Ok(x) => Ok(x),
            Err(_) => { self.filePointer = None; throw(format!("Cannot tell in file “{}”.", self.path)) }
        }
    }
    pub fn MelderFile_rewind(&mut self) {
        if let Some(f) = &mut self.filePointer { let _ = f.rewind(); self.feof = false; }
    }

    fn _MelderFile_close(&mut self, mayThrow: bool) -> R<()> {
        let mut fallo = false;
        if let Some(mut f) = self.filePointer.take() {
            if mayThrow { fallo = self.openForWriting && f.flush().is_err() }
        }
        self.openForWriting = false;
        self.openForReading = false;
        self.indent = 0;
        if fallo { return throw(format!("Error closing file “{}”.", self.path)) }
        Ok(())
    }
    pub fn MelderFile_close(&mut self) -> R<()> { self._MelderFile_close(true) }
    pub fn MelderFile_close_nothrow(&mut self) { let _ = self._MelderFile_close(false); }
}

/// MelderFile_length: -1 si no se puede abrir.
pub fn MelderFile_length(path: &str) -> i64 {
    File::open(path).and_then(|mut f| f.seek(SeekFrom::End(0))).map_or(-1, |n| n as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escribe_y_lee_lineas() {
        let ruta = std::env::temp_dir().join(format!("praat-melderfile-{}.txt", std::process::id()));
        let ruta = ruta.to_string_lossy().into_owned();
        let mut f = MelderFile::new(&ruta);
        f.requiresCRLF = true;
        f.outputEncoding = Salida::Utf8;
        f.MelderFile_create().unwrap();
        f.MelderFile__writeOneStringPart("añ\nb\r\rc");
        f.MelderFile_writeCharacter('\n');
        f.MelderFile_close().unwrap();
        assert_eq!(std::fs::read(&ruta).unwrap(), "añ\r\nb\r\rc\r\n".as_bytes());
        assert_eq!(MelderFile_length(&ruta), 11);
        f.MelderFile_open().unwrap();
        let lineas: Vec<_> = std::iter::from_fn(|| f.MelderFile_readLine8()).collect();
        assert_eq!(lineas, ["añ".as_bytes(), b"b", b"", b"c"]);
        f.MelderFile_rewind();
        assert_eq!(f.MelderFile_readLine8().unwrap(), "añ".as_bytes());
        assert_eq!(f.MelderFile_tell().unwrap(), 5);
        f.MelderFile_seek(SeekFrom::End(-3)).unwrap();
        assert_eq!(f.MelderFile_readLine8().unwrap(), b"c");
        assert_eq!(f.MelderFile_readLine8(), None);
        f.MelderFile_close_nothrow();
        assert_eq!(f.MelderFile_readLine8(), None);
        f.outputEncoding = Salida::Utf16;
        f.MelderFile_create().unwrap();
        f.MelderFile_writeCharacter('\n');
        f.MelderFile__writeOneStringPart("𝄞");
        f.MelderFile_close().unwrap();
        assert_eq!(std::fs::read(&ruta).unwrap(), [0, 13, 0, 10, 0xd8, 0x34, 0xdd, 0x1e]);
        std::fs::remove_file(&ruta).unwrap();
        assert_eq!(MelderFile_length(&ruta), -1);
        assert_eq!(f.MelderFile_open().unwrap_err().0, format!("Cannot open file “{ruta}”."));
    }
}
