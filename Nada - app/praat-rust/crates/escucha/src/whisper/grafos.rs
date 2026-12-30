// SPDX-License-Identifier: MIT
//! whisper.cpp (MIT, Georgi Gerganov y otros): whisper_build_graph_conv, _encoder, _cross y _decoder, con whisper_encode_internal y
//! whisper_decode_internal. Cada operación se calcula al pedirla, en el orden del grafo.
use super::*;

impl Modelo {
    fn p(&self, n: &str) -> &Tensor { &self.t[n] }
    /// norm, por el peso y más el sesgo
    fn ln(&self, x: &Tensor, n: &str) -> R<Tensor> { x.norm(EPS)?.mul(self.p(&format!("{n}.weight")))?.add(self.p(&format!("{n}.bias"))) }
    fn lineal(&self, x: &Tensor, n: &str) -> R<Tensor> { self.p(&format!("{n}.weight")).mul_mat(x)?.add(self.p(&format!("{n}.bias"))) }
    /// La parte de cada bloque que va después de la atención.
    fn mlp(&self, x: &Tensor, n: &str) -> R<Tensor> { let y = self.lineal(&self.ln(x, &format!("{n}.mlp_ln"))?, &format!("{n}.mlp.0"))?.gelu()?; self.lineal(&y, &format!("{n}.mlp.2"))?.add(x) }
}
/// ggml_cont_2d
fn cont_2d(x: &Tensor, a: usize, b: usize) -> R<Tensor> { x.cont()?.forma([a, b, 1, 1]) }

impl Contexto {
    /// whisper_encode_internal: del espectrograma, desde el cuadro `mel_offset`, a la memoria de la atención cruzada.
    pub(super) fn encode(&mut self, mel_offset: i32) -> R<()> {
        let m = &self.m; let hp = &m.hp; let n_ctx = hp.n_audio_ctx;
        // whisper_build_graph_conv
        let inp = &self.mel; let mut dst = vec![0f32; 2 * n_ctx * hp.n_mels];
        asegura(inp.n_mel <= hp.n_mels, "mel_inp.n_mel == wctx.model.hparams.n_mels")?;
        let (i0, i1) = ((mel_offset as usize).min(inp.n_len), (mel_offset as usize + 2 * n_ctx).min(inp.n_len));
        for j in 0..inp.n_mel { dst[j * 2 * n_ctx..][..i1 - i0].copy_from_slice(&inp.data[j * inp.n_len + i0..j * inp.n_len + i1]) }
        let mel = Tensor::de_f32([2 * n_ctx, hp.n_mels, 1, 1], &dst);
        let cur = m.p("encoder.conv1.weight").conv_1d_ph(&mel, 1, 1)?.add(m.p("encoder.conv1.bias"))?.gelu()?;
        let conv = m.p("encoder.conv2.weight").conv_1d_ph(&cur, 2, 1)?.add(m.p("encoder.conv2.bias"))?.gelu()?;
        // whisper_build_graph_encoder
        let (n_state, n_head) = (hp.n_audio_state, hp.n_audio_head); let n_state_head = n_state / n_head;
        let KQscale = 1.0 / (n_state_head as f32).sqrt();
        let mut inpL = m.p("encoder.positional_embedding").add(&conv.t().cont()?)?;
        for il in 0..hp.n_audio_layer {
            let b = format!("encoder.blocks.{il}");
            let cur = m.ln(&inpL, &format!("{b}.attn_ln"))?;
            let q = m.lineal(&cur, &format!("{b}.attn.query"))?;
            let k = m.p(&format!("{b}.attn.key.weight")).mul_mat(&cur)?;
            let v = m.lineal(&cur, &format!("{b}.attn.value"))?;
            let f = [n_state_head, n_head, n_ctx, 1];
            let q = q.forma(f)?.permuta([0, 2, 1, 3]);
            let k = k.forma(f)?.cast(Tipo::F16)?.permuta([0, 2, 1, 3]);
            let kq = k.mul_mat(&q)?.soft_max(None, KQscale)?;
            let v = v.forma(f)?.permuta([1, 2, 0, 3]).cast(Tipo::F16)?;
            let cur = cont_2d(&v.mul_mat(&kq)?.permuta([0, 2, 1, 3]), n_state, n_ctx)?;
            let cur = m.lineal(&cur, &format!("{b}.attn.out"))?.add(&inpL)?;
            inpL = m.mlp(&cur, &b)?;
        }
        let enc = m.ln(&inpL, "encoder.ln_post")?;
        // whisper_build_graph_cross
        let Kscale = (n_state_head as f32 as f64).powf(-0.25) as f32;
        for il in 0..hp.n_text_layer {
            let b = format!("decoder.blocks.{il}.cross_attn");
            let k = m.p(&format!("{b}.key.weight")).mul_mat(&enc)?.scale(Kscale)?;
            let v = m.lineal(&enc, &format!("{b}.value"))?.forma([n_state, n_ctx, 1, 1])?.t();
            let kv = &self.kv_cross;
            k.cpy(&kv.k.vista1(n_state * n_ctx, 2 * n_state * il * n_ctx))?;
            v.cpy(&kv.v.vista2(n_ctx, n_state, n_ctx * 2, il * n_ctx * 2 * n_state))?;
        }
        Ok(())
    }

