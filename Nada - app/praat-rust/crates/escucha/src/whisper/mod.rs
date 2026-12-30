// SPDX-License-Identifier: GPL-3.0-or-later AND MIT
//! external/whispercpp/whisper.cpp v1.8.3 (MIT, Copyright (C) 2023-2026 The ggml authors: Georgi Gerganov y otros; el modelo Whisper
//! es de OpenAI, MIT): lo que Praat usa para transcribir. Aquí, cargar el modelo y preparar el estado.
//! Praat fija use_gpu = false, flash_attn = false y dtw_token_timestamps = true; las ramas contrarias no están.
mod grafos;
mod mel;
mod muestreo;
pub mod tablas;
mod tiempos;
mod todo;
use crate::ggml::{afirma, Tensor, Tipo};
use crate::silero::Vad;
use praat_melder::{throw, R};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
pub use todo::Params;

const WHISPER_SAMPLE_RATE: i32 = 16000;
const WHISPER_N_FFT: usize = 400;
const WHISPER_HOP_LENGTH: usize = 160;
const WHISPER_CHUNK_SIZE: i32 = 30;
const WHISPER_MAX_DECODERS: usize = 8;

/// WHISPER_ASSERT: en Praat, abort () cierra el programa. Aquí es un error.
fn asegura(bien: bool, que: &str) -> R<()> { if bien { Ok(()) } else { throw(format!("WHISPER_ASSERT: {que}")) } }

/// struct whisper_hparams (ftype se usa solo al cargar)
#[derive(Clone, Debug, Default)]
struct Medidas { n_vocab: i32, n_audio_ctx: usize, n_audio_state: usize, n_audio_head: usize, n_audio_layer: usize, n_text_ctx: usize, n_text_state: usize, n_text_head: usize, n_text_layer: usize, n_mels: usize }
const EPS: f32 = 1e-5;

/// struct whisper_vocab
#[derive(Default)]
struct Vocabulario { n_vocab: i32, token_to_id: BTreeMap<Vec<u8>, i32>, id_to_token: Vec<Vec<u8>>, eot: i32, sot: i32, translate: i32, transcribe: i32, solm: i32, prev: i32, nosp: i32, not: i32, beg: i32 }
impl Vocabulario {
    fn is_multilingual(&self) -> bool { self.n_vocab >= 51865 }
    fn num_languages(&self) -> i32 { self.n_vocab - 51765 - self.is_multilingual() as i32 }
    fn token_lang(&self, lang_id: i32) -> i32 { self.sot + 1 + lang_id }
    /// whisper_token_to_str, hasta el primer octeto nulo.
    fn texto(&self, id: i32) -> &[u8] { let t = &self.id_to_token[id as usize]; &t[..t.iter().position(|c| *c == 0).unwrap_or(t.len())] }
}
struct Filtros { n_mel: usize, n_fft: usize, data: Vec<f32> }

/// whisper_model_loader sobre un archivo; lo que falte sale como ceros.
struct Lector { f: Box<dyn Read>, fin: bool }
impl Lector {
    fn en(&mut self, mut b: &mut [u8]) { while !b.is_empty() { match self.f.read(b) { Ok(n) if n > 0 => b = &mut b[n..], _ => { self.fin = true; b.fill(0); return } } } }
    fn lee(&mut self, n: usize) -> Vec<u8> { let mut v = vec![0; n]; self.en(&mut v); v }
    fn i32(&mut self) -> i32 { let mut b = [0; 4]; self.en(&mut b); i32::from_le_bytes(b) }
}

