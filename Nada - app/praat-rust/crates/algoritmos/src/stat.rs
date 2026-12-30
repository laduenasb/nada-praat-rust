// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo que hace falta de stat/TableOfReal.cpp (Paul Boersma 1992-2025). Las órdenes de stat/ no se cuentan aquí.
use crate::comun::*;
use crate::tabla::*;
use praat_objetos::clases::{Matrix, Strings, Table, TableOfReal};

pub fn TableOfReal_init(me: &mut TableOfReal, numberOfRows: integer, numberOfColumns: integer) -> R<()> {
    if numberOfRows < 1 || numberOfColumns < 1 { return throw("Cannot create cell-less table.") }
    me.numberOfRows = numberOfRows;
    me.numberOfColumns = numberOfColumns;
    me.rowLabels = vec![None; numberOfRows as usize];
    me.columnLabels = vec![None; numberOfColumns as usize];
    me.data = MAT::zero(numberOfRows as usize, numberOfColumns as usize);
    Ok(())
}
pub fn TableOfReal_create(numberOfRows: integer, numberOfColumns: integer) -> R<TableOfReal> {
    let mut me = TableOfReal::default();
    TableOfReal_init(&mut me, numberOfRows, numberOfColumns).context(|| "TableOfReal not created.".into())?;
    Ok(me)
}
/// TableOfReal con estos datos y sin rótulos.
pub fn TableOfReal_deMAT(data: MAT) -> R<TableOfReal> {
    let mut me = TableOfReal_create(data.nrow as integer, data.ncol as integer)?;
    me.data = data;
    Ok(me)
}
pub fn TableOfReal_rowLabelToIndex(me: &TableOfReal, label: &str) -> integer { me.rowLabels.iter().position(|x| x.as_deref() == Some(label)).map_or(0, |i| i as integer + 1) }
pub fn TableOfReal_columnLabelToIndex(me: &TableOfReal, label: &str) -> integer { me.columnLabels.iter().position(|x| x.as_deref() == Some(label)).map_or(0, |i| i as integer + 1) }
pub fn TableOfReal_getColumnMean(me: &TableOfReal, c: integer) -> f64 { if c < 1 || c > me.numberOfColumns { undefined } else { praat_numeros::NUMmean(&columna(&me.data, c)) } }
pub fn TableOfReal_getColumnStdev(me: &TableOfReal, c: integer) -> f64 { if c < 1 || c > me.numberOfColumns || me.numberOfRows < 2 { undefined } else { praat_numeros::NUMstdev(&columna(&me.data, c)) } }
pub fn TableOfReal_setRowLabel(me: &mut TableOfReal, i: integer, label: Option<&str>) { if i >= 1 && i <= me.numberOfRows { me.rowLabels[i as usize - 1] = label.map(Into::into) } }
pub fn TableOfReal_setColumnLabel(me: &mut TableOfReal, i: integer, label: Option<&str>) { if i >= 1 && i <= me.numberOfColumns { me.columnLabels[i as usize - 1] = label.map(Into::into) } }
pub fn copyRow(me: &TableOfReal, myRow: integer, thee: &mut TableOfReal, thyRow: integer) {
    thee.rowLabels[thyRow as usize - 1] = me.rowLabels[myRow as usize - 1].clone();
    thee.data.row_mut(thyRow as usize).copy_from_slice(me.data.row(myRow as usize));
}
pub fn TableOfReal_extractRowsByNumber(me: &TableOfReal, rowNumbers: &[integer]) -> R<TableOfReal> {
    (|| {
        let mut you = TableOfReal_create(rowNumbers.len() as integer, me.numberOfColumns)?;
        you.columnLabels = me.columnLabels.clone();
        for (i, r) in rowNumbers.iter().enumerate() {
            require(*r >= 1 && *r <= me.numberOfRows, || format!("{}: row number ({r}) should be between 1 and my number of rows ({}).", messageName(me), me.numberOfRows))?;
            copyRow(me, *r, &mut you, i as integer + 1);
        }
        Ok(you)
    })().context(|| format!("{}: rows not extracted.", messageName(me)))
}
pub fn TableOfReal_extractRowLabelsAsStrings(me: &TableOfReal) -> Strings {
    Strings { numberOfStrings: me.numberOfRows, strings: me.rowLabels.iter().map(|x| Some(x.clone().unwrap_or_default())).collect(), ..Default::default() }
}
pub fn TableOfReal_extractColumnLabelsAsStrings(me: &TableOfReal) -> Strings {
    Strings { numberOfStrings: me.numberOfColumns, strings: me.columnLabels.iter().map(|x| Some(x.clone().unwrap_or_default())).collect(), ..Default::default() }
}
fn TableOfReal_sort(me: &mut TableOfReal, useLabels: bool, column1: integer, column2: integer) {
    let n = me.numberOfRows as usize;
    let c = me.data.ncol;
    for i in 1..n {
        for j in i + 1..=n {
            // Sin rótulo va después de cualquier rótulo.
            let mut orden = if !useLabels { std::cmp::Ordering::Equal } else {
                match (&me.rowLabels[i - 1], &me.rowLabels[j - 1]) { (Some(a), Some(b)) => a.chars().cmp(b.chars()), (Some(_), None) => std::cmp::Ordering::Greater, (None, Some(_)) => std::cmp::Ordering::Less, _ => std::cmp::Ordering::Equal }
            };
            for col in [column1, column2] {
                if orden.is_eq() && col > 0 && col <= me.numberOfColumns { orden = me.data[(i, col as usize)].partial_cmp(&me.data[(j, col as usize)]).unwrap_or(std::cmp::Ordering::Equal) }
            }
            if orden.is_gt() {
                me.rowLabels.swap(i - 1, j - 1);
                for k in 0..c { me.data.cells.swap((i - 1) * c + k, (j - 1) * c + k) }
            }
        }
    }
}
pub fn TableOfReal_sortByLabel(me: &mut TableOfReal, column1: integer, column2: integer) { TableOfReal_sort(me, true, column1, column2) }
pub fn TableOfReal_sortByColumn(me: &mut TableOfReal, column1: integer, column2: integer) { TableOfReal_sort(me, false, column1, column2) }
pub fn TablesOfReal_append(me: &TableOfReal, thee: &TableOfReal) -> R<TableOfReal> {
    if thee.numberOfColumns != me.numberOfColumns { return throw(format!("Numbers of columns are {} and {} but should be equal.", me.numberOfColumns, thee.numberOfColumns)).context(|| "TableOfReal objects not appended.".into()) }
    let mut him = me.clone();
    him.numberOfRows += thee.numberOfRows;
    him.rowLabels.extend(thee.rowLabels.iter().cloned());
    him.data = MAT { nrow: him.numberOfRows as usize, ncol: me.data.ncol, cells: [&me.data.cells[..], &thee.data.cells[..]].concat() };
    Ok(him)
}
pub fn Table_to_TableOfReal(me: &Table, mut labelColumn: integer) -> R<TableOfReal> {
    if labelColumn < 1 || labelColumn > me.numberOfColumns { labelColumn = 0 }
    let cols: Vec<integer> = (1..=me.numberOfColumns).filter(|c| *c != labelColumn).collect();
    let mut thee = TableOfReal_create(me.rows.at.len() as integer, cols.len() as integer).context(|| format!("{}: not converted to TableOfReal.", messageName(me)))?;
    let mut t = numerable(me);
    for (k, c) in cols.iter().enumerate() {
        thee.columnLabels[k] = me.columnHeaders[*c as usize - 1].label.clone();
        for i in 1..=me.rows.at.len() { thee.data[(i, k + 1)] = Table_getNumericValue_a(&mut t, i as integer, *c) }
    }
    if labelColumn > 0 { for (i, r) in me.rows.at.iter().enumerate() { thee.rowLabels[i] = Some(r.cells[labelColumn as usize - 1].string.clone().unwrap_or_default()) } }
    Ok(thee)
}
pub fn TableOfReal_to_Table(me: &TableOfReal, nameOfFirstColumn: &str) -> Table {
    let mut thee = Table_createWithoutColumnNames(me.numberOfRows, me.numberOfColumns + 1);
    let rotulo = |x: &Option<String>| x.clone().filter(|x| !x.is_empty()).unwrap_or("?".into());
    Table_renameColumn_e(&mut thee, 1, nameOfFirstColumn);
    for c in 1..=me.numberOfColumns as usize { thee.columnHeaders[c].label = Some(rotulo(&me.columnLabels[c - 1])) }
    for i in 1..=me.numberOfRows as usize {
        Table_setStringValue(&mut thee, i as integer, 1, &rotulo(&me.rowLabels[i - 1]));
        for c in 1..=me.numberOfColumns as usize { Table_setNumericValue(&mut thee, i as integer, c as integer + 1, me.data[(i, c)]) }
    }
    thee
}
/// fon/Matrix.cpp
pub fn Matrix_to_TableOfReal(me: &Matrix) -> R<TableOfReal> { TableOfReal_deMAT(me.z.clone()) }
pub fn TableOfReal_to_Matrix(me: &TableOfReal) -> Matrix { let mut t = crate::fon::Matrix_createSimple(me.numberOfRows, me.numberOfColumns); t.z = me.data.clone(); t }
