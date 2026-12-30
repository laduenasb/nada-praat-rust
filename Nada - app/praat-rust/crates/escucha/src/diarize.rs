// SPDX-License-Identifier: GPL-3.0-or-later
//! external/whispercpp/diarize.cpp (Copyright (C) 2026 Anastasia Shchupak, GPL-3.0-or-later): decidir quién habla en cada momento.
//!
//! Rehace la cadena de pyannote.audio: pyannote/segmentation-3.0 (MIT, Hervé Bredin y CNRS) por trozos de 10 s, la huella de cada voz con
//! wespeaker-voxceleb-resnet34-LM (CC-BY-4.0, WeSpeaker), y un agrupamiento por centroides.
//! Los `mul_add` están donde el compilador de Praat funde el producto y la suma.
use crate::con_avx;
use crate::ggml::{nucleos::*, pon_hilos, Tensor, Tipo};
use crate::silero::Lector;
use praat_melder::{throw, Context, R};
use praat_numeros::std_sort;
use std::collections::BTreeMap;

/// Los modelos que Praat lleva dentro (model-ggml-segmentation.cpp y model-ggml-embedding.cpp).
pub const SEGMENTACION: &[u8] = include_bytes!("../datos/segmentacion.bin");
pub const EMBEDDING: &[u8] = include_bytes!("../datos/embedding.bin");

type Tensores = BTreeMap<String, Tensor>;
/// La lectura de tensores, igual en los dos modelos. `cual`: cómo los llama el error.
fn carga_tensores(l: &mut Lector, t: &Tensores, desconocido: &str, cual: &str) -> R<()> {
    let mut n_loaded = 0;
    while l.i < l.b.len() {
        let (n_dims, length, ttype) = (l.i32(), l.i32(), l.i32());
        if l.i >= l.b.len() { break }
        let mut n = 1; for _ in 0..n_dims { n *= l.i32() as usize }
        let name = String::from_utf8_lossy(&l.lee(length as usize)).into_owned();
        let Some(x) = t.get(&name) else { return throw(format!("{desconocido} '{name}'")) };
        let b = l.lee(n * Tipo::de_numero(ttype)?.octetos()); x.octetos_mut()[..b.len()].copy_from_slice(&b);
        n_loaded += 1;
    }
    if n_loaded != t.len() { return throw(format!("{cual} model incomplete: loaded {n_loaded} of {} tensors.", t.len())) }
    Ok(())
}

// ---------- segmentación

struct SegHparams { filters_0: usize, kernel_0: usize, stride_0: usize, filters_1: usize, kernel_1: usize, filters_2: usize, kernel_2: usize, lstm_input: usize, h: usize, lstm_layers: usize, bidir: bool, linear_hidden: usize, linear_layers: usize, n_classes: usize }
impl SegHparams { fn lstm_output_size(&self) -> usize { self.h * if self.bidir { 2 } else { 1 } } }
struct Segmentacion { hp: SegHparams, t: Tensores, sinc_filters: Vec<f32> }

