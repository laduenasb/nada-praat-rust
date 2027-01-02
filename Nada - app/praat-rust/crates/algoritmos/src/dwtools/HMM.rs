// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/HMM.cpp (David Weenink 2010-2022). HMMBaumWelch no es una clase de archivo; HMM_createFullContinuousModel está vacía en Praat.
use crate::comun::*;
use crate::dwsys::{Index::*, Permutation::kStrings_sorting};
use crate::dwtools::{ClassificationTable::distribucion, GaussianMixture::*};
use crate::stat::*;
use crate::tabla::*;
use praat_numeros::*;
use praat_objetos::clases::{HMMObservation, HMMObservationList, HMMObservationSequence, HMMState, HMMStateList, HMMStateSequence, HMMViterbi, Strings, StringsIndex, TableOfReal, HMM};
use praat_objetos::enums::{kGaussianMixtureStorage, kHMMstorage};

fn estados(me: &HMM) -> Vec<Option<String>> { me.states.iter().flat_map(|l| &l.items).map(|x| x.as_any().downcast_ref::<HMMState>().expect("HMMState").label.clone()).collect() }
fn simbolos(me: &HMM) -> Vec<Option<String>> { me.observationSymbols.iter().flat_map(|l| &l.items).map(|x| x.as_any().downcast_ref::<HMMObservation>().expect("HMMObservation").label.clone()).collect() }
fn observacion(me: &mut HMM, i: integer) -> &mut HMMObservation { me.observationSymbols.as_mut().unwrap().items[i as usize - 1].as_any_mut().downcast_mut().expect("HMMObservation") }
fn strings(v: Vec<Option<String>>) -> Strings { Strings { numberOfStrings: v.len() as integer, strings: v, ..Default::default() } }

pub struct HMMBaumWelch { pub capacity: integer, pub numberOfTimes: usize, pub totalNumberOfSequences: integer, pub lnProb: f64, pub minProb: f64, pub alpha: MAT, pub beta: MAT, pub scale: VEC, pub xi: Vec<MAT>, pub aij_num_p0: VEC, pub aij_num: MAT, pub aij_denom_p0: VEC, pub aij_denom: MAT, pub bik_num: MAT, pub bik_denom: MAT, pub gamma: MAT }

