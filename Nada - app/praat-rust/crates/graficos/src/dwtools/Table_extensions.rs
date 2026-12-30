// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Table_extensions.cpp. Copyright (C) 1997-2026 David Weenink, 2011-2021,2023,2024,2026 Paul Boersma
use crate::comun::*;

pub fn intervalsIntersect(mut x1: f64, mut x2: f64, mut xmin: f64, mut xmax: f64, mut out_xc1: Option<&mut f64>, mut out_xc2: Option<&mut f64>) -> bool {
    if x1 > x2 {
        std::mem::swap(&mut x1, &mut x2);
    }
    if xmin > xmax {
        std::mem::swap(&mut xmin, &mut xmax);
    }
    let mut xc1 = x1;
    let mut xc2 = x2;
    let mut intersect = true;
    if x2 <= xmin || x1 >= xmax {
        intersect = false;
    } else {
        if x1 < xmin {
            xc1 = xmin;
        }
        if x2 > xmax {
            xc2 = xmax;
        }
    }
    if let Some(out_xc1) = out_xc1.as_deref_mut() {
        *out_xc1 = xc1;
    }
    if let Some(out_xc2) = out_xc2.as_deref_mut() {
        *out_xc2 = xc2;
    }
    intersect
}
pub fn Table_horizontalErrorBarsPlot(me: &mut Table, g: &mut Graphics, xcolumn: i64, ycolumn: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, xci_min: i64, xci_max: i64, bar_mm: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        let nrows = me.rows.at.len() as i64;
        if xcolumn < 1 || xcolumn > nrows || ycolumn < 1 || ycolumn > nrows || (xci_min != 0 && xci_min > nrows) || (xci_max != 0 && xci_max > nrows) {
            return Ok(());
        }
        if ymin >= ymax {
            Table_getExtrema(me, ycolumn, &mut ymin, &mut ymax);
            if ymin >= ymax {
                ymin -= 1.0;
                ymax += 1.0;
            }
        }
        let mut x1min = 0.0;
        let mut x1max = 0.0;
        if xmin >= xmax {
            Table_getExtrema(me, xcolumn, &mut xmin, &mut xmax);
            if xci_min > 0 {
                Table_getExtrema(me, xci_min, &mut x1min, &mut x1max);
                xmin -= x1max;
            }
            if xci_max > 0 {
                Table_getExtrema(me, xci_max, &mut x1min, &mut x1max);
                xmax += x1max;
            }
            if xmin >= xmax {
                xmin -= 1.0;
                xmax += 1.0;
            }
        }
        g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
        g.Graphics_setInner();
        let dy = g.Graphics_dyMMtoWC(bar_mm);
        for irow in 1..=me.rows.at.len() as i64 {
            let x = Table_getNumericValue_a(me, irow, xcolumn);
            let y = Table_getNumericValue_a(me, irow, ycolumn);
            let dx1 = if xci_min > 0 { Table_getNumericValue_a(me, irow, xci_min) } else { 0.0 };
            let dx2 = if xci_max > 0 { Table_getNumericValue_a(me, irow, xci_max) } else { 0.0 };
            let x1 = x - dx1;
            let x2 = x + dx2;
            if x <= xmax && x >= xmin && y <= ymax && y >= ymin {
                let mut xc1 = 0.0;
                let mut yc1 = 0.0;
                let mut xc2 = 0.0;
                let mut yc2 = 0.0;
                if intervalsIntersect(x1, x2, xmin, xmax, Some(&mut xc1), Some(&mut xc2)) {
                    g.Graphics_line(xc1, y, xc2, y);
                    if dy > 0.0 && intervalsIntersect(y - dy / 2.0, y + dy / 2.0, ymin, ymax, Some(&mut yc1), Some(&mut yc2)) {
                        if xc1 >= xmin && dx1 > 0.0 {
                            g.Graphics_line(xc1, yc1, xc1, yc2);
                        }
                        if xc2 <= xmax && dx2 > 0.0 {
                            g.Graphics_line(xc2, yc1, xc2, yc2);
                        }
                    }
                }
            }
        }
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_marksLeft(2, true, true, false);
            g.Graphics_marksBottom(2, true, true, false);
        }
        Ok(())
    })();
    Ok(())
}
pub fn Table_verticalErrorBarsPlot(me: &mut Table, g: &mut Graphics, xcolumn: i64, ycolumn: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, yci_min: i64, yci_max: i64, bar_mm: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        let nrows = me.rows.at.len() as i64;
        if xcolumn < 1 || xcolumn > nrows || ycolumn < 1 || ycolumn > nrows || (yci_min != 0 && yci_min > nrows) || (yci_max != 0 && yci_max > nrows) {
            return Ok(());
        }
        if xmin >= xmax {
            Table_getExtrema(me, ycolumn, &mut ymin, &mut ymax);
            if xmin >= xmax {
                xmin -= 1.0;
                xmax += 1.0;
            }
        }
        if ymin >= ymax {
            let mut y1min = 0.0;
            let mut y1max = 0.0;
            Table_getExtrema(me, ycolumn, &mut ymin, &mut ymax);
            if yci_min as f64 > 0.0 {
                Table_getExtrema(me, yci_min, &mut y1min, &mut y1max);
                ymin -= y1max;
            }
            if yci_max as f64 > 0.0 {
                Table_getExtrema(me, yci_max, &mut y1min, &mut y1max);
                ymax += y1max;
            }
            if ymin >= ymax {
                ymin -= 1.0;
                ymax += 1.0;
            }
        }
        g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
        g.Graphics_setInner();
        let dx = g.Graphics_dxMMtoWC(bar_mm);
        for irow in 1..=me.rows.at.len() as i64 {
            let x = Table_getNumericValue_a(me, irow, xcolumn);
            let y = Table_getNumericValue_a(me, irow, ycolumn);
            let dy1 = if yci_min > 0 { Table_getNumericValue_a(me, irow, yci_min) } else { 0.0 };
            let dy2 = if yci_max > 0 { Table_getNumericValue_a(me, irow, yci_max) } else { 0.0 };
            let y1 = y - dy1;
            let y2 = y + dy2;
            if x <= xmax && x >= xmin && y <= ymax && y >= ymin {
                let mut xc1 = 0.0;
                let mut yc1 = 0.0;
                let mut xc2 = 0.0;
                let mut yc2 = 0.0;
                if intervalsIntersect(y1, y2, ymin, ymax, Some(&mut yc1), Some(&mut yc2)) {
                    g.Graphics_line(x, yc1, x, yc2);
                    if dx > 0.0 && intervalsIntersect(x - dx / 2.0, x + dx / 2.0, xmin, xmax, Some(&mut xc1), Some(&mut xc2)) {
                        if yc1 >= ymin && dy1 > 0.0 {
                            g.Graphics_line(xc1, yc1, xc2, yc1);
                        }
                        if yc2 <= ymax && dy2 > 0.0 {
                            g.Graphics_line(xc1, yc2, xc2, yc2);
                        }
                    }
                }
            }
        }
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_marksLeft(2, true, true, false);
            g.Graphics_marksBottom(2, true, true, false);
        }
        Ok(())
    })();
    Ok(())
}
pub fn Table_normalProbabilityPlot(me: &mut Table, g: &mut Graphics, column: i64, mut numberOfQuantiles: i64, numberOfSigmas: f64, labelSize: f64, label: &str, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        if column < 1 || column > me.numberOfColumns {
            return Ok(());
        }
        alg::Table_numericize_a(me, column);
        let numberOfData = me.rows.at.len() as i64;
        let mut data = vec![0.0; (numberOfData) as usize];
        for irow in 1..=numberOfData {
            data[u(irow)] = me.rows.at[u(irow)].cells[u(column)].number;
        }
        let stats = &NUMmeanStdev(&data);
        let mut xmin = 100.0;
        let mut xmax = -xmin;
        let mut ymin = 1e308;
        let mut ymax = -ymin;
        if numberOfSigmas != 0.0 {
            xmin = -numberOfSigmas;
            xmax = numberOfSigmas;
            ymin = fma(-numberOfSigmas, stats.stdev, stats.mean);
            ymax = fma(numberOfSigmas, stats.stdev, stats.mean);
        }
        sort_e_VEC_inout(&mut data);
        numberOfQuantiles = if numberOfData < numberOfQuantiles { numberOfData } else { numberOfQuantiles };
        let mut thee = alg::TableOfReal_create(numberOfQuantiles, 2)?;
        alg::TableOfReal_setColumnLabel(&mut thee, 1, Some("Normal distribution quantiles"));
        alg::TableOfReal_setColumnLabel(&mut thee, 2, me.columnHeaders[u(column)].label.as_deref());
        let un = pow(0.5, 1.0 / numberOfQuantiles as f64);
        for irow in 1..=numberOfQuantiles {
            let ui = if irow == 1 { 1.0 - un } else { (if irow == numberOfQuantiles { un } else { (irow as f64 - 0.3175) / (numberOfQuantiles as f64 + 0.365) }) };
            let q = NUMquantile(&data, ui);
            let zq = -NUMinvGaussQ(ui);
            thee.data[p(irow, 1)] = zq;
            thee.data[p(irow, 2)] = q;
            if numberOfSigmas == 0.0 {
                xmin = if zq < xmin { zq } else { xmin };
                xmax = if zq > xmax { zq } else { xmax };
                ymin = if q < ymin { q } else { ymin };
                ymax = if q > ymax { q } else { ymax };
            }
        }
        TableOfReal_drawScatterPlot(&thee, g, 1, 2, 1, numberOfQuantiles, xmin, xmax, ymin, ymax, labelSize as i64, false, label, garnish)?;
        g.Graphics_setInner();
        g.Graphics_setLineType((1) as i32);
        g.Graphics_line(xmin, ymin, xmax, ymax);
        g.Graphics_setLineType((0) as i32);
        g.Graphics_unsetInner();
        Ok(())
    })();
    Ok(())
}
pub fn Table_quantileQuantilePlot_betweenLevels(me: &mut Table, g: &mut Graphics, dataColumn: i64, factorColumn: i64, xlevel: &str, ylevel: &str, numberOfQuantiles: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, labelSize: f64, plotLabel: &str, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        if dataColumn < 1 || dataColumn > me.numberOfColumns || factorColumn < 1 || factorColumn > me.numberOfColumns {
            return Ok(());
        }
        alg::Table_numericize_a(me, dataColumn);
        let numberOfData = me.rows.at.len() as i64;
        let mut xdata = vec![0.0; (numberOfData) as usize];
        let mut ydata = vec![0.0; (numberOfData) as usize];
        let mut xnumberOfData = 0;
        let mut ynumberOfData = 0;
        for irow in 1..=numberOfData {
            let label = s(&me.rows.at[u(irow)].cells[u(factorColumn)].string);
            let val = me.rows.at[u(irow)].cells[u(dataColumn)].number;
            if label == xlevel {
                xdata[u({ xnumberOfData += 1; xnumberOfData })] = val;
            } else if label == ylevel {
                ydata[u({ ynumberOfData += 1; ynumberOfData })] = val;
            }
        }
        if xnumberOfData == 0 || ynumberOfData == 0 {
            return Ok(());
        }
        xdata.resize(xnumberOfData as usize, 0.0);
        ydata.resize(ynumberOfData as usize, 0.0);
        if xmin == xmax {
            NUMextrema_u_out(part(&xdata, 1, xnumberOfData), &mut xmin, &mut xmax);
            if xmin == xmax {
                xmin -= 1.0;
                xmax += 1.0;
            }
        }
        if ymin == ymax {
            NUMextrema_u_out(part(&ydata, 1, ynumberOfData), &mut ymin, &mut ymax);
            if ymin == ymax {
                ymin -= 1.0;
                ymax += 1.0;
            }
        }
        if isundef(xmin) || isundef(xmax) || isundef(ymin) || isundef(ymax) {
            return Ok(());
        }
        g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
        g.Graphics_setInner();
        Graphics_quantileQuantilePlot(g, numberOfQuantiles, &xdata, &ydata, xmin, xmax, ymin, ymax, labelSize, plotLabel)?;
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_textBottom(true, &format!("{}", format!("{} ({})", s(&me.columnHeaders[u(dataColumn)].label), xlevel)));
            g.Graphics_marksBottom(2, true, true, false);
            g.Graphics_textLeft(true, &format!("{}", format!("{} ({})", s(&me.columnHeaders[u(dataColumn)].label), ylevel)));
            g.Graphics_marksLeft(2, true, true, false);
        }
        Ok(())
    })();
    Ok(())
}
pub fn Table_quantileQuantilePlot(me: &mut Table, g: &mut Graphics, xcolumn: i64, ycolumn: i64, numberOfQuantiles: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, labelSize: f64, plotLabel: &str, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        if xcolumn < 1 || xcolumn > me.numberOfColumns || ycolumn < 1 || ycolumn > me.numberOfColumns {
            return Ok(());
        }
        alg::Table_numericize_a(me, xcolumn);
        alg::Table_numericize_a(me, ycolumn);
        let numberOfData = me.rows.at.len() as i64;
        let mut xdata = vec![0.0; (numberOfData) as usize];
        let mut ydata = vec![0.0; (numberOfData) as usize];
        for irow in 1..=numberOfData {
            xdata[u(irow)] = me.rows.at[u(irow)].cells[u(xcolumn)].number;
            ydata[u(irow)] = me.rows.at[u(irow)].cells[u(ycolumn)].number;
        }
        if xmin == xmax {
            NUMextrema_u_out(&xdata, &mut xmin, &mut xmax);
            if xmin == xmax {
                xmin -= 1.0;
                xmax += 1.0;
            }
        }
        if ymin == ymax {
            NUMextrema_u_out(&ydata, &mut ymin, &mut ymax);
            if ymin == ymax {
                ymin -= 1.0;
                ymax += 1.0;
            }
        }
        if isundef(xmin) || isundef(xmax) || isundef(ymin) || isundef(ymax) {
            return Ok(());
        }
        g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
        g.Graphics_setInner();
        Graphics_quantileQuantilePlot(g, numberOfQuantiles, &xdata, &ydata, xmin, xmax, ymin, ymax, labelSize, plotLabel)?;
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            if me.columnHeaders[u(xcolumn)].label.is_some() {
                g.Graphics_textBottom(true, s(&me.columnHeaders[u(xcolumn)].label));
            }
            g.Graphics_marksBottom(2, true, true, false);
            if me.columnHeaders[u(ycolumn)].label.is_some() {
                g.Graphics_textLeft(true, s(&me.columnHeaders[u(ycolumn)].label));
            }
            g.Graphics_marksLeft(2, true, true, false);
        }
        Ok(())
    })();
    Ok(())
}
pub fn Table_boxPlots_columna(me: &mut Table, g: &mut Graphics, dataColumn: i64, factorColumn: i64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        if dataColumn < 1 || dataColumn > me.numberOfColumns || factorColumn < 1 || factorColumn > me.numberOfColumns {
            return Ok(());
        }
        alg::Table_numericize_a(me, dataColumn);
        let numberOfData = me.rows.at.len() as i64;
        let mut si = alg::Table_to_StringsIndex_column(me, factorColumn, alg::kStrings_sorting::NUMBER_AWARE)?;
        let numberOfLevels = si.classes.as_ref().unwrap().items.len() as i64;
        if ymin == ymax {
            ymax = Table_getMaximum(me, dataColumn)?;
            ymin = Table_getMinimum(me, dataColumn)?;
            if ymax == ymin {
                ymax += 1.0;
                ymin -= 1.0;
            }
        }
        g.Graphics_setWindow(1.0 - 0.5, numberOfLevels as f64 + 0.5, ymin, ymax)?;
        g.Graphics_setInner();
        let mut data = vec![0.0; (numberOfData) as usize];
        for ilevel in 1..=numberOfLevels {
            let mut numberOfDataInLevel = 0;
            for k in 1..=numberOfData {
                if si.classIndex[u(k)] == ilevel {
                    data[u({ numberOfDataInLevel += 1; numberOfDataInLevel })] = Table_getNumericValue_a(me, k, dataColumn);
                }
            }
            Graphics_boxAndWhiskerPlot(g, part(&data, 1, numberOfDataInLevel), ilevel as f64, 0.2, 0.35, ymin, ymax)?;
        }
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            for ilevel in 1..=numberOfLevels {
                let ss = como::<SimpleString>(&*si.classes.as_ref().unwrap().items[u(ilevel)]);
                g.Graphics_markBottom(ilevel as f64, false, true, false, Some(s(&ss.string)));
            }
            g.Graphics_marksLeft(2, true, true, false);
        }
        Ok(())
    })();
    Ok(())
}
pub fn Table_boxPlots(me: &mut Table, g: &mut Graphics, dataColumnNumbers: &[i64], factorColumnNumber: i64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        let numberOfSelectedColumns = dataColumnNumbers.len() as i64;
        if numberOfSelectedColumns == 0 {
            return Ok(());
        }
        let numberOfData = me.rows.at.len() as i64;
        let mut si = alg::Table_to_StringsIndex_column(me, factorColumnNumber, alg::kStrings_sorting::NUMBER_AWARE)?;
        let numberOfLevels = si.classes.as_ref().unwrap().items.len() as i64;
        if ymin == ymax {
            ymin = 1e308;
            ymax = -ymin;
            for icol in 1..=numberOfSelectedColumns {
                let mut ymini = 1e30;
                let ymaxi = -ymini;
                Table_getExtrema(me, dataColumnNumbers[u(icol)], &mut ymini, &mut ymax);
                if ymaxi > ymax {
                    ymax = ymaxi;
                }
                if ymini < ymin {
                    ymin = ymini;
                }
            }
            if ymax == ymin {
                ymax += 1.0;
                ymin -= 1.0;
            }
        }
        g.Graphics_setWindow(1.0 - 0.5, numberOfLevels as f64 + 0.5, ymin, ymax)?;
        g.Graphics_setInner();
        let boxWidth = 4.0;
        let spaceBetweenBoxesInGroup = 1.0;
        let barWidth = boxWidth / 3.0;
        let spaceBetweenGroupsdiv2 = 3.0 / 2.0;
        let widthUnit = 1.0 / (fma(numberOfSelectedColumns as f64, boxWidth, (numberOfSelectedColumns - 1) as f64 * spaceBetweenBoxesInGroup) + spaceBetweenGroupsdiv2 + spaceBetweenGroupsdiv2);
        let mut data = vec![0.0; (numberOfData) as usize];
        for ilevel in 1..=numberOfLevels {
            let xlevel = ilevel as f64;
            for icol in 1..=numberOfSelectedColumns {
                let mut numberOfDataInLevelColumn = 0;
                for irow in 1..=numberOfData {
                    if si.classIndex[u(irow)] == ilevel {
                        data[u({ numberOfDataInLevelColumn += 1; numberOfDataInLevelColumn })] = Table_getNumericValue_a(me, irow, dataColumnNumbers[u(icol)]);
                    }
                }
                if numberOfDataInLevelColumn > 0 {
                    let xc = fma((fma((icol - 1) as f64, (boxWidth + spaceBetweenBoxesInGroup), spaceBetweenGroupsdiv2) + boxWidth / 2.0), widthUnit, xlevel - 0.5);
                    Graphics_boxAndWhiskerPlot(g, part(&data, 1, numberOfDataInLevelColumn), xc, 0.5 * barWidth * widthUnit, 0.5 * boxWidth * widthUnit, ymin, ymax)?;
                }
            }
        }
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            for ilevel in 1..=numberOfLevels {
                let ss = como::<SimpleString>(&*si.classes.as_ref().unwrap().items[u(ilevel)]);
                g.Graphics_markBottom(ilevel as f64, false, true, false, Some(s(&ss.string)));
            }
            g.Graphics_marksLeft(2, true, true, false);
        }
        Ok(())
    })();
    Ok(())
}
pub fn Table_boxPlotsWhere(me: &mut Table, g: &mut Graphics, dataColumnNumbers: &[i64], factorColumnNumber: i64, mut ymin: f64, mut ymax: f64, garnish: bool, formula: &str, interpreter: &mut Praat) -> R<()> {
    let _ = (|| -> R<()> {
        let numberOfSelectedColumns = dataColumnNumbers.len() as i64;
        if numberOfSelectedColumns == 0 {
            return Ok(());
        }
        compila(interpreter, me, formula)?;
        let mut result = 0.0;
        let numberOfData = me.rows.at.len() as i64;
        let mut si = alg::Table_to_StringsIndex_column(me, factorColumnNumber, alg::kStrings_sorting::NUMBER_AWARE)?;
        let numberOfLevels = si.classes.as_ref().unwrap().items.len() as i64;
        if ymin == ymax {
            ymin = 1e308;
            ymax = -ymin;
            for icol in 1..=numberOfSelectedColumns {
                let mut ymini = 1e308;
                let mut ymaxi = -ymini;
                Table_getExtrema(me, dataColumnNumbers[u(icol)], &mut ymini, &mut ymaxi);
                if ymaxi > ymax {
                    ymax = ymaxi;
                }
                if ymini < ymin {
                    ymin = ymini;
                }
            }
            if ymax == ymin {
                ymax += 1.0;
                ymin -= 1.0;
            }
        }
        g.Graphics_setWindow(1.0 - 0.5, numberOfLevels as f64 + 0.5, ymin, ymax)?;
        g.Graphics_setInner();
        let boxWidth = 4.0;
        let spaceBetweenBoxesInGroup = 1.0;
        let barWidth = boxWidth / 3.0;
        let spaceBetweenGroupsdiv2 = 3.0 / 2.0;
        let widthUnit = 1.0 / (fma(numberOfSelectedColumns as f64, boxWidth, (numberOfSelectedColumns - 1) as f64 * spaceBetweenBoxesInGroup) + spaceBetweenGroupsdiv2 + spaceBetweenGroupsdiv2);
        let mut data = vec![0.0; (numberOfData) as usize];
        for ilevel in 1..=numberOfLevels {
            let xlevel = ilevel as f64;
            for icol in 1..=numberOfSelectedColumns {
                let mut numberOfDataInLevelColumn = 0;
                for irow in 1..=numberOfData {
                    if si.classIndex[u(irow)] == ilevel {
                        result = celda(interpreter, irow, dataColumnNumbers[u(icol)])?;
                        if result != 0.0 {
                            data[u({ numberOfDataInLevelColumn += 1; numberOfDataInLevelColumn })] = Table_getNumericValue_a(me, irow, dataColumnNumbers[u(icol)]);
                        }
                    }
                }
                if numberOfDataInLevelColumn > 0 {
                    let xc = fma((fma((icol - 1) as f64, (boxWidth + spaceBetweenBoxesInGroup), spaceBetweenGroupsdiv2) + boxWidth / 2.0), widthUnit, xlevel - 0.5);
                    Graphics_boxAndWhiskerPlot(g, part(&data, 1, numberOfDataInLevelColumn), xc, 0.5 * barWidth * widthUnit, 0.5 * boxWidth * widthUnit, ymin, ymax)?;
                }
            }
        }
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            for ilevel in 1..=numberOfLevels {
                let ss = como::<SimpleString>(&*si.classes.as_ref().unwrap().items[u(ilevel)]);
                g.Graphics_markBottom(ilevel as f64, false, true, false, Some(s(&ss.string)));
            }
            g.Graphics_marksLeft(2, true, true, false);
        }
        Ok(())
    })();
    Ok(())
}
pub fn Table_distributionPlot(me: &mut Table, g: &mut Graphics, dataColumn: i64, minimum: f64, maximum: f64, nBins: i64, freqMin: f64, freqMax: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        if dataColumn < 1 || dataColumn > me.numberOfColumns {
            return Ok(());
        }
        alg::Table_numericize_a(me, dataColumn);
        let mut mrow = 0;
        let mut thee = alg::Matrix_create(1.0, 1.0, 1, 1.0, 1.0, 0.0, (me.rows.at.len() as i64) as f64 + 1.0, me.rows.at.len() as i64, 1.0, 1.0);
        for irow in 1..=me.rows.at.len() as i64 {
            mrow += 1;
            thee.z[p(mrow, 1)] = Table_getNumericValue_a(me, irow, dataColumn);   // C++ escribe z [1] [mrow], que con una sola columna es la misma celda
        }
        Matrix_drawDistribution(&thee, g, 0.0, 1.0, 0.5, mrow as f64 + 0.5, minimum, maximum, nBins, freqMin, freqMax, false, false)?;
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_marksBottom(2, true, true, false);
            if me.columnHeaders[u(dataColumn)].label.is_some() {
                g.Graphics_textBottom(true, s(&me.columnHeaders[u(dataColumn)].label));
            }
            g.Graphics_marksLeft(2, true, true, false);
            g.Graphics_textLeft(true, "Number / bin");
        }
        Ok(())
    })();
    Ok(())
}
pub fn Table_barPlot(me: &mut Table, g: &mut Graphics, columnNumbers: &[i64], mut ymin: f64, mut ymax: f64, labelColumnNumber: i64, xoffsetFraction: f64, interbarFraction: f64, interbarsFraction: f64, colours: &[String], angle: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        if ymax <= ymin {
            ymin = 1e308;
            ymax = -ymin;
            for icol in 1..=columnNumbers.len() as i64 {
                let mut cmin = 0.0;
                let mut cmax = 0.0;
                Table_getExtrema(me, columnNumbers[u(icol)], &mut cmin, &mut cmax);
                if cmin < ymin {
                    ymin = cmin;
                }
                if cmax > ymax {
                    ymax = cmax;
                }
            }
            Melder_clipRight(&mut ymin, 0.0);
            Melder_clipLeft(0.0, &mut ymax);
        }
        if ymin == ymax {
            return Ok(());
        }
        g.Graphics_setInner();
        g.Graphics_setWindow(0.0, 1.0, ymin, ymax)?;
        let numberOfGroups = me.rows.at.len() as i64;
        let groupSize = columnNumbers.len() as i64;
        let bar_width = 1.0 / fma((numberOfGroups * (groupSize - 1)) as f64, interbarFraction, fma((numberOfGroups - 1) as f64, interbarsFraction, fma(2.0, xoffsetFraction, (numberOfGroups * groupSize) as f64)));
        let dx = fma((groupSize - 1) as f64, interbarFraction, interbarsFraction + groupSize as f64) * bar_width;
        for icol in 1..=groupSize {
            let mut xb = fma(xoffsetFraction, bar_width, (icol - 1) as f64 * (1.0 + interbarFraction) * bar_width);
            let mut x1 = xb;
            let index = min(icol, colours.len() as i64);
            let mut colour = MelderColour_fromColourNameOrNumberStringOrRGBString(&colours[u(index)]);
            if !(colour[0] >= 0.0 && colour[0] <= 1.0 && colour[1] >= 0.0 && colour[1] <= 1.0 && colour[2] >= 0.0 && colour[2] <= 1.0) {
                colour = Melder_GREY;
            }
            for irow in 1..=me.rows.at.len() as i64 {
                let x2 = x1 + bar_width;
                let y2 = Melder_clipped(ymin, Table_getNumericValue_a(me, irow, columnNumbers[u(icol)]), ymax);
                let y1 = Melder_clippedLeft(0.0, ymin);
                g.Graphics_setColour(colour);
                g.Graphics_fillRectangle(x1, x2, y1, y2);
                g.Graphics_setGrey(0.0);
                g.Graphics_rectangle(x1, x2, y1, y2);
                x1 += dx;
            }
        }
        if garnish {
            if labelColumnNumber > 0 {
                let mut y = ymin;
                let mut xb = fma(0.5, fma((groupSize - 1) as f64, interbarFraction, groupSize as f64), xoffsetFraction) * bar_width;
                let lineSpacing = g.Graphics_dyMMtoWC(1.5 * g.Graphics_inqFontSize() * 25.4 / 72.0);
                let currentFontSize = g.Graphics_inqFontSize();
                g.Graphics_setTextRotation(angle);
                if angle < 0.0 {
                    y = fma(-0.3, lineSpacing, y);
                    xb = fma(-0.5, bar_width, xb);
                    g.Graphics_setFontSize(currentFontSize - (if currentFontSize > 12.0 { 2.0 } else { 1.0 }));
                    g.Graphics_setTextAlignment(H::Left, V::Top);
                } else if angle > 0.0 {
                    y = fma(-0.3, lineSpacing, y);
                    xb = fma(0.5, bar_width, xb);
                    g.Graphics_setFontSize(currentFontSize - (if currentFontSize > 12.0 { 2.0 } else { 1.0 }));
                    g.Graphics_setTextAlignment(H::Right, V::Top);
                } else {
                    g.Graphics_setTextAlignment(H::Centre, V::Top);
                }
                for irow in 1..=numberOfGroups {
                    let label = Table_getStringValue_a(me, irow, labelColumnNumber);
                    if true {
                        g.Graphics_text(xb, ymin - g.tick[1], label);
                    }
                    xb += dx;
                }
                g.Graphics_setFontSize(currentFontSize);
                g.Graphics_setTextRotation(0.0);
            }
        }
        g.Graphics_unsetInner();
        if garnish {
            if ymin * ymax < 0.0 {
                g.Graphics_markLeft(0.0, true, true, true, None);
            }
            g.Graphics_drawInnerBox();
            g.Graphics_marksLeft(2, true, true, false);
        }
        Ok(())
    })();
    Ok(())
}
pub fn Graphics_getConnectingLine(g: &mut Graphics, text1: &str, fontSize: f64, x1: f64, y1: f64, text2: &str, x2: f64, y2: f64, x3: &mut f64, y3: &mut f64, x4: &mut f64, y4: &mut f64) -> R<bool> {
    let mut drawLine = false;
    let width1 = g.Graphics_textWidth(text1)?;
    let width2 = g.Graphics_textWidth(text2)?;
    let h = g.Graphics_dyMMtoWC(1.5 * fontSize * 25.4 / 72.0) / 1.5;
    let xleft = if x1 < x2 { x1 } else { x2 };
    let xright = if x2 > x1 { x2 } else { x1 };
    let c = NUMgetIntersectionsWithRectangle(x1, y1, x2, y2, xleft - width1 / 2.0, y1 - h / 2.0, xleft + width1 / 2.0, y1 + h / 2.0)?;
    if c.len() == 1 {
        *x3 = c[0].0;
        *y3 = c[0].1;
        let c = NUMgetIntersectionsWithRectangle(x1, y1, x2, y2, xright - width2 / 2.0, y2 - h / 2.0, xright + width2 / 2.0, y2 + h / 2.0)?;
        if c.len() == 1 {
            *x4 = c[0].0;
            *y4 = c[0].1;
            drawLine = true;
        }
    }
    Ok(drawLine)
}
pub fn Table_lineGraph(me: &mut Table, g: &mut Graphics, xcolumn: i64, mut xmin: f64, mut xmax: f64, ycolumn: i64, mut ymin: f64, mut ymax: f64, symbol: &str, symbolFontSize: f64, angle: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        if ycolumn < 1 || ycolumn > me.numberOfColumns || xcolumn < 0 || xcolumn > me.numberOfColumns {
            return Ok(());
        }
        if ymax <= ymin {
            Table_getExtrema(me, ycolumn, &mut ymin, &mut ymax);
        }
        let mut xIsNumeric = true;
        for irow in 1..=me.rows.at.len() as i64 {
            if !Table_isCellNumeric_ErrorFalse(me, irow, xcolumn) {
                xIsNumeric = false;
                break;
            }
        }
        if xmin >= xmax {
            if xIsNumeric {
                Table_getExtrema(me, xcolumn, &mut xmin, &mut xmax);
            } else {
                xmin = 0.0;
                xmax = (me.rows.at.len() as i64 + 1) as f64;
            }
        }
        let currentFontSize = g.Graphics_inqFontSize();
        g.Graphics_setInner();
        g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        let lineSpacing = g.Graphics_dyMMtoWC(1.5 * g.Graphics_inqFontSize() * 25.4 / 72.0);
        let mut x1 = 0.0;
        let mut y1 = 0.0;
        g.Graphics_setFontSize(symbolFontSize);
        let mut clipper = LineSegmentClipper_create(xmin, xmax, ymin, ymax);
        for irow in 1..=me.rows.at.len() as i64 {
            let y2 = Table_getNumericValue_a(me, irow, ycolumn);
            let mut x2 = if xIsNumeric { Table_getNumericValue_a(me, irow, xcolumn) } else { irow as f64 };
            if x2 >= xmin && (x2 <= xmax || x1 < xmax) {
                if true && y2 >= ymin && y2 <= ymax && x2 <= xmax {
                    g.Graphics_text(x2, y2, symbol);
                }
                if irow > 1 {
                    let mut x3 = 0.0;
                    let mut y3 = 0.0;
                    let mut x4 = 0.0;
                    let mut y4 = 0.0;
                    if Graphics_getConnectingLine(g, symbol, symbolFontSize, x1, y1, symbol, x2, y2, &mut x3, &mut y3, &mut x4, &mut y4)? && clipper.clip(&mut x3, &mut y3, &mut x4, &mut y4) {
                        g.Graphics_line(x3, y3, x4, y4);
                    }
                }
            } else {
                x2 = if x2 < xmin { xmin } else { xmax };
            }
            x1 = x2;
            y1 = y2;
        }
        g.Graphics_setFontSize(currentFontSize);
        if garnish && !xIsNumeric && xcolumn > 0 {
            let mut y = ymin;
            let mut dx = 0.0;
            g.Graphics_setTextRotation(angle);
            if angle < 0.0 {
                y = fma(-0.3, lineSpacing, y);
                dx = -0.5;
                g.Graphics_setFontSize(currentFontSize - (if currentFontSize > 12.0 { 2 } else { 1 }) as f64);
                g.Graphics_setTextAlignment(H::Left, V::Top);
            } else if angle > 0.0 {
                y = fma(-0.3, lineSpacing, y);
                dx = 0.5;
                g.Graphics_setFontSize(currentFontSize - (if currentFontSize > 12.0 { 2 } else { 1 }) as f64);
                g.Graphics_setTextAlignment(H::Right, V::Top);
            } else {
                g.Graphics_setTextAlignment(H::Centre, V::Top);
            }
            for irow in 1..=me.rows.at.len() as i64 {
                let x2 = irow as f64;
                if x2 >= xmin && x2 <= xmax {
                    let label = Table_getStringValue_a(me, irow, xcolumn);
                    if true {
                        g.Graphics_text(x2 + dx, ymin - g.tick[1], label);
                    }
                }
            }
            g.Graphics_setFontSize(currentFontSize);
            g.Graphics_setTextRotation(0.0);
        }
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_marksLeft(2, true, true, false);
            if xIsNumeric {
                g.Graphics_marksBottom(2, true, true, false);
            }
        }
        Ok(())
    })();
    Ok(())
}
pub fn Table_lineGraph_old(me: &mut Table, g: &mut Graphics, xcolumn: i64, xmin: f64, xmax: f64, ycolumn: i64, ymin: f64, ymax: f64, symbol: &str, angle: f64, garnish: bool) -> R<()> {
    let fontSize = g.Graphics_inqFontSize();
    Table_lineGraph(me, g, xcolumn, xmin, xmax, ycolumn, ymin, ymax, symbol, fontSize, angle, garnish)?;
    Ok(())
}
pub fn Table_lagPlot(me: &mut Table, g: &mut Graphics, column: i64, lag: i64, mut xmin: f64, mut xmax: f64, symbol: &str, labelSize: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        if column < 1 || column > me.rows.at.len() as i64 {
            return Ok(());
        }
        if xmax <= xmin {
            Table_getExtrema(me, column, &mut xmin, &mut xmax);
        }
        let mut x = vec![0.0; (me.rows.at.len() as i64) as usize];
        for irow in 1..=me.rows.at.len() as i64 {
            x[u(irow)] = Table_getNumericValue_a(me, irow, column);
        }
        g.Graphics_setInner();
        g.Graphics_setWindow(xmin, xmax, xmin, xmax)?;
        Graphics_lagPlot(g, &x, xmin, xmax, lag, labelSize, symbol);
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_marksBottom(2, true, true, false);
            g.Graphics_marksLeft(2, true, true, false);
            if me.columnHeaders[u(column)].label.is_some() {
                g.Graphics_textLeft(true, s(&me.columnHeaders[u(column)].label));
                g.Graphics_textBottom(true, &format!("{}", format!("{} (lag = {})", s(&me.columnHeaders[u(column)].label), lag)));
            }
        }
        Ok(())
    })();
    Ok(())
}
pub fn Table_drawEllipses(me: &mut Table, g: &mut Graphics, xcolumn: i64, ycolumn: i64, factorColumn: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, numberOfSigmas: f64, labelSize: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        let mut thee = alg::TableOfReal_create(me.rows.at.len() as i64, 2)?;
        for irow in 1..=me.rows.at.len() as i64 {
            let label = Table_getStringValue_a(me, irow, factorColumn);
            alg::TableOfReal_setRowLabel(&mut thee, irow, Some(label));
            thee.data[p(irow, 1)] = Table_getNumericValue_a(me, irow, xcolumn);
            thee.data[p(irow, 2)] = Table_getNumericValue_a(me, irow, ycolumn);
        }
        let mut him = alg::TableOfReal_to_SSCPList_byLabel(&thee)?;
        let confidence = false;
        if xmax == xmin || ymax == ymin {
            let [xmin_as, xmax_as, ymin_as, ymax_as] = alg::SSCPList_getEllipsesBoundingBoxCoordinates(&comoSSCPs(&him.items), numberOfSigmas, confidence)?;
            if xmax == xmin {
                xmax = xmax_as;
                xmin = xmin_as;
            }
            if ymax == ymin {
                ymax = ymax_as;
                ymin = ymin_as;
            }
        }
        g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
        g.Graphics_setInner();
        for i in 1..=him.items.len() as i64 {
            let sscpi = como_sscp(&*him.items[u(i)]);
            let scalei = alg::SSCP_getEllipseScalefactor(sscpi, numberOfSigmas, confidence)?;
            if scalei > 0.0 {
                SSCP_drawTwoDimensionalEllipse_inside(sscpi, g, scalei, s(&sscpi.name), labelSize)?;
            }
        }
        g.Graphics_unsetInner();
        if garnish {
            g.Graphics_drawInnerBox();
            g.Graphics_marksBottom(2, true, true, false);
            g.Graphics_marksLeft(2, true, true, false);
            if me.columnHeaders[u(xcolumn)].label.is_some() {
                g.Graphics_textBottom(true, s(&me.columnHeaders[u(xcolumn)].label));
            }
            if me.columnHeaders[u(ycolumn)].label.is_some() {
                g.Graphics_textLeft(true, s(&me.columnHeaders[u(ycolumn)].label));
            }
        }
        Ok(())
    })();
    Ok(())
}
/// Como la de algoritmos, con la fórmula de Praat y sin el mensaje «cannot find matches», que en C++ no sale aquí.
pub fn Table_extractRowsWhere(me: &Table, formula: &str, interpreter: &mut Praat) -> R<Table> {
    (|| -> R<Table> {
        compila(interpreter, me, formula)?;
        let mut thee = alg::Table_createWithoutColumnNames(0, me.numberOfColumns);
        for (a, b) in thee.columnHeaders.iter_mut().zip(&me.columnHeaders) { a.label = b.label.clone(); }
        for irow in 1..=me.rows.at.len() as i64 {
            if celda(interpreter, irow, 1)? != 0.0 { thee.rows.at.push(me.rows.at[u(irow)].clone()); }
        }
        Ok(thee)
    })().context(|| format!("{}: no Table could be extracted.", messageName(me)))
}
pub fn Table_extractRowsWhere_e(me: &Table, formula: &str, interpreter: &mut Praat) -> R<Table> {
    (|| -> R<Table> {
        let result = Table_extractRowsWhere(me, formula, interpreter)?;
        if result.rows.at.is_empty() { return throw("No row matches criterion."); }
        Ok(result)
    })().context(|| format!("{}: no Table could be extracted.", messageName(me)))
}
