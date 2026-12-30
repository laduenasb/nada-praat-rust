// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Strings.cpp (Paul Boersma) y Strings_change de dwtools/Strings_extensions.cpp (David Weenink).
use super::*;
fn textos(me: &Strings) -> Vec<String> { me.strings.iter().map(|x| s(x).to_string()).collect() }
fn de_textos(v: Vec<String>) -> Strings { let mut me = Strings::default(); me.numberOfStrings = v.len() as i64; me.strings = v.into_iter().map(Some).collect(); me }
fn checkStringNumber(me: &Strings, i: i64) -> R<()> {
    if i < 1 { return throw(format!("The element number should be at least 1, not {i}.")) }
    if i > me.numberOfStrings { return throw(format!("The element number should be at most the number of elements ({}), not{i}.", me.numberOfStrings)) }   // sin espacio, como en Praat
    Ok(())
}
pub fn Strings_createFromTexts(texts: &[String]) -> R<Strings> { Ok(de_textos(texts.to_vec())) }
pub fn Strings_createAsFileList(path: &str) -> R<Strings> { fileNames_STRVEC(path).map(de_textos).context(|| "Strings object not created as file list.".into()) }
pub fn Strings_createAsFolderList(path: &str) -> R<Strings> { folderNames_STRVEC(path).map(de_textos).context(|| "Strings object not created as folder list.".into()) }
pub fn Strings_genericize(me: &mut Strings) { for x in me.strings.iter_mut().flatten() { if x.chars().any(|c| c as u32 > 126) { *x = Longchar_genericize(x) } } }
pub fn Strings_nativize(me: &mut Strings) { for x in me.strings.iter_mut().flatten() { *x = Longchar_nativize(x, false) } }
pub fn Strings_sort(me: &mut Strings) { *me = { let mut t = de_textos(sort_STRVEC(&textos(me))); t.name = me.name.clone(); t } }
pub fn Strings_remove(me: &mut Strings, position: i64) -> R<()> {
    checkStringNumber(me, position).context(|| format!("{}: string {position} not removed.", messageName(&*me)))?;
    me.strings.remove(u(position)); me.numberOfStrings -= 1; Ok(())
}
pub fn Strings_replace(me: &mut Strings, stringNumber: i64, text: &str) -> R<()> {
    checkStringNumber(me, stringNumber).context(|| format!("{}: string {stringNumber} not replaced.", messageName(&*me)))?;
    me.strings[u(stringNumber)] = Some(text.into()); Ok(())
}
pub fn Strings_insert(me: &mut Strings, mut position: i64, text: &str) -> R<()> {
    if position == 0 { position = me.numberOfStrings + 1 }
    let n = me.numberOfStrings + 1;
    // Falta el espacio detrás de «not», como en Praat.
    (|| if position < 1 { throw(format!("The element number should be at least 1, not {position}.")) } else if position > n { throw(format!("The element number should be at most the number of elements plus 1 ({n}), not{position}.")) } else { Ok(()) })()
        .context(|| format!("{}: no string inserted at position {position}.", messageName(&*me)))?;
    me.strings.insert(u(position), Some(text.into())); me.numberOfStrings = n; Ok(())
}
pub fn Strings_change(me: &Strings, search: &str, replace: &str, maximumNumberOfReplaces: i64, nmatches: &mut i64, nstringmatches: &mut i64, use_regexp: bool) -> R<Strings> {
    (|| { let (r, a, b) = string32vector_searchAndReplace(&textos(me), search, replace, maximumNumberOfReplaces, use_regexp)?; *nmatches = a; *nstringmatches = b; Ok(de_textos(r)) })().context(|| format!("{}: not changed.", messageName(me)))
}
