// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTGrammar.cpp (Paul Boersma 1997-2024). La lectura, la escritura y OTGrammar_sort están en praat_objetos.
//! Los avisos (Melder_warning, Melder_casual) no se dan; no cambian el resultado.
//! Praat guarda la jerarquía para restaurarla en variables globales; aquí, en `Guardado`.
use crate::comun::*;
use crate::stat::*;
use crate::tabla::*;
use praat_melder::{ftoa::big_integer, progreso::{self, Monitor, Progreso}};
use praat_numeros::*;
use praat_objetos::clases::*;
use praat_objetos::enums::{kOTGrammar_decisionStrategy as Estrategia, kOTGrammar_rerankingStrategy as Regla};
pub use praat_objetos::manual::OTGrammar_sort;

pub(super) fn txt(s: &Option<String>) -> &str { s.as_deref().unwrap_or("") }
fn u(i: integer) -> usize { (i - 1) as usize }

type DibujaRankings = fn(integer, integer, f64, (f64, f64), f64, &[f64]);
thread_local! {
    static DIBUJA_RANKINGS: std::cell::Cell<Option<DibujaRankings>> = const { std::cell::Cell::new(None) };
}
pub fn instala_dibujo_rankings(dibuja: Option<DibujaRankings>) { DIBUJA_RANKINGS.set(dibuja); }

pub(super) fn dibuja_rankings(dato: integer, total: integer, altura: f64,
    restricciones: impl Iterator<Item = f64>,
    escala: impl FnOnce(&[f64]) -> ((f64, f64), f64),
) {
    if Monitor::activo() && dato % (total / 400 + 1) == 0 {
        if let Some(dibuja) = DIBUJA_RANKINGS.get() {
            let mut rankings = [0.0; 14];
            let mut n = 0;
            for (ranking, valor) in rankings.iter_mut().zip(restricciones) {
                *ranking = valor;
                n += 1;
            }
            let rankings = &rankings[..n];
            let (limites_y, divisor_gris) = escala(rankings);
            dibuja(dato, total, altura, limites_y, divisor_gris, rankings);
        }
    }
}

fn avisa_mide_entrada(me: &OTGrammar, itab: integer) -> R<()> {
    progreso::avisa((itab as f64 - 0.5) / me.numberOfTableaus as f64,
        &format!("Measuring input \"{}\"", txt(&me.tableaus[u(itab)].input)))
}

// ---------- comprobaciones de las órdenes (OTGrammar_def.h)
pub fn checkConstraintNumber(me: &OTGrammar, n: integer) -> R<()> {
    require(n >= 1, || format!("The specified constraint number ({n}) should not be less than 1."))?;
    require(n <= me.numberOfConstraints, || format!("The specified constraint number ({n}) should not exceed the number of constraints ({}).", me.numberOfConstraints))
}
pub fn checkTableauNumber(me: &OTGrammar, n: integer) -> R<()> {
    require(n >= 1, || format!("The specified tableau number ({n}) should not be less than 1."))?;
    require(n <= me.numberOfTableaus, || format!("The specified tableau number ({n}) should not exceed the number of tableaus ({}).", me.numberOfTableaus))
}
pub fn checkTableauAndCandidateNumber(me: &OTGrammar, t: integer, n: integer) -> R<()> {
    checkTableauNumber(me, t)?;
    let hay = me.tableaus[u(t)].numberOfCandidates;
    require(n >= 1, || format!("The specified candidate number ({n}) should not be less than 1."))?;
    require(n <= hay, || format!("The specified candidate number ({n}) should not exceed the number of candidates in tableau {t} ({hay})."))
}

