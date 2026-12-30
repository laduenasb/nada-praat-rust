// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/NUMFourier.cpp (David Weenink), sobre FFTPACK (Paul N. Swarztrauber; versión en C de Monty).
use crate::generado::{generado, llama};
generado! { "gen.rs", }

#[derive(Clone, Debug)]
pub struct NUMFourierTable { pub n: i64, trigcache: Vec<f64>, splitcache: Vec<i64> }

pub fn NUMFourierTable_create(n: i64) -> NUMFourierTable {
    assert!(n >= 0);
    let mut t = NUMFourierTable { n, trigcache: vec![0.0; 3 * n as usize], splitcache: vec![0; 32] };
    // Con n = 0 Praat tampoco tiene nada que preparar, pero allí la descomposición en factores no acabaría.
    if n > 0 { unsafe { llama!(NUMrffti(n, t.trigcache.as_mut_ptr(), t.splitcache.as_mut_ptr())) } }
    t
}
fn transforma(t: &NUMFourierTable, data: &mut [f64], adelante: bool) {
    if t.n <= 1 { return }
    assert_eq!(t.n as usize, data.len());
    let n = t.n as usize;
    // Las tablas solo se leen; la primera parte de `trigcache` es espacio de trabajo.
    let mut trabajo = vec![0.0; n];
    let (wa, ifac) = (t.trigcache[n..].as_ptr() as *mut f64, t.splitcache.as_ptr() as *mut i64);
    unsafe {
        if adelante { llama!(drftf1(t.n, data.as_mut_ptr(), trabajo.as_mut_ptr(), wa, ifac)) }
        else { llama!(drftb1(t.n, data.as_mut_ptr(), trabajo.as_mut_ptr(), wa, ifac)) }
    }
}
/// Sin normalizar: re(0), re(1), im(1), re(2), im(2)… y, con n par, re(n/2).
pub fn NUMfft_forward(t: &NUMFourierTable, data: &mut [f64]) { transforma(t, data, true) }
pub fn NUMfft_backward(t: &NUMFourierTable, data: &mut [f64]) { transforma(t, data, false) }
/// re(0), re(n/2), re(1), im(1)…
pub fn NUMforwardRealFastFourierTransform(data: &mut [f64]) {
    NUMfft_forward(&NUMFourierTable_create(data.len() as i64), data);
    if data.len() > 1 { data[1..].rotate_right(1) }
}
pub fn NUMreverseRealFastFourierTransform(data: &mut [f64]) {
    if data.len() > 1 { data[1..].rotate_left(1) }
    NUMfft_backward(&NUMFourierTable_create(data.len() as i64), data);
}
pub fn NUMrealft(data: &mut [f64], isign: i64) {
    if isign == 1 { NUMforwardRealFastFourierTransform(data) } else { NUMreverseRealFastFourierTransform(data) }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn contra_la_definicion() {
        for n in [1usize, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 22, 30, 32, 35, 64, 97, 120, 128, 210, 1024] {
            let x: Vec<f64> = (0..n).map(|i| ((i * i * 7 + 3 * i) % 17) as f64 - 8.0).collect();
            let mut y = x.clone();
            NUMforwardRealFastFourierTransform(&mut y);
            for k in 0..=n / 2 {
                let (mut re, mut im) = (0.0, 0.0);
                for (i, v) in x.iter().enumerate() {
                    let f = -2.0 * std::f64::consts::PI * ((i * k) % n) as f64 / n as f64;
                    re += v * f.cos(); im += v * f.sin();
                }
                let (a, b) = if k == 0 { (y[0], 0.0) } else if 2 * k == n { (y[1], 0.0) } else {
                    // Con n impar, la última parte imaginaria queda en la posición 2.
                    if n % 2 == 1 { let mut z = y.clone(); z[1..].rotate_left(1); (z[2 * k - 1], z[2 * k]) } else { (y[2 * k], y[2 * k + 1]) }
                };
                assert!((a - re).abs() < 1e-10 * n as f64 && (b - im).abs() < 1e-10 * n as f64, "n {n} k {k}: {a} {b} {re} {im}");
            }
            NUMreverseRealFastFourierTransform(&mut y);
            for (a, b) in x.iter().zip(&y) { assert!((a * n as f64 - b).abs() < 1e-10 * n as f64) }
            // Con y sin las instrucciones FMA, los mismos bits.
            if n > 1 {
                let t = NUMFourierTable_create(n as i64);
                let (mut a, mut b, mut w) = (x.clone(), x.clone(), vec![0.0; n]);
                NUMfft_forward(&t, &mut a);
                unsafe { sin_fma::drftf1(n as i64, b.as_mut_ptr(), w.as_mut_ptr(), t.trigcache[n..].as_ptr() as *mut f64, t.splitcache.as_ptr() as *mut i64) };
                assert_eq!(a, b);
            }
        }
    }
}
