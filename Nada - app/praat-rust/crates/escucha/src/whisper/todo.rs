// SPDX-License-Identifier: GPL-3.0-or-later AND MIT
//! whisper.cpp (MIT, Georgi Gerganov y otros; el modelo Silero en memoria, Anastasia Shchupak): whisper_vad, whisper_full y
//! whisper_full_with_state. Las opciones que Praat no toca están puestas con su valor de whisper_full_default_params.
use super::*;
use crate::silero::{carga_incluido, samples_to_cs, VadParams};
use praat_numeros::std_sort;

/// Lo que Praat cambia de whisper_full_params. `voraz`: WHISPER_SAMPLING_GREEDY en vez de BEAM_SEARCH; `language`: código, o `None` para detectarlo.
pub struct Params { pub voraz: bool, pub n_threads: usize, pub vad: Option<VadParams>, pub language: Option<&'static str> }

#[derive(Clone)]
struct Candidato { decoder_idx: usize, seek_delta: i32, has_ts: bool, seq: Secuencia }

fn cs_to_samples(cs: i64) -> i32 { (cs as f64 / 100.0).mul_add(WHISPER_SAMPLE_RATE as f64, 0.5) as i32 }

impl Contexto {
    /// whisper_full: 0 si ha ido bien.
    pub fn full(&mut self, params: &Params, samples: &[f32]) -> R<i32> {
        let Some(vp) = params.vad else { return self.full_with_state(params, samples) };
        let x = self.recorta(vp, samples)?;
        if x.is_empty() { self.result_all.clear(); return Ok(0) }
        self.full_with_state(params, &x)
    }
    /// whisper_vad: solo los trozos con voz, con 0.1 s de silencio entre ellos. (La tabla para volver al tiempo original no se usa en Praat.)
    fn recorta(&mut self, vp: VadParams, samples: &[f32]) -> R<Vec<f32>> {
        if self.vad.is_none() { self.vad = Some(carga_incluido()?) }
        let segs = self.vad.as_mut().unwrap().segmentos(vp, samples)?; if segs.is_empty() { return Ok(vec![]) }
        self.vad_segments.clear();
        let n_samples = samples.len() as i32; let overlap = (vp.samples_overlap * WHISPER_SAMPLE_RATE as f32) as i32; let silencio = (0.1 * WHISPER_SAMPLE_RATE as f64) as i32;
        let limites = |i: usize| (cs_to_samples(segs[i].0), (cs_to_samples(segs[i].1) + if i + 1 < segs.len() { overlap } else { 0 }).min(n_samples - 1));
        let total: i32 = (0..segs.len()).map(|i| { let (a, b) = limites(i); b - a }).sum::<i32>() + (segs.len() as i32 - 1) * silencio;
        let mut r = vec![0f32; total.max(0) as usize]; let mut o = 0i32;
        for (i, s) in segs.iter().enumerate() {
            let (a, b) = limites(i); let a = a.min(n_samples - 1); let largo = b - a; if largo <= 0 { continue }
            self.vad_segments.push(TrozoVad { orig_start: s.0, orig_end: s.1, vad_start: samples_to_cs(o), vad_end: samples_to_cs(o + largo) });
            r[o as usize..(o + largo) as usize].copy_from_slice(&samples[a as usize..b as usize]); o += largo;
            if i + 1 < segs.len() { o += silencio }
        }
        Ok(r)
    }

    /// whisper_lang_auto_detect_with_state con offset_ms = 0: el número del idioma, o negativo si falla.
    fn lang_auto_detect(&mut self) -> R<i32> {
        if 0 >= self.mel.n_len_org { return Ok(-2) }
        self.encode(0)?;
        self.kv_self.seq_rm(0, 0);
        if !self.decode(&Lote::seguido(&[self.m.vocab.sot]), false)? { return Ok(-7) }
        // g_lang es un std::map: van por orden de código.
        let mut ids: Vec<usize> = (0..tablas::IDIOMAS.len()).collect(); ids.sort_by_key(|i| tablas::IDIOMAS[*i].0);
        let mut l: Vec<(f32, i32)> = ids.iter().map(|&i| (self.logits[self.m.vocab.token_lang(i as i32) as usize], i as i32)).collect();
        std_sort(&mut l, |a, b| a.0 > b.0);
        Ok(l[0].1)
    }

