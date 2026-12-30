// SPDX-License-Identifier: MIT
//! whisper.cpp (MIT, Georgi Gerganov y otros): los tiempos de cada símbolo, por la energía y por la atención (DTW).
use super::*;

/// voice_length
fn voice_length(text: &[u8]) -> f32 { let mut r = 0f32; for c in text { r += match c { b' ' => 0.01, b',' => 2.0, b'.' | b'!' | b'?' | b'0'..=b'9' => 3.0, _ => 1.0 } } r }
/// get_signal_energy, con hw = 32
pub(super) fn get_signal_energy(signal: &[f32]) -> Vec<f32> {
    let (hw, n) = (32i64, signal.len() as i64);
    (0..n).map(|i| { let mut s = 0f32; for x in &signal[(i - hw).max(0) as usize..=(i + hw).min(n - 1) as usize] { s += x.abs() } s / (2 * hw + 1) as f32 }).collect()
}
fn timestamp_to_sample(t: i64, segment_t0: i64, n_samples: i32) -> i32 { let s = ((t - segment_t0) * WHISPER_SAMPLE_RATE as i64 / 100) as i32; s.min(n_samples - 1).max(0) }
fn sample_to_timestamp(i: i32, segment_t0: i64) -> i64 { 100 * i as i64 / WHISPER_SAMPLE_RATE as i64 + segment_t0 }

impl Contexto {
    /// whisper_exp_compute_token_level_timestamps, para el último segmento, con thold_pt = thold_ptsum = 0.01
    pub(super) fn token_level_timestamps(&mut self) {
        let (thold_pt, thold_ptsum) = (0.01f32, 0.01f32);
        let v = &self.m.vocab; let energy = &self.energy;
        let seg = self.result_all.last_mut().unwrap(); let (t0, t1) = (seg.t0, seg.t1); let tk = &mut seg.tokens;
        let n_samples = energy.len() as i32; if n_samples == 0 { return }
        let n = tk.len(); if n == 0 { return }
        if n == 1 { tk[0].t0 = t0; tk[0].t1 = t1; return }
        for j in 0..n {
            if j == 0 {
                if tk[0].id == v.beg { tk[0].t0 = t0; tk[0].t1 = t0; tk[1].t0 = t0; self.t_beg = t0; self.t_last = t0; self.tid_last = v.beg } else { tk[0].t0 = self.t_last }
            }
            let tt = self.t_beg + 2 * (tk[j].tid - v.beg) as i64;
            tk[j].vlen = voice_length(v.texto(tk[j].id));
            if tk[j].pt > thold_pt && tk[j].ptsum > thold_ptsum && tk[j].tid > self.tid_last && tt <= t1 {
                if j > 0 { tk[j - 1].t1 = tt }
                tk[j].t0 = tt; self.tid_last = tk[j].tid;
            }
        }
        tk[n - 2].t1 = t1; tk[n - 1].t0 = t1; tk[n - 1].t1 = t1; self.t_last = t1;
        // Los que no tienen tiempo se reparten el hueco según lo que duran al decirlos.
        let (mut p0, mut p1) = (0, 0);
        loop {
            while p1 < n && tk[p1].t1 < 0 { p1 += 1 }
            if p1 >= n { p1 -= 1 }
            if p1 > p0 {
                let mut psum = 0f64; for t in &tk[p0..=p1] { psum += t.vlen as f64 }
                let dt = (tk[p1].t1 - tk[p0].t0) as f64;
                for j in p0 + 1..=p1 { let ct = tk[j - 1].t0 as f64 + dt * tk[j - 1].vlen as f64 / psum; tk[j - 1].t1 = ct as i64; tk[j].t0 = ct as i64 }
            }
            p1 += 1; p0 = p1; if p1 >= n { break }
        }
        for j in 0..n - 1 {
            if tk[j].t1 < 0 { tk[j + 1].t0 = tk[j].t1 }
            if j > 0 && tk[j - 1].t1 > tk[j].t0 { tk[j].t0 = tk[j - 1].t1; tk[j].t1 = tk[j].t0.max(tk[j].t1) }
        }
        // VAD: se ensancha o se estrecha cada uno según la energía.
        let hw = WHISPER_SAMPLE_RATE / 8; let e = |k: i32| energy[k as usize];
        for j in 0..n {
            if tk[j].id >= v.eot { continue }
            let mut s0 = timestamp_to_sample(tk[j].t0, t0, n_samples); let s1 = timestamp_to_sample(tk[j].t1, t0, n_samples);
            let (ss0, ss1) = ((s0 - hw).max(0), (s1 + hw).min(n_samples));
            let mut sum = 0f32; let mut k = ss0; while k < ss1 { sum += e(k); k += 1 }
            let thold = (0.5 * sum as f64 / (ss1 - ss0) as f64) as f32;
            let mut k = s0;
            if e(k) > thold && j > 0 {
                while k > 0 && e(k) > thold { k -= 1 }
                tk[j].t0 = sample_to_timestamp(k, t0);
                if tk[j].t0 < tk[j - 1].t1 { tk[j].t0 = tk[j - 1].t1 } else { s0 = k }
            } else { while e(k) < thold && k < s1 { k += 1 } s0 = k; tk[j].t0 = sample_to_timestamp(k, t0) }
            let mut k = s1;
            if e(k) > thold {
                while k < n_samples - 1 && e(k) > thold { k += 1 }
                tk[j].t1 = sample_to_timestamp(k, t0);
                if j < n - 1 && tk[j].t1 > tk[j + 1].t0 { tk[j].t1 = tk[j + 1].t0 }
            } else { while e(k) < thold && k > s0 { k -= 1 } tk[j].t1 = sample_to_timestamp(k, t0) }
        }
    }

