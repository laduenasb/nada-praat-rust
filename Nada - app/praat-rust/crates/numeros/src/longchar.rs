// SPDX-License-Identifier: GPL-3.0-or-later
//! kar/longchar.cpp: trígrafos con barra invertida ↔ Unicode (Paul Boersma).
use crate::kar::{kUCD_TOP_OF_LIST, LONGCHAR};
use crate::str32::{a32, de32};
use std::sync::OnceLock;

struct Tablas { donde: Vec<u16>, inverso: Vec<(u32, u8, u8)> }
fn tablas() -> &'static Tablas {
    static T: OnceLock<Tablas> = OnceLock::new();
    T.get_or_init(|| {
        let mut donde = vec![0u16; 95 * 95];
        let mut inverso: std::collections::BTreeMap<u32, (u8, u8)> = Default::default();
        // Si dos trígrafos dan el mismo carácter, gana el último, como en Longchar_init.
        for (i, l) in LONGCHAR.iter().enumerate() {
            donde[(l.0 as usize - 32) * 95 + l.1 as usize - 32] = i as u16;
            if l.7 <= kUCD_TOP_OF_LIST { inverso.insert(l.7, (l.0, l.1)); }
        }
        Tablas { donde, inverso: inverso.into_iter().map(|(u, (a, b))| (u, a, b)).collect() }
    })
}
/// Posición en la tabla; 0 (el espacio) si el trígrafo no existe.
pub fn Longchar_getInfo(kar1: u32, kar2: u32) -> usize {
    if !(32..=126).contains(&kar1) || !(32..=126).contains(&kar2) { return 0 }
    tablas().donde[(kar1 as usize - 32) * 95 + kar2 as usize - 32] as usize
}
/// `first` y `second` de `theUnicodeDatabase`.
pub fn trigrafo(kar: u32) -> Option<(u8, u8)> {
    let t = &tablas().inverso;
    t.binary_search_by_key(&kar, |x| x.0).ok().map(|i| (t[i].1, t[i].2))
}
pub fn Longchar_getInfoFromNative(kar: u32) -> usize {
    let (a, b) = trigrafo(kar).unwrap_or((0, 0));
    Longchar_getInfo(a as u32, b as u32)
}
pub fn Longchar_nativize(generic: &str, educateQuotes: bool) -> String {
    let g = a32(generic);
    let mut native = Vec::with_capacity(g.len());
    let (mut nquote, mut p) = (0, 0);
    while g[p] != 0 {
        let kar = g[p];
        p += 1;
        if educateQuotes {
            let comilla = match kar {
                0x22 => { nquote += 1; if nquote & 1 == 1 { 0x201C } else { 0x201D } }
                0x60 => 0x2018,
                0x27 => 0x2019,
                _ => 0,
            };
            if comilla != 0 { native.push(comilla); continue }
        }
        if kar == 0x5C && (32..=126).contains(&g[p]) && (32..=126).contains(&g[p + 1]) {
            let location = Longchar_getInfo(g[p], g[p + 1]);
            if location == 0 {
                native.extend([kar, g[p], g[p + 1]]);
            } else {
                let u = LONGCHAR[location].7;
                native.push(if u != 0 { u } else { 0xBF });
            }
            p += 2;
        } else {
            native.push(kar);
        }
    }
    de32(&native)
}
pub fn Longchar_genericize(native: &str) -> String {
    let mut g = String::with_capacity(native.len());
    for c in native.chars() {
        match trigrafo(c as u32) {
            Some((a, b)) if c as u32 > 128 => g.extend(['\\', a as char, b as char]),
            _ => g.push(c),
        }
    }
    g
}