pub fn OTGrammar_checkIndex(me: &mut OTGrammar) -> R<()> {
    if !me.index.is_empty() { return Ok(()) }
    me.index = (1..=me.numberOfConstraints).collect();
    OTGrammar_sort(me)
}
pub fn OTGrammar_newDisharmonies(me: &mut OTGrammar, spreading: f64) -> R<()> {
    for c in &mut me.constraints { c.disharmony = c.ranking + NUMrandomGauss(0.0, spreading) }
    OTGrammar_sort(me)
}
pub fn OTGrammar_getTableau(me: &OTGrammar, input: &str) -> R<integer> {
    match me.tableaus.iter().position(|t| txt(&t.input) == input) { Some(i) => Ok(i as integer + 1), None => throw(format!("Input \"{input}\" not in list of tableaus.")) }
}
pub(super) fn con_probabilidades(e: Estrategia) -> bool { matches!(e, Estrategia::MAXIMUM_ENTROPY | Estrategia::EXPONENTIAL_MAXIMUM_ENTROPY | Estrategia::NONNEGATIVE_MAXIMUM_ENTROPY) }
/// El peso que la estrategia da a una disarmonía; `None` si la restricción no cuenta.
pub(super) fn peso(e: Estrategia, disharmony: f64) -> Option<f64> {
    match e {
        Estrategia::EXPONENTIAL_HG | Estrategia::EXPONENTIAL_MAXIMUM_ENTROPY => Some(exp(disharmony)),
        Estrategia::LINEAR_OT | Estrategia::NONNEGATIVE_MAXIMUM_ENTROPY => if disharmony > 0.0 { Some(disharmony) } else { None },
        Estrategia::POSITIVE_HG => Some(max(disharmony, 1.0)),
        _ => Some(disharmony),
    }
}
/// Compara dos filas de marcas con la jerarquía dada: −1 si gana la primera, 1 si gana la segunda.
pub(super) fn compara_marcas<'a>(e: Estrategia, n: integer, index: &[integer], c: impl Fn(integer) -> (f64, bool) + 'a, marks1: &[integer], marks2: &[integer]) -> i32 {
    if e == Estrategia::OPTIMALITY_THEORY {
        let mut icons = 1;
        while icons <= n {
            let (mut n1, mut n2) = (marks1[u(index[u(icons)])], marks2[u(index[u(icons)])]);
            while c(index[u(icons)]).1 {
                icons += 1;
                n1 += marks1[u(index[u(icons)])];
                n2 += marks2[u(index[u(icons)])];
            }
            if n1 != n2 { return if n1 < n2 { -1 } else { 1 } }
            icons += 1;
        }
        return 0
    }
    let (mut d1, mut d2) = (0.0, 0.0);
    for icons in 1..=n {
        if let Some(p) = peso(e, c(icons).0) {
            d1 = fma(p, marks1[u(icons)] as f64, d1);
            d2 = fma(p, marks2[u(icons)] as f64, d2);
        }
    }
    if d1 < d2 { -1 } else if d1 > d2 { 1 } else { 0 }
}
fn _OTGrammar_fillInHarmonies(me: &mut OTGrammar, itab: integer) {
    if me.decisionStrategy == Estrategia::OPTIMALITY_THEORY { return }
    let (e, constraints) = (me.decisionStrategy, &me.constraints);
    for candidate in &mut me.tableaus[u(itab)].candidates {
        let mut disharmony = Largo::from(0.0);
        for (c, m) in constraints.iter().zip(&candidate.marks) { if let Some(p) = peso(e, c.disharmony) { disharmony += Largo::from(p * *m as f64) } }
        candidate.harmony = -disharmony.f64();
    }
}
pub fn OTGrammar_compareCandidates(me: &OTGrammar, itab1: integer, icand1: integer, itab2: integer, icand2: integer) -> i32 {
    let marcas = |t: integer, c: integer| &me.tableaus[u(t)].candidates[u(c)].marks[..];
    compara_marcas(me.decisionStrategy, me.numberOfConstraints, &me.index, |i| { let c = &me.constraints[u(i)]; (c.disharmony, c.tiedToTheRight) }, marcas(itab1, icand1), marcas(itab2, icand2))
}
fn _OTGrammar_fillInProbabilities(me: &mut OTGrammar, itab: integer) {
    let candidates = &mut me.tableaus[u(itab)].candidates;
    let mut maximumHarmony = candidates[0].harmony;
    for c in &candidates[1..] { if c.harmony > maximumHarmony { maximumHarmony = c.harmony } }
    for c in candidates.iter_mut() { c.probability = exp(c.harmony - maximumHarmony) }
    let mut suma = Largo::from(0.0);
    for c in candidates.iter() { suma += Largo::from(c.probability) }
    let suma = suma.f64();
    for c in candidates.iter_mut() { c.probability /= suma }
}
/// Elige al azar por las probabilidades de los candidatos (gramáticas de entropía máxima).
pub(super) fn sortea(probabilidades: impl Iterator<Item = f64>) -> integer {
    let cutOff = NUMrandomUniform(0.0, 1.0);
    let mut suma = Largo::from(0.0);
    for (i, p) in probabilidades.enumerate() {
        suma += Largo::from(p);
        if suma > cutOff { return i as integer + 1 }
    }
    1
}
/// Va guardando el mejor; a igualdad, cada uno de los empatados tiene la misma probabilidad de quedarse.
pub(super) struct Mejor<T> { pub mejor: Option<T>, pub empatados: integer }
impl<T> Mejor<T> {
    pub fn nuevo() -> Self { Mejor { mejor: None, empatados: 0 } }
    pub fn prueba(&mut self, x: T, compara: impl FnOnce(&T, &T) -> i32) {
        let Some(m) = &self.mejor else { self.mejor = Some(x); self.empatados = 1; return };
        match compara(&x, m) {
            -1 => { self.mejor = Some(x); self.empatados = 1 }
            0 => { self.empatados += 1; if NUMrandomUniform(0.0, self.empatados as f64) < 1.0 { self.mejor = Some(x) } }
            _ => {}
        }
    }
}
pub fn OTGrammar_getWinner(me: &mut OTGrammar, itab: integer) -> integer {
    if con_probabilidades(me.decisionStrategy) {
        _OTGrammar_fillInHarmonies(me, itab);
        _OTGrammar_fillInProbabilities(me, itab);
        return sortea(me.tableaus[u(itab)].candidates.iter().map(|c| c.probability))
    }
    let mut m = Mejor::nuevo();
    for icand in 1..=me.tableaus[u(itab)].numberOfCandidates { m.prueba(icand, |a, b| OTGrammar_compareCandidates(me, itab, *a, itab, *b)) }
    m.mejor.unwrap_or(1)
}
pub fn OTGrammar_getNumberOfOptimalCandidates(me: &OTGrammar, itab: integer) -> integer {
    if con_probabilidades(me.decisionStrategy) { return 1 }
    let (mut mejor, mut cuantos) = (1, 1);
    for icand in 2..=me.tableaus[u(itab)].numberOfCandidates {
        match OTGrammar_compareCandidates(me, itab, icand, itab, mejor) { -1 => { mejor = icand; cuantos = 1 } 0 => cuantos += 1, _ => {} }
    }
    cuantos
}
fn ninguno_mejor(me: &OTGrammar, itab: integer, icand: integer, limite: i32) -> bool { (1..=me.tableaus[u(itab)].numberOfCandidates).all(|j| j == icand || OTGrammar_compareCandidates(me, itab, j, itab, icand) >= limite) }
pub fn OTGrammar_isCandidateGrammatical(me: &OTGrammar, itab: integer, icand: integer) -> bool { ninguno_mejor(me, itab, icand, 0) }
pub fn OTGrammar_isCandidateSinglyGrammatical(me: &OTGrammar, itab: integer, icand: integer) -> bool { ninguno_mejor(me, itab, icand, 1) }
/// Tablero y candidato mejores entre los que cumplen `casa`.
fn interpreta(me: &OTGrammar, casa: impl Fn(&OTGrammarCandidate) -> bool) -> Option<(integer, integer)> {
    let mut m = Mejor::nuevo();
    for (itab, t) in me.tableaus.iter().enumerate() { for (icand, c) in t.candidates.iter().enumerate() {
        if casa(c) { m.prueba((itab as integer + 1, icand as integer + 1), |a, b| OTGrammar_compareCandidates(me, a.0, a.1, b.0, b.1)) }
    } }
    m.mejor
}
pub fn OTGrammar_getInterpretiveParse(me: &OTGrammar, partialOutput: &str) -> R<(integer, integer)> {
    match interpreta(me, |c| txt(&c.output).contains(partialOutput)) { Some(x) => Ok(x), None => throw(format!("The partial output \"{partialOutput}\" does not match any candidate for any input form.")).context(|| "Interpretive parse not computed.".into()) }
}
fn OTGrammar_getInterpretiveParse_opt(me: &OTGrammar, ipartialOutput: integer) -> R<(integer, integer)> {
    match interpreta(me, |c| c.partialOutputMatches[u(ipartialOutput)]) { Some(x) => Ok(x), None => throw("Interpretive parse not computed.") }
}
/// Los pares (tablero, candidato) desde 1.
fn todos(me: &OTGrammar) -> impl Iterator<Item = (integer, integer, &OTGrammarCandidate)> { me.tableaus.iter().enumerate().flat_map(|(t, x)| x.candidates.iter().enumerate().map(move |(c, y)| (t as integer + 1, c as integer + 1, y))) }
pub fn OTGrammar_isPartialOutputGrammatical(me: &OTGrammar, partialOutput: &str) -> bool { todos(me).any(|(t, i, c)| txt(&c.output).contains(partialOutput) && OTGrammar_isCandidateGrammatical(me, t, i)) }
pub fn OTGrammar_areAllPartialOutputsGrammatical(me: &OTGrammar, thee: &Strings) -> bool { thee.strings.iter().all(|s| OTGrammar_isPartialOutputGrammatical(me, txt(s))) }
pub fn OTGrammar_isPartialOutputSinglyGrammatical(me: &OTGrammar, partialOutput: &str) -> bool {
    let mut found = false;
    for (t, i, c) in todos(me) {
        if txt(&c.output).contains(partialOutput) && OTGrammar_isCandidateGrammatical(me, t, i) {
            found = true;
            for (j, otro) in me.tableaus[u(t)].candidates.iter().enumerate() {
                if OTGrammar_compareCandidates(me, t, j as integer + 1, t, i) == 0 && !txt(&otro.output).contains(partialOutput) { return false }   // hay varias salidas óptimas
            }
        }
    }
    found
}
pub fn OTGrammar_areAllPartialOutputsSinglyGrammatical(me: &OTGrammar, thee: &Strings) -> bool { thee.strings.iter().all(|s| OTGrammar_isPartialOutputSinglyGrammatical(me, txt(s))) }
/// Desde qué celda deja de importar la fila (para el tablero dibujado y para la hoja de cálculo).
pub fn OTGrammar_crucialCell(me: &OTGrammar, itab: integer, icand: integer, iwinner: integer, numberOfOptimalCandidates: integer) -> integer {
    let tableau = &me.tableaus[u(itab)];
    let n = me.numberOfConstraints;
    if tableau.numberOfCandidates < 2 { return 0 }
    if me.decisionStrategy != Estrategia::OPTIMALITY_THEORY { return n }
    if OTGrammar_compareCandidates(me, itab, icand, itab, iwinner) == 0 {
        if numberOfOptimalCandidates > 1 { return n }
        let mut secondBest = 0;
        for jcand in 1..=tableau.numberOfCandidates {
            if OTGrammar_compareCandidates(me, itab, jcand, itab, iwinner) != 0 && (secondBest == 0 || OTGrammar_compareCandidates(me, itab, jcand, itab, secondBest) < 0) { secondBest = jcand }
        }
        return if secondBest == 0 { 0 } else { OTGrammar_crucialCell(me, itab, secondBest, iwinner, 1) }
    }
    let (c, w) = (&tableau.candidates[u(icand)].marks, &tableau.candidates[u(iwinner)].marks);
    let mut icons = 1;
    while icons <= n {
        let (mut nc, mut nw) = (c[u(me.index[u(icons)])], w[u(me.index[u(icons)])]);
        while me.constraints[u(me.index[u(icons)])].tiedToTheRight {
            icons += 1;
            nc += c[u(me.index[u(icons)])];
            nw += w[u(me.index[u(icons)])];
        }
        if nc > nw { return icons }
        icons += 1;
    }
    n
}
pub(super) fn cadenas(v: Vec<Option<String>>) -> Strings { Strings { numberOfStrings: v.len() as integer, strings: v, ..Default::default() } }
pub fn OTGrammar_generateInputs(me: &OTGrammar, numberOfTrials: integer) -> Strings { cadenas((0..numberOfTrials).map(|_| me.tableaus[u(NUMrandomInteger(1, me.numberOfTableaus))].input.clone()).collect()) }
pub fn OTGrammar_getInputs(me: &OTGrammar) -> Strings { cadenas(me.tableaus.iter().map(|t| t.input.clone()).collect()) }
pub fn OTGrammar_inputToOutput(me: &mut OTGrammar, input: &str, evaluationNoise: f64) -> R<String> {
    let r = (|| {
        OTGrammar_newDisharmonies(me, evaluationNoise)?;
        let itab = OTGrammar_getTableau(me, input)?;
        let winner = OTGrammar_getWinner(me, itab);
        Ok(txt(&me.tableaus[u(itab)].candidates[u(winner)].output).to_string())
    })();
    r.context(|| format!("{}: output not computed from input \"{input}\".", messageName(me)))
}
pub fn OTGrammar_inputsToOutputs(me: &mut OTGrammar, inputs: &Strings, evaluationNoise: f64) -> R<Strings> {
    let r: R<Vec<_>> = inputs.strings.iter().map(|s| Ok(Some(OTGrammar_inputToOutput(me, txt(s), evaluationNoise)?))).collect();
    Ok(cadenas(r.context(|| format!("{}: outputs not computed.", messageName(me)))?))
}
pub fn OTGrammar_inputToOutputs(me: &mut OTGrammar, input: &str, n: integer, evaluationNoise: f64) -> R<Strings> {
    let r: R<Vec<_>> = (0..n).map(|_| Ok(Some(OTGrammar_inputToOutput(me, input, evaluationNoise)?))).collect();
    Ok(cadenas(r.context(|| format!("{}: output not computed.", messageName(me)))?))
}
pub fn Distributions_create(numberOfRows: integer, numberOfColumns: integer) -> R<Distributions> { Ok(Distributions { base: TableOfReal_create(numberOfRows, numberOfColumns).context(|| "Distributions not created.".into())? }) }
fn tabla_de_salidas(me: &OTGrammar) -> R<Distributions> {
    let filas: Vec<Option<String>> = me.tableaus.iter().flat_map(|t| t.candidates.iter().map(|c| Some(format!("{} \\-> {}", txt(&t.input), txt(&c.output))))).collect();
    let mut thee = Distributions_create(filas.len() as integer, 1)?;
    thee.rowLabels = filas;
    Ok(thee)
}
pub fn OTGrammar_to_Distribution(me: &mut OTGrammar, trialsPerInput: integer, noise: f64) -> R<Distributions> {
    let r = (|| {
        let mut thee = tabla_de_salidas(me)?;
        let mut nout = 0;
        let _progreso = Progreso::nuevo("OTGrammar: compute output distribution.")?;
        for itab in 1..=me.numberOfTableaus {
            avisa_mide_entrada(me, itab)?;
            for _ in 0..trialsPerInput {
                OTGrammar_newDisharmonies(me, noise)?;
                let iwinner = OTGrammar_getWinner(me, itab);
                thee.data[((nout + iwinner) as usize, 1)] += 1.0;
            }
            nout += me.tableaus[u(itab)].numberOfCandidates;
        }
        Ok(thee)
    })();
    r.context(|| format!("{}: output distribution not computed.", messageName(me)))
}
pub fn PairDistribution_add(me: &mut PairDistribution, string1: &str, string2: &str, weight: f64) { me.pairs.at.push(PairProbability { string1: Some(string1.into()), string2: Some(string2.into()), weight, ..Default::default() }) }
pub fn OTGrammar_to_PairDistribution(me: &mut OTGrammar, trialsPerInput: integer, noise: f64) -> R<PairDistribution> {
    let mut haz = || {
        let mut thee = PairDistribution::default();
        let mut nout = 0;
        let _progreso = Progreso::nuevo("OTGrammar: compute output distribution.")?;
        for itab in 1..=me.numberOfTableaus {
            avisa_mide_entrada(me, itab)?;
            let t = &me.tableaus[u(itab)];
            for c in &t.candidates { PairDistribution_add(&mut thee, txt(&t.input), txt(&c.output), 0.0) }
            for _ in 0..trialsPerInput {
                OTGrammar_newDisharmonies(me, noise)?;
                thee.pairs.at[u(nout + OTGrammar_getWinner(me, itab))].weight += 1.0;
            }
            nout += me.tableaus[u(itab)].numberOfCandidates;
        }
        Ok(thee)
    };
    let r = haz();
    r.context(|| format!("{}: output distribution not computed.", messageName(me)))
}
fn fijadas(me: &OTGrammar) -> &[OTGrammarFixedRanking] { &me.fixedRankings[..me.numberOfFixedRankings as usize] }
fn honoursFixedRankings(me: &OTGrammar) -> bool {
    fijadas(me).iter().all(|f| me.index.iter().find(|i| **i == f.higher || **i == f.lower).map_or(true, |i| *i == f.higher))
}
/// Coloca en `orden` la permutación número `iperm` (desde 0).
fn permuta(orden: &mut [integer], mut iperm: i64) {
    let n = orden.len();
    for (i, x) in orden.iter_mut().enumerate() { *x = i as integer + 1 }
    let mut fac: i64 = (1..=n as i64).product();
    for i in 0..n.saturating_sub(1) {
        fac /= (n - i) as i64;
        orden.swap(i, i + (iperm / fac) as usize);
        iperm %= fac;
    }
}
pub fn OTGrammar_measureTypology_WEAK(me: &mut OTGrammar) -> R<Distributions> {
    let r = (|| {
        require(me.numberOfConstraints <= 12, || "Cannot handle more than 12 constraints.".into())?;
        let nperm: i64 = (1..=me.numberOfConstraints).product();
        let mut thee = tabla_de_salidas(me)?;
        let mut nout = 0;
        let _progreso = Progreso::nuevo("Measuring typology...")?;
        for itab in 1..=me.numberOfTableaus {
            avisa_mide_entrada(me, itab)?;
            for iperm in 0..nperm {
                permuta(&mut me.index, iperm);
                if honoursFixedRankings(me) { let w = OTGrammar_getWinner(me, itab); thee.data[((nout + w) as usize, 1)] += 1.0 }
            }
            nout += me.tableaus[u(itab)].numberOfCandidates;
        }
        Ok(thee)
    })();
    r.context(|| format!("{}: typology not measured.", messageName(me)))
}
pub(super) fn learningStep(mean: f64, relativeSpreading: f64) -> f64 { if relativeSpreading == 0.0 { mean } else { NUMrandomGauss(mean, relativeSpreading * mean) } }
/// Con jerarquías fijas que se contradicen (en círculo) Praat no acaba nunca.
fn se_contradicen(me: &OTGrammar) -> bool {
    let mut quedan: Vec<_> = fijadas(me).to_vec();
    loop {
        let n = quedan.len();
        let bajas: Vec<integer> = quedan.iter().map(|f| f.lower).collect();
        quedan.retain(|f| bajas.contains(&f.higher));
        if quedan.is_empty() { return false }
        if quedan.len() == n { return true }
    }
}
fn OTGrammar_honourLocalRankings(me: &mut OTGrammar, plasticity: f64, relativePlasticityNoise: f64, grammarHasChanged: &mut bool) -> R<()> {
    require(!se_contradicen(me), || "The local rankings contradict each other.".into())?;
    loop {
        let mut improved = false;
        for f in &me.fixedRankings[..me.numberOfFixedRankings as usize] {
            let (h, l) = (u(f.higher), u(f.lower));
            while me.constraints[h].ranking <= me.constraints[l].ranking {
                me.constraints[l].ranking -= learningStep(plasticity, relativePlasticityNoise);
                *grammarHasChanged = true;
                improved = true;
            }
        }
        if !improved { return Ok(()) }
    }
}
// Los tres cambios de posición con fuga, en el orden exacto de las operaciones de Praat.
fn baja(c: &mut OTGrammarConstraint, paso: f64, leak: f64) { c.ranking = fma(-paso, fma(c.ranking, leak, 1.0), c.ranking) }
fn baja_sin(c: &mut OTGrammarConstraint, paso: f64, leak: f64) { c.ranking = fma(-paso, fma(-c.ranking, leak, 1.0), c.ranking) }
fn sube(c: &mut OTGrammarConstraint, paso: f64, leak: f64) { c.ranking = fma(paso, fma(-c.ranking, leak, 1.0), c.ranking) }
#[allow(clippy::too_many_arguments)]
fn OTGrammar_modifyRankings(me: &mut OTGrammar, itab: integer, iwinner: integer, iadult: integer, updateRule: Regla, honourLocalRankings: bool, plasticity: f64, relativePlasticityNoise: f64, warnIfStalled: bool, changed: &mut bool) -> R<()> {
    let r = modifica(me, itab, iwinner, iadult, updateRule, plasticity, relativePlasticityNoise, warnIfStalled, changed);
    if r.context(|| format!("{}: rankings not modified.", messageName(me)))? && honourLocalRankings && me.numberOfFixedRankings > 0 { OTGrammar_honourLocalRankings(me, plasticity, relativePlasticityNoise, changed)? }
    Ok(())
}
/// Devuelve falso si el aprendizaje se queda parado con aviso (entonces Praat tampoco repasa las jerarquías locales).
#[allow(clippy::too_many_arguments)]
fn modifica(me: &mut OTGrammar, itab: integer, iwinner: integer, iadult: integer, updateRule: Regla, plasticity: f64, relativePlasticityNoise: f64, a_parar: bool, changed: &mut bool) -> R<bool> {
    let c = &me.tableaus[u(itab)].candidates;
    let (gana, adulto) = (&c[u(iwinner)].marks, &c[u(iadult)].marks);
    modifica_marcas(me.decisionStrategy, me.leak, &mut me.constraints, &me.index, gana, adulto, updateRule, plasticity, relativePlasticityNoise, a_parar, changed, false, &|c| culpable(c, &me.index, gana, adulto).map(Some))
}
/// Vale para OTGrammar y OTMulti; solo cambia cómo se busca la restricción culpable.
#[allow(clippy::too_many_arguments)]
pub(super) fn modifica_marcas(e: Estrategia, leak: f64, constraints: &mut [OTGrammarConstraint], index: &[integer], gana: &[integer], adulto: &[integer], updateRule: Regla, plasticity: f64, relativePlasticityNoise: f64, a_parar: bool, changed: &mut bool, multi: bool, busca: &dyn Fn(&[OTGrammarConstraint]) -> R<Option<usize>>) -> R<bool> {
    let step = learningStep(plasticity, relativePlasticityNoise);
    let por_marcas = e != Estrategia::OPTIMALITY_THEORY;
    let exponencial = e == Estrategia::EXPONENTIAL_HG;
    let n = constraints.len();
    let paso = |c: &OTGrammarConstraint, mas: integer| { let p = step * c.plasticity; if por_marcas { p * mas as f64 } else { p } };
    let simetrico = |c: &mut OTGrammarConstraint, i: usize| {
        let (w, a) = (gana[i], adulto[i]);
        if a > w { let p = paso(c, a - w); baja(c, p, leak); return true }
        if w > a { let p = paso(c, w - a); sube(c, p, leak); return true }
        false
    };
    let cuenta = |f: &dyn Fn(usize) -> bool| (0..n).filter(|i| f(*i)).count() as integer;
    match updateRule {
        Regla::SYMMETRIC_ONE => { let i = u(NUMrandomInteger(1, n as integer)); if simetrico(&mut constraints[i], i) { *changed = true } }
        Regla::SYMMETRIC_ALL | Regla::SYMMETRIC_ALL_SKIPPABLE => {
            let mut cambia = false;
            if updateRule == Regla::SYMMETRIC_ALL || cuenta(&|i| gana[i] > adulto[i]) != 0 { for (i, c) in constraints.iter_mut().enumerate() { cambia |= simetrico(c, i) } }
            if cambia && exponencial {
                let mut suma = Largo::from(0.0);
                for c in constraints.iter() { suma += Largo::from(c.ranking) }
                let media = suma.f64() / n as f64;
                for c in constraints.iter_mut() { c.ranking -= media }
            }
            *changed = cambia;
        }
        Regla::WEIGHTED_UNCANCELLED | Regla::WEIGHTED_ALL => {
            let todas = updateRule == Regla::WEIGHTED_ALL;
            let de = |x: integer, y: integer| if todas { x } else { x - y };
            let (nw, na) = (cuenta(&|i| de(gana[i], adulto[i]) > 0) as f64, cuenta(&|i| de(adulto[i], gana[i]) > 0) as f64);
            if nw != 0.0 { for (i, c) in constraints.iter_mut().enumerate() {
                let (a, w) = (de(adulto[i], gana[i]), de(gana[i], adulto[i]));
                let mut p = step * c.plasticity;
                if a > 0 {
                    if por_marcas { p *= if multi { adulto[i] - gana[i] } else { a } as f64 }
                    c.ranking -= p * fma(c.ranking, leak, 1.0) / na;
                    *changed = true;
                }
                if w > 0 {   // con «Weighted all» pueden cumplirse las dos, y el paso ya viene multiplicado
                    if por_marcas { p *= if multi { gana[i] - adulto[i] } else { w } as f64 }
                    c.ranking += p * fma(-c.ranking, leak, 1.0) / nw;
                    *changed = true;
                }
            } }
        }
        Regla::EDCD | Regla::EDCD_WITH_VACATION => {
            let Some(pivote) = index.iter().find(|i| adulto[u(**i)] < gana[u(**i)]) else { return Ok(false) };
            let pivotRanking = constraints[u(*pivote)].ranking;
            if updateRule == Regla::EDCD_WITH_VACATION {
                let bajan = cuenta(&|i| adulto[i] > gana[i] && constraints[i].ranking >= pivotRanking);
                if bajan > 0 { for c in constraints.iter_mut() { if c.ranking < pivotRanking { c.ranking = fma(-(bajan as f64 * step), c.plasticity, c.ranking); *changed = true } } }
            }
            for i in index.iter() {
                let i = u(*i);
                if adulto[i] > gana[i] && constraints[i].ranking >= pivotRanking { constraints[i].ranking = fma(-1.0, step * constraints[i].plasticity, pivotRanking); *changed = true }
            }
        }
        Regla::DEMOTION_ONLY => {
            if let Some(i) = busca(constraints)? { constraints[i].ranking -= step * constraints[i].plasticity; *changed = true }
        }
        Regla::WEIGHTED_ALL_UP_HIGHEST_DOWN | Regla::WEIGHTED_ALL_UP_HIGHEST_DOWN_2012 => {
            let numberOfUp = cuenta(&|i| gana[i] > adulto[i]);
            if numberOfUp > 0 {
                let entre = if updateRule == Regla::WEIGHTED_ALL_UP_HIGHEST_DOWN { numberOfUp } else { numberOfUp + 1 } as f64;
                for (i, c) in constraints.iter_mut().enumerate() { if gana[i] > adulto[i] { c.ranking += paso(c, gana[i] - adulto[i]) * fma(-c.ranking, leak, 1.0) / entre; *changed = true } }
                if let Some(i) = busca(constraints)? {
                    let p = paso(&constraints[i], gana[i] - adulto[i]);   // Praat multiplica aquí por una diferencia negativa: con pesos, sube
                    baja_sin(&mut constraints[i], p, leak);
                    *changed = true;
                }
            }
        }
        Regla::WEIGHTED_ALL_UP_HIGH_DOWN | Regla::WEIGHTED_ALL_UP_HIGH_DOWN_2012 => {
            let (mut numberOfDown, mut numberOfUp, mut ultima) = (0, 0, 0);
            for (k, i) in index.iter().enumerate() {
                let (a, w) = (adulto[u(*i)], gana[u(*i)]);
                if a < w { numberOfUp += 1 } else if a > w && numberOfUp == 0 { numberOfDown += 1; ultima = k + 1 }
            }
            if a_parar && numberOfDown == 0 { return Ok(false) }
            if numberOfUp > 0 {
                let entre = numberOfUp as f64 + if updateRule == Regla::WEIGHTED_ALL_UP_HIGH_DOWN { 0.0 } else { 1.0 };
                for (k, i) in index.iter().enumerate() {
                    let i = u(*i);
                    let c = &mut constraints[i];
                    require(!c.tiedToTheRight, || "Demotion-only learning cannot handle tied constraints.".into())?;
                    let (a, w) = (adulto[i], gana[i]);
                    if a < w { c.ranking += paso(c, w - a) * fma(-c.ranking, leak, 1.0) * numberOfDown as f64 / entre }
                    else if a > w && k < ultima { let p = paso(c, a - w); baja_sin(c, p, leak) }
                }
                *changed = true;
            }
        }
        _ => {}
    }
    Ok(true)
}
/// La restricción más alta que viola la forma adulta y no la del aprendiz.
fn culpable(constraints: &[OTGrammarConstraint], index: &[integer], gana: &[integer], adulto: &[integer]) -> R<usize> {
    for i in index {
        let i = u(*i);
        require(!constraints[i].tiedToTheRight, || "Demotion-only learning cannot handle tied constraints.".into())?;
        require(adulto[i] >= gana[i], || "Demotion-only learning step: Adult form wins! Should never happen.".into())?;
        if adulto[i] > gana[i] { return Ok(i) }
    }
    throw("Adult form equals correct candidate.")
}
/// Los ajustes de aprendizaje comunes, en el orden del formulario.
#[derive(Clone, Copy)]
pub(super) struct Aprendizaje { pub evaluationNoise: f64, pub updateRule: Regla, pub plasticity: f64, pub relativePlasticityNoise: f64, pub honourLocalRankings: bool, pub numberOfChews: integer, pub warnIfStalled: bool }
/// Devuelve si la gramática ha cambiado. `numberOfChews` no se usa.
fn aprende_uno(me: &mut OTGrammar, input: &str, adultOutput: &str, a: Aprendizaje, newDisharmonies: bool) -> R<bool> {
    let mut changed = false;
    let r = (|| {
        if newDisharmonies { OTGrammar_newDisharmonies(me, a.evaluationNoise)? }
        let itab = OTGrammar_getTableau(me, input)?;
        let iwinner = OTGrammar_getWinner(me, itab);
        let candidates = &me.tableaus[u(itab)].candidates;
        if txt(&candidates[u(iwinner)].output) == adultOutput { return Ok(()) }
        let Some(iadult) = candidates.iter().position(|c| txt(&c.output) == adultOutput) else { return throw(format!("Cannot generate adult output \"{adultOutput}\".")) };
        OTGrammar_modifyRankings(me, itab, iwinner, iadult as integer + 1, a.updateRule, a.honourLocalRankings, a.plasticity, a.relativePlasticityNoise, a.warnIfStalled, &mut changed)
    })();
    r.context(|| format!("{}: not learned from input \"{input}\" and adult output \"{adultOutput}\".", messageName(me)))?;
    Ok(changed)
}
fn aprende(me: &mut OTGrammar, inputs: &Strings, outputs: &Strings, a: Aprendizaje) -> R<()> {
    let r = (|| {
        require(outputs.numberOfStrings == inputs.numberOfStrings, || "Numbers of strings in input and output should be equal.".into())?;
        for (i, o) in inputs.strings.iter().zip(&outputs.strings) { for _ in 0..a.numberOfChews { aprende_uno(me, txt(i), txt(o), a, true)?; } }
        Ok(())
    })();
    r.context(|| format!("{}: not learned from {} (inputs) and {} (outputs).", messageName(me), messageName(inputs), messageName(outputs)))
}
/// Los ajustes de la plasticidad decreciente.
#[derive(Clone, Copy)]
pub(super) struct Decrece { pub replicationsPerPlasticity: integer, pub plasticityDecrement: f64, pub numberOfPlasticities: integer }
pub(super) fn solo_procesados<T>(r: R<T>, idatum: integer, d: Decrece, texto: impl FnOnce() -> String) -> R<T> {
    let r = if idatum > 1 { r.context(|| format!("Only {} input-output pairs out of {} were processed.", idatum - 1, d.numberOfPlasticities * d.replicationsPerPlasticity)) } else { r };
    r.context(texto)
}
pub fn PairDistribution_peekPair(me: &PairDistribution) -> R<(&str, &str)> {
    let r = (|| {
        require(!me.pairs.at.is_empty(), || "No candidates.".into())?;
        let mut total = Largo::from(0.0);
        for p in &me.pairs.at { total += Largo::from(p.weight) }
        let i = loop {
            let rand = NUMrandomUniform(0.0, total.f64());
            let mut suma = Largo::from(0.0);
            if let Some(i) = me.pairs.at.iter().position(|p| { suma += Largo::from(p.weight); suma >= rand }) { break i }
        };
        let p = &me.pairs.at[i];
        match (&p.string1, &p.string2) { (Some(a), Some(b)) => Ok((&a[..], &b[..])), _ => throw(format!("No string in probability pair {}.", i + 1)) }
    })();
    r.context(|| format!("{}: pair not peeked.", messageName(me)))
}
fn aprende_pares(me: &mut OTGrammar, thee: &PairDistribution, mut a: Aprendizaje, d: Decrece) -> R<()> {
    let mut idatum = 0;
    let numberOfData = d.numberOfPlasticities * d.replicationsPerPlasticity;
    let r = (|| {
        let _monitor = Monitor::nuevo("Learning with full knowledge...")?;
        for _ in 0..d.numberOfPlasticities {
            for _ in 0..d.replicationsPerPlasticity {
                let (input, output) = PairDistribution_peekPair(thee)?;
                idatum += 1;
                dibuja_rankings(idatum, numberOfData, 1.0, me.constraints.iter().map(|c| c.ranking), |_| ((50.0, 150.0), 14.0));
                Monitor::avisa(idatum as f64 / numberOfData as f64,
                    &format!("Processing input-output pair {idatum} out of {numberOfData}: {input} -> {output}"))?;
                for _ in 0..a.numberOfChews { aprende_uno(me, input, output, a, true)?; }
            }
            a.plasticity *= d.plasticityDecrement;
        }
        Ok(())
    })();
    solo_procesados(r, idatum, d, || format!("{}: did not complete learning from {}.", messageName(me), messageName(thee)))
}
pub fn OTGrammar_reset(me: &mut OTGrammar, ranking: f64) -> R<()> { for c in &mut me.constraints { c.ranking = ranking; c.disharmony = ranking } OTGrammar_sort(me) }
pub fn OTGrammar_resetToRandomRanking(me: &mut OTGrammar, mean: f64, standardDeviation: f64) -> R<()> {
    for i in &me.index { let r = NUMrandomGauss(mean, standardDeviation); let c = &mut me.constraints[u(*i)]; c.ranking = r; c.disharmony = r }
    OTGrammar_sort(me)
}
pub fn OTGrammar_resetToRandomTotalRanking(me: &mut OTGrammar, maximumRanking: f64, rankingDistance: f64) -> R<()> {
    for c in &mut me.constraints { c.ranking = 0.0 }
    OTGrammar_newDisharmonies(me, 1.0)?;
    for (k, i) in me.index.iter().enumerate() { let c = &mut me.constraints[u(*i)]; c.ranking = fma(-(k as f64), rankingDistance, maximumRanking); c.disharmony = c.ranking }
    OTGrammar_sort(me)
}
fn hay_restriccion(me: &OTGrammar, constraint: integer) -> R<()> { require(constraint > 0 && constraint <= me.numberOfConstraints, || format!("There is no constraint with number {constraint}.")) }
pub fn OTGrammar_setRanking(me: &mut OTGrammar, constraint: integer, ranking: f64, disharmony: f64) -> R<()> {
    hay_restriccion(me, constraint).context(|| format!("{}: ranking of constraint {constraint} not set.", messageName(me)))?;
    let c = &mut me.constraints[u(constraint)];
    c.ranking = ranking;
    c.disharmony = disharmony;
    OTGrammar_sort(me)
}
pub fn OTGrammar_setConstraintPlasticity(me: &mut OTGrammar, constraint: integer, plasticity: f64) -> R<()> {
    hay_restriccion(me, constraint).context(|| format!("{}: plasticity of constraint {constraint} not set.", messageName(me)))?;
    me.constraints[u(constraint)].plasticity = plasticity;
    Ok(())
}
/// OTGrammar_save y OTGrammar_restore: la jerarquía sin nombres ni plasticidades.
struct Guardado { index: Vec<integer>, filas: Vec<(f64, f64, bool, bool)> }
fn OTGrammar_save(me: &OTGrammar) -> Guardado { Guardado { index: me.index.clone(), filas: me.constraints.iter().map(|c| (c.ranking, c.disharmony, c.tiedToTheLeft, c.tiedToTheRight)).collect() } }
fn OTGrammar_restore(me: &mut OTGrammar, g: &Guardado) {
    me.index.clone_from(&g.index);
    for (c, f) in me.constraints.iter_mut().zip(&g.filas) { (c.ranking, c.disharmony, c.tiedToTheLeft, c.tiedToTheRight) = *f }
}
fn misma_salida(me: &OTGrammar, itab: integer, i: integer, j: integer) -> bool { let c = &me.tableaus[u(itab)].candidates; txt(&c[u(i)].output) == txt(&c[u(j)].output) }
fn aprende_uno_parcial(me: &mut OTGrammar, partialAdultOutput: &str, a: Aprendizaje) -> R<()> {
    let r = (|| {
        OTGrammar_newDisharmonies(me, a.evaluationNoise)?;
        let guardado = (a.numberOfChews > 1 && a.updateRule == Regla::EDCD).then(|| OTGrammar_save(me));
        for _ in 0..a.numberOfChews {
            let (t, c) = OTGrammar_getInterpretiveParse(me, partialAdultOutput)?;
            let (input, output) = (txt(&me.tableaus[u(t)].input).to_string(), txt(&me.tableaus[u(t)].candidates[u(c)].output).to_string());
            if !aprende_uno(me, &input, &output, a, false)? { return Ok(()) }
        }
        if let Some(g) = guardado {
            // Tras tantas vueltas, ¿es correcto lo aprendido? Si no, se vuelve atrás.
            let (t, c) = OTGrammar_getInterpretiveParse(me, partialAdultOutput)?;
            let w = OTGrammar_getWinner(me, t);
            if !misma_salida(me, t, w, c) { OTGrammar_restore(me, &g) }
        }
        Ok(())
    })();
    r.context(|| format!("{}: not learned from partial adult output \"{partialAdultOutput}\".", messageName(me)))
}
/// Las tres variantes: producción virtual con otro sorteo, comparar solo la salida parcial, e intentos de dar con la forma correcta.
#[derive(Clone, Copy)]
struct Remuestreo { pub resampleForVirtualProduction: bool, pub compareOnlyPartialOutput: bool, pub resampleForCorrectForm: integer }
fn OTGrammar_learnOneFromPartialOutput_opt(me: &mut OTGrammar, partialAdultOutput: &str, ipartialAdultOutput: integer, a: Aprendizaje, m: Remuestreo) -> R<()> {
    let vale = |me: &OTGrammar, t: integer, w: integer, correcto: integer| if m.compareOnlyPartialOutput { txt(&me.tableaus[u(t)].candidates[u(w)].output).contains(partialAdultOutput) } else { misma_salida(me, t, w, correcto) };
    let r = (|| {
        OTGrammar_newDisharmonies(me, a.evaluationNoise)?;
        let guardado = (a.numberOfChews > 1 && a.updateRule == Regla::EDCD).then(|| OTGrammar_save(me));
        for _ in 0..a.numberOfChews {
            let (t, correcto) = OTGrammar_getInterpretiveParse_opt(me, ipartialAdultOutput)?;
            let mut c = correcto;
            if m.resampleForVirtualProduction { OTGrammar_newDisharmonies(me, a.evaluationNoise)? }
            let iwinner = OTGrammar_getWinner(me, t);
            if vale(me, t, iwinner, correcto) { return Ok(()) }
            if m.resampleForCorrectForm != 0 {
                let mut hallado = false;
                for _ in 0..m.resampleForCorrectForm {
                    OTGrammar_newDisharmonies(me, a.evaluationNoise)?;
                    let iwinner2 = OTGrammar_getWinner(me, t);
                    if vale(me, t, iwinner2, correcto) { c = iwinner2; hallado = true; break }
                }
                if !hallado { return Ok(()) }
            }
            let mut changed = false;
            OTGrammar_modifyRankings(me, t, iwinner, c, a.updateRule, a.honourLocalRankings, a.plasticity, a.relativePlasticityNoise, a.warnIfStalled, &mut changed)?;
            if !changed { return Ok(()) }
        }
        if let Some(g) = guardado {
            let (t, c) = OTGrammar_getInterpretiveParse_opt(me, ipartialAdultOutput)?;
            let w = OTGrammar_getWinner(me, t);
            if !misma_salida(me, t, w, c) { OTGrammar_restore(me, &g) }
        }
        Ok(())
    })();
    r.context(|| format!("{}: not learned from partial adult output {partialAdultOutput}.", messageName(me)))
}
// ---------- historia: vale para OTGrammar y OTMulti, que tienen las mismas restricciones (nombre, posición, disarmonía)
pub(super) type FilaHistoria<'a> = (Option<&'a str>, f64, f64);
pub(super) fn createHistory(restricciones: &[FilaHistoria], storeHistoryEvery: integer, numberOfData: integer) -> R<OTHistory> {
    let mut thee = OTHistory { base: TableOfReal_create(2 + numberOfData / storeHistoryEvery * 2, 1 + restricciones.len() as integer)? };
    TableOfReal_setColumnLabel(&mut thee, 1, Some("Datum"));
    TableOfReal_setRowLabel(&mut thee, 1, Some("Initial state"));
    for (i, (nombre, ranking, _)) in restricciones.iter().enumerate() {
        TableOfReal_setColumnLabel(&mut thee, i as integer + 2, *nombre);
        thee.data[(1, i + 2)] = *ranking;
    }
    Ok(thee)
}
pub(super) fn updateHistory(restricciones: &[FilaHistoria], thee: &mut OTHistory, storeHistoryEvery: integer, datumNumber: integer, input: &str) {
    if datumNumber % storeHistoryEvery != 0 { return }
    let rowNumber = 2 * datumNumber / storeHistoryEvery;
    TableOfReal_setRowLabel(thee, rowNumber, Some(input));
    let r = rowNumber as usize;
    thee.data[(r, 1)] = datumNumber as f64;
    thee.data[(r + 1, 1)] = datumNumber as f64;
    for (i, (_, ranking, disharmony)) in restricciones.iter().enumerate() { thee.data[(r, i + 2)] = *disharmony; thee.data[(r + 1, i + 2)] = *ranking }
}
pub(super) fn finalizeHistory(restricciones: &[FilaHistoria], thee: &mut OTHistory, datumNumber: integer) {
    let n = thee.numberOfRows;
    TableOfReal_setRowLabel(thee, n, Some("Final state"));
    thee.data[(n as usize, 1)] = datumNumber as f64;
    for (i, (_, ranking, _)) in restricciones.iter().enumerate() { thee.data[(n as usize, i + 2)] = *ranking }
}
fn estado(me: &OTGrammar) -> Vec<FilaHistoria<'_>> { me.constraints.iter().map(|c| (c.name.as_deref(), c.ranking, c.disharmony)).collect() }
/// Praat entrega la historia aunque haya un error a mitad: por eso va en un argumento aparte.
fn aprende_parciales(me: &mut OTGrammar, partialOutputs: &Strings, a: Aprendizaje, storeHistoryEvery: integer, history: &mut Option<OTHistory>) -> R<()> {
    let r = (|| {
        if storeHistoryEvery != 0 { *history = Some(createHistory(&estado(me), storeHistoryEvery, partialOutputs.numberOfStrings).context(|| format!("{}: history not created.", messageName(me)))?) }
        for (i, s) in partialOutputs.strings.iter().enumerate() {
            let r = aprende_uno_parcial(me, txt(s), a);
            if let Some(h) = history { updateHistory(&estado(me), h, storeHistoryEvery, i as integer + 1, txt(s)) }
            r?;
        }
        if let Some(h) = history { finalizeHistory(&estado(me), h, partialOutputs.numberOfStrings) }
        Ok(())
    })();
    r.context(|| format!("{}: not learned from partial outputs {}.", messageName(me), messageName(partialOutputs)))
}
fn OTGrammar_opt_deleteOutputMatching(me: &mut OTGrammar) { for c in me.tableaus.iter_mut().flat_map(|t| &mut t.candidates) { c.numberOfPotentialPartialOutputsMatching = 0; c.partialOutputMatches.clear() } }
fn OTGrammar_Distributions_opt_createOutputMatching(me: &mut OTGrammar, thee: &Distributions, columnNumber: integer) -> R<()> {
    let r = (|| {
        require(columnNumber <= thee.numberOfColumns, || format!("No column {columnNumber} in Distributions."))?;
        require(thee.numberOfRows >= 1, || "No candidates in Distributions.".into())?;
        for c in me.tableaus.iter_mut().flat_map(|t| &mut t.candidates) { c.numberOfPotentialPartialOutputsMatching = thee.numberOfRows; c.partialOutputMatches = vec![false; thee.numberOfRows as usize] }
        for i in 0..thee.numberOfRows as usize {
            if thee.data[(i + 1, columnNumber as usize)] > 0.0 {
                let partialOutput = txt(&thee.rowLabels[i]);
                let mut found = false;
                for c in me.tableaus.iter_mut().flat_map(|t| &mut t.candidates) { if txt(&c.output).contains(partialOutput) { found = true; c.partialOutputMatches[i] = true } }
                require(found, || format!("The partial output \"{partialOutput}\" does not match any candidate for any input form."))?;
            }
        }
        Ok(())
    })();
    if r.is_err() { OTGrammar_opt_deleteOutputMatching(me) }
    r
}
/// Fila elegida al azar por los pesos de una columna.
pub fn Distributions_peek(me: &Distributions, column: integer) -> R<integer> {
    require(column >= 1, || format!("{}: the specified column number is {column}, but should be at least 1.", messageName(me)))?;
    require(column <= me.numberOfColumns, || format!("{}: the specified column number is {column}, but should be at most my number of columns ({}).", messageName(me), me.numberOfColumns))?;
    require(me.numberOfRows >= 1, || format!("{}: I have no candidates.", messageName(me)))?;
    let c = column as usize;
    let mut total = Largo::from(0.0);
    for i in 1..=me.data.nrow { total += Largo::from(me.data[(i, c)]) }
    require(!(total <= 0.0), || format!("{}: the total weight of column {column} is not positive.", messageName(me)))?;
    let i = loop {
        let rand = NUMrandomUniform(0.0, total.f64());
        let mut suma = Largo::from(0.0);
        if let Some(i) = (1..=me.data.nrow).find(|i| { suma += Largo::from(me.data[(*i, c)]); suma >= rand }) { break i }
    };
    require(me.rowLabels[i - 1].is_some(), || format!("{}: no string in row {i}.", messageName(me)))?;
    Ok(i as integer)
}
#[allow(clippy::too_many_arguments)]
fn aprende_distribucion(me: &mut OTGrammar, thee: &Distributions, columnNumber: integer, mut a: Aprendizaje, d: Decrece, storeHistoryEvery: integer, history: &mut Option<OTHistory>, m: Remuestreo) -> R<()> {
    let mut idatum = 0;
    let numberOfData = d.numberOfPlasticities * d.replicationsPerPlasticity;
    let r = (|| {
        OTGrammar_Distributions_opt_createOutputMatching(me, thee, columnNumber)?;
        let _monitor = Monitor::nuevo("Learning with limited knowledge...")?;
        if storeHistoryEvery != 0 { *history = Some(createHistory(&estado(me), storeHistoryEvery, numberOfData).context(|| format!("{}: history not created.", messageName(me)))?) }
        for _ in 0..d.numberOfPlasticities {
            for _ in 0..d.replicationsPerPlasticity {
                let i = Distributions_peek(thee, columnNumber)?;
                let partialOutput = txt(&thee.rowLabels[u(i)]);
                idatum += 1;
                dibuja_rankings(idatum, numberOfData, 10.0, me.constraints.iter().map(|c| c.ranking), |_| ((50.0, 150.0), 14.0));
                Monitor::avisa(idatum as f64 / numberOfData as f64,
                    &format!("Processing partial output {idatum} out of {numberOfData}: {partialOutput}"))?;
                let r = OTGrammar_learnOneFromPartialOutput_opt(me, partialOutput, i, a, m);
                if let Some(h) = history { updateHistory(&estado(me), h, storeHistoryEvery, idatum, partialOutput) }
                r?;
            }
            a.plasticity *= d.plasticityDecrement;
        }
        if let Some(h) = history { finalizeHistory(&estado(me), h, numberOfData) }
        Ok(())
    })();
    OTGrammar_opt_deleteOutputMatching(me);
    solo_procesados(r, idatum, d, || format!("{} & {}: not learned from partial outputs.", messageName(me), messageName(thee)))
}
pub fn OTGrammar_PairDistribution_getFractionCorrect(me: &mut OTGrammar, thee: &PairDistribution, evaluationNoise: f64, numberOfInputs: integer) -> R<f64> {
    let r = (|| {
        let mut bien = 0;
        for _ in 0..numberOfInputs {
            let (input, adultOutput) = PairDistribution_peekPair(thee)?;
            OTGrammar_newDisharmonies(me, evaluationNoise)?;
            let t = OTGrammar_getTableau(me, input)?;
            let w = OTGrammar_getWinner(me, t);
            if txt(&me.tableaus[u(t)].candidates[u(w)].output) == adultOutput { bien += 1 }
        }
        Ok(bien as f64 / numberOfInputs as f64)
    })();
    r.context(|| format!("{} & {}: fraction correct not computed.", messageName(me), messageName(thee)))
}
pub fn OTGrammar_PairDistribution_getMinimumNumberCorrect(me: &mut OTGrammar, thee: &PairDistribution, evaluationNoise: f64, numberOfReplications: integer) -> R<integer> {
    let r = (|| {
        let mut minimo = numberOfReplications;
        for p in thee.pairs.at.iter().filter(|p| p.weight > 0.0) {
            let t = OTGrammar_getTableau(me, txt(&p.string1))?;
            let mut bien = 0;
            for _ in 0..numberOfReplications {
                OTGrammar_newDisharmonies(me, evaluationNoise)?;
                let w = OTGrammar_getWinner(me, t);
                if me.tableaus[u(t)].candidates[u(w)].output == p.string2 { bien += 1 }
            }
            minimo = minimo.min(bien);
        }
        Ok(minimo)
    })();
    r.context(|| format!("{} & {}: minimum number correct not computed.", messageName(me), messageName(thee)))
}
pub fn OTGrammar_Distributions_getFractionCorrect(me: &mut OTGrammar, thee: &Distributions, columnNumber: integer, evaluationNoise: f64, numberOfInputs: integer) -> R<f64> {
    let r = (|| {
        let mut bien = 0;
        OTGrammar_Distributions_opt_createOutputMatching(me, thee, columnNumber)?;
        for _ in 0..numberOfInputs {
            let i = Distributions_peek(thee, columnNumber)?;
            OTGrammar_newDisharmonies(me, evaluationNoise)?;
            let (t, c) = OTGrammar_getInterpretiveParse_opt(me, i)?;
            let w = OTGrammar_getWinner(me, t);
            if misma_salida(me, t, w, c) { bien += 1 }
        }
        OTGrammar_opt_deleteOutputMatching(me);
        Ok(bien as f64 / numberOfInputs as f64)
    })();
    r.context(|| format!("{} & {}: fraction correct not computed.", messageName(me), messageName(thee)))
}
pub fn OTGrammar_removeConstraint(me: &mut OTGrammar, constraintName: &str) -> R<()> {
    let r = (|| {
        require(me.numberOfConstraints > 1, || "Cannot remove last remaining constraint.".into())?;
        let Some(quita) = me.constraints.iter().position(|c| txt(&c.name) == constraintName) else { return throw("No such constraint.") };
        let removed = quita as integer + 1;
        me.constraints.remove(quita);
        me.numberOfConstraints -= 1;
        me.fixedRankings.retain(|f| f.higher != removed && f.lower != removed);
        me.numberOfFixedRankings = me.fixedRankings.len() as integer;
        for f in &mut me.fixedRankings { for x in [&mut f.higher, &mut f.lower] { if *x > removed { *x -= 1 } } }
        for c in me.tableaus.iter_mut().flat_map(|t| &mut t.candidates) { c.marks.remove(quita); c.numberOfConstraints -= 1 }
        me.index = (1..=me.numberOfConstraints).collect();
        OTGrammar_sort(me)
    })();
    r.context(|| format!("{}: constraint \"{constraintName}\" not removed.", messageName(me)))
}
fn OTGrammarTableau_removeCandidate_unstripped(me: &mut OTGrammarTableau, candidateNumber: integer) { me.candidates.remove(u(candidateNumber)); me.numberOfCandidates -= 1 }
fn OTGrammarTableau_isHarmonicallyBounded(me: &OTGrammarTableau, icand: usize, jcand: usize) -> bool {
    let (i, j) = (&me.candidates[icand].marks, &me.candidates[jcand].marks);
    icand != jcand && i.iter().zip(j).all(|(a, b)| a >= b) && i != j
}
fn OTGrammarTableau_candidateIsPossibleWinner(me: &mut OTGrammar, itab: integer, icand: integer) -> R<bool> {
    let g = OTGrammar_save(me);
    let t = &me.tableaus[u(itab)];
    let (input, output) = (txt(&t.input).to_string(), txt(&t.candidates[u(icand)].output).to_string());
    let a = Aprendizaje { evaluationNoise: 1e-3, updateRule: Regla::EDCD, honourLocalRankings: false, plasticity: 1.0, relativePlasticityNoise: 0.0, numberOfChews: 1, warnIfStalled: true };
    let r = (|| {
        OTGrammar_reset(me, 100.0)?;
        loop {
            if !aprende_uno(me, &input, &output, a, true)? { return Ok(true) }
            let mut previousStratum = 101.0;
            OTGrammar_newDisharmonies(me, 0.0)?;
            for i in &me.index {
                let stratum = me.constraints[u(*i)].ranking;
                if stratum < previousStratum {
                    if stratum < previousStratum - 1.0 { return Ok(false) }   // ha quedado vacío un estrato
                    previousStratum = stratum;
                }
            }
        }
    })();
    OTGrammar_restore(me, &g);
    r
}
pub fn OTGrammar_removeHarmonicallyBoundedCandidates(me: &mut OTGrammar, singly: bool) -> R<()> {
    for t in &mut me.tableaus {
        for icand in (1..=t.numberOfCandidates).rev() {
            if (0..t.candidates.len()).any(|j| OTGrammarTableau_isHarmonicallyBounded(t, u(icand), j)) { OTGrammarTableau_removeCandidate_unstripped(t, icand) }
        }
    }
    let r = (|| {
        if !singly { for itab in 1..=me.numberOfTableaus { for icand in (1..=me.tableaus[u(itab)].numberOfCandidates).rev() {
            if !OTGrammarTableau_candidateIsPossibleWinner(me, itab, icand)? { OTGrammarTableau_removeCandidate_unstripped(&mut me.tableaus[u(itab)], icand) }
        } } }
        Ok(())
    })();
    r.context(|| format!("{}: not all harmonically bounded candidates were removed.", messageName(me)))
}
/// Parejas de candidatos con las mismas marcas, desde 0.
fn indistinguibles(me: &OTGrammarTableau) -> Vec<(usize, usize)> {
    let n = me.candidates.len();
    (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).filter(|(i, j)| me.candidates[*i].marks == me.candidates[*j].marks).collect()
}
pub fn OTGrammar_areAllOutputsDistinguishable(me: &OTGrammar) -> bool { me.tableaus.iter().all(|t| indistinguibles(t).is_empty()) }
pub fn OTGrammar_tabulateEquivalentPairs(me: &OTGrammar) -> Table {
    let nombres: Vec<&str> = ["tableau", "Tableau", "candi", "Candi", "candj", "Candj"].into_iter().chain(me.constraints.iter().map(|c| txt(&c.name))).collect();
    let mut thee = Table_createWithColumnNames(0, &nombres);
    for (itab, t) in me.tableaus.iter().enumerate() {
        for (i, j) in indistinguibles(t) {
            Table_appendRow(&mut thee);
            let fila = thee.rows.at.len() as integer;
            let mut textos = vec![(itab + 1).to_string(), txt(&t.input).into(), (i + 1).to_string(), txt(&t.candidates[i].output).into(), (j + 1).to_string(), txt(&t.candidates[j].output).into()];
            textos.extend(t.candidates[i].marks.iter().map(|m| m.to_string()));
            for (k, x) in textos.iter().enumerate() { Table_setStringValue(&mut thee, fila, k as integer + 1, x) }
        }
    }
    thee
}
/// Prueba (hasta 40 vueltas) si alguna jerarquía con las posiciones fijadas da todos los pares.
fn aprendible(me: &mut OTGrammar, thee: &PairDistribution) -> R<bool> {
    let evaluationNoise = 1e-9;
    let a = Aprendizaje { evaluationNoise, updateRule: Regla::EDCD, honourLocalRankings: true, plasticity: 1.0, relativePlasticityNoise: 0.0, numberOfChews: 1, warnIfStalled: true };
    if se_contradicen(me) { return Ok(false) }
    for _ in 0..40 {
        let mut changed = false;
        OTGrammar_honourLocalRankings(me, 1.0, 0.0, &mut changed)?;
        OTGrammar_newDisharmonies(me, evaluationNoise)?;
        for p in thee.pairs.at.iter().filter(|p| p.weight > 0.0) {
            if aprende_uno(me, txt(&p.string1), txt(&p.string2), a, false)? { OTGrammar_newDisharmonies(me, evaluationNoise)?; changed = true }
        }
        if !changed { return Ok(true) }
    }
    Ok(false)
}