/// ggml_ftype_to_ggml_type
fn ftype_a_tipo(ftype: i32) -> R<Tipo> {
    use Tipo::*;
    Ok(match ftype {
        0 => F32, 1 => F16, 2 => Q4_0, 3 => Q4_1, 7 => Q8_0, 8 => Q5_0, 9 => Q5_1, 10 => Q2_K, 11 => Q3_K, 12 => Q4_K, 13 => Q5_K, 14 => Q6_K,
        15..=25 => return throw(format!("Pendiente de traducir: los modelos con ftype {ftype} de ggml.")),
        _ => { return throw("ggml.cpp:1141: GGML_ASSERT(wtype != GGML_TYPE_COUNT) failed") }
    })
}

/// whisper_model y lo que no cambia de whisper_context
struct Modelo { hp: Medidas, filtros: Filtros, vocab: Vocabulario, t: BTreeMap<String, Tensor>, n_loaded: usize }
impl Modelo {
    /// whisper_model_load; `None` donde Praat devuelve false.
    fn carga(l: &mut Lector) -> R<Option<Modelo>> {
        if l.i32() != 0x67676d6c { return Ok(None) }
        let hp = Medidas { n_vocab: l.i32(), n_audio_ctx: l.i32() as usize, n_audio_state: l.i32() as usize, n_audio_head: l.i32() as usize, n_audio_layer: l.i32() as usize, n_text_ctx: l.i32() as usize, n_text_state: l.i32() as usize, n_text_head: l.i32() as usize, n_text_layer: l.i32() as usize, n_mels: l.i32() as usize };
        let wtype = ftype_a_tipo(l.i32() % 1000)?;   // GGML_QNT_VERSION_FACTOR
        let (n_mel, n_fft) = (l.i32() as usize, l.i32() as usize);
        let data = l.lee(n_mel * n_fft * 4).chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
        let filtros = Filtros { n_mel, n_fft, data };
        let n_vocab = l.i32();
        let mut v = Vocabulario { n_vocab: hp.n_vocab, eot: 50256, sot: 50257, translate: 50357, transcribe: 50358, solm: 50359, prev: 50360, nosp: 50361, not: 50362, beg: 50363, ..Default::default() };
        for i in 0..n_vocab { let n = l.i32() as u32 as usize; let w = l.lee(n); v.token_to_id.insert(w.clone(), i); v.id_to_token.push(w) }
        if v.is_multilingual() {
            v.eot += 1; v.sot += 1; let dt = v.num_languages() - 98;
            for t in [&mut v.translate, &mut v.transcribe, &mut v.solm, &mut v.prev, &mut v.nosp, &mut v.not, &mut v.beg] { *t += dt }
        }
        for i in n_vocab..hp.n_vocab {
            let w = if i > v.beg { format!("[_TT_{}]", i - v.beg) } else if i == v.eot { "[_EOT_]".into() } else if i == v.sot { "[_SOT_]".into() }
                else if i == v.translate { "[_TRANSLATE_]".into() } else if i == v.transcribe { "[_TRANSCRIBE_]".into() } else if i == v.solm { "[_SOLM_]".into() }
                else if i == v.prev { "[_PREV_]".into() } else if i == v.nosp { "[_NOSP_]".into() } else if i == v.not { "[_NOT_]".into() } else if i == v.beg { "[_BEG_]".into() }
                else if i > v.sot && i <= v.sot + v.num_languages() { format!("[_LANG_{}]", tablas::IDIOMAS.get((i - v.sot - 1) as usize).map_or("", |x| x.0)) }
                else { format!("[_extra_token_{i}]") };
            v.token_to_id.insert(w.clone().into_bytes(), i); v.id_to_token.push(w.into_bytes());
        }
        let vtype = if wtype == Tipo::F32 { Tipo::F32 } else { Tipo::F16 };
        let mut t = BTreeMap::new(); let mut mal = false;
        let mut crea = |n: String, tipo: Tipo, a: usize, b: usize, c: usize| { if a % tipo.bloque() != 0 { mal = true } else { t.insert(n, Tensor::d3(tipo, a, b, c)); } };
        let f = Tipo::F32; let (a, d) = (hp.n_audio_state, hp.n_text_state);
        crea("encoder.positional_embedding".into(), f, a, hp.n_audio_ctx, 1);
        crea("encoder.conv1.weight".into(), vtype, 3, hp.n_mels, a); crea("encoder.conv1.bias".into(), f, 1, a, 1);
        crea("encoder.conv2.weight".into(), vtype, 3, a, a); crea("encoder.conv2.bias".into(), f, 1, a, 1);
        crea("encoder.ln_post.weight".into(), f, a, 1, 1); crea("encoder.ln_post.bias".into(), f, a, 1, 1);
        crea("decoder.positional_embedding".into(), f, d, hp.n_text_ctx, 1); crea("decoder.token_embedding.weight".into(), wtype, d, hp.n_vocab as usize, 1);
        crea("decoder.ln.weight".into(), f, d, 1, 1); crea("decoder.ln.bias".into(), f, d, 1, 1);
        for (quien, capas, n) in [("encoder", hp.n_audio_layer, a), ("decoder", hp.n_text_layer, d)] { for i in 0..capas {
            let p = format!("{quien}.blocks.{i}.");
            crea(p.clone() + "mlp_ln.weight", f, n, 1, 1); crea(p.clone() + "mlp_ln.bias", f, n, 1, 1);
            crea(p.clone() + "mlp.0.weight", wtype, n, 4 * n, 1); crea(p.clone() + "mlp.0.bias", f, 4 * n, 1, 1);
            crea(p.clone() + "mlp.2.weight", wtype, 4 * n, n, 1); crea(p.clone() + "mlp.2.bias", f, n, 1, 1);
            for at in if quien == "encoder" { &["attn"][..] } else { &["attn", "cross_attn"] } {
                let p = p.clone() + at;
                crea(p.clone() + "_ln.weight", f, n, 1, 1); crea(p.clone() + "_ln.bias", f, n, 1, 1);
                for q in ["query", "key", "value", "out"] { crea(format!("{p}.{q}.weight"), wtype, n, n, 1); if q != "key" { crea(format!("{p}.{q}.bias"), f, n, 1, 1) } }
            }
        } }
        afirma(!mal, "ne % ggml_blck_size(type) == 0")?;
        let mut n_loaded = 0;
        loop {
            let n_dims = l.i32(); if !(0..=4).contains(&n_dims) { return Ok(None) }
            let (largo, ttype) = (l.i32(), l.i32());
            if l.fin { if n_loaded == 0 { return Ok(None) } break }
            let mut ne = [1i32; 4]; for x in &mut ne[..n_dims as usize] { *x = l.i32() }
            let nelements = ne.iter().fold(1i32, |a, b| a.wrapping_mul(*b));
            let nombre = String::from_utf8_lossy(&l.lee(largo as usize)).into_owned();
            let Some(x) = t.get(&nombre) else { return Ok(None) };
            if x.n() as i64 != nelements as i64 || (0..3).any(|i| x.ne[i] as i64 != ne[i] as i64) { return Ok(None) }
            if nelements as usize * Tipo::de_numero(ttype)?.octetos() / x.tipo.bloque() != x.nbytes() { return Ok(None) }
            l.en(x.octetos_mut()); n_loaded += 1;
        }
        // Whisper prevé un modelo sin tensores (para pruebas), pero n_dims está sin iniciar y Praat.exe lo rechaza siempre.
        if n_loaded != t.len() { return Ok(None) }
        Ok(Some(Modelo { hp, filtros, vocab: v, t, n_loaded }))
    }
}

