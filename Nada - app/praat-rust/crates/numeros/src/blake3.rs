// SPDX-License-Identifier: GPL-3.0-or-later
//! external/blake3 (Jack O'Connor, Samuel Neves, Jean-Philippe Aumasson, Zooko Wilcox-O'Hearn): versión portátil, 256 bits.
const IV: [u32; 8] = [0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19];
const MSG_PERMUTATION: [usize; 16] = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];
const CHUNK_START: u32 = 1;
const CHUNK_END: u32 = 2;
const PARENT: u32 = 4;
const ROOT: u32 = 8;

fn compress(cv: &[u32; 8], m: &[u32; 16], counter: u64, len: u32, flags: u32) -> [u32; 8] {
    let mut v = [0u32; 16];
    v[..8].copy_from_slice(cv);
    v[8..12].copy_from_slice(&IV[..4]);
    v[12..].copy_from_slice(&[counter as u32, (counter >> 32) as u32, len, flags]);
    let mut m = *m;
    let mut g = |a: usize, b: usize, c: usize, d: usize, x: u32, y: u32| {
        v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
        v[d] = (v[d] ^ v[a]).rotate_right(16);
        v[c] = v[c].wrapping_add(v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(12);
        v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
        v[d] = (v[d] ^ v[a]).rotate_right(8);
        v[c] = v[c].wrapping_add(v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(7);
    };
    for _ in 0..7 {
        for i in 0..4 { g(i, i + 4, i + 8, i + 12, m[2 * i], m[2 * i + 1]) }
        for i in 0..4 { g(i, (i + 1) % 4 + 4, (i + 2) % 4 + 8, (i + 3) % 4 + 12, m[2 * i + 8], m[2 * i + 9]) }
        m = MSG_PERMUTATION.map(|i| m[i]);
    }
    std::array::from_fn(|i| v[i] ^ v[i + 8])
}
fn padres(a: &[u32; 8], b: &[u32; 8]) -> [u32; 16] {
    let mut m = [0; 16];
    m[..8].copy_from_slice(a);
    m[8..].copy_from_slice(b);
    m
}
fn arbol(datos: &[u8], counter: u64, raiz: u32) -> [u32; 8] {
    if datos.len() <= 1024 {
        let bloques = datos.len().div_ceil(64).max(1);
        let mut cv = IV;
        for i in 0..bloques {
            let trozo = &datos[i * 64..datos.len().min(i * 64 + 64)];
            let mut b = [0u8; 64];
            b[..trozo.len()].copy_from_slice(trozo);
            let m = std::array::from_fn(|j| u32::from_le_bytes(b[4 * j..4 * j + 4].try_into().unwrap()));
            let ultimo = i == bloques - 1;
            let flags = if i == 0 { CHUNK_START } else { 0 } | if ultimo { CHUNK_END | raiz } else { 0 };
            cv = compress(&cv, &m, counter, trozo.len() as u32, flags);
        }
        return cv;
    }
    // La mitad izquierda es la mayor potencia de 2 de trozos de 1024 que deja algo a la derecha.
    let izquierda = 1024 * ((datos.len() - 1) / 1024 + 1).next_power_of_two() / 2;
    let (a, b) = datos.split_at(izquierda);
    let m = padres(&arbol(a, counter, 0), &arbol(b, counter + izquierda as u64 / 1024, 0));
    compress(&IV, &m, 0, 64, PARENT | raiz)
}
pub fn blake3(datos: &[u8]) -> [u32; 8] { arbol(datos, 0, ROOT) }

/// melder/VEC.cpp: los 256 bits como ocho números de 32.
fn outputBlake3(octetos: Vec<u8>) -> Vec<f64> { blake3(&octetos).iter().map(|&x| x as f64).collect() }
pub fn blake3_VEC(vec: &[f64]) -> Vec<f64> { outputBlake3(vec.iter().flat_map(|x| x.to_bits().to_le_bytes()).collect()) }
pub fn blake3_VEC_MAT(mat: &praat_melder::tensor::Mat<f64>) -> Vec<f64> { blake3_VEC(&mat.cells) }
pub fn blake3_VEC_STR(str: &str) -> Vec<f64> { outputBlake3(str.chars().take_while(|&c| c != '\0').flat_map(|c| (c as u32).to_le_bytes()).collect()) }
