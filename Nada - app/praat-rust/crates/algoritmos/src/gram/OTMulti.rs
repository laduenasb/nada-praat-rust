// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTMulti.cpp. Copyright (C) 2005-2025 Paul Boersma
use crate::comun::*;
use super::OTGrammar::{compara_marcas, con_probabilidades, dibuja_rankings, modifica_marcas, peso, solo_procesados, txt, Aprendizaje, Decrece, Distributions_create, PairDistribution_peekPair};
use crate::tabla::*;
use praat_melder::progreso::Monitor;
use praat_numeros::{NUMrandomGauss, NUMrandomUniform, exp};
use praat_objetos::clases::{Distributions, OTGrammarConstraint, OTMulti, PairDistribution, Strings, Table};
use praat_objetos::enums::{kOTGrammar_decisionStrategy as Estrategia, kOTGrammar_rerankingStrategy as Regla};
pub use praat_objetos::manual::OTMulti_sort;

pub fn OTMulti_checkIndex(me: &mut OTMulti) -> R<()> {
    if !me.index.is_empty() { return Ok(()) }
    me.index = (1..=me.numberOfConstraints).collect();
    OTMulti_sort(me)
}
pub fn OTMulti_getConstraintIndexFromName(me: &OTMulti, name: &str) -> integer {
    me.constraints.iter().position(|c| txt(&c.name) == name).map_or(0, |i| i as i64 + 1)
}
pub fn OTMulti_newDisharmonies(me: &mut OTMulti, evaluationNoise: f64) -> R<()> {
    for c in &mut me.constraints { c.disharmony = c.ranking + NUMrandomGauss(0.0, evaluationNoise) }
    OTMulti_sort(me)
}
pub fn OTMulti_compareCandidates(me: &OTMulti, icand1: integer, icand2: integer) -> i32 {
    compara_marcas(me.decisionStrategy, me.numberOfConstraints, &me.index, |i| {
        let c = &me.constraints[i as usize - 1];
        (c.disharmony, c.tiedToTheRight)
    }, &me.candidates[icand1 as usize - 1].marks, &me.candidates[icand2 as usize - 1].marks)
}
pub fn OTMulti_candidateMatches(me: &OTMulti, icand: integer, form1: &str, form2: &str) -> bool {
    let s = txt(&me.candidates[icand as usize - 1].string);
    s.contains(form1) && s.contains(form2)
}
fn _OTMulti_fillInHarmonies(me: &mut OTMulti, matches: &[usize]) {
    for &i in matches {
        let cand = &mut me.candidates[i];
        let mut disharmony = 0.0;
        for (c, m) in me.constraints.iter().zip(&cand.marks) {
            if let Some(p) = peso(me.decisionStrategy, c.disharmony) {
                disharmony = fma(p, *m as f64, disharmony);
            }
        }
        cand.harmony = -disharmony;
    }
}
fn _OTMulti_fillInProbabilities(me: &mut OTMulti, matches: &[usize]) -> R<()> {
    let mut maximum = -1e308;
    for &i in matches {
        let h = me.candidates[i].harmony;
        if h > maximum { maximum = h; }
    }
    let mut sum = 0.0;
    for &i in matches {
        let c = &mut me.candidates[i];
        c.probability = exp(c.harmony - maximum);
        require((0.0..=1.0).contains(&c.probability), || "Invalid probability.".into())?;
        sum += c.probability;
    }
    require(sum > 0.0, || "Sum of probabilities should be positive.".into())?;
    for &i in matches { me.candidates[i].probability /= sum; }
    Ok(())
}
pub fn OTMulti_getWinner(me: &mut OTMulti, form1: &str, form2: &str) -> R<integer> {
    (|| {
        let matches: Vec<_> = (0..me.candidates.len()).filter(|i| OTMulti_candidateMatches(me, *i as i64 + 1, form1, form2)).collect();
        let mut best = 0;
        if con_probabilidades(me.decisionStrategy) {
            _OTMulti_fillInHarmonies(me, &matches);
            _OTMulti_fillInProbabilities(me, &matches)?;
            let cutoff = NUMrandomUniform(0.0, 1.0);
            let mut sum = Largo::from(0.0);
            for i in matches {
                sum += Largo::from(me.candidates[i].probability);
                if sum > cutoff { best = i as i64 + 1; break }
            }
        } else {
            let mut count = 0;
            for i in matches {
                let candidate = i as i64 + 1;
                let comparison = if best == 0 { -1 } else { OTMulti_compareCandidates(me, candidate, best) };
                if comparison == -1 { best = candidate; count = 1; }
                else if comparison == 0 {
                    count += 1;
                    if NUMrandomUniform(0.0, count as f64) < 1.0 { best = candidate; }
                }
            }
        }
        require(best != 0, || format!("The forms {form1} and {form2} do not match any candidate."))?;
        Ok(best)
    })().context(|| format!("{}: winner not determined.", messageName(me)))
}
fn OTMulti_modifyRankings(me: &mut OTMulti, iwinner: integer, iloser: integer, a: Aprendizaje) -> R<()> {
    if iwinner == iloser { return Ok(()) }
    let mut c: Vec<_> = me.constraints.iter().map(|c| OTGrammarConstraint { ranking: c.ranking, plasticity: c.plasticity, tiedToTheRight: c.tiedToTheRight, ..Default::default() }).collect();
    let (gana, pierde) = (&me.candidates[iwinner as usize - 1], &me.candidates[iloser as usize - 1]);
    let ot = me.decisionStrategy == Estrategia::OPTIMALITY_THEORY;
    let busca = |c: &[OTGrammarConstraint]| {
        for i in &me.index {
            let i = *i as usize - 1;
            require(!c[i].tiedToTheRight, || "Demotion-only learning cannot handle tied constraints.".into())?;
            require(!ot || pierde.marks[i] >= gana.marks[i], || "Demotion-only learning step: Loser wins! Should never happen.".into())?;
            if pierde.marks[i] > gana.marks[i] { return Ok(Some(i)) }
        }
        require(!ot, || format!("(OTGrammar_step:) Loser equals correct candidate: loser \"{}\", winner \"{}\".", txt(&pierde.string), txt(&gana.string)))?;
        Ok(None)
    };
    // Praat fija warnIfStalled a false en OTMulti_modifyRankings, también para EDCD.
    let r = modifica_marcas(me.decisionStrategy, me.leak, &mut c, &me.index, &gana.marks, &pierde.marks, a.updateRule, a.plasticity, a.relativePlasticityNoise, false, &mut false, true, &busca);
    for (x, c) in me.constraints.iter_mut().zip(&c) { x.ranking = c.ranking }
    r.map(|_| ())
}
/// De `a` solo se usan la regla y las plasticidades.
fn aprende_uno(me: &mut OTMulti, form1: &str, form2: &str, direction: integer, a: Aprendizaje) -> R<()> {
    let iloser = OTMulti_getWinner(me, form1, form2)?;
    for (bit, form) in [(1, form1), (2, form2)] {
        if direction & bit != 0 { let iwinner = OTMulti_getWinner(me, form, "")?; OTMulti_modifyRankings(me, iwinner, iloser, a)? }
    }
    Ok(())
}
fn OTMulti_createHistory(me: &OTMulti, storeHistoryEvery: integer, numberOfData: integer) -> R<Table> {
    let numberOfRows = 1 + numberOfData / storeHistoryEvery;
    require(numberOfRows > 0, || format!(
        "Table: the requested row number (1) exceeds my number of rows (0).\nTable: numeric value not set.\n{}: history not created.",
        messageName(me),
    ))?;
    let mut thee = Table_createWithoutColumnNames(numberOfRows, 3 + me.numberOfConstraints);
    for (i, x) in ["Datum", "Form1", "Form2"].into_iter().chain(me.constraints.iter().map(|c| txt(&c.name))).enumerate() { Table_renameColumn_e(&mut thee, i as integer + 1, x) }
    fila_historia(me, &mut thee, 1, 0, "(initial)", "(initial)");
    Ok(thee)
}
fn fila_historia(me: &OTMulti, thee: &mut Table, irow: integer, idatum: integer, form1: &str, form2: &str) {
    Table_setNumericValue(thee, irow, 1, idatum as f64);
    Table_setStringValue(thee, irow, 2, form1);
    Table_setStringValue(thee, irow, 3, form2);
    for (i, c) in me.constraints.iter().enumerate() { Table_setNumericValue(thee, irow, i as integer + 4, c.ranking) }
}
/// Si se interrumpe el monitor, Praat entrega la historia hasta el último aprendizaje.
fn aprende_pares(me: &mut OTMulti, thee: &PairDistribution, direction: integer, mut a: Aprendizaje, d: Decrece, storeHistoryEvery: integer, history_out: &mut Option<Table>) -> R<()> {
    let (mut idatum, numberOfData) = (0, d.numberOfPlasticities * d.replicationsPerPlasticity);
    let r = (|| {
        let _monitor = Monitor::nuevo("Learning from partial pairs...")?;
        let mut history = (storeHistoryEvery != 0)
            .then(|| OTMulti_createHistory(me, storeHistoryEvery, numberOfData)).transpose()?;
        for _ in 0..d.numberOfPlasticities {
            for _ in 0..d.replicationsPerPlasticity {
                let (form1, form2) = PairDistribution_peekPair(thee)?;
                idatum += 1;
                if Monitor::activo() {
                    if !me.constraints.is_empty() {
                        dibuja_rankings(idatum, numberOfData, 1.0, me.constraints.iter().map(|c| c.ranking), |rankings| {
                            let mut suma = Largo::from(0.0);
                            for &ranking in rankings { suma += Largo::from(ranking) }
                            let n = rankings.len() as f64;
                            let media = suma.f64() / n;
                            ((media - 50.0, media + 50.0), n)
                        });
                    }
                    let fraccion = idatum as f64 / numberOfData as f64;
                    let mensaje = format!("Processing partial pair {idatum} out of {numberOfData}:\n      {form1}     {form2}");
                    if let Err(error) = Monitor::avisa(fraccion, &mensaje) {
                        *history_out = history;
                        return Err(error);
                    }
                }
                OTMulti_newDisharmonies(me, a.evaluationNoise)?;
                let r = aprende_uno(me, form1, form2, direction, a);
                if let Some(h) = &mut history { if idatum % storeHistoryEvery == 0 { fila_historia(me, h, 1 + idatum / storeHistoryEvery, idatum, form1, form2) } }
                r?;
            }
            a.plasticity *= d.plasticityDecrement;
        }
        *history_out = history;
        Ok(())
    })();
    solo_procesados(r, idatum, d, || format!("{} & {}: learning from partial pairs not completed.", messageName(me), messageName(thee)))
}
/// `direction`: 1 hacia delante, 2 hacia atrás, 3 las dos.
pub fn OTMulti_learnOne(me: &mut OTMulti, form1: &str, form2: &str, updateRule: Regla, direction: integer, plasticity: f64, relativePlasticityNoise: f64) -> R<()> {
    aprende_uno(me, form1, form2, direction, Aprendizaje { evaluationNoise: 0.0, updateRule, plasticity, relativePlasticityNoise, honourLocalRankings: false, numberOfChews: 1, warnIfStalled: false })
}
#[allow(clippy::too_many_arguments)]
pub fn OTMulti_PairDistribution_learn(me: &mut OTMulti, thee: &PairDistribution, evaluationNoise: f64, updateRule: Regla, direction: integer, initialPlasticity: f64, replicationsPerPlasticity: integer, plasticityDecrement: f64, numberOfPlasticities: integer, relativePlasticityNoise: f64, storeHistoryEvery: integer, history_out: &mut Option<Table>) -> R<()> {
    aprende_pares(me, thee, direction, Aprendizaje { evaluationNoise, updateRule, plasticity: initialPlasticity, relativePlasticityNoise, honourLocalRankings: false, numberOfChews: 1, warnIfStalled: false },
        Decrece { replicationsPerPlasticity, plasticityDecrement, numberOfPlasticities }, storeHistoryEvery, history_out)
}
pub fn OTMulti_reset(me: &mut OTMulti, ranking: f64) -> R<()> {
    for c in &mut me.constraints { c.disharmony = ranking; c.ranking = ranking; }
    OTMulti_sort(me)
}
fn check(me: &OTMulti, n: integer) -> R<()> {
    require(n >= 1, || format!("The constraint number should be positive, not {n}."))?;
    require(n <= me.numberOfConstraints, || format!("Constraint {n} does not exist (there are only {} constraints).", me.numberOfConstraints))
}
pub fn OTMulti_setRanking(me: &mut OTMulti, constraint: integer, ranking: f64, disharmony: f64) -> R<()> {
    (|| {
        check(me, constraint)?;
        let c = &mut me.constraints[constraint as usize - 1];
        c.ranking = ranking;
        c.disharmony = disharmony;
        OTMulti_sort(me)
    })().context(|| format!("{}: ranking not set.", messageName(me)))
}
pub fn OTMulti_setConstraintPlasticity(me: &mut OTMulti, constraint: integer, plasticity: f64) -> R<()> {
    check(me, constraint).context(|| format!("{}: constraint plasticity not set.", messageName(me)))?;
    me.constraints[constraint as usize - 1].plasticity = plasticity;
    Ok(())
}
pub fn OTMulti_removeConstraint(me: &mut OTMulti, constraintName: &str) -> R<()> {
    (|| {
        require(me.numberOfConstraints > 1, || format!("{}: cannot remove last constraint.", messageName(me)))?;
        let n = OTMulti_getConstraintIndexFromName(me, constraintName);
        require(n != 0, || format!("No constraint \"{constraintName}\"."))?;
        me.constraints.remove(n as usize - 1);
        me.numberOfConstraints -= 1;
        for c in &mut me.candidates {
            c.marks.remove(n as usize - 1);
            c.numberOfConstraints -= 1;
        }
        me.index = (1..=me.numberOfConstraints).collect();
        OTMulti_sort(me)
    })().context(|| format!("{}: constraint not removed.", messageName(me)))
}
pub fn OTMulti_generateOptimalForm(me: &mut OTMulti, form1: &str, form2: &str, evaluationNoise: f64) -> R<String> {
    (|| {
        OTMulti_newDisharmonies(me, evaluationNoise)?;
        let winner = OTMulti_getWinner(me, form1, form2)?;
        Ok(txt(&me.candidates[winner as usize - 1].string).to_owned())
    })().context(|| format!("{}: optimal form not generated.", messageName(me)))
}
pub fn OTMulti_Strings_generateOptimalForms(me: &mut OTMulti, thee: &Strings, evaluationNoise: f64) -> R<Strings> {
    let strings = thee.strings.iter().map(|s| OTMulti_generateOptimalForm(me, txt(s), "", evaluationNoise).map(Some))
        .collect::<R<_>>().context(|| format!("{} & {}: optimal forms not generated.", messageName(me), messageName(thee)))?;
    Ok(Strings { numberOfStrings: thee.numberOfStrings, strings, ..Default::default() })
}
pub fn OTMulti_generateOptimalForms(me: &mut OTMulti, form1: &str, form2: &str, numberOfTrials: integer, evaluationNoise: f64) -> R<Strings> {
    let strings = (0..numberOfTrials).map(|_| OTMulti_generateOptimalForm(me, form1, form2, evaluationNoise).map(Some))
        .collect::<R<_>>().context(|| format!("{}: optimal forms not generated.", messageName(me)))?;
    Ok(Strings { numberOfStrings: numberOfTrials, strings, ..Default::default() })
}
pub fn OTMulti_to_Distribution(me: &mut OTMulti, form1: &str, form2: &str, numberOfTrials: integer, evaluationNoise: f64) -> R<Distributions> {
    (|| {
        let matches: Vec<_> = (1..=me.numberOfCandidates).filter(|&i| OTMulti_candidateMatches(me, i, form1, form2)).collect();
        let mut thee = Distributions_create(matches.len() as i64, 1)?;
        let mut index = vec![0; me.candidates.len()];
        for (row, i) in matches.into_iter().enumerate() {
            thee.rowLabels[row] = me.candidates[i as usize - 1].string.clone();
            index[i as usize - 1] = row + 1;
        }
        for _ in 0..numberOfTrials {
            OTMulti_newDisharmonies(me, evaluationNoise)?;
            let winner = OTMulti_getWinner(me, form1, form2)?;
            thee.data[(index[winner as usize - 1], 1)] += 1.0;
        }
        Ok(thee)
    })().context(|| format!("{}: distribution not computed.", messageName(me)))
}