/// struct whisper_kv_cache: las claves y los valores de los símbolos ya leídos, y a qué secuencias pertenece cada celda.
struct Cache { head: usize, size: usize, n: usize, cells: Vec<(i32, BTreeSet<i32>)>, k: Tensor, v: Tensor }
impl Cache {
    fn nuevo(estado: usize, capas: usize, n_ctx: usize) -> Cache {
        let n = estado * capas * n_ctx;
        Cache { head: 0, size: n_ctx, n: 0, cells: vec![(-1, BTreeSet::new()); n_ctx], k: Tensor::d1(Tipo::F16, n), v: Tensor::d1(Tipo::F16, n) }
    }
    fn find_slot(&mut self, b: &Lote) -> bool {
        let (n_ctx, n_tokens) = (self.size, b.token.len());
        if n_tokens > n_ctx { return false }
        let mut n_tested = 0;
        loop {
            if self.head + n_tokens > n_ctx { n_tested += n_ctx - self.head; self.head = 0; continue }
            match (0..n_tokens).find(|i| self.cells[self.head + i].0 >= 0) { None => break, Some(i) => { self.head += i + 1; n_tested += i + 1 } }
            if n_tested >= n_ctx { return false }
        }
        for i in 0..n_tokens { let c = &mut self.cells[self.head + i]; c.0 = b.pos[i]; c.1.insert(b.seq_id[i]); }
        true
    }
    fn cell_max(&self) -> usize { (1..self.size).rev().find(|&i| self.cells[i].0 >= 0 && !self.cells[i].1.is_empty()).map_or(1, |i| i + 1) }
    fn clear(&mut self) { for c in &mut self.cells { c.0 = -1; c.1.clear() } self.head = 0; self.k.limpia(); self.v.limpia() }
    /// Siempre con p1 = -1 (hasta el final).
    fn seq_rm(&mut self, seq_id: i32, p0: i32) {
        let mut new_head = self.size;
        for (i, c) in self.cells.iter_mut().enumerate() { if c.0 >= p0.max(0) && c.0 < i32::MAX && c.1.remove(&seq_id) && c.1.is_empty() { c.0 = -1; if new_head == self.size { new_head = i } } }
        if new_head != self.size { self.head = new_head }
    }
    fn seq_cp(&mut self, de: i32, a: i32) { self.head = 0; for c in &mut self.cells { if c.0 >= 0 && c.0 < i32::MAX && c.1.contains(&de) { c.1.insert(a); } } }
}

