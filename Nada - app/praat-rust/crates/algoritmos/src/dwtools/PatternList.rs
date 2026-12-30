// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/PatternList.cpp (David Weenink 1993-2019). `PatternList_create` está en TableOfReal_extensions.rs.
use crate::comun::*;
pub use crate::dwtools::TableOfReal_extensions::PatternList_create;
use praat_objetos::clases::{ActivationList, Matrix, PatternList};

pub fn _PatternList_checkElements(me: &PatternList) -> bool { !me.z.cells.iter().any(|x| *x < 0.0 || *x > 1.0) }
/// choice 1: todo entre 0 y 1; 2: cada fila suma 1.
pub fn PatternList_normalize(me: &mut PatternList, choice: i32, mut pmin: f64, mut pmax: f64) {
    if pmin == pmax { pmin = me.z.cells.iter().fold(f64::NAN, |a, x| x.min(a)); pmax = me.z.cells.iter().fold(f64::NAN, |a, x| x.max(a)) }
    if pmin == pmax { return }
    if choice == 1 { for z in &mut me.z.cells { *z = (*z - pmin) / (pmax - pmin) } return }
    for i in 1..=me.ny as usize {
        let mut sum = 0.0;
        for z in me.z.row_mut(i) { *z -= pmin; sum += *z }
        for z in me.z.row_mut(i) { *z *= 1.0 / sum }
    }
}
pub fn Matrix_to_PatternList(me: &Matrix, join: integer) -> R<PatternList> {
    let join = join.max(1);
    require(me.ny % join == 0, || "Number of rows should be a multiple of join factor.".into()).context(|| format!("{}: not converted to PatternList.", messageName(me)))?;
    let mut thee = PatternList_create(me.ny / join, join * me.nx);
    thee.z.cells.copy_from_slice(&me.z.cells);
    Ok(thee)
}
pub fn PatternList_to_Matrix(me: &PatternList) -> Matrix { copia(&me.base) }
pub fn ActivationList_to_PatternList(me: &ActivationList) -> PatternList { PatternList { base: copia(&me.base) } }
