// SPDX-License-Identifier: GPL-3.0-or-later AND MIT
//! external/whispercpp/quants.c (ramas genéricas: Praat se compila con GGML_CPU_GENERIC) y ggml-quants.cpp: los números comprimidos en bloques
//! (MIT, The ggml authors). Las partes de cada bloque van en el orden de ggml-common.h.
use super::nucleos::*;
use super::Tipo;
use crate::con_avx;
use praat_melder::{throw, R};

fn u16s(x: &[u8]) -> &[u16] { debug_assert!(x.as_ptr() as usize % 2 == 0); unsafe { std::slice::from_raw_parts(x.as_ptr() as *const u16, x.len() / 2) } }
fn f32s(x: &[u8]) -> &[f32] { debug_assert!(x.as_ptr() as usize % 4 == 0); unsafe { std::slice::from_raw_parts(x.as_ptr() as *const f32, x.len() / 4) } }
#[inline(always)] fn h(x: &[u8], i: usize) -> f32 { f16_a_f32(u16::from_le_bytes([x[i], x[i + 1]])) }
#[inline(always)] fn u32_de(x: &[u8], i: usize) -> u32 { u32::from_le_bytes([x[i], x[i + 1], x[i + 2], x[i + 3]]) }

type Dot = fn(usize, &[u8], &[u8]) -> f32;
/// type_traits_cpu: vec_dot_type y vec_dot
pub fn producto_de(t: Tipo) -> R<(Tipo, Dot)> {
    use Tipo::*;
    Ok(match t {
        F32 => (F32, |_, x, y| dot_f32(f32s(x), f32s(y))), F16 => (F16, |_, x, y| dot_f16(u16s(x), u16s(y))),
        Q4_0 => (Q8_0, |_, x, y| dot_q4_0(x, y)), Q4_1 => (Q8_1, |_, x, y| dot_q4_1(x, y)), Q5_0 => (Q8_0, |_, x, y| dot_q5_0(x, y)), Q5_1 => (Q8_1, |_, x, y| dot_q5_1(x, y)), Q8_0 => (Q8_0, |_, x, y| dot_q8_0(x, y)),
        Q2_K => (Q8_K, |_, x, y| dot_q2_k(x, y)), Q3_K => (Q8_K, |_, x, y| dot_q3_k(x, y)), Q4_K => (Q8_K, |_, x, y| dot_q4_k(x, y)), Q5_K => (Q8_K, |_, x, y| dot_q5_k(x, y)), Q6_K => (Q8_K, |_, x, y| dot_q6_k(x, y)),
        Q8_1 | Q8_K | I32 => return throw("ggml: no vec_dot"),
    })
}
/// from_float de vec_dot_type
pub fn cuantiza(t: Tipo, x: &[f32], y: &mut [u8]) {
    match t {
        Tipo::F16 => { let mut v = vec![0; x.len()]; f32_a_f16_fila(x, &mut v); for (y, v) in y.chunks_exact_mut(2).zip(v) { y.copy_from_slice(&v.to_le_bytes()) } }
        Tipo::Q8_0 => q8_0(x, y), Tipo::Q8_1 => q8_1(x, y), Tipo::Q8_K => q8_k(x, y),
        _ => unreachable!(),
    }
}
#[inline(always)] fn escala_de(x: &[f32]) -> (f32, f32) { let mut m = 0f32; for x in x { let a = x.abs(); m = if m > a { m } else { a } } let d = m / 127.0; (d, if d != 0.0 { 1.0 / d } else { 0.0 }) }
con_avx! {
    fn q8_0(x: &[f32], y: &mut [u8]) {
        for (x, y) in x.chunks_exact(32).zip(y.chunks_exact_mut(34)) {
            let (d, id) = escala_de(x); y[..2].copy_from_slice(&f32_a_f16(d).to_le_bytes());
            for j in 0..32 { y[2 + j] = (x[j] * id).round() as i8 as u8 }
        }
    }
    fn q8_1(x: &[f32], y: &mut [u8]) {
        for (x, y) in x.chunks_exact(32).zip(y.chunks_exact_mut(36)) {
            let (d, id) = escala_de(x); y[..2].copy_from_slice(&f32_a_f16(d).to_le_bytes());
            let mut s = 0; for j in 0..32 { let q = (x[j] * id).round() as i8; y[4 + j] = q as u8; s += q as i32 }
            y[2..4].copy_from_slice(&f32_a_f16(s as f32 * d).to_le_bytes());
        }
    }
    fn q8_k(x: &[f32], y: &mut [u8]) {
        for (x, y) in x.chunks_exact(256).zip(y.chunks_exact_mut(292)) {
            let (mut max, mut amax) = (0f32, 0f32); for &x in x { if x.abs() > amax { amax = x.abs(); max = x } }
            if amax == 0.0 { y.fill(0); continue }
            let i = -127.0 / max;
            for j in 0..256 { y[4 + j] = proximo(i * x[j]).min(127) as i8 as u8 }
            for j in 0..16 { let s: i32 = y[4 + 16 * j..20 + 16 * j].iter().map(|q| *q as i8 as i32).sum(); y[260 + 2 * j..262 + 2 * j].copy_from_slice(&(s as i16).to_le_bytes()) }
            y[..4].copy_from_slice(&(1.0 / i).to_le_bytes());
        }
    }
    fn dot_q4_0(x: &[u8], y: &[u8]) -> f32 {
        let mut r = 0f32;
        for (x, y) in x.chunks_exact(18).zip(y.chunks_exact(34)) {
            let (mut s, q, v) = (0i32, &x[2..18], &y[2..34]);
            for j in 0..16 { s += ((q[j] & 15) as i32 - 8) * v[j] as i8 as i32 + ((q[j] >> 4) as i32 - 8) * v[j + 16] as i8 as i32 }
            r = (s as f32 * h(x, 0)).mul_add(h(y, 0), r);
        }
        r
    }
    fn dot_q4_1(x: &[u8], y: &[u8]) -> f32 {
        let mut r = 0f32;
        for (x, y) in x.chunks_exact(20).zip(y.chunks_exact(36)) {
            let (mut s, q, v) = (0i32, &x[4..20], &y[4..36]);
            for j in 0..16 { s += (q[j] & 15) as i32 * v[j] as i8 as i32 + (q[j] >> 4) as i32 * v[j + 16] as i8 as i32 }
            r += (h(x, 0) * h(y, 0)).mul_add(s as f32, h(x, 2) * h(y, 2));
        }
        r
    }
    fn dot_q5_0(x: &[u8], y: &[u8]) -> f32 {
        let mut r = 0f32;
        for (x, y) in x.chunks_exact(22).zip(y.chunks_exact(34)) {
            let (mut s, qh, q, v) = (0i32, u32_de(x, 2), &x[6..22], &y[2..34]);
            for j in 0..16 {
                let (a, b) = ((qh >> j) << 4 & 16, qh >> (j + 12) & 16);
                s += (((q[j] & 15) as u32 | a) as i32 - 16) * v[j] as i8 as i32 + (((q[j] >> 4) as u32 | b) as i32 - 16) * v[j + 16] as i8 as i32
            }
            r = (h(x, 0) * h(y, 0)).mul_add(s as f32, r);
        }
        r
    }
    fn dot_q5_1(x: &[u8], y: &[u8]) -> f32 {
        let mut r = 0f32;
        for (x, y) in x.chunks_exact(24).zip(y.chunks_exact(36)) {
            let (mut s, qh, q, v) = (0i32, u32_de(x, 4), &x[8..24], &y[4..36]);
            for j in 0..16 {
                let (a, b) = ((qh >> j) << 4 & 16, qh >> (j + 12) & 16);
                s += ((q[j] & 15) as u32 | a) as i32 * v[j] as i8 as i32 + ((q[j] >> 4) as u32 | b) as i32 * v[j + 16] as i8 as i32
            }
            r += (h(x, 0) * h(y, 0)).mul_add(s as f32, h(x, 2) * h(y, 2));
        }
        r
    }
    fn dot_q8_0(x: &[u8], y: &[u8]) -> f32 {
        let mut r = 0f32;
        for (x, y) in x.chunks_exact(34).zip(y.chunks_exact(34)) {
            let mut s = 0i32; for j in 2..34 { s += x[j] as i8 as i32 * y[j] as i8 as i32 }
            r = (s as f32).mul_add(h(x, 0) * h(y, 0), r);
        }
        r
    }
    fn dot_q2_k(x: &[u8], y: &[u8]) -> f32 {
        let mut r = 0f32;
        for (x, y) in x.chunks_exact(84).zip(y.chunks_exact(292)) {
            let mut summs = 0; for j in 0..16 { summs += bsum(y, j) * (x[j] >> 4) as i32 }
            let (yd, mut s) = (f32::from_bits(u32_de(y, 0)), 0i32);
            let (dall, dmin) = (yd * h(x, 80), yd * h(x, 82));
            for k in 0..16 { let (q, v, d) = (&x[16 + 32 * (k / 8) + 16 * (k % 2)..], &y[4 + 16 * k..20 + 16 * k], 2 * (k / 2 % 4)); let mut l = 0; for i in 0..16 { l += v[i] as i8 as i32 * (q[i] >> d & 3) as i32 } s += (x[k] & 15) as i32 * l }
            r += dall.mul_add(s as f32, -(dmin * summs as f32));
        }
        r
    }
    fn dot_q3_k(x: &[u8], y: &[u8]) -> f32 {
        let mut sums = [0f32; 8];
        for (x, y) in x.chunks_exact(110).zip(y.chunks_exact(292)) {
            let mut a = [0i8; 256]; abre_q3(x, &mut a); let e = escalas_q3(x);
            acumula(&mut sums, &a, y, h(x, 108), |j| e[j]);
        }
        sums.iter().fold(0.0, |r, s| r + s)
    }
    fn dot_q4_k(x: &[u8], y: &[u8]) -> f32 {
        let (mut sums, mut r) = ([0f32; 8], 0f32);
        for (x, y) in x.chunks_exact(144).zip(y.chunks_exact(292)) {
            let (mut a, q) = ([0i8; 256], &x[16..144]);
            for j in 0..4 { for l in 0..32 { a[64 * j + l] = (q[32 * j + l] & 15) as i8; a[64 * j + 32 + l] = (q[32 * j + l] >> 4) as i8 } }
            r = resto_k(&mut sums, &a, x, y, r);
        }
        sums.iter().fold(r, |r, s| r + s)
    }
    fn dot_q5_k(x: &[u8], y: &[u8]) -> f32 {
        let (mut sums, mut r) = ([0f32; 8], 0f32);
        for (x, y) in x.chunks_exact(176).zip(y.chunks_exact(292)) {
            let mut a = [0i8; 256]; abre_q5(x, &mut a);
            r = resto_k(&mut sums, &a, x, y, r);
        }
        sums.iter().fold(r, |r, s| r + s)
    }
    fn dot_q6_k(x: &[u8], y: &[u8]) -> f32 {
        let mut sums = [0f32; 8];
        for (x, y) in x.chunks_exact(210).zip(y.chunks_exact(292)) {
            let mut a = [0i8; 256]; abre_q6(x, &mut a);
            acumula(&mut sums, &a, y, h(x, 208), |j| x[192 + j] as i8 as i32);
        }
        sums.iter().fold(0.0, |r, s| r + s)
    }
}
#[inline(always)] fn bsum(y: &[u8], j: usize) -> i32 { i16::from_le_bytes([y[260 + 2 * j], y[261 + 2 * j]]) as i32 }
/// nearest_int
#[inline(always)] fn proximo(x: f32) -> i32 { ((x + 12582912.0).to_bits() & 0x7FFFFF) as i32 - 0x400000 }
/// get_scale_min_k4
#[inline(always)] fn escala_min(j: usize, q: &[u8]) -> (u8, u8) { if j < 4 { (q[j] & 63, q[j + 4] & 63) } else { (q[j + 4] & 15 | (q[j - 4] >> 6) << 4, q[j + 4] >> 4 | (q[j] >> 6) << 4) } }
/// La suma de cada 16 números por su escala, en ocho columnas.
#[inline(always)]
fn acumula(sums: &mut [f32; 8], a: &[i8; 256], y: &[u8], xd: f32, e: impl Fn(usize) -> i32) {
    let (mut t, q) = ([0i32; 8], &y[4..260]);
    for j in 0..16 { let e = e(j); for m in 0..2 { for l in 0..8 { let i = 16 * j + 8 * m + l; t[l] += e * (q[i] as i8 as i32 * a[i] as i32) } } }
    let d = xd * f32::from_bits(u32_de(y, 0));
    for l in 0..8 { sums[l] = d.mul_add(t[l] as f32, sums[l]) }
}
/// Lo común de q4_K y q5_K: d, dmin y scales van al principio.
#[inline(always)]
fn resto_k(sums: &mut [f32; 8], a: &[i8; 256], x: &[u8], y: &[u8], r: f32) -> f32 {
    let em: [(u8, u8); 8] = std::array::from_fn(|j| escala_min(j, &x[4..16]));
    let mut s = 0; for j in 0..16 { s += bsum(y, j) * em[j / 2].1 as i32 }
    acumula(sums, a, y, h(x, 0), |j| em[j / 2].0 as i32);
    let dmin = h(x, 2) * f32::from_bits(u32_de(y, 0));
    (-dmin).mul_add(s as f32, r)
}
#[inline(always)]
fn abre_q3(x: &[u8], a: &mut [i8; 256]) { for i in 0..256 { let (b, l) = (i / 32, i % 32); a[i] = (x[32 + 32 * (b / 4) + l] >> (2 * (b % 4)) & 3) as i8 - if x[l] >> b & 1 != 0 { 0 } else { 4 } } }
#[inline(always)]
fn escalas_q3(x: &[u8]) -> [i32; 16] { let s = &x[96..108]; std::array::from_fn(|j| (if j < 8 { s[j] & 15 } else { s[j - 8] >> 4 } | (s[8 + j % 4] >> (2 * (j / 4)) & 3) << 4) as i32 - 32) }
#[inline(always)]
fn abre_q5(x: &[u8], a: &mut [i8; 256]) { let (qh, q) = (&x[16..48], &x[48..176]); for i in 0..256 { let (b, l) = (i / 32, i % 32); let v = q[32 * (b / 2) + l]; a[i] = (if b % 2 == 0 { v & 15 } else { v >> 4 } + if qh[l] >> b & 1 != 0 { 16 } else { 0 }) as i8 } }
#[inline(always)]
fn abre_q6(x: &[u8], a: &mut [i8; 256]) { for j in 0..2 { let (q, qh) = (&x[64 * j..], &x[128 + 32 * j..]); for l in 0..32 { for m in 0..4 { let v = q[32 * (m % 2) + l]; a[128 * j + 32 * m + l] = (if m < 2 { v & 15 } else { v >> 4 } | (qh[l] >> (2 * m) & 3) << 4) as i8 - 32 } } } }

