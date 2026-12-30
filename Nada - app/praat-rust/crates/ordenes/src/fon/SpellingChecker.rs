// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/SpellingChecker.cpp (Paul Boersma).
use super::*;
pub fn WordList_upto_SpellingChecker(me: &WordList) -> SpellingChecker {
    let mut thee = SpellingChecker::default();
    thee.wordList = Some(Box::new(copia(me))); thee.userDictionary = Some(Box::default()); thee.separatingCharacters = Some(".,;:()\"".into());
    thee
}
pub fn SpellingChecker_extractWordList(me: &SpellingChecker) -> WordList { copia(&**me.wordList.as_ref().unwrap()) }
pub fn SpellingChecker_replaceWordList(me: &mut SpellingChecker, list: &WordList) { me.wordList = Some(Box::new(copia(list))) }
pub fn SpellingChecker_extractUserDictionary(me: &SpellingChecker) -> R<StringSet> {
    match me.userDictionary.as_deref() { Some(x) if !x.items.is_empty() => Ok(copia(x)), _ => throw(format!("This spelling checker does not contain a user dictionary.\n{}: user dictionary not extracted.", messageName(me))) }
}
pub fn SpellingChecker_replaceUserDictionary(me: &mut SpellingChecker, x: &StringSet) { me.userDictionary = Some(Box::new(copia(x))) }
fn mayuscula(w: &str) -> bool { w.chars().next().is_some_and(char::is_uppercase) }
/// Los trozos de una lista separada por espacios. Con espacios al final Praat toma además un trozo vacío, que está en cualquier palabra.
fn trozos(t: &Option<String>) -> Vec<&str> {
    let mut v = vec![]; let mut p = s(t);
    while !p.is_empty() { p = p.trim_start_matches(char::is_whitespace); let n = p.find(' ').unwrap_or(p.len()); v.push(&p[..n]); p = &p[n..] }
    v
}
pub fn SpellingChecker_isWordAllowed(me: &SpellingChecker, word: &str) -> bool {
    if trozos(&me.allowAllWordsContaining).iter().any(|t| word.contains(t)) { return true }
    if me.allowAllNames {
        if mayuscula(word) || trozos(&me.namePrefixes).iter().any(|t| word.strip_prefix(t).is_some_and(mayuscula)) { return true }
    } else if me.allowAllAbbreviations && mayuscula(word) && !word.chars().any(char::is_lowercase) { return true }
    if trozos(&me.allowAllWordsStartingWith).iter().any(|t| word.starts_with(t)) || trozos(&me.allowAllWordsEndingIn).iter().any(|t| word.ends_with(t)) { return true }
    if me.wordList.as_ref().is_some_and(|l| WordList_hasWord(l, word)) { return true }
    word.chars().count() <= 3333 && me.userDictionary.as_ref().is_some_and(|d| cadenas(d).contains(&Longchar_nativize(word, false).as_str()))
}
pub fn SpellingChecker_addNewWord(me: &mut SpellingChecker, word: &str) -> R<()> {
    if word.is_empty() { return throw(format!("Cannot add empty word.\n{}: word \"{word}\" not added.", messageName(me))) }
    let d = me.userDictionary.get_or_insert_default();
    if let Err(i) = cadenas(d).binary_search_by(|x| x.chars().cmp(word.chars())) { let mut x = SimpleString::default(); x.string = Some(word.into()); d.items.insert(i, Box::new(x)) }
    Ok(())
}
/// Con `start` en el principio de la palabra, como en Praat.
pub fn SpellingChecker_nextNotAllowedWord(me: &SpellingChecker, sentence: &str, start: &mut i64) -> Option<String> {
    let t: Vec<char> = sentence.chars().collect(); let mut p = *start as usize;
    let separa = |c: char| c == ' ' || s(&me.separatingCharacters).contains(c);
    loop {
        let &c = t.get(p)?;
        if c == '(' && me.allowAllParenthesized { p += 1; loop { let &k = t.get(p)?; p += 1; if k == ')' { break } } }
        else if separa(c) { p += 1 }
        else { *start = p as i64; let a = p; while p < t.len() && !separa(t[p]) { p += 1 } let w: String = t[a..p].iter().collect(); if !SpellingChecker_isWordAllowed(me, &w) { return Some(w) } }
    }
}
