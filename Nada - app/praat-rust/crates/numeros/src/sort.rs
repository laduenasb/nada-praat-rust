// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_sort.cpp (Paul Boersma) y dwsys/NUMsorting.h y .cpp (David Weenink).
use crate::cmath::*;
use crate::num::*;
use crate::numrandom::NUMrandomInteger;
use crate::std_sort::std_sort;
use crate::str32::*;
use praat_melder::{throw, R};
use std::cmp::Ordering;

pub fn shuffle_inout<T>(x: &mut [T]) {
    let n = x.len();
    for i in 1..n { x.swap(i - 1, NUMrandomInteger(i as i64, n as i64) as usize - 1) }
}
pub fn shuffle_VEC(x: &[f64]) -> VEC { let mut r = x.to_vec(); shuffle_inout(&mut r); r }
pub fn shuffle_INTVEC(x: &[i64]) -> INTVEC { let mut r = x.to_vec(); shuffle_inout(&mut r); r }
pub fn shuffle_STRVEC(x: &[String]) -> STRVEC { let mut r = x.to_vec(); shuffle_inout(&mut r); r }

fn menor(a: f64, b: f64) -> Ordering { a.partial_cmp(&b).unwrap_or(Ordering::Equal) }
pub fn sort_VEC_inout(x: &mut [f64]) { x.sort_by(|a, b| menor(*a, *b)) }
pub fn sort_e_VEC(x: &[f64]) -> R<VEC> {
    if !NUMdefined(x) { return throw("Vector contains one or more undefined elements. Cannot sort.") }
    let mut r = x.to_vec();
    sort_VEC_inout(&mut r);
    Ok(r)
}
pub fn sort_removeUndefined_VEC(vec: &[f64]) -> VEC {
    let mut r: VEC = vec.iter().copied().filter(|v| isdefined(*v)).collect();
    sort_VEC_inout(&mut r);
    r
}
pub fn sort_INTVEC(x: &[i64]) -> INTVEC { let mut r = x.to_vec(); r.sort(); r }
pub fn sortedSet_INTVEC(x: &[i64]) -> INTVEC { let mut r = sort_INTVEC(x); r.dedup(); r }
/// Praat ordena por código de carácter, igual que Rust ordena las cadenas UTF-8.
pub fn sort_STRVEC(x: &[String]) -> STRVEC { let mut r = x.to_vec(); r.sort(); r }
/// Los textos «iguales» pueden cambiar de sitio, como en Praat.
pub fn sort_numberAware_STRVEC(x: &[String]) -> STRVEC {
    let mut r = x.to_vec();
    std_sort(&mut r, |a, b| str32coll_numberAware(a, b, false) < 0);
    r
}
/// `a` tiene que estar ordenado.
pub fn NUMquantile(a: &[f64], factor: f64) -> f64 {
    let n = a.len();
    if n < 1 { return undefined }
    if n == 1 { return a[0] }
    let place = fma(factor, n as f64, 0.5);
    let left = (floor(place) as i64).clamp(1, n as i64 - 1) as usize;
    let slope = a[left] - a[left - 1];
    if slope == 0.0 { return a[left - 1] }
    fma(place - left as f64, slope, a[left - 1])
}

/// Ordena `a` y mueve `b` a la vez; no es estable, y se conservan los mismos tres casos que en Praat.
pub fn NUMsortTogether_por<A: Clone, B: Clone>(a: &mut [A], b: &mut [B], menor: impl Fn(&A, &A) -> bool) {
    let n = a.len();
    if n < 2 { return }
    if n == 2 {
        if menor(&a[1], &a[0]) { a.swap(0, 1); b.swap(0, 1) }
        return;
    }
    if n <= 12 {
        for i in 0..n - 1 {
            let imin = (i + 1..n).fold(i, |m, j| if menor(&a[j], &a[m]) { j } else { m });
            a.swap(imin, i);
            b.swap(imin, i);
        }
        return;
    }
    // Montículo de Knuth, con índices desde 1.
    let mut l = (n >> 1) + 1;
    let mut r = n;
    loop {
        let (k, kb);
        if l > 1 {
            l -= 1;
            k = a[l - 1].clone();
            kb = b[l - 1].clone();
        } else {
            k = a[r - 1].clone();
            kb = b[r - 1].clone();
            a[r - 1] = a[0].clone();
            b[r - 1] = b[0].clone();
            r -= 1;
            if r == 1 {
                a[0] = k;
                b[0] = kb;
                return;
            }
        }
        let mut i;
        let mut j = l;
        loop {
            i = j;
            j <<= 1;
            if j > r { break }
            if j < r && menor(&a[j - 1], &a[j]) { j += 1 }
            a[i - 1] = a[j - 1].clone();
            b[i - 1] = b[j - 1].clone();
        }
        loop {
            j = i;
            i = j >> 1;
            if j == l || !menor(&a[i - 1], &k) {
                a[j - 1] = k;
                b[j - 1] = kb;
                break;
            }
            a[j - 1] = a[i - 1].clone();
            b[j - 1] = b[i - 1].clone();
        }
    }
}
pub fn NUMsortTogether<A: PartialOrd + Clone, B: Clone>(a: &mut [A], b: &mut [B]) { NUMsortTogether_por(a, b, |x, y| x < y) }
pub fn NUMsortTogether_STRVEC<B: Clone>(a: &mut [String], b: &mut [B]) { NUMsortTogether(a, b) }
pub fn NUMreverseOrder<T>(vec: &mut [T]) { vec.reverse() }

