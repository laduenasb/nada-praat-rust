// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Configuration.cpp. Copyright (C) 1993-2021 David Weenink
use crate::comun::*;

pub fn Configuration_draw(me: &Configuration, g: &mut Graphics, horizontalDimension: i64, verticalDimension: i64, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, mut labelSize: i64, useRowLabels: bool, label: &str, garnish: bool) -> R<()> {
    if !(horizontalDimension > 0) { return throw(format!("The horizontal dimension should be positive, not {}.", horizontalDimension)); }
    if !(horizontalDimension <= me.numberOfColumns) { return throw(format!("The horizontal dimension should not exceed the number of dimensions ({}), but is in fact {}.", me.numberOfColumns, horizontalDimension)); }
    if !(verticalDimension > 0) { return throw(format!("The vertical dimension should be positive, not {}.", verticalDimension)); }
    if !(verticalDimension <= me.numberOfColumns) { return throw(format!("The vertical dimension should not exceed the number of dimensions ({}), but is in fact {}.", me.numberOfColumns, verticalDimension)); }
    if !(horizontalDimension != verticalDimension) { return throw(format!("The horizontal dimension and the vertical dimension should be different, but are in fact {} and {}.", horizontalDimension, verticalDimension)); }
    let fontSize = g.Graphics_inqFontSize();
    let mut noLabel = 0;
    if labelSize == 0 {
        labelSize = fontSize as i64;
    }
    let mut x = vec![0.0; (me.numberOfRows) as usize];
    let mut y = vec![0.0; (me.numberOfRows) as usize];
    for irow in 1..=me.numberOfRows {
        x[u(irow)] = me.data[p(irow, horizontalDimension)] * me.w[u(horizontalDimension)];
        y[u(irow)] = me.data[p(irow, verticalDimension)] * me.w[u(verticalDimension)];
    }
    if xmax <= xmin {
        xmin = NUMmin_u(&x);
        xmax = NUMmax_u(&x);
    }
    if xmax <= xmin {
        xmax += 1.0;
        xmin -= 1.0;
    }
    if ymax <= ymin {
        ymin = NUMmin_u(&y);
        ymax = NUMmax_u(&y);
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
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_setFontSize(labelSize as f64);
    for irow in 1..=me.numberOfRows {
        if x[u(irow)] >= xmin && x[u(irow)] <= xmax && y[u(irow)] >= ymin && y[u(irow)] <= ymax {
            let plotLabel = (if useRowLabels { s(&me.rowLabels[u(irow)]) } else { label });
            if Melder_findInk(plotLabel).is_some() {
                g.Graphics_text(x[u(irow)], y[u(irow)], plotLabel);
            } else {
                noLabel += 1;
            }
        }
    }
    g.Graphics_setFontSize(fontSize);
    g.Graphics_setTextAlignment(H::Left, V::Bottom);
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        if me.numberOfColumns > 1 {
            g.Graphics_marksLeft(2, true, true, false);
            if me.columnLabels[u(horizontalDimension)].is_some() {
                g.Graphics_textBottom(true, s(&me.columnLabels[u(horizontalDimension)]));
            }
            if me.columnLabels[u(verticalDimension)].is_some() {
                g.Graphics_textLeft(true, s(&me.columnLabels[u(verticalDimension)]));
            }
        }
    }
    if noLabel > 0 {
        Melder_warning(&format!("Configuration: Draw: {noLabel} out of {} labels are not visible, because they are empty or they contain only spaces and/or other non-printable characters.", me.numberOfRows));
    }
    Ok(())
}
pub fn Configuration_drawConcentrationEllipses(me: &Configuration, g: &mut Graphics, scale: f64, confidence: bool, label: Option<&str>, d1: i64, d2: i64, xmin: f64, xmax: f64, ymin: f64, ymax: f64, fontSize: f64, garnish: bool) -> R<()> {
    let mut sscps = alg::TableOfReal_to_SSCPList_byLabel(me)?;
    SSCPList_drawConcentrationEllipses(&comoSSCPs(&sscps.items), g, scale, confidence, label, d1, d2, xmin, xmax, ymin, ymax, fontSize, garnish)?;
    Ok(())
}