impl Segmentacion {
    fn carga(b: &[u8]) -> R<Self> {
        let mut l = Lector::nuevo(b);
        if l.i32() != 0x67676d6c { return throw("Invalid model data (bad magic).") }
        let mut n = || l.i32() as usize;
        let hp = SegHparams { filters_0: n(), kernel_0: n(), stride_0: n(), filters_1: n(), kernel_1: n(), filters_2: n(), kernel_2: n(), lstm_input: n(), h: n(), lstm_layers: n(), bidir: n() != 0, linear_hidden: n(), linear_layers: n(), n_classes: n() };
        let mut t = Tensores::new();
        let mut ct = |n: String, a, b, c| { t.insert(n, Tensor::d3(Tipo::F32, a, b, c)); };
        let (nsp, hk, hsd) = (hp.filters_0 / 2, hp.kernel_0 / 2, hp.h * 4);
        for (n, a) in [("wav_norm1d.weight", 1), ("wav_norm1d.bias", 1), ("conv1d.0.filterbank.low_hz_", nsp), ("conv1d.0.filterbank.band_hz_", nsp), ("conv1d.0.filterbank.window_", hk), ("conv1d.0.filterbank.n_", hk),
            ("conv1d.1.bias", hp.filters_1), ("conv1d.2.bias", hp.filters_2), ("norm1d.0.weight", hp.filters_0), ("norm1d.0.bias", hp.filters_0), ("norm1d.1.weight", hp.filters_1), ("norm1d.1.bias", hp.filters_1), ("norm1d.2.weight", hp.filters_2), ("norm1d.2.bias", hp.filters_2)] { ct(format!("sincnet.{n}"), a, 1, 1) }
        ct("sincnet.conv1d.1.weight".into(), hp.kernel_1, hp.filters_0, hp.filters_1);
        ct("sincnet.conv1d.2.weight".into(), hp.kernel_2, hp.filters_1, hp.filters_2);
        for l in 0..hp.lstm_layers {
            let ent = if l == 0 { hp.lstm_input } else { hp.lstm_output_size() };
            for r in ["", "_reverse"] { ct(format!("lstm.weight_ih_l{l}{r}"), ent, hsd, 1); ct(format!("lstm.weight_hh_l{l}{r}"), hp.h, hsd, 1); ct(format!("lstm.bias_ih_l{l}{r}"), hsd, 1, 1); ct(format!("lstm.bias_hh_l{l}{r}"), hsd, 1, 1) }
        }
        for l in 0..hp.linear_layers { ct(format!("linear.{l}.weight"), if l == 0 { hp.lstm_output_size() } else { hp.linear_hidden }, hp.linear_hidden, 1); ct(format!("linear.{l}.bias"), hp.linear_hidden, 1, 1) }
        ct("classifier.weight".into(), if hp.linear_layers > 0 { hp.linear_hidden } else { hp.lstm_output_size() }, hp.n_classes, 1);
        ct("classifier.bias".into(), hp.n_classes, 1, 1);
        carga_tensores(&mut l, &t, ": unknown tensor", "Segmentation")?;
        let mut me = Segmentacion { hp, t, sinc_filters: vec![] };
        me.sinc_filters = me.compute_sinc_filters();
        Ok(me)
    }
    fn p(&self, n: &str) -> &Tensor { &self.t[n] }
    fn v(&self, n: &str) -> &[f32] { self.t[n].todo() }
    /// Los filtros SincNet: diferencias de senos y de cosenos con ventana de Hamming.
    fn compute_sinc_filters(&self) -> Vec<f32> {
        let (nf, ks) = (self.hp.filters_0, self.hp.kernel_0); let (np, hk) = (nf / 2, ks / 2);
        let (lh, bh, w, n) = (self.v("sincnet.conv1d.0.filterbank.low_hz_"), self.v("sincnet.conv1d.0.filterbank.band_hz_"), self.v("sincnet.conv1d.0.filterbank.window_"), self.v("sincnet.conv1d.0.filterbank.n_"));
        let mut f = vec![0f32; nf * ks];
        for i in 0..np {
            let lo = 50.0 + lh[i].abs();
            let mut hi = lo + 50.0 + bh[i].abs(); if hi > 16000.0 / 2.0 { hi = 16000.0 / 2.0 }
            let b = hi - lo; let nm = 2.0 * b;
            let fc = &mut f[i * ks..(i + 1) * ks];
            for j in 0..hk { fc[j] = (sinf(hi * n[j]) - sinf(lo * n[j])) / (n[j] / 2.0) * w[j] }
            fc[hk] = 2.0 * b;
            for j in 0..hk { fc[hk + 1 + j] = fc[hk - 1 - j] }
            for x in fc { *x /= nm }
            let fs = &mut f[(np + i) * ks..(np + i + 1) * ks];
            for j in 0..hk { fs[j] = (cosf(lo * n[j]) - cosf(hi * n[j])) / (n[j] / 2.0) * w[j] }
            fs[hk] = 0.0;
            for j in 0..hk { fs[hk + 1 + j] = -fs[hk - 1 - j] }
            for x in fs { *x /= nm }
        }
        f
    }
    /// sincnet_forward: [canales][cuadros]
    fn sincnet(&self, samples: &[f32]) -> R<Tensor> {
        let hp = &self.hp;
        let bloque = |cur: &Tensor, w: &Tensor, b: Option<&Tensor>, paso: usize, i: usize, nch: usize, abs: bool| -> R<Tensor> {
            let mut c = w.conv_1d_f32(cur, paso, 0, 1)?;
            if let Some(b) = b { c = c.add(&b.forma([1, nch, 1, 1])?)? }
            if abs { c = c.abs()? }
            c = c.pool_1d_max(3, 3, 0)?.norm(1e-5)?;
            c.mul(&self.p(&format!("sincnet.norm1d.{i}.weight")).forma([1, nch, 1, 1])?)?.add(&self.p(&format!("sincnet.norm1d.{i}.bias")).forma([1, nch, 1, 1])?)?.leaky_relu(0.01)
        };
        let inp = Tensor::de_f32([samples.len(), 1, 1, 1], samples);
        let sinc_w = Tensor::de_f32([hp.kernel_0, 1, hp.filters_0, 1], &self.sinc_filters);
        let cur = inp.norm(1e-5)?.mul(self.p("sincnet.wav_norm1d.weight"))?.add(self.p("sincnet.wav_norm1d.bias"))?;
        let cur = bloque(&cur, &sinc_w, None, hp.stride_0, 0, hp.filters_0, true)?;
        let cur = bloque(&cur, self.p("sincnet.conv1d.1.weight"), Some(self.p("sincnet.conv1d.1.bias")), 1, 1, hp.filters_1, false)?;
        bloque(&cur, self.p("sincnet.conv1d.2.weight"), Some(self.p("sincnet.conv1d.2.bias")), 1, 2, hp.filters_2, false)
    }
    /// segmentation_forward: el logaritmo de la probabilidad de cada clase en cada cuadro, y cuántos cuadros hay.
    fn forward(&self, samples: &[f32]) -> R<(Vec<f32>, usize)> {
        let hp = &self.hp; let sn = self.sincnet(samples)?;
        let (T, ch) = (sn.ne[0], sn.ne[1]); let s: &[f32] = sn.todo();
        let mut cur = vec![0f32; T * ch]; for t in 0..T { for c in 0..ch { cur[t * ch + c] = s[c * T + t] } }
        let (h, mut dim) = (hp.h, hp.lstm_input);
        for l in 0..hp.lstm_layers {
            let una = |r: &str| { let v = |n: &str| self.v(&format!("lstm.{n}_l{l}{r}")); lstm_one_direction(&cur, T, dim, h, v("weight_ih"), v("weight_hh"), v("bias_ih"), v("bias_hh"), !r.is_empty()) };
            let (a, b) = (una(""), una("_reverse"));
            cur = (0..T).flat_map(|t| a[t * h..(t + 1) * h].iter().chain(&b[t * h..(t + 1) * h]).copied()).collect();
            dim = hp.lstm_output_size();
        }
        for l in 0..hp.linear_layers {
            cur = linear(&cur, dim, self.v(&format!("linear.{l}.weight")), self.v(&format!("linear.{l}.bias")));
            for x in &mut cur { if *x < 0.0 { *x *= 0.01 } }
            dim = hp.linear_hidden;
        }
        let mut r = linear(&cur, dim, self.v("classifier.weight"), self.v("classifier.bias"));
        // log_softmax
        for row in r.chunks_exact_mut(hp.n_classes) {
            let mut mx = row[0]; for &x in &row[1..] { if x > mx { mx = x } }
            let mut sum = 0f32; for x in row.iter() { sum += expf(*x - mx) }
            let ls = mx + logf(sum); for x in row { *x -= ls }
        }
        Ok((r, T))
    }
}
con_avx! {
    fn lstm_one_direction(x: &[f32], T: usize, input_size: usize, h_: usize, w_ih: &[f32], w_hh: &[f32], b_ih: &[f32], b_hh: &[f32], reverse: bool) -> Vec<f32> {
        let (mut h, mut c, mut gates, mut out) = (vec![0f32; h_], vec![0f32; h_], vec![0f32; 4 * h_], vec![0f32; T * h_]);
        for step in 0..T {
            let t = if reverse { T - 1 - step } else { step };
            let xt = &x[t * input_size..(t + 1) * input_size];
            for g in 0..4 * h_ {
                let mut val = b_ih[g] + b_hh[g];
                for (w, x) in w_ih[g * input_size..].iter().zip(xt) { val = w.mul_add(*x, val) }
                for (w, x) in w_hh[g * h_..].iter().zip(&h) { val = w.mul_add(*x, val) }
                gates[g] = val;
            }
            for j in 0..h_ {
                let ig = 1.0 / (1.0 + expf(-gates[j])); let fg = 1.0 / (1.0 + expf(-gates[h_ + j]));
                let gg = tanhf(gates[2 * h_ + j]); let og = 1.0 / (1.0 + expf(-gates[3 * h_ + j]));
                c[j] = fg.mul_add(c[j], ig * gg); h[j] = og * tanhf(c[j]);
            }
            out[t * h_..(t + 1) * h_].copy_from_slice(&h);
        }
        out
    }
    /// linear_leaky_relu (sin la segunda parte), linear_forward_raw y linear_forward
    fn linear(x: &[f32], in_f: usize, weight: &[f32], bias: &[f32]) -> Vec<f32> {
        let mut out = Vec::with_capacity(x.len() / in_f * bias.len());
        for x in x.chunks_exact(in_f) { for (o, b) in bias.iter().enumerate() {
            let mut val = *b; for (w, x) in weight[o * in_f..].iter().zip(x) { val = w.mul_add(*x, val) }
            out.push(val);
        } }
        out
    }
    fn batchnorm2d(data: &mut [f32], hw: usize, w: &[f32], b: &[f32], mean: &[f32], var: &[f32]) {
        for (c, p) in data.chunks_exact_mut(hw).enumerate() {
            let scale = w[c] / (var[c] + 1e-5).sqrt(); let shift = (-mean[c]).mul_add(scale, b[c]);
            for p in p { *p = p.mul_add(scale, shift) }
        }
    }
    fn fft_radix2(ent: &[f32], N: usize, out: &mut [f32]) {
        let mut buf = vec![0f32; 2 * N]; for i in 0..N { buf[2 * i] = ent[i] }
        let bits = N.trailing_zeros();
        for i in 0..N { let j = i.reverse_bits() >> (usize::BITS - bits); if j > i { buf.swap(2 * i, 2 * j); buf.swap(2 * i + 1, 2 * j + 1) } }
        for s in 1..=bits {
            let m = 1usize << s; let hm = m / 2; let a = -2.0f32 * std::f32::consts::PI / m as f32; let (wm_re, wm_im) = (cosf(a), sinf(a));
            for k in (0..N).step_by(m) {
                let (mut w_re, mut w_im) = (1f32, 0f32);
                for j in 0..hm {
                    let (e, o) = (2 * (k + j), 2 * (k + j + hm));
                    let t_re = w_re.mul_add(buf[o], -(w_im * buf[o + 1])); let t_im = w_re.mul_add(buf[o + 1], w_im * buf[o]);
                    buf[o] = buf[e] - t_re; buf[o + 1] = buf[e + 1] - t_im; buf[e] += t_re; buf[e + 1] += t_im;
                    let nw = w_re.mul_add(wm_re, -(w_im * wm_im)); w_im = w_re.mul_add(wm_im, w_im * wm_re); w_re = nw;
                }
            }
        }
        out.copy_from_slice(&buf[..N + 2]);
    }
    /// compute_fbank: 80 bandas mel cada 10 ms, menos la media de cada banda. [cuadro][banda]
    fn compute_fbank(samples: &[f32]) -> Vec<f32> {
        const LARGO: usize = 400; const PASO: usize = 160; const N: usize = 512; const MEL: usize = 80;
        let scaled: Vec<f32> = samples.iter().map(|x| x * 32768.0).collect();
        let num_frames = if samples.len() >= LARGO { 1 + (samples.len() - LARGO) / PASO } else { return vec![] };
        let hamming: Vec<f32> = (0..LARGO).map(|i| (-0.46f32).mul_add(cosf(2.0 * std::f32::consts::PI * i as f32 / (LARGO - 1) as f32), 0.54)).collect();
        let filtros = build_mel_filterbank(MEL, N, 16000.0, 20.0, 8000.0);
        let mut r = vec![0f32; num_frames * MEL]; let (mut frame, mut fft) = (vec![0f32; N], vec![0f32; N + 2]);
        for f in 0..num_frames {
            frame[..LARGO].copy_from_slice(&scaled[f * PASO..f * PASO + LARGO]); frame[LARGO..].fill(0.0);
            let mut dc = 0f32; for x in &frame[..LARGO] { dc += x }
            dc /= LARGO as f32; for x in &mut frame[..LARGO] { *x -= dc }
            for i in (1..LARGO).rev() { frame[i] = (-0.97f32).mul_add(frame[i - 1], frame[i]) }
            frame[0] = (-0.97f32).mul_add(frame[0], frame[0]);
            for (x, h) in frame.iter_mut().zip(&hamming) { *x *= h }
            fft_radix2(&frame, N, &mut fft);
            let power: Vec<f32> = fft.chunks_exact(2).map(|z| z[0].mul_add(z[0], z[1] * z[1])).collect();
            for (m, filtro) in filtros.iter().enumerate() {
                let mut sum = 0f64; for k in 0..N / 2 { sum += (power[k] * filtro[k]) as f64 }
                let mut val = sum as f32; if val < 1.192_092_9e-7 { val = 1.192_092_9e-7 }
                r[f * MEL + m] = logf(val);
            }
        }
        for m in 0..MEL {
            let mut sum = 0f64; for f in 0..num_frames { sum += r[f * MEL + m] as f64 }
            let mean = (sum / num_frames as f64) as f32; for f in 0..num_frames { r[f * MEL + m] -= mean }
        }
        r
    }
    /// tstp_pooling: la media y la desviación de cada fila.
    fn tstp_pooling(data: &[f32], W: usize) -> Vec<f32> {
        let n = data.len() / W; let mut stats = vec![0f32; 2 * n];
        for (i, p) in data.chunks_exact(W).enumerate() {
            let mut sum = 0f64; for x in p { sum += *x as f64 }
            let m = sum / W as f64; stats[i] = m as f32;
            let mut v = 0f64; for x in p { let d = *x as f64 - m; v = d.mul_add(d, v) }
            stats[n + i] = (v / (W as f64 - 1.0) + 1e-7).sqrt() as f32;
        }
        stats
    }
    fn l2_normalize(src: &[f32], dst: &mut [f64]) {
        let mut norm = 0f64; for x in src { let v = *x as f64; norm = v.mul_add(v, norm) }
        norm = norm.sqrt(); for (d, s) in dst.iter_mut().zip(src) { *d = if norm > 0.0 { *s as f64 / norm } else { *s as f64 } }
    }
    fn euclidean_dist(a: &[f64], b: &[f64]) -> f64 { let mut s = 0f64; for (a, b) in a.iter().zip(b) { let d = a - b; s = d.mul_add(d, s) } s.sqrt() }
    fn cosine_distance(a: &[f64], b: &[f64]) -> f64 {
        let (mut dot, mut na, mut nb) = (0f64, 0f64, 0f64);
        for (a, b) in a.iter().zip(b) { dot = a.mul_add(*b, dot); na = a.mul_add(*a, na); nb = b.mul_add(*b, nb) }
        let denom = na.sqrt() * nb.sqrt(); if denom < 1e-30 { 1.0 } else { 1.0 - dot / denom }
    }
}
fn mel_scale(freq: f32) -> f32 { 1127.0 * logf(1.0 + freq / 700.0) }
fn build_mel_filterbank(num_mel_bins: usize, padded: usize, sample_rate: f32, low_freq: f32, high_freq: f32) -> Vec<Vec<f32>> {
    let ancho = sample_rate / padded as f32; let (mel_low, mel_high) = (mel_scale(low_freq), mel_scale(high_freq));
    let p: Vec<f32> = (0..num_mel_bins + 2).map(|i| mel_low + (mel_high - mel_low) * i as f32 / (num_mel_bins + 1) as f32).collect();
    (0..num_mel_bins).map(|m| { let (left, center, right) = (p[m], p[m + 1], p[m + 2]); (0..padded / 2).map(|k| {
        let f = mel_scale(ancho * k as f32);
        if f > left && f <= center { (f - left) / (center - left) } else if f > center && f < right { (right - f) / (right - center) } else { 0.0 }
    }).collect() }).collect()
}

