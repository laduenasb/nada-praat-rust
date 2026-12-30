// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_kar.h: clases de caracteres y mayúsculas (Paul Boersma).
//! `char32` es aquí `u32`, para poder tratar el cero final como un carácter más.
pub use crate::kar_datos::{DESCOMPOSICION, LONGCHAR};
use crate::kar_datos::{ETAPA1, ETAPA2, PROPIEDADES};

pub const kUCD_TOP_OF_ASCII: u32 = 127;
pub const kUCD_TOP_OF_LIST: u32 = 0x2FA1D;
pub const mUCD_UPPERCASE_LETTER: u32 = 1 << 0;
pub const mUCD_LOWERCASE_LETTER: u32 = 1 << 1;
pub const mUCD_TITLECASE_LETTER: u32 = 1 << 2;
pub const mUCD_LETTER: u32 = 0b11111;
pub const mUCD_DECIMAL_NUMBER: u32 = 1 << 8;
pub const mUCD_ALPHANUMERIC: u32 = mUCD_LETTER | 0b111 << 8;
pub const mUCD_PUNCTUATION: u32 = 0b1111111 << 11;
pub const mUCD_SYMBOL: u32 = 0b1111 << 18;
pub const mUCD_SPACE_SEPARATOR: u32 = 0b11 << 22;
pub const mUCD_NEWLINE: u32 = 0b11 << 24;
pub const mUCD_SEPARATOR: u32 = mUCD_SPACE_SEPARATOR | mUCD_NEWLINE;
pub const mUCD_CONTROL: u32 = 1 << 26;
pub const mUCD_WORD_CHARACTER: u32 = 1 << 29;
pub const mUCD_NULL: u32 = 1 << 30;
pub const mUCD_END_OF_INK: u32 = mUCD_SEPARATOR | mUCD_NULL;
pub const mUCD_END_OF_LINE: u32 = mUCD_NEWLINE | mUCD_NULL;

#[inline]
fn info(kar: u32) -> &'static (u32, i32, i32, i32) {
    &PROPIEDADES[ETAPA2[ETAPA1[(kar >> 7) as usize] as usize * 128 + (kar & 127) as usize] as usize]
}
/// `theUnicodeDatabase [kar]. features`; 0 fuera de la lista.
#[inline]
pub fn features(kar: u32) -> u32 { if kar <= kUCD_TOP_OF_LIST { info(kar).0 } else { 0 } }
#[inline]
fn tiene(kar: u32, mascara: u32) -> bool { features(kar) & mascara != 0 }
#[inline]
fn ascii(kar: u32, mascara: u32) -> bool { kar <= kUCD_TOP_OF_ASCII && features(kar) & mascara != 0 }

