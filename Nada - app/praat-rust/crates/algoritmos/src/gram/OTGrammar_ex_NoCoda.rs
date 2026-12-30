// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTGrammar_ex_NoCoda.cpp. Copyright (C) 1997-2005,2007,2009,2011,2012,2015-2020 Paul Boersma
use super::OTGrammar::{OTGrammar_checkIndex, OTGrammar_newDisharmonies};
use crate::comun::*;
use praat_objetos::clases::*;

pub(super) fn grammar(constraints: &[(&str, f64)], tableaus: &[(&str, &[(&str, &[i64])])]) -> R<OTGrammar> {
    let mut me = OTGrammar::default();
    me.numberOfConstraints = constraints.len() as i64;
    for &(name, ranking) in constraints {
        me.constraints.push(OTGrammarConstraint { name: Some(name.into()), ranking, plasticity: 1.0, ..Default::default() });
    }
    me.numberOfTableaus = tableaus.len() as i64;
    for &(input, rows) in tableaus {
        let mut tableau = OTGrammarTableau { input: Some(input.into()), numberOfCandidates: rows.len() as i64, ..Default::default() };
        for &(output, marks) in rows {
            tableau.candidates.push(OTGrammarCandidate { output: Some(output.into()), numberOfConstraints: me.numberOfConstraints, marks: marks.to_vec(), ..Default::default() });
        }
        me.tableaus.push(tableau);
    }
    OTGrammar_checkIndex(&mut me)?;
    OTGrammar_newDisharmonies(&mut me, 0.0)?;
    Ok(me)
}

pub fn OTGrammar_create_NoCoda_grammar() -> R<OTGrammar> {
    grammar(&[(r"N\s{O}C\s{ODA}", 100.0), (r"P\s{ARSE}", 90.0)],
            &[("pat", &[("pa", &[0,1]), ("pat", &[1,0])]), ("pa", &[("pa", &[0,0])])])
        .context(|| "NoCoda grammar not created.".into())
}