// ---------- la huella de cada voz

struct Embedding { m_channels: usize, feat_dim: usize, num_blocks: [usize; 4], t: Tensores }
impl Embedding {
    fn carga(b: &[u8]) -> R<Self> {
        let mut l = Lector::nuevo(b);
        if l.i32() != 0x67676d6c { return throw("Invalid model data (bad magic).") }
        let mut n = || l.i32() as usize;
        let (m_channels, feat_dim, embed_dim) = (n(), n(), n()); let num_blocks = [n(), n(), n(), n()]; let two = n() != 0;
        let mut t = Tensores::new();
        let mut ct = |n: String, ne| { t.insert(n, Tensor::nuevo(Tipo::F32, ne)); };
        let mut conv = |c: String, b: String, k, ent, sal| { ct(format!("{c}.weight"), [k, k, ent, sal]); for q in ["weight", "bias", "running_mean", "running_var"] { ct(format!("{b}.{q}"), [sal, 1, 1, 1]) } };
        conv("resnet.conv1".into(), "resnet.bn1".into(), 3, 1, m_channels);
        let mut in_ch = m_channels;
        for layer in 1..=4usize {
            let out_ch = m_channels << (layer - 1);
            for blk in 0..num_blocks[layer - 1] {
                let bp = format!("resnet.layer{layer}.{blk}");
                conv(format!("{bp}.conv1"), format!("{bp}.bn1"), 3, if blk == 0 { in_ch } else { out_ch }, out_ch);
                conv(format!("{bp}.conv2"), format!("{bp}.bn2"), 3, out_ch, out_ch);
                if blk == 0 && (layer != 1 || in_ch != out_ch) { conv(format!("{bp}.shortcut.0"), format!("{bp}.shortcut.1"), 1, in_ch, out_ch) }
            }
            in_ch = out_ch;
        }
        let pool = feat_dim / 8 * m_channels * 8 * 2;
        ct("resnet.seg_1.weight".into(), [pool, embed_dim, 1, 1]); ct("resnet.seg_1.bias".into(), [embed_dim, 1, 1, 1]);
        if two { ct("resnet.seg_2.weight".into(), [embed_dim, embed_dim, 1, 1]); ct("resnet.seg_2.bias".into(), [embed_dim, 1, 1, 1]) }
        carga_tensores(&mut l, &t, "Unknown tensor", "Embedding")?;
        Ok(Embedding { m_channels, feat_dim, num_blocks, t })
    }
    /// conv2d_forward y apply_bn. x: [W, H, C, 1]
    fn conv_bn(&self, c: &str, b: &str, x: &Tensor, stride: usize, padding: usize) -> R<Tensor> {
        let r = self.t[&format!("{c}.weight")].conv_2d(x, stride, padding)?;
        let v = |q: &str| self.t[&format!("{b}.{q}")].todo::<f32>();
        batchnorm2d(numeros(&r), r.ne[0] * r.ne[1], v("weight"), v("bias"), v("running_mean"), v("running_var"));
        Ok(r)
    }
    /// embedding_forward; `None` si no llega a un cuadro.
    fn forward(&self, samples: &[f32]) -> R<Option<Vec<f32>>> {
        let fbank = compute_fbank(samples); let (h, w) = (self.feat_dim, fbank.len() / self.feat_dim);
        if w == 0 { return Ok(None) }
        let mut x = vec![0f32; h * w]; for t in 0..w { for f in 0..h { x[f * w + t] = fbank[t * h + f] } }
        let mut cur = self.conv_bn("resnet.conv1", "resnet.bn1", &Tensor::de_f32([w, h, 1, 1], &x), 1, 1)?; relu(numeros(&cur));
        for layer in 1..=4usize { for blk in 0..self.num_blocks[layer - 1] {
            // basic_block_forward
            let bp = format!("resnet.layer{layer}.{blk}");
            let stride = if blk == 0 && layer != 1 { 2 } else { 1 };
            let t1 = self.conv_bn(&format!("{bp}.conv1"), &format!("{bp}.bn1"), &cur, stride, 1)?; relu(numeros(&t1));
            let t2 = self.conv_bn(&format!("{bp}.conv2"), &format!("{bp}.bn2"), &t1, 1, 1)?;
            let sc = if blk == 0 && (stride != 1 || cur.ne[2] != self.m_channels << (layer - 1)) { self.conv_bn(&format!("{bp}.shortcut.0"), &format!("{bp}.shortcut.1"), &cur, stride, 0)? } else { cur };
            let y = numeros(&t2); for (a, b) in y.iter_mut().zip(sc.todo::<f32>()) { *a += b }
            relu(y); cur = t2;
        } }
        let pool = tstp_pooling(cur.todo(), cur.ne[0]);
        Ok(Some(linear(&pool, pool.len(), self.t["resnet.seg_1.weight"].todo(), self.t["resnet.seg_1.bias"].todo())))
    }
}
/// Los números de un tensor contiguo, para cambiarlos en su sitio.
#[allow(clippy::mut_from_ref)]
fn numeros(t: &Tensor) -> &mut [f32] { let b = t.octetos_mut(); unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr() as *mut f32, b.len() / 4) } }
/// relu_inplace
fn relu(d: &mut [f32]) { for x in d { if *x < 0.0 { *x = 0.0 } } }

