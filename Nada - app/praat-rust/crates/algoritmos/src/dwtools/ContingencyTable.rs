// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/ContingencyTable.cpp (David Weenink 1993-2018).
use crate::comun::*;
use crate::dwtools::TableOfReal_extensions::*;
use crate::stat::*;
use praat_numeros::{largo::Largo, *};
use praat_objetos::clases::{Confusion, ContingencyTable, TableOfReal};

pub fn ContingencyTable_create(numberOfRows: integer, numberOfColumns: integer) -> R<ContingencyTable> {
    let mut me = ContingencyTable::default();
    TableOfReal_init(&mut me, numberOfRows, numberOfColumns).context(|| "ContingencyTable not created.".into())?;
    Ok(me)
}
pub fn ContingencyTable_chisqProbability(me: &ContingencyTable) -> f64 {
    let (chisq, df) = ContingencyTable_chisq(me);
    if chisq == 0.0 && df == 0.0 { 0.0 } else { NUMchiSquareQ(chisq, df) }
}
pub fn ContingencyTable_cramersStatistic(me: &ContingencyTable) -> f64 {
    if me.numberOfRows == 1 || me.numberOfColumns == 1 { return 0.0 }
    let nmin = me.numberOfRows.min(me.numberOfColumns) - 1;
    let (chisq, df) = ContingencyTable_chisq(me);
    if chisq == 0.0 && df == 0.0 { 0.0 } else { (chisq / (NUMsum_MAT(&me.data) * nmin as f64)).sqrt() }
}
pub fn ContingencyTable_contingencyCoefficient(me: &ContingencyTable) -> f64 {
    let (chisq, df) = ContingencyTable_chisq(me);
    if chisq == 0.0 && df == 0.0 { 0.0 } else { (chisq / (chisq + NUMsum_MAT(&me.data))).sqrt() }
}
/// (chi cuadrado, grados de libertad)
pub fn ContingencyTable_chisq(me: &ContingencyTable) -> (f64, f64) {
    let (filas, columnas, total) = (rowSums_VEC(&me.data), columnSums_VEC(&me.data), NUMsum_MAT(&me.data));
    let llenas = |v: &[f64]| v.iter().filter(|x| **x != 0.0).count() as f64;
    if llenas(&filas) == 0.0 { return (f64::NAN, f64::NAN) }
    let mut chisq = Largo::from(0.0);
    for (i, f) in filas.iter().enumerate().filter(|x| *x.1 > 0.0) {
        for (j, c) in columnas.iter().enumerate().filter(|x| *x.1 > 0.0) {
            let expected = Largo::from(f * c / total);
            let difference = Largo::from(me.data[(i + 1, j + 1)]) - expected;
            chisq += difference * difference / expected;
        }
    }
    (chisq.f64(), (llenas(&filas) - 1.0) * (llenas(&columnas) - 1.0))
}
pub fn ContingencyTable_getEntropies(me: &ContingencyTable) -> R<Entropias> { NUMgetEntropies(&me.data) }
pub fn Confusion_to_ContingencyTable(me: &Confusion) -> ContingencyTable { ContingencyTable { base: copia(&me.base) } }
pub fn TableOfReal_to_ContingencyTable(me: &TableOfReal) -> R<ContingencyTable> {
    require(TableOfReal_isNonNegative(me), || "No cell in the table should be negative.".into()).context(|| format!("{}: not converted to ContingencyTable.", messageName(me)))?;
    Ok(ContingencyTable { base: copia(me) })
}
