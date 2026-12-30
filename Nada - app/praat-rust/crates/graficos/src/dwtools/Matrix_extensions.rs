// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Matrix_extensions.cpp. Copyright (C) 1993-2023, 2026 David Weenink
use crate::comun::*;

pub fn Matrix_scatterPlot(me: &Matrix, g: &mut Graphics, icx: i64, icy: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, size_mm: f64, mark: &str, garnish: bool) -> R<()> {
    let ix = icx.abs();
    let iy = icy.abs();
    if ix < 1 || ix > me.nx || iy < 1 || iy > me.nx {
        return Ok(());
    }
    if xmax <= xmin {
        Matrix_getWindowExtrema(me, ix, ix, 1, me.ny, &mut xmin, &mut xmax);
        if xmax <= xmin {
            xmin -= 0.5;
            xmax += 0.5;
        }
    }
    if ymax <= ymin {
        Matrix_getWindowExtrema(me, iy, iy, 1, me.ny, &mut ymin, &mut ymax);
        if ymax <= ymin {
            ymin -= 0.5;
            ymax += 0.5;
        }
    }
    g.Graphics_setInner();
    if icx < 0 {
        std::mem::swap(&mut xmin, &mut xmax);
    }
    if icy < 0 {
        std::mem::swap(&mut ymin, &mut ymax);
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    for i in 1..=me.ny {
        if me.z[p(i, ix)] >= xmin && me.z[p(i, ix)] <= xmax && me.z[p(i, iy)] >= ymin && me.z[p(i, iy)] <= ymax {
            g.Graphics_mark(me.z[p(i, ix)], me.z[p(i, iy)], size_mm, mark);
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        if ymin * ymax < 0.0 {
            g.Graphics_markLeft(0.0, true, true, true, None);
        }
        g.Graphics_marksBottom(2, true, true, false);
        if xmin * xmax < 0.0 {
            g.Graphics_markBottom(0.0, true, true, true, None);
        }
    }
    Ok(())
}
pub fn nummat_vectorize(m: &MAT, rowmin: i64, rowmax: i64, colmin: i64, colmax: i64) -> Vec<f64> {
    let numberOfElements = (rowmax - rowmin + 1) * (colmax - colmin + 1);
    let mut result = vec![0.0; (numberOfElements) as usize];
    let mut irow = rowmin;
    let mut index = 1;
    while irow <= rowmax {
        for icol in colmin..=colmax {
            result[u({ index += 1; index - 1 })] = m[p(irow, icol)];
        }
        irow += 1;
    }
    result
}
pub fn Matrix_drawAsSquares_inside(me: &Matrix, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, origin: kGraphicsMatrixOrigin, cellAreaScaleFactor: f64, drawingOrder: kGraphicsMatrixCellDrawingOrder) -> R<()> {
    let mut colmin = 0;
    let mut colmax = 0;
    let mut rowmin = 0;
    let mut rowmax = 0;
    let numberOfColumns = Matrix_getWindowSamplesX(me, xmin, xmax, &mut colmin, &mut colmax)?;
    let numberOfRows = Matrix_getWindowSamplesY(me, ymin, ymax, &mut rowmin, &mut rowmax)?;
    let numberOfCells = numberOfRows * numberOfColumns;
    let mut perm = alg::Permutation_create(numberOfCells, true);
    if drawingOrder == kGraphicsMatrixCellDrawingOrder::ROWS {} else if drawingOrder == kGraphicsMatrixCellDrawingOrder::RANDOM {
        alg::Permutation_permuteRandomly_inplace(&mut perm, 1, numberOfCells)?;
    } else if drawingOrder == kGraphicsMatrixCellDrawingOrder::INCREASING_VALUES || drawingOrder == kGraphicsMatrixCellDrawingOrder::DECREASING_VALUES {
        let mut v = nummat_vectorize(&me.z, rowmin, rowmax, colmin, colmax);
        NUMsortTogether(&mut v, &mut perm.p);
        if drawingOrder == kGraphicsMatrixCellDrawingOrder::DECREASING_VALUES {
            alg::Permutation_reverse_inline(&mut perm, 1, numberOfCells)?;
        }
    } else if drawingOrder == kGraphicsMatrixCellDrawingOrder::COLUMNS {
        alg::Permutation_tableJump_inline(&mut perm, numberOfColumns, 1);
    }
    let extremum = NUMextremum_u_MAT(&me.z);
    if isundef(extremum) {
        return Ok(());
    }
    let colour = g.Graphics_inqColour();
    let scaleFactor = sqrt(cellAreaScaleFactor);
    for i in 1..=numberOfCells {
        let index = alg::Permutation_getValueAtIndex(&perm, i);
        let irow = rowmin + (index - 1) / numberOfColumns;
        let icol = colmin + (index - 1) % numberOfColumns;
        let z = me.z[p(irow, icol)];
        let xfraction = sqrt(fabs(z) / extremum);
        let yfraction = xfraction;
        let halfCellWidth = xfraction * 0.5 * me.dx * scaleFactor;
        let halfCellHeight = yfraction * 0.5 * me.dy * scaleFactor;
        let mut cellLeft = 0.0;
        let mut cellTop = 0.0;
        if origin == kGraphicsMatrixOrigin::TOP_LEFT {
            cellLeft = Matrix_columnToX(me, icol) - halfCellWidth;
            cellTop = Matrix_rowToY(me, rowmax - irow + rowmin) + halfCellHeight;
        } else if origin == kGraphicsMatrixOrigin::TOP_RIGHT {
            cellLeft = Matrix_columnToX(me, colmax - icol + colmin) - halfCellWidth;
            cellTop = Matrix_rowToY(me, rowmax - irow + rowmin) + halfCellHeight;
        } else if origin == kGraphicsMatrixOrigin::BOTTOM_LEFT {
            cellLeft = Matrix_columnToX(me, icol) - halfCellWidth;
            cellTop = Matrix_rowToY(me, irow) + halfCellHeight;
        } else {
            cellLeft = Matrix_columnToX(me, colmax - icol + colmin) - halfCellWidth;
            cellTop = Matrix_rowToY(me, irow) + halfCellHeight;
        }
        let mut cellRight = fma(2.0, halfCellWidth, cellLeft);
        let mut cellBottom = fma(-2.0, halfCellHeight, cellTop);
        cellLeft = max(cellLeft, xmin);
        cellRight = min(cellRight, xmax);
        cellTop = min(cellTop, ymax);
        cellBottom = max(cellBottom, ymin);
        if z > 0.0 {
            g.Graphics_setColour(Melder_WHITE);
        }
        g.Graphics_fillRectangle(cellRight, cellLeft, cellBottom, cellTop);
        g.Graphics_setColour(colour);
        g.Graphics_rectangle(cellRight, cellLeft, cellBottom, cellTop);
    }
    Ok(())
}
pub fn Matrix_drawAsSquares(me: &Matrix, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    SampledXY_unidirectionalAutowindowY(me, &mut ymin, &mut ymax);
    if xmin >= xmax || ymin >= ymax {
        return Ok(());
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    Matrix_drawAsSquares_inside(me, g, xmin, xmax, ymin, ymax, kGraphicsMatrixOrigin::BOTTOM_LEFT, 0.95 * 0.95, kGraphicsMatrixCellDrawingOrder::ROWS)?;
    g.Graphics_setGrey(0.0);
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        if ymin * ymax < 0.0 {
            g.Graphics_markLeft(0.0, true, true, true, None);
        }
        g.Graphics_marksBottom(2, true, true, false);
        if xmin * xmax < 0.0 {
            g.Graphics_markBottom(0.0, true, true, true, None);
        }
    }
    Ok(())
}
pub fn Matrix_drawDistribution(me: &Matrix, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, mut minimum: f64, mut maximum: f64, mut nBins: i64, mut freqMin: f64, mut freqMax: f64, cumulative: bool, garnish: bool) -> R<()> {
    if nBins <= 0 {
        return Ok(());
    }
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    SampledXY_unidirectionalAutowindowY(me, &mut ymin, &mut ymax);
    let mut ixmin = 0;
    let mut ixmax = 0;
    let mut iymin = 0;
    let mut iymax = 0;
    if (Matrix_getWindowSamplesX(me, xmin, xmax, &mut ixmin, &mut ixmax)? == 0) || (Matrix_getWindowSamplesY(me, ymin, ymax, &mut iymin, &mut iymax)? == 0) {
        return Ok(());
    }
    if maximum <= minimum {
        Matrix_getWindowExtrema(me, ixmin, ixmax, iymin, iymax, &mut minimum, &mut maximum);
    }
    if maximum <= minimum {
        minimum -= 1.0;
        maximum += 1.0;
    }
    if nBins < 1 {
        nBins = 10;
    }
    let mut freq = vec![0.0; (nBins) as usize];
    let binWidth = (maximum - minimum) / nBins as f64;
    let mut nxy = 0;
    for i in iymin..=iymax {
        for j in ixmin..=ixmax {
            let bin = 1 + Melder_ifloor((me.z[p(i, j)] - minimum) / binWidth)?;
            if bin <= nBins && bin > 0 {
                freq[u(bin)] += 1.0;
                nxy += 1;
            }
        }
    }
    if freqMax <= freqMin {
        if cumulative {
            freqMin = 0.0;
            freqMax = 1.0;
        } else {
            NUMextrema_u_out(&freq, &mut freqMin, &mut freqMax);
            if isundef(freqMin) || isundef(freqMax) {
                return Ok(());
            }
            if freqMax <= freqMin {
                freqMin = (if freqMin > 1.0 { freqMin - 1.0 } else { 0.0 });
                freqMax += 1.0;
            }
        }
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(minimum, maximum, freqMin, freqMax)?;
    let mut fi = 0.0;
    for i in 1..=nBins {
        fi = (if cumulative { fi + freq[u(i)] / nxy as f64 } else { freq[u(i)] });
        let ftmp = min(fi, freqMax);
        if ftmp > freqMin {
            g.Graphics_rectangle(fma((i - 1) as f64, binWidth, minimum), fma(i as f64, binWidth, minimum), freqMin, ftmp);
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        if !cumulative {
            g.Graphics_textLeft(true, "Number/bin");
        }
    }
    Ok(())
}
pub fn Matrix_drawSliceY(me: &Matrix, g: &mut Graphics, x: f64, mut ymin: f64, mut ymax: f64, mut min: f64, mut max: f64) -> R<()> {
    if x < me.xmin || x > me.xmax {
        return Ok(());
    }
    let ix = Matrix_xToNearestColumn(me, x)?;
    if ymax <= ymin {
        ymin = me.ymin;
        ymax = me.ymax;
    }
    let mut iymin = 0;
    let mut iymax = 0;
    let ny = Matrix_getWindowSamplesY(me, ymin, ymax, &mut iymin, &mut iymax)?;
    if ny < 1 {
        return Ok(());
    }
    if max <= min {
        Matrix_getWindowExtrema(me, ix, ix, iymin, iymax, &mut min, &mut max);
    }
    if max <= min {
        min -= 0.5;
        max += 0.5;
    }
    let ysize = iymax - iymin + 1;
    let mut y = vec![0.0; (ysize) as usize];
    g.Graphics_setWindow(ymin, ymax, min, max)?;
    g.Graphics_setInner();
    for i in iymin..=iymax {
        y[u(i - iymin + 1)] = me.z[p(i, ix)];
    }
    g.Graphics_function(&y, (1) as usize, (ysize) as usize, Matrix_rowToY(me, iymin), Matrix_rowToY(me, iymax))?;
    g.Graphics_unsetInner();
    Ok(())
}
