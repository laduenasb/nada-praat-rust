// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/MDSVec.cpp (David Weenink 1993-2018).
use crate::comun::*;
use praat_numeros::*;
use praat_objetos::clases::{Dissimilarity, MDSVec};

pub fn MDSVec_create(numberOfPoints: integer) -> MDSVec {
    let n = numberOfPoints * (numberOfPoints - 1) / 2;
    MDSVec { numberOfPoints, numberOfProximities: n, proximity: vec![0.0; n as usize], rowIndex: vec![0; n as usize], columnIndex: vec![0; n as usize], ..Default::default() }
}
/// Las disimilitudes nulas no cuentan, pero al ordenar quedan delante con índices 0, como en Praat; quien use el resultado da un error.
pub fn Dissimilarity_to_MDSVec(me: &Dissimilarity) -> MDSVec {
    let mut thee = MDSVec_create(me.numberOfRows);
    let mut n = 0;
    for i in 1..me.data.nrow {
        for j in i + 1..=me.data.ncol {
            let f = 0.5 * (me.data[(i, j)] + me.data[(j, i)]);
            if f > 0.0 {
                thee.proximity[n] = f;
                thee.rowIndex[n] = i as integer;
                thee.columnIndex[n] = j as integer;
                n += 1;
            }
        }
    }
    thee.numberOfProximities = n as integer;
    VECsort3_inplace(&mut thee.proximity, &mut thee.rowIndex, &mut thee.columnIndex, false);
    thee
}
pub fn DissimilarityList_to_MDSVecList(me: &[&Dissimilarity]) -> Vec<MDSVec> {
    me.iter().map(|d| { let mut v = Dissimilarity_to_MDSVec(d); v.name = nombre(*d).map(String::from); v }).collect()
}