// ---------- agrupar y reconstruir

/// powerset_mapping: qué hablantes suenan en cada clase.
const CLASES: [[f32; 3]; 7] = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [1., 1., 0.], [1., 0., 1.], [0., 1., 1.]];
/// Hablantes por trozo.
const NS: usize = 3;
const EMB_DIM: usize = 256;

#[derive(Clone, Copy)]
struct Merge { a: usize, b: usize, distance: f64, count: i32 }
fn centroid_linkage(emb: &[f64], n: usize, dim: usize) -> Vec<Merge> {
    let mut c = emb.to_vec(); c.resize((2 * n - 1) * dim, 0.0);
    let (mut counts, mut active, mut dend) = (vec![1i32; n], vec![true; n], vec![]);
    for step in 0..n - 1 {
        let (mut best_d, mut bi, mut bj) = (1e30, usize::MAX, usize::MAX);
        for i in 0..n + step { if active[i] { for j in i + 1..n + step { if active[j] {
            let d = euclidean_dist(&c[i * dim..(i + 1) * dim], &c[j * dim..(j + 1) * dim]);
            if d < best_d { best_d = d; bi = i; bj = j }
        } } } }
        let nc = counts[bi] + counts[bj]; dend.push(Merge { a: bi, b: bj, distance: best_d, count: nc });
        let ni = n + step;
        for j in 0..dim { c[ni * dim + j] = (counts[bi] as f64).mul_add(c[bi * dim + j], counts[bj] as f64 * c[bj * dim + j]) / nc as f64 }
        counts.push(nc); active[bi] = false; active[bj] = false; active.push(true);
    }
    dend
}
/// fcluster_distance y fcluster_byiteration: se unen los pares que dice `une`.
fn fcluster(dend: &[Merge], n: usize, une: impl Fn(usize, &Merge) -> bool) -> Vec<i32> {
    let mut parent: Vec<usize> = (0..2 * n - 1).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize { while p[x] != x { p[x] = p[p[x]]; x = p[x] } x }
    for (i, m) in dend.iter().enumerate() { if une(i, m) { let a = find(&mut parent, m.a); parent[a] = n + i; let b = find(&mut parent, m.b); parent[b] = n + i } }
    let mut uq = vec![];
    (0..n).map(|i| { let l = find(&mut parent, i); uq.iter().position(|u| *u == l).unwrap_or_else(|| { uq.push(l); uq.len() - 1 }) as i32 }).collect()
}
fn cuentas(labels: &[i32]) -> BTreeMap<i32, i32> { let mut m = BTreeMap::new(); for l in labels { *m.entry(*l).or_insert(0) += 1 } m }
fn count_large_clusters(labels: &[i32], min: i32) -> i32 { cuentas(labels).values().filter(|c| **c >= min).count() as i32 }

