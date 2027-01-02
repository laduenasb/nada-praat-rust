// SPDX-License-Identifier: GPL-3.0-or-later
//! Matriz por filas con índices desde 1, como `automatrix<T>` de melder/melder_tensor.h.
use std::ops::{Index, IndexMut};
#[derive(Clone, Debug, PartialEq)]
pub struct Mat<T> { pub nrow: usize, pub ncol: usize, pub cells: Vec<T> }
impl<T> Default for Mat<T> { fn default() -> Self { Self { nrow: 0, ncol: 0, cells: Vec::new() } } }
impl<T: Clone + Default> Mat<T> {
    /// Como `newmatrixzero`: vacía si alguna dimensión es 0.
    pub fn zero(nrow: usize, ncol: usize) -> Self { Self { nrow, ncol, cells: vec![T::default(); nrow * ncol] } }
    /// newMATzero: como `zero`, pero sin memoria da el error de Praat en vez de abortar.
    pub fn try_zero(nrow: usize, ncol: usize) -> crate::R<Self> {
        let cells = crate::alloc::newVECzero((nrow as i64).saturating_mul(ncol as i64))?;
        Ok(Self { nrow, ncol, cells })
    }
    pub fn row(&self, irow: usize) -> &[T] { &self.cells[(irow - 1) * self.ncol..irow * self.ncol] }
    pub fn row_mut(&mut self, irow: usize) -> &mut [T] { &mut self.cells[(irow - 1) * self.ncol..irow * self.ncol] }
}
impl<T> Index<(usize, usize)> for Mat<T> {
    type Output = T;
    fn index(&self, (r, c): (usize, usize)) -> &T { assert!(c >= 1 && c <= self.ncol); &self.cells[(r - 1) * self.ncol + c - 1] }
}
impl<T> IndexMut<(usize, usize)> for Mat<T> {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T { assert!(c >= 1 && c <= self.ncol); &mut self.cells[(r - 1) * self.ncol + c - 1] }
}
