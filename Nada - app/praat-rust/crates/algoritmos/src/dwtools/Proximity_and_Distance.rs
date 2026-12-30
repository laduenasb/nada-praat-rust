// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Proximity_and_Distance.cpp (David Weenink 1993-2018).
use crate::comun::*;
use crate::dwtools::{Distance::*, Proximity::*, TableOfReal_extensions::*};
use praat_objetos::{clases::{Dissimilarity, Distance}, enums::kMDS_AnalysisScale};

pub fn Dissimilarity_to_Distance(me: &Dissimilarity, scale: kMDS_AnalysisScale) -> R<Distance> {
    (|| {
        let mut thee = Distance_create(me.numberOfRows)?;
        TableOfReal_copyLabels(me, &mut thee, 1, 1)?;
        let constante = if scale == kMDS_AnalysisScale::ORDINAL { Dissimilarity_getAdditiveConstant(me)? } else { 0.0 };
        require(constante.is_finite(), || "The additive constant could not be determined. Something is wrong with your Dissimilarity.".into())?;
        for i in 1..me.data.nrow {
            for j in i + 1..=me.data.ncol {
                let d = f64::mul_add(0.5, me.data[(i, j)] + me.data[(j, i)], constante);
                thee.data[(i, j)] = d;
                thee.data[(j, i)] = d;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: no Distance created.", messageName(me)))
}
pub fn Distance_to_Dissimilarity(me: &Distance) -> R<Dissimilarity> {
    let mut thee = Dissimilarity_create(me.numberOfRows).context(|| "Dissimilarity not created from Distance.".into())?;
    TableOfReal_copyLabels(me, &mut thee, 1, 1)?;
    thee.data = me.data.clone();
    Ok(thee)
}
pub fn DissimilarityList_to_DistanceList(me: &[&Dissimilarity], scale: kMDS_AnalysisScale) -> R<Vec<Distance>> {
    me.iter().map(|d| {
        let mut him = Dissimilarity_to_Distance(d, scale)?;
        him.name = Some(nombre(*d).unwrap_or("untitled").into());
        Ok(him)
    }).collect::<R<_>>().context(|| "DissimilarityList: no DistanceList created.".into())
}
