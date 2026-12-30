// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/TableOfReal_and_Permutation.cpp (David Weenink 2005-2019).
use crate::comun::*;
use crate::stat::*;
use praat_objetos::clases::{Permutation, TableOfReal};

pub fn TableOfReal_Permutation_permuteRows(me: &TableOfReal, thee: &Permutation) -> R<TableOfReal> {
    require(me.numberOfRows == thee.numberOfElements, || "The number of rows in the table and the number of elements in the Permutation should be equal.".into()).context(|| format!("{}: rows not permuted.", messageName(me)))?;
    TableOfReal_extractRowsByNumber(me, &thee.p)
}
/// Los rótulos de fila se copian hasta el número de columnas, como en Praat (que lee fuera si hay más columnas que filas).
pub fn TableOfReal_Permutation_permuteColumns(me: &TableOfReal, thee: &Permutation) -> R<TableOfReal> {
    require(me.numberOfColumns == thee.numberOfElements, || "The number of columns in the table and the number of elements in the Permutation should be equal.".into()).context(|| format!("{}: columns not permuted.", messageName(me)))?;
    let mut him = TableOfReal_create(me.numberOfRows, me.numberOfColumns)?;
    for (c, p) in thee.p.iter().enumerate() {
        him.columnLabels[c] = me.columnLabels[*p as usize - 1].clone();
        for i in 1..=me.numberOfRows as usize { him.data[(i, c + 1)] = me.data[(i, *p as usize)] }
    }
    for i in 0..me.numberOfColumns.min(me.numberOfRows) as usize { him.rowLabels[i] = me.rowLabels[i].clone() }
    Ok(him)
}
pub fn TableOfReal_to_Permutation_sortRowLabels(me: &TableOfReal) -> Permutation {
    let v: Vec<String> = me.rowLabels.iter().map(|x| x.clone().unwrap_or_default()).collect();
    crate::dwsys::Permutation::Permutation_createAsSortingIndex(&v, crate::dwsys::Permutation::kStrings_sorting::ALPHABETICAL)
}
