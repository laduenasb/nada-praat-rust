// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Distance.cpp (David Weenink 1993-2018).
use crate::comun::*;
use crate::dwtools::{Proximity::Proximity_create, TableOfReal_extensions::*};
use praat_numeros::*;
use praat_objetos::clases::{Configuration, Distance};

pub fn Distance_create(numberOfPoints: integer) -> R<Distance> { Ok(Distance { base: Proximity_create(numberOfPoints).context(|| "Distance not created.".into())? }) }
pub fn Configuration_to_Distance(me: &Configuration) -> R<Distance> {
    (|| {
        let mut thee = Distance_create(me.numberOfRows)?;
        TableOfReal_copyLabels(me, &mut thee, 1, -1)?;
        let metric = me.metric as f64;
        for i in 1..thee.data.nrow {
            for j in i + 1..=thee.data.ncol {
                let mut dist: VEC = me.data.row(i).iter().zip(me.data.row(j)).map(|(a, b)| (a - b).abs()).collect();
                let dmax = NUMmax_e(&dist)?;
                let mut d = 0.0;
                if dmax > 0.0 {
                    for x in &mut dist { *x /= dmax }
                    d = dmax * pow(NUMinner(&me.w, &power_VEC(&dist, metric)?), 1.0 / metric);
                }
                thee.data[(i, j)] = d;
                thee.data[(j, i)] = d;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: no Distance created.", messageName(me)))
}
