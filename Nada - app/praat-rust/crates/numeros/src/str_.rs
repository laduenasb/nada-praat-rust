// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/STR.cpp y las funciones de relleno y recorte de melder/melder_ftoa.cpp (Paul Boersma).
//! Límites: las de longitud cuentan caracteres; las cadenas de Praat acaban en el primer carácter 0.
use crate::kar::*;
use crate::numrandom::*;
use crate::regular_exp::*;
use crate::str32::*;
use praat_melder::{throw, R};

const hexSecret: u64 = 5847171831059823557;

pub fn flatten_STR(value: &[String], separator: &str) -> String { value.join(separator) }
pub fn horizontal_STR(value: &[String]) -> String { flatten_STR(value, " ") }
pub fn vertical_STR(value: &[String]) -> String { flatten_STR(value, "\n") }

/// Con clave, reinicia el generador antes y después, como Praat.
fn con_clave(key: u64, f: impl FnOnce() -> R<Vec<u8>>) -> R<Vec<u8>> {
    if key == 0 { return f() }
    NUMrandom_initializeWithSeedUnsafelyButPredictably(key ^ hexSecret);
    let r = f()?;
    NUMrandom_initializeSafelyAndUnpredictably();
    Ok(r)
}
/// Melder_32to8 de Praat para Windows: cada salto de línea sale como CR LF.
fn a_utf8(s: &str) -> Vec<u8> { s.chars().take_while(|&c| c != '\0').collect::<String>().replace('\n', "\r\n").into_bytes() }
pub fn hex_STR(string: &str, key: u64) -> String {
    let datos = con_clave(key, || {
        Ok(a_utf8(string).iter().map(|&b| if key == 0 { b } else { ((b as i64 + NUMrandomInteger(0, 255)) % 256) as u8 }).collect())
    });
    datos.unwrap_or_default().iter().map(|b| format!("{b:02X}")).collect()
}
pub fn unhex_STR(string: &str, key: u64) -> R<String> {
    let octetos = a_utf8(string);
    let mut datos = con_clave(key, || {
        let mut r = Vec::new();
        let mut codigos = octetos.iter().copied().filter(|&b| !Melder_isHorizontalOrVerticalSpace(b as u32));
        while let Some(code1) = codigos.next() {
            let Some(code2) = codigos.next() else { return throw("(unhex$:) incomplete hexadecimal string.") };
            let cifra = |k: u8| b"0123456789ABCDEF".iter().position(|&x| x == k);
            let (Some(a), Some(b)) = (cifra(code1), cifra(code2)) else { return throw(format!("(unhex$:) not a hexadecimal string: {string}")) };
            let value = (a * 16 + b) as i64;
            r.push(if key == 0 { value } else { (value + 256 - NUMrandomInteger(0, 255)) % 256 } as u8);
        }
        Ok(r)
    })?;
    // Un octeto 0 acaba la cadena.
    datos.truncate(datos.iter().position(|&b| b == 0).unwrap_or(datos.len()));
    let Ok(s) = String::from_utf8(datos) else {
        return throw("Text is not valid UTF-8; please try a different text input encoding.");
    };
    Ok(s.replace("\r\n", "\n").replace(['\r', '\u{85}', '\u{C}', '\u{2028}', '\u{2029}'], "\n"))
}

fn letras(s: &str) -> impl Iterator<Item = char> + Clone + '_ { s.chars().take_while(|&c| c != '\0') }
pub fn left_STR(string: &str, newLength: i64) -> String { letras(string).take(newLength.max(0) as usize).collect() }
pub fn right_STR(string: &str, newLength: i64) -> String {
    let length = Melder_length(string);
    letras(string).skip((length - newLength.clamp(0, length)) as usize).collect()
}
pub fn mid_STR(string: &str, startingPosition_1: i64, numberOfCharacters: i64) -> String {
    let end = startingPosition_1.wrapping_add(numberOfCharacters).wrapping_sub(1).min(Melder_length(string));
    let start = startingPosition_1.max(1);
    if end < start { return String::new() }
    letras(string).skip(start as usize - 1).take((end - start + 1) as usize).collect()
}
fn por_letra(string: &str, mut f: impl FnMut(u32, &mut Vec<u32>)) -> String {
    let mut r = Vec::new();
    for c in letras(string) { f(c as u32, &mut r) }
    de32(&r)
}
pub fn lowerCase_STR(string: &str) -> String { por_letra(string, |k, r| r.push(Melder_toLowerCase(k))) }
pub fn upperCase_STR(string: &str) -> String { por_letra(string, |k, r| r.push(Melder_toUpperCase(k))) }
const GUION: u32 = '_' as u32;
pub fn lowerCamelCase_STR(string: &str) -> String {
    let (mut upper, mut lower) = (false, true);
    por_letra(string, |k, r| {
        if upper {
            r.push(Melder_toUpperCase(k));
            upper = false;
        } else if lower {
            r.push(Melder_toLowerCase(k));
            lower = false;
        } else if k == GUION {
            upper = true;
        } else {
            r.push(k);
        }
    })
}
pub fn upperCamelCase_STR(string: &str) -> String {
    let mut upper = true;
    por_letra(string, |k, r| {
        if upper {
            r.push(Melder_toUpperCase(k));
            upper = false;
        } else if k == GUION {
            upper = true;
        } else {
            r.push(k);
        }
    })
}
pub fn lowerSnakeCase_STR(string: &str) -> String {
    let mut lower = true;
    por_letra(string, |k, r| {
        if lower {
            r.push(Melder_toLowerCase(k));
            lower = false;
        } else if Melder_isUpperCaseLetter(k) {
            r.extend([GUION, Melder_toLowerCase(k)]);
            lower = true;
        } else {
            r.push(k);
        }
    })
}
pub fn upperSnakeCase_STR(string: &str) -> String {
    let mut upper = true;
    por_letra(&lowerSnakeCase_STR(string), |k, r| {
        if upper {
            r.push(Melder_toUpperCase(k));
            upper = false;
        } else {
            upper = k == GUION;
            r.push(k);
        }
    })
}

