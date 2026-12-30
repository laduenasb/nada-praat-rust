// SPDX-License-Identifier: GPL-3.0-or-later AND MIT
//! external/whispercpp/ops.cpp, unary-ops.cpp, binary-ops.cpp y ggml-cpu.cpp: las operaciones que usan whisper.cpp y diarize.cpp,
//! con las comprobaciones que hace ggml.cpp al pedirlas (MIT, The ggml authors).
use super::cuantizados::*;
use super::nucleos::*;
use super::{afirma, Tensor, Tipo};
use praat_melder::R;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// n_threads: ggml reparte filas enteras, así que el resultado no depende de cuántos hilos haya.
static HILOS: AtomicUsize = AtomicUsize::new(4);
pub fn pon_hilos(n: usize) { HILOS.store(n.max(1), Relaxed) }
/// Reparte 0..n entre los hilos cuando hay trabajo de sobra.
fn reparte(n: usize, trabajo: usize, f: impl Fn(usize) + Sync) {
    let h = HILOS.load(Relaxed).min(n).min(trabajo >> 19);
    if h <= 1 { for i in 0..n { f(i) } return }
    let (k, trozo) = (AtomicUsize::new(0), (n / (4 * h)).max(1));
    let corre = || loop { let a = k.fetch_add(trozo, Relaxed); if a >= n { break } for i in a..(a + trozo).min(n) { f(i) } };
    std::thread::scope(|s| { for _ in 1..h { s.spawn(corre); } corre() })
}
fn indices(ne: [usize; 4]) -> impl Iterator<Item = [usize; 3]> { (0..ne[3]).flat_map(move |i3| (0..ne[2]).flat_map(move |i2| (0..ne[1]).map(move |i1| [i1, i2, i3]))) }

