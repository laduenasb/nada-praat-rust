// SPDX-License-Identifier: GPL-3.0-or-later AND MIT
//! external/whispercpp/ggml.cpp: los tensores y las operaciones que piden whisper.cpp y diarize.cpp.
//! ggml: Copyright (C) 2023-2026 The ggml authors (Georgi Gerganov y otros), MIT; adaptado a Praat por Anastasia Shchupak.
//!
//! ggml apunta primero las operaciones en un grafo, reparte la memoria y luego calcula. Aquí cada operación se calcula al pedirla,
//! en el mismo orden, y la memoria se suelta sola: ggml-alloc, ggml-backend y los fondos de hilos solo deciden dónde y quién calcula,
//! no el resultado. Un número roto (GGML_ASSERT) es un error de Praat con el mismo texto.
pub mod cuantizados;
pub mod nucleos;
mod ops;
pub use ops::*;
use praat_melder::{throw, R};
use std::cell::UnsafeCell;
use std::sync::Arc;

/// enum ggml_type, con su número en los archivos.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum Tipo { F32 = 0, F16 = 1, Q4_0 = 2, Q4_1 = 3, Q5_0 = 6, Q5_1 = 7, Q8_0 = 8, Q8_1 = 9, Q2_K = 10, Q3_K = 11, Q4_K = 12, Q5_K = 13, Q6_K = 14, Q8_K = 15, I32 = 26 }
impl Tipo {
    pub fn de_numero(n: i32) -> R<Tipo> {
        use Tipo::*;
        Ok(match n { 0 => F32, 1 => F16, 2 => Q4_0, 3 => Q4_1, 6 => Q5_0, 7 => Q5_1, 8 => Q8_0, 9 => Q8_1, 10 => Q2_K, 11 => Q3_K, 12 => Q4_K, 13 => Q5_K, 14 => Q6_K, 15 => Q8_K, 26 => I32,
            _ => return throw(format!("Pendiente de traducir: el tipo {n} de ggml.")) })
    }
    /// ggml_blck_size
    pub fn bloque(self) -> usize { use Tipo::*; match self { F32 | F16 | I32 => 1, Q4_0 | Q4_1 | Q5_0 | Q5_1 | Q8_0 | Q8_1 => 32, _ => 256 } }
    /// ggml_type_size: octetos de un bloque.
    pub fn octetos(self) -> usize { use Tipo::*; match self { F32 | I32 => 4, F16 => 2, Q4_0 => 18, Q4_1 => 20, Q5_0 => 22, Q5_1 => 24, Q8_0 => 34, Q8_1 => 36, Q2_K => 84, Q3_K => 110, Q4_K => 144, Q5_K => 176, Q6_K => 210, Q8_K => 292 } }
    /// ggml_row_size
    pub fn fila(self, ne: usize) -> usize { self.octetos() * ne / self.bloque() }
}

/// Un trozo de memoria que comparten un tensor y sus vistas.
struct Memoria(UnsafeCell<Vec<u64>>);
// SAFETY: solo se escribe en un tensor desde la operación que lo crea o desde `cpy`, `pon` y `limpia`, nunca a la vez que se lee.
unsafe impl Sync for Memoria {}
unsafe impl Send for Memoria {}

/// struct ggml_tensor
#[derive(Clone)]
pub struct Tensor { pub tipo: Tipo, pub ne: [usize; 4], pub nb: [usize; 4], mem: Arc<Memoria>, off: usize }