fn HMM_HMM_getCrossEntropy_asym(me: &HMM, thee: &mut HMM, observationLength: integer) -> R<f64> {
    let os = HMM_to_HMMObservationSequence(thee, 0, observationLength)?;
    let ce = HMM_HMMObservationSequence_getCrossEntropy(me, &os)?;
    if isundef(ce) { return Ok(ce) }
    let ce2 = HMM_HMMObservationSequence_getCrossEntropy(thee, &os)?;
    Ok(if isundef(ce2) { ce2 } else { ce - ce2 })
}
pub fn HMMObservation_create(label: &str, numberOfComponents: integer, dimension: integer, storage: kHMMstorage) -> HMMObservation {
    let gm = GaussianMixture_create(numberOfComponents, dimension, if storage == kHMMstorage::DIAGONALS { kGaussianMixtureStorage::DIAGONALS } else { kGaussianMixtureStorage::COMPLETE });
    HMMObservation { label: Some(label.into()), gm: Some(Box::new(gm)), ..Default::default() }
}
/// Longitud de la racha del final y posición de la más larga de las terminadas, como en el original (desde 1; 0 si no hay).
pub fn StringsIndex_getLongestSequence(me: &StringsIndex, index: integer) -> (integer, integer) { racha(me.classIndex.iter().map(|x| *x == index)) }
pub fn Strings_getLongestSequence(me: &Strings, string: &str) -> (integer, integer) { racha(me.strings.iter().map(|x| x.as_deref().unwrap_or("") == string)) }
fn racha(v: impl Iterator<Item = bool>) -> (integer, integer) {
    let (mut length, mut longest, mut lpos, mut pos) = (0, 0, 0, 0);
    for (i, si) in v.enumerate() {
        if si { if length == 0 { lpos = i as integer + 1 } length += 1 }
        else if length > 0 { if length > longest { longest = length; pos = lpos } length = 0 }
    }
    (length, pos)
}
pub fn HMMState_create(label: &str) -> HMMState { HMMState { label: Some(label.into()), ..Default::default() } }
pub fn HMMState_setLabel(me: &mut HMMState, label: &str) { me.label = Some(label.into()) }
pub fn HMMBaumWelch_create(nstates: integer, nsymbols: integer, capacity: integer) -> HMMBaumWelch {
    let (n, k, c) = (nstates as usize, nsymbols as usize, capacity as usize);
    HMMBaumWelch { capacity, numberOfTimes: c, totalNumberOfSequences: 0, lnProb: 0.0, minProb: 0.0, alpha: MAT::zero(n, c), beta: MAT::zero(n, c), scale: vec![0.0; c], xi: vec![MAT::zero(n, n); c], aij_num_p0: vec![0.0; n + 1], aij_num: MAT::zero(n, n + 1), aij_denom_p0: vec![0.0; n + 1], aij_denom: MAT::zero(n, n + 1), bik_num: MAT::zero(n, k), bik_denom: MAT::zero(n, k), gamma: MAT::zero(n, c) }
}
pub fn HMMBaumWelch_getGamma(me: &mut HMMBaumWelch) {
    for it in 1..=me.numberOfTimes {
        let c: Vec<f64> = (1..=me.gamma.nrow).map(|i| me.alpha[(i, it)] * me.beta[(i, it)]).collect();
        let s = NUMsum(&c);
        for (i, x) in c.iter().enumerate() { me.gamma[(i + 1, it)] = x / s }
    }
}
pub fn HMMViterbi_create(nstates: integer, ntimes: integer) -> HMMViterbi {
    let mut me = HMMViterbi::default();
    me.numberOfTimes = ntimes;
    me.numberOfStates = nstates;
    me.viterbi = MAT::zero(nstates as usize, ntimes as usize);
    me.bp = praat_melder::tensor::Mat { nrow: nstates as usize, ncol: ntimes as usize, cells: vec![0; (nstates * ntimes) as usize] };
    me.path = vec![0; ntimes as usize];
    me
}
pub fn HMMObservationSequence_create(numberOfItems: integer, dataLength: integer) -> HMMObservationSequence { HMMObservationSequence { base: Table_createWithoutColumnNames(numberOfItems, dataLength + 1) } }
pub fn HMMObservationSequence_getNumberOfObservations(me: &HMMObservationSequence) -> integer { me.rows.at.len() as integer }
pub fn HMMObservationSequence_removeObservation(me: &mut HMMObservationSequence, index: integer) { me.rows.at.remove(index as usize - 1); }
fn etiquetas(me: &HMMObservationSequence) -> Vec<Option<String>> { me.rows.at.iter().map(|f| Some(f.cells[0].string.clone().unwrap_or_default())).collect() }
pub fn HMMObservationSequence_to_Strings(me: &HMMObservationSequence) -> Strings { strings(etiquetas(me)) }
pub fn Strings_to_HMMObservationSequence(me: &Strings) -> HMMObservationSequence {
    let mut thee = HMMObservationSequence_create(me.numberOfStrings, 0);
    for (i, s) in me.strings.iter().enumerate() { Table_setStringValue(&mut thee, i as integer + 1, 1, s.as_deref().unwrap_or("")) }
    thee
}
pub fn HMMObservationSequence_to_StringsIndex(me: &HMMObservationSequence) -> R<StringsIndex> { Strings_to_StringsIndex(&HMMObservationSequence_to_Strings(me), kStrings_sorting::NUMBER_AWARE).context(|| format!("{}: no StringsIndex created.", messageName(me))) }
pub fn HMMObservationSequenceBag_getLongestSequence(me: &[&HMMObservationSequence]) -> integer { me.iter().map(|x| x.rows.at.len() as integer).max().unwrap_or(0) }
pub fn HMMStateSequence_create(_numberOfItems: integer) -> HMMStateSequence { HMMStateSequence::default() }
pub fn HMMStateSequence_to_Strings(me: &HMMStateSequence) -> Strings { strings(me.strings.clone()) }
fn HMM_init(me: &mut HMM, numberOfStates: integer, numberOfObservationSymbols: integer, leftToRight: bool) {
    me.numberOfStates = numberOfStates;
    me.numberOfObservationSymbols = numberOfObservationSymbols;
    me.componentStorage = kHMMstorage::DIAGONALS;
    me.leftToRight = leftToRight as i32;
    me.states = Some(Box::new(HMMStateList::default()));
    me.observationSymbols = Some(Box::new(HMMObservationList::default()));
    me.initialStateProbs = vec![0.0; numberOfStates as usize];
    me.transitionProbs = MAT::zero(numberOfStates as usize, numberOfStates as usize + 1);
    me.emissionProbs = MAT::zero(numberOfStates as usize, numberOfObservationSymbols as usize);
    HMM_setDefaultInitialStateProbs(me);
    HMM_setDefaultTransitionProbs(me);
    HMM_setDefaultEmissionProbs(me);
}
pub fn HMM_create(leftToRight: bool, numberOfStates: integer, numberOfObservationSymbols: integer) -> HMM {
    let mut me = HMM::default();
    HMM_init(&mut me, numberOfStates, numberOfObservationSymbols, leftToRight);
    HMM_setDefaultStates(&mut me);
    HMM_setDefaultObservations(&mut me);
    me
}
fn pon(me: &mut HMM, estados: &[String], observaciones: Vec<HMMObservation>) {
    for s in estados { me.states.as_mut().unwrap().items.push(Box::new(HMMState_create(s))) }
    for o in observaciones { me.observationSymbols.as_mut().unwrap().items.push(Box::new(o)) }
}
pub fn HMM_setDefaultStates(me: &mut HMM) { let v: Vec<String> = (1..=me.numberOfStates).map(|i| format!("S{i}")).collect(); pon(me, &v, vec![]) }
pub fn HMM_createContinuousModel(leftToRight: bool, numberOfStates: integer, numberOfObservationSymbols: integer, numberOfMixtureComponentsPerSymbol: integer, componentDimension: integer, componentStorage: kHMMstorage) -> HMM {
    let mut me = HMM::default();
    HMM_init(&mut me, numberOfStates, numberOfObservationSymbols, leftToRight);
    me.numberOfMixtureComponents = numberOfMixtureComponentsPerSymbol;
    me.componentDimension = componentDimension;
    me.componentStorage = componentStorage;
    HMM_setDefaultStates(&mut me);
    let v = (1..=numberOfObservationSymbols).map(|j| HMMObservation_create(&format!("s{j}"), numberOfMixtureComponentsPerSymbol, componentDimension, componentStorage)).collect();
    pon(&mut me, &[], v);
    me
}
pub fn HMM_createSimple(leftToRight: bool, states_string: &str, symbols_string: &str) -> R<HMM> {
    (|| {
        let (mut states, mut symbols) = (splitByWhitespace_STRVEC(states_string), splitByWhitespace_STRVEC(symbols_string));
        let mut me = HMM::default();
        require(!states.is_empty() || !symbols.is_empty(), || "The states and symbols should not both be empty.".into())?;
        if symbols.is_empty() { symbols = states.clone(); me.notHidden = 1 }
        if states.is_empty() { states = symbols.clone(); me.notHidden = 1 }
        HMM_init(&mut me, states.len() as integer, symbols.len() as integer, leftToRight);
        pon(&mut me, &states, symbols.iter().map(|s| HMMObservation_create(s, 0, 0, kHMMstorage::DIAGONALS)).collect());
        Ok(me)
    })().context(|| "Simple HMM not created.".into())
}
pub fn HMM_setDefaultObservations(me: &mut HMM) {
    let def = if me.notHidden != 0 { "S" } else { "s" };
    let v = (1..=me.numberOfObservationSymbols).map(|i| HMMObservation_create(&format!("{def}{i}"), 0, 0, kHMMstorage::DIAGONALS)).collect();
    pon(me, &[], v)
}
pub fn HMM_setDefaultTransitionProbs(me: &mut HMM) {
    let n = me.numberOfStates as usize;
    if me.leftToRight != 0 {
        for i in 1..=n { for j in i..=n { me.transitionProbs[(i, j)] = 1.0 / ((n - i) as f64 + 1.0) } }
        me.transitionProbs[(n, n)] = 0.5;
        me.transitionProbs[(n, n + 1)] = 0.5;
    } else { for i in 1..=n { for j in 1..=n { me.transitionProbs[(i, j)] = 1.0 / n as f64 } me.transitionProbs[(i, n + 1)] = 0.0 } }
}
pub fn HMM_setDefaultInitialStateProbs(me: &mut HMM) { let p = 1.0 / me.numberOfStates as f64; me.initialStateProbs.fill(p) }
pub fn HMM_setDefaultEmissionProbs(me: &mut HMM) {
    if me.notHidden != 0 { me.emissionProbs.cells.fill(0.0); for i in 1..=me.emissionProbs.nrow.min(me.emissionProbs.ncol) { me.emissionProbs[(i, i)] = 1.0 } }
    else { let p = 1.0 / me.numberOfObservationSymbols as f64; me.emissionProbs.cells.fill(p) }
}
pub fn HMM_setDefaultMixingProbabilities(me: &mut HMM) {
    let mp = 1.0 / me.numberOfMixtureComponents as f64;
    for i in 1..=me.numberOfObservationSymbols { observacion(me, i).gm.as_mut().unwrap().mixingProbabilities.fill(mp) }
}
fn normalizeProbabilities_VEC(p: &[f64], nwanted: integer) -> R<VEC> {
    require(p.len() as integer == nwanted, || format!("You supplied {} numbers, whereas we need {nwanted} numbers.", p.len()))?;
    require(p.iter().all(|x| *x >= 0.0), || "Relative probabilities have to be non-negative.".into())?;
    let sum = NUMsum(p);
    require(sum > 0.0, || "All probabilities cannot be zero.".into())?;
    Ok(p.iter().map(|x| x / sum).collect())
}
fn estadoValido(me: &HMM, i: integer) -> R<()> { let n = estados(me).len(); require(i as usize <= n, || format!("State number should not exceed {n}.")) }
pub fn HMM_setStartProbabilities(me: &mut HMM, relativeProbabilities: &[f64]) -> R<()> {
    me.initialStateProbs = normalizeProbabilities_VEC(relativeProbabilities, me.numberOfStates).context(|| format!("{}: no start probabilities set.", messageName(me)))?;
    Ok(())
}
pub fn HMM_setTransitionProbabilities(me: &mut HMM, state_number: integer, relativeProbabilities: &[f64]) -> R<()> {
    let p = (|| { estadoValido(me, state_number)?; normalizeProbabilities_VEC(relativeProbabilities, me.numberOfStates) })().context(|| format!("{}: no transition probabilities set.", messageName(me)))?;
    me.transitionProbs.row_mut(state_number as usize)[..p.len()].copy_from_slice(&p);
    Ok(())
}
pub fn HMM_setEmissionProbabilities(me: &mut HMM, state_number: integer, relativeProbabilities: &[f64]) -> R<()> {
    let p = (|| {
        estadoValido(me, state_number)?;
        require(me.notHidden == 0, || "The emission probabilities of this model are fixed.".into())?;
        normalizeProbabilities_VEC(relativeProbabilities, me.numberOfObservationSymbols)
    })().context(|| format!("{}: no emission probabilities set.", messageName(me)))?;
    me.emissionProbs.row_mut(state_number as usize).copy_from_slice(&p);
    Ok(())
}
pub fn HMM_addObservation_move(me: &mut HMM, thee: HMMObservation) -> R<()> { require((simbolos(me).len() as integer) < me.numberOfObservationSymbols, || "Observation list is full.".into())?; pon(me, &[], vec![thee]); Ok(()) }
pub fn HMM_addState_move(me: &mut HMM, thee: HMMState) -> R<()> { require((estados(me).len() as integer) < me.numberOfStates, || "States list is full.".into())?; me.states.as_mut().unwrap().items.push(Box::new(thee)); Ok(()) }
pub fn HMM_extractTransitionProbabilities(me: &HMM) -> R<TableOfReal> {
    let n = me.numberOfStates as usize;
    let mut thee = TableOfReal_create(me.numberOfStates + 1, me.numberOfStates + 1).context(|| format!("{}: no transition probabilities extracted.", messageName(me)))?;
    thee.data.row_mut(1)[..n].copy_from_slice(&me.initialStateProbs);
    for (i, s) in estados(me).into_iter().enumerate() {
        thee.rowLabels[i + 1] = s.clone();
        thee.columnLabels[i] = s;
        thee.data.row_mut(i + 2).copy_from_slice(me.transitionProbs.row(i + 1));
    }
    thee.rowLabels[0] = Some("START".into());
    thee.columnLabels[n] = Some("END".into());
    Ok(thee)
}
pub fn HMM_extractEmissionProbabilities(me: &HMM) -> R<TableOfReal> {
    let mut thee = TableOfReal_create(me.numberOfStates, me.numberOfObservationSymbols).context(|| format!("{}: no emission probabilities extracted.", messageName(me)))?;
    thee.columnLabels = simbolos(me);
    thee.rowLabels = estados(me);
    thee.data = me.emissionProbs.clone();
    Ok(thee)
}
pub fn HMM_getExpectedValueOfDurationInState(me: &HMM, istate: integer) -> f64 { if istate < 1 || istate > me.numberOfStates { undefined } else { let i = istate as usize; 1.0 / (1.0 - me.transitionProbs[(i, i)]) } }
pub fn HMM_getProbabilityOfStayingInState(me: &HMM, istate: integer, numberOfTimeUnits: integer) -> f64 {
    if istate < 1 || istate > me.numberOfStates { return undefined }
    let p = me.transitionProbs[(istate as usize, istate as usize)];
    pow(p, numberOfTimeUnits as f64 - 1.0) * (1.0 - p)
}
pub fn HMM_HMM_getCrossEntropy(me: &mut HMM, thee: &mut HMM, observationLength: integer, symmetric: bool) -> R<f64> {
    let ce1 = HMM_HMM_getCrossEntropy_asym(me, thee, observationLength)?;
    if !symmetric || isundef(ce1) { return Ok(ce1) }
    let ce2 = HMM_HMM_getCrossEntropy_asym(thee, me, observationLength)?;
    Ok(if isundef(ce2) { ce2 } else { (ce1 + ce2) / 2.0 })
}
pub fn HMM_HMM_HMMObservationSequence_getCrossEntropy(me: &HMM, thee: &HMM, him: &HMMObservationSequence) -> R<f64> {
    let ce1 = HMM_HMMObservationSequence_getCrossEntropy(me, him)?;
    if isundef(ce1) { return Ok(ce1) }
    let ce2 = HMM_HMMObservationSequence_getCrossEntropy(thee, him)?;
    Ok(if isundef(ce2) { ce2 } else { (ce1 + ce2) / 2.0 })
}
pub fn HMM_unExpandPCA(me: &mut HMM) { if me.componentDimension > 0 { for i in 1..=me.numberOfObservationSymbols { GaussianMixture_unExpandPCA(observacion(me, i).gm.as_mut().unwrap()) } } }
pub fn HMM_to_HMMObservationSequence(me: &mut HMM, startState: integer, numberOfItems: integer) -> R<HMMObservationSequence> {
    let s = messageName(me);
    let r = (|| {
        let nd = me.componentDimension.max(0);
        let mut thee = HMMObservationSequence_create(numberOfItems, me.componentDimension);
        let mut istate = if startState == 0 { NUMgetIndexFromProbability(&me.initialStateProbs, NUMrandomUniform(0.0, 1.0)) } else { startState };
        require(istate <= me.numberOfStates, || "The start state should not exceed the number of states.".into())?;   // Praat lee fuera de la matriz
        let (mut obs, mut buf) = (vec![0.0; nd as usize], vec![0.0; nd as usize]);
        for i in 1..=numberOfItems {
            let isymbol = NUMgetIndexFromProbability(me.emissionProbs.row(istate as usize), NUMrandomUniform(0.0, 1.0));
            let o = observacion(me, isymbol);
            if nd > 0 {
                GaussianMixture_generateOneVector_inline(o.gm.as_mut().unwrap(), &mut obs, &mut buf)?;
                for (j, x) in obs.iter().enumerate() { Table_setNumericValue(&mut thee, i, j as integer + 2, *x) }
            }
            Table_setStringValue(&mut thee, i, 1, o.label.as_deref().unwrap_or(""));
            let n = me.numberOfStates as usize;
            istate = NUMgetIndexFromProbability(&me.transitionProbs.row(istate as usize)[..n], NUMrandomUniform(0.0, 1.0));
            if istate == me.numberOfStates + 1 { thee.rows.at.truncate(i as usize); break }
        }
        Ok(thee)
    })().context(|| format!("{s}:no HMMObservationSequence created."));
    HMM_unExpandPCA(me);
    r
}
pub fn HMM_forward(me: &HMM, obs: &[integer]) -> HMMBaumWelch {
    let mut thee = HMMBaumWelch_create(me.numberOfStates, me.numberOfObservationSymbols, obs.len() as integer);
    HMM_HMMBaumWelch_forward(me, &mut thee, obs);
    thee
}
fn HMM_to_HMMViterbi(me: &HMM, obs: &[integer]) -> HMMViterbi {
    let mut thee = HMMViterbi_create(me.numberOfStates, obs.len() as integer);
    HMM_HMMViterbi_decode(me, &mut thee, obs);
    thee
}
pub fn HMMBaumWelch_reInit(me: &mut HMMBaumWelch) {
    me.totalNumberOfSequences = 0;
    me.lnProb = 0.0;
    for v in [&mut me.aij_num_p0, &mut me.aij_num.cells, &mut me.aij_denom_p0, &mut me.aij_denom.cells, &mut me.bik_num.cells, &mut me.bik_denom.cells] { v.fill(0.0) }
}
fn HMM_HMMObservationSequenceBag_getStateSequences(me: &HMM, thee: &[&HMMObservationSequence]) -> R<Vec<integer>> {
    let e = estados(me);
    let mut v = vec![];
    for (k, s) in thee.iter().enumerate() {
        for (i, l) in etiquetas(s).into_iter().enumerate() {
            let n = e.iter().position(|x| x.as_deref().unwrap_or("") == l.as_deref().unwrap_or(""));
            require(n.is_some(), || format!("The {}th observation of sequence {} labeled{} is not a valid state.", i + 1, k + 1, l.unwrap_or_default()))?;
            v.push(n.unwrap() as integer + 1);
        }
        v.push(0);
    }
    Ok(v)
}
fn HMM_HMMObservationSequenceBag_learn_notHidden(me: &mut HMM, thee: &[&HMMObservationSequence]) -> R<()> {
    let v = HMM_HMMObservationSequenceBag_getStateSequences(me, thee)?;
    if v.len() < 2 { return Ok(()) }
    me.transitionProbs.cells.fill(0.0);
    let (mut inum, mut de) = (2, v[0]);
    while inum < v.len() {
        let a = v[inum - 1];
        inum += 1;
        if a != 0 { me.transitionProbs[(de as usize, a as usize)] += 1.0; de = a }
        else { if inum == v.len() { break } de = v[inum - 1]; inum += 1 }
    }
    let n = me.numberOfStates as usize;
    for i in 1..=n { VECnormalize_inplace(&mut me.transitionProbs.row_mut(i)[..n], 1.0, 1.0) }
    Ok(())
}
/// Devuelve las líneas que Praat escribe en la ventana Info si se pide.
/// Un símbolo desconocido en medio de una secuencia hace que Praat se detenga; aquí es un error.
pub fn HMM_HMMObservationSequenceBag_learn(me: &mut HMM, thee: &[&HMMObservationSequence], delta_lnp: f64, minProb: f64) -> R<Vec<String>> {
    let s = messageName(me);
    (|| {
        if me.notHidden != 0 { return HMM_HMMObservationSequenceBag_learn_notHidden(me, thee).map(|_| vec![]) }
        let capacity = HMMObservationSequenceBag_getLongestSequence(thee);
        let mut bw = HMMBaumWelch_create(me.numberOfStates, me.numberOfObservationSymbols, capacity);
        bw.minProb = minProb;
        let (mut info, mut iter) = (vec![], 0);
        loop {
            let lnp = bw.lnProb;
            HMMBaumWelch_reInit(&mut bw);
            for os in thee {
                let obs = HMM_HMMObservationSequence_to_StringsIndex(me, os)?.base.classIndex;
                let nobs = obs.len();
                let mut istart = 0;
                loop {
                    while istart < nobs && obs[istart] == 0 { istart += 1 }
                    if istart >= nobs { break }
                    let mut iend = istart + 1;
                    while iend < nobs && obs[iend] != 0 { iend += 1 }
                    require(iend == nobs, || "Unknown symbols in the middle of an observation sequence.".into())?;
                    let o = &obs[istart..iend];
                    bw.numberOfTimes = o.len();
                    bw.totalNumberOfSequences += 1;
                    HMM_HMMBaumWelch_forward(me, &mut bw, o);
                    HMM_HMMBaumWelch_backward(me, &mut bw, o);
                    HMMBaumWelch_getGamma(&mut bw);
                    HMM_HMMBaumWelch_getXi(me, &mut bw, o);
                    HMM_HMMBaumWelch_addEstimate(me, &mut bw, o);
                    istart = iend;
                }
            }
            iter += 1;
            HMM_HMMBaumWelch_reestimate(me, &bw);
            info.push(format!("Iteration: {iter} ln(prob): {}", d(bw.lnProb)));
            let x = fabs(delta_lnp * bw.lnProb);
            if !(fabs(lnp - bw.lnProb) > if x < NUMeps { NUMeps } else { x }) { break }
        }
        info.push("******** Learning summary *********".into());
        info.push(format!("  Processed {} sequence{}", thee.len(), if thee.len() > 1 { "s," } else { "," }));
        info.push(format!("  consisting of {} observation sequence{}", bw.totalNumberOfSequences, if bw.totalNumberOfSequences > 1 { "s." } else { "." }));
        info.push(format!("  Longest observation sequence had {capacity} items."));
        Ok(info)
    })().context(|| format!("{s} & HMMObservationSequenceBag: not learned."))
}
pub fn HMM_HMMBaumWelch_getXi(me: &HMM, thee: &mut HMMBaumWelch, obs: &[integer]) {
    let n = me.numberOfStates as usize;
    for it in 1..thee.numberOfTimes {
        let mut sum = Largo::from(0.0);
        for i in 1..=n { for j in 1..=n {
            let x = thee.alpha[(i, it)] * thee.beta[(j, it + 1)] * me.transitionProbs[(i, j)] * me.emissionProbs[(j, obs[it] as usize)];
            thee.xi[it - 1][(i, j)] = x;
            sum += Largo::from(x);
        } }
        let s = sum.f64();
        for x in &mut thee.xi[it - 1].cells { *x /= s }
    }
}
pub fn HMM_HMMBaumWelch_addEstimate(me: &HMM, thee: &mut HMMBaumWelch, obs: &[integer]) {
    let (n, nt) = (me.numberOfStates as usize, thee.numberOfTimes);
    for i in 1..=n { if me.initialStateProbs[i - 1] > 0.0 { thee.aij_num_p0[i - 1] += thee.gamma[(i, 1)]; thee.aij_denom_p0[i - 1] += 1.0 } }
    for i in 1..=n {
        let mut gammasum = NUMsum(&thee.gamma.row(i)[..nt - 1]);
        for j in 1..=n {
            let mut xisum = Largo::from(0.0);
            for x in &thee.xi[..nt - 1] { xisum += Largo::from(x[(i, j)]) }
            if me.transitionProbs[(i, j)] > 0.0 { thee.aij_num[(i, j)] += xisum.f64(); thee.aij_denom[(i, j)] += gammasum }
        }
        if me.notHidden == 0 {
            gammasum += thee.gamma[(i, nt)];
            for k in 1..=me.numberOfObservationSymbols as usize {
                let mut s = Largo::from(0.0);
                for it in 1..=nt { if obs[it - 1] as usize == k { s += Largo::from(thee.gamma[(i, it)]) } }
                if me.emissionProbs[(i, k)] > 0.0 { thee.bik_num[(i, k)] += s.f64(); thee.bik_denom[(i, k)] += gammasum }
            }
        }
        if me.leftToRight != 0 { thee.aij_num[(i, n + 1)] += thee.gamma[(i, nt)]; thee.aij_denom[(i, n + 1)] += 1.0 }
    }
}
pub fn HMM_HMMBaumWelch_reestimate(me: &mut HMM, thee: &HMMBaumWelch) {
    let n = me.numberOfStates as usize;
    let nueva = |x: &mut f64, num: f64, denom: f64| if *x > 0.0 { let p = num / denom; *x = if p > 0.0 { p } else { thee.minProb } };
    for i in 1..=n {
        nueva(&mut me.initialStateProbs[i - 1], thee.aij_num_p0[i - 1], thee.aij_denom_p0[i - 1]);
        for j in 1..=n { nueva(&mut me.transitionProbs[(i, j)], thee.aij_num[(i, j)], thee.aij_denom[(i, j)]) }
        if me.notHidden == 0 { for k in 1..=me.numberOfObservationSymbols as usize { nueva(&mut me.emissionProbs[(i, k)], thee.bik_num[(i, k)], thee.bik_denom[(i, k)]) } }
        if me.leftToRight != 0 { nueva(&mut me.transitionProbs[(i, n + 1)], thee.aij_num[(i, n + 1)], thee.aij_denom[(i, n + 1)]) }
    }
}
pub fn HMM_HMMBaumWelch_forward(me: &HMM, thee: &mut HMMBaumWelch, obs: &[integer]) {
    let n = me.numberOfStates as usize;
    let c: Vec<f64> = (1..=n).map(|j| me.initialStateProbs[j - 1] * me.emissionProbs[(j, obs[0] as usize)]).collect();
    thee.scale[0] = NUMsum(&c);
    for j in 1..=n { thee.alpha[(j, 1)] = c[j - 1] / thee.scale[0] }
    for it in 2..=thee.numberOfTimes {
        let mut escala = 0.0;
        for j in 1..=n {
            let mut sum = 0.0;
            for i in 1..=n { sum = fma(thee.alpha[(i, it - 1)], me.transitionProbs[(i, j)], sum) }
            thee.alpha[(j, it)] = sum * me.emissionProbs[(j, obs[it - 1] as usize)];
            escala += thee.alpha[(j, it)];
        }
        thee.scale[it - 1] = escala;
        for j in 1..=n { thee.alpha[(j, it)] /= escala }
    }
    for s in &thee.scale[..thee.numberOfTimes] { thee.lnProb += log(*s) }
}
pub fn HMM_HMMBaumWelch_backward(me: &HMM, thee: &mut HMMBaumWelch, obs: &[integer]) {
    let (n, nt) = (me.numberOfStates as usize, thee.numberOfTimes);
    for i in 1..=n { thee.beta[(i, nt)] = 1.0 / thee.scale[nt - 1] }
    for it in (1..nt).rev() {
        for i in 1..=n {
            let mut sum = Largo::from(0.0);
            for j in 1..=n { sum += Largo::from(thee.beta[(j, it + 1)] * me.transitionProbs[(i, j)] * me.emissionProbs[(j, obs[it] as usize)]) }
            thee.beta[(i, it)] = sum.f64() / thee.scale[it - 1];
        }
    }
}
pub fn HMM_HMMViterbi_decode(me: &HMM, thee: &mut HMMViterbi, obs: &[integer]) {
    let (n, nt) = (me.numberOfStates as usize, thee.numberOfTimes as usize);
    for i in 1..=n { thee.viterbi[(i, 1)] = me.initialStateProbs[i - 1] * me.emissionProbs[(i, obs[0] as usize)]; thee.bp[(i, 1)] = 0 }
    for it in 2..=nt {
        for i in 1..=n {
            let mut max_score = -1.0;
            for p in 1..=n { let score = thee.viterbi[(p, it - 1)] * me.transitionProbs[(p, i)]; if score > max_score { max_score = score; thee.bp[(i, it)] = p as i64 } }
            thee.viterbi[(i, it)] = max_score * me.emissionProbs[(i, obs[it - 1] as usize)];
        }
    }
    thee.path[nt - 1] = 1;
    thee.prob = thee.viterbi[(1, nt)];
    for i in 2..=n { if thee.viterbi[(i, nt)] > thee.prob { thee.path[nt - 1] = i as i64; thee.prob = thee.viterbi[(i, nt)] } }
    for it in (2..=nt).rev() { thee.path[it - 2] = thee.bp[(thee.path[it - 1] as usize, it)] }
}
pub fn HMM_HMMObservationSequence_to_HMMStateSequence(me: &HMM, thee: &HMMObservationSequence) -> R<HMMStateSequence> {
    (|| {
        let si = HMM_HMMObservationSequence_to_StringsIndex(me, thee)?;
        let n = StringsIndex_countItems(&si, 0);
        require(n == 0, || format!("Unknown observation symbol(s) (# = {n})."))?;
        let e = estados(me);
        Ok(HMMStateSequence { base: strings(HMM_to_HMMViterbi(me, &si.classIndex).path.iter().map(|i| e[*i as usize - 1].clone()).collect()) })
    })().context(|| format!("{}: no HMMStateSequence created.", messageName(me)))
}
pub fn HMM_HMMStateSequence_getProbability(me: &HMM, thee: &HMMStateSequence) -> R<f64> {
    let si = HMM_HMMStateSequence_to_StringsIndex(me, thee)?;
    let index = &si.classIndex;
    if index.is_empty() || index.contains(&0) { return Ok(undefined) }
    require(index.iter().all(|i| *i <= me.numberOfStates), || "State number out of range.".into())?;   // Praat lee fuera de la matriz (véase HMM_HMMStateSequence_to_StringsIndex)
    let p0 = me.initialStateProbs[index[0] as usize - 1];
    require(p0 > 0.0, || "You should not start with a zero probability state.".into())?;
    let mut lnp = log(p0);
    for w in index.windows(2) { lnp += log(me.transitionProbs[(w[0] as usize, w[1] as usize)]) }
    Ok(lnp)
}
pub fn HMM_getProbabilityAtTimeBeingInState(me: &HMM, itime: integer, istate: integer) -> f64 {
    if istate < 1 || istate > me.numberOfStates { return undefined }
    let n = me.numberOfStates as usize;
    let mut scale = vec![0.0; itime as usize];
    scale[0] = NUMsum(&me.initialStateProbs);
    let mut alpha: Vec<f64> = me.initialStateProbs.iter().map(|x| x / scale[0]).collect();
    for s in &mut scale[1..] {
        let previo = alpha.clone();
        for j in 1..=n {
            let mut sum = Largo::from(0.0);
            for i in 1..=n { sum += Largo::from(previo[i - 1] * me.transitionProbs[(i, j)]) }
            alpha[j - 1] = sum.f64();
            *s += alpha[j - 1];
        }
        for a in &mut alpha { *a /= *s }
    }
    let mut lnp = Largo::from(0.0);
    for s in &scale { lnp += Largo::from(log(*s)) }
    let a = alpha[istate as usize - 1];
    if a > 0.0 { (lnp + Largo::from(log(a))).f64() } else { f64::NEG_INFINITY }
}
pub fn HMM_getProbabilityAtTimeBeingInStateEmittingSymbol(me: &HMM, itime: integer, istate: integer, isymbol: integer) -> f64 {
    if istate < 1 || istate > me.numberOfStates || isymbol < 1 || isymbol > me.numberOfObservationSymbols { return undefined }
    let e = me.emissionProbs[(istate as usize, isymbol as usize)];
    if e == 0.0 { undefined } else { HMM_getProbabilityAtTimeBeingInState(me, itime, istate) + log(e) }
}
pub fn HMM_getProbabilityOfObservations(me: &HMM, obs: &[integer]) -> R<f64> {
    require(!obs.is_empty(), || "No observations.".into())?;
    let n = me.numberOfStates as usize;
    let mut alpha = vec![0.0; n];
    let mut scale = vec![0.0; obs.len()];
    for j in 1..=n { alpha[j - 1] = me.initialStateProbs[j - 1] * me.emissionProbs[(j, obs[0] as usize)]; scale[0] += alpha[j - 1] }
    require(scale[0] > 0.0, || "The observation sequence should not start with a symbol whose state has zero starting probability.".into())?;
    for a in &mut alpha { *a /= scale[0] }
    for it in 1..obs.len() {
        let previo = alpha.clone();
        for j in 1..=n {
            let mut sum = Largo::from(0.0);
            for i in 1..=n { sum += Largo::from(previo[i - 1] * me.transitionProbs[(i, j)]) }
            alpha[j - 1] = (sum * Largo::from(me.emissionProbs[(j, obs[it] as usize)])).f64();
            scale[it] += alpha[j - 1];
        }
        if scale[it] <= 0.0 { return Ok(f64::NEG_INFINITY) }
        for a in &mut alpha { *a /= scale[it] }
    }
    let mut lnp = 0.0;
    for s in &scale { lnp += log(*s) }
    Ok(lnp)
}
pub fn HMM_HMMObservationSequence_getProbability(me: &HMM, thee: &HMMObservationSequence) -> R<f64> {
    let si = HMM_HMMObservationSequence_to_StringsIndex(me, thee)?;
    let n = StringsIndex_countItems(&si, 0);
    require(n == 0, || format!("Unknown observations (# = {n})."))?;
    HMM_getProbabilityOfObservations(me, &si.classIndex)
}
pub fn HMM_HMMObservationSequence_getCrossEntropy(me: &HMM, thee: &HMMObservationSequence) -> R<f64> {
    let lnp = HMM_HMMObservationSequence_getProbability(me, thee)?;
    Ok(if isundef(lnp) { undefined } else { -lnp / (NUMln10 * HMMObservationSequence_getNumberOfObservations(thee) as f64) })
}
pub fn HMM_HMMObservationSequence_getPerplexity(me: &HMM, thee: &HMMObservationSequence) -> R<f64> { let ce = HMM_HMMObservationSequence_getCrossEntropy(me, thee)?; Ok(if isundef(ce) { undefined } else { pow(2.0, ce) }) }
pub fn HMM_createFromHMMObservationSequence(me: &HMMObservationSequence, numberOfStates: integer, leftToRight: bool) -> R<HMM> {
    (|| {
        let di = distribucion(&etiquetas(me))?;
        let mut thee = HMM::default();
        thee.notHidden = (numberOfStates < 1) as i32;
        HMM_init(&mut thee, if numberOfStates > 0 { numberOfStates } else { di.numberOfRows }, di.numberOfRows, leftToRight);
        for l in &di.rowLabels {
            let l = l.as_deref().unwrap_or("");
            HMM_addObservation_move(&mut thee, HMMObservation_create(l, 0, 0, kHMMstorage::DIAGONALS))?;
            if thee.notHidden != 0 { HMM_addState_move(&mut thee, HMMState_create(l))? }
        }
        if thee.notHidden == 0 { HMM_setDefaultStates(&mut thee) }
        Ok(thee)
    })().context(|| format!("{}: no HMM created.", messageName(me)))
}
pub fn HMMObservationSequence_to_TableOfReal_transitions(me: &HMMObservationSequence, probabilities: bool) -> R<TableOfReal> { Strings_to_TableOfReal_transitions(&HMMObservationSequence_to_Strings(me), probabilities).context(|| format!("{}: no transitions created.", messageName(me))) }
/// Las clases salen en orden alfabético, pero después se usan como números de símbolo: rareza de Praat, conservada.
pub fn HMM_HMMObservationSequence_to_StringsIndex(me: &HMM, thee: &HMMObservationSequence) -> R<StringsIndex> { Stringses_to_StringsIndex(&HMMObservationSequence_to_Strings(thee), &strings(simbolos(me))).context(|| format!("{}: no StringsIndex created.", messageName(me))) }
/// Praat reserva tantas clases como símbolos: si hay más símbolos que estados sobra una clase vacía, que es la primera y corre los números de las demás.
/// Con menos símbolos que estados escribe fuera de la lista y se cierra; aquí sale bien.
pub fn HMM_HMMStateSequence_to_StringsIndex(me: &HMM, thee: &HMMStateSequence) -> R<StringsIndex> {
    let mut e = estados(me);
    if e.len() < me.numberOfObservationSymbols as usize { e.push(None) }
    Stringses_to_StringsIndex(&HMMStateSequence_to_Strings(thee), &strings(e)).context(|| format!("{}: no StringsIndex created.", messageName(me)))
}
pub fn HMM_HMMObservationSequence_to_TableOfReal_transitions(me: &HMM, thee: &HMMObservationSequence, probabilities: bool) -> R<TableOfReal> { HMM_HMMObservationSequence_to_StringsIndex(me, thee).and_then(|s| StringsIndex_to_TableOfReal_transitions(&s, probabilities)).context(|| format!("{}: no transition table created for HMMObservationSequence.", messageName(me))) }
pub fn HMM_HMMStateSequence_to_TableOfReal_transitions(me: &HMM, thee: &HMMStateSequence, probabilities: bool) -> R<TableOfReal> { HMM_HMMStateSequence_to_StringsIndex(me, thee).and_then(|s| StringsIndex_to_TableOfReal_transitions(&s, probabilities)).context(|| format!("{}: no transition table created for HMMStateSequence.", messageName(me))) }
pub fn StringsIndex_to_TableOfReal_transitions(me: &StringsIndex, probabilities: bool) -> R<TableOfReal> {
    let c = StringsIndex_listAllClasses(me);
    let n = c.len();
    let mut thee = TableOfReal_create(n as integer + 1, n as integer + 1).context(|| format!("{}: no transition table created.", messageName(me)))?;
    for (i, c) in c.into_iter().enumerate() { thee.rowLabels[i] = Some(c.clone()); thee.columnLabels[i] = Some(c) }
    let z = &mut thee.data;
    for w in me.classIndex.windows(2) { if w[0] > 0 && w[1] > 0 { z[(w[0] as usize, w[1] as usize)] += 1.0 } }
    let mut sum = Largo::from(0.0);
    for i in 1..=n {
        let (f, c) = (NUMsum(z.row(i)), NUMsum(&crate::comun::columna(z, i as integer)));
        z[(i, n + 1)] = f;
        z[(n + 1, i)] = c;
        sum += Largo::from(c);
    }
    let sum = sum.f64();
    z[(n + 1, n + 1)] = sum;
    if probabilities && sum > 0.0 {
        for i in 1..=n { let f = z[(i, n + 1)]; if f > 0.0 { for j in 1..=n { z[(i, j)] /= f } } }
        for i in 1..=n { z[(i, n + 1)] /= sum; z[(n + 1, i)] /= sum }
    }
    Ok(thee)
}
pub fn Strings_to_TableOfReal_transitions(me: &Strings, probabilities: bool) -> R<TableOfReal> { Strings_to_StringsIndex(me, kStrings_sorting::ALPHABETICAL).and_then(|s| StringsIndex_to_TableOfReal_transitions(&s, probabilities)).context(|| format!("{}: no transition table created.", messageName(me))) }