    fn full_with_state(&mut self, params: &Params, samples: &[f32]) -> R<i32> {
        crate::ggml::pon_hilos(params.n_threads);
        self.result_all.clear();
        if !samples.is_empty() { self.mel = mel::log_mel_spectrogram(samples, &self.m.filtros, params.n_threads)? }
        let language = match params.language { Some(l) => l, None => {
            let id = self.lang_auto_detect()?; if id < 0 { return Ok(-3) }
            tablas::IDIOMAS[id as usize].0
        } };
        self.t_beg = 0; self.t_last = 0; self.tid_last = 0;
        if !samples.is_empty() { self.energy = tiempos::get_signal_energy(samples) }
        let (seek_start, seek_end, delta_min) = (0i32, self.mel.n_len_org, 10);
        if seek_end < seek_start + delta_min { return Ok(0) }   // demasiado corto
        let mut temperatures = vec![]; let mut t = 0f32; while t < 1.0f32 + 1e-6f32 { temperatures.push(t); t += 0.2 }
        // greedy.best_of y beam_search.beam_size; en cada estrategia, lo de la otra vale -1.
        let (best_of, beam_size) = if params.voraz { (5, 1) } else { (1, 5) };
        for j in 1..best_of.max(beam_size) { self.decoders[j].rng = muestreo::Mt19937::nuevo(j as u32) }
        self.prompt_past1.clear();   // no_context
        let (eot, beg, prev) = (self.m.vocab.eot, self.m.vocab.beg, self.m.vocab.prev);
        let n_text_ctx = self.m.hp.n_text_ctx; let max_prompt_ctx = n_text_ctx as i32 / 2;
        let mut prompt_init = vec![self.m.vocab.sot];
        if self.is_multilingual() { prompt_init.push(self.m.vocab.token_lang(tiempos::lang_id(language))); prompt_init.push(self.m.vocab.transcribe) }
        // Los primeros modelos «distil» no tienen marcas de tiempo.
        let no_timestamps = self.m.hp.n_text_layer == 2 && self.m.hp.n_vocab != 51866;
        if no_timestamps { prompt_init.push(self.m.vocab.not) }
        let mut seek = seek_start;
        while seek + delta_min < seek_end {
            self.encode(seek)?;
            // Si queda poco, mejor sin lo anterior.
            if seek > seek_start && seek + 500 >= seek_end { self.prompt_past1.clear() }
            let mut best = 0usize; let mut prompt: Vec<i32> = vec![];
            for (it, &t_cur) in temperatures.iter().enumerate() {
                let n_dec = if t_cur > 0.0 { best_of } else if params.voraz { 1 } else { beam_size };
                for d in &mut self.decoders[..n_dec] {
                    d.seq = Secuencia { avg_logprobs: f64::NEG_INFINITY, score: f64::NEG_INFINITY, ..Default::default() };
                    d.seek_delta = 100 * WHISPER_CHUNK_SIZE; d.failed = false; d.completed = false; d.has_ts = false;
                }
                prompt.clear();
                if t_cur < 0.5 && max_prompt_ctx > 0 && !self.prompt_past1.is_empty() {   // WHISPER_HISTORY_CONDITIONING_TEMP_CUTOFF
                    prompt.push(prev); let n = (max_prompt_ctx - 1).min(self.prompt_past1.len() as i32) as usize;
                    prompt.extend(&self.prompt_past1[self.prompt_past1.len() - n..]);
                }
                prompt.extend(&prompt_init);
                if self.kv_self_n_dec < n_dec {
                    let factor = if n_dec > 1 { n_dec + 2 } else { 1 };
                    self.kv_self = Cache::nuevo(self.m.hp.n_text_state, self.m.hp.n_text_layer, n_text_ctx.next_multiple_of(256) * factor); self.kv_self_n_dec = n_dec;
                }
                self.kv_self.clear();
                if !self.decode(&Lote::seguido(&prompt), false)? { return Ok(-8) }
                {
                    // Solo mira los primeros n_logits, pero el máximo es de todos.
                    let n = self.m.vocab.id_to_token.len(); let (mut lp, mut p) = (vec![0f32; n], vec![0f32; n]);
                    muestreo::compute_logprobs(&self.logits, n, &mut lp); muestreo::compute_probs(&self.logits, &lp, &mut p);
                    self.no_speech_prob = p[self.m.vocab.nosp as usize];
                }
                self.decoders[0].i_batch = prompt.len() - 1;
                muestreo::process_logits(&self.m, &self.logits, &mut self.decoders[0], no_timestamps, t_cur)?;
                for j in 1..n_dec {
                    self.kv_self.seq_cp(0, j as i32);
                    let (a, b) = self.decoders.split_at_mut(j);
                    b[0].probs.copy_from_slice(&a[0].probs); b[0].logits.copy_from_slice(&a[0].logits); b[0].logprobs.copy_from_slice(&a[0].logprobs);
                }
                let n_max = n_text_ctx as i32 / 2 - 4;
                for i in 0..n_max {
                    let mut cand: Vec<Candidato> = vec![];
                    for (j, d) in self.decoders[..n_dec].iter_mut().enumerate() {
                        if d.completed || d.failed { continue }
                        if params.voraz {
                            let t = muestreo::sample_token(&self.m, d, t_cur < 1e-6); d.seq.tokens.push(t); d.seq.sum_logprobs_all += t.plog as f64;
                        } else { for t in muestreo::sample_token_topk(&self.m, d, beam_size) {
                            let mut c = Candidato { decoder_idx: j, seek_delta: d.seek_delta, has_ts: d.has_ts, seq: d.seq.clone() };
                            c.seq.tokens.push(t); c.seq.sum_logprobs_all += t.plog as f64; cand.push(c);
                        } }
                    }
                    if !params.voraz {
                        std_sort(&mut cand, |a, b| if a.seq.sum_logprobs_all != b.seq.sum_logprobs_all { a.seq.sum_logprobs_all > b.seq.sum_logprobs_all } else { a.decoder_idx < b.decoder_idx });
                        let mut k = 0;
                        for j in 0..n_dec {
                            let d = &mut self.decoders[j]; if d.completed || d.failed { continue }
                            if k >= cand.len() { k = 0 }
                            let cur = &cand[k]; k += 1;
                            // whisper_sequence_tokens_equal
                            while cand.len() > k && cand[k].seq.tokens.len() == cur.seq.tokens.len() && cand[k].seq.tokens.iter().zip(&cur.seq.tokens).all(|(a, b)| a.id == b.id) && i > 0 { k += 1 }
                            d.seek_delta = cur.seek_delta; d.has_ts = cur.has_ts; d.seq = cur.seq.clone();
                            self.kv_self.seq_cp(cur.decoder_idx as i32, (WHISPER_MAX_DECODERS + j) as i32);
                        }
                        for j in 0..n_dec {
                            let d = &self.decoders[j]; if d.completed || d.failed { continue }
                            let (a, b) = (j as i32, (WHISPER_MAX_DECODERS + j) as i32);
                            self.kv_self.seq_rm(a, -1); self.kv_self.seq_cp(b, a); self.kv_self.seq_rm(b, -1);
                        }
                    }
                    // ¿Ha acabado alguno?
                    for d in &mut self.decoders[..n_dec] {
                        if d.completed || d.failed { continue }
                        let id = d.seq.tokens.last().unwrap().id;
                        if id > beg {
                            let nuevo = 2 * (id - beg);
                            if d.has_ts && d.seek_delta > nuevo && d.seq.result_len < i { d.failed = true; continue }
                            d.seek_delta = nuevo; d.seq.result_len = i + 1; d.has_ts = true;
                        }
                        let final_ = seek + d.seek_delta + delta_min >= seek_end;
                        if id == eot || (d.has_ts && final_) {
                            if d.seq.result_len == 0 && !no_timestamps { if final_ { d.seq.result_len = i + 1 } else { d.failed = true; continue } }
                            if no_timestamps { d.seq.result_len = i + 1; d.seek_delta = 100 * WHISPER_CHUNK_SIZE }
                            d.completed = true; continue
                        }
                        if self.m.n_loaded == 0 { d.seek_delta = 100 * WHISPER_CHUNK_SIZE; d.completed = true; continue }
                        // Se repite sin fin
                        if i == n_max - 1 && (d.seq.result_len == 0 || d.seek_delta < 100 * WHISPER_CHUNK_SIZE / 2) { d.failed = true }
                    }
                    if self.decoders[..n_dec].iter().all(|d| d.completed || d.failed) { break }
                    let mut b = Lote::default(); let n_past = prompt.len() as i32 + i;
                    for (j, d) in self.decoders[..n_dec].iter_mut().enumerate() {
                        if d.completed || d.failed { continue }
                        d.i_batch = b.token.len(); b.token.push(d.seq.tokens.last().unwrap().id); b.pos.push(n_past); b.seq_id.push(j as i32); b.logits.push(true);
                    }
                    if !self.decode(&b, false)? { return Ok(-9) }
                    // Praat los reparte entre hilos.
                    let (m, l) = (&self.m, &self.logits[..]);
                    std::thread::scope(|s| -> R<()> {
                        let h: Vec<_> = self.decoders[..n_dec].iter_mut().filter(|d| !(d.completed || d.failed)).map(|d| s.spawn(move || muestreo::process_logits(m, l, d, no_timestamps, t_cur))).collect();
                        for h in h { h.join().unwrap()? } Ok(())
                    })?;
                }
                // El mejor
                let mut best_score = f64::NEG_INFINITY;
                for (j, d) in self.decoders[..n_dec].iter_mut().enumerate() {
                    if d.failed { continue }
                    d.seq.tokens.truncate(d.seq.result_len as usize);
                    muestreo::sequence_score(&mut d.seq);
                    if d.seq.result_len > 32 && d.seq.entropy < 2.4f32 as f64 { d.failed = true; continue }
                    if best_score < d.seq.score { best_score = d.seq.score; best = j }
                }
                if it != temperatures.len() - 1 {
                    let d = &self.decoders[best];
                    if d.failed || (d.seq.avg_logprobs < -1.0 && self.no_speech_prob < 0.6) { continue }
                }
                break
            }
            // Se guarda lo que ha salido, un segmento por cada par de marcas de tiempo.
            let mut seek_delta = self.decoders[best].seek_delta; let result_len = self.decoders[best].seq.result_len;
            let tokens_cur = self.decoders[best].seq.tokens.clone();
            let n_antes = self.result_all.len();
            let is_no_speech = self.no_speech_prob > 0.6 && self.decoders[best].seq.avg_logprobs < -1.0;
            self.prompt_past1.clear();
            if prompt.first() == Some(&prev) { self.prompt_past1.extend(&prompt[1..prompt.len() - prompt_init.len()]) }
            if !is_no_speech { self.prompt_past1.extend(tokens_cur[..result_len as usize].iter().map(|t| t.id)) }
            if !tokens_cur.is_empty() && self.m.n_loaded > 0 && !is_no_speech {
                let marca = |t: &Token| (seek + 2 * (t.tid - beg)) as i64;
                let (mut i0, mut t0, mut hay) = (0, marca(&tokens_cur[0]), false);
                let mut i = 0usize;
                while i < tokens_cur.len() {
                    let t = &tokens_cur[i];
                    if t.id < eot { hay |= !self.m.vocab.texto(t.id).is_empty() }
                    if t.id > beg {
                        let t1 = marca(t);
                        if hay { self.result_all.push(Segmento { t0, t1, tokens: tokens_cur[i0..=i].to_vec() }); self.token_level_timestamps() }
                        hay = false;
                        while i < tokens_cur.len() && tokens_cur[i].id > beg { i += 1 }
                        t0 = t1; i0 = i; continue
                    }
                    i += 1;
                }
                if hay { self.result_all.push(Segmento { t0, t1: (seek + seek_delta) as i64, tokens: tokens_cur[i0..].to_vec() }); self.token_level_timestamps() }
            }
            if self.result_all.len() > n_antes { self.timestamps_dtw(language, n_antes, seek, (WHISPER_CHUNK_SIZE * 100).min(seek_delta).min(seek_end - seek))? }
            let n = tokens_cur.len();
            if n > 1 && tokens_cur[n - 2].id < beg && tokens_cur[n - 1].id > beg { seek_delta = (seek_end - seek).min(WHISPER_CHUNK_SIZE * 100) }
            seek += seek_delta;
        }
        Ok(0)
    }
}
