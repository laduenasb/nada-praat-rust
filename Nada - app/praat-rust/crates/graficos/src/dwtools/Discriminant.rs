// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Discriminant.cpp. Copyright (C) 1993-2019,2026 David Weenink
use crate::comun::*;

pub fn Discriminant_drawTerritorialMap(me: &Discriminant, g: &mut Graphics, discriminantDirections: bool, d1: i64, d2: i64, xmin: f64, xmax: f64, ymin: f64, ymax: f64, fontSize: f64, poolCovarianceMatrices: bool, garnish: bool) {
    me;
    g;
    discriminantDirections;
    d1;
    d2;
    xmin;
    xmax;
    ymin;
    ymax;
    fontSize;
    poolCovarianceMatrices;
    garnish;
}
pub fn Discriminant_drawConcentrationEllipses(me: &Discriminant, g: &mut Graphics, scale: f64, confidence: bool, label: Option<&str>, discriminantDirections: bool, mut d1: i64, mut d2: i64, xmin: f64, xmax: f64, ymin: f64, ymax: f64, fontSize: f64, garnish: bool) -> R<()> {
    let numberOfFunctions = alg::Discriminant_getNumberOfFunctions(me);
    if !discriminantDirections {
        SSCPList_drawConcentrationEllipses(&comoSSCPs(&me.groups.as_ref().unwrap().items), g, scale, confidence, label, d1, d2, xmin, xmax, ymin, ymax, fontSize, garnish)?;
        return Ok(());
    }
    if !(numberOfFunctions > 1) { return throw("Nothing drawn because there is only one dimension in the discriminant space."); }
    if d1 == 0 && d2 == 0 {
        d1 = 1;
        d2 = min(numberOfFunctions, d1 + 1);
    } else if d1 < 0 || d2 > numberOfFunctions {
        return Ok(());
    }
    let mut thee = alg::SSCPList_toTwoDimensions(&comoSSCPs(&me.groups.as_ref().unwrap().items), me.eigen.as_ref().unwrap().eigenvectors.row(d1 as usize), me.eigen.as_ref().unwrap().eigenvectors.row(d2 as usize));
    SSCPList_drawConcentrationEllipses(&comoSSCPs(&thee.items), g, scale, confidence, label, 1, 2, xmin, xmax, ymin, ymax, fontSize, false)?;
    if garnish {
        let mut llabel = String::new();
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        llabel = Melder_sprint(40, &&format!("function {}", d2));
        g.Graphics_textLeft(true, &format!("{}", llabel));
        g.Graphics_marksBottom(2, true, true, false);
        llabel = Melder_sprint(40, &&format!("function {}", d1));
        g.Graphics_textBottom(true, &format!("{}", llabel));
    }
    Ok(())
}
