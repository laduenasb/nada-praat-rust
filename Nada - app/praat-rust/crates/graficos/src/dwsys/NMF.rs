// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/NMF.cpp. Copyright (C) 2019 David Weenink
use crate::comun::*;

pub fn NMF_paintFeatures(me: &NMF, g: &mut Graphics, mut fromFeature: i64, mut toFeature: i64, mut fromRow: i64, mut toRow: i64, mut minimum: f64, mut maximum: f64, amplitudeScale: i64, scaling: i64, garnish: bool) -> R<()> {
    fixUnspecifiedColumnRange(&mut fromFeature, &mut toFeature, &me.features);
    fixUnspecifiedRowRange(&mut fromRow, &mut toRow, &me.features);
    let mut part = part_MAT(&me.features, fromRow, toRow, fromFeature, toFeature).clone();
    if minimum == 0.0 && maximum == 0.0 {
        minimum = NUMmin_u_MAT(&part);
        maximum = NUMmax_u_MAT(&part);
    }
    if isundef(minimum) || isundef(maximum) {
        return Ok(());
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(fromFeature as f64, toFeature as f64, fromRow as f64, toRow as f64)?;
    g.Graphics_cellArray(&filas(&part_MAT(&me.features, fromRow, toRow, fromFeature, toFeature)), fromFeature as f64, toFeature as f64, fromRow as f64, toRow as f64, minimum, maximum)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
    }
    Ok(())
}
pub fn NMF_paintWeights(me: &NMF, g: &mut Graphics, mut fromWeight: i64, mut toWeight: i64, mut fromRow: i64, mut toRow: i64, mut minimum: f64, mut maximum: f64, amplitudeScale: i64, scaling: i64, garnish: bool) -> R<()> {
    fixUnspecifiedColumnRange(&mut fromWeight, &mut toWeight, &me.weights);
    fixUnspecifiedRowRange(&mut fromRow, &mut toRow, &me.weights);
    let mut part = part_MAT(&me.weights, fromRow, toRow, fromWeight, toWeight).clone();
    if minimum == 0.0 && maximum == 0.0 {
        minimum = NUMmin_u_MAT(&part);
        maximum = NUMmax_u_MAT(&part);
    }
    if isundef(minimum) || isundef(maximum) {
        return Ok(());
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(fromWeight as f64, toWeight as f64, fromRow as f64, toRow as f64)?;
    g.Graphics_cellArray(&filas(&part_MAT(&me.weights, fromRow, toRow, fromWeight, toWeight)), fromWeight as f64, toWeight as f64, fromRow as f64, toRow as f64, minimum, maximum)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
    }
    Ok(())
}
