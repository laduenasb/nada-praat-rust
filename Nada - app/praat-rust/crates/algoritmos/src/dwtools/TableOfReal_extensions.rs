// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/TableOfReal_extensions.cpp (David Weenink 1993-2023; Paul Boersma).
//! Los avisos (Melder_warning) no se reproducen; no cambian el resultado.
use crate::comun::*;
use crate::dwsys::Permutation::*;
use crate::dwtools::{Categories::Categories_create, Correlation::*, Covariance::*, TableOfReal_and_Permutation::*};
use crate::stat::*;
use praat_numeros::*;
use praat_objetos::clases::{Categories, Matrix, PatternList, Strings, TableOfReal};

static IRIS: [f64; 600] = [5.1, 3.5, 1.4, 0.2, 4.9, 3.0, 1.4, 0.2, 4.7, 3.2, 1.3, 0.2, 4.6, 3.1, 1.5, 0.2, 5.0, 3.6, 1.4, 0.2, 5.4, 3.9, 1.7, 0.4, 4.6, 3.4, 1.4, 0.3, 5.0, 3.4, 1.5, 0.2, 4.4, 2.9, 1.4, 0.2, 4.9, 3.1, 1.5, 0.1, 5.4, 3.7, 1.5, 0.2, 4.8, 3.4, 1.6, 0.2, 4.8, 3.0, 1.4, 0.1, 4.3, 3.0, 1.1, 0.1, 5.8, 4.0, 1.2, 0.2, 5.7, 4.4, 1.5, 0.4, 5.4, 3.9, 1.3, 0.4, 5.1, 3.5, 1.4, 0.3, 5.7, 3.8, 1.7, 0.3, 5.1, 3.8, 1.5, 0.3, 5.4, 3.4, 1.7, 0.2, 5.1, 3.7, 1.5, 0.4, 4.6, 3.6, 1.0, 0.2, 5.1, 3.3, 1.7, 0.5, 4.8, 3.4, 1.9, 0.2, 5.0, 3.0, 1.6, 0.2, 5.0, 3.4, 1.6, 0.4, 5.2, 3.5, 1.5, 0.2, 5.2, 3.4, 1.4, 0.2, 4.7, 3.2, 1.6, 0.2, 4.8, 3.1, 1.6, 0.2, 5.4, 3.4, 1.5, 0.4, 5.2, 4.1, 1.5, 0.1, 5.5, 4.2, 1.4, 0.2, 4.9, 3.1, 1.5, 0.2, 5.0, 3.2, 1.2, 0.2, 5.5, 3.5, 1.3, 0.2, 4.9, 3.6, 1.4, 0.1, 4.4, 3.0, 1.3, 0.2, 5.1, 3.4, 1.5, 0.2, 5.0, 3.5, 1.3, 0.3, 4.5, 2.3, 1.3, 0.3, 4.4, 3.2, 1.3, 0.2, 5.0, 3.5, 1.6, 0.6, 5.1, 3.8, 1.9, 0.4, 4.8, 3.0, 1.4, 0.3, 5.1, 3.8, 1.6, 0.2, 4.6, 3.2, 1.4, 0.2, 5.3, 3.7, 1.5, 0.2, 5.0, 3.3, 1.4, 0.2, 7.0, 3.2, 4.7, 1.4, 6.4, 3.2, 4.5, 1.5, 6.9, 3.1, 4.9, 1.5, 5.5, 2.3, 4.0, 1.3, 6.5, 2.8, 4.6, 1.5, 5.7, 2.8, 4.5, 1.3, 6.3, 3.3, 4.7, 1.6, 4.9, 2.4, 3.3, 1.0, 6.6, 2.9, 4.6, 1.3, 5.2, 2.7, 3.9, 1.4, 5.0, 2.0, 3.5, 1.0, 5.9, 3.0, 4.2, 1.5, 6.0, 2.2, 4.0, 1.0, 6.1, 2.9, 4.7, 1.4, 5.6, 2.9, 3.6, 1.3, 6.7, 3.1, 4.4, 1.4, 5.6, 3.0, 4.5, 1.5, 5.8, 2.7, 4.1, 1.0, 6.2, 2.2, 4.5, 1.5, 5.6, 2.5, 3.9, 1.1, 5.9, 3.2, 4.8, 1.8, 6.1, 2.8, 4.0, 1.3, 6.3, 2.5, 4.9, 1.5, 6.1, 2.8, 4.7, 1.2, 6.4, 2.9, 4.3, 1.3, 6.6, 3.0, 4.4, 1.4, 6.8, 2.8, 4.8, 1.4, 6.7, 3.0, 5.0, 1.7, 6.0, 2.9, 4.5, 1.5, 5.7, 2.6, 3.5, 1.0, 5.5, 2.4, 3.8, 1.1, 5.5, 2.4, 3.7, 1.0, 5.8, 2.7, 3.9, 1.2, 6.0, 2.7, 5.1, 1.6, 5.4, 3.0, 4.5, 1.5, 6.0, 3.4, 4.5, 1.6, 6.7, 3.1, 4.7, 1.5, 6.3, 2.3, 4.4, 1.3, 5.6, 3.0, 4.1, 1.3, 5.5, 2.5, 4.0, 1.3, 5.5, 2.6, 4.4, 1.2, 6.1, 3.0, 4.6, 1.4, 5.8, 2.6, 4.0, 1.2, 5.0, 2.3, 3.3, 1.0, 5.6, 2.7, 4.2, 1.3, 5.7, 3.0, 4.2, 1.2, 5.7, 2.9, 4.2, 1.3, 6.2, 2.9, 4.3, 1.3, 5.1, 2.5, 3.0, 1.1, 5.7, 2.8, 4.1, 1.3, 6.3, 3.3, 6.0, 2.5, 5.8, 2.7, 5.1, 1.9, 7.1, 3.0, 5.9, 2.1, 6.3, 2.9, 5.6, 1.8, 6.5, 3.0, 5.8, 2.2, 7.6, 3.0, 6.6, 2.1, 4.9, 2.5, 4.5, 1.7, 7.3, 2.9, 6.3, 1.8, 6.7, 2.5, 5.8, 1.8, 7.2, 3.6, 6.1, 2.5, 6.5, 3.2, 5.1, 2.0, 6.4, 2.7, 5.3, 1.9, 6.8, 3.0, 5.5, 2.1, 5.7, 2.5, 5.0, 2.0, 5.8, 2.8, 5.1, 2.4, 6.4, 3.2, 5.3, 2.3, 6.5, 3.0, 5.5, 1.8, 7.7, 3.8, 6.7, 2.2, 7.7, 2.6, 6.9, 2.3, 6.0, 2.2, 5.0, 1.5, 6.9, 3.2, 5.7, 2.3, 5.6, 2.8, 4.9, 2.0, 7.7, 2.8, 6.7, 2.0, 6.3, 2.7, 4.9, 1.8, 6.7, 3.3, 5.7, 2.1, 7.2, 3.2, 6.0, 1.8, 6.2, 2.8, 4.8, 1.8, 6.1, 3.0, 4.9, 1.8, 6.4, 2.8, 5.6, 2.1, 7.2, 3.0, 5.8, 1.6, 7.4, 2.8, 6.1, 1.9, 7.9, 3.8, 6.4, 2.0, 6.4, 2.8, 5.6, 2.2, 6.3, 2.8, 5.1, 1.5, 6.1, 2.6, 5.6, 1.4, 7.7, 3.0, 6.1, 2.3, 6.3, 3.4, 5.6, 2.4, 6.4, 3.1, 5.5, 1.8, 6.0, 3.0, 4.8, 1.8, 6.9, 3.1, 5.4, 2.1, 6.7, 3.1, 5.6, 2.4, 6.9, 3.1, 5.1, 2.3, 5.8, 2.7, 5.1, 1.9, 6.8, 3.2, 5.9, 2.3, 6.7, 3.3, 5.7, 2.5, 6.7, 3.0, 5.2, 2.3, 6.3, 2.5, 5.0, 1.9, 6.5, 3.0, 5.2, 2.0, 6.2, 3.4, 5.4, 2.3, 5.9, 3.0, 5.1, 1.8];
fn copiaMAT(m: &MAT) -> MAT { m.clone() }
fn vacio(x: &Option<String>) -> bool { x.as_deref().unwrap_or("").is_empty() }
fn textos(v: &[Option<String>]) -> Vec<String> { v.iter().map(|x| x.clone().unwrap_or_default()).collect() }