/// to_float: ggml_fp16_to_fp32_row y dequantize_row_*
pub fn a_f32(t: Tipo, x: &[u8], y: &mut [f32]) -> R<()> {
    use Tipo::*;
    match t {
        F32 => y.copy_from_slice(f32s(x)), F16 => f16_a_f32_fila(u16s(x), y),
        Q4_0 | Q4_1 | Q5_0 | Q5_1 => for (x, y) in x.chunks_exact(t.octetos()).zip(y.chunks_exact_mut(32)) {
            let (d, uno) = (h(x, 0), matches!(t, Q4_1 | Q5_1)); let m = if uno { h(x, 2) } else { 0.0 }; let cinco = matches!(t, Q5_0 | Q5_1);
            let i = if uno { 4 } else { 2 }; let (qh, q) = if cinco { (u32_de(x, i), &x[i + 4..]) } else { (0, &x[i..]) };
            for j in 0..32 { let v = (if j < 16 { q[j] & 15 } else { q[j - 16] >> 4 }) as i32 | ((qh >> j & 1) << 4) as i32; y[j] = if uno { (v as f32).mul_add(d, m) } else { (v - if cinco { 16 } else { 8 }) as f32 * d } }
        },
        Q8_0 => for (x, y) in x.chunks_exact(34).zip(y.chunks_exact_mut(32)) { let d = h(x, 0); for j in 0..32 { y[j] = x[2 + j] as i8 as f32 * d } },
        Q2_K => for (x, y) in x.chunks_exact(84).zip(y.chunks_exact_mut(256)) {
            let (d, m) = (h(x, 80), h(x, 82));
            for k in 0..16 { let (dl, ml) = (d * (x[k] & 15) as f32, m * (x[k] >> 4) as f32); for l in 0..16 { y[16 * k + l] = dl.mul_add((x[16 + 32 * (k / 8) + 16 * (k % 2) + l] >> (2 * (k / 2 % 4)) & 3) as f32, -ml) } }
        },
        Q3_K => for (x, y) in x.chunks_exact(110).zip(y.chunks_exact_mut(256)) { let mut a = [0; 256]; abre_q3(x, &mut a); let (d, e) = (h(x, 108), escalas_q3(x)); for i in 0..256 { y[i] = d * e[i / 16] as f32 * a[i] as f32 } },
        Q4_K | Q5_K => for (x, y) in x.chunks_exact(t.octetos()).zip(y.chunks_exact_mut(256)) {
            let mut a = [0; 256];
            if t == Q5_K { abre_q5(x, &mut a) } else { for i in 0..256 { let v = x[16 + 32 * (i / 64) + i % 32]; a[i] = (if i / 32 % 2 == 0 { v & 15 } else { v >> 4 }) as i8 } }
            let (d, m) = (h(x, 0), h(x, 2));
            for i in 0..256 { let (s, n) = escala_min(i / 32, &x[4..16]); y[i] = (d * s as f32).mul_add(a[i] as f32, -(m * n as f32)) }
        },
        Q6_K => for (x, y) in x.chunks_exact(210).zip(y.chunks_exact_mut(256)) { let mut a = [0; 256]; abre_q6(x, &mut a); let d = h(x, 208); for i in 0..256 { y[i] = d * x[192 + i / 16] as i8 as f32 * a[i] as f32 } },
        Q8_1 | Q8_K | I32 => return throw("ggml: no to_float"),
    }
    Ok(())
}
