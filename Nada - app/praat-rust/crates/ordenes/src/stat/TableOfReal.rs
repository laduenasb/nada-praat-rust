// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/TableOfReal.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn TableOfReal_init(me: &mut TableOfReal, numberOfRows: i64, numberOfColumns: i64) -> R<()> {
    if numberOfRows < 1 || numberOfColumns < 1 {
        return throw("Cannot create cell-less table.");
    }
    me.numberOfRows = numberOfRows;
    me.numberOfColumns = numberOfColumns;
    me.rowLabels = vec![None; (numberOfRows) as usize];
    me.columnLabels = vec![None; (numberOfColumns) as usize];
    me.data = MAT::zero((me.numberOfRows) as usize, (me.numberOfColumns) as usize);
    Ok(())
}
pub fn TableOfReal_create(numberOfRows: i64, numberOfColumns: i64) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut me = TableOfReal::default();
        TableOfReal_init(&mut me, numberOfRows, numberOfColumns)?;
        Ok(me)
    })().context(|| "TableOfReal not created.".into())
}
pub fn TableOfReal_rowLabelToIndex(me: &TableOfReal, label: &str) -> i64 {
    for irow in 1..=me.numberOfRows {
        if me.rowLabels[u(irow)].is_some() && s(&me.rowLabels[u(irow)]) == label {
            return irow;
        }
    }
    0
}
pub fn TableOfReal_columnLabelToIndex(me: &TableOfReal, label: &str) -> i64 {
    for icol in 1..=me.numberOfColumns {
        if me.columnLabels[u(icol)].is_some() && s(&me.columnLabels[u(icol)]) == label {
            return icol;
        }
    }
    0
}
pub fn TableOfReal_getColumnMean(me: &TableOfReal, columnNumber: i64) -> f64 {
    if columnNumber < 1 || columnNumber > me.numberOfColumns {
        return undefined;
    }
    NUMmean(&columna(&me.data, columnNumber as usize).vec())
}
pub fn TableOfReal_getColumnStdev(me: &TableOfReal, columnNumber: i64) -> f64 {
    if columnNumber < 1 || columnNumber > me.numberOfColumns {
        return undefined;
    }
    if me.numberOfRows < 2 {
        return undefined;
    }
    NUMstdev(&columna(&me.data, columnNumber as usize).vec())
}
pub fn TableOfReal_removeRow(me: &mut TableOfReal, rowNumber: i64) -> R<()> {
    (|| -> R<()> {
        if !(me.numberOfRows > 1) { return throw(format!("{} has only one row, and a TableOfReal without rows cannot exist.", messageName(me))); }
        if !(rowNumber > 0 && rowNumber <= me.numberOfRows) { return throw(format!("No row {}.", rowNumber)); }
        let mut newData = MAT::zero((me.numberOfRows - 1) as usize, (me.numberOfColumns) as usize);
        for icol in 1..=me.numberOfColumns {
            for irow in 1..rowNumber {
                newData[p(irow, icol)] = me.data[p(irow, icol)];
            }
            for irow in rowNumber..me.numberOfRows {
                newData[p(irow, icol)] = me.data[p(irow + 1, icol)];
            }
        }
        for irow in rowNumber..me.numberOfRows {
            me.rowLabels[u(irow)] = me.rowLabels[u(irow + 1)].clone();
        }
        me.rowLabels[u(me.numberOfRows)] = Default::default();
        me.rowLabels.pop();
        me.data = newData;
        me.numberOfRows -= 1;
        Ok(())
    })().context(|| format!("{}: row {} not removed.", messageName(me), rowNumber))
}
pub fn TableOfReal_insertRow(me: &mut TableOfReal, rowNumber: i64) -> R<()> {
    (|| -> R<()> {
        if rowNumber < 1 || rowNumber > me.numberOfRows + 1 {
            return throw(format!("Cannot create row {}.", rowNumber));
        }
        let mut newData = MAT::zero((me.numberOfRows + 1) as usize, (me.numberOfColumns) as usize);
        let mut newRowLabels = vec![None; u(me.numberOfRows + 2)];
        for irow in 1..rowNumber {
            newRowLabels[u(irow)] = me.rowLabels[u(irow)].clone();
            for icol in 1..=me.numberOfColumns {
                newData[p(irow, icol)] = me.data[p(irow, icol)];
            }
        }
        for irow in (rowNumber + 1..=me.numberOfRows + 1).rev() {
            newRowLabels[u(irow)] = me.rowLabels[u(irow - 1)].clone();
            for icol in 1..=me.numberOfColumns {
                newData[p(irow, icol)] = me.data[p(irow - 1, icol)];
            }
        }
        me.rowLabels = std::mem::take(&mut newRowLabels);
        me.data = newData;
        me.numberOfRows += 1;
        Ok(())
    })().context(|| format!("{}: row at position {} not inserted.", messageName(me), rowNumber))
}
pub fn TableOfReal_removeColumn(me: &mut TableOfReal, columnNumber: i64) -> R<()> {
    (|| -> R<()> {
        if me.numberOfColumns == 1 {
            return throw("Cannot remove the only column.");
        }
        if columnNumber < 1 || columnNumber > me.numberOfColumns {
            return throw(format!("No column {}.", columnNumber));
        }
        let mut newData = MAT::zero((me.numberOfRows) as usize, (me.numberOfColumns - 1) as usize);
        for irow in 1..=me.numberOfRows {
            for icol in 1..columnNumber {
                newData[p(irow, icol)] = me.data[p(irow, icol)];
            }
            for icol in columnNumber..me.numberOfColumns {
                newData[p(irow, icol)] = me.data[p(irow, icol + 1)];
            }
        }
        for icol in columnNumber..me.numberOfColumns {
            me.columnLabels[u(icol)] = me.columnLabels[u(icol + 1)].clone();
        }
        me.columnLabels[u(me.numberOfColumns)] = Default::default();
        me.columnLabels.pop();
        me.data = newData;
        me.numberOfColumns -= 1;
        Ok(())
    })().context(|| format!("{}: column {} not removed.", messageName(me), columnNumber))
}
pub fn TableOfReal_insertColumn(me: &mut TableOfReal, columnNumber: i64) -> R<()> {
    (|| -> R<()> {
        if columnNumber < 1 || columnNumber > me.numberOfColumns + 1 {
            return throw(format!("Cannot create column {}.", columnNumber));
        }
        let mut newData = MAT::zero((me.numberOfRows) as usize, (me.numberOfColumns + 1) as usize);
        let mut newColumnLabels = vec![None; u(me.numberOfColumns + 2)];
        for j in 1..columnNumber {
            newColumnLabels[u(j)] = me.columnLabels[u(j)].clone();
            for i in 1..=me.numberOfRows {
                newData[p(i, j)] = me.data[p(i, j)];
            }
        }
        for j in (columnNumber + 1..=me.numberOfColumns + 1).rev() {
            newColumnLabels[u(j)] = me.columnLabels[u(j - 1)].clone();
            for i in 1..=me.numberOfRows {
                newData[p(i, j)] = me.data[p(i, j - 1)];
            }
        }
        me.columnLabels = std::mem::take(&mut newColumnLabels);
        me.data = newData;
        me.numberOfColumns += 1;
        Ok(())
    })().context(|| format!("{}: column at position {} not inserted.", messageName(me), columnNumber))
}
pub fn TableOfReal_setRowLabel(me: &mut TableOfReal, rowNumber: i64, label: &str) -> R<()> {
    (|| -> R<()> {
        if rowNumber < 1 || rowNumber > me.numberOfRows {
            return Ok(());
        }
        me.rowLabels[u(rowNumber)] = Some(label.to_string());
        Ok(())
    })().context(|| format!("{}: label of row {} not set.", messageName(me), rowNumber))
}
pub fn TableOfReal_setColumnLabel(me: &mut TableOfReal, columnNumber: i64, label: &str) -> R<()> {
    (|| -> R<()> {
        if columnNumber < 1 || columnNumber > me.numberOfColumns {
            return Ok(());
        }
        me.columnLabels[u(columnNumber)] = Some(label.to_string());
        Ok(())
    })().context(|| format!("{}: label of column {} not set.", messageName(me), columnNumber))
}
pub fn copyRowLabels(me: &TableOfReal, thee: &mut TableOfReal) {
    for irow in 1..=me.numberOfRows {
        thee.rowLabels[u(irow)] = me.rowLabels[u(irow)].clone();
    }
}
pub fn copyColumnLabels(me: &TableOfReal, thee: &mut TableOfReal) {
    for icol in 1..=me.numberOfColumns {
        thee.columnLabels[u(icol)] = me.columnLabels[u(icol)].clone();
    }
}
pub fn copyRow(me: &TableOfReal, myRow: i64, thee: &mut TableOfReal, thyRow: i64) {
    thee.rowLabels[u(thyRow)] = me.rowLabels[u(myRow)].clone();
    for icol in 1..=me.numberOfColumns {
        thee.data[p(thyRow, icol)] = me.data[p(myRow, icol)];
    }
}
pub fn copyColumn(me: &TableOfReal, myCol: i64, thee: &mut TableOfReal, thyCol: i64) {
    thee.columnLabels[u(thyCol)] = me.columnLabels[u(myCol)].clone();
    for irow in 1..=me.numberOfRows {
        thee.data[p(irow, thyCol)] = me.data[p(irow, myCol)];
    }
}
pub fn TableOfReal_extractRowsWhereColumn(me: &TableOfReal, column: i64, which: kMelder_number, criterion: f64) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        if column < 1 || column > me.numberOfColumns {
            return throw(format!("No such column: {}.", column));
        }
        let mut n = 0;
        for irow in 1..=me.numberOfRows {
            if Melder_numberMatchesCriterion(me.data[p(irow, column)], which, criterion) {
                n += 1;
            }
        }
        if n == 0 {
            return throw("No row matches this criterion.");
        }
        let mut thee = TableOfReal_create(n, me.numberOfColumns)?;
        copyColumnLabels(me, &mut thee);
        n = 0;
        for irow in 1..=me.numberOfRows {
            if Melder_numberMatchesCriterion(me.data[p(irow, column)], which, criterion) {
                copyRow(me, irow, &mut thee, { n += 1; n });
            }
        }
        Ok(thee)
    })().context(|| format!("{}: rows not extracted.", messageName(me)))
}
pub fn TableOfReal_extractRowsWhoseLabel(me: &TableOfReal, which: kMelder_string, criterion: &str) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut n = 0;
        for irow in 1..=me.numberOfRows {
            if Melder_stringMatchesCriterion(s(&me.rowLabels[u(irow)]), which, criterion, true)? {
                n += 1;
            }
        }
        if n == 0 {
            return throw("No row matches this criterion.");
        }
        let mut thee = TableOfReal_create(n, me.numberOfColumns)?;
        copyColumnLabels(me, &mut thee);
        n = 0;
        for irow in 1..=me.numberOfRows {
            if Melder_stringMatchesCriterion(s(&me.rowLabels[u(irow)]), which, criterion, true)? {
                copyRow(me, irow, &mut thee, { n += 1; n });
            }
        }
        Ok(thee)
    })().context(|| format!("{}: rows not extracted.", messageName(me)))
}
pub fn TableOfReal_extractColumnsWhereRow(me: &TableOfReal, row: i64, which: kMelder_number, criterion: f64) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        if row < 1 || row > me.numberOfRows {
            return throw(format!("No such row: {}.", row));
        }
        let mut n = 0;
        for icol in 1..=me.numberOfColumns {
            if Melder_numberMatchesCriterion(me.data[p(row, icol)], which, criterion) {
                n += 1;
            }
        }
        if n == 0 {
            return throw("No column matches this criterion.");
        }
        let mut thee = TableOfReal_create(me.numberOfRows, n)?;
        copyRowLabels(me, &mut thee);
        n = 0;
        for icol in 1..=me.numberOfColumns {
            if Melder_numberMatchesCriterion(me.data[p(row, icol)], which, criterion) {
                copyColumn(me, icol, &mut thee, { n += 1; n });
            }
        }
        Ok(thee)
    })().context(|| format!("{}: columns not extracted.", messageName(me)))
}
pub fn TableOfReal_extractColumnsWhoseLabel(me: &TableOfReal, which: kMelder_string, criterion: &str) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut n = 0;
        for icol in 1..=me.numberOfColumns {
            if Melder_stringMatchesCriterion(s(&me.columnLabels[u(icol)]), which, criterion, true)? {
                n += 1;
            }
        }
        if n == 0 {
            return throw("No column matches this criterion.");
        }
        let mut thee = TableOfReal_create(me.numberOfRows, n)?;
        copyRowLabels(me, &mut thee);
        n = 0;
        for icol in 1..=me.numberOfColumns {
            if Melder_stringMatchesCriterion(s(&me.columnLabels[u(icol)]), which, criterion, true)? {
                copyColumn(me, icol, &mut thee, { n += 1; n });
            }
        }
        Ok(thee)
    })().context(|| format!("{}: columns not extracted.", messageName(me)))
}
pub fn TableOfReal_checkRowNumberWithinRange(me: &TableOfReal, rowNumber: i64) -> R<()> {
    if !(rowNumber >= 1 && rowNumber <= me.data.nrow as i64) { return throw(format!("{}: row number ({}) should be between 1 and my number of rows ({}).", messageName(me), rowNumber, me.data.nrow as i64)); }
    Ok(())
}
pub fn TableOfReal_checkColumnNumberWithinRange(me: &TableOfReal, columnNumber: i64) -> R<()> {
    if !(columnNumber >= 1 && columnNumber <= me.data.ncol as i64) { return throw(format!("{}: column number ({}) should be between 1 and my number of rows ({}).", messageName(me), columnNumber, me.data.ncol as i64)); }
    Ok(())
}
pub fn TableOfReal_extractRowsByNumber(me: &TableOfReal, rowNumbers: &[i64]) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut you = TableOfReal_create(rowNumbers.len() as i64, me.numberOfColumns)?;
        copyColumnLabels(me, &mut you);
        for ielement in 1..=rowNumbers.len() as i64 {
            TableOfReal_checkRowNumberWithinRange(me, rowNumbers[u(ielement)])?;
            copyRow(me, rowNumbers[u(ielement)], &mut you, ielement);
        }
        Ok(you)
    })().context(|| format!("{}: rows not extracted.", messageName(me)))
}
pub fn TableOfReal_extractColumnsByNumber(me: &TableOfReal, columnNumbers: &[i64]) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut you = TableOfReal_create(me.numberOfRows, columnNumbers.len() as i64)?;
        copyRowLabels(me, &mut you);
        for ielement in 1..=columnNumbers.len() as i64 {
            TableOfReal_checkColumnNumberWithinRange(me, columnNumbers[u(ielement)])?;
            copyColumn(me, columnNumbers[u(ielement)], &mut you, ielement);
        }
        Ok(you)
    })().context(|| format!("{}: columns not extracted.", messageName(me)))
}
// REVISAR: campo .numericResult; función Formula_compile; función Formula_run; instrucción: esperaba ; y hay: kFormula_EXPRESSION_TYPE_NUMERIC , true ) ; Formula_Result result ; integer numberOfElements = 0 ; for; nombre Formula_Result; nombre kFormula_EXPRESSION_TYPE_NUMERIC; nombre result
pub fn TableOfReal_extractRowsWhere(me: &TableOfReal, condicion: &mut dyn FnMut(i64, i64) -> R<f64>) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut numberOfElements = 0;
        for irow in 1..=me.numberOfRows {
            for icol in 1..=me.numberOfColumns {
                if condicion(irow, icol)? != 0.0 {
                    numberOfElements += 1;
                    break;
                }
            }
        }
        if numberOfElements < 1 {
            return throw("No rows match this condition.");
        }
        let mut thee = TableOfReal_create(numberOfElements, me.numberOfColumns)?;
        copyColumnLabels(me, &mut thee);
        numberOfElements = 0;
        for irow in 1..=me.numberOfRows {
            for icol in 1..=me.numberOfColumns {
                if condicion(irow, icol)? != 0.0 {
                    copyRow(me, irow, &mut thee, { numberOfElements += 1; numberOfElements });
                    break;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: rows not extracted.", messageName(me)))
}
// REVISAR: campo .numericResult; función Formula_compile; función Formula_run; instrucción: esperaba ; y hay: kFormula_EXPRESSION_TYPE_NUMERIC , true ) ; Formula_Result result ; integer numberOfElements = 0 ; for; nombre Formula_Result; nombre kFormula_EXPRESSION_TYPE_NUMERIC; nombre result
pub fn TableOfReal_extractColumnsWhere(me: &TableOfReal, condicion: &mut dyn FnMut(i64, i64) -> R<f64>) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut numberOfElements = 0;
        for icol in 1..=me.numberOfColumns {
            for irow in 1..=me.numberOfRows {
                if condicion(irow, icol)? != 0.0 {
                    numberOfElements += 1;
                    break;
                }
            }
        }
        if numberOfElements < 1 {
            return throw("No columns match this condition.");
        }
        let mut thee = TableOfReal_create(me.numberOfRows, numberOfElements)?;
        copyRowLabels(me, &mut thee);
        numberOfElements = 0;
        for icol in 1..=me.numberOfColumns {
            for irow in 1..=me.numberOfRows {
                if condicion(irow, icol)? != 0.0 {
                    copyColumn(me, icol, &mut thee, { numberOfElements += 1; numberOfElements });
                    break;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: columns not extracted.", messageName(me)))
}
pub fn TableOfReal_extractRowLabelsAsStrings(me: &TableOfReal) -> R<Strings> {
    (|| -> R<Strings> {
        let mut thee = Strings::default();
        thee.strings = vec![None; (me.numberOfRows) as usize];
        thee.numberOfStrings = me.numberOfRows;
        for irow in 1..=me.numberOfRows {
            thee.strings[u(irow)] = Some(if me.rowLabels[u(irow)].is_some() { s(&me.rowLabels[u(irow)]) } else { "" }.to_string());
        }
        Ok(thee)
    })().context(|| format!("{}: row labels not extracted.", messageName(me)))
}
pub fn TableOfReal_extractColumnLabelsAsStrings(me: &TableOfReal) -> R<Strings> {
    (|| -> R<Strings> {
        let mut thee = Strings::default();
        thee.strings = vec![None; (me.numberOfColumns) as usize];
        thee.numberOfStrings = me.numberOfColumns;
        for icol in 1..=me.numberOfColumns {
            thee.strings[u(icol)] = Some(if me.columnLabels[u(icol)].is_some() { s(&me.columnLabels[u(icol)]) } else { "" }.to_string());
        }
        Ok(thee)
    })().context(|| format!("{}: column labels not extracted.", messageName(me)))
}
pub fn NUMrationalize(x: f64, numerator: &mut i64, denominator: &mut i64) -> R<()> {
    let epsilon = 1e-6;
    *numerator = 1;
    *denominator = 1;
    while *denominator <= 100000 {
        let numerator_d = x * *denominator as f64;
        let rounded = Melder_iround(numerator_d)?;
        if fabs(rounded as f64 - numerator_d) < epsilon {
            *numerator = rounded;
            return Ok(());
        }
        (*denominator) += 1;
    }
    *denominator = 0;
    Ok(())
}
// REVISAR: función Melder8_integer; función snprintf; instrucción: esperaba ; y hay: { char formatString [ 40 ] ; if ( iformat; nombre char; nombre formatString
pub fn fixRows(me: &TableOfReal, rowmin: &mut i64, rowmax: &mut i64) {
    if *rowmax < *rowmin {
        *rowmin = 1;
        *rowmax = me.numberOfRows;
    } else if *rowmin < 1 {
        *rowmin = 1;
    } else if *rowmax > me.numberOfRows {
        *rowmax = me.numberOfRows;
    }
}
pub fn fixColumns(me: &TableOfReal, colmin: &mut i64, colmax: &mut i64) {
    if *colmax < *colmin {
        *colmin = 1;
        *colmax = me.numberOfColumns;
    } else if *colmin < 1 {
        *colmin = 1;
    } else if *colmax > me.numberOfColumns {
        *colmax = me.numberOfColumns;
    }
}
// REVISAR: campo o:TableOfReal.classInfo
pub fn TablesOfReal_append(me: &TableOfReal, thee: &TableOfReal) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        if thee.numberOfColumns != me.numberOfColumns {
            return throw(format!("Numbers of columns are {} and {} but should be equal.", me.numberOfColumns, thee.numberOfColumns));
        }
        let mut him = TableOfReal::default();
        TableOfReal_init(&mut him, me.numberOfRows + thee.numberOfRows, me.numberOfColumns)?;
        for icol in 1..=me.numberOfColumns {
            TableOfReal_setColumnLabel(&mut him, icol, s(&me.columnLabels[u(icol)]))?;
        }
        for irow in 1..=me.numberOfRows {
            TableOfReal_setRowLabel(&mut him, irow, s(&me.rowLabels[u(irow)]))?;
            for icol in 1..=me.numberOfColumns {
                him.data[p(irow, icol)] = me.data[p(irow, icol)];
            }
        }
        for irow in 1..=thee.numberOfRows {
            let hisRow = irow + me.numberOfRows;
            TableOfReal_setRowLabel(&mut him, hisRow, s(&thee.rowLabels[u(irow)]))?;
            for icol in 1..=me.numberOfColumns {
                him.data[p(hisRow, icol)] = thee.data[p(irow, icol)];
            }
        }
        Ok(him)
    })().context(|| "TableOfReal objects not appended.".into())
}
// REVISAR: campo o:OrderedOf.at; campo o:OrderedOf.size; campo o:TableOfReal.classInfo
pub fn TablesOfReal_appendMany(me: &[&TableOfReal]) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        if me.is_empty() {
            return throw("Cannot add zero tables.");
        }
        let mut thee = me[0];
        let mut totalNumberOfRows = thee.numberOfRows;
        let numberOfColumns = thee.numberOfColumns;
        for itab in 2..=me.len() as i64 {
            thee = me[u(itab)];
            totalNumberOfRows += thee.numberOfRows;
            if thee.numberOfColumns != numberOfColumns {
                return throw("Numbers of columns do not match.");
            }
        }
        let mut him = TableOfReal::default();
        TableOfReal_init(&mut him, totalNumberOfRows, numberOfColumns)?;
        for icol in 1..=numberOfColumns {
            TableOfReal_setColumnLabel(&mut him, icol, s(&thee.columnLabels[u(icol)]))?;
        }
        totalNumberOfRows = 0;
        for itab in 1..=me.len() as i64 {
            thee = me[u(itab)];
            for irow in 1..=thee.numberOfRows {
                totalNumberOfRows += 1;
                TableOfReal_setRowLabel(&mut him, totalNumberOfRows, s(&thee.rowLabels[u(irow)]))?;
                for icol in 1..=numberOfColumns {
                    him.data[p(totalNumberOfRows, icol)] = thee.data[p(irow, icol)];
                }
            }
        }
        Ok(him)
    })().context(|| "TableOfReal objects not appended.".into())
}
// REVISAR: instrucción: esperaba ; y hay: ( compare > 0 ) goto swap ; } else { goto swap ;; instrucción: esperaba ; y hay: ] [ column1 ] ) goto swap ; } if ( column2 > 0; instrucción: esperaba ; y hay: ] [ column2 ] ) goto swap ; } continue ; swap : std; instrucción: esperaba ; y hay: swap ; } continue ; swap : std :: swap ( my rowLabels [; instrucción: esperaba ; y hay: swap ; } else { goto swap ; } } else if ( my; nombre goto; nombre swap
pub fn TableOfReal_sort(me: &mut TableOfReal, useLabels: bool, column1: i64, column2: i64) {
    for irow in 1..me.numberOfRows {
        for jrow in irow + 1..=me.numberOfRows {
            // 1: cambiar; -1: dejar; 0: seguir con la siguiente clave
            let columna = |c: i64| if c < 1 || c > me.numberOfColumns { 0 } else { let (a, b) = (me.data[p(irow, c)], me.data[p(jrow, c)]); if a < b { -1 } else if a > b { 1 } else { 0 } };
            let mut orden = 0;
            if useLabels {
                orden = match (&me.rowLabels[u(irow)], &me.rowLabels[u(jrow)]) { (Some(a), Some(b)) => str32cmp(a, b), (Some(_), None) => 1, (None, Some(_)) => -1, _ => 0 };
            }
            if orden == 0 { orden = columna(column1) }
            if orden == 0 { orden = columna(column2) }
            if orden <= 0 { continue }
            me.rowLabels.swap(u(irow), u(jrow));
            for icol in 1..=me.numberOfColumns { let x = me.data[p(irow, icol)]; me.data[p(irow, icol)] = me.data[p(jrow, icol)]; me.data[p(jrow, icol)] = x; }
        }
    }
}
pub fn TableOfReal_sortByLabel(me: &mut TableOfReal, column1: i64, column2: i64) {
    TableOfReal_sort(me, true, column1, column2);
}
pub fn TableOfReal_sortByColumn(me: &mut TableOfReal, column1: i64, column2: i64) {
    TableOfReal_sort(me, false, column1, column2);
}
pub fn Table_to_TableOfReal(me: &mut Table, mut labelColumn: i64) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        if labelColumn < 1 || labelColumn > me.numberOfColumns {
            labelColumn = 0;
        }
        let mut thee = TableOfReal_create(me.rows.at.len() as i64, if labelColumn != 0 { me.numberOfColumns - 1 } else { me.numberOfColumns })?;
        for icol in 1..=me.numberOfColumns {
            Table_numericize_a(me, icol);
        }
        if labelColumn != 0 {
            for icol in 1..labelColumn {
                TableOfReal_setColumnLabel(&mut thee, icol, s(&me.columnHeaders[u(icol)].label))?;
            }
            for icol in labelColumn + 1..=me.numberOfColumns {
                TableOfReal_setColumnLabel(&mut thee, icol - 1, s(&me.columnHeaders[u(icol)].label))?;
            }
            for irow in 1..=me.rows.at.len() as i64 {
                let row = &mut me.rows.at[u(irow)];
                let string = row.cells[u(labelColumn)].string.clone();
                TableOfReal_setRowLabel(&mut thee, irow, s(&string))?;
                for icol in 1..labelColumn {
                    thee.data[p(irow, icol)] = row.cells[u(icol)].number;
                }
                for icol in labelColumn + 1..=me.numberOfColumns {
                    thee.data[p(irow, icol - 1)] = row.cells[u(icol)].number;
                }
            }
        } else {
            for icol in 1..=me.numberOfColumns {
                TableOfReal_setColumnLabel(&mut thee, icol, s(&me.columnHeaders[u(icol)].label))?;
            }
            for irow in 1..=me.rows.at.len() as i64 {
                let row = &me.rows.at[u(irow)];
                for icol in 1..=me.numberOfColumns {
                    thee.data[p(irow, icol)] = row.cells[u(icol)].number;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to TableOfReal.", messageName(me)))
}
pub fn TableOfReal_to_Table(me: &TableOfReal, nameOfFirstColumn: &str) -> R<Table> {
    (|| -> R<Table> {
        let mut thee = Table_createWithoutColumnNames(me.numberOfRows, me.numberOfColumns + 1)?;
        Table_renameColumn_e(&mut thee, 1, nameOfFirstColumn)?;
        for icol in 1..=me.numberOfColumns {
            let columnLabel = s(&me.columnLabels[u(icol)]);
            thee.columnHeaders[u(icol + 1)].label = Some(if true && car(columnLabel, 0) != '\0' { columnLabel } else { "?" }.to_string());
        }
        for irow in 1..=thee.rows.at.len() as i64 {
            let stringValue = s(&me.rowLabels[u(irow)]);
            let row = &mut thee.rows.at[u(irow)];
            row.cells[u(1)].string = Some(if true && car(stringValue, 0) != '\0' { stringValue } else { "?" }.to_string());
            for icol in 1..=me.numberOfColumns {
                let numericValue = me.data[p(irow, icol)];
                row.cells[u(icol + 1)].string = Some(ftoa::double(numericValue));
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Table.", messageName(me)))
}


/// dwtools/TableOfReal_extensions.cpp. No la llama ninguna orden de Praat.
pub fn TableOfReal_getNumberOfLabelMatches(me: &TableOfReal, search: &str, columnLabels: bool, use_regexp: bool) -> R<i64> {
    if search.is_empty() {
        return Ok(0);
    }
    let labels = if columnLabels { &me.columnLabels } else { &me.rowLabels };
    let criterio = if use_regexp { crate::comun::kMelder_string::MATCH_REGEXP } else { crate::comun::kMelder_string::EQUAL_TO };
    let mut nmatches = 0;
    for label in labels.iter().flatten() {
        match crate::comun::Melder_stringMatchesCriterion(label, criterio, search, true) {
            Ok(si) => nmatches += si as i64,
            Err(e) => return throw(format!("{}\n{}: Can't get number of matches.", e.0, crate::comun::messageName(me))),
        }
    }
    Ok(nmatches)
}
