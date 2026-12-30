// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/STRVEC.cpp (Paul Boersma).
use crate::num::*;
use crate::sort::sort_STRVEC;
use crate::str32::*;
use praat_melder::{throw, R};

fn fileOrFolderNames_STRVEC(path: &str, wantDirectories: bool, caseSensitive: bool) -> R<STRVEC> {
    if let Some(resto) = path.strip_prefix('~') {
        if resto.is_empty() || resto.starts_with(['/', '\\']) {
            let casa = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
            return fileOrFolderNames_STRVEC(&(casa + resto), wantDirectories, caseSensitive);
        }
    }
    let (mut carpeta, mut left, mut middle, mut right) = (path, "", "", "");
    if let Some(a) = path.find('*') {
        let b = path.rfind('*').unwrap();
        let antes = &path[..a];
        (carpeta, left) = match antes.rfind('/').or_else(|| antes.rfind('\\')) {
            Some(i) => (&antes[..i], &antes[i + 1..]),
            None => ("", antes),
        };
        if a != b { middle = &path[a + 1..b] }
        right = &path[b + 1..];
    }
    let no = || format!("Cannot open folder {carpeta}.");
    let Ok(entradas) = std::fs::read_dir(if carpeta.is_empty() { "." } else { carpeta }) else { return throw(no()) };
    let mut strings = Vec::new();
    for entrada in entradas {
        let Ok(entrada) = entrada else { continue };
        let nombre = entrada.file_name().to_string_lossy().into_owned();
        let carpeta = es_carpeta(&entrada);
        if nombre.starts_with('.') || carpeta != wantDirectories { continue }
        let mut hechos = 0;
        if !left.is_empty() {
            if str32ncmp_optionallyCaseSensitive(&nombre, left, Melder_length(left), caseSensitive) != 0 { continue }
            hechos = Melder_length(left);
        }
        if !middle.is_empty() {
            let resto: String = nombre.chars().skip(hechos as usize).collect();
            let Some(i) = str32str_optionallyCaseSensitive(&resto, middle, caseSensitive) else { continue };
            hechos += i as i64 + Melder_length(middle);
        }
        if !right.is_empty() {
            let desde = Melder_length(&nombre) - Melder_length(right);
            if desde < hechos || !crate::search::endsWith(&nombre, right, caseSensitive) { continue }
        }
        strings.push(nombre);
    }
    Ok(sort_STRVEC(&strings))
}
#[cfg(windows)]
fn es_carpeta(e: &std::fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    e.metadata().is_ok_and(|m| m.file_attributes() & 0x10 != 0)
}
#[cfg(not(windows))]
fn es_carpeta(e: &std::fs::DirEntry) -> bool { std::fs::metadata(e.path()).is_ok_and(|m| m.is_dir()) }

pub fn fileNames_STRVEC(path: &str) -> R<STRVEC> { fileOrFolderNames_STRVEC(path, false, true) }
pub fn folderNames_STRVEC(path: &str) -> R<STRVEC> { fileOrFolderNames_STRVEC(path, true, true) }
pub fn fileNames_caseInsensitive_STRVEC(path: &str) -> R<STRVEC> { fileOrFolderNames_STRVEC(path, false, false) }
pub fn folderNames_caseInsensitive_STRVEC(path: &str) -> R<STRVEC> { fileOrFolderNames_STRVEC(path, true, false) }

pub fn splitByWhitespace_STRVEC(string: &str) -> STRVEC {
    let t = a32(string);
    trozos(&t).iter().map(|&(a, b)| de32(&t[a..b])).collect()
}
/// Con separador vacío y texto no vacío Praat no acaba nunca; aquí es un error.
pub fn splitBy_STRVEC(string: &str, separator: &str) -> R<STRVEC> {
    if string.is_empty() && !separator.is_empty() { return Ok(vec![]) }
    if separator.is_empty() { return throw("The separator should not be empty.") }
    Ok(string.split(separator).map(String::from).collect())
}
pub fn readLinesFromFile_STRVEC(file: &std::path::Path) -> R<STRVEC> {
    let mut text = praat_melder::readtext::MelderReadText::from_file(file)?;
    Ok((0..text.number_of_lines()).map(|_| text.read_line().unwrap_or_default()).collect())
}