// ---------- lo que HMM.cpp tiene sin llamadas o dentro de #if 0 ----------
/// Cortes de la recta y = a x + b con el círculo: (número de cortes, [x1, y1, x2, y2]). Sin cortes Praat no inicia nada; aquí `undefined`.
pub fn NUMget_line_intersection_with_circle(xc: f64, yc: f64, r: f64, a: f64, b: f64) -> (integer, [f64; 4]) {
    let (ca, bmyc) = (a * a + 1.0, b - yc);
    let raices = NUMsolveQuadraticEquation(ca, 2.0 * (a * bmyc - xc), bmyc * bmyc + xc * xc - r * r);
    match raices.len() {
        1 => { let (x, y) = (raices[0], a * raices[0] + b); (1, [x, y, x, y]) }
        2 => {
            let (x1, x2) = (raices[0].min(raices[1]), raices[0].max(raices[1]));
            (2, [x1, x1 * a + b, x2, x2 * a + b])
        }
        _ => (0, [undefined; 4]),
    }
}
/// En Praat está sin terminar: siempre 1.
pub fn HMM_HMMObservationSequence_getLongestSequence(me: &HMM, thee: &HMMObservationSequence, _symbolNumber: integer) -> R<integer> {
    HMM_HMMObservationSequence_to_StringsIndex(me, thee)?;
    Ok(1)
}
pub fn HMM_smoothInitialStateProbs_naive(me: &mut HMM, minProb: f64) {
    for x in me.initialStateProbs.iter_mut() { *x = x.max(minProb) }
    VECnormalize_inplace(&mut me.initialStateProbs, 1.0, 1.0);
}
pub fn HMM_smoothTransitionProbs_naive(me: &mut HMM, minProb: f64) {
    let n = me.numberOfStates as usize;
    for i in 1..=n { for j in 1..=n { me.transitionProbs[(i, j)] = me.transitionProbs[(i, j)].max(minProb) } }
    for i in 1..=n { VECnormalize_inplace(&mut me.transitionProbs.row_mut(i)[..n], 1.0, 1.0) }
}
/// Como en Praat, solo se normalizan las primeras `numberOfStates` columnas.
pub fn HMM_smoothEmissionProbs_naive(me: &mut HMM, minProb: f64) -> R<()> {
    let (n, m) = (me.numberOfStates as usize, me.numberOfObservationSymbols as usize);
    require(n <= m, || "There are fewer observation symbols than states.".into())?;
    for i in 1..=n { for k in 1..=m { me.emissionProbs[(i, k)] = me.emissionProbs[(i, k)].max(minProb) } }
    for i in 1..=n { VECnormalize_inplace(&mut me.emissionProbs.row_mut(i)[..n], 1.0, 1.0) }
    Ok(())
}

