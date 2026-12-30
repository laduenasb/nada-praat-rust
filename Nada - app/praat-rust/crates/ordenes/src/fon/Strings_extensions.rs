// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Strings_extensions.cpp (David Weenink). Faltan las de índices y permutaciones.
use super::*;
pub fn Strings_createFixedLength(numberOfStrings: i64) -> R<Strings> {
    if numberOfStrings < 0 { return throw("The number of strings should not be negative.\nStrings not created.") }
    let mut me = Strings::default(); me.strings = vec![None; numberOfStrings as usize]; me.numberOfStrings = numberOfStrings; Ok(me)
}
pub fn Strings_createAsCharacters(string: &str) -> Strings { Strings_createFromSTRVEC(&string.chars().map(String::from).collect::<Vec<_>>()) }
pub fn Strings_createAsTokens(token_string: &str, separator_string: &str) -> Strings {
    let sep = if separator_string.is_empty() { " " } else { separator_string };
    Strings_createFromSTRVEC(&token_string.split(|c| sep.contains(c)).filter(|x| !x.is_empty()).map(String::from).collect::<Vec<_>>())
}
pub fn Strings_append(me: &[&Strings]) -> Strings {
    let mut thee = Strings::default(); thee.strings = me.iter().flat_map(|s| s.strings.iter().cloned()).collect(); thee.numberOfStrings = thee.strings.len() as i64; thee
}
pub fn Strings_createFromSTRVEC(strings: &[String]) -> Strings { let mut me = Strings::default(); me.strings = strings.iter().cloned().map(Some).collect(); me.numberOfStrings = me.strings.len() as i64; me }
pub fn Strings_extractPart(me: &Strings, from: i64, to: i64) -> R<Strings> {
    if !(from > 0 && from <= to && to <= me.numberOfStrings) { return throw(format!("Strings_extractPart: begin and end should be in interval [1, {}].\n{}: no part extracted.", me.numberOfStrings, messageName(me))) }
    let mut thee = Strings::default(); thee.strings = me.strings[u(from)..to as usize].to_vec(); thee.numberOfStrings = thee.strings.len() as i64; Ok(thee)
}
