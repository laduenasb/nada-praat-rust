// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_str32.cpp y .h: comparar y buscar textos (Paul Boersma).
//! Las versiones `_32` trabajan con textos acabados en 0; las demás, con `&str`.
use crate::kar::*;
use std::cmp::Ordering;

/// De `&str` a texto de 32 bits con cero final.
pub fn a32(s: &str) -> Vec<u32> {
    let mut v: Vec<u32> = s.chars().map(|c| c as u32).take_while(|&k| k != 0).collect();
    v.push(0);
    v
}
/// De texto de 32 bits (hasta el primer 0) a `String`; lo que no es Unicode pasa a U+FFFD.
pub fn de32(t: &[u32]) -> String {
    t.iter().take_while(|&&k| k != 0).map(|&k| char::from_u32(k).unwrap_or('\u{FFFD}')).collect()
}
pub fn Melder_length(s: &str) -> i64 { s.chars().take_while(|&c| c != '\0').count() as i64 }
pub fn largo32(t: &[u32]) -> usize { t.iter().position(|&k| k == 0).unwrap_or(t.len()) }

fn signo(o: Ordering) -> i32 { o as i32 }
fn compara(a: impl Iterator<Item = u32>, b: impl Iterator<Item = u32>) -> i32 { signo(a.cmp(b)) }
fn letras(s: &str) -> impl Iterator<Item = u32> + '_ { s.chars().map(|c| c as u32) }

pub fn str32cmp(string1: &str, string2: &str) -> i32 { compara(letras(string1), letras(string2)) }
pub fn Melder_cmp(string1: &str, string2: &str) -> i32 { str32cmp(string1, string2) }
pub fn str32coll(string1: &str, string2: &str) -> i32 { str32cmp(string1, string2) }
pub fn Melder_coll(string1: &str, string2: &str) -> i32 { str32cmp(string1, string2) }
pub fn Melder_equ(string1: &str, string2: &str) -> bool { string1 == string2 }
pub fn str32cmp_caseInsensitive(string1: &str, string2: &str) -> i32 {
    compara(letras(string1).map(Melder_toLowerCase), letras(string2).map(Melder_toLowerCase))
}
pub fn Melder_cmp_caseInsensitive(string1: &str, string2: &str) -> i32 { str32cmp_caseInsensitive(string1, string2) }
pub fn Melder_equ_caseInsensitive(string1: &str, string2: &str) -> bool { str32cmp_caseInsensitive(string1, string2) == 0 }
pub fn str32cmp_optionallyCaseSensitive(string1: &str, string2: &str, caseSensitive: bool) -> i32 {
    if caseSensitive { str32cmp(string1, string2) } else { str32cmp_caseInsensitive(string1, string2) }
}
pub fn str32ncmp(string1: &str, string2: &str, n: i64) -> i32 {
    let n = n.max(0) as usize;
    compara(letras(string1).take(n), letras(string2).take(n))
}
pub fn Melder_ncmp(string1: &str, string2: &str, n: i64) -> i32 { str32ncmp(string1, string2, n) }
pub fn str32ncmp_caseInsensitive(string1: &str, string2: &str, n: i64) -> i32 {
    let n = n.max(0) as usize;
    compara(letras(string1).take(n).map(Melder_toLowerCase), letras(string2).take(n).map(Melder_toLowerCase))
}
pub fn Melder_ncmp_caseInsensitive(string1: &str, string2: &str, n: i64) -> i32 { str32ncmp_caseInsensitive(string1, string2, n) }
pub fn str32ncmp_optionallyCaseSensitive(string1: &str, string2: &str, n: i64, caseSensitive: bool) -> i32 {
    if caseSensitive { str32ncmp(string1, string2, n) } else { str32ncmp_caseInsensitive(string1, string2, n) }
}
pub fn Melder_equ_firstCharacterCaseInsensitive(string1: &str, string2: &str) -> bool {
    let (mut a, mut b) = (letras(string1), letras(string2));
    match (a.next(), b.next()) {
        (None, None) => true,
        (Some(x), Some(y)) => Melder_toLowerCase(x) == Melder_toLowerCase(y) && a.eq(b),
        _ => false,
    }
}