pub fn Melder_isHorizontalSpace(kar: u32) -> bool { tiene(kar, mUCD_SPACE_SEPARATOR) }
pub fn Melder_isAsciiHorizontalSpace(kar: u32) -> bool { kar == 9 || kar == 32 }
pub fn Melder_isVerticalSpace(kar: u32) -> bool { tiene(kar, mUCD_NEWLINE) }
pub fn Melder_isAsciiVerticalSpace(kar: u32) -> bool { (10..=13).contains(&kar) }
pub fn Melder_isHorizontalOrVerticalSpace(kar: u32) -> bool { tiene(kar, mUCD_SEPARATOR) }
pub fn Melder_isAsciiHorizontalOrVerticalSpace(kar: u32) -> bool { ascii(kar, mUCD_SEPARATOR) }
pub fn Melder_isEndOfInk(kar: u32) -> bool { tiene(kar, mUCD_END_OF_INK) }
pub fn Melder_isEndOfLine(kar: u32) -> bool { tiene(kar, mUCD_END_OF_LINE) }
pub fn Melder_isEndOfText(kar: u32) -> bool { kar == 0 }
/// Ojo: falso para los caracteres que pasan de la lista, como en Praat.
pub fn Melder_staysWithinInk(kar: u32) -> bool { kar <= kUCD_TOP_OF_LIST && !tiene(kar, mUCD_END_OF_INK) }
pub fn Melder_staysWithinLine(kar: u32) -> bool { kar <= kUCD_TOP_OF_LIST && !tiene(kar, mUCD_END_OF_LINE) }
pub fn Melder_isLetter(kar: u32) -> bool { tiene(kar, mUCD_LETTER) }
pub fn Melder_isAsciiLetter(kar: u32) -> bool { ascii(kar, mUCD_LETTER) }
pub fn Melder_isUpperCaseLetter(kar: u32) -> bool { tiene(kar, mUCD_UPPERCASE_LETTER) }
pub fn Melder_isAsciiUpperCaseLetter(kar: u32) -> bool { (65..=90).contains(&kar) }
pub fn Melder_isLowerCaseLetter(kar: u32) -> bool { tiene(kar, mUCD_LOWERCASE_LETTER) }
pub fn Melder_isAsciiLowerCaseLetter(kar: u32) -> bool { (97..=122).contains(&kar) }
pub fn Melder_isTitleCaseLetter(kar: u32) -> bool { tiene(kar, mUCD_TITLECASE_LETTER) }
pub fn Melder_isAsciiTitleCaseLetter(kar: u32) -> bool { (65..=90).contains(&kar) }
pub fn Melder_isDecimalNumber(kar: u32) -> bool { tiene(kar, mUCD_DECIMAL_NUMBER) }
pub fn Melder_isAsciiDecimalNumber(kar: u32) -> bool { (48..=57).contains(&kar) }
/// Tal cual: Praat acepta de la A a la Z.
pub fn Melder_isHexadecimalDigit(kar: u32) -> bool { (48..=57).contains(&kar) || (65..=90).contains(&kar) || (97..=122).contains(&kar) }
pub fn Melder_isAlphanumeric(kar: u32) -> bool { tiene(kar, mUCD_ALPHANUMERIC) }
pub fn Melder_isAsciiAlphanumeric(kar: u32) -> bool { ascii(kar, mUCD_ALPHANUMERIC) }
pub fn Melder_isWordCharacter(kar: u32) -> bool { tiene(kar, mUCD_WORD_CHARACTER) }
pub fn Melder_isAsciiWordCharacter(kar: u32) -> bool { ascii(kar, mUCD_WORD_CHARACTER) }
pub fn Melder_isPunctuationOrSymbol(kar: u32) -> bool { tiene(kar, mUCD_PUNCTUATION | mUCD_SYMBOL) }
pub fn Melder_isAsciiPunctuationOrSymbol(kar: u32) -> bool { ascii(kar, mUCD_PUNCTUATION | mUCD_SYMBOL) }
pub fn Melder_isControl(kar: u32) -> bool { tiene(kar, mUCD_CONTROL) }
pub fn Melder_isAsciiControl(kar: u32) -> bool { ascii(kar, mUCD_CONTROL) }
pub fn Melder_isPrintable(kar: u32) -> bool { kar <= kUCD_TOP_OF_LIST && !tiene(kar, mUCD_CONTROL) }
pub fn Melder_isAsciiPrintable(kar: u32) -> bool { kar <= kUCD_TOP_OF_ASCII && !tiene(kar, mUCD_CONTROL) }
pub fn Melder_hasInk(kar: u32) -> bool { kar <= kUCD_TOP_OF_LIST && !tiene(kar, mUCD_CONTROL | mUCD_SEPARATOR) }
pub fn Melder_hasAsciiInk(kar: u32) -> bool { kar <= kUCD_TOP_OF_ASCII && !tiene(kar, mUCD_CONTROL | mUCD_SEPARATOR) }
fn mueve(kar: u32, delta: i32) -> u32 { (kar as i32 + delta) as u32 }
pub fn Melder_toUpperCase(kar: u32) -> u32 { if kar <= kUCD_TOP_OF_LIST { mueve(kar, info(kar).1) } else { kar } }
pub fn Melder_toLowerCase(kar: u32) -> u32 { if kar <= kUCD_TOP_OF_LIST { mueve(kar, info(kar).2) } else { kar } }
pub fn Melder_toTitleCase(kar: u32) -> u32 { if kar <= kUCD_TOP_OF_LIST { mueve(kar, info(kar).3) } else { kar } }
/// `theUnicodeDatabase [kar]. decomposed`
pub fn Melder_decomposed(kar: u32) -> Option<&'static str> {
    DESCOMPOSICION.binary_search_by_key(&kar, |d| d.0).ok().map(|i| DESCOMPOSICION[i].1)
}

/// Los `Melder_skip…` y `Melder_findEndOf…` trabajan con el índice dentro de un texto que acaba en 0.
pub fn Melder_findEndOfHorizontalSpace(texto: &[u32], mut p: usize) -> usize { while Melder_isHorizontalSpace(texto[p]) { p += 1 } p }
pub fn Melder_skipHorizontalSpace(texto: &[u32], p: &mut usize) { *p = Melder_findEndOfHorizontalSpace(texto, *p) }
pub fn Melder_skipHorizontalOrVerticalSpace(texto: &[u32], p: &mut usize) { while Melder_isHorizontalOrVerticalSpace(texto[*p]) { *p += 1 } }
pub fn Melder_findEndOfInk(texto: &[u32], mut p: usize) -> usize { while Melder_staysWithinInk(texto[p]) { p += 1 } p }
pub fn Melder_findEndOfLine(texto: &[u32], mut p: usize) -> usize { while Melder_staysWithinLine(texto[p]) { p += 1 } p }
pub fn Melder_skipToEndOfLine(texto: &[u32], p: &mut usize) { *p = Melder_findEndOfLine(texto, *p) }
pub fn Melder_findInk(texto: &[u32]) -> Option<usize> { texto.iter().take_while(|&&k| k != 0).position(|&k| Melder_hasInk(k)) }
/// El cero lleva la marca mUCD_NULL, no la de espacio: el texto sin espacios da `None`.
pub fn Melder_findHorizontalOrVerticalSpace(texto: &[u32]) -> Option<usize> {
    texto.iter().take_while(|&&k| k != 0).position(|&k| Melder_isHorizontalOrVerticalSpace(k))
}
