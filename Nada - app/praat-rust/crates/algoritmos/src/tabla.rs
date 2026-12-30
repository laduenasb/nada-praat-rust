// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo poco de stat/Table.cpp (Paul Boersma) que usan los algoritmos para devolver tablas. Las órdenes de Table van en otro crate.
use crate::comun::*;
use praat_melder::ftoa;
use praat_numeros::isundef;
use praat_objetos::clases::{Table, TableCell, TableColumnHeader, TableRow};

pub fn Table_createWithoutColumnNames(numberOfRows: integer, numberOfColumns: integer) -> Table {
    let mut me = Table::default();
    me.numberOfColumns = numberOfColumns;
    me.columnHeaders = vec![TableColumnHeader::default(); numberOfColumns as usize];
    for _ in 0..numberOfRows { Table_appendRow(&mut me) }
    me
}
pub fn Table_appendRow(me: &mut Table) {
    let mut r = TableRow::default();
    r.numberOfColumns = me.numberOfColumns;
    r.cells = vec![TableCell::default(); me.numberOfColumns as usize];
    me.rows.at.push(r);
}
pub fn Table_createWithColumnNames(numberOfRows: integer, nombres: &[&str]) -> Table {
    let mut me = Table_createWithoutColumnNames(numberOfRows, nombres.len() as integer);
    for (i, n) in nombres.iter().enumerate() { Table_renameColumn_e(&mut me, i as integer + 1, n) }
    me
}
pub fn Table_renameColumn_e(me: &mut Table, columna: integer, nombre: &str) { me.columnHeaders[columna as usize - 1].label = Some(nombre.into()) }
pub fn Table_setStringValue(me: &mut Table, fila: integer, columna: integer, valor: &str) {
    me.rows.at[fila as usize - 1].cells[columna as usize - 1].string = Some(valor.into());
    me.columnHeaders[columna as usize - 1].numericized = 0;
}
pub fn Table_setNumericValue(me: &mut Table, fila: integer, columna: integer, valor: f64) { Table_setStringValue(me, fila, columna, &ftoa::double(valor)) }
/// Solo para columnas escritas con Table_setNumericValue.
pub fn Table_getMean(me: &Table, columna: integer) -> R<f64> {
    if me.rows.at.is_empty() { return Ok(f64::NAN) }
    let mut sum = Largo::from(0.0);
    for (i, r) in me.rows.at.iter().enumerate() {
        let x: f64 = r.cells[columna as usize - 1].string.as_deref().and_then(|s| s.parse().ok()).unwrap_or(f64::NAN);
        if isundef(x) {
            let titulo = me.columnHeaders[columna as usize - 1].label.clone().unwrap_or_else(|| columna.to_string());
            return throw(format!("{}: the cell in row {} of column “{titulo}” is undefined.", messageName(me), i + 1)).context(|| format!("{}: cannot compute mean of column {columna}.", messageName(me)))
        }
        sum += Largo::from(x);
    }
    Ok(f64::from(sum) / me.rows.at.len() as f64)
}
pub fn Table_checkSpecifiedColumnNumberWithinRange(me: &Table, columna: integer) -> R<()> {
    require(columna >= 1, || format!("{}: the requested column number is {columna}, but should be at least 1.", messageName(me)))?;
    require(columna <= me.numberOfColumns, || format!("{}: the requested column number is {columna}, but should be at most my number of columns ({}).", messageName(me), me.numberOfColumns))
}
/// stat/Table.cpp: una columna que no es numérica se numera por orden alfabético, y eso queda en la tabla.
/// Quien solo tiene la tabla prestada para leer trabaja sobre `numerable`.
pub fn Table_getNumericValue_a(me: &mut Table, fila: integer, columna: integer) -> f64 {
    crate::dwtools::Table_extensions::Table_numericize_a(me, columna);
    me.rows.at[fila as usize - 1].cells[columna as usize - 1].number
}
/// Una copia en la que numerar columnas (la numeración es solo un apunte: no se guarda con la tabla ni cambia su orden).
pub fn numerable(me: &Table) -> Table { me.clone() }
pub fn Table_appendColumn(me: &mut Table, nombre: &str) {
    me.numberOfColumns += 1;
    me.columnHeaders.push(TableColumnHeader::default());
    for r in &mut me.rows.at { r.numberOfColumns += 1; r.cells.push(TableCell::default()) }
    let c = me.numberOfColumns;
    Table_renameColumn_e(me, c, nombre);
}
