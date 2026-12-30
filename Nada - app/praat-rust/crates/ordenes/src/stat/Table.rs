// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/Table.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn TableRow_create(numberOfColumns: i64) -> TableRow {
    let mut me = TableRow::default();
    me.numberOfColumns = numberOfColumns;
    me.cells = vec![Default::default(); numberOfColumns as usize];
    me
}
pub fn Table_initWithoutColumnNames(me: &mut Table, numberOfRows: i64, numberOfColumns: i64) -> R<()> {
    if numberOfColumns < 1 {
        return throw("Cannot create table without columns.");
    }
    me.numberOfColumns = numberOfColumns;
    me.columnHeaders = vec![Default::default(); numberOfColumns as usize];
    for irow in 1..=numberOfRows {
        Table_appendRow(me)?;
    }
    Ok(())
}
pub fn Table_createWithoutColumnNames(numberOfRows: i64, numberOfColumns: i64) -> R<Table> {
    (|| -> R<Table> {
        let mut me = Table::default();
        Table_initWithoutColumnNames(&mut me, numberOfRows, numberOfColumns)?;
        Ok(me)
    })().context(|| "Table not created.".into())
}
pub fn Table_messageColumn(me: &Table, column: i64) -> String {
    if column >= 1 && column <= me.numberOfColumns && !s(&me.columnHeaders[u(column)].label).is_empty() { format!("“{}”", s(&me.columnHeaders[u(column)].label)) } else { ftoa::integer(column) }
}
pub fn Table_initWithColumnNames(me: &mut Table, numberOfRows: i64, columnNames: &[String]) -> R<()> {
    Table_initWithoutColumnNames(me, numberOfRows, columnNames.len() as i64)?;
    for icol in 1..=columnNames.len() as i64 {
        Table_renameColumn_e(me, icol, &columnNames[u(icol)])?;
    }
    Ok(())
}
pub fn Table_createWithColumnNames(numberOfRows: i64, columnNames: &[String]) -> R<Table> {
    (|| -> R<Table> {
        let mut me = Table::default();
        Table_initWithColumnNames(&mut me, numberOfRows, columnNames)?;
        Ok(me)
    })().context(|| "Table not created.".into())
}
pub fn Table_appendRow(me: &mut Table) -> R<()> {
    (|| -> R<()> {
        let row = TableRow_create(me.numberOfColumns);
        me.rows.at.push(row);
        Ok(())
    })().context(|| format!("{}: row not appended.", messageName(me)))
}
pub fn Table_appendColumn(me: &mut Table, label: &str) -> R<()> {
    (|| -> R<()> {
        Table_insertColumn(me, me.numberOfColumns + 1, label)?;
        Ok(())
    })().context(|| format!("{}: column \"{}\" not appended.", messageName(me), label))
}
pub fn Table_checkSpecifiedRowNumberWithinRange(me: &Table, rowNumber: i64) -> R<()> {
    if !(rowNumber >= 1) { return throw(format!("{}: the requested row number is {}, but should be at least 1.", messageName(me), rowNumber)); }
    if !(rowNumber <= me.rows.at.len() as i64) { return throw(format!("{}: the requested row number ({}) exceeds my number of rows ({}).", messageName(me), rowNumber, me.rows.at.len() as i64)); }
    Ok(())
}
pub fn Table_removeRow(me: &mut Table, rowNumber: i64) -> R<()> {
    (|| -> R<()> {
        if me.rows.at.len() as i64 == 1 {
            return throw(format!("{}: cannot remove my only row.", messageName(me)));
        }
        Table_checkSpecifiedRowNumberWithinRange(me, rowNumber)?;
        me.rows.at.remove(u(rowNumber));
        for icol in 1..=me.numberOfColumns {
            me.columnHeaders[u(icol)].numericized = 0;
        }
        Ok(())
    })().context(|| format!("{}: row {} not removed.", messageName(me), rowNumber))
}
pub fn Table_checkSpecifiedColumnNumberWithinRange(me: &Table, columnNumber: i64) -> R<()> {
    if !(columnNumber >= 1) { return throw(format!("{}: the requested column number is {}, but should be at least 1.", messageName(me), columnNumber)); }
    if !(columnNumber <= me.numberOfColumns) { return throw(format!("{}: the requested column number is {}, but should be at most my number of columns ({}).", messageName(me), columnNumber, me.numberOfColumns)); }
    Ok(())
}
pub fn Table_removeColumn(me: &mut Table, columnNumber: i64) -> R<()> {
    (|| -> R<()> {
        if !(me.numberOfColumns > 1) { return throw(format!("{}: cannot remove my only column.", messageName(me))); }
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        me.columnHeaders.remove(u(columnNumber));
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &mut me.rows.at[u(irow)];
            row.cells.remove(u(columnNumber));
            row.numberOfColumns -= 1;
        }
        me.numberOfColumns -= 1;
        Ok(())
    })().context(|| format!("{}: column {} not removed.", messageName(me), Table_messageColumn(me, columnNumber)))
}
pub fn Table_insertRow(me: &mut Table, rowNumber: i64) -> R<()> {
    (|| -> R<()> {
        if !(rowNumber >= 1) { return throw(format!("{}: the requested row number is {}, but should be at least 1.", messageName(me), rowNumber)); }
        if !(rowNumber <= me.rows.at.len() as i64 + 1) { return throw(format!("{}: the requested row number is {}, but should be at most my number of rows ({}) plus 1.", messageName(me), rowNumber, me.rows.at.len() as i64)); }
        let row = TableRow_create(me.numberOfColumns);
        me.rows.at.insert(u(rowNumber), row);
        for icol in 1..=me.numberOfColumns {
            me.columnHeaders[u(icol)].numericized = 0;
        }
        Ok(())
    })().context(|| format!("{}: row {} not inserted.", messageName(me), rowNumber))
}
pub fn Table_insertColumn(me: &mut Table, columnNumber: i64, label: &str) -> R<()> {
    (|| -> R<()> {
        if !(columnNumber >= 1) { return throw(format!("{}: the requested column number is {}, but should be at least 1.", messageName(me), columnNumber)); }
        if !(columnNumber <= me.numberOfColumns + 1) { return throw(format!("{}: the requested column number is {}, but should be at most my number of columns ({}) plus 1.", messageName(me), columnNumber, me.numberOfColumns)); }
        let newLabel = Some(label.to_string());
        let mut thee = Table_createWithoutColumnNames(me.rows.at.len() as i64, me.numberOfColumns + 1)?;
        for icol in 1..columnNumber {
            thee.columnHeaders[u(icol)] = std::mem::take(&mut me.columnHeaders[u(icol)]);
        }
        thee.columnHeaders[u(columnNumber)].label = newLabel.clone();
        thee.columnHeaders[u(columnNumber)].numericized = 0;
        for icol in (columnNumber + 1..=me.numberOfColumns + 1).rev() {
            thee.columnHeaders[u(icol)] = std::mem::take(&mut me.columnHeaders[u(icol - 1)]);
        }
        for irow in 1..=me.rows.at.len() as i64 {
            let myRow = &mut me.rows.at[u(irow)];
            let thyRow = &mut thee.rows.at[u(irow)];
            for icol in 1..columnNumber {
                thyRow.cells[u(icol)] = std::mem::take(&mut myRow.cells[u(icol)]);
            }
            for icol in (columnNumber + 1..=myRow.numberOfColumns + 1).rev() {
                thyRow.cells[u(icol)] = std::mem::take(&mut myRow.cells[u(icol - 1)]);
            }
        }
        me.columnHeaders = thee.columnHeaders;
        me.rows = thee.rows;
        me.numberOfColumns += 1;
        Ok(())
    })().context(|| format!("{}: column not inserted.", messageName(me)))
}
pub fn Table_renameColumn_e(me: &mut Table, columnNumber: i64, label: &str) -> R<()> {
    (|| -> R<()> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        me.columnHeaders[u(columnNumber)].label = Some(label.to_string());
        Ok(())
    })().context(|| format!("{}: column label not set.", messageName(me)))
}
pub fn Table_columnNameToNumber_0(me: &Table, label: &str) -> i64 {
    for icol in 1..=me.numberOfColumns {
        if me.columnHeaders[u(icol)].label.is_some() && s(&me.columnHeaders[u(icol)].label) == label {
            return icol;
        }
    }
    0
}
pub fn Table_columnNameToNumber_e(me: &Table, columnLabel: &str) -> R<i64> {
    let columnNumber = Table_columnNameToNumber_0(me, columnLabel);
    if columnNumber == 0 {
        return throw(format!("{}: there is no column named “{}”.", messageName(me), columnLabel));
    }
    Ok(columnNumber)
}
pub fn Table_getColumnIndicesFromColumnLabelString(me: &Table, columnLabels_string: &str) -> R<Vec<i64>> {
    let columnLabels = splitByWhitespace_STRVEC(columnLabels_string);
    if (columnLabels.len() as i64) < 1 {
        return throw(format!("{}: you specified an empty list of columns.", messageName(me)));
    }
    let mut columns = vec![0; (columnLabels.len() as i64) as usize];
    for icol in 1..=columnLabels.len() as i64 {
        columns[u(icol)] = Table_columnNameToNumber_e(me, &columnLabels[u(icol)])?;
    }
    Ok(columns)
}
pub fn Table_searchColumn(me: &Table, columnNumber: i64, value: &str) -> i64 {
    for irow in 1..=me.rows.at.len() as i64 {
        let row = &me.rows.at[u(irow)];
        if row.cells[u(columnNumber)].string.is_some() && s(&row.cells[u(columnNumber)].string) == value {
            return irow;
        }
    }
    0
}
pub fn Table_setStringValue(me: &mut Table, rowNumber: i64, columnNumber: i64, value: &str) -> R<()> {
    (|| -> R<()> {
        Table_checkSpecifiedRowNumberWithinRange(me, rowNumber)?;
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        let newLabel = Some(value.to_string());
        let row = &mut me.rows.at[u(rowNumber)];
        row.cells[u(columnNumber)].string = newLabel.clone();
        me.columnHeaders[u(columnNumber)].numericized = 0;
        Ok(())
    })().context(|| format!("{}: string value not set.", messageName(me)))
}
pub fn Table_setNumericValue(me: &mut Table, rowNumber: i64, columnNumber: i64, value: f64) -> R<()> {
    (|| -> R<()> {
        Table_checkSpecifiedRowNumberWithinRange(me, rowNumber)?;
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        let newLabel = Some(ftoa::double(value));
        let row = &mut me.rows.at[u(rowNumber)];
        row.cells[u(columnNumber)].string = newLabel.clone();
        me.columnHeaders[u(columnNumber)].numericized = 0;
        Ok(())
    })().context(|| format!("{}: numeric value not set.", messageName(me)))
}
// REVISAR: función Melder_isStringNumeric; función str32nequ
pub fn Table_isCellNumeric_ErrorFalse(me: &Table, rowNumber: i64, columnNumber: i64) -> bool {
    if rowNumber < 1 || rowNumber > me.rows.at.len() as i64 || columnNumber < 1 || columnNumber > me.numberOfColumns { return false }
    let Some(cell) = &me.rows.at[u(rowNumber)].cells[u(columnNumber)].string else { return true };   // --undefined--
    let blanco = |x: char| Melder_isHorizontalOrVerticalSpace(x as u32);
    let cell = cell.trim_start_matches(blanco);
    if cell.is_empty() { return true }
    if let Some(resto) = cell.strip_prefix('?').or_else(|| cell.strip_prefix("--undefined--")) { return resto.trim_start_matches(blanco).is_empty() }
    Melder_isStringNumeric(cell)
}
pub fn Table_isColumnNumeric_ErrorFalse(me: &Table, columnNumber: i64) -> bool {
    if columnNumber < 1 || columnNumber > me.numberOfColumns {
        return false;
    }
    for irow in 1..=me.rows.at.len() as i64 {
        if !Table_isCellNumeric_ErrorFalse(me, irow, columnNumber) {
            return false;
        }
    }
    true
}
// REVISAR: campo .cells; campo .string; función ]; función sort; nombre ;; nombre =; nombre TableRow; nombre [; nombre const; nombre conststring32; nombre firstString; nombre him; nombre return; nombre secondString; nombre she
pub fn sortRowsByStrings_a(me: &mut Table, columnNumber: i64) {
    std_sort(&mut me.rows.at, |she, him| str32cmp(s(&she.cells[u(columnNumber)].string), s(&him.cells[u(columnNumber)].string)) < 0);
}
// REVISAR: campo .sortingIndex; función ]; función sort; nombre ;; nombre TableRow; nombre [; nombre him; nombre return; nombre she
pub fn sortRowsByIndex_NoError(me: &mut Table) { std_sort(&mut me.rows.at, |she, him| she.sortingIndex < him.sortingIndex); }
// REVISAR: función Melder_atof
pub fn Table_numericize_a(me: &mut Table, columnNumber: i64) {
    if me.columnHeaders[u(columnNumber)].numericized != 0 {
        return;
    }
    if Table_isColumnNumeric_ErrorFalse(me, columnNumber) {
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &mut me.rows.at[u(irow)];
            let string = row.cells[u(columnNumber)].string.clone().unwrap_or_default(); let string = string.as_str();
            row.cells[u(columnNumber)].number = if false || car(string, 0) == '\0' || (car(string, 0) == '?' && car(string, 1) == '\0') { undefined } else { Melder_atof(string) };
        }
    } else {
        let mut iunique = 0;
        let mut previousString: Option<String> = None;
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &mut me.rows.at[u(irow)];
            row.sortingIndex = irow;
        }
        sortRowsByStrings_a(me, columnNumber);
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &mut me.rows.at[u(irow)];
            let string = row.cells[u(columnNumber)].string.clone().or(Some(String::new()));
            if previousString.is_none() || string != previousString {
                iunique += 1;
            }
            row.cells[u(columnNumber)].number = iunique as f64;
            previousString = string;
        }
        sortRowsByIndex_NoError(me);
    }
    me.columnHeaders[u(columnNumber)].numericized = 1;
}
pub fn Table_numericize_checkDefined(me: &mut Table, columnNumber: i64) -> R<()> {
    Table_numericize_a(me, columnNumber);
    for irow in 1..=me.rows.at.len() as i64 {
        let row = &me.rows.at[u(irow)];
        if isundef(row.cells[u(columnNumber)].number) {
            return throw(format!("{}: the cell in row {} of column “{}” is undefined.", messageName(me), irow, me.columnHeaders[u(columnNumber)].label.clone().unwrap_or_else(|| ftoa::integer(columnNumber))));
        }
    }
    Ok(())
}
pub fn Table_getStringValue_a(me: &Table, rowNumber: i64, columnNumber: i64) -> &str {
    let row = &me.rows.at[u(rowNumber)];
    if row.cells[u(columnNumber)].string.is_some() { s(&row.cells[u(columnNumber)].string) } else { "" }
}
pub fn Table_getNumericValue_a(me: &mut Table, rowNumber: i64, columnNumber: i64) -> f64 {
    Table_numericize_a(me, columnNumber);
    me.rows.at[u(rowNumber)].cells[u(columnNumber)].number
}
pub fn Table_getAllNumbersInColumn(me: &mut Table, columnNumber: i64) -> R<Vec<f64>> {
    (|| -> R<Vec<f64>> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        Table_numericize_checkDefined(me, columnNumber)?;
        let mut result = vec![0.0; (me.rows.at.len() as i64) as usize];
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            result[u(irow)] = row.cells[u(columnNumber)].number;
        }
        Ok(result)
    })().context(|| format!("{}: cannot get all numbers in column {}.", messageName(me), columnNumber))
}
pub fn Table_getAllTextsInColumn(me: &Table, columnNumber: i64) -> R<Vec<Option<String>>> {
    (|| -> R<Vec<Option<String>>> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        let mut strings = vec![None; me.rows.at.len()];
        for irow in 1..=me.rows.at.len() as i64 {
            strings[u(irow)] = Some(Table_getStringValue_a(me, irow, columnNumber).to_string());
        }
        Ok(strings)
    })().context(|| format!("{}: cannot get all texts in column {}.", messageName(me), columnNumber))
}
pub fn getSum(me: &Table, columnNumber: i64) -> f64 {
    let mut sum = Largo::from(0.0);
    for irow in 1..=me.rows.at.len() as i64 {
        let row = &me.rows.at[u(irow)];
        sum += Largo::from(row.cells[u(columnNumber)].number);
    }
    sum.f64()
}
pub fn Table_getSum(me: &mut Table, columnNumber: i64) -> R<f64> {
    (|| -> R<f64> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        Table_numericize_checkDefined(me, columnNumber)?;
        Ok(getSum(me, columnNumber))
    })().context(|| format!("{}: cannot compute sum of column {}.", messageName(me), columnNumber))
}
pub fn Table_getMean(me: &mut Table, columnNumber: i64) -> R<f64> {
    (|| -> R<f64> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        Table_numericize_checkDefined(me, columnNumber)?;
        if (me.rows.at.len() as i64) < 1 {
            return Ok(undefined);
        }
        Ok(getSum(me, columnNumber) / (me.rows.at.len() as i64) as f64)
    })().context(|| format!("{}: cannot compute mean of column {}.", messageName(me), columnNumber))
}
pub fn Table_getMaximum(me: &mut Table, columnNumber: i64) -> R<f64> {
    (|| -> R<f64> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        Table_numericize_checkDefined(me, columnNumber)?;
        if (me.rows.at.len() as i64) < 1 {
            return Ok(undefined);
        }
        let firstRow = &me.rows.at[u(1)];
        let mut maximum = firstRow.cells[u(columnNumber)].number;
        for irow in 2..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            if row.cells[u(columnNumber)].number > maximum {
                maximum = row.cells[u(columnNumber)].number;
            }
        }
        Ok(maximum)
    })().context(|| format!("{}: cannot compute maximum of column {}.", messageName(me), columnNumber))
}
pub fn Table_getMinimum(me: &mut Table, columnNumber: i64) -> R<f64> {
    (|| -> R<f64> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        Table_numericize_checkDefined(me, columnNumber)?;
        if (me.rows.at.len() as i64) < 1 {
            return Ok(undefined);
        }
        let firstRow = &me.rows.at[u(1)];
        let mut minimum = firstRow.cells[u(columnNumber)].number;
        for irow in 2..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            if row.cells[u(columnNumber)].number < minimum {
                minimum = row.cells[u(columnNumber)].number;
            }
        }
        Ok(minimum)
    })().context(|| format!("{}: cannot compute minimum of column {}.", messageName(me), columnNumber))
}
pub fn Table_getGroupMean(me: &mut Table, columnNumber: i64, groupColumnNumber: i64, group: &str) -> R<f64> {
    (|| -> R<f64> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        Table_numericize_checkDefined(me, columnNumber)?;
        let mut n = 0;
        let mut sum = Largo::from(0.0);
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            if s(&row.cells[u(groupColumnNumber)].string) == group {
                n += 1;
                sum += Largo::from(row.cells[u(columnNumber)].number);
            }
        }
        if n < 1 {
            return Ok(undefined);
        }
        let mean = sum.f64() / n as f64;
        Ok(mean)
    })().context(|| format!("{}: cannot compute mean of column {} for group \"{}\" of column {}.", messageName(me), columnNumber, group, groupColumnNumber))
}
pub fn Table_getQuantile(me: &mut Table, columnNumber: i64, quantile: f64) -> R<f64> {
    (|| -> R<f64> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        Table_numericize_checkDefined(me, columnNumber)?;
        if (me.rows.at.len() as i64) < 1 {
            return Ok(undefined);
        }
        let mut sortingColumn = vec![0.0; (me.rows.at.len() as i64) as usize];
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            sortingColumn[u(irow)] = row.cells[u(columnNumber)].number;
        }
        sort_e_VEC_inout(&mut sortingColumn);
        Ok(NUMquantile(&sortingColumn, quantile))
    })().context(|| format!("{}: cannot compute the {} quantile of column {}.", messageName(me), d(quantile), columnNumber))
}
pub fn Table_getStdev(me: &mut Table, columnNumber: i64) -> R<f64> {
    (|| -> R<f64> {
        let mean = Table_getMean(me, columnNumber)?;
        if (me.rows.at.len() as i64) < 2 {
            return Ok(undefined);
        }
        let mut sum = Largo::from(0.0);
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            sum += Largo::from(sqr(row.cells[u(columnNumber)].number - mean));
        }
        Ok(sqrt(sum.f64() / (me.rows.at.len() as i64 - 1) as f64))
    })().context(|| format!("{}: cannot compute the standard deviation of column {}.", messageName(me), columnNumber))
}
pub fn Table_drawRowFromDistribution(me: &mut Table, columnNumber: i64) -> R<i64> {
    (|| -> R<i64> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        Table_numericize_checkDefined(me, columnNumber)?;
        if (me.rows.at.len() as i64) < 1 {
            return throw(format!("{}: no rows.", messageName(me)));
        }
        let mut total = Largo::from(0.0);
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &mut me.rows.at[u(irow)];
            total += Largo::from(row.cells[u(columnNumber)].number);
        }
        if total <= 0.0 {
            return throw(format!("{}: the total weight of column {} is not positive.", messageName(me), columnNumber));
        }
        let mut irow = 0;
        loop {
            let rand = NUMrandomUniform(0.0, total.f64());
            let mut sum = Largo::from(0.0);
            irow = 1;
            while irow <= me.rows.at.len() as i64 {
                let row = &me.rows.at[u(irow)];
                sum += Largo::from(row.cells[u(columnNumber)].number);
                if rand <= sum.f64() {
                    break;
                }
                irow += 1;
            }
            if !(irow > me.rows.at.len() as i64) { break }
        }
        Ok(irow)
    })().context(|| format!("{}: cannot draw a row from the distribution of column {}.", messageName(me), Table_messageColumn(me, columnNumber)))
}
// REVISAR: función Table_create
pub fn Table_extractRowsWhereColumn_number(me: &mut Table, columnNumber: i64, which: kMelder_number, criterion: f64) -> R<Table> {
    (|| -> R<Table> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        Table_numericize_a(me, columnNumber);
        let mut thee = Table_createWithoutColumnNames(0, me.numberOfColumns)?;
        for icol in 1..=me.numberOfColumns {
            thee.columnHeaders[u(icol)].label = me.columnHeaders[u(icol)].label.clone();
        }
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            if Melder_numberMatchesCriterion(row.cells[u(columnNumber)].number, which, criterion) {
                let newRow = copia(row);
                thee.rows.at.push(newRow);
            }
        }
        if thee.rows.at.len() as i64 == 0 {
            Melder_warning("No row matches criterion.");
        }
        Ok(thee)
    })().context(|| format!("{}: rows not extracted.", messageName(me)))
}
// REVISAR: función Table_create
pub fn Table_extractRowsWhereColumn_string(me: &Table, columnNumber: i64, which: kMelder_string, criterion: &str) -> R<Table> {
    (|| -> R<Table> {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        let mut thee = Table_createWithoutColumnNames(0, me.numberOfColumns)?;
        for icol in 1..=me.numberOfColumns {
            thee.columnHeaders[u(icol)].label = me.columnHeaders[u(icol)].label.clone();
        }
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            if Melder_stringMatchesCriterion(s(&row.cells[u(columnNumber)].string), which, criterion, true)? {
                let newRow = copia(row);
                thee.rows.at.push(newRow);
            }
        }
        if thee.rows.at.len() as i64 == 0 {
            Melder_warning("No row matches criterion.");
        }
        Ok(thee)
    })().context(|| format!("{}: rows not extracted.", messageName(me)))
}
pub fn Table_checkSpecifiedColumnNumbersWithinRange(me: &Table, columnNumbers: &[i64]) -> R<()> {
    for i in 1..=columnNumbers.len() as i64 {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumbers[u(i)])?;
    }
    Ok(())
}
pub fn Table_columns_checkExist(me: &Table, columnNames: &[String]) -> R<()> {
    for i in 1..=columnNames.len() as i64 {
        if Table_columnNameToNumber_0(me, &columnNames[u(i)]) == 0 {
            if Melder_isHorizontalOrVerticalSpace((car(&columnNames[u(i)], 0) as i64) as u32) {
                return throw(format!("{}: column “{}” does not exist (note: it starts with a space)", messageName(me), columnNames[u(i)]));
            } else {
                return throw(format!("{}: column “{}” does not exist.", messageName(me), columnNames[u(i)]));
            }
        }
    }
    Ok(())
}
// REVISAR: campo V:i64.cells; nombre throw
pub fn Table_collapseRows(me: &mut Table, factors: &[String], columnsToSum: &[String], columnsToAverage: &[String], columnsToMedianize: &[String], columnsToAverageLogarithmically: &[String], columnsToMedianizeLogarithmically: &[String]) -> R<Table> {
    let mut originalChanged = false;
    let r = (|| -> R<Table> {
        if (factors.len() as i64) < 1 {
            return throw("In order to pool table data, you must supply at least one independent variable.");
        }
        Table_columns_checkExist(me, factors)?;
        Table_columns_checkExist(me, columnsToSum)?;
        Table_columns_checkCrossSectionEmpty(factors, columnsToSum)?;
        Table_columns_checkExist(me, columnsToAverage)?;
        Table_columns_checkCrossSectionEmpty(factors, columnsToAverage)?;
        Table_columns_checkExist(me, columnsToMedianize)?;
        Table_columns_checkCrossSectionEmpty(factors, columnsToMedianize)?;
        Table_columns_checkExist(me, columnsToAverageLogarithmically)?;
        Table_columns_checkCrossSectionEmpty(factors, columnsToAverageLogarithmically)?;
        Table_columns_checkExist(me, columnsToMedianizeLogarithmically)?;
        Table_columns_checkCrossSectionEmpty(factors, columnsToMedianizeLogarithmically)?;
        let mut thee = Table_createWithoutColumnNames(0, factors.len() as i64 + columnsToSum.len() as i64 + columnsToAverage.len() as i64 + columnsToMedianize.len() as i64 + columnsToAverageLogarithmically.len() as i64 + columnsToMedianizeLogarithmically.len() as i64)?;
        let mut sortingColumn: Vec<f64> = Default::default();
        if columnsToMedianize.len() as i64 > 0 || columnsToMedianizeLogarithmically.len() as i64 > 0 {
            sortingColumn = vec![0.0; (me.rows.at.len() as i64) as usize];
        }
        let mut columns = vec![0; (thee.numberOfColumns) as usize];
        {
            let mut icol = 0;
            for i in 1..=factors.len() as i64 {
                Table_renameColumn_e(&mut thee, { icol += 1; icol }, &factors[u(i)])?;
                columns[u(icol)] = Table_columnNameToNumber_0(me, &factors[u(i)]);
            }
            for i in 1..=columnsToSum.len() as i64 {
                Table_renameColumn_e(&mut thee, { icol += 1; icol }, &columnsToSum[u(i)])?;
                columns[u(icol)] = Table_columnNameToNumber_0(me, &columnsToSum[u(i)]);
            }
            for i in 1..=columnsToAverage.len() as i64 {
                Table_renameColumn_e(&mut thee, { icol += 1; icol }, &columnsToAverage[u(i)])?;
                columns[u(icol)] = Table_columnNameToNumber_0(me, &columnsToAverage[u(i)]);
            }
            for i in 1..=columnsToMedianize.len() as i64 {
                Table_renameColumn_e(&mut thee, { icol += 1; icol }, &columnsToMedianize[u(i)])?;
                columns[u(icol)] = Table_columnNameToNumber_0(me, &columnsToMedianize[u(i)]);
            }
            for i in 1..=columnsToAverageLogarithmically.len() as i64 {
                Table_renameColumn_e(&mut thee, { icol += 1; icol }, &columnsToAverageLogarithmically[u(i)])?;
                columns[u(icol)] = Table_columnNameToNumber_0(me, &columnsToAverageLogarithmically[u(i)]);
            }
            for i in 1..=columnsToMedianizeLogarithmically.len() as i64 {
                Table_renameColumn_e(&mut thee, { icol += 1; icol }, &columnsToMedianizeLogarithmically[u(i)])?;
                columns[u(icol)] = Table_columnNameToNumber_0(me, &columnsToMedianizeLogarithmically[u(i)]);
            }
        }
        for icol in 1..=thee.numberOfColumns {
            Table_numericize_checkDefined(me, columns[u(icol)])?;
        }
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &mut me.rows.at[u(irow)];
            row.sortingIndex = irow;
        }
        Table_sortRows_a(me, &columns[..factors.len()]);
        originalChanged = true;
        let mut irow = 1;
        while irow <= me.rows.at.len() as i64 {
            let rowmin = irow;
            let mut rowmax = irow;

            while true {
                let mut identical = true;
                if { rowmax += 1; rowmax } > me.rows.at.len() as i64 {
                    break;
                }
                for icol in 1..=factors.len() as i64 {
                    if me.rows.at[u(rowmax)].cells[u(columns[u(icol)])].number != me.rows.at[u(rowmin)].cells[u(columns[u(icol)])].number {
                        identical = false;
                        break;
                    }
                }
                if !identical {
                    break;
                }
            }
            rowmax -= 1;
            let n = thee.rows.at.len() as i64 + 1; Table_insertRow(&mut thee, n)?;
            {
                let mut icol = 0;
                for i in 1..=factors.len() as i64 {
                    icol += 1;
                    let n = thee.rows.at.len() as i64; Table_setStringValue(&mut thee, n, icol, s(&me.rows.at[u(rowmin)].cells[u(columns[u(icol)])].string))?;
                }
                for i in 1..=columnsToSum.len() as i64 {
                    icol += 1;
                    let mut sum = Largo::from(0.0);
                    for jrow in rowmin..=rowmax {
                        sum += Largo::from(me.rows.at[u(jrow)].cells[u(columns[u(icol)])].number);
                    }
                    let n = thee.rows.at.len() as i64; Table_setNumericValue(&mut thee, n, icol, sum.f64())?;
                }
                for i in 1..=columnsToAverage.len() as i64 {
                    icol += 1;
                    let mut sum = Largo::from(0.0);
                    for jrow in rowmin..=rowmax {
                        sum += Largo::from(me.rows.at[u(jrow)].cells[u(columns[u(icol)])].number);
                    }
                    let n = thee.rows.at.len() as i64; Table_setNumericValue(&mut thee, n, icol, sum.f64() / (rowmax - rowmin + 1) as f64)?;
                }
                for i in 1..=columnsToMedianize.len() as i64 {
                    icol += 1;
                    for jrow in rowmin..=rowmax {
                        sortingColumn[u(jrow)] = me.rows.at[u(jrow)].cells[u(columns[u(icol)])].number;
                    }
                    let part = part_mut(&mut sortingColumn, rowmin, rowmax);
                    sort_e_VEC_inout(part);
                    let mut median = NUMquantile(part, 0.5);
                    let n = thee.rows.at.len() as i64; Table_setNumericValue(&mut thee, n, icol, median)?;
                }
                for i in 1..=columnsToAverageLogarithmically.len() as i64 {
                    icol += 1;
                    let mut sum = Largo::from(0.0);
                    for jrow in rowmin..=rowmax {
                        let mut value = me.rows.at[u(jrow)].cells[u(columns[u(icol)])].number;
                        if value <= 0.0 {
                            return throw(format!("The cell in column \"{}\" of row {} of {} is not positive.\nCannot average logarithmically.", columnsToAverageLogarithmically[u(i)], jrow, messageName(me)));
                        }
                        sum += Largo::from(log(value));
                    }
                    let n = thee.rows.at.len() as i64; Table_setNumericValue(&mut thee, n, icol, exp((sum / Largo::entero((rowmax - rowmin + 1))).f64()))?;
                }
                for i in 1..=columnsToMedianizeLogarithmically.len() as i64 {
                    icol += 1;
                    for jrow in rowmin..=rowmax {
                        let value = me.rows.at[u(jrow)].cells[u(columns[u(icol)])].number;
                        if value <= 0.0 {
                            return throw(format!("The cell in column \"{}\" of row {} of {} is not positive.\nCannot medianize logarithmically.", columnsToMedianizeLogarithmically[u(i)], jrow, messageName(me)));
                        }
                        sortingColumn[u(jrow)] = log(value);
                    }
                    let part = part_mut(&mut sortingColumn, rowmin, rowmax);
                    sort_e_VEC_inout(part);
                    let median = NUMquantile(part, 0.5);
                    let n = thee.rows.at.len() as i64; Table_setNumericValue(&mut thee, n, icol, exp(median))?;
                }
            }
            irow = rowmax;
            irow += 1;
        }
        if originalChanged {
            sortRowsByIndex_NoError(me);
        }
        Ok(thee)
    })();
    if r.is_err() && originalChanged { sortRowsByIndex_NoError(me); }
    r
}
// REVISAR: función ARRAY_TO_INTVEC; nombre throw
pub fn Table_getLevels_(me: &mut Table, column: i64) -> R<Vec<Option<String>>> {
    let r = (|| -> R<Vec<Option<String>>> {
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &mut me.rows.at[u(irow)];
            row.sortingIndex = irow;
        }
        let sortingColumns = vec![column];
        Table_sortRows_a(me, &sortingColumns);
        let mut numberOfLevels = 0;
        let mut irow = 1;
        while irow <= me.rows.at.len() as i64 {
            let mut value = me.rows.at[u(irow)].cells[u(column)].number;
            numberOfLevels += 1;
            while { irow += 1; irow } <= me.rows.at.len() as i64 && me.rows.at[u(irow)].cells[u(column)].number == value {}
        }
        let mut result = vec![None; numberOfLevels as usize];
        numberOfLevels = 0;
        irow = 1;
        while irow <= me.rows.at.len() as i64 {
            let value = me.rows.at[u(irow)].cells[u(column)].number;
            result[u({ numberOfLevels += 1; numberOfLevels })] = Some(Table_getStringValue_a(me, irow, column).to_string());
            while { irow += 1; irow } <= me.rows.at.len() as i64 && me.rows.at[u(irow)].cells[u(column)].number == value {}
        }
        sortRowsByIndex_NoError(me);
        Ok(result)
    })();
    if r.is_err() { sortRowsByIndex_NoError(me); }
    r
}
pub fn Table_columnNamesToNumbers(me: &Table, columnNames: &[String]) -> R<Vec<i64>> {
    let mut columnNumbers = vec![0; (columnNames.len() as i64) as usize];
    for i in 1..=columnNames.len() as i64 {
        columnNumbers[u(i)] = Table_columnNameToNumber_e(me, &columnNames[u(i)])?;
    }
    Ok(columnNumbers)
}
pub fn Table_transpose(me: &Table) -> R<Table> {
    (|| -> R<Table> {
        let mut thee = Table_createWithoutColumnNames(me.numberOfColumns, 1 + me.rows.at.len() as i64)?;
        for icol in 1..=me.numberOfColumns {
            Table_setStringValue(&mut thee, icol, 1, s(&me.columnHeaders[u(icol)].label))?;
        }
        for irow in 1..=me.rows.at.len() as i64 {
            for icol in 1..=me.numberOfColumns {
                Table_setStringValue(&mut thee, icol, 1 + irow, Table_getStringValue_a(me, irow, icol))?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not transposed.", messageName(me)))
}
// REVISAR: campo .bool; campo .cells; campo .number; función ]; función for; función if; función sort; nombre ;; nombre =; nombre TableRow; nombre [; nombre cellNumber; nombre const; nombre him; nombre integer; nombre return; nombre she
pub fn Table_sortRows_a(me: &mut Table, columnNumbers: &[i64]) {
    for &c in columnNumbers { Table_numericize_a(me, c); }
    std_sort(&mut me.rows.at, |she, him| {
        for &c in columnNumbers {
            let (a, b) = (she.cells[u(c)].number, him.cells[u(c)].number);
            if a < b { return true }
            if a > b { return false }
        }
        false
    });
}
pub fn Table_sortRows(me: &mut Table, columnNames: &[String]) -> R<()> {
    (|| -> R<()> {
        let numberOfColumns = columnNames.len() as i64;
        if numberOfColumns < 1 {
            return throw(format!("{}: you specified an empty list of columns.", messageName(me)));
        }
        let mut columns = vec![0; (numberOfColumns) as usize];
        for icol in 1..=numberOfColumns {
            columns[u(icol)] = Table_columnNameToNumber_0(me, &columnNames[u(icol)]);
            if columns[u(icol)] == 0 {
                if Melder_isHorizontalOrVerticalSpace((car(&columnNames[u(icol)], 0) as i64) as u32) {
                    return throw(format!("Column \"{}\" does not exist (note: it starts with a space).", columnNames[u(icol)]));
                } else {
                    return throw(format!("Column \"{}\" does not exist.", columnNames[u(icol)]));
                }
            }
        }
        Table_sortRows_a(me, &columns);
        Ok(())
    })().context(|| format!("{}: rows not sorted.", messageName(me)))
}
pub fn Table_randomizeRows(me: &mut Table) {
    for irow in 1..=me.rows.at.len() as i64 {
        let jrow = NUMrandomInteger(irow, me.rows.at.len() as i64);
        me.rows.at.swap(u(irow), u(jrow));
    }
}
pub fn Table_reflectRows(me: &mut Table) {
    for irow in 1..=me.rows.at.len() as i64 / 2 {
        let jrow = me.rows.at.len() as i64 + 1 - irow;
        me.rows.at.swap(u(irow), u(jrow));
    }
}
// REVISAR: campo o:OrderedOf.at; campo o:OrderedOf.size
pub fn Tables_append(me: &[&Table]) -> R<Table> {
    (|| -> R<Table> {
        if me.is_empty() {
            return throw("Cannot add zero tables.");
        }
        let mut thee = me[0];
        let mut nrow = thee.rows.at.len() as i64;
        let ncol = thee.numberOfColumns;
        let firstTable = thee;
        for itab in 2..=me.len() as i64 {
            thee = me[u(itab)];
            nrow += thee.rows.at.len() as i64;
            if thee.numberOfColumns != ncol {
                return throw("Numbers of columns do not match.");
            }
            for icol in 1..=ncol {
                if !(s(&thee.columnHeaders[u(icol)].label) == s(&firstTable.columnHeaders[u(icol)].label)) {
                    return throw(format!("The label of column {} of {} ({}) does not match the label of column {} of {} ({}).", icol, messageName(thee), s(&thee.columnHeaders[u(icol)].label), icol, messageName(firstTable), s(&firstTable.columnHeaders[u(icol)].label)));
                }
            }
        }
        let mut him = Table_createWithoutColumnNames(nrow, ncol)?;
        for icol in 1..=ncol {
            Table_renameColumn_e(&mut him, icol, s(&thee.columnHeaders[u(icol)].label))?;
        }
        nrow = 0;
        for itab in 1..=me.len() as i64 {
            thee = me[u(itab)];
            for irow in 1..=thee.rows.at.len() as i64 {
                nrow += 1;
                for icol in 1..=ncol {
                    Table_setStringValue(&mut him, nrow, icol, Table_getStringValue_a(thee, irow, icol))?;
                }
            }
        }
        Ok(him)
    })().context(|| "Table objects not appended.".into())
}
pub fn Table_appendSumColumn(me: &mut Table, column1: i64, column2: i64, label: &str) -> R<()> {
    (|| -> R<()> {
        Table_checkSpecifiedColumnNumberWithinRange(me, column1)?;
        Table_checkSpecifiedColumnNumberWithinRange(me, column2)?;
        Table_numericize_checkDefined(me, column1)?;
        Table_numericize_checkDefined(me, column2)?;
        let mut thee = Table_createWithoutColumnNames(me.rows.at.len() as i64, 1)?;
        for irow in 1..=me.rows.at.len() as i64 {
            let myRow = &mut me.rows.at[u(irow)];
            Table_setNumericValue(&mut thee, irow, 1, myRow.cells[u(column1)].number + myRow.cells[u(column2)].number)?;
        }
        Table_appendColumn(me, label)?;
        for irow in 1..=me.rows.at.len() as i64 {
            let nc = me.numberOfColumns;
            let myRow = &mut me.rows.at[u(irow)];
            let thyRow = &thee.rows.at[u(irow)];
            let myCell = &mut myRow.cells[u(nc)];
            let thyCell = &thyRow.cells[u(1)];
            myCell.string = thyCell.string.clone();
        }
        Ok(())
    })().context(|| format!("{}: sum column not appended.", messageName(me)))
}
pub fn Table_appendDifferenceColumn(me: &mut Table, column1: i64, column2: i64, label: &str) -> R<()> {
    (|| -> R<()> {
        Table_checkSpecifiedColumnNumberWithinRange(me, column1)?;
        Table_checkSpecifiedColumnNumberWithinRange(me, column2)?;
        Table_numericize_checkDefined(me, column1)?;
        Table_numericize_checkDefined(me, column2)?;
        let mut thee = Table_createWithoutColumnNames(me.rows.at.len() as i64, 1)?;
        for irow in 1..=me.rows.at.len() as i64 {
            let myRow = &mut me.rows.at[u(irow)];
            Table_setNumericValue(&mut thee, irow, 1, myRow.cells[u(column1)].number - myRow.cells[u(column2)].number)?;
        }
        Table_appendColumn(me, label)?;
        for irow in 1..=me.rows.at.len() as i64 {
            let nc = me.numberOfColumns;
            let myRow = &mut me.rows.at[u(irow)];
            let thyRow = &thee.rows.at[u(irow)];
            let myCell = &mut myRow.cells[u(nc)];
            let thyCell = &thyRow.cells[u(1)];
            myCell.string = thyCell.string.clone();
        }
        Ok(())
    })().context(|| format!("{}: difference column not appended.", messageName(me)))
}
pub fn Table_appendProductColumn(me: &mut Table, column1: i64, column2: i64, label: &str) -> R<()> {
    (|| -> R<()> {
        Table_checkSpecifiedColumnNumberWithinRange(me, column1)?;
        Table_checkSpecifiedColumnNumberWithinRange(me, column2)?;
        Table_numericize_checkDefined(me, column1)?;
        Table_numericize_checkDefined(me, column2)?;
        let mut thee = Table_createWithoutColumnNames(me.rows.at.len() as i64, 1)?;
        for irow in 1..=me.rows.at.len() as i64 {
            let myRow = &mut me.rows.at[u(irow)];
            Table_setNumericValue(&mut thee, irow, 1, myRow.cells[u(column1)].number * myRow.cells[u(column2)].number)?;
        }
        Table_appendColumn(me, label)?;
        for irow in 1..=me.rows.at.len() as i64 {
            let nc = me.numberOfColumns;
            let myRow = &mut me.rows.at[u(irow)];
            let thyRow = &thee.rows.at[u(irow)];
            let myCell = &mut myRow.cells[u(nc)];
            let thyCell = &thyRow.cells[u(1)];
            myCell.string = thyCell.string.clone();
        }
        Ok(())
    })().context(|| format!("{}: product column not appended.", messageName(me)))
}
pub fn Table_appendQuotientColumn(me: &mut Table, column1: i64, column2: i64, label: &str) -> R<()> {
    (|| -> R<()> {
        Table_checkSpecifiedColumnNumberWithinRange(me, column1)?;
        Table_checkSpecifiedColumnNumberWithinRange(me, column2)?;
        Table_numericize_checkDefined(me, column1)?;
        Table_numericize_checkDefined(me, column2)?;
        let mut thee = Table_createWithoutColumnNames(me.rows.at.len() as i64, 1)?;
        for irow in 1..=me.rows.at.len() as i64 {
            let myRow = &mut me.rows.at[u(irow)];
            let value = if myRow.cells[u(column2)].number == 0.0 { undefined } else { myRow.cells[u(column1)].number / myRow.cells[u(column2)].number };
            Table_setNumericValue(&mut thee, irow, 1, value)?;
        }
        Table_appendColumn(me, label)?;
        for irow in 1..=me.rows.at.len() as i64 {
            let nc = me.numberOfColumns;
            let myRow = &mut me.rows.at[u(irow)];
            let thyRow = &thee.rows.at[u(irow)];
            let myCell = &mut myRow.cells[u(nc)];
            let thyCell = &thyRow.cells[u(1)];
            myCell.string = thyCell.string.clone();
        }
        Ok(())
    })().context(|| format!("{}: quotient column not appended.", messageName(me)))
}
pub fn Table_getCorrelation_pearsonR(me: &mut Table, column1: i64, column2: i64, significanceLevel: f64, mut out_significance: Option<&mut f64>, mut out_lowerLimit: Option<&mut f64>, mut out_upperLimit: Option<&mut f64>) -> R<f64> {
    let n = me.rows.at.len() as i64;
    let mut sum1 = Largo::from(0.0);
    let mut sum2 = Largo::from(0.0);
    let mut sum12 = Largo::from(0.0);
    let mut sum11 = Largo::from(0.0);
    let mut sum22 = Largo::from(0.0);
    if let Some(out_significance) = out_significance.as_deref_mut() {
        *out_significance = undefined;
    }
    if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
        *out_lowerLimit = undefined;
    }
    if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
        *out_upperLimit = undefined;
    }
    if column1 < 1 || column1 > me.numberOfColumns {
        return Ok(undefined);
    }
    if column2 < 1 || column2 > me.numberOfColumns {
        return Ok(undefined);
    }
    if n < 2 {
        return Ok(undefined);
    }
    Table_numericize_a(me, column1);
    Table_numericize_a(me, column2);
    for irow in 1..=n {
        let row = &mut me.rows.at[u(irow)];
        sum1 += Largo::from(row.cells[u(column1)].number);
        sum2 += Largo::from(row.cells[u(column2)].number);
    }
    let mean1 = sum1.f64() / n as f64;
    let mean2 = sum2.f64() / n as f64;
    for irow in 1..=n {
        let row = &me.rows.at[u(irow)];
        let d1 = row.cells[u(column1)].number - mean1;
        let d2 = row.cells[u(column2)].number - mean2;
        sum12 += Largo::from(d1 * d2);
        sum11 += Largo::from(d1 * d1);
        sum22 += Largo::from(d2 * d2);
    }
    let correlation = (if sum11 == 0.0 || sum22 == 0.0 { undefined } else { sum12.f64() / sqrt(sum11.f64() * sum22.f64()) });
    if out_significance.is_some() && isdefined(correlation) && n >= 3 {
        *out_significance.as_deref_mut().unwrap() = if fabs(correlation) == 1.0 { 0.0 } else { NUMstudentQ(fabs(correlation) * sqrt((n - 2) as f64 / fma(-correlation, correlation, 1.0)), (n - 2) as f64)? };
    }
    if (out_lowerLimit.is_some() || out_upperLimit.is_some()) && isdefined(correlation) && n >= 4 {
        if fabs(correlation) == 1.0 {
            if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
                *out_lowerLimit = correlation;
            }
            if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
                *out_upperLimit = correlation;
            }
        } else {
            let z = 0.5 * log((1.0 + correlation) / (1.0 - correlation));
            let dz = NUMinvGaussQ(significanceLevel) / sqrt((n - 3) as f64);
            if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
                *out_lowerLimit = tanh(z - dz);
            }
            if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
                *out_upperLimit = tanh(z + dz);
            }
        }
    }
    Ok(correlation)
}
pub fn Table_getCorrelation_kendallTau(me: &mut Table, column1: i64, column2: i64, significanceLevel: f64, mut out_significance: Option<&mut f64>, mut out_lowerLimit: Option<&mut f64>, mut out_upperLimit: Option<&mut f64>) -> f64 {
    let n = me.rows.at.len() as i64;
    let mut numberOfConcordants = 0;
    let mut numberOfDiscordants = 0;
    let mut numberOfExtra1 = 0;
    let mut numberOfExtra2 = 0;
    if let Some(out_significance) = out_significance.as_deref_mut() {
        *out_significance = undefined;
    }
    if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
        *out_lowerLimit = undefined;
    }
    if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
        *out_upperLimit = undefined;
    }
    if column1 < 1 || column1 > me.numberOfColumns {
        return undefined;
    }
    if column2 < 1 || column2 > me.numberOfColumns {
        return undefined;
    }
    Table_numericize_a(me, column1);
    Table_numericize_a(me, column2);
    for irow in 1..n {
        let rowi = &me.rows.at[u(irow)];
        for jrow in irow + 1..=n {
            let rowj = &me.rows.at[u(jrow)];
            let diff1 = rowi.cells[u(column1)].number - rowj.cells[u(column1)].number;
            let diff2 = rowi.cells[u(column2)].number - rowj.cells[u(column2)].number;
            let concord = diff1 * diff2;
            if concord > 0.0 {
                numberOfConcordants += 1;
            } else if concord < 0.0 {
                numberOfDiscordants += 1;
            } else if diff1 != 0.0 {
                numberOfExtra1 += 1;
            } else {
                numberOfExtra2 += 1;
            }
        }
    }
    let denominator = sqrt(((numberOfConcordants + numberOfDiscordants + numberOfExtra1) * (numberOfConcordants + numberOfDiscordants + numberOfExtra2)) as f64);
    let correlation = (if denominator == 0.0 { undefined } else { (numberOfConcordants - numberOfDiscordants) as f64 / denominator });
    if (out_significance.is_some() || out_lowerLimit.is_some() || out_upperLimit.is_some()) && isdefined(correlation) && n >= 2 {
        let standardError = sqrt(((4 * n) as f64 + 10.0) / (9 * n * (n - 1)) as f64);
        if let Some(out_significance) = out_significance.as_deref_mut() {
            *out_significance = NUMgaussQ(fabs(correlation) / standardError);
        }
        if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
            *out_lowerLimit = fma(-NUMinvGaussQ(significanceLevel), standardError, correlation);
        }
        if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
            *out_upperLimit = fma(NUMinvGaussQ(significanceLevel), standardError, correlation);
        }
    }
    correlation
}
pub fn Table_getDifference_studentT(me: &mut Table, column1: i64, column2: i64, significanceLevel: f64, mut out_t: Option<&mut f64>, mut out_numberOfDegreesOfFreedom: Option<&mut f64>, mut out_significance: Option<&mut f64>, mut out_lowerLimit: Option<&mut f64>, mut out_upperLimit: Option<&mut f64>) -> R<f64> {
    if let Some(out_t) = out_t.as_deref_mut() {
        *out_t = undefined;
    }
    if let Some(out_numberOfDegreesOfFreedom) = out_numberOfDegreesOfFreedom.as_deref_mut() {
        *out_numberOfDegreesOfFreedom = undefined;
    }
    if let Some(out_significance) = out_significance.as_deref_mut() {
        *out_significance = undefined;
    }
    if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
        *out_lowerLimit = undefined;
    }
    if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
        *out_upperLimit = undefined;
    }
    let n = me.rows.at.len() as i64;
    if n < 1 {
        return Ok(undefined);
    }
    if column1 < 1 || column1 > me.numberOfColumns {
        return Ok(undefined);
    }
    if column2 < 1 || column2 > me.numberOfColumns {
        return Ok(undefined);
    }
    Table_numericize_a(me, column1);
    Table_numericize_a(me, column2);
    let mut sum = Largo::from(0.0);
    for irow in 1..=n {
        let row = &mut me.rows.at[u(irow)];
        sum += Largo::from(row.cells[u(column1)].number - row.cells[u(column2)].number);
    }
    let meanDifference = sum.f64() / n as f64;
    let degreesOfFreedom = n - 1;
    if let Some(out_numberOfDegreesOfFreedom) = out_numberOfDegreesOfFreedom.as_deref_mut() {
        *out_numberOfDegreesOfFreedom = degreesOfFreedom as f64;
    }
    if degreesOfFreedom >= 1 && (out_t.is_some() || out_significance.is_some() || out_lowerLimit.is_some() || out_upperLimit.is_some()) {
        let mut sumOfSquares = Largo::from(0.0);
        for irow in 1..=n {
            let row = &me.rows.at[u(irow)];
            let diff = (row.cells[u(column1)].number - row.cells[u(column2)].number) - meanDifference;
            sumOfSquares += Largo::from(diff * diff);
        }
        let standardError = sqrt(sumOfSquares.f64() / degreesOfFreedom as f64 / n as f64);
        if out_t.is_some() && standardError != 0.0 {
            *out_t.as_deref_mut().unwrap() = meanDifference / standardError;
        }
        if let Some(out_significance) = out_significance.as_deref_mut() {
            *out_significance = (if standardError == 0.0 { 0.0 } else { NUMstudentQ(fabs(meanDifference) / standardError, degreesOfFreedom as f64)? });
        }
        if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
            *out_lowerLimit = fma(-standardError, NUMinvStudentQ(significanceLevel, degreesOfFreedom as f64)?, meanDifference);
        }
        if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
            *out_upperLimit = fma(standardError, NUMinvStudentQ(significanceLevel, degreesOfFreedom as f64)?, meanDifference);
        }
    }
    Ok(meanDifference)
}
pub fn Table_getMean_studentT(me: &mut Table, column: i64, significanceLevel: f64, mut out_tFromZero: Option<&mut f64>, mut out_numberOfDegreesOfFreedom: Option<&mut f64>, mut out_significanceFromZero: Option<&mut f64>, mut out_lowerLimit: Option<&mut f64>, mut out_upperLimit: Option<&mut f64>) -> R<f64> {
    let n = me.rows.at.len() as i64;
    if let Some(out_tFromZero) = out_tFromZero.as_deref_mut() {
        *out_tFromZero = undefined;
    }
    if let Some(out_numberOfDegreesOfFreedom) = out_numberOfDegreesOfFreedom.as_deref_mut() {
        *out_numberOfDegreesOfFreedom = undefined;
    }
    if let Some(out_significanceFromZero) = out_significanceFromZero.as_deref_mut() {
        *out_significanceFromZero = undefined;
    }
    if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
        *out_lowerLimit = undefined;
    }
    if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
        *out_upperLimit = undefined;
    }
    if n < 1 {
        return Ok(undefined);
    }
    if column < 1 || column > me.numberOfColumns {
        return Ok(undefined);
    }
    let degreesOfFreedom = n - 1;
    if let Some(out_numberOfDegreesOfFreedom) = out_numberOfDegreesOfFreedom.as_deref_mut() {
        *out_numberOfDegreesOfFreedom = degreesOfFreedom as f64;
    }
    Table_numericize_a(me, column);
    let mut sum = Largo::from(0.0);
    for irow in 1..=n {
        let row = &mut me.rows.at[u(irow)];
        sum += Largo::from(row.cells[u(column)].number);
    }
    let mean = sum.f64() / n as f64;
    if n >= 2 && (out_tFromZero.is_some() || out_significanceFromZero.is_some() || out_lowerLimit.is_some() || out_upperLimit.is_some()) {
        let mut sumOfSquares = Largo::from(0.0);
        for irow in 1..=n {
            let row = &me.rows.at[u(irow)];
            let diff = row.cells[u(column)].number - mean;
            sumOfSquares += Largo::from(diff * diff);
        }
        let standardError = sqrt(sumOfSquares.f64() / degreesOfFreedom as f64 / n as f64);
        if out_tFromZero.is_some() && standardError != 0.0 {
            *out_tFromZero.as_deref_mut().unwrap() = mean / standardError;
        }
        if let Some(out_significanceFromZero) = out_significanceFromZero.as_deref_mut() {
            *out_significanceFromZero = (if standardError == 0.0 { 0.0 } else { NUMstudentQ(fabs(mean) / standardError, degreesOfFreedom as f64)? });
        }
        if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
            *out_lowerLimit = fma(-standardError, NUMinvStudentQ(significanceLevel, degreesOfFreedom as f64)?, mean);
        }
        if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
            *out_upperLimit = fma(standardError, NUMinvStudentQ(significanceLevel, degreesOfFreedom as f64)?, mean);
        }
    }
    Ok(mean)
}
pub fn Table_getGroupMean_studentT(me: &mut Table, column: i64, groupColumn: i64, group: &str, significanceLevel: f64, mut out_tFromZero: Option<&mut f64>, mut out_numberOfDegreesOfFreedom: Option<&mut f64>, mut out_significanceFromZero: Option<&mut f64>, mut out_lowerLimit: Option<&mut f64>, mut out_upperLimit: Option<&mut f64>) -> R<f64> {
    if let Some(out_tFromZero) = out_tFromZero.as_deref_mut() {
        *out_tFromZero = undefined;
    }
    if let Some(out_numberOfDegreesOfFreedom) = out_numberOfDegreesOfFreedom.as_deref_mut() {
        *out_numberOfDegreesOfFreedom = undefined;
    }
    if let Some(out_significanceFromZero) = out_significanceFromZero.as_deref_mut() {
        *out_significanceFromZero = undefined;
    }
    if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
        *out_lowerLimit = undefined;
    }
    if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
        *out_upperLimit = undefined;
    }
    if column < 1 || column > me.numberOfColumns {
        return Ok(undefined);
    }
    Table_numericize_a(me, column);
    let mut n = 0;
    let mut sum = Largo::from(0.0);
    for irow in 1..=me.rows.at.len() as i64 {
        let row = &mut me.rows.at[u(irow)];
        if row.cells[u(groupColumn)].string.is_some() {
            if s(&row.cells[u(groupColumn)].string) == group {
                n += 1;
                sum += Largo::from(row.cells[u(column)].number);
            }
        }
    }
    if n < 1 {
        return Ok(undefined);
    }
    let mean = sum.f64() / n as f64;
    let degreesOfFreedom = n - 1;
    if let Some(out_numberOfDegreesOfFreedom) = out_numberOfDegreesOfFreedom.as_deref_mut() {
        *out_numberOfDegreesOfFreedom = degreesOfFreedom as f64;
    }
    if degreesOfFreedom >= 1 && (out_tFromZero.is_some() || out_significanceFromZero.is_some() || out_lowerLimit.is_some() || out_upperLimit.is_some()) {
        let mut sumOfSquares = Largo::from(0.0);
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            if row.cells[u(groupColumn)].string.is_some() {
                if s(&row.cells[u(groupColumn)].string) == group {
                    let diff = row.cells[u(column)].number - mean;
                    sumOfSquares += Largo::from(diff * diff);
                }
            }
        }
        let standardError = sqrt(sumOfSquares.f64() / degreesOfFreedom as f64 / n as f64);
        if out_tFromZero.is_some() && standardError != 0.0 {
            *out_tFromZero.as_deref_mut().unwrap() = mean / standardError;
        }
        if let Some(out_significanceFromZero) = out_significanceFromZero.as_deref_mut() {
            *out_significanceFromZero = (if standardError == 0.0 { 0.0 } else { NUMstudentQ(fabs(mean) / standardError, degreesOfFreedom as f64)? });
        }
        if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
            *out_lowerLimit = fma(-standardError, NUMinvStudentQ(significanceLevel, degreesOfFreedom as f64)?, mean);
        }
        if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
            *out_upperLimit = fma(standardError, NUMinvStudentQ(significanceLevel, degreesOfFreedom as f64)?, mean);
        }
    }
    Ok(mean)
}
pub fn Table_getGroupDifference_studentT(me: &mut Table, column: i64, groupColumn: i64, group1: &str, group2: &str, significanceLevel: f64, mut out_tFromZero: Option<&mut f64>, mut out_numberOfDegreesOfFreedom: Option<&mut f64>, mut out_significanceFromZero: Option<&mut f64>, mut out_lowerLimit: Option<&mut f64>, mut out_upperLimit: Option<&mut f64>) -> R<f64> {
    if let Some(out_tFromZero) = out_tFromZero.as_deref_mut() {
        *out_tFromZero = undefined;
    }
    if let Some(out_numberOfDegreesOfFreedom) = out_numberOfDegreesOfFreedom.as_deref_mut() {
        *out_numberOfDegreesOfFreedom = undefined;
    }
    if let Some(out_significanceFromZero) = out_significanceFromZero.as_deref_mut() {
        *out_significanceFromZero = undefined;
    }
    if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
        *out_lowerLimit = undefined;
    }
    if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
        *out_upperLimit = undefined;
    }
    if column < 1 || column > me.numberOfColumns {
        return Ok(undefined);
    }
    if groupColumn < 1 || groupColumn > me.numberOfColumns {
        return Ok(undefined);
    }
    Table_numericize_a(me, column);
    let mut n1 = 0;
    let mut n2 = 0;
    let mut sum1 = Largo::from(0.0);
    let mut sum2 = Largo::from(0.0);
    for irow in 1..=me.rows.at.len() as i64 {
        let row = &mut me.rows.at[u(irow)];
        if row.cells[u(groupColumn)].string.is_some() {
            if s(&row.cells[u(groupColumn)].string) == group1 {
                n1 += 1;
                sum1 += Largo::from(row.cells[u(column)].number);
            } else if s(&row.cells[u(groupColumn)].string) == group2 {
                n2 += 1;
                sum2 += Largo::from(row.cells[u(column)].number);
            }
        }
    }
    if n1 < 1 || n2 < 1 {
        return Ok(undefined);
    }
    let degreesOfFreedom = n1 + n2 - 2;
    if let Some(out_numberOfDegreesOfFreedom) = out_numberOfDegreesOfFreedom.as_deref_mut() {
        *out_numberOfDegreesOfFreedom = degreesOfFreedom as f64;
    }
    let mean1 = sum1.f64() / n1 as f64;
    let mean2 = sum2.f64() / n2 as f64;
    let difference = mean1 - mean2;
    if degreesOfFreedom >= 1 && (out_tFromZero.is_some() || out_significanceFromZero.is_some() || out_lowerLimit.is_some() || out_upperLimit.is_some()) {
        let mut sumOfSquares = Largo::from(0.0);
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            if row.cells[u(groupColumn)].string.is_some() {
                if s(&row.cells[u(groupColumn)].string) == group1 {
                    let mut diff = row.cells[u(column)].number - mean1;
                    sumOfSquares += Largo::from(diff * diff);
                } else if s(&row.cells[u(groupColumn)].string) == group2 {
                    let diff = row.cells[u(column)].number - mean2;
                    sumOfSquares += Largo::from(diff * diff);
                }
            }
        }
        let standardError = sqrt(sumOfSquares.f64() / degreesOfFreedom as f64 * (1.0 / n1 as f64 + 1.0 / n2 as f64));
        if out_tFromZero.is_some() && standardError != 0.0 {
            *out_tFromZero.as_deref_mut().unwrap() = difference / standardError;
        }
        if let Some(out_significanceFromZero) = out_significanceFromZero.as_deref_mut() {
            *out_significanceFromZero = (if standardError == 0.0 { 0.0 } else { NUMstudentQ(fabs(difference) / standardError, degreesOfFreedom as f64)? });
        }
        if let Some(out_lowerLimit) = out_lowerLimit.as_deref_mut() {
            *out_lowerLimit = fma(-standardError, NUMinvStudentQ(significanceLevel, degreesOfFreedom as f64)?, difference);
        }
        if let Some(out_upperLimit) = out_upperLimit.as_deref_mut() {
            *out_upperLimit = fma(standardError, NUMinvStudentQ(significanceLevel, degreesOfFreedom as f64)?, difference);
        }
    }
    Ok(difference)
}
// REVISAR: función ARRAY_TO_INTVEC
pub fn Table_getGroupDifference_wilcoxonRankSum(me: &mut Table, column: i64, groupColumn: i64, group1: &str, group2: &str, mut out_rankSum: Option<&mut f64>, mut out_significanceFromZero: Option<&mut f64>) -> R<f64> {
    if let Some(out_rankSum) = out_rankSum.as_deref_mut() {
        *out_rankSum = undefined;
    }
    if let Some(out_significanceFromZero) = out_significanceFromZero.as_deref_mut() {
        *out_significanceFromZero = undefined;
    }
    if column < 1 || column > me.numberOfColumns {
        return Ok(undefined);
    }
    if groupColumn < 1 || groupColumn > me.numberOfColumns {
        return Ok(undefined);
    }
    Table_numericize_a(me, column);
    let mut n1 = 0;
    let mut n2 = 0;
    for irow in 1..=me.rows.at.len() as i64 {
        let row = &mut me.rows.at[u(irow)];
        if row.cells[u(groupColumn)].string.is_some() {
            if s(&row.cells[u(groupColumn)].string) == group1 {
                n1 += 1;
            } else if s(&row.cells[u(groupColumn)].string) == group2 {
                n2 += 1;
            }
        }
    }
    let n = n1 + n2;
    if n1 < 1 || n2 < 1 || n < 3 {
        return Ok(undefined);
    }
    let mut ranks = Table_createWithoutColumnNames(n, 3)?;
    let mut irow = 1;
    let mut jrow = 0;
    while irow <= me.rows.at.len() as i64 {
        let row = &mut me.rows.at[u(irow)];
        if row.cells[u(groupColumn)].string.is_some() {
            if s(&row.cells[u(groupColumn)].string) == group1 {
                Table_setNumericValue(&mut ranks, { jrow += 1; jrow }, 1, 1.0)?;
                Table_setNumericValue(&mut ranks, jrow, 2, row.cells[u(column)].number)?;
            } else if s(&row.cells[u(groupColumn)].string) == group2 {
                Table_setNumericValue(&mut ranks, { jrow += 1; jrow }, 1, 2.0)?;
                Table_setNumericValue(&mut ranks, jrow, 2, row.cells[u(column)].number)?;
            }
        }
        irow += 1;
    }
    Table_numericize_a(&mut ranks, 1);
    Table_numericize_a(&mut ranks, 2);
    Table_numericize_a(&mut ranks, 3);
    let sortingColumns = vec![2];
    Table_sortRows_a(&mut ranks, &sortingColumns);
    let mut totalNumberOfTies3 = Largo::from(0.0);
    for irow in 1..=ranks.rows.at.len() as i64 {
        let row = &mut ranks.rows.at[u(irow)];
        let value = row.cells[u(2)].number;
        let mut rowOfLastTie = irow + 1;

        while rowOfLastTie <= ranks.rows.at.len() as i64 {
            let row2 = &ranks.rows.at[u(rowOfLastTie)];
            let value2 = row2.cells[u(2)].number;
            if value2 != value {
                break;
            }
            rowOfLastTie += 1;
        }
        rowOfLastTie -= 1;
        let averageRank = 0.5 * (irow as f64 + rowOfLastTie as f64);
        for jrow in irow..=rowOfLastTie {
            Table_setNumericValue(&mut ranks, jrow, 3, averageRank)?;
        }
        let numberOfTies = rowOfLastTie - irow + 1;
        totalNumberOfTies3 += Largo::from((numberOfTies - 1) as f64 * numberOfTies as f64 * (numberOfTies + 1) as f64);
    }
    Table_numericize_a(&mut ranks, 3);
    let maximumRankSum = n1 as f64 * n2 as f64;
    let mut rankSum = Largo::from(0.0);
    for irow in 1..=ranks.rows.at.len() as i64 {
        let row = &ranks.rows.at[u(irow)];
        if row.cells[u(1)].number == 1.0 {
            rankSum += Largo::from(row.cells[u(3)].number);
        }
    }
    rankSum -= Largo::from(0.5 * n1 as f64 * (n1 as f64 + 1.0));
    let stdev = sqrt(maximumRankSum * (n as f64 + 1.0 - totalNumberOfTies3.f64() / n as f64 / (n - 1) as f64) / 12.0);
    if let Some(out_rankSum) = out_rankSum.as_deref_mut() {
        *out_rankSum = rankSum.f64();
    }
    if let Some(out_significanceFromZero) = out_significanceFromZero.as_deref_mut() {
        *out_significanceFromZero = NUMgaussQ(fabs(fma(-0.5, maximumRankSum, rankSum.f64())) / stdev);
    }
    Ok(rankSum.f64() / maximumRankSum)
}
pub fn Table_getExtrema(me: &mut Table, icol: i64, minimum: &mut f64, maximum: &mut f64) -> bool {
    let n = me.rows.at.len() as i64;
    if icol < 1 || icol > me.numberOfColumns || n == 0 {
        *maximum = undefined;
        *minimum = *maximum;
        return false;
    }
    Table_numericize_a(me, icol);
    let mut extrema: MelderExtremaWithInit = Default::default();
    for irow in 1..=n {
        let value = me.rows.at[u(irow)].cells[u(icol)].number;
        extrema.update(value);
    }
    *minimum = extrema.min;
    *maximum = extrema.max;
    true
}
pub fn visibleString(s: &str) -> &str {
    (if true && car(s, 0) != '\0' { s } else { "?" })
}
pub fn Table_list(me: &Table, includeRowNumbers: bool) {
    MelderInfo_open();
    if includeRowNumbers {
        MelderInfo_write(&"row");
        if me.numberOfColumns > 0 {
            MelderInfo_write(&"\t");
        }
    }
    for icol in 1..=me.numberOfColumns {
        if icol > 1 {
            MelderInfo_write(&"\t");
        }
        MelderInfo_write(&format!("{}", visibleString(s(&me.columnHeaders[u(icol)].label))));
    }
    MelderInfo_write(&"\n");
    for irow in 1..=me.rows.at.len() as i64 {
        if includeRowNumbers {
            MelderInfo_write(&format!("{}", irow));
            if me.numberOfColumns > 0 {
                MelderInfo_write(&"\t");
            }
        }
        let row = &me.rows.at[u(irow)];
        for icol in 1..=me.numberOfColumns {
            if icol > 1 {
                MelderInfo_write(&"\t");
            }
            MelderInfo_write(&format!("{}", visibleString(s(&row.cells[u(icol)].string))));
        }
        MelderInfo_write(&"\n");
    }
    MelderInfo_close();
}


