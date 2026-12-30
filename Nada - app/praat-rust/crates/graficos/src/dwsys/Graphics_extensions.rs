// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Graphics_extensions.cpp. Copyright (C) 2012-2022 David Weenink
use crate::comun::*;

pub fn Graphics_getFontSizeInsideBox(g: &mut Graphics, widthWC: f64, heightWCx: f64, maxNumberOfCharacters_line: f64, maxNumberOfLines: f64) -> f64 {
    let pointsPerMillimetre = 72.0 / (10.0 * 2.54);
    let boxWidth_points = g.Graphics_dxWCtoMM(widthWC) * pointsPerMillimetre;
    let boxHeight_points = g.Graphics_dyWCtoMM(heightWCx) * pointsPerMillimetre;
    min(boxHeight_points / maxNumberOfLines, 2.0 * boxWidth_points / maxNumberOfCharacters_line)
}
pub fn Graphics_boxAndWhiskerPlot(g: &mut Graphics, data: &[f64], x: f64, r: f64, w: f64, mut ymin: f64, mut ymax: f64) -> R<()> {
    let lineType = g.Graphics_inqLineType();
    if (data.len() as i64) < 3 {
        return Ok(());
    }
    let mut sorted = sort_e_VEC(data)?;
    if ymax <= ymin {
        ymin = sorted[u(1)];
        ymax = sorted[u(sorted.len() as i64)];
    }
    if sorted[u(1)] > ymax || sorted[u(sorted.len() as i64)] < ymin {
        return Ok(());
    }
    let mean = NUMmean(&sorted);
    let q25 = NUMquantile(&sorted, 0.25);
    let q50 = NUMquantile(&sorted, 0.5);
    let q75 = NUMquantile(&sorted, 0.75);
    let hspread = fabs(q75 - q25);
    let lowerOuterFence = fma(-3.0, hspread, q25);
    let lowerInnerFence = fma(-1.5, hspread, q25);
    let upperInnerFence = fma(1.5, hspread, q75);
    let upperOuterFence = fma(3.0, hspread, q75);
    let mut i = 1;
    while i <= sorted.len() as i64 && sorted[u(i)] < ymin {
        i += 1;
    }
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    while i <= sorted.len() as i64 && sorted[u(i)] < lowerOuterFence {
        g.Graphics_text(x, sorted[u({ i += 1; i - 1 })], "o");
    }
    while i <= sorted.len() as i64 && sorted[u(i)] < lowerInnerFence {
        g.Graphics_text(x, sorted[u({ i += 1; i - 1 })], "*");
    }
    let lowerWhisker = if sorted[u(i)] < q25 { sorted[u(i)] } else { lowerInnerFence };
    if lowerWhisker > ymax {
        return Ok(());
    }
    let ilow = i;
    i = sorted.len() as i64;
    while i >= ilow && sorted[u(i)] > ymax {
        i -= 1;
    }
    while i >= ilow && sorted[u(i)] > upperOuterFence {
        g.Graphics_text(x, sorted[u({ i -= 1; i + 1 })], "o");
    }
    while i >= ilow && sorted[u(i)] > upperInnerFence {
        g.Graphics_text(x, sorted[u({ i -= 1; i + 1 })], "*");
    }
    let upperWhisker = if sorted[u(i)] > q75 { sorted[u(i)] } else { upperInnerFence };
    if upperWhisker < ymin {
        return Ok(());
    }
    let mut y1 = lowerWhisker;
    if ymax > y1 && ymin < y1 {
        g.Graphics_line(x - r, y1, x + r, y1);
    }
    y1 = q25;
    if ymax > y1 && ymin < y1 {
        g.Graphics_line(x - w, y1, x + w, y1);
    }
    y1 = q50;
    if ymax > y1 && ymin < y1 {
        g.Graphics_line(x - w, y1, x + w, y1);
    }
    y1 = q75;
    if ymax > y1 && ymin < y1 {
        g.Graphics_line(x - w, y1, x + w, y1);
    }
    y1 = upperWhisker;
    if ymax > y1 && ymin < y1 {
        g.Graphics_line(x - r, y1, x + r, y1);
    }
    y1 = mean;
    if ymax > y1 && ymin < y1 {
        g.Graphics_setLineType((1) as i32);
        g.Graphics_line(x - w, y1, x + w, y1);
        g.Graphics_setLineType((lineType) as i32);
    }
    y1 = lowerWhisker;
    let mut y2 = q25;
    if ymax > y1 && ymin < y2 {
        y1 = if y1 > ymin { y1 } else { ymin };
        y2 = if y2 < ymax { y2 } else { ymax };
        g.Graphics_line(x, y1, x, y2);
    }
    y1 = q25;
    y2 = q75;
    if ymax > y1 && ymin < y2 {
        y1 = if y1 > ymin { y1 } else { ymin };
        y2 = if y2 < ymax { y2 } else { ymax };
        g.Graphics_line(x - w, y1, x - w, y2);
        g.Graphics_line(x + w, y1, x + w, y2);
    }
    y1 = q75;
    y2 = upperWhisker;
    if ymax > y1 && ymin < y2 {
        y1 = if y1 > ymin { y1 } else { ymin };
        y2 = if y2 < ymax { y2 } else { ymax };
        g.Graphics_line(x, y1, x, y2);
    }
    Ok(())
}
pub fn Graphics_quantileQuantilePlot(g: &mut Graphics, mut numberOfQuantiles: i64, x: &[f64], y: &[f64], mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, labelSize: f64, plotLabel: &str) -> R<()> {
    let fontSize = g.Graphics_inqFontSize();
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_setFontSize(labelSize);
    let mut xsorted = sort_e_VEC(x)?;
    let mut ysorted = sort_e_VEC(y)?;
    let numberOfData = min(x.len() as i64, y.len() as i64);
    numberOfQuantiles = min(numberOfData, numberOfQuantiles);
    let un = pow(0.5, 1.0 / numberOfQuantiles as f64);
    let u1 = 1.0 - un;
    if xmin == xmax {
        xmin = NUMquantile(&xsorted, u1);
        xmax = NUMquantile(&xsorted, un);
    }
    if ymin == ymax {
        ymin = NUMquantile(&ysorted, u1);
        ymax = NUMquantile(&ysorted, un);
    }
    for i in 1..=numberOfQuantiles {
        let ui = if i == 1 { u1 } else { (if i == numberOfQuantiles { un } else { (i as f64 - 0.3175) / (numberOfQuantiles as f64 + 0.365) }) };
        let qx = NUMquantile(&xsorted, ui);
        let qy = NUMquantile(&ysorted, ui);
        if qx < xmin || qx > xmax || qy < ymin || qy > ymax {
            continue;
        }
        g.Graphics_text(qx, qy, plotLabel);
    }
    g.Graphics_setLineType((1) as i32);
    g.Graphics_line(xmin, ymin, xmax, ymax);
    g.Graphics_setLineType((0) as i32);
    g.Graphics_setFontSize(fontSize);
    Ok(())
}
pub fn Graphics_lagPlot(g: &mut Graphics, data: &[f64], xmin: f64, xmax: f64, lag: i64, labelSize: f64, plotLabel: &str) {
    if lag < 0 || lag >= data.len() as i64 {
        return;
    }
    let fontSize = g.Graphics_inqFontSize();
    g.Graphics_setFontSize(labelSize);
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    for i in 1..=data.len() as i64 - lag {
        let x = data[u(i + lag)];
        let y = data[u(i)];
        if x >= xmin && x <= xmax && y >= xmin && y <= xmax {
            g.Graphics_text(x, y, plotLabel);
        }
    }
    g.Graphics_setLineType((0) as i32);
    g.Graphics_setFontSize(fontSize);
}
pub fn getGridLayout(numberOfItems: i64, mut out_numberOfRows: Option<&mut i64>, mut out_numberOfColumns: Option<&mut i64>) {
    let mut numberOfColumns = sqrt(numberOfItems as f64) as i64;
    let mut numberOfRows = (1.0 + Melder_roundDown(((numberOfItems - 1) / numberOfColumns) as f64)) as i64;
    if numberOfColumns > numberOfRows {
        std::mem::swap(&mut numberOfRows, &mut numberOfColumns);
    }
    if let Some(out_numberOfRows) = out_numberOfRows.as_deref_mut() {
        *out_numberOfRows = numberOfRows;
    }
    if let Some(out_numberOfColumns) = out_numberOfColumns.as_deref_mut() {
        *out_numberOfColumns = numberOfColumns;
    }
}
