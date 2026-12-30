// SPDX-License-Identifier: MIT
//! whisper.cpp (MIT, Georgi Gerganov y otros): log_mel_spectrogram, el espectrograma que lee el modelo.
use super::*;
use crate::ggml::nucleos::{cosf, sinf};
use std::f64::consts::PI;

#[derive(Default)]
pub struct Mel { pub n_len: usize, pub n_len_org: i32, pub n_mel: usize, pub data: Vec<f32> }

/// whisper_global_cache
struct Tablas { sen: Vec<f32>, cos: Vec<f32>, hann: Vec<f32> }
impl Tablas {
    fn nuevo() -> Tablas {
        let n = WHISPER_N_FFT;
        let th = |i: usize| ((2.0 * PI * i as f64) / n as f64) as f32;
        Tablas { sen: (0..n).map(|i| sinf(th(i))).collect(), cos: (0..n).map(|i| cosf(th(i))).collect(), hann: (0..n).map(|i| (0.5 * (1.0 - cosf(th(i)) as f64)) as f32).collect() }
    }
    fn dft(&self, x: &[f32], n: usize, y: &mut [f32]) {
        let paso = WHISPER_N_FFT / n;
        for k in 0..n {
            let (mut re, mut im) = (0f32, 0f32);
            for i in 0..n { let j = (k * i * paso) % WHISPER_N_FFT; re = x[i].mul_add(self.cos[j], re); im = (-x[i]).mul_add(self.sen[j], im) }
            y[k * 2] = re; y[k * 2 + 1] = im;
        }
    }
    /// `x` lleva detrás sitio para las mitades, y `y` para sus transformadas.
    fn fft(&self, x: &mut [f32], n: usize, y: &mut [f32]) {
        if n == 1 { y[0] = x[0]; y[1] = 0.0; return }
        let m = n / 2;
        if n - m * 2 == 1 { return self.dft(x, n, y) }
        let (ent, resto) = x.split_at_mut(n); let (y, aux) = y.split_at_mut(2 * n);
        for i in 0..m { resto[i] = ent[2 * i] }
        self.fft(resto, m, aux);
        // La segunda mitad escribe detrás de la primera, que solo guarda sus n primeros números.
        for i in 0..m { resto[i] = ent[2 * i + 1] }
        self.fft(resto, m, &mut aux[n..]);
        let (par, impar) = aux.split_at(n);
        let paso = WHISPER_N_FFT / n;
        for k in 0..m {
            let (re, im) = (self.cos[k * paso], -self.sen[k * paso]);
            let (ro, io, e0, e1) = (impar[2 * k], impar[2 * k + 1], par[2 * k], par[2 * k + 1]);
            y[2 * k] = (-im).mul_add(io, re.mul_add(ro, e0));
            y[2 * k + 1] = im.mul_add(ro, re.mul_add(io, e1));
            y[2 * (k + m)] = im.mul_add(io, (-re).mul_add(ro, e0));
            y[2 * (k + m) + 1] = (-im).mul_add(ro, (-re).mul_add(io, e1));
        }
    }
}

/// Con `n_threads` hilos, cada uno hace un cuadro de cada `n_threads`; el resultado no cambia.
pub(super) fn log_mel_spectrogram(samples: &[f32], filtros: &Filtros, n_threads: usize) -> R<Mel> {
    let (frame_size, frame_step) = (WHISPER_N_FFT, WHISPER_HOP_LENGTH);
    let (pad1, pad2) = (WHISPER_SAMPLE_RATE as usize * 30, frame_size / 2);
    let n = samples.len();
    let mut p = vec![0f32; n + pad1 + pad2 * 2];
    p[pad2..pad2 + n].copy_from_slice(samples);
    // Con menos de 201 muestras, Praat lee aquí más allá del final del sonido; aquí son ceros.
    for i in 0..pad2 { p[i] = samples.get(pad2 - i).copied().unwrap_or(0.0) }
    let n_len = (p.len() - frame_size) / frame_step;
    let n_len_org = 1 + ((n + pad2) as i64 - frame_size as i64) / frame_step as i64;
    let n_samples = n + pad2; let n_fft = filtros.n_fft; let n_mel = filtros.n_mel;
    asegura(n_fft == 1 + frame_size / 2, "n_fft == 1 + (frame_size / 2)")?;
    let g = Tablas::nuevo();
    // Un cuadro por fila; luego se da la vuelta.
    let mut filas = vec![(1e-10f64).log10() as f32; n_len * n_mel];
    let hechos = (n_samples / frame_step + 1).min(n_len);
    let cuadro = |i: usize, sale: &mut [f32], fft_in: &mut [f32], o: &mut [f32]| {
        let desde = i * frame_step; let hay = frame_size.min(n_samples - desde);
        for j in 0..hay { fft_in[j] = g.hann[j] * p[desde + j] }
        fft_in[hay..frame_size].fill(0.0);
        g.fft(fft_in, frame_size, o);
        for j in 0..n_fft { o[j] = o[2 * j].mul_add(o[2 * j], o[2 * j + 1] * o[2 * j + 1]) }
        for (j, v) in sale.iter_mut().enumerate() {
            let f = &filtros.data[j * n_fft..(j + 1) * n_fft]; let mut sum = 0f64; let mut k = 0;
            while k + 3 < n_fft { sum += o[k + 3].mul_add(f[k + 3], o[k + 2].mul_add(f[k + 2], o[k].mul_add(f[k], o[k + 1] * f[k + 1]))) as f64; k += 4 }
            while k < n_fft { sum += (o[k] * f[k]) as f64; k += 1 }
            *v = (if sum < 1e-10 { 1e-10 } else { sum }).log10() as f32;
        }
    };
    if n_mel > 0 {
        let h = n_threads.max(1); let trozo = hechos.div_ceil(h).max(1);
        std::thread::scope(|s| for (q, parte) in filas[..hechos * n_mel].chunks_mut(trozo * n_mel).enumerate() {
            let cuadro = &cuadro;
            s.spawn(move || { let (mut a, mut b) = (vec![0.0; frame_size * 2], vec![0.0; frame_size * 8]); for (k, sale) in parte.chunks_mut(n_mel).enumerate() { cuadro(q * trozo + k, sale, &mut a, &mut b) } });
        });
    }
    let mut data = vec![0f32; n_mel * n_len];
    for i in 0..n_len { for j in 0..n_mel { data[j * n_len + i] = filas[i * n_mel + j] } }
    let mut mmax = -1e20f64;
    for &x in &data { if x as f64 > mmax { mmax = x as f64 } }
    mmax -= 8.0;
    for x in &mut data { if (*x as f64) < mmax { *x = mmax as f32 } *x = ((*x as f64 + 4.0) / 4.0) as f32 }
    Ok(Mel { n_len, n_len_org: n_len_org as i32, n_mel, data })
}
