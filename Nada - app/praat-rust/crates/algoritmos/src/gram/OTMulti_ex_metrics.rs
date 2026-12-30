// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTMulti_ex_metrics.cpp (Paul Boersma 2014-2020).
use super::{OTGrammar_ex_metrics::*, OTMulti::*};
use crate::comun::*;
use praat_objetos::clases::*;
use praat_objetos::enums::kOTGrammar_createMetricsGrammar_initialRanking as Inicial;

#[allow(clippy::too_many_arguments)]
pub fn OTMulti_create_metrics(equal_footForm_wsp: Inicial, trochaicityConstraint: integer, includeFootBimoraic: bool, includeFootBisyllabic: bool, includePeripheral: bool, nonfinalityConstraint: integer, overtFormsHaveSecondaryStress: bool, includeClashAndLapse: bool, includeCodas: bool) -> R<OTMulti> {
    (|| {
        let mut me = OTMulti::default();
        me.constraints = (0..22).map(|i| OTConstraint { name: Some(constraintNames[i].into()), ranking: posicion_inicial(i, equal_footForm_wsp), plasticity: 1.0, ..Default::default() }).collect();
        me.numberOfConstraints = 22;
        for pesos in pesos_de_los_tableros(includeCodas) {
            let entrada = subyacente(&pesos, includeCodas);
            candidatos(&pesos, overtFormsHaveSecondaryStress, |pies, abierta| {
                let string = format!("{entrada} {pies} {abierta}");
                me.candidates.push(OTCandidate { marks: computeViolationMarks(&string), string: Some(string), numberOfConstraints: 22, ..Default::default() });
            });
        }
        me.numberOfCandidates = me.candidates.len() as integer;
        OTMulti_checkIndex(&mut me)?;
        OTMulti_newDisharmonies(&mut me, 0.0)?;
        for x in sobran(trochaicityConstraint, includeFootBimoraic, includeFootBisyllabic, includePeripheral, nonfinalityConstraint, includeClashAndLapse, includeCodas) { OTMulti_removeConstraint(&mut me, x)? }
        if includeCodas { for c in &mut me.candidates { c.string = c.string.as_deref().map(replaceOutput) } }
        Ok(me)
    })().context(|| "Metrics grammar not created.".into())
}
