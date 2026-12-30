// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Table_dataSets.cpp (David Weenink 1997-2020). Los datos están en datos/*.txt, sacados del original: una línea por fila.
use crate::comun::*;
use crate::tabla::*;
use praat_objetos::clases::Table;

const TIPO: [&str; 3] = ["m", "w", "c"];
const SEXO: [&str; 2] = ["m", "f"];
fn llena(columnas: &[&str], datos: &str, mut fila: impl FnMut(integer, &[&str]) -> Vec<String>) -> Table {
    let mut me = Table_createWithColumnNames(0, columnas);
    for (i, l) in datos.lines().enumerate() {
        Table_appendRow(&mut me);
        let v: Vec<&str> = l.split(' ').collect();
        for (c, s) in me.rows.at[i].cells.iter_mut().zip(fila(i as integer + 1, &v)) { c.string = Some(s) }
    }
    me
}
fn junta(fijas: &[&str], v: &[&str]) -> Vec<String> { fijas.iter().chain(v).map(|x| x.to_string()).collect() }
pub fn Table_create_petersonBarney1952() -> Table {
    let vowel = ["iy", "ih", "eh", "ae", "ah", "aa", "ao", "uh", "uw", "er"];
    let ipa = ["i", "\\ic", "\\ef", "\\ae", "\\vt", "\\as", "\\ct", "\\hs", "u", "\\er\\hr"];
    llena(&["Type", "Sex", "Speaker", "Vowel", "IPA", "F0", "F1", "F2", "F3"], include_str!("datos/peterson_barney.txt"), |i, v| {
        let (vocal, hablante) = (((i - 1) % 20) as usize / 2, (i - 1) / 20 + 1);
        let (t, s) = if hablante <= 33 { (0, 0) } else if hablante <= 61 { (1, 1) } else { (2, usize::from(matches!(hablante, 62 | 63 | 65..=68 | 73 | 76))) };
        junta(&[TIPO[t], SEXO[s], &hablante.to_string(), vowel[vocal], ipa[vocal]], &v[1..])
    })
}
pub fn Table_create_polsVanNierop1973() -> Table {
    let vowel = ["oe", "aa", "oo", "a", "eu", "ie", "uu", "ee", "u", "e", "o", "i"];
    let ipa = ["u", "a", "o", "\\as", "\\o/", "i", "y", "e", "\\yc", "\\ep", "\\ct", "\\ic"];
    llena(&["Sex", "Speaker", "Vowel", "IPA", "F1", "F2", "F3", "L1", "L2", "L3"], include_str!("datos/pols_van_nierop.txt"), |i, v| {
        let (vocal, hablante) = (((i - 1) % 12) as usize, (i - 1) / 12 + 1);
        junta(&[SEXO[usize::from(hablante > 50)], &hablante.to_string(), vowel[vocal], ipa[vocal]], v)
    })
}
pub fn Table_create_weenink1983() -> Table {
    let order = [1, 5, 3, 4, 7, 9, 8, 11, 6, 12, 2, 10];
    let vowel = ["oe", "aa", "oo", "a", "eu", "ie", "uu", "ee", "u", "e", "o", "i"];
    let ipa = ["u", "a", "o", "\\as", "\\o/", "i", "y", "e", "\\yc", "\\ep", "\\ct", "\\ic"];
    let datos: &str = include_str!("datos/weenink.txt");
    let filas: Vec<&str> = datos.lines().collect();
    llena(&["Type", "Sex", "Speaker", "Vowel", "IPA", "F0", "F1", "F2", "F3"], datos, |i, _| {
        let (hablante, vocal) = ((i - 1) / 12 + 1, ((i - 1) % 12) as usize);
        let v: Vec<&str> = filas[(hablante as usize - 1) * 12 + order[vocal] - 1].split(' ').collect();
        let t = if hablante <= 10 { 0 } else if hablante <= 20 { 1 } else { 2 };
        junta(&[TIPO[t], SEXO[usize::from(t == 1)], &hablante.to_string(), vowel[vocal], ipa[vocal]], &v)
    })
}
fn numeros(me: &mut Table, primera: integer, v: &[&[f64]]) {
    for (i, f) in v.iter().enumerate() { for (j, x) in f.iter().enumerate() { Table_setNumericValue(me, i as integer + 1, primera + j as integer, *x) } }
}
pub fn Table_create_keatingEsposito2006() -> Table {
    let mut me = Table_createWithColumnNames(10, &["Language", "Modal", "Breathy"]);
    for (i, s) in ["Chong", "Fuzhou", "Green Hmong", "White Hmong", "Mon", "SADV Zapotec", "SLQ Zapotec", "Tlacolula Zapotec", "Tamang", "!Xoo"].iter().enumerate() { Table_setStringValue(&mut me, i as integer + 1, 1, s) }
    numeros(&mut me, 2, &[&[-1.5, 5.0], &[2.0, 10.0], &[3.0, 12.0], &[2.0, 11.0], &[-1.5, 0.0], &[-6.0, -4.0], &[3.5, 14.0], &[3.0, 13.0], &[1.0, 1.0], &[1.0, 14.0]]);
    me
}
pub fn Table_create_ganong1980() -> Table {
    let mut me = Table_createWithColumnNames(6, &["VOT", "dash-tash", "dask-task"]);
    numeros(&mut me, 1, &[&[-17.5, 0.98, 0.92], &[-7.5, 0.95, 0.83], &[-2.5, 0.71, 0.33], &[2.5, 0.29, 0.10], &[7.5, 0.12, 0.02], &[17.5, 0.10, 0.02]]);
    me
}
pub fn Table_create_hillenbrandEtAl1995() -> Table {
    let columnas = "Type Sex Speaker Vowel IPA f0 dur F1 F2 F3 F1_10 F2_10 F3_10 F1_20 F2_20 F3_20 F1_30 F2_30 F3_30 F1_40 F2_40 F3_40 F1_50 F2_50 F3_50 F1_60 F2_60 F3_60 F1_70 F2_70 F3_70 F1_80 F2_80 F3_80 perc iy ih ei eh ae ah aw oa oo uw uh er";
    let vowels = ["ae", "ah", "aw", "eh", "ei", "er", "ih", "iy", "oa", "oo", "uh", "uw"];
    let ipa = ["æ", "ɑ", "ɔ", "ɛ", "e", "ɝ", "ɪ", "i", "o", "ʊ", "ʌ", "u"];
    llena(&columnas.split(' ').collect::<Vec<_>>(), include_str!("datos/hillenbrand.txt"), |_, v| {
        let nombre = v[0];
        let (tipo, sexo) = match &nombre[..1] { "m" => ("m", "m"), "w" => ("w", "f"), "b" => ("c", "m"), _ => ("c", "f") };
        let vocal = &nombre[3..5];
        let hablante = if &nombre[1..2] == "0" { &nombre[2..3] } else { &nombre[1..3] };
        let mut f = junta(&[tipo, sexo, hablante, vocal, vowels.iter().position(|x| *x == vocal).map_or("", |i| ipa[i])], &v[1..]);
        f[6] = praat_melder::ftoa::fixed(v[2].parse::<f64>().unwrap() / 1000.0, 3);
        f
    })
}