fn avisa_ranking(me: &OTGrammar, ipair: integer, npair: integer, mayor: integer, menor: integer) -> R<()> {
    progreso::avisa(ipair as f64 / npair as f64, &format!("{}/{npair}: Trying ranking {} >> {}",
        ipair + 1, txt(&me.constraints[u(mayor)].name), txt(&me.constraints[u(menor)].name)))
}
/// Lo que Praat escribe en la ventana de información se añade a `info`, también si hay error.
pub fn OTGrammar_PairDistribution_listObligatoryRankings(me: &mut OTGrammar, thee: &PairDistribution, info: &mut String) -> R<()> {
    let (numero, fijadas_) = (me.numberOfFixedRankings, me.fixedRankings.clone());
    let g = OTGrammar_save(me);
    let n = me.numberOfConstraints;
    let nombre = |me: &OTGrammar, i: integer| txt(&me.constraints[u(i)].name).to_string();
    let r = (|| {
        me.fixedRankings.resize(numero as usize + 2, Default::default());
        OTGrammar_reset(me, 100.0)?;
        if !aprendible(me, thee)? { info.push_str("There are no total rankings that generate these input-output pairs.\n"); return throw("") }
        me.numberOfFixedRankings += 1;
        let mut obligatory = vec![vec![false; n as usize + 1]; n as usize + 1];
        let pon = |me: &mut OTGrammar, k: integer, higher: integer, lower: integer| me.fixedRankings[(numero + k) as usize - 1] = OTGrammarFixedRanking { higher, lower };
        let progreso = Progreso::nuevo("Finding obligatory rankings.")?;
        let (mut ipair, mut npair) = (0, n * (n - 1));
        for icons in 1..=n { for jcons in 1..=n { if icons != jcons {
            pon(me, 1, icons, jcons);
            OTGrammar_reset(me, 100.0)?;
            avisa_ranking(me, ipair, npair, icons, jcons)?;
            ipair += 1;
            if !aprendible(me, thee)? { obligatory[jcons as usize][icons as usize] = true; info.push_str(&format!("{} >> {}\n", nombre(me, jcons), nombre(me, icons))) }
        } } }
        me.numberOfFixedRankings += 1;
        progreso::avisa(0.0, "")?;
        npair *= npair;
        let ob = |a: integer, b: integer| obligatory[a as usize][b as usize];
        let mut list: Vec<[integer; 4]> = Vec::new();   // hi1, lo1, hi2, lo2
        for icons in 1..=n { for jcons in 1..=n { if icons != jcons && !ob(jcons, icons) {
            pon(me, 1, icons, jcons);
            for kcons in icons..=n { for lcons in 1..=n { if kcons != lcons && !ob(lcons, kcons) {
                if icons == kcons && jcons >= lcons || icons == lcons && jcons == kcons || jcons == kcons && ob(lcons, icons) || icons == lcons && ob(jcons, kcons) || ob(lcons, icons) && ob(jcons, kcons) { continue }
                pon(me, 2, kcons, lcons);
                OTGrammar_reset(me, 100.0)?;
                progreso::avisa(ipair as f64 / npair as f64, &format!("{}/{npair}", ipair + 1))?;
                ipair += 1;
                if !aprendible(me, thee)? { list.push([jcons, icons, lcons, kcons]) }
            } } }
        } } }
        progreso::avisa(1.0, "")?;
        let quita = |list: &mut Vec<[integer; 4]>, sobra: &dyn Fn(&[integer; 4], &[integer; 4]) -> bool| {
            while let Some(j) = (0..list.len()).find_map(|i| (0..list.len()).find(|j| i != *j && sobra(&list[i], &list[*j]))) { list.remove(j); }
        };
        quita(&mut list, &|[ahi1, alo1, ahi2, alo2], [bhi1, blo1, bhi2, blo2]| {
            let (alto, bajo) = (|a: &integer, b: &integer| a == b || ob(*b, *a), |a: &integer, b: &integer| a == b || ob(*a, *b));
            alto(ahi1, bhi1) && alto(ahi2, bhi2) && bajo(alo1, blo1) && bajo(alo2, blo2) || alto(ahi1, bhi2) && alto(ahi2, bhi1) && bajo(alo1, blo2) && bajo(alo2, blo1)
        });
        quita(&mut list, &|[ahi1, alo1, ahi2, alo2], [bhi1, blo1, bhi2, blo2]| {
            ahi1 == bhi1 && alo1 == blo1 && ahi2 == bhi2 && blo2 == bhi1 && alo2 == alo1 || ahi1 == bhi2 && alo1 == blo2 && ahi2 == bhi1 && blo1 == bhi2 && alo2 == alo1
                || ahi2 == bhi1 && alo2 == blo1 && ahi1 == bhi2 && blo2 == bhi1 && alo1 == alo2 || ahi2 == bhi2 && alo2 == blo2 && ahi1 == bhi1 && blo1 == bhi2 && alo1 == alo2
        });
        for [hi1, lo1, hi2, lo2] in list { info.push_str(&format!("{} >> {} OR {} >> {}\n", nombre(me, hi1), nombre(me, lo1), nombre(me, hi2), nombre(me, lo2))) }
        drop(progreso);
        Ok(())
    })();
    me.numberOfFixedRankings = numero;
    me.fixedRankings = fijadas_;
    OTGrammar_restore(me, &g);
    r.map_err(|e| { let t = format!("{}: obligatory rankings not listed.", messageName(me)); MelderError(if e.0.is_empty() { t } else { format!("{}\n{t}", e.0) }) })
}
pub fn OTGrammar_Distributions_listObligatoryRankings(me: &mut OTGrammar, thee: &Distributions, columnNumber: integer, info: &mut String) -> R<()> {
    let g = OTGrammar_save(me);
    me.numberOfFixedRankings += 1;
    me.fixedRankings.push(Default::default());
    let a = Aprendizaje { evaluationNoise: 1e-9, updateRule: Regla::EDCD, honourLocalRankings: true, plasticity: 1.0, relativePlasticityNoise: 0.0, numberOfChews: 1, warnIfStalled: true };
    let r = (|| {
        let _progreso = Progreso::nuevo("Finding obligatory rankings.")?;
        let npair = me.numberOfConstraints * (me.numberOfConstraints - 1);
        let mut ipair = 0;
        for icons in 1..=me.numberOfConstraints { for jcons in 1..=me.numberOfConstraints { if icons != jcons {
            *me.fixedRankings.last_mut().unwrap() = OTGrammarFixedRanking { higher: icons, lower: jcons };
            let circulo = se_contradicen(me);
            OTGrammar_reset(me, 100.0)?;
            avisa_ranking(me, ipair, npair, icons, jcons)?;
            ipair += 1;
            if !circulo {
                progreso::sin_progreso(|| aprende_distribucion(me, thee, columnNumber, a, Decrece { replicationsPerPlasticity: 1000, plasticityDecrement: 0.0, numberOfPlasticities: 1 }, 0, &mut None, Remuestreo { resampleForVirtualProduction: false, compareOnlyPartialOutput: false, resampleForCorrectForm: 0 }))?;
            }
            if circulo || me.constraints.iter().any(|c| c.ranking < 0.0) { info.push_str(&format!("{} >> {}\n", txt(&me.constraints[u(jcons)].name), txt(&me.constraints[u(icons)].name))) }
        } } }
        Ok(())
    })();
    me.numberOfFixedRankings -= 1;
    me.fixedRankings.pop();
    OTGrammar_restore(me, &g);
    r.context(|| format!("{}: obligatory rankings not listed.", messageName(me)))
}
/// Con posiciones fijadas, Praat no anota el puesto de la restricción que queda última y mira memoria sin iniciar (en la práctica, el valor de una
/// permutación anterior): aquí se empieza en 0 y se conserva entre permutaciones.
pub fn OTGrammar_tabulateAllCorrectRankings(me: &OTGrammar, inputs: &Strings, partialOutputs: &Strings) -> R<Table> {
    let n = me.numberOfConstraints as usize;
    let r = (|| {
        require(me.decisionStrategy == Estrategia::OPTIMALITY_THEORY, || "Rankings make sense only for Optimality-Theoretic grammars.".into())?;
        require(partialOutputs.numberOfStrings == inputs.numberOfStrings, || format!("The number of input forms ({}) should be equal to the number of partial output forms ({}).", inputs.numberOfStrings, partialOutputs.numberOfStrings))?;
        require(n <= 18, || "Cannot handle more than 18 constraints.".into())?;
        let nombres: Vec<&str> = me.constraints.iter().map(|c| txt(&c.name)).collect();
        let mut thee = Table_createWithColumnNames(0, &nombres);
        let (mut orden, mut puestos) = (vec![0; n], vec![0; n]);
        let _progreso = Progreso::nuevo("Tabulating all correct rankings...")?;
        let nperm: i64 = (1..=n as i64).product();
        for iperm in 0..nperm {
            if iperm % 1000 == 0 {
                progreso::avisa((iperm as f64 + 0.5) / nperm as f64,
                    &format!("Testing permutation {} out of {} ({} correct)",
                        big_integer(iperm), big_integer(nperm), big_integer(thee.rows.at.len() as i64)))?;
            }
            permuta(&mut orden, iperm);
            if me.numberOfFixedRankings > 0 {
                for rank in 1..n { puestos[u(orden[rank - 1])] = rank }
                if fijadas(me).iter().any(|f| puestos[u(f.higher)] > puestos[u(f.lower)]) { continue }
            }
            let mut correct = true;
            for (input, partialOutput) in inputs.strings.iter().zip(&partialOutputs.strings) {
                let partialOutput = txt(partialOutput);
                let c = &me.tableaus[u(OTGrammar_getTableau(me, txt(input))?)].candidates;
                let (mut mejor, mut cuantos) = (0, 1);
                for icand in 1..c.len() {
                    match orden.iter().map(|r| (c[icand].marks[u(*r)], c[mejor].marks[u(*r)])).find(|(a, b)| a != b) { None => cuantos += 1, Some((a, b)) => if a < b { mejor = icand; cuantos = 1 } }
                }
                let casa = |i: usize| txt(&c[i].output).contains(partialOutput);
                if cuantos > 1 { for otro in mejor + 1..c.len() {
                    if c[otro].marks == c[mejor].marks && casa(otro) != casa(mejor) {
                        let (si, no) = if casa(mejor) { (mejor, otro) } else { (otro, mejor) };
                        return throw(format!("Indeterminate grammar: one of the winners ({}) does match the desired output ({partialOutput}), but another winner ({}) doesn’t.", txt(&c[si].output), txt(&c[no].output)))
                    }
                } }
                if !casa(mejor) { correct = false; break }
            }
            if correct {
                Table_appendRow(&mut thee);
                let fila = thee.rows.at.len() as integer;
                for (rank, r) in orden.iter().enumerate() { Table_setNumericValue(&mut thee, fila, *r, (rank + 1) as f64) }
            }
        }
        Ok(thee)
    })();
    r.context(|| format!("{}: correct rankings not tabulated.", messageName(me)))
}
fn printConstraintNames(me: &OTGrammar, buffer: &mut String) {
    let nombres: Vec<&str> = me.index.iter().map(|i| txt(&me.constraints[u(*i)].name)).collect();
    for n in &nombres { buffer.push('\t'); buffer.push_str(n.split('\n').next().unwrap()) }
    buffer.push('\n');
    if nombres.iter().any(|n| n.contains('\n')) {
        buffer.push('\t');
        for n in &nombres { buffer.push('\t'); buffer.push_str(n.split_once('\n').map_or("", |x| x.1)) }
        buffer.push('\n');
    }
}
/// El texto que OTGrammar_writeToHeaderlessSpreadsheetFile guarda en el archivo.
pub fn OTGrammar_to_headerlessSpreadsheet(me: &mut OTGrammar) -> String {
    let mut b = String::from("CONSTRAINTS\t");
    printConstraintNames(me, &mut b);
    b.push_str("rankings\t");
    for i in &me.index { b.push_str(&format!("\t{}", d(me.constraints[u(*i)].ranking))) }
    b.push_str("\ndisharmonies\t");
    for i in &me.index { b.push_str(&format!("\t{}", d(me.constraints[u(*i)].disharmony))) }
    b.push('\n');
    for itab in 1..=me.numberOfTableaus {
        let winner = OTGrammar_getWinner(me, itab);
        b.push_str(&"\t".repeat(me.numberOfConstraints as usize + 1));
        b.push_str(&format!("\nINPUT\t{}", txt(&me.tableaus[u(itab)].input)));
        printConstraintNames(me, &mut b);
        let optimo = |i: integer| OTGrammar_compareCandidates(me, itab, i, itab, winner) == 0;
        let candidates = &me.tableaus[u(itab)].candidates;
        let numberOfOptimalCandidates = (1..=candidates.len() as integer).filter(|i| optimo(*i)).count() as integer;
        for (k, c) in candidates.iter().enumerate() {
            let icand = k as integer + 1;
            let (esOptimo, crucialCell) = (optimo(icand), OTGrammar_crucialCell(me, itab, icand, winner, numberOfOptimalCandidates));
            b.push_str(&format!("{}\t{}", if !esOptimo { "loser" } else if numberOfOptimalCandidates > 1 { "co-winner" } else { "winner" }, txt(&c.output)));
            for icons in 1..=me.numberOfConstraints {
                let i = u(me.index[u(icons)]);
                let (r, marcas) = (&me.constraints[i], c.marks[i]);
                let empatada = r.tiedToTheLeft || r.tiedToTheRight;
                b.push('\t');
                if icons == crucialCell && !esOptimo && !empatada {
                    let w = candidates[u(winner)].marks[i];
                    b.push_str(&"*".repeat(w as usize + 1));
                    b.push('!');
                    b.push_str(&"*".repeat((marcas - w - 1).max(0) as usize));
                } else {
                    if !esOptimo && empatada && crucialCell >= 1 && r.disharmony == me.constraints[u(me.index[u(crucialCell)])].disharmony { b.push('=') }
                    b.push_str(&"*".repeat(marcas.max(0) as usize));
                }
            }
            b.push('\n');
        }
    }
    b
}

