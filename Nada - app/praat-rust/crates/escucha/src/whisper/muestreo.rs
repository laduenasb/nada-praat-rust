// SPDX-License-Identifier: MIT
//! whisper.cpp (MIT, Georgi Gerganov y otros): whisper_process_logits, whisper_sample_token, _topk y whisper_sequence_score; y de libc++,
//! std::mt19937 y std::discrete_distribution (LLVM, Apache-2.0 con excepción LLVM).
use super::*;
use crate::ggml::nucleos::{expf, logf};

/// std::mt19937
pub struct Mt19937 { x: [u32; 624], i: usize }
impl Mt19937 {
    pub fn nuevo(semilla: u32) -> Self { let mut x = [semilla; 624]; for i in 1..624 { x[i] = 1812433253u32.wrapping_mul(x[i - 1] ^ (x[i - 1] >> 30)).wrapping_add(i as u32) } Mt19937 { x, i: 624 } }
    fn sigue(&mut self) -> u32 {
        if self.i == 624 { for k in 0..624 { let y = (self.x[k] & 0x80000000) | (self.x[(k + 1) % 624] & 0x7fffffff); self.x[k] = self.x[(k + 397) % 624] ^ (y >> 1) ^ if y & 1 != 0 { 0x9908b0df } else { 0 } } self.i = 0 }
        let mut y = self.x[self.i]; self.i += 1;
        y ^= y >> 11; y ^= (y << 7) & 0x9d2c5680; y ^= (y << 15) & 0xefc60000; y ^ (y >> 18)
    }
    /// std::generate_canonical <double, 53>
    fn canonico(&mut self) -> f64 { const B: f64 = 4294967296.0; let a = self.sigue() as f64; let b = self.sigue() as f64; b.mul_add(B, a) / (B * B) }
}
/// std::discrete_distribution <int>: las probabilidades acumuladas, sin la última.
struct Reparto(Vec<f64>);
impl Reparto {
    fn nuevo(p: &[f32]) -> Self { let s = p.iter().fold(0.0, |a, x| a + *x as f64); let mut a = 0.0; Reparto(p[..p.len() - 1].iter().enumerate().map(|(i, x)| { let y = *x as f64 / s; a = if i == 0 { y } else { a + y }; a }).collect()) }
    fn saca(&self, g: &mut Mt19937) -> usize { let u = g.canonico(); self.0.partition_point(|x| !(u < *x)) }
}

fn maximo(x: &[f32]) -> f32 { let mut m = x[0]; for &v in x { if m < v { m = v } } m }
pub(super) fn compute_logprobs(logits: &[f32], n_logits: usize, logprobs: &mut [f32]) {
    let logit_max = maximo(logits);
    let mut s = 0f32; for &x in &logits[..n_logits] { if x > f32::NEG_INFINITY { s += expf(x - logit_max) } }
    let s = logf(s) + logit_max;
    for i in 0..n_logits { logprobs[i] = if logits[i] > f32::NEG_INFINITY { logits[i] - s } else { f32::NEG_INFINITY } }
}
pub(super) fn compute_probs(logits: &[f32], logprobs: &[f32], probs: &mut [f32]) { for i in 0..probs.len() { probs[i] = if logits[i] == f32::NEG_INFINITY { 0.0 } else { expf(logprobs[i]) } } }