impl Tensor {
    pub fn nuevo(tipo: Tipo, ne: [usize; 4]) -> Tensor {
        let n1 = tipo.fila(ne[0]);
        let nb = [tipo.octetos(), n1, n1 * ne[1], n1 * ne[1] * ne[2]];
        Tensor { tipo, ne, nb, mem: Arc::new(Memoria(UnsafeCell::new(vec![0; (nb[3] * ne[3]).div_ceil(8)]))), off: 0 }
    }
    pub fn d1(tipo: Tipo, a: usize) -> Tensor { Tensor::nuevo(tipo, [a, 1, 1, 1]) }
    pub fn d2(tipo: Tipo, a: usize, b: usize) -> Tensor { Tensor::nuevo(tipo, [a, b, 1, 1]) }
    pub fn d3(tipo: Tipo, a: usize, b: usize, c: usize) -> Tensor { Tensor::nuevo(tipo, [a, b, c, 1]) }
    pub fn de_f32(ne: [usize; 4], x: &[f32]) -> Tensor { let t = Tensor::nuevo(Tipo::F32, ne); t.pon(x); t }
    pub fn de_i32(x: &[i32]) -> Tensor { let t = Tensor::d1(Tipo::I32, x.len()); t.octetos_mut().copy_from_slice(unsafe { std::slice::from_raw_parts(x.as_ptr() as *const u8, x.len() * 4) }); t }
    /// ggml_nelements, ggml_nrows, ggml_nbytes
    pub fn n(&self) -> usize { self.ne.iter().product() }
    pub fn filas(&self) -> usize { self.ne[1] * self.ne[2] * self.ne[3] }
    pub fn nbytes(&self) -> usize {
        if self.ne.contains(&0) { return 0 }
        let b = self.tipo.bloque();
        if b == 1 { self.tipo.octetos() + (0..4).map(|i| (self.ne[i] - 1) * self.nb[i]).sum::<usize>() }
        else { self.ne[0] * self.nb[0] / b + (1..4).map(|i| (self.ne[i] - 1) * self.nb[i]).sum::<usize>() }
    }
    pub fn contiguo(&self) -> bool {
        let mut nb = self.tipo.octetos();
        if self.ne[0] != self.tipo.bloque() && self.nb[0] != nb { return false }
        nb = self.tipo.fila(self.ne[0]);
        (1..4).all(|i| if self.ne[i] != 1 { let r = self.nb[i] == nb; nb *= self.ne[i]; r } else { true })
    }
    #[inline]
    pub(crate) fn ptr(&self, i: [usize; 4]) -> *mut u8 {
        let k = self.off + i[0] * self.nb[0] + i[1] * self.nb[1] + i[2] * self.nb[2] + i[3] * self.nb[3];
        // SAFETY: las operaciones comprueban las medidas antes de pedir punteros.
        unsafe { debug_assert!(k <= (*self.mem.0.get()).len() * 8); ((*self.mem.0.get()).as_mut_ptr() as *mut u8).add(k) }
    }
    /// La fila (i1, i2, i3), cuyos elementos van seguidos.
    #[inline]
    pub fn fila<T: Copy>(&self, i1: usize, i2: usize, i3: usize) -> &[T] { debug_assert!(self.nb[0] == std::mem::size_of::<T>()); unsafe { std::slice::from_raw_parts(self.ptr([0, i1, i2, i3]) as *const T, self.ne[0]) } }
    #[inline]
    #[allow(clippy::mut_from_ref)]
    pub(crate) fn fila_mut<T: Copy>(&self, i1: usize, i2: usize, i3: usize) -> &mut [T] { debug_assert!(self.nb[0] == std::mem::size_of::<T>()); unsafe { std::slice::from_raw_parts_mut(self.ptr([0, i1, i2, i3]) as *mut T, self.ne[0]) } }
    /// Toda la memoria de un tensor contiguo.
    pub fn todo<T: Copy>(&self) -> &[T] { unsafe { std::slice::from_raw_parts(self.ptr([0; 4]) as *const T, self.nbytes() / std::mem::size_of::<T>()) } }
    #[allow(clippy::mut_from_ref)]
    pub fn octetos_mut(&self) -> &mut [u8] { unsafe { std::slice::from_raw_parts_mut(self.ptr([0; 4]), self.nbytes()) } }
    /// ggml_backend_tensor_set desde el principio.
    pub fn pon(&self, x: &[f32]) { assert!(self.tipo == Tipo::F32 && x.len() <= self.n()); unsafe { std::ptr::copy_nonoverlapping(x.as_ptr() as *const u8, self.ptr([0; 4]), x.len() * 4) } }
    pub fn limpia(&self) { self.octetos_mut().fill(0) }

    fn con(&self, ne: [usize; 4], nb: [usize; 4], mas: usize) -> Tensor { Tensor { tipo: self.tipo, ne, nb, mem: self.mem.clone(), off: self.off + mas } }
    /// ggml_view_1d, 2d, 3d: `mas` en octetos.
    pub fn vista1(&self, a: usize, mas: usize) -> Tensor { let n1 = self.tipo.fila(a); self.con([a, 1, 1, 1], [self.nb[0], n1, n1, n1], mas) }
    pub fn vista2(&self, a: usize, b: usize, nb1: usize, mas: usize) -> Tensor { self.con([a, b, 1, 1], [self.nb[0], nb1, nb1 * b, nb1 * b], mas) }
    pub fn vista3(&self, a: usize, b: usize, c: usize, nb1: usize, nb2: usize, mas: usize) -> Tensor { self.con([a, b, c, 1], [self.nb[0], nb1, nb2, nb2 * c], mas) }
    /// ggml_reshape
    pub fn forma(&self, ne: [usize; 4]) -> R<Tensor> {
        afirma(self.contiguo(), "ggml_is_contiguous(a)")?;
        afirma(self.n() == ne.iter().product::<usize>(), "ggml_nelements(a) == ne0*ne1*ne2*ne3")?;
        let n1 = self.tipo.fila(ne[0]);
        Ok(self.con(ne, [self.nb[0], n1, n1 * ne[1], n1 * ne[1] * ne[2]], 0))
    }
    /// ggml_permute: la dimensión i pasa a ser la a[i].
    pub fn permuta(&self, a: [usize; 4]) -> Tensor {
        let (mut ne, mut nb) = ([0; 4], [0; 4]);
        for i in 0..4 { ne[a[i]] = self.ne[i]; nb[a[i]] = self.nb[i] }
        self.con(ne, nb, 0)
    }
    /// ggml_transpose
    pub fn t(&self) -> Tensor { self.permuta([1, 0, 2, 3]) }
}

/// GGML_ASSERT: en Praat, ggml_abort lanza un MelderError con el mensaje.
pub fn afirma(bien: bool, que: &str) -> R<()> { if bien { Ok(()) } else { throw(format!("GGML_ASSERT({que}) failed")) } }