// ---------- las funciones públicas de aprendizaje, con los argumentos en el orden de Praat
#[allow(clippy::too_many_arguments)]
pub fn OTGrammar_learnOne(me: &mut OTGrammar, input: &str, adultOutput: &str, evaluationNoise: f64, updateRule: Regla, honourLocalRankings: bool, plasticity: f64, relativePlasticityNoise: f64, newDisharmonies: bool, warnIfStalled: bool, out_grammarHasChanged: Option<&mut bool>) -> R<()> {
    let r = aprende_uno(me, input, adultOutput, Aprendizaje { evaluationNoise, updateRule, plasticity, relativePlasticityNoise, honourLocalRankings, numberOfChews: 1, warnIfStalled }, newDisharmonies)?;
    if let Some(x) = out_grammarHasChanged { *x = r }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
pub fn OTGrammar_learn(me: &mut OTGrammar, inputs: &Strings, outputs: &Strings, evaluationNoise: f64, updateRule: Regla, honourLocalRankings: bool, plasticity: f64, relativePlasticityNoise: f64, numberOfChews: integer) -> R<()> {
    aprende(me, inputs, outputs, Aprendizaje { evaluationNoise, updateRule, plasticity, relativePlasticityNoise, honourLocalRankings, numberOfChews, warnIfStalled: true })
}
#[allow(clippy::too_many_arguments)]
pub fn OTGrammar_PairDistribution_learn(me: &mut OTGrammar, thee: &PairDistribution, evaluationNoise: f64, updateRule: Regla, honourLocalRankings: bool, initialPlasticity: f64, replicationsPerPlasticity: integer, plasticityDecrement: f64, numberOfPlasticities: integer, relativePlasticityNoise: f64, numberOfChews: integer) -> R<()> {
    aprende_pares(me, thee, Aprendizaje { evaluationNoise, updateRule, plasticity: initialPlasticity, relativePlasticityNoise, honourLocalRankings, numberOfChews, warnIfStalled: true }, Decrece { replicationsPerPlasticity, plasticityDecrement, numberOfPlasticities })
}
#[allow(clippy::too_many_arguments)]
pub fn OTGrammar_learnOneFromPartialOutput(me: &mut OTGrammar, partialAdultOutput: &str, evaluationNoise: f64, updateRule: Regla, honourLocalRankings: bool, plasticity: f64, relativePlasticityNoise: f64, numberOfChews: integer, warnIfStalled: bool) -> R<()> {
    aprende_uno_parcial(me, partialAdultOutput, Aprendizaje { evaluationNoise, updateRule, plasticity, relativePlasticityNoise, honourLocalRankings, numberOfChews, warnIfStalled })
}
/// Praat entrega la historia aunque haya un error a mitad: por eso va en un argumento aparte.
#[allow(clippy::too_many_arguments)]
pub fn OTGrammar_learnFromPartialOutputs(me: &mut OTGrammar, partialOutputs: &Strings, evaluationNoise: f64, updateRule: Regla, honourLocalRankings: bool, plasticity: f64, relativePlasticityNoise: f64, numberOfChews: integer, storeHistoryEvery: integer, history: &mut Option<OTHistory>) -> R<()> {
    aprende_parciales(me, partialOutputs, Aprendizaje { evaluationNoise, updateRule, plasticity, relativePlasticityNoise, honourLocalRankings, numberOfChews, warnIfStalled: false }, storeHistoryEvery, history)
}
#[allow(clippy::too_many_arguments)]
pub fn OTGrammar_Distributions_learnFromPartialOutputs(me: &mut OTGrammar, thee: &Distributions, columnNumber: integer, evaluationNoise: f64, updateRule: Regla, honourLocalRankings: bool, initialPlasticity: f64, replicationsPerPlasticity: integer, plasticityDecrement: f64, numberOfPlasticities: integer, relativePlasticityNoise: f64, numberOfChews: integer, storeHistoryEvery: integer, history: &mut Option<OTHistory>, resampleForVirtualProduction: bool, compareOnlyPartialOutput: bool, resampleForCorrectForm: integer) -> R<()> {
    aprende_distribucion(me, thee, columnNumber, Aprendizaje { evaluationNoise, updateRule, plasticity: initialPlasticity, relativePlasticityNoise, honourLocalRankings, numberOfChews, warnIfStalled: false },
        Decrece { replicationsPerPlasticity, plasticityDecrement, numberOfPlasticities }, storeHistoryEvery, history, Remuestreo { resampleForVirtualProduction, compareOnlyPartialOutput, resampleForCorrectForm })
}

// ---------- pesos positivos (programación lineal)
pub fn OTGrammar_PairDistribution_findPositiveWeights(me: &mut OTGrammar, thee: &PairDistribution, weightFloor: f64, marginOfSeparation: f64) -> R<()> {
    use crate::numlinprog::*;
    let r = (|| {
        require(matches!(me.decisionStrategy, Estrategia::HARMONIC_GRAMMAR | Estrategia::LINEAR_OT | Estrategia::POSITIVE_HG | Estrategia::EXPONENTIAL_HG),
            || "To find positive weights, the decision strategy should be HarmonicGrammar, LinearOT, PositiveHG, or ExponentialHG.".into())?;
        let mut optimos = vec![];
        for tab in &me.tableaus {
            let input = txt(&tab.input);
            let dadas: Vec<&str> = thee.pairs.at.iter().filter(|p| txt(&p.string1) == input && p.weight > 0.0).map(|p| txt(&p.string2)).collect();
            require(!dadas.is_empty(), || format!("Input \"{input}\" has no attested output."))?;
            require(dadas.len() == 1, || format!("Input \"{input}\" has more than one attested output."))?;
            // Praat se detiene si la forma no está entre los candidatos
            optimos.push(tab.candidates.iter().rposition(|c| txt(&c.output) == dadas[0]).ok_or_else(|| praat_melder::MelderError(format!("Output \"{}\" is not a candidate for input \"{input}\".", dadas[0])))?);
        }
        let mut linprog = NUMlinprog_new(false);
        for _ in 0..me.numberOfConstraints { NUMlinprog_addVariable(&mut linprog, weightFloor, f64::NAN, 1.0) }
        for (tab, &optimo) in me.tableaus.iter().zip(&optimos) {
            for (icand, cand) in tab.candidates.iter().enumerate() {
                if icand == optimo { continue }
                NUMlinprog_addConstraint(&mut linprog, marginOfSeparation, f64::NAN);
                for (a, b) in cand.marks.iter().zip(&tab.candidates[optimo].marks) { NUMlinprog_addConstraintCoefficient(&mut linprog, (a - b) as f64) }
            }
        }
        NUMlinprog_run(&mut linprog)?;
        for icons in 1..=me.numberOfConstraints {
            let w = NUMlinprog_getPrimalValue(&linprog, icons);
            // Praat se detiene si un peso queda por debajo del suelo
            require(w >= weightFloor, || format!("Weight {icons} is below the weight floor."))?;
            let c = &mut me.constraints[u(icons)];
            c.ranking = if me.decisionStrategy == Estrategia::EXPONENTIAL_HG { log(w) } else { w };
            c.disharmony = c.ranking;
        }
        Ok(())
    })();
    r.context(|| format!("{}: positive weights not found.", messageName(me)))
}