    /// whisper_decode_internal; false si los símbolos no caben en la memoria. Con `guarda`, deja en `qks` la atención de las cabezas elegidas.
    pub(super) fn decode(&mut self, batch: &Lote, guarda: bool) -> R<bool> {
        let n_tokens = batch.token.len();
        if !self.kv_self.find_slot(batch) { return Ok(false) }
        self.kv_self.n = self.kv_self.size.min(self.kv_self.cell_max().max(1));
        let m = &self.m; let hp = &m.hp; let kv = &self.kv_self;
        let (n_ctx, n_state, n_head, n_audio_ctx, n_kv, kv_head) = (kv.size, hp.n_text_state, hp.n_text_head, hp.n_audio_ctx, kv.n, kv.head);
        let n_state_head = n_state / n_head;
        let KQscale = (n_state_head as f32 as f64).powf(-0.25) as f32;
        let mut mascara = vec![0f32; n_kv * n_tokens];
        for j in 0..n_tokens { for i in 0..n_kv { let c = &kv.cells[i]; if !c.1.contains(&batch.seq_id[j]) || c.0 > batch.pos[j] { mascara[j * n_kv + i] = f32::NEG_INFINITY } } }
        let KQ_mask = Tensor::de_f32([n_kv, n_tokens, 1, 1], &mascara);
        let mut inpL = m.p("decoder.token_embedding.weight").get_rows(&Tensor::de_i32(&batch.token))?.add(&m.p("decoder.positional_embedding").get_rows(&Tensor::de_i32(&batch.pos))?)?;
        let mut qks: Option<Tensor> = None;
        let f = [n_state_head, n_head, n_tokens, 1];
        for il in 0..hp.n_text_layer {
            let b = format!("decoder.blocks.{il}");
            // Atención a los símbolos anteriores
            let cur = m.ln(&inpL, &format!("{b}.attn_ln"))?;
            let q = m.lineal(&cur, &format!("{b}.attn.query"))?.scale(KQscale)?;
            let k = m.p(&format!("{b}.attn.key.weight")).mul_mat(&cur)?.scale(KQscale)?;
            let v = m.lineal(&cur, &format!("{b}.attn.value"))?.forma([n_state, n_tokens, 1, 1])?.t();
            k.cpy(&kv.k.vista1(n_tokens * n_state, 2 * n_state * (il * n_ctx + kv_head)))?;
            v.cpy(&kv.v.vista2(n_tokens, n_state, n_ctx * 2, il * n_ctx * 2 * n_state + kv_head * 2))?;
            let q = q.forma(f)?.permuta([0, 2, 1, 3]);
            let k = kv.k.vista3(n_state_head, n_kv, n_head, 2 * n_state, 2 * n_state_head, 2 * n_state * n_ctx * il);
            let kq = k.mul_mat(&q)?.soft_max(Some(&KQ_mask), 1.0)?;
            let v = kv.v.vista3(n_kv, n_state_head, n_head, n_ctx * 2, n_ctx * 2 * n_state_head, n_ctx * 2 * n_state * il);
            let cur = cont_2d(&v.mul_mat(&kq)?.permuta([0, 2, 1, 3]), n_state, n_tokens)?;
            let inpCA = m.lineal(&cur, &format!("{b}.attn.out"))?.add(&inpL)?;
            // Atención al sonido
            let cur = m.ln(&inpCA, &format!("{b}.cross_attn_ln"))?;
            let q = m.lineal(&cur, &format!("{b}.cross_attn.query"))?.forma(f)?.permuta([0, 2, 1, 3]);
            let c = &self.kv_cross;
            let k = c.k.vista3(n_state_head, n_audio_ctx, n_head, 2 * n_state, 2 * n_state_head, 2 * n_state * n_audio_ctx * il);
            let v = c.v.vista3(n_audio_ctx, n_state_head, n_head, n_audio_ctx * 2, n_audio_ctx * 2 * n_state_head, n_audio_ctx * 2 * n_state * il);
            let kq = k.mul_mat(&q)?.soft_max(None, KQscale)?;
            // Praat calcula esto en todas las vueltas; solo se usa cuando se guarda.
            if let (true, Some(masc)) = (guarda, &self.mascaras[il]) {
                let x = masc.mul_mat(&kq.forma([kq.ne[0] * kq.ne[1], kq.ne[2], 1, 1])?.t().cont()?)?.t().cont()?.forma([kq.ne[0], kq.ne[1], masc.ne[1], 1])?;
                qks = Some(match qks { None => x, Some(y) => y.concat(&x, 2)? });
            }
            let cur = cont_2d(&v.mul_mat(&kq)?.permuta([0, 2, 1, 3]), n_state, n_tokens)?;
            let cur = m.lineal(&cur, &format!("{b}.cross_attn.out"))?.add(&inpCA)?;
            inpL = m.mlp(&cur, &b)?;
        }
        let cur = m.ln(&inpL, "decoder.ln")?;
        let n_vocab = hp.n_vocab as usize;
        // De los símbolos que no piden salida quedan los números de la vez anterior, como en Praat.
        self.logits.resize(n_tokens * n_vocab, 0.0);
        let te = m.p("decoder.token_embedding.weight");
        for i in (0..n_tokens).filter(|i| batch.logits[*i]) {
            let y = te.mul_mat(&cur.vista2(cur.ne[0], 1, cur.nb[1], i * cur.nb[1]))?;
            self.logits[n_vocab * i..][..n_vocab].copy_from_slice(y.todo());
        }
        if guarda { self.qks = match qks { Some(x) => Some(x.t().cont()?), None => None } }
        Ok(true)
    }
}