/// struct whisper_batch
#[derive(Default)]
struct Lote { token: Vec<i32>, pos: Vec<i32>, seq_id: Vec<i32>, logits: Vec<bool> }
impl Lote {
    /// whisper_batch_prep_legacy, con n_past y seq_id 0
    fn seguido(tokens: &[i32]) -> Lote { let n = tokens.len(); Lote { token: tokens.to_vec(), pos: (0..n as i32).collect(), seq_id: vec![0; n], logits: (0..n).map(|i| i + 1 == n).collect() } }
}

/// whisper_token_data
#[derive(Clone, Copy, Debug)]
pub struct Token { pub id: i32, tid: i32, p: f32, plog: f32, pt: f32, ptsum: f32, pub t0: i64, pub t1: i64, pub t_dtw: i64, vlen: f32 }
/// whisper_segment
#[derive(Clone, Debug)]
pub struct Segmento { pub t0: i64, pub t1: i64, pub tokens: Vec<Token> }
/// whisper_sequence
#[derive(Clone, Default)]
struct Secuencia { tokens: Vec<Token>, result_len: i32, sum_logprobs_all: f64, avg_logprobs: f64, entropy: f64, score: f64 }
/// whisper_decoder
struct Descodificador { seq: Secuencia, i_batch: usize, seek_delta: i32, failed: bool, completed: bool, has_ts: bool, probs: Vec<f32>, logits: Vec<f32>, logprobs: Vec<f32>, rng: muestreo::Mt19937 }

/// vad_segment_info, en centésimas de segundo
#[derive(Clone, Copy, Debug)]
pub struct TrozoVad { pub orig_start: i64, pub orig_end: i64, pub vad_start: i64, pub vad_end: i64 }