impl Tensor {
    /// Una operación de cada fila de números sobre un tensor nuevo de la misma forma.
    fn filas_a(&self, f: impl Fn(&mut [f32], &[f32]) + Sync, coste: usize) -> R<Tensor> {
        afirma(self.tipo == Tipo::F32 && self.nb[0] == 4, "nb00 == sizeof(src0_t)")?;
        let d = Tensor::nuevo(Tipo::F32, self.ne); let [_, n1, n2, _] = self.ne;
        reparte(self.filas(), self.n() * coste, |r| { let (i1, i2, i3) = (r % n1, r / n1 % n2, r / n1 / n2); f(d.fila_mut(i1, i2, i3), self.fila(i1, i2, i3)) });
        Ok(d)
    }
    pub fn abs(&self) -> R<Tensor> { self.filas_a(|y, x| for (y, x) in y.iter_mut().zip(x) { *y = x.abs() }, 1) }
    pub fn relu(&self) -> R<Tensor> { self.filas_a(|y, x| for (y, &x) in y.iter_mut().zip(x) { *y = if x > 0.0 { x } else { 0.0 } }, 1) }
    pub fn sqrt(&self) -> R<Tensor> { self.filas_a(|y, x| for (y, x) in y.iter_mut().zip(x) { *y = x.sqrt() }, 4) }
    pub fn tanh(&self) -> R<Tensor> { self.filas_a(|y, x| for (y, x) in y.iter_mut().zip(x) { *y = tanhf(*x) }, 16) }
    pub fn sigmoid(&self) -> R<Tensor> { self.filas_a(|y, x| for (y, x) in y.iter_mut().zip(x) { *y = 1.0 / (1.0 + expf(-x)) }, 16) }
    pub fn gelu(&self) -> R<Tensor> { self.filas_a(gelu, 4) }
    pub fn leaky_relu(&self, ns: f32) -> R<Tensor> { self.filas_a(|y, x| leaky_relu(y, x, ns), 1) }
    pub fn scale(&self, s: f32) -> R<Tensor> { self.filas_a(|y, x| for (y, x) in y.iter_mut().zip(x) { *y = x * s }, 1) }
    /// ggml_norm
    pub fn norm(&self, eps: f32) -> R<Tensor> {
        self.filas_a(|y, x| { let media = suma(x) / x.len() as f32; let v = cvar(y, x, media) as f32; escala(y, 1.0 / (v + eps).sqrt()) }, 4)
    }
    /// ggml_soft_max_ext, sin sesgo ALiBi (max_bias = 0).
    pub fn soft_max(&self, mascara: Option<&Tensor>, scale: f32) -> R<Tensor> {
        afirma(self.tipo == Tipo::F32 && self.nb[0] == 4, "nb00 == sizeof(float)")?;
        if let Some(m) = mascara { afirma(m.ne[0] == self.ne[0] && m.ne[1] >= self.ne[1] && self.ne[2] % m.ne[2] == 0 && self.ne[3] % m.ne[3] == 0, "mask->ne[0] == a->ne[0]")? }
        let d = Tensor::nuevo(Tipo::F32, self.ne); let [_, n1, n2, _] = self.ne;
        reparte(self.filas(), self.n() * 8, |r| {
            let (i1, i2, i3) = (r % n1, r / n1 % n2, r / n1 / n2);
            let mut w: Vec<f32> = self.fila::<f32>(i1, i2, i3).iter().map(|x| x * scale).collect();
            if let Some(m) = mascara {
                let (j2, j3) = (i2 % m.ne[2], i3 % m.ne[3]);
                if m.tipo == Tipo::F16 { for (w, m) in w.iter_mut().zip(m.fila::<u16>(i1, j2, j3)) { *w += f16_a_f32(*m) } } else { for (w, m) in w.iter_mut().zip(m.fila::<f32>(i1, j2, j3)) { *w += m } }
            }
            let y = d.fila_mut(i1, i2, i3);
            let s = soft_max(y, &w, maximo(&w));
            escala(y, (1.0 / s) as f32);
        });
        Ok(d)
    }
    fn binaria(&self, b: &Tensor, f: impl Fn(f32, f32) -> f32 + Sync) -> R<Tensor> {
        afirma((0..4).all(|i| b.ne[i] > 0 && self.ne[i] % b.ne[i] == 0), "ggml_can_repeat(b, a)")?;
        afirma(b.tipo == Tipo::F32, "src1->type == GGML_TYPE_F32")?;
        let d = Tensor::nuevo(Tipo::F32, self.ne); let [n0, n1, n2, _] = self.ne;
        afirma(self.tipo == Tipo::F32 && self.nb[0] == 4, "nb00 == sizeof(src0_t)")?;
        reparte(self.filas(), self.n(), |r| {
            let (i1, i2, i3) = (r % n1, r / n1 % n2, r / n1 / n2);
            let (x, y) = (self.fila::<f32>(i1, i2, i3), d.fila_mut::<f32>(i1, i2, i3));
            let (j1, j2, j3) = (i1 % b.ne[1], i2 % b.ne[2], i3 % b.ne[3]);
            if b.nb[0] == 4 && b.ne[0] == n0 { let z = b.fila::<f32>(j1, j2, j3); for i in 0..n0 { y[i] = f(x[i], z[i]) } }
            else { for i in 0..n0 { y[i] = f(x[i], unsafe { *(b.ptr([i % b.ne[0], j1, j2, j3]) as *const f32) }) } }
        });
        Ok(d)
    }
    pub fn add(&self, b: &Tensor) -> R<Tensor> { self.binaria(b, |a, b| a + b) }
    pub fn mul(&self, b: &Tensor) -> R<Tensor> { self.binaria(b, |a, b| a * b) }