pub fn TableOfReal_getColumnIndexAtMaximumInRow(me: &TableOfReal, rowNumber: integer) -> integer { if rowNumber > 0 && rowNumber <= me.numberOfRows { NUMmaxPos(me.data.row(rowNumber as usize)) } else { 0 } }
pub fn TableOfReal_getColumnLabelAtMaximumInRow(me: &TableOfReal, rowNumber: integer) -> String {
    let c = TableOfReal_getColumnIndexAtMaximumInRow(me, rowNumber);
    if c < 1 { String::new() } else { me.columnLabels[c as usize - 1].clone().unwrap_or_default() }
}
pub fn TableOfReal_copyOneRowWithLabel(me: &TableOfReal, thee: &mut TableOfReal, myrow: integer, thyrow: integer) -> R<()> {
    require(myrow > 0 && myrow <= me.numberOfRows && thyrow > 0 && thyrow <= thee.numberOfRows && me.numberOfColumns == thee.numberOfColumns, || "The dimensions do not fit.".into()).context(|| format!("{}: row {myrow} not copied to {}", messageName(me), messageName(thee)))?;
    copyRow(me, myrow, thee, thyrow);
    Ok(())
}
pub fn TableOfReal_hasRowLabels(me: &TableOfReal) -> bool { !me.rowLabels.iter().any(vacio) }
pub fn TableOfReal_hasColumnLabels(me: &TableOfReal) -> bool { !me.columnLabels.iter().any(vacio) }
pub fn TableOfReal_createIrisDataset() -> R<TableOfReal> {
    let mut me = TableOfReal_deMAT(MAT { nrow: 150, ncol: 4, cells: IRIS.to_vec() })?;
    me.columnLabels = ["sl", "sw", "pl", "pw"].map(|x| Some(x.into())).to_vec();
    me.rowLabels = (0..150).map(|i| Some((i / 50 + 1).to_string())).collect();
    praat_objetos::thing::Data::thing_mut(&mut me).name = Some("iris".into());
    Ok(me)
}
fn etiquetas(v: &[Option<String>]) -> Strings { Strings { numberOfStrings: v.len() as integer, strings: v.iter().map(|x| Some(x.clone().unwrap_or("?".into()))).collect(), ..Default::default() } }
pub fn TableOfReal_extractRowLabels(me: &TableOfReal) -> Strings { etiquetas(&me.rowLabels) }
pub fn TableOfReal_extractColumnLabels(me: &TableOfReal) -> Strings { etiquetas(&me.columnLabels) }
pub fn TableOfReal_transpose(me: &TableOfReal) -> R<TableOfReal> {
    let mut thee = TableOfReal_deMAT(transpose_MAT(&me.data))?;
    thee.columnLabels = me.rowLabels.clone();
    thee.rowLabels = me.columnLabels.clone();
    Ok(thee)
}
pub fn PatternList_create(ny: integer, nx: integer) -> PatternList {
    let mut p = PatternList::default();
    p.base = crate::fon::Matrix_create(1.0, nx as f64, nx, 1.0, 1.0, 1.0, ny as f64, ny, 1.0, 1.0);
    p
}
pub fn TableOfReal_to_PatternList_and_Categories(me: &TableOfReal, mut fromrow: integer, mut torow: integer, mut fromcol: integer, mut tocol: integer) -> R<(PatternList, Categories)> {
    (|| {
        if fromrow == 0 { fromrow = 1 }
        if torow == 0 { torow = me.numberOfRows }
        require(fromrow > 0 && fromrow <= torow && torow <= me.numberOfRows, || "Invalid row selection.".into())?;
        if fromcol == 0 { fromcol = 1 }
        if tocol == 0 { tocol = me.numberOfColumns }
        require(fromcol > 0 && fromcol <= tocol && tocol <= me.numberOfColumns, || "Invalid column selection.".into())?;
        let mut ap = PatternList_create(torow - fromrow + 1, tocol - fromcol + 1);
        ap.z = part_MAT(&me.data, fromrow, torow, fromcol, tocol);
        let mut ac = Categories_create();
        for l in part(&me.rowLabels, fromrow, torow) { ac.items.push(crate::dwsys::Index::SimpleString_create(l.as_deref().unwrap_or("?"))) }
        Ok((ap, ac))
    })().context(|| "PatternList and Categories not created from TableOfReal.".into())
}
pub fn TableOfReal_copyLabels(me: &TableOfReal, thee: &mut TableOfReal, rowOrigin: i32, columnOrigin: i32) -> R<()> {
    if rowOrigin == 1 {
        require(me.numberOfRows == thee.numberOfRows, || "Both tables must have the same number of rows.".into())?;
        thee.rowLabels = me.rowLabels.clone();
    } else if rowOrigin == -1 {
        require(me.numberOfColumns == thee.numberOfRows, || "Both tables must have the same number of columns.".into())?;
        thee.rowLabels = me.columnLabels.clone();
    }
    if columnOrigin == 1 {
        require(me.numberOfColumns == thee.numberOfColumns, || "Both tables must have the same number of columns.".into())?;
        thee.columnLabels = me.columnLabels.clone();
    } else if columnOrigin == -1 {
        require(me.numberOfRows == thee.numberOfColumns, || "Both tables must have the same number of rows.".into())?;
        thee.columnLabels = me.rowLabels.clone();
    }
    Ok(())
}
pub fn TableOfReal_setLabelsFromCollectionItemNames(me: &mut TableOfReal, nombres: &[Option<String>], setRowLabels: bool, setColumnLabels: bool) {
    if setRowLabels { assert_eq!(me.rowLabels.len(), nombres.len()); me.rowLabels = nombres.to_vec() }
    if setColumnLabels { assert_eq!(me.columnLabels.len(), nombres.len()); me.columnLabels = nombres.to_vec() }
}
pub fn TableOfReal_centreColumns(me: &mut TableOfReal) { centreEachColumn_MAT_inout(&mut me.data) }
pub fn TableOfReal_Categories_setRowLabels(me: &mut TableOfReal, thee: &Categories) -> R<()> {
    require(me.numberOfRows as usize == thee.items.len(), || "The number of items in both objects should be equal.".into()).context(|| format!("{}: row labels not set from categories.", messageName(me)))?;
    me.rowLabels = thee.items.iter().map(|x| Some(crate::dwsys::Index::cadena(&**x).to_string())).collect();
    Ok(())
}
pub fn TableOfReal_centreColumns_byRowLabel(me: &mut TableOfReal) {
    let n = me.numberOfRows;
    let mut index = 1;
    for i in 2..=n + 1 {
        if i > n || me.rowLabels[i as usize - 1] != me.rowLabels[index as usize - 1] {
            let mut b = banda(&me.data, index, i - 1);
            centreEachColumn_MAT_inout(&mut b);
            for k in 1..=b.nrow { me.data.row_mut(index as usize + k - 1).copy_from_slice(b.row(k)) }
            index = i;
        }
    }
}
pub fn TableOfReal_getRowSum(me: &TableOfReal, rowNumber: integer) -> R<f64> {
    require(rowNumber > 0 && rowNumber <= me.numberOfRows, || "Row number not in valid range.".into())?;
    Ok(NUMsum(me.data.row(rowNumber as usize)))
}
pub fn TableOfReal_getColumnSum(me: &TableOfReal, columnNumber: integer) -> R<f64> {
    require(columnNumber > 0 && columnNumber <= me.numberOfColumns, || "Column number not in valid range.".into())?;
    Ok(columnSums_VEC(&columnas(&me.data, columnNumber, columnNumber))[0])
}
pub fn TableOfReal_getRowSumByLabel(me: &TableOfReal, rowLabel: &str) -> R<f64> {
    let n = TableOfReal_rowLabelToIndex(me, rowLabel);
    require(n > 0, || format!("There is no \"{rowLabel}\" row label."))?;
    TableOfReal_getRowSum(me, n)
}
pub fn TableOfReal_getColumnSumByLabel(me: &TableOfReal, columnLabel: &str) -> R<f64> {
    let n = TableOfReal_columnLabelToIndex(me, columnLabel);
    require(n > 0, || format!("There is no \"{columnLabel}\" column label."))?;
    TableOfReal_getColumnSum(me, n)
}
pub fn TableOfReal_getGrandSum(me: &TableOfReal) -> f64 { NUMsum_MAT(&me.data) }
pub fn TableOfReal_centreRows(me: &mut TableOfReal) { centreEachRow_MAT_inout(&mut me.data) }
pub fn TableOfReal_doubleCentre(me: &mut TableOfReal) { doubleCentre_MAT_inout(&mut me.data) }
pub fn TableOfReal_normalizeColumns(me: &mut TableOfReal, norm: f64) { MATnormalizeColumns_inplace(&mut me.data, 2.0, norm) }
pub fn TableOfReal_normalizeRows(me: &mut TableOfReal, norm: f64) { MATnormalizeRows_inplace(&mut me.data, 2.0, norm) }
pub fn TableOfReal_standardizeColumns(me: &mut TableOfReal) {
    if me.numberOfRows <= 1 { return me.data.cells.fill(0.0) }
    for c in 1..=me.data.ncol {
        let s = NUMmeanStdev(&crate::comun::columna(&me.data, c as integer));
        for r in 1..=me.data.nrow { me.data[(r, c)] = (me.data[(r, c)] - s.mean) / s.stdev }
    }
}
pub fn TableOfReal_standardizeRows(me: &mut TableOfReal) {
    if me.numberOfColumns <= 1 { return me.data.cells.fill(0.0) }
    for r in 1..=me.data.nrow {
        let s = NUMmeanStdev(me.data.row(r));
        for x in me.data.row_mut(r) { *x = (*x - s.mean) / s.stdev }
    }
}
pub fn TableOfReal_normalizeTable(me: &mut TableOfReal, norm: f64) { MATnormalize_inplace(&mut me.data, 2.0, norm) }
pub fn TableOfReal_getTableNorm(me: &TableOfReal) -> f64 { NUMnorm_MAT(&me.data, 2.0) }
pub fn TableOfReal_isNonNegative(me: &TableOfReal) -> bool { NUMisNonNegative(&me.data.cells) }
pub fn TableOfRealList_sum(me: &[&TableOfReal]) -> R<TableOfReal> {
    (|| {
        require(!me.is_empty(), || "No tables selected.".into())?;
        let mut thee: TableOfReal = copia(me[0]);
        for (i, him) in me.iter().enumerate().skip(1) {
            require(thee.numberOfRows == him.numberOfRows && thee.numberOfColumns == him.numberOfColumns && thee.rowLabels == him.rowLabels && thee.columnLabels == him.columnLabels, || format!("Dimensions or labels differ for table {}.", i + 1))?;
            for (a, b) in thee.data.cells.iter_mut().zip(&him.data.cells) { *a += b }
        }
        Ok(thee)
    })().context(|| "TableOfRealList: sum not created.".into())
}
pub fn TableOfRealList_haveIdenticalDimensions(me: &[&TableOfReal]) -> bool { me.iter().all(|t| t.numberOfColumns == me[0].numberOfColumns && t.numberOfRows == me[0].numberOfRows) }
pub fn TableOfReal_getColumnQuantile(me: &TableOfReal, columnNumber: integer, quantile: f64) -> f64 {
    if columnNumber < 1 || columnNumber > me.numberOfColumns { return undefined }
    match sort_e_VEC(&crate::comun::columna(&me.data, columnNumber)) { Ok(v) => NUMquantile(&v, quantile), Err(_) => undefined }
}
pub fn TableOfReal_create_sandwell1987() -> R<TableOfReal> {
    let x = [0.9, 2.15, 3.5, 4.75, 5.3, 6.15, 7.15, 7.95, 8.85, 9.95, 10.15, 10.3, 11.5, 12.4, 13.3, 14.2, 15.15, 16.0, 16.85, 17.25, 18.15];
    let y = [4.2, 3.5, 4.2, 5.65, 10.1, 8.5, 7.8, 7.1, 6.4, 5.65, 0.6, 5.65, 4.2, 5.65, 7.1, 6.75, 6.35, 4.2, 2.05, 4.95, 4.25];
    let mut thee = TableOfReal_create(21, 2)?;
    for i in 1..=21 {
        thee.data[(i, 1)] = (x[i - 1] - x[0]) * 10.0 / 17.75;
        thee.data[(i, 2)] = (y[i - 1] - y[0]) * 12.0 / 8.25;
    }
    Ok(thee)
}
pub fn TableOfReal_randomizeRows(me: &TableOfReal) -> R<TableOfReal> { TableOfReal_Permutation_permuteRows(me, &Permutation_create(me.numberOfRows, false)) }
pub fn TableOfReal_bootstrap(me: &TableOfReal) -> R<TableOfReal> {
    let mut thee = TableOfReal_create(me.numberOfRows, me.numberOfColumns)?;
    thee.columnLabels = me.columnLabels.clone();
    for i in 1..=me.numberOfRows { copyRow(me, NUMrandomInteger(1, me.numberOfRows), &mut thee, i) }
    Ok(thee)
}
fn cambia(v: &mut Vec<Option<String>>, search: &str, replace: &str, n: integer, use_regexp: bool) -> R<(integer, integer)> {
    let (r, a, b) = string32vector_searchAndReplace(&textos(v), search, replace, n, use_regexp)?;
    *v = r.into_iter().map(Some).collect();
    Ok((a, b))
}
pub fn TableOfReal_changeRowLabels(me: &mut TableOfReal, search: &str, replace: &str, maximumNumberOfReplaces: integer, use_regexp: bool) -> R<(integer, integer)> {
    let n = messageName(me);
    cambia(&mut me.rowLabels, search, replace, maximumNumberOfReplaces, use_regexp).context(|| format!("{n}: row labels not changed."))
}
pub fn TableOfReal_changeColumnLabels(me: &mut TableOfReal, search: &str, replace: &str, maximumNumberOfReplaces: integer, use_regexp: bool) -> R<(integer, integer)> {
    let n = messageName(me);
    cambia(&mut me.columnLabels, search, replace, maximumNumberOfReplaces, use_regexp).context(|| format!("{n}: column labels not changed."))
}
pub fn TableOfReal_sortRowsByIndex(me: &TableOfReal, index: &[integer], reverse: bool) -> R<TableOfReal> {
    (|| {
        let (a, b) = NUMextrema_e_INTVEC(index)?;
        require(a > 0 && a <= me.numberOfRows && b > 0 && b <= me.numberOfRows, || format!("One or more indices out of range [1, {}].", me.numberOfRows))?;
        let mut thee = TableOfReal_create(me.numberOfRows, me.numberOfColumns)?;
        for i in 1..=me.numberOfRows { let k = index[i as usize - 1]; if reverse { copyRow(me, i, &mut thee, k) } else { copyRow(me, k, &mut thee, i) } }
        thee.columnLabels = me.columnLabels.clone();
        Ok(thee)
    })().context(|| format!("{}: not sorted by row index.", messageName(me)))
}
pub fn TableOfReal_getSortedIndexFromRowLabels(me: &TableOfReal) -> INTVEC { newINTVECindex_STRVEC(&textos(&me.rowLabels)) }
pub fn TableOfReal_sortOnlyByRowLabels(me: &TableOfReal) -> R<TableOfReal> { TableOfReal_Permutation_permuteRows(me, &TableOfReal_to_Permutation_sortRowLabels(me)).context(|| format!("{}: not sorted by row labels.", messageName(me))) }
fn NUMaverageBlock_byColumns_inplace(a: &mut MAT, rb: integer, re: integer, cb: integer, ce: integer, medians: bool) -> R<()> {
    if re - rb + 1 < 2 { return Ok(()) }
    for j in cb..=ce {
        let mut tmp = crate::comun::columna(&banda(a, rb, re), j);
        let average = if medians { tmp = sort_e_VEC(&tmp)?; NUMquantile(&tmp, 0.5) } else { NUMmean(&tmp) };
        for i in rb..=re { a[(i as usize, j as usize)] = average }
    }
    Ok(())
}
pub fn TableOfReal_meansByRowLabels(me: &TableOfReal, expand: bool, useMedians: bool) -> R<TableOfReal> {
    (|| {
        let index = TableOfReal_getSortedIndexFromRowLabels(me);
        let mut sorted = TableOfReal_sortRowsByIndex(me, &index, false)?;
        let n = me.numberOfRows;
        let (mut indexi, mut indexr) = (1, 0);
        let rotulos = sorted.rowLabels.clone();
        for i in 2..=n + 1 {
            if i > n || rotulos[i as usize - 1] != rotulos[indexi as usize - 1] {
                NUMaverageBlock_byColumns_inplace(&mut sorted.data, indexi, i - 1, 1, me.numberOfColumns, useMedians)?;
                if !expand { indexr += 1; let s = sorted.clone(); copyRow(&s, indexi, &mut sorted, indexr) }
                indexi = i;
            }
        }
        if expand { return TableOfReal_sortRowsByIndex(&sorted, &index, true) }
        let mut thee = TableOfReal_create(indexr, me.numberOfColumns)?;
        for i in 1..=indexr { copyRow(&sorted, i, &mut thee, i) }
        thee.columnLabels = sorted.columnLabels.clone();
        Ok(thee)
    })().context(|| format!("{}: means by row labels not created.", messageName(me)))
}
pub fn TableOfReal_rankColumns(me: &TableOfReal, mut fromColumn: integer, mut toColumn: integer) -> R<TableOfReal> {
    rango(&mut fromColumn, &mut toColumn, me.numberOfColumns, 1, "column").context(|| format!("{}: column ranks not created.", messageName(me)))?;
    let mut thee: TableOfReal = copia(me);
    MATrankColumns(&mut thee.data, fromColumn, toColumn);
    Ok(thee)
}
fn secuencia(v: &mut [Option<String>], mut from: integer, mut to: integer, precursor: &str, mut number: integer, increment: integer, error: &str) -> R<()> {
    if from == 0 { from = 1 }
    if to == 0 { to = v.len() as integer }
    require(from > 0 && from <= to && to <= v.len() as integer, || error.into())?;
    for x in part_mut(v, from, to) { *x = Some(format!("{precursor}{number}")); number += increment }
    Ok(())
}
pub fn TableOfReal_setSequentialColumnLabels(me: &mut TableOfReal, from: integer, to: integer, precursor: &str, number: integer, increment: integer) -> R<()> { secuencia(&mut me.columnLabels, from, to, precursor, number, increment, "Wrong column indices.") }
pub fn TableOfReal_setSequentialRowLabels(me: &mut TableOfReal, from: integer, to: integer, precursor: &str, number: integer, increment: integer) -> R<()> { secuencia(&mut me.rowLabels, from, to, precursor, number, increment, "Wrong row indices.") }
/// Copia solo la parte TableOfReal de una clase derivada.
pub fn TableOfReal_to_TableOfReal(me: &TableOfReal) -> TableOfReal { copia(me) }
pub fn TableOfReal_choleskyDecomposition(me: &TableOfReal, upper: bool, inverse: bool) -> R<TableOfReal> {
    (|| {
        let n = me.numberOfColumns;
        require(n == me.numberOfRows, || "The table should be a square symmetric table.".into())?;
        let mut thee: TableOfReal = copia(me);
        for i in 1..=n as usize { for j in 1..=n as usize { if if upper { j < i } else { j > i } { thee.data[(i, j)] = 0.0 } } }
        let uplo = if upper { 'L' } else { 'U' };
        require(lapack::dpotf2(uplo, n, &mut thee.data.cells, n) == 0, || "dpotf2 fails".into())?;
        if inverse { require(lapack::dtrtri(uplo, 'N', n, &mut thee.data.cells, n) == 0, || "dtrtri fails".into())? }
        Ok(thee)
    })().context(|| format!("{}: Cholesky decomposition not performed.", messageName(me)))
}
pub fn TableOfReal_appendColumns(me: &TableOfReal, thee: &TableOfReal) -> R<TableOfReal> {
    require(me.numberOfRows == thee.numberOfRows, || "The numbers of rows should be equal.".into()).context(|| "TableOfReal with appended columns not created.".into())?;
    TableOfRealList_appendColumnsMany(&[me, thee])
}
pub fn TableOfRealList_appendColumnsMany(me: &[&TableOfReal]) -> R<TableOfReal> {
    (|| {
        require(!me.is_empty(), || "No tables selected.".into())?;
        for (i, t) in me.iter().enumerate() { require(t.numberOfRows == me[0].numberOfRows, || format!("Numbers of rows in item {} differs from previous.", i + 1))? }
        let mut him = TableOfReal_create(me[0].numberOfRows, me.iter().map(|t| t.numberOfColumns).sum())?;
        him.rowLabels = me[0].rowLabels.clone();
        him.columnLabels = me.iter().flat_map(|t| t.columnLabels.iter().cloned()).collect();
        for i in 1..=him.data.nrow { let f: VEC = me.iter().flat_map(|t| t.data.row(i).iter().copied()).collect(); him.data.row_mut(i).copy_from_slice(&f) }
        Ok(him)
    })().context(|| "TableOfReal with appended columns not created.".into())
}
/// Devuelve (probabilidad, h, tnb, lnmu, lnvar, covarianza singular).
pub fn TableOfReal_normalityTest_BHEP(me: &TableOfReal, h: f64) -> R<BHEP> {
    (|| { let mut thee = TableOfReal_to_Covariance(me)?; Covariance_TableOfReal_normalityTest_BHEP(&mut thee, me, &[], h) })().context(|| format!("{}: cannot determine normality.", messageName(me)))
}
pub fn TableOfReal_TableOfReal_crossCorrelations(me: &TableOfReal, thee: &TableOfReal, by_columns: bool, center: bool, normalize: bool) -> R<TableOfReal> {
    if by_columns { TableOfReal_TableOfReal_columnCorrelations(me, thee, center, normalize) } else { TableOfReal_TableOfReal_rowCorrelations(me, thee, center, normalize) }
}
fn TableOfReal_TableOfReal_rowCorrelations(me: &TableOfReal, thee: &TableOfReal, centre: bool, normalize: bool) -> R<TableOfReal> {
    require(me.numberOfColumns == thee.numberOfColumns, || "Both tables should have the same number of columns.".into()).context(|| "TableOfReal with row correlations not created.".into())?;
    let (mut a, mut b) = (copiaMAT(&me.data), copiaMAT(&thee.data));
    if centre { centreEachRow_MAT_inout(&mut a); centreEachRow_MAT_inout(&mut b) }
    if normalize { MATnormalizeRows_inplace(&mut a, 2.0, 1.0); MATnormalizeRows_inplace(&mut b, 2.0, 1.0) }
    let mut him = TableOfReal_deMAT(mul_MAT(&a, &transpose_MAT(&b)))?;
    him.rowLabels = me.rowLabels.clone();
    him.columnLabels = thee.rowLabels.clone();
    Ok(him)
}
fn TableOfReal_TableOfReal_columnCorrelations(me: &TableOfReal, thee: &TableOfReal, center: bool, normalize: bool) -> R<TableOfReal> {
    require(me.numberOfRows == thee.numberOfRows, || "Both tables should have the same number of rows.".into()).context(|| "TableOfReal with column correlations not created.".into())?;
    let (mut a, mut b) = (copiaMAT(&me.data), copiaMAT(&thee.data));
    if center { centreEachColumn_MAT_inout(&mut a); centreEachColumn_MAT_inout(&mut b) }
    if normalize { MATnormalizeColumns_inplace(&mut a, 2.0, 1.0); MATnormalizeColumns_inplace(&mut b, 2.0, 1.0) }
    let mut him = TableOfReal_deMAT(mul_MAT(&transpose_MAT(&a), &b))?;
    him.rowLabels = me.columnLabels.clone();
    him.columnLabels = thee.columnLabels.clone();
    Ok(him)
}
pub fn TableOfReal_to_Matrix_interpolateOnRectangularGrid(me: &TableOfReal, xmin: f64, xmax: f64, nx: f64, ymin: f64, ymax: f64, ny: integer) -> R<Matrix> {
    (|| {
        require(me.numberOfColumns > 2, || "There should be at least three colums and three rows.".into())?;
        let c = |j| crate::comun::columna(&me.data, j);
        let (x, y) = (c(1), c(2));
        let w = newVECbiharmonic2DSplineInterpolation_getWeights(&x, &y, &c(3))?;
        let (dx, dy) = ((xmax - xmin) / nx, (ymax - ymin) / ny as f64);
        let mut thee = crate::fon::Matrix_create(xmin, xmax, nx as integer, dx, fma(0.5, dx, xmin), ymin, ymax, ny, dy, fma(0.5, dy, ymin));
        for irow in 1..=thee.z.nrow {
            let yp = fma((irow - 1) as f64, dy, thee.y1);
            for icol in 1..=thee.z.ncol { let xp = fma((icol - 1) as f64, dx, thee.x1); thee.z[(irow, icol)] = NUMbiharmonic2DSplineInterpolation(&x, &y, &w, xp, yp) }
        }
        Ok(thee)
    })().context(|| format!("{}: interpolation not finished.", messageName(me)))
}
fn TableOfReal_permuteRowElements_inplace(me: &mut TableOfReal, mut fromRow: integer, mut toRow: integer) -> R<()> {
    if fromRow == 0 && toRow == 0 { fromRow = 1; toRow = me.numberOfRows }
    require(fromRow <= toRow && fromRow >= 1 && toRow <= me.numberOfRows, || format!("The row range should be larger than 0 and smaller than {}", me.numberOfRows + 1))?;
    let mut permutation = Permutation_create(me.numberOfColumns, true);
    for r in fromRow..=toRow {
        Permutation_permuteRandomly_inplace(&mut permutation, 0, 0)?;
        let fila = me.data.row(r as usize).to_vec();
        for (x, p) in me.data.row_mut(r as usize).iter_mut().zip(&permutation.p) { *x = fila[*p as usize - 1] }
    }
    Ok(())
}
fn TableOfReal_permuteColumnElements_inplace(me: &mut TableOfReal, mut fromColumn: integer, mut toColumn: integer) -> R<()> {
    if fromColumn == 0 && toColumn == 0 { fromColumn = 1; toColumn = me.numberOfColumns }
    require(fromColumn <= toColumn && fromColumn >= 1 && toColumn <= me.numberOfColumns, || format!("The column range should be larger than 0 and smaller than {}", me.numberOfColumns + 1))?;
    let mut permutation = Permutation_create(me.numberOfRows, true);
    for c in fromColumn..=toColumn {
        Permutation_permuteRandomly_inplace(&mut permutation, 0, 0)?;
        let col = crate::comun::columna(&me.data, c);
        for (i, p) in permutation.p.iter().enumerate() { me.data[(i + 1, c as usize)] = col[*p as usize - 1] }
    }
    Ok(())
}
fn TableOfReal_shuffleCombinedRows(xShuffled: &mut TableOfReal, yShuffled: &mut TableOfReal, x: &TableOfReal, y: &TableOfReal) {
    let n = x.data.nrow;
    for (i, p) in Permutation_create((n + y.data.nrow) as integer, false).p.iter().enumerate() {
        let p = *p as usize;
        let de = if p > n { y.data.row(p - n) } else { x.data.row(p) };
        if i + 1 > n { yShuffled.data.row_mut(i + 1 - n) } else { xShuffled.data.row_mut(i + 1) }.copy_from_slice(de)
    }
}
fn vech(m: &MAT, diagonal: usize) -> VEC { let mut v = vec![]; for i in 1..=m.nrow { for j in 1..i + diagonal { v.push(m[(i, j)]) } } v }
fn TableOfReal_computeTestStatistic_WuEtAl1215(me: &TableOfReal, useCorrelation: bool) -> R<f64> {
    let thee = TableOfReal_to_Covariance(me)?;
    let raiz = (me.numberOfColumns as f64).sqrt();
    Ok(if useCorrelation { 1.0 - raiz / NUMnorm(&vech(&SSCP_to_Correlation(&thee).data, 0), 2.0) } else { 1.0 - NUMtrace(&thee.data) / (raiz * NUMnorm(&vech(&thee.data, 1), 2.0)) })
}
fn TableOfReal_computeTestStatistic_WuEtAl16(me: &TableOfReal, useCorrelation: bool) -> R<f64> {
    let thee = TableOfReal_to_Covariance(me)?;
    let v = vech(&if useCorrelation { SSCP_to_Correlation(&thee).data.clone() } else { thee.data.clone() }, 0);
    Ok(1.0 - NUMsum(&v) / (NUMnorm(&v, 2.0) * (v.len() as f64).sqrt()))
}
fn TableOfReal_computeTestStatistic_WuEtAl17(me: &TableOfReal, thee: &TableOfReal, useCorrelation: bool) -> R<f64> {
    let v = |x| -> R<VEC> { let c = TableOfReal_to_Covariance(x)?; Ok(if useCorrelation { vech(&SSCP_to_Correlation(&c).data, 0) } else { vech(&c.data, 1) }) };
    let (a, b) = (v(me)?, v(thee)?);
    Ok(1.0 - NUMinner(&a, &b) / (NUMnorm(&a, 2.0) * NUMnorm(&b, 2.0)))
}
fn prueba(numberOfPermutations: integer, inicial: f64, mut siguiente: impl FnMut(integer) -> R<f64>) -> R<f64> {
    let mut n = 0;
    for i in 1..=numberOfPermutations { if siguiente(i)? >= inicial { n += 1 } }
    Ok((1.0 + n as f64) / (1.0 + numberOfPermutations as f64))
}
pub fn TableOfReal_testSphericityOfCovariance(me: &TableOfReal, numberOfPermutations: integer, useCorrelation: bool) -> R<f64> {
    let mut thee = me.clone();
    TableOfReal_computeTestStatistic_WuEtAl1215(me, useCorrelation).and_then(|t| prueba(numberOfPermutations, t, |_| {
        TableOfReal_permuteRowElements_inplace(&mut thee, 0, 0)?;
        TableOfReal_permuteColumnElements_inplace(&mut thee, 0, 0)?;
        TableOfReal_computeTestStatistic_WuEtAl1215(&thee, useCorrelation)
    })).context(|| format!("{}: could not determine probability for sphericity.", messageName(me)))
}
pub fn TableOfReal_testCovarianceEqualsIdentityMatrix(me: &TableOfReal, numberOfPermutations: integer, useCorrelation: bool) -> R<f64> {
    let mut thee = me.clone();
    TableOfReal_computeTestStatistic_WuEtAl1215(me, useCorrelation).and_then(|t| prueba(numberOfPermutations, t, |_| {
        TableOfReal_permuteColumnElements_inplace(&mut thee, 0, 0)?;
        TableOfReal_computeTestStatistic_WuEtAl1215(&thee, useCorrelation)
    })).context(|| format!("{}: cannot determine probability for identity.", messageName(me)))
}
pub fn TableOfReal_testCovarianceCompoundSymmetry(me: &TableOfReal, numberOfPermutations: integer, useCorrelation: bool) -> R<f64> {
    let mut thee = me.clone();
    TableOfReal_computeTestStatistic_WuEtAl16(me, useCorrelation).and_then(|t| prueba(numberOfPermutations, t, |_| {
        TableOfReal_permuteRowElements_inplace(&mut thee, 0, 0)?;
        TableOfReal_computeTestStatistic_WuEtAl16(&thee, useCorrelation)
    })).context(|| format!("{}: cannot determine compound symmetry.", messageName(me)))
}
/// Como en Praat, las permutaciones pares escriben en las dos tablas de entrada.
pub fn TableOfReal_testEqualityOfCovariances(me: &mut TableOfReal, thee: &mut TableOfReal, numberOfPermutations: integer, useCorrelation: bool) -> R<f64> {
    let titulo = format!("{} & {}: could not determine probability for equality.", messageName(me), messageName(thee));
    (|| {
        require(me.numberOfColumns == thee.numberOfColumns, || "The number of columns of both TableOfReal should be equal.".into())?;
        let (mut a, mut b) = (me.clone(), thee.clone());
        let t = TableOfReal_computeTestStatistic_WuEtAl17(me, thee, useCorrelation)?;
        prueba(numberOfPermutations, t, |i| if i % 2 == 1 {
            TableOfReal_shuffleCombinedRows(&mut a, &mut b, me, thee);
            TableOfReal_computeTestStatistic_WuEtAl17(&a, &b, useCorrelation)
        } else {
            TableOfReal_shuffleCombinedRows(me, thee, &a, &b);
            TableOfReal_computeTestStatistic_WuEtAl17(me, thee, useCorrelation)
        })
    })().context(|| titulo)
}
fn formantes(tabla: &praat_objetos::clases::Table, desde: usize, filas: usize, etiqueta: usize, columnas: &[usize]) -> R<TableOfReal> {
    let mut thee = TableOfReal_create(filas as integer, columnas.len() as integer)?;
    for i in 1..=filas {
        let f = &tabla.rows.at[desde + i - 1].cells;
        TableOfReal_setRowLabel(&mut thee, i as integer, f[etiqueta - 1].string.as_deref());
        for (j, c) in columnas.iter().enumerate() { thee.data[(i, j + 1)] = praat_melder::ftoa::atof(f[c - 1].string.as_deref().unwrap()) }
    }
    for (j, c) in columnas.iter().enumerate() { TableOfReal_setColumnLabel(&mut thee, j as integer + 1, tabla.columnHeaders[c - 1].label.as_deref()) }
    Ok(thee)
}
fn TableOfReal_createPolsVanNieropData(choice: integer, include_levels: bool) -> R<TableOfReal> {
    let t = crate::dwtools::Table_dataSets::Table_create_polsVanNierop1973();
    formantes(&t, if choice == 2 { 600 } else { 0 }, if choice == 2 { 300 } else { 600 }, 4, if include_levels { &[5, 6, 7, 8, 9, 10] } else { &[5, 6, 7] })
}
pub fn TableOfReal_create_pols1973(include_levels: bool) -> R<TableOfReal> { TableOfReal_createPolsVanNieropData(1, include_levels) }
pub fn TableOfReal_create_vanNierop1973(include_levels: bool) -> R<TableOfReal> { TableOfReal_createPolsVanNieropData(2, include_levels) }
pub fn TableOfReal_create_weenink1983(option: integer) -> R<TableOfReal> {
    let t = crate::dwtools::Table_dataSets::Table_create_weenink1983();
    formantes(&t, match option { 1 => 0, 2 => 120, _ => 240 }, 120, 5, &[7, 8, 9])
}