fn indice(n: usize, orden: impl Fn(usize, usize) -> Ordering) -> INTVEC {
    let mut r: INTVEC = (1..=n as i64).collect();
    r.sort_by(|&a, &b| orden(a as usize - 1, b as usize - 1));
    r
}
/// Orden estable: los índices (desde 1) de los elementos de menor a mayor.
pub fn newINTVECindex(a: &[f64]) -> INTVEC { indice(a.len(), |i, j| menor(a[i], a[j])) }
pub fn newINTVECindex_INTVEC(a: &[i64]) -> INTVEC { indice(a.len(), |i, j| a[i].cmp(&a[j])) }
pub fn newINTVECindex_STRVEC(a: &[String]) -> INTVEC { indice(a.len(), |i, j| a[i].cmp(&a[j])) }
pub fn newINTVECindex_numberAware(a: &[String]) -> INTVEC { indice(a.len(), |i, j| str32coll_numberAware(&a[i], &a[j], false).cmp(&0)) }

/// Rangos de un vector ya ordenado; los empates comparten la media.
pub fn VECrankSorted(a: &mut [f64]) {
    let n = a.len();
    let mut j = 1;
    while j < n {
        let mut jt = j + 1;
        while jt <= n && a[jt - 1] == a[j - 1] { jt += 1 }
        let rank = (j + jt - 1) as f64 * 0.5;
        a[j - 1..jt - 1].fill(rank);
        j = jt;
    }
    if j == n { a[n - 1] = n as f64 }
}
pub fn MATrankColumns(m: &mut MAT, cb: i64, ce: i64) {
    for j in cb as usize..=ce as usize {
        let mut v = columna(m, j).vec();
        let mut index: Vec<usize> = (1..=m.nrow).collect();
        NUMsortTogether(&mut v, &mut index);
        VECrankSorted(&mut v);
        for (i, x) in index.iter().zip(&v) { m[(*i, j)] = *x }
    }
}
pub fn VECsort3_inplace(a: &mut [f64], iv1: &mut [i64], iv2: &mut [i64], descending: bool) {
    if a.len() == 1 { return }
    let mut index = newINTVECindex(a);
    if descending { index.reverse() }
    fn reordena<T: Copy>(x: &mut [T], index: &[i64]) {
        let c = x.to_vec();
        for (d, &i) in x.iter_mut().zip(index) { *d = c[i as usize - 1] }
    }
    reordena(a, &index);
    reordena(iv1, &index);
    reordena(iv2, &index);
}
/// Filas ordenadas por varias columnas; las empatadas quedan donde las deja std::sort.
pub fn sortRows_MAT(m: &MAT, columnNumbers: &[i64]) -> MAT {
    let mut rows: INTVEC = (1..=m.nrow as i64).collect();
    std_sort(&mut rows, |&i, &j| columnNumbers.iter().map(|&c| menor(m[(i as usize, c as usize)], m[(j as usize, c as usize)])).find(|o| o.is_ne()) == Some(Ordering::Less));
    let mut r = MAT::zero(m.nrow, m.ncol);
    for (i, &f) in rows.iter().enumerate() { r.row_mut(i + 1).copy_from_slice(m.row(f as usize)) }
    r
}
