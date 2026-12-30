// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/CubeGrid.cpp (Paul Boersma 2018-2024), sin el dibujo.
use crate::comun::*;
use praat_objetos::clases::*;

pub fn CubeGrid_average(me: &CubeGrid, tierNumber: integer, tmin: f64, tmax: f64) -> R<CubePoint> {
    super::NoulliGrid::comprueba(tierNumber, me.tiers.at.len()).context(|| format!("{}: average not computed.", messageName(me)))?;
    let mut you = CubePoint::default();
    let mut numberOfSeconds = 0.0;
    for inpoint in &me.tiers.at[tierNumber as usize - 1].points.at {
        if inpoint.xmax > tmin && inpoint.xmin < tmax {
            let duration = inpoint.xmax - inpoint.xmin;
            you.red = fma(inpoint.red, duration, you.red);
            you.green = fma(inpoint.green, duration, you.green);
            you.blue = fma(inpoint.blue, duration, you.blue);
            numberOfSeconds += duration;
        }
    }
    for c in [&mut you.red, &mut you.green, &mut you.blue] { if numberOfSeconds == 0.0 { *c = undefined } else { *c /= numberOfSeconds } }
    Ok(you)
}
pub fn CubeGrid_getAverages(me: &CubeGrid, tierNumber: integer, tmin: f64, tmax: f64) -> R<VEC> { let p = CubeGrid_average(me, tierNumber, tmin, tmax)?; Ok(vec![p.red, p.green, p.blue]) }