fn agglomerative_cluster(raw: &[f32], n: usize, dim: usize, p: &DiarizeParams) -> R<Vec<i32>> {
    let threshold = p.cluster_threshold as f64;
    let mcs = p.cluster_min_size.min(((0.1 * n as f64).round() as i32).max(1));
    if n == 1 { return Ok(vec![0]) }
    // set_num_clusters
    let (mut num_clusters, mut min_clusters, mut max_clusters, ne) = (p.num_speakers, p.min_speakers, p.max_speakers, n as i32);
    if num_clusters > 0 { min_clusters = num_clusters } else if min_clusters <= 0 { min_clusters = 1 }
    min_clusters = min_clusters.min(ne).max(1);
    if num_clusters > 0 { max_clusters = num_clusters } else if max_clusters <= 0 { max_clusters = ne }
    max_clusters = max_clusters.min(ne).max(1);
    if min_clusters > max_clusters { return throw(format!("min_speakers must be <= max_speakers (got min={min_clusters}, max={max_clusters}).")) }
    if min_clusters == max_clusters { num_clusters = min_clusters }

    let mut emb = vec![0f64; n * dim]; for (d, s) in emb.chunks_exact_mut(dim).zip(raw.chunks_exact(dim)) { l2_normalize(s, d) }
    let dend = centroid_linkage(&emb, n, dim);
    let mut clusters = fcluster(&dend, n, |_, m| m.distance <= threshold);
    let mut n_large = count_large_clusters(&clusters, mcs);
    if n_large < min_clusters { num_clusters = min_clusters } else if n_large > max_clusters { num_clusters = max_clusters }
    if num_clusters > 0 && n_large != num_clusters {
        let mut order: Vec<usize> = (0..n - 1).collect();
        std_sort(&mut order, |a, b| (dend[*a].distance - threshold).abs() < (dend[*b].distance - threshold).abs());
        let (mut best_n_large, mut best) = (1, vec![0; n]);
        for it in order {
            if dend[it].count < mcs { continue }
            let trial = fcluster(&dend, n, |i, _| i <= it); let n_l = count_large_clusters(&trial, mcs);
            if (n_l - num_clusters).abs() < (best_n_large - num_clusters).abs() { best_n_large = n_l; best = trial }
            if n_l == num_clusters { break }
        }
        clusters = best; n_large = best_n_large;
        let solo_max = p.num_speakers == 0 && p.min_speakers == 0 && p.max_speakers > 0;
        if !solo_max && num_clusters > 0 && n_large != num_clusters { crate::aviso(format!("Diarization: detected only {n_large} speakers (requested {num_clusters}).")) }
    }
    // Los grupos pequeños pasan al grande más parecido.
    let cc = cuentas(&clusters);
    let (large, small): (Vec<i32>, Vec<i32>) = (cc.iter().filter(|x| *x.1 >= mcs).map(|x| *x.0).collect(), cc.iter().filter(|x| *x.1 < mcs).map(|x| *x.0).collect());
    if large.is_empty() { return Ok(vec![0; n]) }
    if !small.is_empty() {
        let centro = |que: &i32| { let mut c = vec![0f64; dim]; for i in 0..n { if clusters[i] == *que { for j in 0..dim { c[j] += emb[i * dim + j] } } } for x in &mut c { *x /= cc[que] as f64 } c };
        let lc: Vec<_> = large.iter().map(centro).collect(); let sc: Vec<_> = small.iter().map(centro).collect();
        for (sk, s) in sc.iter().enumerate() {
            let (mut bd, mut blk) = (1e30, 0);
            for (lk, l) in lc.iter().enumerate() { let d = cosine_distance(l, s); if d < bd { bd = d; blk = lk } }
            for c in &mut clusters { if *c == small[sk] { *c = large[blk] } }
        }
    }
    let mut us = clusters.clone(); us.sort(); us.dedup();
    Ok(clusters.iter().map(|c| us.binary_search(c).unwrap() as i32).collect())
}

