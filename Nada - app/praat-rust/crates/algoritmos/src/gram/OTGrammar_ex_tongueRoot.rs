// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTGrammar_ex_tongueRoot.cpp (Paul Boersma 1997-2020).
use super::OTGrammar::*;
use crate::comun::*;
use praat_numeros::NUMrandomGauss;
use praat_objetos::clases::*;
use praat_objetos::enums::{kOTGrammar_createTongueRootGrammar_constraintSet as Conjunto, kOTGrammar_createTongueRootGrammar_ranking as Posiciones};

const vowels: [&str; 6] = ["i", "e", "\\sw", "\\ic", "\\ef", "a"];
fn isatr(v: usize) -> bool { v <= 2 }
fn fliptr(v: usize) -> usize { (v + 3) % 6 }
fn candidato(ncons: usize, v1: usize, v2: usize) -> OTGrammarCandidate {
    let mut marks = vec![0; ncons];
    for v in [v1, v2] { let i = [8, 7, 1, 0, 5, 6][v]; if i < 2 || ncons == 9 { marks[i] += 1 } }   // i e schwa I E a
    if isatr(v1) != isatr(v2) { marks[4] += 1 }
    OTGrammarCandidate { output: Some(format!("{}t{}", vowels[v1], vowels[v2])), numberOfConstraints: ncons as integer, marks, ..Default::default() }
}
pub fn OTGrammar_create_tongueRoot_grammar(small_large: Conjunto, equal_random_infant_Wolof: Posiciones) -> R<OTGrammar> {
    (|| {
        let n = if small_large == Conjunto::FIVE { 5 } else { 9 };
        let mut me = OTGrammar::default();
        me.numberOfConstraints = n as integer;
        let nombres = ["*[rtr / hi]", "*[atr / lo]", "P\\s{ARSE}\n(rtr)", "P\\s{ARSE}\n(atr)", "*G\\s{ESTURE}\n(contour)", "*[rtr / mid]", "*[rtr / lo]", "*[atr / mid]", "*[atr / hi]"];
        for (i, x) in nombres.iter().take(n).enumerate() {
            let ranking = match equal_random_infant_Wolof {
                Posiciones::EQUAL => 100.0,
                Posiciones::RANDOM => NUMrandomGauss(100.0, 10.0),
                Posiciones::INFANT => if i == 2 || i == 3 { 50.0 } else { 100.0 },
                _ => [100.0, 10.0, 50.0, 20.0, 30.0, 0.0, -10.0, 0.0, -10.0][i],
            };
            me.constraints.push(OTGrammarConstraint { name: Some(x.to_string()), ranking, plasticity: 1.0, ..Default::default() });
        }
        if n == 9 { me.fixedRankings = [(1, 6), (6, 7), (2, 8), (8, 9)].iter().map(|(higher, lower)| OTGrammarFixedRanking { higher: *higher, lower: *lower }).collect(); me.numberOfFixedRankings = 4 }
        for v1 in 0..6 { for v2 in 0..6 {
            let mut c = vec![candidato(n, v1, v2), candidato(n, fliptr(v1), v2), candidato(n, v1, fliptr(v2)), candidato(n, fliptr(v1), fliptr(v2))];
            for (v, otro) in [(v1, 1), (v2, 2)] { let marca = if isatr(v) { 3 } else { 2 }; c[otro].marks[marca] += 1; c[3].marks[marca] += 1 }
            me.tableaus.push(OTGrammarTableau { input: Some(format!("{}t{}", vowels[v1], vowels[v2])), numberOfCandidates: 4, candidates: c, ..Default::default() });
        } }
        me.numberOfTableaus = 36;
        OTGrammar_checkIndex(&mut me)?;
        OTGrammar_newDisharmonies(&mut me, 0.0)?;
        Ok(me)
    })().context(|| "Tongue root grammar not created.".into())
}