    /// whisper_exp_compute_token_level_timestamps_dtw: para los segmentos desde `i_segment`.
    pub(super) fn timestamps_dtw(&mut self, language: &str, i_segment: usize, seek: i32, n_frames: i32) -> R<()> {
        let v = &self.m.vocab; let n_audio_ctx = self.m.hp.n_audio_ctx;
        asegura(n_frames as usize <= n_audio_ctx * 2, "n_frames <= n_audio_ctx * 2")?;
        let mut tokens = vec![v.sot];
        if v.is_multilingual() { tokens.push(v.token_lang(lang_id(language))) }
        let sot_len = tokens.len(); let eot = v.eot;
        tokens.push(v.not);
        for s in &self.result_all[i_segment..] { tokens.extend(s.tokens.iter().map(|t| t.id).filter(|id| *id < eot)) }
        tokens.push(eot);
        self.kv_self.clear();
        let b = Lote::seguido(&tokens); self.kv_self.seq_rm(0, 0);
        asegura(self.decode(&b, true)?, "0")?;
        let Some(qks) = &self.qks else { return asegura(false, "state->aheads_cross_QKs != nullptr") };
        let n_audio_tokens = n_frames as usize / 2;
        asegura(n_audio_tokens <= qks.ne[1], "n_audio_tokens <= state->aheads_cross_QKs->ne[1]")?;
        let (n_tokens, n_heads) = (qks.ne[0], qks.ne[2]);
        let mut w = vec![0f32; n_tokens * n_audio_tokens * n_heads]; let q: &[f32] = qks.todo();
        for k in 0..n_heads { w[k * n_tokens * n_audio_tokens..][..n_tokens * n_audio_tokens].copy_from_slice(&q[k * n_tokens * n_audio_ctx..][..n_tokens * n_audio_tokens]) }
        let w = Tensor::de_f32([n_tokens, n_audio_tokens, n_heads, 1], &w).norm(1e-9)?;
        // Queda cabeza, símbolo, tiempo.
        let w = median_filter(&w.permuta([2, 1, 0, 3]).permuta([0, 2, 1, 3]), 7)?;
        let w = w.mean()?.scale(-1.0)?; let w = w.forma([w.ne[1], w.ne[2], 1, 1])?;
        let w = w.vista2(w.ne[0] - sot_len - 1, w.ne[1], w.nb[1], sot_len * 4);
        let mut last_v = 0; let (mut s, mut t) = (i_segment, 0);
        let segs = &mut self.result_all;
        for (v, time_index) in dtw_and_backtrace(&w)? { if v != last_v {
            last_v = v;
            while segs[s].tokens[t].id >= eot { t += 1; if t == segs[s].tokens.len() { s += 1; t = 0; if s == segs.len() { return asegura(false, "seg_i") } } }
            segs[s].tokens[t].t_dtw = (time_index * 2 + seek) as i64;
            t += 1; if t == segs[s].tokens.len() { s += 1; t = 0; if s == segs.len() { break } }
        } }
        Ok(())
    }
}
/// whisper_lang_id
pub(super) fn lang_id(x: &str) -> i32 { tablas::IDIOMAS.iter().position(|l| l.0 == x || l.1 == x).map_or(-1, |i| i as i32) }

fn median_filter(a: &Tensor, filter_width: usize) -> R<Tensor> {
    asegura(filter_width < a.ne[2], "filter_width < a->ne[2]")?;
    asegura(a.ne[2] > 1 && a.ne[3] == 1, "ggml_n_dims(a) == 3")?;
    let a = a.cont()?; let [n0, n1, n2, _] = a.ne; let x: &[f32] = a.todo();
    let mut y = vec![0f32; n0 * n1 * n2]; let h = (filter_width / 2) as i64; let mut f = vec![0f32; filter_width];
    for k in 0..n2 as i64 { for j in 0..n0 * n1 {
        for off in -h..=h { let i = k + off; let i = if i < 0 { -i } else if i >= n2 as i64 { 2 * (n2 as i64 - 1) - i } else { i }; f[(off + h) as usize] = x[i as usize * n0 * n1 + j] }
        f.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)); y[k as usize * n0 * n1 + j] = f[filter_width / 2];
    } }
    Ok(Tensor::de_f32(a.ne, &y))
}

/// dtw_and_backtrace: el camino más barato, como parejas (símbolo, tiempo).
fn dtw_and_backtrace(x: &Tensor) -> R<Vec<(i32, i32)>> {
    let (n, m) = (x.ne[0], x.ne[1]); asegura(m > 1, "ggml_n_dims(x) == 2")?;
    let a = n + 1; let mut cost = vec![f32::INFINITY; a * (m + 1)]; let mut trace = vec![-1i32; a * (m + 1)]; cost[0] = 0.0;
    for j in 1..=m { let f = x.fila::<f32>(j - 1, 0, 0); for i in 1..=n {
        let (c0, c1, c2) = (cost[i - 1 + (j - 1) * a], cost[i - 1 + j * a], cost[i + (j - 1) * a]);
        let (c, t) = if c0 < c1 && c0 < c2 { (c0, 0) } else if c1 < c0 && c1 < c2 { (c1, 1) } else { (c2, 2) };
        cost[i + j * a] = f[i - 1] + c; trace[i + j * a] = t;
    } }
    for i in 0..=m { trace[i * a] = 2 } for t in &mut trace[..=n] { *t = 1 }
    let (mut i, mut j) = (n, m); let mut r = vec![];
    while i > 0 || j > 0 {
        r.push((i as i32 - 1, j as i32 - 1));
        match trace[i + j * a] { 0 => { i -= 1; j -= 1 } 1 => i -= 1, 2 => j -= 1, _ => asegura(false, "0")? }
    }
    r.reverse(); Ok(r)
}
