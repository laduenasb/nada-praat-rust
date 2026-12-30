// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/FormantGrid_extensions.cpp. Copyright (C) 2009-2019 David Weenink, 2015 Paul Boersma
use crate::comun::*;

pub fn FormantGrid_draw(me: &FormantGrid, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, bandwidths: bool, garnish: bool, method: &str) -> R<()> {
    let tiers = if bandwidths { &me.bandwidths.at } else { &me.formants.at };
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    if ymax <= ymin {
        ymin = 0.0;
        ymax = (if bandwidths { 1000.0 } else { 8000.0 });
    }
    for iformant in 1..=tiers.len() as i64 {
        let mut quantity = None;
        let mut garnish2 = false;
        let tier = &tiers[u(iformant)];
        if iformant == me.formants.at.len() as i64 {
            quantity = Some("Frequency (Hz)");
            if garnish {
                garnish2 = true;
            }
        }
        RealTier_draw(tier, g, xmin, xmax, ymin, ymax, garnish2, method, quantity)?;
    }
    Ok(())
}