fn relleno(tooShort: i64, pad: &str, principio: impl FnOnce(i64) -> i64) -> R<String> {
    let padLength = Melder_length(pad);
    if padLength <= 0 { return throw("Empty pad string.") }
    Ok(letras(pad).cycle().skip(principio(padLength) as usize).take(tooShort as usize).collect())
}
fn exige_ancho(width: i64) -> R<()> {
    if width < 0 { throw(format!("Can never truncate a string down to {width} characters.")) } else { Ok(()) }
}
pub fn padLeft_STR(string: &str, width: i64, pad: &str) -> R<String> {
    let tooShort = width - Melder_length(string);
    Ok(if tooShort <= 0 { string.into() } else { relleno(tooShort, pad, |_| 0)? + string })
}
pub fn padRight_STR(string: &str, width: i64, pad: &str) -> R<String> {
    let tooShort = width - Melder_length(string);
    if tooShort <= 0 { return Ok(string.into()) }
    Ok(string.to_string() + &relleno(tooShort, pad, |n| n - 1 - (tooShort - 1) % n)?)
}
pub fn truncateLeft_STR(string: &str, width: i64) -> R<String> { exige_ancho(width)?; Ok(right_STR(string, width)) }
pub fn truncateRight_STR(string: &str, width: i64) -> R<String> { exige_ancho(width)?; Ok(left_STR(string, width)) }
pub fn padOrTruncateLeft_STR(string: &str, width: i64, pad: &str) -> R<String> { padLeft_STR(&truncateLeft_STR(string, width)?, width, pad) }
pub fn padOrTruncateRight_STR(string: &str, width: i64, pad: &str) -> R<String> { padRight_STR(&truncateRight_STR(string, width)?, width, pad) }
pub fn quote_doubleSTR(string: &str) -> String { format!("\"{}\"", string.replace('"', "\"\"")) }

pub fn replace_STR(string: &str, search: &str, replace: &str, maximumNumberOfReplaces: i64) -> String {
    if search.is_empty() { return if string.is_empty() { replace.into() } else { string.into() } }
    if maximumNumberOfReplaces <= 0 { string.replace(search, replace) } else { string.replacen(search, replace, maximumNumberOfReplaces as usize) }
}
/// Cuántas sustituciones hace replace_STR.
pub fn replace_STR_cuantas(string: &str, search: &str, maximumNumberOfReplaces: i64) -> i64 {
    if search.is_empty() { return string.is_empty() as i64 }
    let n = string.matches(search).count() as i64;
    if maximumNumberOfReplaces <= 0 { n } else { n.min(maximumNumberOfReplaces) }
}
/// replace_regex_STR con la expresión ya compilada.
pub fn replace_regex_STR_compilada(string: &str, re: &mut regexp, replaceRE: &str, maximumNumberOfReplaces: i64) -> String {
    replace_regex_STR_cuenta(string, re, replaceRE, maximumNumberOfReplaces).0
}
/// Con el número de coincidencias.
pub fn replace_regex_STR_cuenta(string: &str, re: &mut regexp, replaceRE: &str, maximumNumberOfReplaces: i64) -> (String, i64) {
    let texto = a32(string);
    let reemplazo = a32(replaceRE);
    let string_length = texto.len() - 1;
    let max = if string_length == 0 { 1 } else { maximumNumberOfReplaces };
    let mut i = if max > 0 { 0 } else { -(string_length as i64) };
    let mut bufferLength = (2 * string_length).max(100);
    let mut buf: Vec<u32> = Vec::new();
    let mut gap_copied = false;
    let mut cuantas = 0;
    let mut prev_char = 0;
    let (mut pos, mut posp) = (0, 0);
    while ExecRE_32(re, &texto, pos, None, false, prev_char, 0, None, None) {
        if i >= max { break }
        i += 1;
        pos = re.startp[0].unwrap();
        if pos > posp && !gap_copied {
            if buf.len() + pos - posp > bufferLength { bufferLength *= 2 }
            buf.extend_from_slice(&texto[posp..pos]);
        }
        gap_copied = true;
        cuantas += 1;
        let antes = buf.len();
        if !SubstituteRE_32(re, &texto, &reemplazo, &mut buf, (bufferLength + 1).saturating_sub(antes)) {
            // No cabe: Praat dobla la memoria y repite la búsqueda desde aquí, sin ver lo anterior; tal cual.
            buf.truncate(antes);
            bufferLength *= 2;
            i -= 1;
            cuantas -= 1;
            continue;
        }
        posp = pos;
        pos = re.endp[0].unwrap();
        if pos != posp { prev_char = texto[pos - 1] }
        gap_copied = false;
        posp = pos;
        if pos == string_length { break }
    }
    buf.extend_from_slice(&texto[pos..string_length]);
    (de32(&buf), cuantas)
}
/// El error es el texto de CompileRE.
pub fn replace_regex_STR(string: &str, search: &str, replace: &str, maximumNumberOfReplaces: i64) -> Result<String, String> {
    Ok(replace_regex_STR_compilada(string, &mut CompileRE(search, 0)?, replace, maximumNumberOfReplaces))
}