pub fn Table_rowsToColumns_i(me: &mut Table, factorColumns: &[i64], columnToTranspose: i64, columnsToExpand: &[i64]) -> R<Table> {
    let mut originalChanged = false;
    let r = (|| -> R<Table> {
        let mut warned = false;
        let numberOfFactors = factorColumns.len() as i64;
        if numberOfFactors < 1 {
            return throw("In order to nest table data, you should supply at least one independent variable.");
        }
        Table_checkSpecifiedColumnNumbersWithinRange(me, factorColumns)?;
        let numberToExpand = columnsToExpand.len() as i64;
        if numberToExpand < 1 {
            return throw("In order to nest table data, you should supply at least one dependent variable (to expand).");
        }
        Table_checkSpecifiedColumnNumbersWithinRange(me, columnsToExpand)?;
        Table_columns_checkCrossSectionEmpty_i(me, factorColumns, columnsToExpand)?;
        let levels_names = Table_getLevels_(me, columnToTranspose)?;
        let numberOfLevels = levels_names.len() as i64;
        for ifactor in 1..=numberOfFactors {
            Table_numericize_checkDefined(me, factorColumns[u(ifactor)])?;
        }
        for iexpand in 1..=numberToExpand {
            Table_numericize_checkDefined(me, columnsToExpand[u(iexpand)])?;
        }
        let mut thee = Table_createWithoutColumnNames(0, numberOfFactors + (numberOfLevels * numberToExpand))?;
        for ifactor in 1..=numberOfFactors {
            Table_renameColumn_e(&mut thee, ifactor, s(&me.columnHeaders[u(factorColumns[u(ifactor)])].label))?;
        }
        for iexpand in 1..=numberToExpand {
            for ilevel in 1..=numberOfLevels {
                let columnNumber = numberOfFactors + (iexpand - 1) * numberOfLevels + ilevel;
                Table_renameColumn_e(&mut thee, columnNumber, &format!("{}.{}", s(&me.columnHeaders[u(columnsToExpand[u(iexpand)])].label), s(&levels_names[u(ilevel)])))?;
            }
        }
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &mut me.rows.at[u(irow)];
            row.sortingIndex = irow;
        }
        Table_sortRows_a(me, factorColumns);
        originalChanged = true;
        let mut irow = 1;
        while irow <= me.rows.at.len() as i64 {
            let rowmin = irow;
            let mut rowmax = irow;

            while true {
                let mut identical = true;
                if { rowmax += 1; rowmax } > me.rows.at.len() as i64 {
                    break;
                }
                for ifactor in 1..=numberOfFactors {
                    if me.rows.at[u(rowmax)].cells[u(factorColumns[u(ifactor)])].number != me.rows.at[u(rowmin)].cells[u(factorColumns[u(ifactor)])].number {
                        identical = false;
                        break;
                    }
                }
                if !identical {
                    break;
                }
            }
            rowmax -= 1;
            let n = thee.rows.at.len() as i64 + 1; Table_insertRow(&mut thee, n)?;
            for ifactor in 1..=numberOfFactors {
                let n = thee.rows.at.len() as i64; Table_setStringValue(&mut thee, n, ifactor, s(&me.rows.at[u(rowmin)].cells[u(factorColumns[u(ifactor)])].string))?;
            }
            for iexpand in 1..=numberToExpand {
                for jrow in rowmin..=rowmax {
                    let myRow = &me.rows.at[u(jrow)];
                    let value = myRow.cells[u(columnsToExpand[u(iexpand)])].number;
                    let level = Melder_iround(myRow.cells[u(columnToTranspose)].number)?;
                    let thyColumn = numberOfFactors + (iexpand - 1) * numberOfLevels + level;
                    if thee.rows.at.last().unwrap().cells[u(thyColumn)].string.is_some() && !warned {
                        Melder_warning("Some information from the original table has not been included in the new table. You could perhaps add more factors.");
                        warned = true;
                    }
                    let n = thee.rows.at.len() as i64; Table_setNumericValue(&mut thee, n, thyColumn, value)?;
                }
            }
            irow = rowmax;
            irow += 1;
        }
        if originalChanged {
            sortRowsByIndex_NoError(me);
        }
        Ok(thee)
    })();
    if r.is_err() && originalChanged { sortRowsByIndex_NoError(me); }
    r
}
pub fn Table_rowsToColumns(me: &mut Table, factors: &[String], columnToTranspose: &str, columnsToExpand: &[String]) -> R<Table> {
    Ok(Table_rowsToColumns_i(me, &Table_columnNamesToNumbers(me, factors)?, Table_columnNameToNumber_e(me, columnToTranspose)?, &Table_columnNamesToNumbers(me, columnsToExpand)?)?)
}
pub fn Table_columns_checkCrossSectionEmpty_i(me: &Table, factors: &[i64], vars: &[i64]) -> R<()> {
    for ifactor in 1..=factors.len() as i64 {
        for ivar in 1..=vars.len() as i64 {
            if factors[u(ifactor)] == vars[u(ivar)] {
                return throw(format!("{}: factor “{}” is also used as dependent variable.", messageName(me), s(&me.columnHeaders[u(factors[u(ifactor)])].label)));
            }
        }
    }
    Ok(())
}
pub fn Table_columns_checkCrossSectionEmpty(factors: &[String], vars: &[String]) -> R<()> {
    for ifactor in 1..=factors.len() as i64 {
        for ivar in 1..=vars.len() as i64 {
            if &factors[u(ifactor)] == &vars[u(ivar)] {
                return throw(format!("Factor \"{}\" is also used as dependent variable.", factors[u(ifactor)]));
            }
        }
    }
    Ok(())
}