/// `str32coll_numberAware`: los grupos de cifras se comparan por su valor; a igualdad, menos ceros delante primero.
pub fn str32coll_numberAware(string1: &str, string2: &str, caseAware: bool) -> i32 {
    let (s1, s2) = (a32(string1), a32(string2));
    let isZero = |kar: u32| Melder_isDecimalNumber(kar) && kar & 0xF == 0;
    let lee = |kar: u32| if caseAware { Melder_toLowerCase(kar) } else { kar };
    let ceros = |s: &[u32], p: usize| s[p..].iter().take_while(|&&k| isZero(k)).count();
    let cifras = |s: &[u32], p: usize| s[p..].iter().take_while(|&&k| Melder_isDecimalNumber(k)).count();
    let (mut p1, mut p2) = (0, 0);
    let (mut total1, mut total2) = (0, 0);
    loop {
        let (kar1, kar2) = (lee(s1[p1]), lee(s2[p2]));
        if kar1 == 0 {
            if kar2 != 0 { return -1 }
            break;
        }
        if kar2 == 0 { return 1 }
        let (isDigit1, isDigit2) = (Melder_isDecimalNumber(kar1), Melder_isDecimalNumber(kar2));
        if isDigit1 != isDigit2 { return if kar1 < kar2 { -1 } else { 1 } }
        if isDigit1 {
            let (z1, z2) = (ceros(&s1, p1), ceros(&s2, p2));
            total1 += z1;
            total2 += z2;
            p1 += z1;
            p2 += z2;
            let (digits1, digits2) = (cifras(&s1, p1), cifras(&s2, p2));
            if digits1 != digits2 { return if digits1 < digits2 { -1 } else { 1 } }
            match s1[p1..p1 + digits1].cmp(&s2[p2..p2 + digits1]) {
                Ordering::Equal => {}
                o => return signo(o),
            }
            p1 += digits1;
            p2 += digits1;
        } else {
            if kar1 != kar2 { return if kar1 < kar2 { -1 } else { 1 } }
            p1 += 1;
            p2 += 1;
        }
    }
    if total1 != total2 { return if total1 < total2 { -1 } else { 1 } }
    // Mismo número de ceros en total: decide el primer grupo que difiera.
    (p1, p2) = (0, 0);
    loop {
        let kar1 = lee(s1[p1]);
        if kar1 == 0 { return if caseAware { str32coll(string1, string2) } else { 0 } }
        if Melder_isDecimalNumber(kar1) {
            let (z1, z2) = (ceros(&s1, p1), ceros(&s2, p2));
            if z1 != z2 { return if z1 < z2 { -1 } else { 1 } }
            let digits = cifras(&s1, p1 + z1);
            p1 += z1 + digits;
            p2 += z1 + digits;
        } else {
            p1 += 1;
            p2 += 1;
        }
    }
}
pub fn Melder_coll_numberAware(string1: &str, string2: &str) -> i32 { str32coll_numberAware(string1, string2, false) }

fn busca(string: &str, find: &str, f: fn(u32) -> u32) -> Option<usize> {
    let (s, b): (Vec<u32>, Vec<u32>) = (letras(string).map(f).collect(), letras(find).map(f).collect());
    if b.is_empty() { return Some(0) }
    s.windows(b.len()).position(|v| v == b)
}
/// Posición (desde 0, en caracteres) de `find` dentro de `string`.
pub fn str32str(string: &str, find: &str) -> Option<usize> { busca(string, find, |k| k) }
pub fn str32str_caseInsensitive(string: &str, find: &str) -> Option<usize> { busca(string, find, Melder_toLowerCase) }
pub fn str32str_optionallyCaseSensitive(string: &str, find: &str, caseSensitive: bool) -> Option<usize> {
    if caseSensitive { str32str(string, find) } else { str32str_caseInsensitive(string, find) }
}
/// Como en C, buscar el carácter 0 da la posición del final.
pub fn str32chr(string: &str, kar: u32) -> Option<usize> { letras(string).chain([0]).position(|k| k == kar) }
pub fn str32chr_caseInsensitive(string: &str, kar: u32) -> Option<usize> {
    let kar = Melder_toLowerCase(kar);
    letras(string).chain([0]).position(|k| Melder_toLowerCase(k) == kar)
}
pub fn str32rchr(string: &str, kar: u32) -> Option<usize> { a32(string)[..].split_last().unwrap().1.iter().rposition(|&k| k == kar) }
pub fn str32rchr_caseInsensitive(string: &str, kar: u32) -> Option<usize> {
    let kar = Melder_toLowerCase(kar);
    a32(string)[..].split_last().unwrap().1.iter().rposition(|&k| Melder_toLowerCase(k) == kar)
}
/// Cuántos caracteres del principio de `string1` están en `string2`.
pub fn str32spn(string1: &str, string2: &str) -> i64 { string1.chars().take_while(|c| string2.contains(*c)).count() as i64 }
