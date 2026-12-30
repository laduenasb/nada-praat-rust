// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/Table.cpp. Copyright (C) 2002-2026 Paul Boersma
use crate::comun::*;

pub fn Table_columnNameToNumber_0(me: &Table, label: &str) -> i64 {
    for icol in 1..=me.numberOfColumns {
        if me.columnHeaders[u(icol)].label.is_some() && s(&me.columnHeaders[u(icol)].label) == label {
            return icol;
        }
    }
    0
}
pub fn Table_isCellNumeric_ErrorFalse(me: &Table, rowNumber: i64, columnNumber: i64) -> bool {
    if rowNumber < 1 || rowNumber > me.rows.at.len() as i64 || columnNumber < 1 || columnNumber > me.numberOfColumns { return false }
    let Some(cell) = &me.rows.at[u(rowNumber)].cells[u(columnNumber)].string else { return true };   // --undefined--
    let blanco = |x: char| Melder_isHorizontalOrVerticalSpace(x as u32);
    let cell = cell.trim_start_matches(blanco);
    if cell.is_empty() { return true }
    if let Some(resto) = cell.strip_prefix('?').or_else(|| cell.strip_prefix("--undefined--")) { return resto.trim_start_matches(blanco).is_empty() }
    Melder_isStringNumeric(cell)
}
pub fn Table_numericize_checkDefined(me: &mut Table, columnNumber: i64) -> R<()> {
    alg::Table_numericize_a(me, columnNumber);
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
pub fn Table_getMaximum(me: &mut Table, columnNumber: i64) -> R<f64> {
    (|| -> R<f64> {
        alg::Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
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
        alg::Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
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
pub fn Table_getExtrema(me: &mut Table, icol: i64, minimum: &mut f64, maximum: &mut f64) -> bool {
    let n = me.rows.at.len() as i64;
    if icol < 1 || icol > me.numberOfColumns || n == 0 {
        *maximum = undefined;
        *minimum = *maximum;
        return false;
    }
    alg::Table_numericize_a(me, icol);
    let mut extrema: MelderExtremaWithInit = Default::default();
    for irow in 1..=n {
        let value = me.rows.at[u(irow)].cells[u(icol)].number;
        extrema.update(value);
    }
    *minimum = extrema.min;
    *maximum = extrema.max;
    true
}
pub fn Table_scatterPlot_mark(me: &mut Table, g: &mut Graphics, xcolumn: i64, ycolumn: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, markSize_mm: f64, mark: &str, garnish: bool) -> R<()> {
    if xcolumn < 1 || xcolumn > me.numberOfColumns || ycolumn < 1 || ycolumn > me.numberOfColumns {
        return Ok(());
    }
    alg::Table_numericize_a(me, xcolumn);
    alg::Table_numericize_a(me, ycolumn);
    if xmin == xmax {
        if !Table_getExtrema(me, xcolumn, &mut xmin, &mut xmax) {
            return Ok(());
        }
        if xmin == xmax {
            xmin -= 0.5;
            xmax += 0.5;
        }
    }
    if ymin == ymax {
        if !Table_getExtrema(me, ycolumn, &mut ymin, &mut ymax) {
            return Ok(());
        }
        if ymin == ymax {
            ymin -= 0.5;
            ymax += 0.5;
        }
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    let n = me.rows.at.len() as i64;
    for irow in 1..=n {
        let row = &me.rows.at[u(irow)];
        let x = row.cells[u(xcolumn)].number;
        let y = row.cells[u(ycolumn)].number;
        if ((xmin < xmax && x >= xmin && x <= xmax) || (xmax < xmin && x >= xmax && x <= xmin)) && ((ymin < ymax && y >= ymin && y <= ymax) || (ymax < ymin && y >= ymax && y <= ymin)) {
            g.Graphics_mark(x, y, markSize_mm, mark);
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        if me.columnHeaders[u(xcolumn)].label.is_some() {
            g.Graphics_textBottom(true, s(&me.columnHeaders[u(xcolumn)].label));
        }
        g.Graphics_marksLeft(2, true, true, false);
        if me.columnHeaders[u(ycolumn)].label.is_some() {
            g.Graphics_textLeft(true, s(&me.columnHeaders[u(ycolumn)].label));
        }
    }
    Ok(())
}
pub fn Table_scatterPlot(me: &mut Table, g: &mut Graphics, xcolumn: i64, ycolumn: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, markColumn: i64, fontSize: f64, garnish: bool) -> R<()> {
    let saveFontSize = g.Graphics_inqFontSize();
    if xcolumn < 1 || xcolumn > me.numberOfColumns || ycolumn < 1 || ycolumn > me.numberOfColumns {
        return Ok(());
    }
    alg::Table_numericize_a(me, xcolumn);
    alg::Table_numericize_a(me, ycolumn);
    if xmin == xmax {
        if !Table_getExtrema(me, xcolumn, &mut xmin, &mut xmax) {
            return Ok(());
        }
        if xmin == xmax {
            xmin -= 0.5;
            xmax += 0.5;
        }
    }
    if ymin == ymax {
        if !Table_getExtrema(me, ycolumn, &mut ymin, &mut ymax) {
            return Ok(());
        }
        if ymin == ymax {
            ymin -= 0.5;
            ymax += 0.5;
        }
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_setFontSize(fontSize);
    let n = me.rows.at.len() as i64;
    for irow in 1..=n {
        let row = &me.rows.at[u(irow)];
        let mark = s(&row.cells[u(markColumn)].string);
        let x = row.cells[u(xcolumn)].number;
        let y = row.cells[u(ycolumn)].number;
        if true && ((xmin < xmax && x >= xmin && x <= xmax) || (xmax < xmin && x >= xmax && x <= xmin)) && ((ymin < ymax && y >= ymin && y <= ymax) || (ymax < ymin && y >= ymax && y <= ymin)) {
            g.Graphics_text(x, y, mark);
        }
    }
    g.Graphics_setFontSize(saveFontSize);
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        if me.columnHeaders[u(xcolumn)].label.is_some() {
            g.Graphics_textBottom(true, s(&me.columnHeaders[u(xcolumn)].label));
        }
        g.Graphics_marksLeft(2, true, true, false);
        if me.columnHeaders[u(ycolumn)].label.is_some() {
            g.Graphics_textLeft(true, s(&me.columnHeaders[u(ycolumn)].label));
        }
    }
    Ok(())
}
pub fn Table_drawEllipse_e(me: &mut Table, g: &mut Graphics, xcolumn: i64, ycolumn: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, numberOfSigmas: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        if xcolumn < 1 || xcolumn > me.numberOfColumns || ycolumn < 1 || ycolumn > me.numberOfColumns {
            return Ok(());
        }
        alg::Table_numericize_a(me, xcolumn);
        alg::Table_numericize_a(me, ycolumn);
        if xmin == xmax {
            if !Table_getExtrema(me, xcolumn, &mut xmin, &mut xmax) {
                return Ok(());
            }
            if xmin == xmax {
                xmin -= 0.5;
                xmax += 0.5;
            }
        }
        if ymin == ymax {
            if !Table_getExtrema(me, ycolumn, &mut ymin, &mut ymax) {
                return Ok(());
            }
            if ymin == ymax {
                ymin -= 0.5;
                ymax += 0.5;
            }
        }
        let mut tableOfReal = alg::TableOfReal_create(me.rows.at.len() as i64, 2)?;
        for irow in 1..=me.rows.at.len() as i64 {
            tableOfReal.data[p(irow, 1)] = Table_getNumericValue_a(me, irow, xcolumn);
            tableOfReal.data[p(irow, 2)] = Table_getNumericValue_a(me, irow, ycolumn);
        }
        let mut sscp = alg::TableOfReal_to_SSCP(&tableOfReal, 0, 0, 0, 0)?;
        SSCP_drawConcentrationEllipse(&sscp, g, numberOfSigmas, 0, 1, 2, xmin, xmax, ymin, ymax, garnish)?;
        Ok(())
    })();
    Ok(())
}
