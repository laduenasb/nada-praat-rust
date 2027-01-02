// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Data.cpp: leer y escribir archivos de objetos.
use crate::clases::{ALIASES, READABLE};
use crate::thing::*;
use praat_melder::{abcio::{BinIn, BinOut}, readtext::MelderReadText, throw, writefile::{OutputEncoding, TextOut}, Context, MelderError, R};
use std::path::Path;

pub fn class_from_name(name: &str) -> Option<&'static ClassInfo> {
    if name == "ManPages" {
        return Some(&crate::manual::ManPages_class);
    }
    READABLE.iter().find(|c| c.name == name).copied().or_else(|| ALIASES.iter().find(|a| a.0 == name).map(|a| a.1))
}
fn find(data: &[u8], what: &[u8]) -> Option<usize> {   // como strstr: hasta el primer byte nulo
    let end = data.iter().position(|b| *b == 0).unwrap_or(data.len());
    data[..end].windows(what.len()).position(|w| w == what)
}
pub fn read_from_text(data: &[u8]) -> R<Box<dyn Data>> {
    let mut t = MelderReadText::from_bytes(data)?;
    let Some(line) = t.read_line() else { return throw("No lines.") };
    if line.contains("ooText2File") { return throw("This Praat version cannot read this Praat file. Please download a newer version of Praat."); }
    let (mut me, version) = if line.contains("ooTextFile") {
        new_from_class_name(&t.string()?.unwrap_or_default())?
    } else if let Some(end) = line.find("TextFile") {
        (new_from_class_name(&line[..end])?.0, -1)
    } else {
        return throw("Not an old-type text file; should not occur.");
    };
    read_text(&mut *me, &mut t, version)?;
    Ok(me)
}
pub fn read_from_binary(data: &[u8]) -> R<Box<dyn Data>> {
    let start = &data[..data.len().min(199)];
    if find(start, b"ooBinary2File").is_some() { return throw("This Praat version cannot read this Praat file. Please download a newer version of Praat."); }
    let mut f = BinIn::new(data);
    let (mut me, version) = if find(start, b"ooBinaryFile").is_some() {
        f.position = "ooBinaryFile".len();
        new_from_class_name(&f.s8()?.unwrap_or_default())?
    } else if let Some(end) = find(start, b"BinaryFile") {
        f.position = end + "BinaryFile".len();
        (new_from_class_name(&String::from_utf8_lossy(&start[..end]))?.0, -1)
    } else {
        return throw("Not a Data binary file.");
    };
    read_binary(&mut *me, &mut f, version)?;
    Ok(me)
}
/// Data_readFromFile. Los reconocedores de otros formatos (sonido, tablas…) se añadirán con sus módulos.
pub fn read_from_file(path: &Path) -> R<Box<dyn Data>> {
    let shown = path.display();
    let data = std::fs::read(path).map_err(|_| MelderError(format!("Cannot open file “{shown}”.")))?;
    set_directory_being_read(path.parent().unwrap_or(Path::new("")));
    let text = |d: &[u8]| read_from_text(d).context(|| format!("Data not read from text file “{shown}”."));
    let h = &data[..data.len().min(512)];
    let n = h.len();
    if n > 9 && h.starts_with(&[0x1f, 0x8b]) { return text(&data); }
    let near = |name: &[u8]| n > 11 && find(h, name).is_some_and(|p| p + name.len() < n && p < 40);
    if near(b"TextFile") || near(b"Text2File") { return text(&data); }
    let wide = b"T\0e\0x\0t\0F\0i\0l\0e";
    if n > 22 && h[..n.min(100)].windows(15).position(|w| w == wide).is_some_and(|p| p + 15 < n && p < 80) { return text(&data); }
    if n > 13 && (near(b"BinaryFile") || near(b"Binary2File")) {
        return read_from_binary(&data).context(|| format!("Data not read from binary file “{shown}”."));
    }
    if h.iter().all(|b| (32..=126).contains(b)) { return text(&data); }
    throw(format!("File “{shown}” not recognized."))
}
/// v_writable: solo LongSound (fon/LongSound.h) dice que no.
fn v_writable(me: &dyn Data) -> bool { me.class_info().name != "LongSound" }
pub fn Data_canWriteText(me: &dyn Data) -> bool { v_writable(me) }
pub fn Data_canWriteBinary(me: &dyn Data) -> bool { v_writable(me) }
pub fn Data_canReadText(me: &dyn Data) -> bool { v_writable(me) }
pub fn Data_canReadBinary(me: &dyn Data) -> bool { v_writable(me) }