    /// ggml_mul_mat: cada fila de `a` (self) por cada fila de `b`.
    pub fn mul_mat(&self, b: &Tensor) -> R<Tensor> {
        let a = self;
        afirma(a.ne[0] == b.ne[0] && b.ne[2] % a.ne[2] == 0 && b.ne[3] % a.ne[3] == 0, "ggml_can_mul_mat(a, b)")?;
        afirma(a.nb[0] <= a.nb[1], "!ggml_is_transposed(a)")?;
        afirma(a.nb[0] == a.tipo.octetos(), "nb00 == ggml_type_size(src0->type)")?;
        afirma(b.nb[0] == b.tipo.octetos(), "nb10 == ggml_type_size(src1->type)")?;
        let (vt, dot) = producto_de(a.tipo)?;
        let convertido; let mut b = b;
        if b.tipo != vt {
            afirma(b.tipo == Tipo::F32, "src1->type == GGML_TYPE_F32")?;
            let c = Tensor::nuevo(vt, b.ne);
            for [i1, i2, i3] in indices(b.ne) { cuantiza(vt, b.fila::<f32>(i1, i2, i3), unsafe { std::slice::from_raw_parts_mut(c.ptr([0, i1, i2, i3]), vt.fila(b.ne[0])) }) }
            convertido = c; b = &convertido;
        }
        let n = a.ne[0]; let ne = [a.ne[1], b.ne[1], b.ne[2], b.ne[3]];
        let d = Tensor::nuevo(Tipo::F32, ne);
        let (la, lb) = (a.tipo.fila(n), vt.fila(n));
        let una = |i0: usize, i1: usize, i2: usize, i3: usize| {
            // SAFETY: las medidas se han comprobado arriba.
            let (x, y) = unsafe { (std::slice::from_raw_parts(a.ptr([0, i0, i2 % a.ne[2], i3 % a.ne[3]]), la), std::slice::from_raw_parts(b.ptr([0, i1, i2, i3]), lb)) };
            dot(n, x, y)
        };
        let filas = ne[1] * ne[2] * ne[3]; let coste = n * ne[0] * filas;
        if filas >= ne[0] || filas >= 16 {
            reparte(filas, coste, |r| {
                let (i1, i2, i3) = (r % ne[1], r / ne[1] % ne[2], r / ne[1] / ne[2]);
                for (i0, v) in d.fila_mut::<f32>(i1, i2, i3).iter_mut().enumerate() { *v = una(i0, i1, i2, i3) }
            });
        } else {
            reparte(ne[0], coste, |i0| for r in 0..filas { let (i1, i2, i3) = (r % ne[1], r / ne[1] % ne[2], r / ne[1] / ne[2]); unsafe { *(d.ptr([i0, i1, i2, i3]) as *mut f32) = una(i0, i1, i2, i3) } });
        }
        Ok(d)
    }
    /// ggml_im2col: `self` es el núcleo.
    #[allow(clippy::too_many_arguments)]
    fn im2col(&self, b: &Tensor, s0: usize, s1: usize, p0: usize, p1: usize, d0: usize, d1: usize, dos: bool, tipo: Tipo) -> R<Tensor> {
        let a = self;
        if dos { afirma(a.ne[2] == b.ne[2], "a->ne[2] == b->ne[2]")? } else { afirma(b.ne[1] == a.ne[1], "b->ne[1] == a->ne[1]")?; afirma(b.ne[3] == 1, "b->ne[3] == 1")? }
        let sale = |ins: usize, ks: usize, s: usize, p: usize, d: usize| (ins as i64 + 2 * p as i64 - d as i64 * (ks as i64 - 1) - 1) / s as i64 + 1;
        let (oh, ow) = (if dos { sale(b.ne[1], a.ne[1], s1, p1, d1) } else { 0 }, sale(b.ne[0], a.ne[0], s0, p0, d0));
        afirma(!dos || oh > 0, "(!is_2D || OH > 0) && \"b too small compared to a\"")?;
        afirma(ow > 0, "(OW > 0) && \"b too small compared to a\"")?;
        afirma(b.tipo == Tipo::F32 && b.nb[0] == 4, "nb10 == sizeof(float)")?;
        let ow = ow as usize;
        let (n, ic, ih, iw, kh, kw, oh, k) = if dos { (b.ne[3], b.ne[2], b.ne[1], b.ne[0], a.ne[1], a.ne[0], oh as usize, a.ne[0] * a.ne[1] * a.ne[2]) } else { (b.ne[2], b.ne[1], 1, b.ne[0], 1, a.ne[0], 1, a.ne[0] * a.ne[1]) };
        let d = Tensor::nuevo(tipo, if dos { [k, ow, oh, n] } else { [k, ow, b.ne[2], 1] });
        let media: Vec<u16>;
        // Los números se pasan antes a 16 bits: cada uno sale igual, y se convierte una sola vez.
        let fuente = |i: usize, c: usize| unsafe { std::slice::from_raw_parts((if dos { b.ptr([0, 0, c, i]) } else { b.ptr([0, c, i, 0]) }) as *const f32, ih * iw) };
        if tipo == Tipo::F16 { let mut m = vec![0; n * ic * ih * iw]; for i in 0..n { for c in 0..ic { let j = (i * ic + c) * ih * iw; f32_a_f16_fila(fuente(i, c), &mut m[j..j + ih * iw]) } } media = m } else { media = vec![] }
        reparte(n * oh * ow, d.n(), |r| {
            let (i, ioh, iow) = (r / ow / oh, r / ow % oh, r % ow);
            for c in 0..ic { for y in 0..kh {
                let iih = (ioh * s1 + y * d1).wrapping_sub(p1); let q = r * k + (c * kh + y) * kw;
                // SAFETY: r < n*oh*ow y q + kw <= d.n(); cada r escribe en su fila.
                unsafe {
                    if tipo == Tipo::F16 {
                        let sale = std::slice::from_raw_parts_mut((d.ptr([0; 4]) as *mut u16).add(q), kw);
                        if iih >= ih { sale.fill(0); continue }
                        let f = ((i * ic + c) * ih + iih) * iw; let f = &media[f..f + iw];
                        for (x, v) in sale.iter_mut().enumerate() { *v = f.get((iow * s0 + x * d0).wrapping_sub(p0)).copied().unwrap_or(0) }
                    } else {
                        let sale = std::slice::from_raw_parts_mut((d.ptr([0; 4]) as *mut f32).add(q), kw);
                        if iih >= ih { sale.fill(0.0); continue }
                        let f = &fuente(i, c)[iih * iw..(iih + 1) * iw];
                        for (x, v) in sale.iter_mut().enumerate() { *v = f.get((iow * s0 + x * d0).wrapping_sub(p0)).copied().unwrap_or(0.0) }
                    }
                }
            } }
        });
        Ok(d)
    }
    /// ggml_conv_1d: `self` es el núcleo.
    pub fn conv_1d(&self, b: &Tensor, s0: usize, p0: usize, d0: usize) -> R<Tensor> {
        // Salta en un hilo de ggml, así que Praat se cierra (p. ej. con un modelo de Whisper entero en 32 bits).
        afirma(self.tipo == Tipo::F16, "src0->type == GGML_TYPE_F16")?;
        let c = self.im2col(b, s0, 0, p0, 0, d0, 0, false, Tipo::F16)?;
        c.forma([c.ne[0], c.ne[1] * c.ne[2], 1, 1])?.mul_mat(&self.forma([self.ne[0] * self.ne[1], self.ne[2], 1, 1])?)?.forma([c.ne[1], self.ne[2], c.ne[2], 1])
    }
    /// ggml_conv_1d_f32, de diarize.cpp: sin pasar por 16 bits.
    pub fn conv_1d_f32(&self, b: &Tensor, s0: usize, p0: usize, d0: usize) -> R<Tensor> {
        let c = self.im2col(b, s0, 0, p0, 0, d0, 0, false, Tipo::F32)?;
        c.forma([c.ne[0], c.ne[2] * c.ne[1], 1, 1])?.mul_mat(&self.forma([self.ne[0] * self.ne[1], self.ne[2], 1, 1])?)?.forma([c.ne[1], self.ne[2], c.ne[2], 1])
    }
    /// ggml_conv_1d_ph
    pub fn conv_1d_ph(&self, b: &Tensor, s: usize, d: usize) -> R<Tensor> { self.conv_1d(b, s, self.ne[0] / 2, d) }
    /// ggml_conv_2d, con el mismo paso y relleno en las dos direcciones y sin dilatación.
    pub fn conv_2d(&self, b: &Tensor, s: usize, p: usize) -> R<Tensor> {
        let c = self.im2col(b, s, s, p, p, 1, 1, true, self.tipo)?;
        let r = c.forma([c.ne[0], c.ne[1] * c.ne[2] * c.ne[3], 1, 1])?.mul_mat(&self.forma([self.ne[0] * self.ne[1] * self.ne[2], self.ne[3], 1, 1])?)?;
        r.forma([c.ne[1], c.ne[2], c.ne[3], self.ne[3]])?.permuta([0, 1, 3, 2]).cont()
    }
    /// ggml_pool_1d con GGML_OP_POOL_MAX
    pub fn pool_1d_max(&self, k0: usize, s0: usize, p0: usize) -> R<Tensor> {
        let n = (self.ne[0] as f32 + 2.0 * p0 as f32 - k0 as f32) / s0 as f32 + 1.0;
        afirma(n as i64 > 0, "ne[0] > 0")?;
        let d = Tensor::nuevo(Tipo::F32, [n as usize, self.ne[1], self.ne[2], self.ne[3]]);
        for [i1, i2, i3] in indices(self.ne) {
            let x = self.fila::<f32>(i1, i2, i3);
            for (i, v) in d.fila_mut::<f32>(i1, i2, i3).iter_mut().enumerate() {
                *v = -f32::MAX;
                for k in 0..k0 { if let Some(&x) = x.get((i * s0 + k).wrapping_sub(p0)) { if *v < x { *v = x } } }
            }
        }
        Ok(d)
    }
    /// ggml_pad_reflect_1d
    pub fn pad_reflect_1d(&self, p0: usize, p1: usize) -> R<Tensor> {
        afirma(p0 < self.ne[0], "p0 < a->ne[0]")?; afirma(p1 < self.ne[0], "p1 < a->ne[0]")?;
        let n = self.ne[0]; let d = Tensor::nuevo(Tipo::F32, [n + p0 + p1, self.ne[1], self.ne[2], self.ne[3]]);
        for [i1, i2, i3] in indices(self.ne) {
            let y = d.fila_mut::<f32>(i1, i2, i3); y[p0..p0 + n].copy_from_slice(self.fila(i1, i2, i3));
            for i in 1..=p0 { y[p0 - i] = y[p0 + i] }
            let r = n + p0 - 1; for i in 1..=p1 { y[r + i] = y[r - i] }
        }
        Ok(d)
    }
    /// ggml_mean
    pub fn mean(&self) -> R<Tensor> {
        let d = Tensor::nuevo(Tipo::F32, [1, self.ne[1], self.ne[2], self.ne[3]]);
        for [i1, i2, i3] in indices(self.ne) { d.fila_mut::<f32>(i1, i2, i3)[0] = suma(self.fila(i1, i2, i3)) / self.ne[0] as f32 }
        Ok(d)
    }
    /// ggml_concat
    pub fn concat(&self, b: &Tensor, dim: usize) -> R<Tensor> {
        afirma((0..4).all(|i| i == dim || self.ne[i] == b.ne[i]), "a->ne[d] == b->ne[d]")?;
        let mut ne = self.ne; ne[dim] += b.ne[dim];
        let d = Tensor::nuevo(self.tipo, ne);
        let mut o = [0; 4]; o[dim] = self.ne[dim];
        for [i1, i2, i3] in indices(ne) { for i0 in 0..ne[0] {
            let i = [i0, i1, i2, i3];
            let p = if (0..4).all(|k| i[k] < self.ne[k]) { self.ptr(i) } else { b.ptr(std::array::from_fn(|k| i[k] - o[k])) };
            unsafe { *(d.ptr(i) as *mut f32) = *(p as *const f32) }
        } }
        Ok(d)
    }
    /// ggml_get_rows
    pub fn get_rows(&self, b: &Tensor) -> R<Tensor> {
        afirma(self.ne[2] == b.ne[1], "a->ne[2] == b->ne[1]")?; afirma(b.ne[3] == 1 && b.tipo == Tipo::I32, "b->type == GGML_TYPE_I32")?;
        let d = Tensor::nuevo(Tipo::F32, [self.ne[0], b.ne[0], b.ne[1], b.ne[2]]);
        for i2 in 0..b.ne[2] { for i1 in 0..b.ne[1] { for i0 in 0..b.ne[0] {
            let i = unsafe { *(b.ptr([i0, i1, i2, 0]) as *const i32) };
            afirma(i >= 0 && (i as usize) < self.ne[1], "i01 >= 0 && i01 < ne01")?;
            a_f32(self.tipo, unsafe { std::slice::from_raw_parts(self.ptr([0, i as usize, i1, i2]), self.tipo.fila(self.ne[0])) }, d.fila_mut(i0, i1, i2))?;
        } } }
        Ok(d)
    }
    /// ggml_cpy: escribe en la memoria de `d`, en el orden de los elementos.
    pub fn cpy(&self, d: &Tensor) -> R<Tensor> {
        afirma(self.n() == d.n(), "ggml_nelements(a) == ggml_nelements(b)")?;
        if self.tipo == d.tipo && self.contiguo() && d.contiguo() { d.octetos_mut().copy_from_slice(self.todo()); return Ok(d.clone()) }
        afirma(self.tipo.bloque() == 1 && d.tipo.bloque() == 1, "src0->type == dst->type")?;
        let mut j = [0usize; 4];
        for [i1, i2, i3] in indices(self.ne) { for i0 in 0..self.ne[0] {
            let (p, q) = (self.ptr([i0, i1, i2, i3]), d.ptr(j));
            unsafe { match (self.tipo, d.tipo) {
                (Tipo::F16, Tipo::F16) => *(q as *mut u16) = *(p as *const u16),
                (Tipo::F32, Tipo::F16) => *(q as *mut u16) = f32_a_f16(*(p as *const f32)),
                (Tipo::F16, Tipo::F32) => *(q as *mut f32) = f16_a_f32(*(p as *const u16)),
                _ => *(q as *mut u32) = *(p as *const u32),
            } }
            for k in 0..4 { j[k] += 1; if j[k] < d.ne[k] { break } j[k] = 0 }
        } }
        Ok(d.clone())
    }
    /// ggml_cont y ggml_cast
    pub fn cont(&self) -> R<Tensor> { self.cpy(&Tensor::nuevo(self.tipo, self.ne)) }
    pub fn cast(&self, tipo: Tipo) -> R<Tensor> { self.cpy(&Tensor::nuevo(tipo, self.ne)) }
}
