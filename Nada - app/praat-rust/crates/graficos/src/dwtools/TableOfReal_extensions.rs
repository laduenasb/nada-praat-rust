// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/TableOfReal_extensions.cpp. Copyright (C) 1993-2023 David Weenink, 2011-2012,2023-2025 Paul Boersma
use crate::comun::*;

pub fn TableOfReal_drawRowsAsHistogram(me: &TableOfReal, g: &mut Graphics, rowNumbers: &[i64], mut colb: i64, mut cole: i64, mut ymin: f64, mut ymax: f64, xoffsetFraction: f64, interbarFraction: f64, interbarsFraction: f64, greys: &[f64], garnish: bool) -> R<()> {
    if colb == 0 {
        colb = 1;
    }
    if cole == 0 {
        cole = me.numberOfColumns;
    }
    if !(1 <= colb && colb <= cole && cole <= me.numberOfColumns) { return throw("Invalid column numbers"); }
    for i in 1..=rowNumbers.len() as i64 {
        let mut rowNumber = rowNumbers[u(i)];
        if !(rowNumber > 0 && rowNumber <= me.numberOfRows) { return throw(format!("Invalid row ({}).", rowNumber)); }
        if ymin >= ymax {
            let mut min = 0.0;
            let mut max = 0.0;
            NUMextrema_u_out(part(&me.data.row(rowNumber as usize), colb, cole), &mut min, &mut max);
            if isundef(min) || isundef(max) {
                return Ok(());
            }
            if i > 1 {
                if min < ymin {
                    ymin = min;
                }
                if max > ymax {
                    ymax = max;
                }
            } else {
                ymin = min;
                ymax = max;
            }
        }
    }
    g.Graphics_setWindow(0.0, 1.0, ymin, ymax)?;
    g.Graphics_setInner();
    let ncols = cole - colb + 1;
    let nrows = rowNumbers.len() as i64;
    let bar_width = 1.0 / fma((ncols * (nrows - 1)) as f64, interbarFraction, fma((ncols - 1) as f64, interbarsFraction, fma(2.0, xoffsetFraction, (ncols * nrows) as f64)));
    let dx = fma((nrows - 1) as f64, interbarFraction, interbarsFraction + nrows as f64) * bar_width;
    for i in 1..=nrows {
        let rowNumber = rowNumbers[u(i)];
        let mut xb = fma(xoffsetFraction, bar_width, (i - 1) as f64 * (1.0 + interbarFraction) * bar_width);
        let grey = greys[u(1 + (i - 1) % greys.len() as i64)];
        let mut x1 = xb;
        for j in colb..=cole {
            let x2 = x1 + bar_width;
            let mut y2 = me.data[p(rowNumber, j)];
            if y2 > ymin {
                if y2 > ymax {
                    y2 = ymax;
                }
                g.Graphics_setGrey(grey);
                g.Graphics_fillRectangle(x1, x2, ymin, y2);
                g.Graphics_setGrey(0.0);
                g.Graphics_rectangle(x1, x2, ymin, y2);
            }
            x1 += dx;
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        let mut xb = fma(0.5, fma((nrows - 1) as f64, interbarFraction, nrows as f64), xoffsetFraction) * bar_width;
        for j in colb..=cole {
            if me.columnLabels[u(j)].is_some() {
                g.Graphics_markBottom(xb, false, false, false, Some(s(&me.columnLabels[u(j)])));
            }
            xb += dx;
        }
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
pub fn TableOfReal_drawBiplot(me: &TableOfReal, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, sv_splitfactor: f64, labelsize: i64, garnish: bool) -> R<()> {
    let nr = me.numberOfRows;
    let nc = me.numberOfColumns;
    let nPoints = nr + nc;
    let fontsize = g.Graphics_inqFontSize();
    // Praat copia la tabla en `svd -> u`, que con menos filas que columnas tiene la forma traspuesta: ahí se detiene.
    if nr < nc { return throw("The table should have at least as many rows as columns."); }
    let mut centrada = me.data.clone();
    centreEachColumn_MAT_inout(&mut centrada);
    let mut svd = praat_numeros::SVD_createFromGeneralMatrix(&centrada)?;
    let numberOfZeroed = SVD_zeroSmallSingularValues(&mut svd, 0.0);
    let nmin = min(nr, nc) - numberOfZeroed;
    if !(nmin > 1) { return throw("There should be at least two (independent) columns in the table."); }
    let mut x = vec![0.0; (nPoints) as usize];
    let mut y = vec![0.0; (nPoints) as usize];
    let lambda1 = pow(svd.d[u(1)], sv_splitfactor);
    let lambda2 = pow(svd.d[u(2)], sv_splitfactor);
    asigna(part_mut(&mut x, 1, nr), &columna(&svd.u, 1).vec().iter().map(|v| v * lambda1).collect::<Vec<f64>>());
    asigna(part_mut(&mut y, 1, nr), &columna(&svd.u, 2).vec().iter().map(|v| v * lambda2).collect::<Vec<f64>>());
    let lambda3 = svd.d[u(1)] / lambda1;
    let lambda4 = svd.d[u(2)] / lambda2;
    asigna(part_mut(&mut x, nr + 1, nPoints), &columna(&svd.v, 1).vec().iter().map(|v| v * lambda3).collect::<Vec<f64>>());
    asigna(part_mut(&mut y, nr + 1, nPoints), &columna(&svd.v, 2).vec().iter().map(|v| v * lambda4).collect::<Vec<f64>>());
    if xmax <= xmin {
        NUMextrema_u_out(&x, &mut xmin, &mut xmax);
    }
    if xmax <= xmin {
        xmax += 1.0;
        xmin -= 1.0;
    }
    if ymax <= ymin {
        NUMextrema_u_out(&y, &mut ymin, &mut ymax);
    }
    if ymax <= ymin {
        ymax += 1.0;
        ymin -= 1.0;
    }
    if isundef(xmin) || isundef(xmax) || isundef(ymin) || isundef(ymax) {
        return Ok(());
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setInner();
    if labelsize > 0 {
        g.Graphics_setFontSize(labelsize as f64);
    }
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    for i in 1..=nPoints {
        let mut label;
        if i <= nr {
            label = s(&me.rowLabels[u(i)]);
            if label.is_empty() {
                label = "?__r_";
            }
        } else {
            label = s(&me.columnLabels[u(i - nr)]);
            if label.is_empty() {
                label = "?__c_";
            }
        }
        g.Graphics_text(x[u(i)], y[u(i)], &format!("{}", label));
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_marksBottom(2, true, true, false);
    }
    if labelsize > 0 {
        g.Graphics_setFontSize(fontsize);
    }
    Ok(())
}
pub fn TableOfReal_drawBoxPlots(me: &TableOfReal, g: &mut Graphics, mut rowmin: i64, mut rowmax: i64, mut colmin: i64, mut colmax: i64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    if rowmax < rowmin || rowmax < 1 {
        rowmin = 1;
        rowmax = me.numberOfRows;
    }
    if rowmin < 1 {
        rowmin = 1;
    }
    if rowmax > me.numberOfRows {
        rowmax = me.numberOfRows;
    }
    let numberOfRows = rowmax - rowmin + 1;
    if colmax < colmin || colmax < 1 {
        colmin = 1;
        colmax = me.numberOfColumns;
    }
    if colmin < 1 {
        colmin = 1;
    }
    if colmax > me.numberOfColumns {
        colmax = me.numberOfColumns;
    }
    if ymax <= ymin {
        let yrange = &NUMextrema_u_MAT(&part_MAT(&me.data, rowmin, rowmax, colmin, colmax));
        if yrange.undef() {
            return Ok(());
        }
        ymin = yrange.min;
        ymax = yrange.max;
    }
    g.Graphics_setWindow(colmin as f64 - 0.5, colmax as f64 + 0.5, ymin, ymax)?;
    g.Graphics_setInner();
    let mut data = vec![0.0; (numberOfRows) as usize];
    for j in colmin..=colmax {
        let x = j as f64;
        let r = 0.05;
        let w = 0.2;
        let mut ndata = 0;
        for i in 1..=numberOfRows {
            if isdefined(me.data[p(rowmin + i - 1, j)]) {
                data[u({ ndata += 1; ndata })] = me.data[p(rowmin + i - 1, j)];
            }
        }
        Graphics_boxAndWhiskerPlot(g, &data, x, r, w, ymin, ymax)?;
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        for j in colmin..=colmax {
            if !me.columnLabels.is_empty() && me.columnLabels[u(j)].is_some() && car(s(&me.columnLabels[u(j)]), 0) != '\0' {
                g.Graphics_markBottom(j as f64, false, true, false, Some(s(&me.columnLabels[u(j)])));
            }
        }
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
pub fn TableOfReal_drawScatterPlotMatrix(me: &TableOfReal, g: &mut Graphics, mut colb: i64, mut cole: i64, fractionWhite: f64) -> R<()> {
    if colb == 0 && cole == 0 {
        colb = 1;
        cole = me.numberOfColumns;
    } else if cole < colb || colb < 1 || cole > me.numberOfColumns {
        return Ok(());
    }
    let numberOfColumns = cole - colb + 1;
    if numberOfColumns == 1 {
        return Ok(());
    }
    let mut colmin = vec![0.0; (numberOfColumns) as usize];
    let mut colmax = vec![0.0; (numberOfColumns) as usize];
    for j in 1..=numberOfColumns {
        colmin[u(j)] = NUMmin_u(&columna(&me.data, (colb + j - 1) as usize).vec());
        colmax[u(j)] = NUMmax_u(&columna(&me.data, (colb + j - 1) as usize).vec());
        if isundef(colmin[u(j)]) || isundef(colmax[u(j)]) {
            return Ok(());
        }
    }
    for j in 1..=numberOfColumns {
        let mut extra = fractionWhite * fabs(colmax[u(j)] - colmin[u(j)]);
        if extra == 0.0 {
            extra = 0.5;
        }
        colmin[u(j)] -= extra;
        colmax[u(j)] += extra;
    }
    g.Graphics_setWindow(0.0, numberOfColumns as f64, 0.0, numberOfColumns as f64)?;
    g.Graphics_setInner();
    g.Graphics_line(0.0, numberOfColumns as f64, numberOfColumns as f64, numberOfColumns as f64);
    g.Graphics_line(0.0, 0.0, 0.0, numberOfColumns as f64);
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    for icol in 1..=numberOfColumns {
        let ycol = colb + icol - 1;
        g.Graphics_line(0.0, (numberOfColumns - icol) as f64, numberOfColumns as f64, (numberOfColumns - icol) as f64);
        g.Graphics_line(icol as f64, numberOfColumns as f64, icol as f64, 0.0);
        for irow in 1..=numberOfColumns {
            let xcol = colb + irow - 1;
            if icol == irow {
                let mut mark = s(&me.columnLabels[u(xcol)]);
                let mut label = String::new();
                if me.columnLabels[u(xcol)].is_none() {
                    label = Melder_sprint(40, &&format!("Column {}", xcol));
                    mark = &label;
                }
                g.Graphics_text(irow as f64 - 0.5, (numberOfColumns - icol) as f64 + 0.5, mark);
            } else {
                for k in 1..=me.numberOfRows {
                    let x = (irow - 1) as f64 + (me.data[p(k, xcol)] - colmin[u(irow)]) / (colmax[u(irow)] - colmin[u(irow)]);
                    let y = (numberOfColumns - icol) as f64 + (me.data[p(k, ycol)] - colmin[u(icol)]) / (colmax[u(icol)] - colmin[u(icol)]);
                    let mark = if EMPTY_STRING(s(&me.rowLabels[u(k)])) { "+" } else { s(&me.rowLabels[u(k)]) };
                    g.Graphics_text(x, y, mark);
                }
            }
        }
    }
    g.Graphics_unsetInner();
    Ok(())
}
pub fn TableOfReal_drawAsScalableSquares(me: &TableOfReal, g: &mut Graphics, mut rowmin: i64, mut rowmax: i64, mut colmin: i64, mut colmax: i64, origin: kGraphicsMatrixOrigin, cellSizeFactor: f64, fillOrder: kGraphicsMatrixCellDrawingOrder, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        NUMfixIndicesInRange(1, me.numberOfRows, &mut rowmin, &mut rowmax)?;
        NUMfixIndicesInRange(1, me.numberOfColumns, &mut colmin, &mut colmax)?;
        let mut thee = alg::TableOfReal_to_Matrix(me);
        g.Graphics_setWindow(colmin as f64 - 0.5, colmax as f64 + 0.5, rowmin as f64 - 0.5, rowmax as f64 + 0.5)?;
        g.Graphics_setInner();
        Matrix_drawAsSquares_inside(&thee, g, colmin as f64 - 0.5, colmax as f64 + 0.5, rowmin as f64 - 0.5, rowmax as f64 + 0.5, origin, cellSizeFactor, fillOrder)?;
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_marksBottomEvery(1.0, 1.0, false, true, false)?;
            g.Graphics_marksLeftEvery(1.0, 1.0, false, true, false)?;
        }
        Ok(())
    })();
    Ok(())
}
pub fn TableOfReal_drawScatterPlot(me: &TableOfReal, g: &mut Graphics, icx: i64, icy: i64, mut rowb: i64, mut rowe: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, labelSize: i64, useRowLabels: bool, label: &str, garnish: bool) -> R<()> {
    let fontSize = g.Graphics_inqFontSize();
    if !(icx >= 1 && icx <= me.numberOfColumns) { return throw(format!("The horizontal column number should be in the range from 1 to {}.", me.numberOfColumns)); }
    if !(icy >= 1 && icy <= me.numberOfColumns) { return throw(format!("The vertical column number should be in the range from 1 to {}.", me.numberOfColumns)); }
    if rowb < 1 {
        rowb = 1;
    }
    if rowe > me.numberOfRows {
        rowe = me.numberOfRows;
    }
    if rowe <= rowb {
        rowb = 1;
        rowe = me.numberOfRows;
    }
    if xmax == xmin {
        let xrange = &NUMextrema_u_MAT(&part_MAT(&me.data, rowb, rowe, icx, icx));
        if xrange.undef() {
            return Ok(());
        }
        let mut tmp = (if xrange.max == xrange.min { 0.5 } else { 0.0 });
        xmin = xrange.min - tmp;
        xmax = xrange.max + tmp;
    }
    if ymax == ymin {
        let yrange = &NUMextrema_u_MAT(&part_MAT(&me.data, rowb, rowe, icy, icy));
        if yrange.undef() {
            return Ok(());
        }
        let tmp = (if yrange.max == yrange.min { 0.5 } else { 0.0 });
        ymin = yrange.min - tmp;
        ymax = yrange.max + tmp;
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setInner();
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_setFontSize(labelSize as f64);
    for i in rowb..=rowe {
        let x = me.data[p(i, icx)];
        let y = me.data[p(i, icy)];
        if ((xmin < xmax && x >= xmin && x <= xmax) || (xmin > xmax && x <= xmin && x >= xmax)) && ((ymin < ymax && y >= ymin && y <= ymax) || (ymin > ymax && y <= ymin && y >= ymax)) {
            let mark = if useRowLabels { me.rowLabels[u(i)].as_deref() } else { Some(label) };
            if let Some(mark) = mark {
                g.Graphics_text(x, y, mark);
            }
        }
    }
    g.Graphics_setFontSize(fontSize);
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        if ymin < ymax {
            if me.columnLabels[u(icx)].is_some() {
                g.Graphics_textBottom(true, s(&me.columnLabels[u(icx)]));
            }
            g.Graphics_marksBottom(2, true, true, false);
        } else {
            if me.columnLabels[u(icx)].is_some() {
                g.Graphics_textTop(true, s(&me.columnLabels[u(icx)]));
            }
            g.Graphics_marksTop(2, true, true, false);
        }
        if xmin < xmax {
            if me.columnLabels[u(icy)].is_some() {
                g.Graphics_textLeft(true, s(&me.columnLabels[u(icy)]));
            }
            g.Graphics_marksLeft(2, true, true, false);
        } else {
            if me.columnLabels[u(icy)].is_some() {
                g.Graphics_textRight(true, s(&me.columnLabels[u(icy)]));
            }
            g.Graphics_marksRight(2, true, true, false);
        }
    }
    Ok(())
}
pub fn TableOfReal_drawVectors(me: &TableOfReal, g: &mut Graphics, colx1: i64, coly1: i64, colx2: i64, coly2: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, vectype: i64, labelsize: i64, garnish: bool) -> R<()> {
    let nx = me.numberOfColumns;
    let ny = me.numberOfRows;
    let fontsize = g.Graphics_inqFontSize();
    if !(colx1 > 0 && colx1 <= nx && coly1 > 0 && coly1 <= nx) { return throw(format!("The index in the \"From\" column(s) should be in range [1, {}].", nx)); }
    if !(colx2 > 0 && colx2 <= nx && coly2 > 0 && coly2 <= nx) { return throw(format!("The index in the \"To\" column(s) should be in range [1, {}].", nx)); }
    if xmin >= xmax {
        let x1 = &NUMextrema_u(&columna(&me.data, colx1 as usize).vec());
        let x2 = &NUMextrema_u(&columna(&me.data, colx2 as usize).vec());
        if x1.undef() || x2.undef() {
            return Ok(());
        }
        xmin = min(x1.min, x2.min);
        xmax = max(x1.max, x2.max);
    }
    if ymin >= ymax {
        let y1 = &NUMextrema_u(&columna(&me.data, coly1 as usize).vec());
        let y2 = &NUMextrema_u(&columna(&me.data, coly2 as usize).vec());
        if y1.undef() || y2.undef() {
            return Ok(());
        }
        ymin = min(y1.min, y2.min);
        ymax = max(y1.max, y2.max);
    }
    if xmin == xmax {
        if ymin == ymax {
            return Ok(());
        }
        xmin -= 0.5;
        xmax += 0.5;
    }
    if ymin == ymax {
        ymin -= 0.5;
        ymax += 0.5;
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setInner();
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    if labelsize > 0 {
        g.Graphics_setFontSize(labelsize as f64);
    }
    for i in 1..=ny {
        let x1 = me.data[p(i, colx1)];
        let y1 = me.data[p(i, coly1)];
        let x2 = me.data[p(i, colx2)];
        let y2 = me.data[p(i, coly2)];
        let mark = if EMPTY_STRING(s(&me.rowLabels[u(i)])) { "" } else { s(&me.rowLabels[u(i)]) };
        if vectype == Graphics_LINE {
            g.Graphics_line(x1, y1, x2, y2);
        } else if vectype == Graphics_TWOWAYARROW {
            g.Graphics_arrow(x1, y1, x2, y2);
            g.Graphics_arrow(x2, y2, x1, y1);
        } else {
            g.Graphics_arrow(x1, y1, x2, y2);
        }
        if labelsize > 0 {
            g.Graphics_text(x1, y1, mark);
        }
    }
    if labelsize > 0 {
        g.Graphics_setFontSize(fontsize);
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_marksBottom(2, true, true, false);
    }
    Ok(())
}
pub fn TableOfReal_drawColumnAsDistribution(me: &TableOfReal, g: &mut Graphics, column: i64, minimum: f64, maximum: f64, nBins: i64, freqMin: f64, freqMax: f64, cumulative: bool, garnish: bool) -> R<()> {
    if column < 1 || column > me.numberOfColumns {
        return Ok(());
    }
    let mut thee = alg::TableOfReal_to_Matrix(me);
    Matrix_drawDistribution(&thee, g, column as f64 - 0.5, column as f64 + 0.5, 0.0, 0.0, minimum, maximum, nBins, freqMin, freqMax, cumulative, garnish)?;
    if garnish && me.columnLabels[u(column)].is_some() {
        g.Graphics_textBottom(true, s(&me.columnLabels[u(column)]));
    }
    Ok(())
}