/// whisper_context con su whisper_state
pub struct Contexto {
    m: Modelo, kv_self: Cache, kv_self_n_dec: usize, kv_cross: Cache, mascaras: Vec<Option<Tensor>>,
    mel: mel::Mel, logits: Vec<f32>, qks: Option<Tensor>,
    decoders: Vec<Descodificador>, no_speech_prob: f32, pub result_all: Vec<Segmento>, prompt_past1: Vec<i32>,
    t_beg: i64, t_last: i64, tid_last: i32, energy: Vec<f32>,
    vad: Option<Vad>, pub vad_segments: Vec<TrozoVad>,
}
impl Contexto {
    /// whisper_init_from_file_with_params; `None` donde Praat devuelve nullptr. `cabezas`: dtw_aheads_preset, o `None` para WHISPER_AHEADS_N_TOP_MOST.
    pub fn de_archivo(ruta: &std::path::Path, cabezas: Option<&[(usize, usize)]>) -> R<Option<Contexto>> {
        let Ok(f) = std::fs::File::open(ruta) else { return Ok(None) };
        Contexto::de_lector(Box::new(std::io::BufReader::with_capacity(1 << 20, f)), cabezas)
    }
    pub fn de_lector(f: Box<dyn Read>, cabezas: Option<&[(usize, usize)]>) -> R<Option<Contexto>> {
        let Some(m) = Modelo::carga(&mut Lector { f, fin: false })? else { return Ok(None) };
        let hp = &m.hp; let n = hp.n_text_layer;
        // aheads_masks_init; con N_TOP_MOST, Praat deja dtw_n_top = -1 y siempre falla.
        let Some(cabezas) = cabezas else { return Ok(None) };
        if cabezas.iter().any(|c| c.0 >= n || c.1 >= hp.n_text_head) { return Ok(None) }
        let mascaras: Vec<Option<Tensor>> = (0..n).map(|il| {
            let c: Vec<usize> = cabezas.iter().filter(|c| c.0 == il).map(|c| c.1).collect(); if c.is_empty() { return None }
            let mut x = vec![0.0; hp.n_text_head * c.len()]; for (i, h) in c.iter().enumerate() { x[h + i * hp.n_text_head] = 1.0 }
            Some(Tensor::de_f32([hp.n_text_head, c.len(), 1, 1], &x))
        }).collect();
        if mascaras.is_empty() { return Ok(None) }
        let nv = hp.n_vocab as usize;
        let decoders = (0..WHISPER_MAX_DECODERS).map(|j| Descodificador { seq: Secuencia::default(), i_batch: 0, seek_delta: 0, failed: false, completed: false, has_ts: false, probs: vec![0.0; nv], logits: vec![0.0; nv], logprobs: vec![0.0; nv], rng: muestreo::Mt19937::nuevo(j as u32) }).collect();
        Ok(Some(Contexto {
            kv_self: Cache::nuevo(hp.n_text_state, n, hp.n_text_ctx.next_multiple_of(256)), kv_self_n_dec: 1,
            kv_cross: Cache::nuevo(hp.n_text_state, n, hp.n_audio_ctx.next_multiple_of(256)), mascaras,
            mel: Default::default(), logits: vec![], qks: None, decoders, no_speech_prob: 0.0, result_all: vec![], prompt_past1: vec![],
            t_beg: 0, t_last: 0, tid_last: 0, energy: vec![], vad: None, vad_segments: vec![], m,
        }))
    }
    pub fn is_multilingual(&self) -> bool { self.m.vocab.is_multilingual() }
    pub fn token_eot(&self) -> i32 { self.m.vocab.eot }
    pub fn texto(&self, id: i32) -> &[u8] { self.m.vocab.texto(id) }
}
/// whisper_lang_id y whisper_lang_str: del nombre o el código al código.
pub fn idioma(x: &str) -> Option<&'static str> { tablas::IDIOMAS.iter().find(|l| l.0 == x || l.1 == x).map(|l| l.0) }