/// assign_embeddings: el grupo de cada voz de cada trozo, por el centroide más parecido.
fn assign_embeddings(embeddings: &[f32], filt: &[usize], train: &[i32]) -> Vec<i32> {
    let nk = train.iter().max().unwrap() + 1;
    let (mut cen, mut cc) = (vec![vec![0f64; EMB_DIM]; nk as usize], vec![0; nk as usize]);
    for (i, &k) in filt.iter().zip(train) { for d in 0..EMB_DIM { cen[k as usize][d] += embeddings[i * EMB_DIM + d] as f64 } cc[k as usize] += 1 }
    for (c, n) in cen.iter_mut().zip(&cc) { if *n > 0 { for x in c { *x /= *n as f64 } } }
    embeddings.chunks_exact(EMB_DIM).map(|e| {
        let ef: Vec<f64> = e.iter().map(|x| *x as f64).collect(); let (mut bk, mut bs) = (0, -1e30);
        for (k, c) in cen.iter().enumerate() { let score = 2.0 - cosine_distance(&ef, c); if score > bs { bs = score; bk = k as i32 } }
        bk
    }).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiarizationSegment { pub start: f32, pub end: f32, pub speaker: usize }

/// run_diarization_pipeline: los trozos con su hablante, y cuántos hablantes hay.
fn run_diarization_pipeline(logits: &[f32], bin: &[f32], embeddings: &[f32], num_chunks: usize, num_frames: usize, nc: usize, p: &DiarizeParams) -> R<(Vec<DiarizationSegment>, usize)> {
    let step_frames = (num_frames as f32 * p.seg_step_ratio) as usize;
    let total_frames = (num_chunks - 1) * step_frames + num_frames;
    let frame_step = p.seg_duration / num_frames as f32;
    // powerset_to_soft_multilabel
    let mut soft = vec![0f32; num_chunks * num_frames * NS];
    for (row, out) in logits.chunks_exact(nc).zip(soft.chunks_exact_mut(NS)) { for (x, m) in row.iter().zip(&CLASES) { let prob = expf(*x); for s in 0..NS { out[s] = prob.mul_add(m[s], out[s]) } } }
    // compute_speaker_count
    let (mut sum, mut cnt) = (vec![0f64; total_frames], vec![0f64; total_frames]);
    for c in 0..num_chunks { let start = c * step_frames; for f in 0..num_frames.min(total_frames - start) {
        let b = &bin[(c * num_frames + f) * NS..][..NS]; sum[start + f] += (b[0] + b[1] + b[2]) as f64; cnt[start + f] += 1.0;
    } }
    let count: Vec<i32> = sum.iter().zip(&cnt).map(|(s, c)| if *c > 0.0 { (s / c).round() as i32 } else { 0 }.min(p.max_simultaneous_speakers)).collect();
    if *count.iter().max().unwrap() == 0 { return Ok((vec![], 0)) }
    // filter_embeddings
    let mut filt = vec![];
    for c in 0..num_chunks { for s in 0..NS {
        let i = c * NS + s;
        if embeddings[i * EMB_DIM..(i + 1) * EMB_DIM].iter().any(|x| x.is_nan()) { continue }
        let limpios = bin[c * num_frames * NS..(c + 1) * num_frames * NS].chunks_exact(NS).filter(|f| f[s] > 0.0 && f[0] + f[1] + f[2] == 1.0).count();
        if (limpios as f32) < p.min_active_ratio * num_frames as f32 { continue }
        filt.push(i);
    } }
    if filt.len() < 2 { return Ok((vec![DiarizationSegment { start: 0.0, end: total_frames as f32 * frame_step, speaker: 0 }], 1)) }
    let filtradas: Vec<f32> = filt.iter().flat_map(|i| embeddings[i * EMB_DIM..(i + 1) * EMB_DIM].iter().copied()).collect();
    let train = agglomerative_cluster(&filtradas, filt.len(), EMB_DIM, p)?;
    let mut hard = assign_embeddings(embeddings, &filt, &train);
    for c in 0..num_chunks { for s in 0..NS { if (0..num_frames).all(|f| bin[(c * num_frames + f) * NS + s] == 0.0) { hard[c * NS + s] = -2 } } }
    // reconstruct: de los hablantes de cada trozo a los de todo el sonido; y aggregate_overlapping: la media de los trozos que se solapan.
    let ng = (*hard.iter().max().unwrap() + 1).max(0) as usize;
    let (mut act, mut n) = (vec![0f64; total_frames * ng], vec![0i32; total_frames * ng]);
    for c in 0..num_chunks { let start = c * step_frames; for f in 0..num_frames.min(total_frames - start) { for k in 0..ng {
        let mut mx: Option<f32> = None;
        for s in 0..NS { if hard[c * NS + s] == k as i32 { let v = soft[(c * num_frames + f) * NS + s]; if mx.is_none_or(|m| v > m) { mx = Some(v) } } }
        if let Some(v) = mx { let d = (start + f) * ng + k; act[d] += v as f64; n[d] += 1 }
    } } }
    let act: Vec<f32> = act.iter().zip(&n).map(|(a, n)| if *n > 0 { (a / *n as f64) as f32 } else { 0.0 }).collect();
    // to_diarization: en cada cuadro, los hablantes más activos.
    let mut binary = vec![false; total_frames * ng];
    for t in 0..total_frames { if count[t] > 0 {
        let a = &act[t * ng..(t + 1) * ng]; let mut idx: Vec<usize> = (0..ng).collect();
        std_sort(&mut idx, |x, y| a[*x] > a[*y]);
        for i in &idx[..(count[t] as usize).min(ng)] { binary[t * ng + i] = true }
    } }
    // to_annotation
    let mut segs = vec![];
    for s in 0..ng {
        let mut desde = None;
        for t in 0..=total_frames { let a = t < total_frames && binary[t * ng + s]; match desde {
            None if a => desde = Some(t),
            Some(sf) if !a => { segs.push(DiarizationSegment { start: sf as f32 * frame_step, end: t as f32 * frame_step, speaker: s }); desde = None }
            _ => {}
        } }
    }
    std_sort(&mut segs, |a, b| if (a.start - b.start).abs() > 1e-6 { a.start < b.start } else { a.speaker < b.speaker });
    Ok((segs, ng))
}

/// diarize_full_params
#[derive(Clone, Copy, Debug)]
pub struct DiarizeParams { pub n_threads: usize, pub seg_duration: f32, pub seg_step_ratio: f32, pub cluster_threshold: f32, pub cluster_min_size: i32, pub min_active_ratio: f32, pub num_speakers: i32, pub min_speakers: i32, pub max_speakers: i32, pub max_simultaneous_speakers: i32 }
impl Default for DiarizeParams { fn default() -> Self { DiarizeParams { n_threads: 4, seg_duration: 10.0, seg_step_ratio: 0.1, cluster_threshold: 0.7, cluster_min_size: 12, min_active_ratio: 0.2, num_speakers: 0, min_speakers: 0, max_speakers: 0, max_simultaneous_speakers: 2047 } } }

pub struct Diarizador { seg: Segmentacion, emb: Embedding }
impl Diarizador {
    /// diarize_init_from_memory
    pub fn carga(seg: &[u8], emb: &[u8]) -> R<Self> {
        (|| Ok(Diarizador {
            seg: Segmentacion::carga(seg).context(|| "Could not load segmentation model.".into()).context(|| "Failed to initialize diarization: segmentation model could not be loaded.".into())?,
            emb: Embedding::carga(emb).context(|| "Could not load embedding model.".into()).context(|| "Failed to initialize diarization: embedding model could not be loaded.".into())?,
        }))().context(|| "Failed to initialize diarization from memory.".into())
    }
    /// diarize_full
    pub fn full(&self, p: &DiarizeParams, samples: &[f32]) -> R<(Vec<DiarizationSegment>, usize)> {
        if samples.is_empty() { return throw("Invalid arguments in diarize_full.") }
        pon_hilos(p.n_threads);
        let chunk_samples = (p.seg_duration * 16000.0) as usize;
        let step_samples = (p.seg_duration * p.seg_step_ratio * 16000.0) as usize;
        // Con un paso de 0 muestras, Praat se queda contando trozos sin acabar nunca; aquí es un error.
        if step_samples == 0 { return throw("The segmentation step is too small.") }
        let mut num_chunks = 1; while num_chunks * step_samples + chunk_samples <= samples.len() { num_chunks += 1 }
        let trozo = |c: usize| { let mut v = samples[c * step_samples..(c * step_samples + chunk_samples).min(samples.len())].to_vec(); v.resize(chunk_samples, 0.0); v };
        let (mut logits, mut num_frames) = (vec![], 0);
        for c in 0..num_chunks { let (s, n) = self.seg.forward(&trozo(c))?; logits.extend(s); num_frames = n }
        let nc = self.seg.hp.n_classes;
        // powerset_to_multilabel
        let bin: Vec<f32> = logits.chunks_exact(nc).flat_map(|r| { let mut b = 0; for c in 1..nc { if r[c] > r[b] { b = c } } CLASES[b] }).collect();
        let mut embeddings = vec![f32::NAN; num_chunks * NS * EMB_DIM];
        for c in 0..num_chunks {
            let wav = trozo(c);
            for s in 0..NS {
                let mask = |f: usize| bin[(c * num_frames + f) * NS + s];
                let mut total = 0f32; for f in 0..num_frames { total += mask(f) }
                if total < 1.0 { continue }
                let suyo: Vec<f32> = (0..chunk_samples).filter(|t| { let f = (*t as f32 / chunk_samples as f32 * num_frames as f32) as usize; mask(f.min(num_frames - 1)) > 0.5 }).map(|t| wav[t]).collect();
                if suyo.len() < 1000 { continue }
                if let Some(e) = self.emb.forward(&suyo)? { embeddings[(c * NS + s) * EMB_DIM..(c * NS + s + 1) * EMB_DIM].copy_from_slice(&e) }
            }
        }
        run_diarization_pipeline(&logits, &bin, &embeddings, num_chunks, num_frames, nc, p)
    }
}
