// SPDX-License-Identifier: GPL-3.0-or-later AND MIT
//! external/whispercpp/whisper.cpp, la parte de VAD: decidir en qué trozos se habla (whisper.cpp: MIT, Georgi Gerganov y otros;
//! el modelo Silero VAD v6.2.0: MIT, Silero Team).
use crate::ggml::{afirma, Tensor, Tipo};
use praat_melder::{throw, R};
use std::collections::BTreeMap;

/// generate/silero/ggml-silero-v6.2.0.bin, que Praat lleva dentro.
pub const MODELO: &[u8] = include_bytes!("../datos/silero.bin");
pub const WHISPER_SAMPLE_RATE: i32 = 16000;

/// whisper_model_loader sobre memoria: read_safe, y eof cuando se pide más de lo que hay.
pub struct Lector<'a> { pub b: &'a [u8], pub i: usize, pub fin: bool }
impl<'a> Lector<'a> {
    pub fn nuevo(b: &'a [u8]) -> Self { Lector { b, i: 0, fin: false } }
    /// Lo que falte sale como ceros.
    pub fn lee(&mut self, n: usize) -> Vec<u8> {
        let a = &self.b[self.i.min(self.b.len())..(self.i.saturating_add(n)).min(self.b.len())];
        if a.len() < n { self.fin = true }
        self.i += a.len(); let mut v = a.to_vec(); v.resize(n, 0); v
    }
    pub fn i32(&mut self) -> i32 { i32::from_le_bytes(self.lee(4).try_into().unwrap()) }
}

/// whisper_vad_params
#[derive(Clone, Copy, Debug)]
pub struct VadParams { pub threshold: f32, pub min_speech_duration_ms: i32, pub min_silence_duration_ms: i32, pub max_speech_duration_s: f32, pub speech_pad_ms: i32, pub samples_overlap: f32 }
impl Default for VadParams { fn default() -> Self { VadParams { threshold: 0.5, min_speech_duration_ms: 250, min_silence_duration_ms: 100, max_speech_duration_s: f32::MAX, speech_pad_ms: 30, samples_overlap: 0.1 } } }

/// whisper_vad_context
pub struct Vad { n_window: usize, paso: usize, t: BTreeMap<String, Tensor>, h: Tensor, c: Tensor, pub probs: Vec<f32> }

pub fn samples_to_cs(samples: i32) -> i64 { (samples as f64 / WHISPER_SAMPLE_RATE as f64).mul_add(100.0, 0.5) as i64 }

impl Vad {
    /// whisper_vad_init_with_params; `None` donde Praat devuelve nullptr.
    pub fn carga(b: &[u8]) -> R<Option<Vad>> {
        let mut l = Lector::nuevo(b);
        if l.i32() != 0x67676d6c { return Ok(None) }
        let n = l.i32() as usize; l.lee(n); for _ in 0..3 { l.i32(); }
        let n_window = l.i32() as usize; l.i32();
        let capas = l.i32() as usize;
        let e: Vec<[usize; 3]> = (0..capas).map(|_| [l.i32() as usize, l.i32() as usize, l.i32() as usize]).collect();
        let (paso, hid, final_in, _) = (l.i32() as usize, l.i32() as usize, l.i32() as usize, l.i32());
        afirma(capas == 4, "n_encoder_layers == 4")?;
        let mut t = BTreeMap::new();
        let mut crea = |n: &str, tipo, a, b, c| { t.insert(n.to_string(), Tensor::d3(tipo, a, b, c)); };
        crea("_model.stft.forward_basis_buffer", Tipo::F16, 256, 1, 258);
        for (i, [ent, sal, k]) in e.iter().enumerate() {
            crea(&format!("_model.encoder.{i}.reparam_conv.weight"), Tipo::F16, *k, *ent, *sal);
            crea(&format!("_model.encoder.{i}.reparam_conv.bias"), Tipo::F32, *sal, 1, 1);
        }
        for q in ["ih", "hh"] { crea(&format!("_model.decoder.rnn.weight_{q}"), Tipo::F32, hid, hid * 4, 1); crea(&format!("_model.decoder.rnn.bias_{q}"), Tipo::F32, hid * 4, 1, 1) }
        crea("_model.decoder.decoder.2.weight", Tipo::F16, final_in, 1, 1); crea("_model.decoder.decoder.2.bias", Tipo::F32, 1, 1, 1);
        let mut cargados = 0;
        loop {
            let (dims, largo, tipo) = (l.i32(), l.i32(), l.i32());
            if l.fin { break }
            let mut ne = [1; 4]; for i in 0..dims as usize { ne[i] = l.i32() as usize }
            let nombre = String::from_utf8_lossy(&l.lee(largo as usize)).into_owned();
            let Some(x) = t.get(&nombre) else { return Ok(None) };
            if x.n() != ne.iter().product::<usize>() || x.ne[..3] != ne[..3] { return Ok(None) }
            if x.n() * Tipo::de_numero(tipo)?.octetos() != x.nbytes() { return Ok(None) }
            x.octetos_mut().copy_from_slice(&l.lee(x.nbytes()));
            cargados += 1;
        }
        if cargados != 0 && cargados != t.len() { return Ok(None) }
        Ok(Some(Vad { n_window, paso, t, h: Tensor::d1(Tipo::F32, hid), c: Tensor::d1(Tipo::F32, hid), probs: vec![] }))
    }
    fn p(&self, n: &str) -> &Tensor { &self.t[&format!("_model.{n}")] }
    /// whisper_vad_build_graph: la probabilidad de que haya voz en un trozo.
    fn grafo(&self, frame: &Tensor) -> R<f32> {
        // whisper_vad_build_stft_layer
        let base = self.p("stft.forward_basis_buffer");
        let stft = base.conv_1d(&frame.pad_reflect_1d(64, 64)?, self.paso, 0, 1)?;
        let corte = base.ne[2] / 2;
        let (re, im) = (stft.vista2(4, corte, stft.nb[1], 0), stft.vista2(4, corte, stft.nb[1], corte * stft.nb[1]));
        let mut cur = re.mul(&re)?.add(&im.mul(&im)?)?.sqrt()?;
        // whisper_vad_build_encoder_layer
        for (i, s) in [1, 2, 2, 1].into_iter().enumerate() {
            let b = self.p(&format!("encoder.{i}.reparam_conv.bias"));
            cur = self.p(&format!("encoder.{i}.reparam_conv.weight")).conv_1d(&cur, s, 1, 1)?.add(&b.forma([1, b.ne[0], 1, 1])?)?.relu()?;
        }
        cur = cur.vista2(1, 128, cur.nb[1], 0);
        // whisper_vad_build_lstm_layer
        let hdim = self.h.ne[0];
        let ent = self.p("decoder.rnn.weight_ih").mul_mat(&cur.t())?.add(self.p("decoder.rnn.bias_ih"))?;
        let hid = self.p("decoder.rnn.weight_hh").mul_mat(&self.h)?.add(self.p("decoder.rnn.bias_hh"))?;
        let sal = ent.add(&hid)?;
        let parte = |k: usize| sal.vista1(hdim, k * hdim * 4);
        let (i_t, f_t, g_t, o_t) = (parte(0).sigmoid()?, parte(1).sigmoid()?, parte(2).tanh()?, parte(3).sigmoid()?);
        let c_out = f_t.mul(&self.c)?.add(&i_t.mul(&g_t)?)?;
        c_out.cpy(&self.c)?;
        let out = o_t.mul(&c_out.tanh()?)?;
        out.cpy(&self.h)?;
        let r = self.p("decoder.decoder.2.weight").conv_1d(&out.relu()?, 1, 0, 1)?.add(self.p("decoder.decoder.2.bias"))?.sigmoid()?;
        Ok(r.fila::<f32>(0, 0, 0)[0])
    }
    /// whisper_vad_detect_speech
    pub fn detecta(&mut self, samples: &[f32]) -> R<()> {
        self.h.limpia(); self.c.limpia(); self.probs.clear();
        for x in samples.chunks(self.n_window) {
            let mut v = vec![0.0; self.n_window]; v[..x.len()].copy_from_slice(x);
            let p = self.grafo(&Tensor::de_f32([self.n_window, 1, 1, 1], &v))?; self.probs.push(p);
        }
        Ok(())
    }
    /// whisper_vad_segments_from_samples: principio y fin de cada trozo con voz, en centésimas de segundo.
    pub fn segmentos(&mut self, p: VadParams, samples: &[f32]) -> R<Vec<(i64, i64)>> { self.detecta(samples)?; Ok(segments_from_probs(&self.probs, self.n_window as i32, p)) }
}

/// whisper_vad_segments_from_probs
fn segments_from_probs(probs: &[f32], n_window: i32, params: VadParams) -> Vec<(i64, i64)> {
    let sample_rate = WHISPER_SAMPLE_RATE; let threshold = params.threshold;
    let muestras = |ms: i32| ms.wrapping_mul(16);   // sample_rate * ms / 1000, tal como lo reduce el compilador (cuenta si se desborda)
    let min_silence_samples = muestras(params.min_silence_duration_ms);
    let audio_length_samples = probs.len() as i32 * n_window;
    let min_speech_samples = muestras(params.min_speech_duration_ms);
    let speech_pad_samples = muestras(params.speech_pad_ms);
    let max_speech_samples = if params.max_speech_duration_s > 100000.0 { i32::MAX / 2 } else {
        let t = sample_rate as i64 * params.max_speech_duration_s as i64 - n_window as i64 - 2 * speech_pad_samples as i64;
        if t > i32::MAX as i64 || (t as i32) < 0 { i32::MAX / 2 } else { t as i32 }
    };
    let min_silence_samples_at_max_speech = sample_rate * 98 / 1000;
    let mut neg_threshold = threshold - 0.15;
    if neg_threshold < 0.01 { neg_threshold = 0.01 }
    let mut speeches: Vec<(i32, i32)> = vec![];
    let (mut is_speech_segment, mut temp_end, mut prev_end, mut next_start, mut curr_speech_start, mut has_curr_speech) = (false, 0, 0, 0, 0, false);
    for (i, &curr_prob) in probs.iter().enumerate() {
        let curr_sample = n_window * i as i32;
        if curr_prob >= threshold && temp_end != 0 { temp_end = 0; if next_start < prev_end { next_start = curr_sample } }
        if curr_prob >= threshold && !is_speech_segment { is_speech_segment = true; curr_speech_start = curr_sample; has_curr_speech = true; continue }
        if is_speech_segment && curr_sample - curr_speech_start > max_speech_samples {
            if prev_end != 0 {
                speeches.push((curr_speech_start, prev_end)); has_curr_speech = true;
                if next_start < prev_end { is_speech_segment = false; has_curr_speech = false } else { curr_speech_start = next_start }
                prev_end = 0; next_start = 0; temp_end = 0;
            } else {
                speeches.push((curr_speech_start, curr_sample));
                prev_end = 0; next_start = 0; temp_end = 0; is_speech_segment = false; has_curr_speech = false;
                continue
            }
        }
        if curr_prob < neg_threshold && is_speech_segment {
            if temp_end == 0 { temp_end = curr_sample }
            if curr_sample - temp_end > min_silence_samples_at_max_speech { prev_end = temp_end }
            if curr_sample - temp_end < min_silence_samples { continue }
            if temp_end - curr_speech_start > min_speech_samples { speeches.push((curr_speech_start, temp_end)) }
            prev_end = 0; next_start = 0; temp_end = 0; is_speech_segment = false; has_curr_speech = false;
        }
    }
    if has_curr_speech && audio_length_samples - curr_speech_start > min_speech_samples { speeches.push((curr_speech_start, audio_length_samples)) }
    // Se juntan los que estén a menos de 200 ms y luego se quitan los cortos.
    let mut i = 0;
    while i + 1 < speeches.len() { if speeches[i + 1].0 - speeches[i].1 < sample_rate * 200 / 1000 { speeches[i].1 = speeches[i + 1].1; speeches.remove(i + 1); } else { i += 1 } }
    speeches.retain(|s| s.1 - s.0 >= min_speech_samples);
    let menos = |x: i32, y: i32| if x > y { x - y } else { 0 };
    let mas = |x: i32| if x.wrapping_add(speech_pad_samples) < audio_length_samples { x.wrapping_add(speech_pad_samples) } else { audio_length_samples };
    let mut r = vec![];
    for i in 0..speeches.len() {
        if i == 0 { speeches[0].0 = menos(speeches[0].0, speech_pad_samples) }
        if i + 1 < speeches.len() {
            let silencio = speeches[i + 1].0 - speeches[i].1;
            if silencio < 2 * speech_pad_samples { speeches[i].1 += silencio / 2; speeches[i + 1].0 = menos(speeches[i + 1].0, silencio / 2) }
            else { speeches[i].1 = mas(speeches[i].1); speeches[i + 1].0 = menos(speeches[i + 1].0, speech_pad_samples) }
        } else { speeches[i].1 = mas(speeches[i].1) }
        r.push((samples_to_cs(speeches[i].0), samples_to_cs(speeches[i].1)));
    }
    r
}
/// whisper_vad_init_from_memory_with_params, con el error que da doSileroVad.
pub fn carga_incluido() -> R<Vad> { match Vad::carga(MODELO)? { Some(v) => Ok(v), None => throw("Failed to initialize VAD context.") } }
