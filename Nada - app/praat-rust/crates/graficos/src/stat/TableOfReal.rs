// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/TableOfReal.cpp. Copyright (C) 1992-2024,2026 Paul Boersma
use crate::comun::*;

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
pub fn getMaxRowLabelWidth(me: &TableOfReal, graphics: &mut Graphics, mut rowmin: i64, mut rowmax: i64) -> f64 {
    let mut maxWidth = 0.0;
    if me.rowLabels.is_empty() {
        return 0.0;
    }
    fixRows(me, &mut rowmin, &mut rowmax);
    for irow in rowmin..=rowmax {
        if me.rowLabels[u(irow)].is_some() && car(s(&me.rowLabels[u(irow)]), 0) != '\0' {
            let textWidth = graphics.Graphics_textWidth_ps(s(&me.rowLabels[u(irow)]), true);
            if textWidth > maxWidth {
                maxWidth = textWidth;
            }
        }
    }
    maxWidth
}
pub fn getLeftMargin(graphics: &mut Graphics) -> f64 {
    graphics.Graphics_dxMMtoWC(1.0)
}
pub fn getLineSpacing(graphics: &mut Graphics) -> f64 {
    graphics.Graphics_dyMMtoWC(1.5 * graphics.Graphics_inqFontSize() * 25.4 / 72.0)
}
pub fn getMaxColumnLabelHeight(me: &TableOfReal, graphics: &mut Graphics, mut colmin: i64, mut colmax: i64) -> f64 {
    let mut maxHeight = 0.0;
    let lineSpacing = getLineSpacing(graphics);
    if me.columnLabels.is_empty() {
        return 0.0;
    }
    fixRows(me, &mut colmin, &mut colmax);
    for icol in colmin..=colmax {
        if me.columnLabels[u(icol)].is_some() && car(s(&me.columnLabels[u(icol)]), 0) != '\0' {
            if maxHeight == 0.0 {
                maxHeight = lineSpacing;
            }
        }
    }
    maxHeight
}
pub fn TableOfReal_drawAsNumbers(me: &TableOfReal, graphics: &mut Graphics, mut rowmin: i64, mut rowmax: i64, iformat: i64, precision: i64) -> R<()> {
    fixRows(me, &mut rowmin, &mut rowmax);
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(0.5, me.numberOfColumns as f64 + 0.5, 0.0, 1.0)?;
    let leftMargin = getLeftMargin(graphics);
    let lineSpacing = getLineSpacing(graphics);
    let maxTextWidth = getMaxRowLabelWidth(me, graphics, rowmin, rowmax);
    let maxTextHeight = getMaxColumnLabelHeight(me, graphics, 1, me.numberOfColumns);
    graphics.Graphics_setTextAlignment(H::Centre, V::Bottom);
    for icol in 1..=me.numberOfColumns {
        if !me.columnLabels.is_empty() && me.columnLabels[u(icol)].is_some() && car(s(&me.columnLabels[u(icol)]), 0) != '\0' {
            graphics.Graphics_text(icol as f64, 1.0, s(&me.columnLabels[u(icol)]));
        }
    }
    for irow in rowmin..=rowmax {
        let y = fma(-lineSpacing, ((irow - rowmin) as f64 + 0.6), 1.0);
        graphics.Graphics_setTextAlignment(H::Right, V::Half);
        if !me.rowLabels.is_empty() && me.rowLabels[u(irow)].is_some() && car(s(&me.rowLabels[u(irow)]), 0) != '\0' {
            graphics.Graphics_text(0.5 - leftMargin, y, s(&me.rowLabels[u(irow)]));
        }
        graphics.Graphics_setTextAlignment(H::Centre, V::Half);
        for icol in 1..=me.numberOfColumns {
            let mut text = String::new();
            print4(&mut text, me.data[p(irow, icol)], iformat, 0, precision);
            graphics.Graphics_text(icol as f64, y, &format!("{}", text));
        }
    }
    if maxTextHeight != 0.0 {
        let mut left = 0.5;
        if maxTextWidth > 0.0 {
            left -= fma(2.0, leftMargin, maxTextWidth);
        }
        graphics.Graphics_line(left, 1.0, me.numberOfColumns as f64 + 0.5, 1.0);
    }
    graphics.Graphics_unsetInner();
    Ok(())
}
pub fn TableOfReal_drawAsNumbers_if(me: &TableOfReal, graphics: &mut Graphics, mut rowmin: i64, mut rowmax: i64, iformat: i64, precision: i64, conditionFormula: &str, interpreter: &mut Praat) -> R<()> {
    (|| -> R<()> {
        let mut original = alg::TableOfReal_to_Matrix(me);
        let mut conditions = copia(&original);
        fixRows(me, &mut rowmin, &mut rowmax);
        graphics.Graphics_setInner();
        graphics.Graphics_setWindow(0.5, me.numberOfColumns as f64 + 0.5, 0.0, 1.0)?;
        let leftMargin = getLeftMargin(graphics);
        let lineSpacing = getLineSpacing(graphics);
        let maxTextWidth = getMaxRowLabelWidth(me, graphics, rowmin, rowmax);
        let maxTextHeight = getMaxColumnLabelHeight(me, graphics, 1, me.numberOfColumns);
        Matrix_formula(&mut original, conditionFormula, interpreter, &mut conditions)?;
        graphics.Graphics_setTextAlignment(H::Centre, V::Bottom);
        for icol in 1..=me.numberOfColumns {
            if !me.columnLabels.is_empty() && me.columnLabels[u(icol)].is_some() && car(s(&me.columnLabels[u(icol)]), 0) != '\0' {
                graphics.Graphics_text(icol as f64, 1.0, s(&me.columnLabels[u(icol)]));
            }
        }
        for irow in rowmin..=rowmax {
            let y = fma(-lineSpacing, ((irow - rowmin) as f64 + 0.6), 1.0);
            graphics.Graphics_setTextAlignment(H::Right, V::Half);
            if !me.rowLabels.is_empty() && me.rowLabels[u(irow)].is_some() && car(s(&me.rowLabels[u(irow)]), 0) != '\0' {
                graphics.Graphics_text(0.5 - leftMargin, y, s(&me.rowLabels[u(irow)]));
            }
            graphics.Graphics_setTextAlignment(H::Centre, V::Half);
            for icol in 1..=me.numberOfColumns {
                if conditions.z[p(irow, icol)] != 0.0 {
                    let mut text = String::new();
                    print4(&mut text, me.data[p(irow, icol)], iformat, 0, precision);
                    graphics.Graphics_text(icol as f64, y, &format!("{}", text));
                }
            }
        }
        if maxTextHeight != 0.0 {
            let mut left = 0.5;
            if maxTextWidth > 0.0 {
                left -= fma(2.0, leftMargin, maxTextWidth);
            }
            graphics.Graphics_line(left, 1.0, me.numberOfColumns as f64 + 0.5, 1.0);
        }
        graphics.Graphics_unsetInner();
        Ok(())
    })().context(|| format!("{}: numbers not drawn.", messageName(me)))
}
pub fn TableOfReal_drawVerticalLines(me: &TableOfReal, graphics: &mut Graphics, mut rowmin: i64, mut rowmax: i64) -> R<()> {
    let mut colmin = 1;
    let colmax = me.numberOfColumns;
    fixRows(me, &mut rowmin, &mut rowmax);
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(colmin as f64 - 0.5, colmax as f64 + 0.5, 0.0, 1.0)?;
    let lineSpacing = getLineSpacing(graphics);
    let maxTextWidth = getMaxRowLabelWidth(me, graphics, rowmin, rowmax);
    let maxTextHeight = getMaxColumnLabelHeight(me, graphics, 1, me.numberOfColumns);
    if maxTextWidth > 0.0 {
        colmin -= 1;
    }
    for col in colmin + 1..=colmax {
        graphics.Graphics_line(col as f64 - 0.5, 1.0 + maxTextHeight, col as f64 - 0.5, fma(-lineSpacing, (rowmax - rowmin + 1) as f64, 1.0));
    }
    graphics.Graphics_unsetInner();
    Ok(())
}
pub fn TableOfReal_drawLeftAndRightLines(me: &TableOfReal, graphics: &mut Graphics, mut rowmin: i64, mut rowmax: i64) -> R<()> {
    let colmin = 1;
    let colmax = me.numberOfColumns;
    fixRows(me, &mut rowmin, &mut rowmax);
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(colmin as f64 - 0.5, colmax as f64 + 0.5, 0.0, 1.0)?;
    let lineSpacing = getLineSpacing(graphics);
    let maxTextWidth = getMaxRowLabelWidth(me, graphics, rowmin, rowmax);
    let maxTextHeight = getMaxColumnLabelHeight(me, graphics, 1, me.numberOfColumns);
    let mut left = 0.5;
    if maxTextWidth > 0.0 {
        left -= fma(2.0, lineSpacing, maxTextWidth);
    }
    let right = colmax as f64 + 0.5;
    let top = 1.0 + maxTextHeight;
    let bottom = fma(-lineSpacing, (rowmax - rowmin + 1) as f64, 1.0);
    graphics.Graphics_line(left, top, left, bottom);
    graphics.Graphics_line(right, top, right, bottom);
    graphics.Graphics_unsetInner();
    Ok(())
}
pub fn TableOfReal_drawHorizontalLines(me: &TableOfReal, graphics: &mut Graphics, mut rowmin: i64, mut rowmax: i64) -> R<()> {
    let colmin = 1;
    let colmax = me.numberOfColumns;
    fixRows(me, &mut rowmin, &mut rowmax);
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(colmin as f64 - 0.5, colmax as f64 + 0.5, 0.0, 1.0)?;
    let lineSpacing = getLineSpacing(graphics);
    let maxTextWidth = getMaxRowLabelWidth(me, graphics, rowmin, rowmax);
    let maxTextHeight = getMaxColumnLabelHeight(me, graphics, 1, me.numberOfColumns);
    let mut left = 0.5;
    let top = rowmin as f64;
    if maxTextWidth > 0.0 {
        left -= fma(2.0, lineSpacing, maxTextWidth);
    }
    if maxTextHeight > 0.0 {
        rowmin -= 1;
    }
    let right = colmax as f64 + 0.5;
    for irow in rowmin..rowmax {
        let y = fma(-lineSpacing, (irow as f64 - top + 1.0), 1.0);
        graphics.Graphics_line(left, y, right, y);
    }
    graphics.Graphics_unsetInner();
    Ok(())
}
pub fn TableOfReal_drawTopAndBottomLines(me: &TableOfReal, graphics: &mut Graphics, mut rowmin: i64, mut rowmax: i64) -> R<()> {
    let colmin = 1;
    let colmax = me.numberOfColumns;
    fixRows(me, &mut rowmin, &mut rowmax);
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(colmin as f64 - 0.5, colmax as f64 + 0.5, 0.0, 1.0)?;
    let lineSpacing = getLineSpacing(graphics);
    let maxTextWidth = getMaxRowLabelWidth(me, graphics, rowmin, rowmax);
    let maxTextHeight = getMaxColumnLabelHeight(me, graphics, 1, me.numberOfColumns);
    let mut left = 0.5;
    if maxTextWidth > 0.0 {
        left -= fma(2.0, lineSpacing, maxTextWidth);
    }
    let right = colmax as f64 + 0.5;
    let top = 1.0 + maxTextHeight;
    let bottom = fma(-lineSpacing, (rowmax - rowmin + 1) as f64, 1.0);
    graphics.Graphics_line(left, top, right, top);
    graphics.Graphics_line(left, bottom, right, bottom);
    graphics.Graphics_unsetInner();
    Ok(())
}
pub fn TableOfReal_drawAsSquares(me: &TableOfReal, graphics: &mut Graphics, mut rowmin: i64, mut rowmax: i64, mut colmin: i64, mut colmax: i64, garnish: bool) -> R<()> {
    let dx = 1.0;
    let dy = 1.0;
    let colour = graphics.Graphics_inqColour();
    fixRows(me, &mut rowmin, &mut rowmax);
    fixColumns(me, &mut colmin, &mut colmax);
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(colmin as f64 - 0.5, colmax as f64 + 0.5, rowmin as f64 - 0.5, rowmax as f64 + 0.5)?;
    let mut datamax = me.data[p(rowmin, colmin)];
    for irow in 1..=me.numberOfRows {
        for icol in 1..=me.numberOfColumns {
            if fabs(me.data[p(irow, icol)]) > datamax {
                datamax = fabs(me.data[p(irow, icol)]);
            }
        }
    }
    for irow in rowmin..=rowmax {
        let y = (rowmax + rowmin - irow) as f64;
        for icol in colmin..=colmax {
            let x = icol as f64;
            let d = 0.95 * sqrt(fabs(me.data[p(irow, icol)]) / datamax);
            let x1WC = x - d * dx / 2.0;
            let x2WC = x + d * dx / 2.0;
            let y1WC = y - d * dy / 2.0;
            let y2WC = y + d * dy / 2.0;
            if me.data[p(irow, icol)] > 0.0 {
                graphics.Graphics_setColour(Melder_WHITE);
            }
            graphics.Graphics_fillRectangle(x1WC, x2WC, y1WC, y2WC);
            graphics.Graphics_setColour(colour);
            graphics.Graphics_rectangle(x1WC, x2WC, y1WC, y2WC);
        }
    }
    graphics.Graphics_setGrey(0.0);
    graphics.Graphics_unsetInner();
    if garnish {
        for irow in rowmin..=rowmax {
            if me.rowLabels[u(irow)].is_some() {
                graphics.Graphics_markLeft((rowmax + rowmin - irow) as f64, false, false, false, Some(s(&me.rowLabels[u(irow)])));
            }
        }
        for icol in colmin..=colmax {
            if me.columnLabels[u(icol)].is_some() {
                graphics.Graphics_markTop(icol as f64, false, false, false, Some(s(&me.columnLabels[u(icol)])));
            }
        }
    }
    Ok(())
}
