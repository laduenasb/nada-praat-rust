// SPDX-License-Identifier: GPL-3.0-or-later
//! FFNet/FFNet.cpp. Copyright (C) 1997-2020 David Weenink, 2015-2023,2026 Paul Boersma
use crate::comun::*;

pub fn FFNet_drawTopology(me: &FFNet, g: &mut Graphics) -> R<()> {
    let mut maxNumOfUnits = me.numberOfInputs;
    let dxIsFixed = true;
    for layer in 1..=me.numberOfLayers {
        if me.numberOfUnitsInLayer[u(layer)] > maxNumOfUnits {
            maxNumOfUnits = me.numberOfUnitsInLayer[u(layer)];
        }
    }
    let dx = 1.0 / maxNumOfUnits as f64;
    let dy = 1.0 / (me.numberOfLayers + 1) as f64;
    let radius = dx / 10.0;
    g.Graphics_setInner();
    g.Graphics_setWindow(0.0, 1.0, 0.0, 1.0)?;
    for layer in 0..=me.numberOfLayers {
        let numberOfUnitsInLayer = (if layer == 0 { me.numberOfInputs } else { me.numberOfUnitsInLayer[u(layer)] });
        let y2WC = fma(layer as f64, dy, dy / 2.0);
        let mut dx2 = dx;
        let mut x2WC = 0.0;
        let mut x2 = (maxNumOfUnits - numberOfUnitsInLayer + 1) as f64 * dx2 / 2.0;
        if !dxIsFixed {
            dx2 = 1.0 / numberOfUnitsInLayer as f64;
            x2 = dx2 / 2.0;
        }
        if layer == 0 {
            g.Graphics_setTextAlignment(H::Centre, V::Top);
            x2WC = x2;
            for input in 1..=me.numberOfInputs {
                g.Graphics_arrow(x2WC, y2WC - radius - dy / 4.0, x2WC, y2WC - radius);
                x2WC += dx2;
            }
        }
        g.Graphics_setColour(Melder_RED);
        x2WC = x2;
        for unit in 1..=numberOfUnitsInLayer {
            g.Graphics_circle(x2WC, y2WC, radius);
            if layer > 0 {
                g.Graphics_fillCircle(x2WC, y2WC, radius);
            }
            x2WC += dx2;
        }
        g.Graphics_setColour(Melder_BLACK);
        if layer > 0 {
            let numberOfUnitsInLayer_m1 = (if layer == 1 { me.numberOfInputs } else { me.numberOfUnitsInLayer[u(layer - 1)] });
            let mut dx1 = dx;
            let mut x1 = (maxNumOfUnits - numberOfUnitsInLayer_m1 + 1) as f64 * dx1 / 2.0;
            let y1WC = y2WC - dy;
            if !dxIsFixed {
                dx1 = 1.0 / numberOfUnitsInLayer_m1 as f64;
                x1 = dx1 / 2.0;
            }
            x2WC = x2;
            for unit in 1..=numberOfUnitsInLayer {
                let mut x1WC = x1;
                for k in 1..=numberOfUnitsInLayer_m1 {
                    let xd = x2WC - x1WC;
                    let cosa = xd / hypot(xd, dy);
                    let sina = dy / hypot(xd, dy);
                    g.Graphics_line(fma(radius, cosa, x1WC), fma(radius, sina, y1WC), fma(-radius, cosa, x2WC), fma(-radius, sina, y2WC));
                    x1WC += dx1;
                }
                x2WC += dx2;
            }
        }
        if layer == me.numberOfLayers {
            x2WC = x2;
            g.Graphics_setTextAlignment(H::Centre, V::Bottom);
            for output in 1..=me.numberOfOutputs {
                g.Graphics_arrow(x2WC, y2WC + radius, x2WC, y2WC + radius + dy / 4.0);
                if me.outputCategories.is_some() {
                    Categories_drawItem(me.outputCategories.as_ref().unwrap(), g, output, x2WC, y2WC + radius + dy / 4.0);
                }
                x2WC += dx2;
            }
        }
    }
    g.Graphics_unsetInner();
    Ok(())
}
pub fn FFNet_drawActivation(me: &FFNet, g: &mut Graphics) -> R<()> {
    let mut node = 1;
    let mut maxNumOfUnits = me.numberOfInputs;
    let dxIsFixed = true;
    let colour = g.Graphics_inqColour();
    let dy = 1.0 / (me.numberOfLayers + 1) as f64;
    g.Graphics_setInner();
    g.Graphics_setWindow(0.0, 1.0, 0.0, 1.0)?;
    for ilayer in 1..=me.numberOfLayers {
        if me.numberOfUnitsInLayer[u(ilayer)] > maxNumOfUnits {
            maxNumOfUnits = me.numberOfUnitsInLayer[u(ilayer)];
        }
    }
    let dx = 1.0 / maxNumOfUnits as f64;
    let r1 = dx / 2.0;
    let mut ilayer = 0;
    while ilayer <= me.numberOfLayers {
        let numberOfUnitsInLayer = (if ilayer == 0 { me.numberOfInputs } else { me.numberOfUnitsInLayer[u(ilayer)] });
        let y2WC = fma(ilayer as f64, dy, dy / 2.0);
        let mut dx2 = dx;
        let mut x2WC = 0.0;
        let mut x2 = (maxNumOfUnits - numberOfUnitsInLayer + 1) as f64 * dx2 / 2.0;
        if !dxIsFixed {
            dx2 = 1.0 / numberOfUnitsInLayer as f64;
            x2 = dx2 / 2.0;
        }
        x2WC = x2;
        let mut iunit = 1;
        while iunit <= numberOfUnitsInLayer {
            let activity = me.activity[u(node)];
            let radius = r1 * (if fabs(activity) < 0.05 { 0.05 } else { fabs(activity) });
            g.Graphics_circle(x2WC, y2WC, radius);
            if activity < 0.0 {
                g.Graphics_fillCircle(x2WC, y2WC, radius);
            }
            x2WC += dx2;
            iunit += 1; node += 1;
        }
        ilayer += 1; node += 1;
    }
    g.Graphics_setColour(colour);
    g.Graphics_unsetInner();
    Ok(())
}
pub fn FFNet_drawWeightsToLayer(me: &FFNet, g: &mut Graphics, layer: i64, scaling: i64, garnish: bool) -> R<()> {
    if !(layer > 0 && layer <= me.numberOfLayers) { return throw(format!("Layer number should be between 1 and {}.", me.numberOfLayers)); }
    let mut weights = alg::FFNet_weightsToMatrix(me, layer, false)?;
    alg::Matrix_scale(&mut weights, scaling)?;
    Matrix_drawAsSquares(&weights, g, 0.0, 0.0, 0.0, 0.0, false)?;
    if garnish {
        let mut x1WC = 0.0;
        let mut x2WC = 0.0;
        let mut y1WC = 0.0;
        let mut y2WC = 0.0;
        [x1WC, x2WC, y1WC, y2WC] = g.Graphics_inqWindow();
        g.Graphics_textBottom(false, &format!("{}", format!("Units in layer {} ->", layer)));
        if layer == 1 {
            g.Graphics_textLeft(false, "Input units ->");
        } else {
            g.Graphics_textLeft(false, &format!("{}", format!("Units in layer {} ->", layer - 1)));
        }
        g.Graphics_setTextAlignment(H::Right, V::Half);
        g.Graphics_setInner();
        g.Graphics_text(0.5, weights.ny as f64, "bias");
        g.Graphics_unsetInner();
    }
    Ok(())
}
pub fn FFNet_drawWeights(me: &FFNet, g: &mut Graphics, layer: i64, garnish: bool) -> R<()> {
    let mut thee = alg::FFNet_extractWeights(me, layer)?;
    TableOfReal_drawAsSquares(&thee, g, 1, thee.numberOfRows, 1, thee.numberOfColumns, garnish)?;
    Ok(())
}
/// `minimizer`: en Praat es un campo de FFNet; aquí la clase de objetos no lo guarda y se recibe.
pub fn FFNet_drawCostHistory(me: &FFNet, minimizer: Option<&alg::Minimizer>, g: &mut Graphics, iFrom: i64, iTo: i64, costMin: f64, costMax: f64, garnish: bool) -> R<()> {
    if let Some(m) = minimizer {
        Minimizer_drawHistory(m, g, iFrom, iTo, costMin, costMax, 0 != 0)?;
    }
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textLeft(true, if me.costFunctionType as i64 == FFNet_COST_MSE { "Minimum squared error" } else { "Minimum cross entropy" });
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textBottom(true, "Number of epochs");
        g.Graphics_marksBottom(2, true, true, false);
    }
    Ok(())
}
