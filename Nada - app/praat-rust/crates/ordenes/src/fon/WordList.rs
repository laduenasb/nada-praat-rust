// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/WordList.cpp (Paul Boersma): lista de palabras ordenada, cada una con su salto de línea.
use super::*;
/// Las cadenas de una StringSet, en su orden.
pub fn cadenas(me: &StringSet) -> Vec<&str> { me.items.iter().map(|x| s(&x.as_any().downcast_ref::<SimpleString>().unwrap().string)).collect() }
pub fn hace_StringSet(v: Vec<String>) -> StringSet { let mut me = StringSet::default(); for t in v { let mut x = SimpleString::default(); x.string = Some(t); me.items.push(Box::new(x)) } me }
pub fn Strings_to_WordList(me: &Strings) -> R<WordList> {
    (|| {
        for (i, x) in me.strings.iter().enumerate() { if s(x).chars().any(char::is_whitespace) { return throw(format!("String {} contains a space and can therefore not be included in a WordList.", i + 1)) } }
        let mut v: Vec<String> = me.strings.iter().map(|x| s(x).to_string()).collect();
        v.sort_by(|a, b| a.chars().cmp(b.chars())); v.dedup();
        let mut him = WordList::default();
        let t: String = v.iter().flat_map(|x| [x.as_str(), "\n"]).collect();
        him.length = t.chars().count() as i64; him.string = Some(t);
        Ok(him)
    })().context(|| format!("{}: not converted to WordList.", messageName(me)))
}
pub fn WordList_to_Strings(me: &WordList) -> Strings {
    let mut thee = Strings::default();
    let t = s(&me.string);
    thee.strings = t[..t.rfind('\n').map_or(0, |i| i + 1)].split_terminator('\n').map(|x| Some(x.to_string())).collect();
    thee.numberOfStrings = thee.strings.len() as i64;
    thee
}
/// `p` es el resto de la lista desde el principio de una palabra.
fn compare(word: &[char], p: &[char]) -> i32 {
    let mut i = 0;
    loop {
        let (a, b) = (word.get(i).copied(), p.get(i).copied().unwrap_or('\0'));
        let Some(a) = a else { return if b == '\n' { 0 } else { -1 } };
        if b == '\n' || a > b { return 1 }
        if a < b { return -1 }
        i += 1;
    }
}
pub fn WordList_hasWord(me: &WordList, word: &str) -> bool {
    if word.chars().count() > 3333 { return false }
    let w: Vec<char> = Longchar_nativize(word, false).chars().collect();
    let t: Vec<char> = s(&me.string).chars().collect(); let n = t.len() as i64;
    let inicio = |mut p: i64| { if p <= 0 { return 0 } p -= 1; while p >= 0 && t[p as usize] != '\n' { p -= 1 } p + 1 };
    let sigue = |mut p: i64| { if p >= n - 1 { return n } while t[p as usize] != '\n' { p += 1 } p + 1 };
    let antes = |mut p: i64| { if p <= 0 { return -1 } p -= 1; if t[p as usize] != '\n' { return -1 } if p <= 0 { return 0 } p -= 1; while p >= 0 && t[p as usize] != '\n' { p -= 1 } p + 1 };
    let cf = |p: i64| compare(&w, &t[(p as usize).min(t.len())..]);
    let mut p = n / 2; let mut d = p / 2;
    while d > 20 { p = inicio(p); let c = cf(p); if c == 0 { return true } if c < 0 { p -= d } else { p += d } d /= 2 }
    p = inicio(p); let c = cf(p);
    if c == 0 { return true }
    loop { p = if c > 0 { sigue(p) } else { antes(p) }; if p < 0 || p >= n { return false } let q = cf(p); if q == 0 { return true } if (q > 0) != (c > 0) { return false } }
}
