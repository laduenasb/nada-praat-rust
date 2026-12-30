// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/NoulliGrid.cpp (Paul Boersma 2018-2020), sin el dibujo.
use crate::comun::*;
use praat_objetos::clases::*;

pub fn NoulliPoint_getWinningCategory(me: &NoulliPoint) -> integer {
    let (mut winningCategory, mut maximumProbability) = (0, 0.0);
    for (i, p) in me.probabilities.iter().enumerate() { if *p > maximumProbability { maximumProbability = *p; winningCategory = i as integer + 1 } }
    winningCategory
}
pub(super) fn comprueba(tierNumber: integer, tiers: usize) -> R<()> {
    require(tierNumber >= 1, || "Tier number should be positive".into())?;
    require(tierNumber <= tiers as integer, || format!("Tier number ({tierNumber}) should not be higher than the number of tiers ({tiers})."))
}
pub fn NoulliGrid_average(me: &NoulliGrid, tierNumber: integer, tmin: f64, tmax: f64) -> R<NoulliPoint> {
    comprueba(tierNumber, me.tiers.at.len()).context(|| format!("{}: average not computed.", messageName(me)))?;
    let mut you = NoulliPoint { numberOfCategories: me.numberOfCategories, probabilities: vec![0.0; me.numberOfCategories as usize], ..Default::default() };
    let mut numberOfSeconds = 0.0;
    for inpoint in &me.tiers.at[tierNumber as usize - 1].points.at {
        if inpoint.xmax > tmin && inpoint.xmin < tmax {
            let duration = inpoint.xmax - inpoint.xmin;
            for (y, p) in you.probabilities.iter_mut().zip(&inpoint.probabilities) { *y = fma(*p, duration, *y) }
            numberOfSeconds += duration;
        }
    }
    for y in &mut you.probabilities { if numberOfSeconds == 0.0 { *y = undefined } else { *y /= numberOfSeconds } }
    Ok(you)
}
pub fn NoulliGrid_getAverageProbabilities(me: &NoulliGrid, tierNumber: integer, tmin: f64, tmax: f64) -> R<VEC> { Ok(NoulliGrid_average(me, tierNumber, tmin, tmax)?.probabilities) }