type Publica = fn(Box<dyn Data>) -> i32;
thread_local! { static thePublish: std::cell::Cell<Option<Publica>> = const { std::cell::Cell::new(None) }; }
/// Data_publish: entrega un objeto a quien lo haya pedido; 0 si no se publica.
pub fn Data_publish(me: Box<dyn Data>) -> i32 { thePublish.get().map_or(0, |f| f(me)) }
pub fn Data_setPublishProc(publish: Option<Publica>) { thePublish.set(publish) }

pub fn write_to_text(me: &dyn Data, verbose: bool, encoding: OutputEncoding, crlf: bool) -> R<Vec<u8>> {
    if !Data_canWriteText(me) { return throw(format!("Objects of class {} cannot be written to a text file.", me.class_info().name)) }
    let mut f = TextOut::new(verbose);
    f.write(&format!("File type = \"ooTextFile\"\nObject class = \"{}\"\n", me.class_info().name_and_version()));
    me.dyn_write_text(&mut f)?;
    f.write("\n");
    Ok(f.into_bytes(encoding, crlf))
}
pub fn write_to_binary(me: &dyn Data) -> R<Vec<u8>> {
    if !Data_canWriteBinary(me) { return throw(format!("Objects of class {} cannot be written to a generic binary file.", me.class_info().name)) }
    let mut f = BinOut { data: b"ooBinaryFile".to_vec() };
    f.w8(&Some(me.class_info().name_and_version()));
    me.dyn_write_binary(&mut f)?;
    Ok(f.data)
}

// ---- sys/Simple.cpp
pub fn SimpleInteger_create(number: i64) -> crate::clases::SimpleInteger { crate::clases::SimpleInteger { number, ..Default::default() } }
pub fn SimpleDouble_create(number: f64) -> crate::clases::SimpleDouble { crate::clases::SimpleDouble { number, ..Default::default() } }
/// `str32cmp`: el orden de los códigos de carácter.
pub fn SimpleString_compare(me: &crate::clases::SimpleString, thee: &crate::clases::SimpleString) -> std::cmp::Ordering {
    me.string.as_deref().unwrap_or("").cmp(thee.string.as_deref().unwrap_or(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_escribibles_y_publicacion() {
        let l = crate::longsound::LongSound::default();
        assert_eq!(write_to_text(&l, true, OutputEncoding::Utf8, false).unwrap_err().0, "Objects of class LongSound cannot be written to a text file.");
        assert_eq!(write_to_binary(&l).unwrap_err().0, "Objects of class LongSound cannot be written to a generic binary file.");
        assert!(!Data_canReadText(&l) && !Data_canReadBinary(&l));
        assert_eq!(Data_publish(Box::new(crate::longsound::LongSound::default())), 0);
        Data_setPublishProc(Some(|_| 1));
        assert_eq!(Data_publish(Box::new(crate::longsound::LongSound::default())), 1);
        Data_setPublishProc(None);
    }
}

#[cfg(test)]
mod tests_de_simples {
    use super::*;
    #[test]
    fn simples() {
        assert_eq!((SimpleInteger_create(3).number, SimpleDouble_create(0.5).number), (3, 0.5));
        let t = |x: &str| crate::clases::SimpleString { string: Some(x.into()), ..Default::default() };
        assert!(SimpleString_compare(&t("Z"), &t("a")).is_lt() && SimpleString_compare(&t("á"), &t("z")).is_gt() && SimpleString_compare(&t("a"), &t("a")).is_eq());
    }
}