#[cfg(test)]
mod pruebas_sin_llamada {
    use super::*;
    #[test]
    fn corte_y_suavizados() {
        let (n, p) = NUMget_line_intersection_with_circle(0.0, 0.0, 5.0, 0.0, 3.0);
        assert!(n == 2 && p == [-4.0, 3.0, 4.0, 3.0], "{p:?}");
        assert_eq!(NUMget_line_intersection_with_circle(0.0, 0.0, 1.0, 0.0, 3.0).0, 0);
        let mut me = HMM_create(false, 2, 2);
        me.initialStateProbs[0] = 0.0;
        me.initialStateProbs[1] = 1.0;
        HMM_smoothInitialStateProbs_naive(&mut me, 0.25);
        assert_eq!((me.initialStateProbs[0], me.initialStateProbs[1]), (0.2, 0.8));
        me.transitionProbs[(1, 1)] = 1.0;
        me.transitionProbs[(1, 2)] = 0.0;
        HMM_smoothTransitionProbs_naive(&mut me, 0.25);
        assert_eq!((me.transitionProbs[(1, 1)], me.transitionProbs[(1, 2)]), (0.8, 0.2));
        me.emissionProbs[(1, 1)] = 0.75;
        me.emissionProbs[(1, 2)] = 0.0;
        HMM_smoothEmissionProbs_naive(&mut me, 0.25).unwrap();
        assert_eq!((me.emissionProbs[(1, 1)], me.emissionProbs[(1, 2)]), (0.75, 0.25));
    }
}