/// whisper_process_logits
pub(super) fn process_logits(m: &Modelo, salida: &[f32], d: &mut Descodificador, no_timestamps: bool, temperature: f32) -> R<()> {
    const NO: f32 = f32::NEG_INFINITY;
    let v = &m.vocab; let n = v.id_to_token.len(); let cur = &d.seq.tokens; let is_initial = cur.is_empty();
    asegura(n == v.n_vocab as usize, "n_logits == ctx.vocab.n_vocab")?;
    let logits = &mut d.logits; logits.copy_from_slice(&salida[d.i_batch * n..][..n]);
    if temperature > 0.0 { for x in logits.iter_mut() { *x /= temperature } }
    let beg = v.beg as usize;
    if is_initial {
        logits[v.eot as usize] = NO;
        let Some(&e) = v.token_to_id.get(&b" "[..]) else { return throw("map::at:  key not found") };   // en Praat, excepción sin atrapar
        logits[e as usize] = NO;
    }
    logits[v.not as usize] = NO;
    if no_timestamps { logits[beg..].fill(NO) }
    for t in [v.sot, v.nosp, v.solm, v.translate, v.transcribe, v.prev] { logits[t as usize] = NO }
    for i in 0..tablas::IDIOMAS.len() { logits[v.token_lang(i as i32) as usize] = NO }
    // Las marcas de tiempo van de dos en dos.
    let es = |k: usize| cur[cur.len() - k].id >= v.beg;
    if !cur.is_empty() && es(1) { if cur.len() < 2 || es(2) { logits[beg..].fill(NO) } else { logits[..v.eot as usize].fill(NO) } }
    if is_initial {
        let precision = WHISPER_CHUNK_SIZE as f32 / m.hp.n_audio_ctx as f32; let tid0 = (1f32 / precision).round() as usize;   // max_initial_ts = 1
        if beg + tid0 + 1 < n { logits[beg + tid0 + 1..].fill(NO) }
    }
    if d.has_ts { let tid0 = d.seek_delta / 2; for i in v.beg..v.beg + tid0 { logits[i as usize] = NO } }
    compute_logprobs(logits, n, &mut d.logprobs);
    // Si las marcas de tiempo juntas pesan más que cualquier símbolo de texto, toca una marca.
    let lp = &mut d.logprobs; let mut timestamp_logprob = NO;
    let mut s = 0f32; let mx = maximo(&lp[beg..]); for &x in &lp[beg..] { if x > NO { s += expf(x - mx) } }
    if s > 0.0 { timestamp_logprob = logf(s) + mx }
    if timestamp_logprob > maximo(&lp[..beg]) { logits[..beg].fill(NO); lp[..beg].fill(NO) }
    compute_probs(logits, lp, &mut d.probs);
    Ok(())
}

/// La marca de tiempo más probable: símbolo, probabilidad entre las marcas y suma de todas.
fn marca(d: &Descodificador, v: &Vocabulario, tid: i32) -> (i32, f32, f32) {
    let (mut sum_ts, mut max_ts, mut tid) = (0f64, 0f64, tid);
    for i in v.beg as usize..v.n_vocab as usize { let p = d.probs[i]; if p == f32::NEG_INFINITY { continue } sum_ts += p as f64; if max_ts < p as f64 { max_ts = p as f64; tid = i as i32 } }
    (tid, (max_ts / (sum_ts + 1e-10)) as f32, sum_ts as f32)
}
fn token(d: &Descodificador, v: &Vocabulario, id: usize, (tid, pt, ptsum): (i32, f32, f32)) -> Token {
    let mut t = Token { id: id as i32, tid, p: d.probs[id], plog: d.logprobs[id], pt, ptsum, t0: -1, t1: -1, t_dtw: -1, vlen: 0.0 };
    if t.id >= v.beg { t.tid = t.id; t.pt = t.p }
    t
}
/// whisper_sample_token
pub(super) fn sample_token(m: &Modelo, d: &mut Descodificador, best: bool) -> Token {
    let v = &m.vocab; let ts = marca(d, v, 0);
    if !best { let id = Reparto::nuevo(&d.probs).saca(&mut d.rng); return token(d, v, id, ts) }
    let (mut id, mut p, mut plog) = (0, 0f32, 0f32);
    for i in 0..v.n_vocab as usize { if p < d.probs[i] { id = i; p = d.probs[i]; plog = d.logprobs[i] } }
    let mut t = token(d, v, id, ts); t.p = p; t.plog = plog; if t.id >= v.beg { t.pt = p }
    t
}
/// whisper_sample_token_topk: k símbolos al azar. (Praat ordena además los k mayores, pero no los usa.)
pub(super) fn sample_token_topk(m: &Modelo, d: &mut Descodificador, k: usize) -> Vec<Token> {
    let v = &m.vocab; let ts = marca(d, v, v.beg); let r = Reparto::nuevo(&d.probs);
    (0..k).map(|_| { let id = r.saca(&mut d.rng); token(d, v, id, ts) }).collect()
}
/// whisper_sequence_score, con length_penalty = -1
pub(super) fn sequence_score(s: &mut Secuencia) {
    if s.result_len == 0 { return }
    let n = s.result_len as usize;
    let result = s.tokens[..n].iter().fold(0f64, |a, t| a + t.plog as f64);
    s.avg_logprobs = result / n as f64; s.score = result / n as f64;
    let mut cuenta: BTreeMap<i32, i32> = BTreeMap::new(); let desde = n.saturating_sub(32);
    for t in &s.tokens[desde..n] { *cuenta.entry(t.id).or_default() += 1 }
    let mut entropy = 0f64; for c in cuenta.values() { let p = *c as f64 / (n - desde) as f64; entropy = (-p).mul_add(p.ln(), entropy) }
    s.entropy = entropy;
}
