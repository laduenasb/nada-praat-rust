// SPDX-License-Identifier: GPL-3.0-or-later
// Operaciones de gram/ para compara.rs (sigue a ops_redes.rs).
use super::{l, n, o, ops_sonidos::semilla, A, V};
use praat_algoritmos::comun::*;
use praat_algoritmos::gram::{CubeGrid::*, Net::*, Network::*, NoulliGrid::*};
use praat_objetos::clases::*;
use praat_objetos::enums::*;

/// Una rejilla de prueba: dos estratos con intervalos seguidos, uno de ellos con un hueco.
fn rejilla<T: Default>(mut pon: impl FnMut(&mut T, usize, f64, f64)) -> Vec<Vec<T>> {
    [7, 4].iter().enumerate().map(|(k, n)| (0..*n).filter(|i| *i != 5).map(|i| { let mut p = T::default(); let i_ = i as f64; pon(&mut p, k * 10 + i, i_ * 0.7 + 0.1, i_ * 0.7 + 0.8); p }).collect()).collect()
}
pub fn op(nombre: &str, a: &A) -> R<V> {
    macro_rules! red { ($t:ty, |$x:ident| $e:expr) => { { let mut y: $t = a.o::<$t>(0).clone(); { let $x = &mut y; $e; } o(y) } } }
    let activa = |i: usize| kLayer_activationType::value(&a.a[i]);
    let ajustes = || AjustesRed { spreadingRate: a.f(0), activityClippingRule: kNetwork_activityClippingRule::value(&a.a[1]), minimumActivity: a.f(2), maximumActivity: a.f(3), activityLeak: a.f(4), learningRate: a.f(5), minimumWeight: a.f(6), maximumWeight: a.f(7), weightLeak: a.f(8) };
    use praat_algoritmos::gram::{OTGrammar::*, OTGrammar_ex_NoCoda::*, OTGrammar_ex_NPA::*};
    use praat_algoritmos::gram::{OTGrammar_ex_metrics::*, OTGrammar_ex_tongueRoot::*, OTMulti_ex_metrics::*, OTMulti::*};
    let regla = |i: usize| kOTGrammar_rerankingStrategy::value(&a.a[i]);
    let inicial = || kOTGrammar_createMetricsGrammar_initialRanking::value(&a.a[0]);
    macro_rules! sorteada { ($t:ty, |$x:ident| $e:expr) => { { semilla(); red!($t, |$x| $e) } } }
    macro_rules! informa { (|$x:ident, $i:ident| $e:expr) => { { let mut y = a.o::<OTGrammar>(0).clone(); let mut t = String::new(); { let ($x, $i) = (&mut y, &mut t); $e; } Ok(V::T(t.replace('\n', "¶"))) } } }
    if let Some(v) = nombre.strip_prefix("OTGrammar_Distributions_learnFromPartialOutputs") {
        semilla();
        let (x, y, z) = match v.trim_end_matches("_historia") { "" => (false, false, 0), "_rrip" => (true, true, 0), "_eip" => (true, true, 1000), _ => (true, true, 1) };
        let (mut g, mut h): (OTGrammar, _) = (copia(a.o(0)), None);
        OTGrammar_Distributions_learnFromPartialOutputs(&mut g, a.o(1), a.i(2), a.f(3), regla(4), a.b(10), a.f(5), a.i(6), a.f(7), a.i(8), a.f(9), a.i(11), a.i(12), &mut h, x, y, z)?;
        return match h { Some(h) if v.ends_with("_historia") => o(h), _ => o(g) }
    }
    match nombre {
        "OTMulti_de" => {
            let mut x = OTMulti::default();
            x.decisionStrategy = kOTGrammar_decisionStrategy(a.i(0) as i32);
            x.numberOfConstraints = 3;
            for (name, ranking) in [("Z", 1.5), ("A", -0.5), ("X", 1.5)] {
                x.constraints.push(OTConstraint { name: Some(name.into()), ranking, disharmony: ranking, plasticity: 1.0, ..Default::default() });
            }
            for (s, marks) in [("ab", [1,0,0]), ("ac", [0,1,1]), ("bd", [0,1,0]), ("cd", [0,2,1])] {
                x.candidates.push(OTCandidate { string: Some(s.into()), marks: marks.to_vec(), numberOfConstraints: 3, ..Default::default() });
            }
            x.numberOfCandidates = 4;
            OTMulti_checkIndex(&mut x)?;
            o(x)
        }
        "OTMulti_getConstraintIndexFromName" => n(OTMulti_getConstraintIndexFromName(a.o(0), &a.a[1]) as f64),
        "OTMulti_getWinner" => { semilla(); n(OTMulti_getWinner(&mut copia(a.o(0)), &a.a[1], &a.a[2])? as f64) }
        "OTMulti_reset" => red!(OTMulti, |x| OTMulti_reset(x, a.f(1))?),
        "OTMulti_newDisharmonies" => { semilla(); red!(OTMulti, |x| OTMulti_newDisharmonies(x, a.f(1))?) }
        "OTMulti_removeConstraint" => red!(OTMulti, |x| OTMulti_removeConstraint(x, &a.a[1])?),
        "OTMulti_setConstraintPlasticity" => red!(OTMulti, |x| OTMulti_setConstraintPlasticity(x, a.i(1), a.f(2))?),
        "OTMulti_setRanking" => red!(OTMulti, |x| OTMulti_setRanking(x, a.i(1), a.f(2), a.f(3))?),
        "OTMulti_generateOptimalForm" => { semilla(); Ok(V::T(OTMulti_generateOptimalForm(&mut copia(a.o(0)), &a.a[1], &a.a[2], a.f(3))?)) }
        "OTMulti_generateOptimalForms" => { semilla(); o(OTMulti_generateOptimalForms(&mut copia(a.o(0)), &a.a[1], &a.a[2], a.i(3), a.f(4))?) }
        "OTMulti_to_Distribution" => { semilla(); o(OTMulti_to_Distribution(&mut copia(a.o(0)), &a.a[1], &a.a[2], a.i(3), a.f(4))?) }
        "Distributions_de" => { let f: Vec<Option<String>> = a.a[0].split('|').map(|x| Some(x.into())).collect(); let v = a.a[1].split_whitespace().map(|x| x.parse().unwrap()).collect(); let mut d = Distributions_create(f.len() as i64, 1)?; d.data = MAT { nrow: f.len(), ncol: 1, cells: v }; d.rowLabels = f; o(d) }
        "PairDistribution_de" => { let mut d = PairDistribution::default(); PairDistribution_add(&mut d, &a.a[0], &a.a[1], 3.0); PairDistribution_add(&mut d, &a.a[0], "", 1.0); o(d) }
        "OTGrammar_recorta" => red!(OTGrammar, |x| { x.tableaus.truncate(a.i(1) as usize); x.numberOfTableaus = a.i(1) }),
        "OTGrammar_estrategia" => red!(OTGrammar, |x| { x.decisionStrategy = kOTGrammar_decisionStrategy(a.i(1) as i32); x.leak = a.f(2) }),
        "OTMulti_estrategia" => red!(OTMulti, |x| { x.decisionStrategy = kOTGrammar_decisionStrategy(a.i(1) as i32); x.leak = a.f(2) }),
        "OTGrammar_create_tongueRoot_grammar" => { semilla(); o(OTGrammar_create_tongueRoot_grammar(kOTGrammar_createTongueRootGrammar_constraintSet::value(&a.a[0]), kOTGrammar_createTongueRootGrammar_ranking::value(&a.a[1]))?) }
        "OTGrammar_create_metrics" => { semilla(); o(OTGrammar_create_metrics(inicial(), a.i(1), a.b(2), a.b(3), a.b(4), a.i(5), a.b(6), a.b(7), a.b(8))?) }
        "OTGrammar_create_metrics_texto" => {
            let g = OTGrammar_create_metrics(inicial(), a.i(1), a.b(2), a.b(3), a.b(4), a.i(5), a.b(6), a.b(7), a.b(8))?;
            let mut t = String::new();
            for x in &g.tableaus[..36] { t += x.input.as_ref().unwrap(); t.push('|'); for c in &x.candidates { t += c.output.as_ref().unwrap(); for m in &c.marks { t += &format!(" {m}") } t.push('|') } }
            Ok(V::T(t))
        }
        "OTMulti_create_metrics" => { semilla(); o(OTMulti_create_metrics(inicial(), a.i(1), a.b(2), a.b(3), a.b(4), a.i(5), a.b(6), a.b(7), a.b(8))?) }
        "OTMulti_learnOne" => sorteada!(OTMulti, |x| OTMulti_learnOne(x, &a.a[1], &a.a[2], regla(3), a.i(4), a.f(5), a.f(6))?),
        "OTMulti_PairDistribution_learn" => { semilla(); let (mut g, mut h) = (copia(a.o::<OTMulti>(0)), None); OTMulti_PairDistribution_learn(&mut g, a.o(1), a.f(2), regla(3), a.i(4), a.f(5), a.i(6), a.f(7), a.i(8), a.f(9), a.i(10), &mut h)?; if let Some(h) = h { o(h) } else { o(g) } }
        "OTMulti_Strings_generateOptimalForms" => { semilla(); o(OTMulti_Strings_generateOptimalForms(&mut copia(a.o(0)), a.o(1), a.f(2))?) }
        "OTGrammar_checkConstraintNumber" => { checkConstraintNumber(a.o(0), a.i(1))?; n(a.o::<OTGrammar>(0).constraints[a.i(1) as usize - 1].ranking) }
        "OTGrammar_checkTableauAndCandidateNumber" => { checkTableauAndCandidateNumber(a.o(0), a.i(1), a.i(2))?; Ok(V::T(a.o::<OTGrammar>(0).tableaus[a.i(1) as usize - 1].candidates[a.i(2) as usize - 1].output.clone().unwrap())) }
        "OTGrammar_areAllOutputsDistinguishable" => n(OTGrammar_areAllOutputsDistinguishable(a.o(0)) as i32 as f64),
        "OTGrammar_tabulateEquivalentPairs" => o(OTGrammar_tabulateEquivalentPairs(a.o(0))),
        "OTGrammar_getInterpretiveParse" => { semilla(); let g: &OTGrammar = a.o(0); let (i, j) = OTGrammar_getInterpretiveParse(g, &a.a[1])?; let t = &g.tableaus[i as usize - 1]; Ok(V::T(format!("Best input = {i}: {}¶Best output = {j}: {}", t.input.as_ref().unwrap(), t.candidates[j as usize - 1].output.as_ref().unwrap()))) }
        "OTGrammar_isPartialOutputGrammatical" => n(OTGrammar_isPartialOutputGrammatical(a.o(0), &a.a[1]) as i32 as f64),
        "OTGrammar_isPartialOutputSinglyGrammatical" => n(OTGrammar_isPartialOutputSinglyGrammatical(a.o(0), &a.a[1]) as i32 as f64),
        "OTGrammar_areAllPartialOutputsGrammatical" => n(OTGrammar_areAllPartialOutputsGrammatical(a.o(0), a.o(1)) as i32 as f64),
        "OTGrammar_areAllPartialOutputsSinglyGrammatical" => n(OTGrammar_areAllPartialOutputsSinglyGrammatical(a.o(0), a.o(1)) as i32 as f64),
        "OTGrammar_generateInputs" => { semilla(); o(OTGrammar_generateInputs(a.o(0), a.i(1))) }
        "OTGrammar_getInputs" => o(OTGrammar_getInputs(a.o(0))),
        "OTGrammar_measureTypology_WEAK" => o(OTGrammar_measureTypology_WEAK(&mut copia(a.o(0)))?),
        "OTGrammar_inputToOutput" => { semilla(); Ok(V::T(OTGrammar_inputToOutput(&mut copia(a.o(0)), &a.a[1], a.f(2))?)) }
        "OTGrammar_inputToOutputs" => { semilla(); o(OTGrammar_inputToOutputs(&mut copia(a.o(0)), &a.a[3], a.i(1), a.f(2))?) }
        "OTGrammar_inputsToOutputs" => { semilla(); o(OTGrammar_inputsToOutputs(&mut copia(a.o(0)), a.o(1), a.f(2))?) }
        "OTGrammar_to_Distribution" => { semilla(); o(OTGrammar_to_Distribution(&mut copia(a.o(0)), a.i(1), a.f(2))?) }
        "OTGrammar_to_PairDistribution" => { semilla(); o(OTGrammar_to_PairDistribution(&mut copia(a.o(0)), a.i(1), a.f(2))?) }
        "OTGrammar_setRanking" => red!(OTGrammar, |x| OTGrammar_setRanking(x, a.i(1), a.f(2), a.f(3))?),
        "OTGrammar_reset" => red!(OTGrammar, |x| OTGrammar_reset(x, a.f(1))?),
        "OTGrammar_resetToRandomRanking" => sorteada!(OTGrammar, |x| OTGrammar_resetToRandomRanking(x, a.f(1), a.f(2))?),
        "OTGrammar_resetToRandomTotalRanking" => sorteada!(OTGrammar, |x| OTGrammar_resetToRandomTotalRanking(x, a.f(1), a.f(2))?),
        "OTGrammar_setConstraintPlasticity" => red!(OTGrammar, |x| OTGrammar_setConstraintPlasticity(x, a.i(1), a.f(2))?),
        "OTGrammar_removeConstraint" => red!(OTGrammar, |x| OTGrammar_removeConstraint(x, &a.a[1])?),
        "OTGrammar_removeHarmonicallyBoundedCandidates" => sorteada!(OTGrammar, |x| OTGrammar_removeHarmonicallyBoundedCandidates(x, a.b(1))?),
        "OTGrammar_learnOne" => sorteada!(OTGrammar, |x| OTGrammar_learnOne(x, &a.a[1], &a.a[2], a.f(3), regla(4), a.b(7), a.f(5), a.f(6), true, true, None)?),
        "OTGrammar_learnOneFromPartialOutput" => sorteada!(OTGrammar, |x| OTGrammar_learnOneFromPartialOutput(x, &a.a[1], a.f(2), regla(3), a.b(6), a.f(4), a.f(5), a.i(7), true)?),
        "OTGrammar_learn" => sorteada!(OTGrammar, |x| OTGrammar_learn(x, a.o(1), a.o(2), a.f(3), regla(4), a.b(7), a.f(5), a.f(6), a.i(8))?),
        "OTGrammar_PairDistribution_learn" => sorteada!(OTGrammar, |x| OTGrammar_PairDistribution_learn(x, a.o(1), a.f(2), regla(3), a.b(9), a.f(4), a.i(5), a.f(6), a.i(7), a.f(8), a.i(10))?),
        "OTGrammar_learnFromPartialOutputs" => { semilla(); let (mut g, mut h) = (copia(a.o::<OTGrammar>(0)), None); OTGrammar_learnFromPartialOutputs(&mut g, a.o(1), a.f(2), regla(3), a.b(6), a.f(4), a.f(5), a.i(7), a.i(8), &mut h)?; if let Some(h) = h { o(h) } else { o(g) } }
        "OTGrammar_PairDistribution_getFractionCorrect" => { semilla(); n(OTGrammar_PairDistribution_getFractionCorrect(&mut copia(a.o(0)), a.o(1), a.f(2), a.i(3))?) }
        "OTGrammar_PairDistribution_findPositiveWeights" => red!(OTGrammar, |x| OTGrammar_PairDistribution_findPositiveWeights(x, a.o(1), a.f(2), a.f(3))?),
        "OTGrammar_PairDistribution_getMinimumNumberCorrect" => { semilla(); n(OTGrammar_PairDistribution_getMinimumNumberCorrect(&mut copia(a.o(0)), a.o(1), a.f(2), a.i(3))? as f64) }
        "OTGrammar_Distributions_getFractionCorrect" => { semilla(); n(OTGrammar_Distributions_getFractionCorrect(&mut copia(a.o(0)), a.o(1), a.i(2), a.f(3), a.i(4))?) }
        "OTGrammar_tabulateAllCorrectRankings" => o(OTGrammar_tabulateAllCorrectRankings(a.o(0), a.o(1), a.o(2))?),
        "OTGrammar_PairDistribution_listObligatoryRankings" => { semilla(); informa!(|x, t| OTGrammar_PairDistribution_listObligatoryRankings(x, a.o(1), t)?) }
        "OTGrammar_Distributions_listObligatoryRankings" => { semilla(); informa!(|x, t| OTGrammar_Distributions_listObligatoryRankings(x, a.o(1), a.i(2), t)?) }
        "OTGrammar_create_NoCoda_grammar" => o(OTGrammar_create_NoCoda_grammar()?),
        "OTGrammar_create_NPA_grammar" => o(OTGrammar_create_NPA_grammar()?),
        "OTGrammar_create_NPA_distribution" => o(OTGrammar_create_NPA_distribution()),
        "OTGrammar_newDisharmonies" => { semilla(); red!(OTGrammar, |x| OTGrammar_newDisharmonies(x, a.f(1))?) }
        "OTGrammar_getWinner" => { semilla(); n(OTGrammar_getWinner(&mut copia(a.o(0)), a.i(1)) as f64) }
        "OTGrammar_compareCandidates" => n(OTGrammar_compareCandidates(a.o(0), a.i(1), a.i(2), a.i(3), a.i(4)) as f64),
        "OTGrammar_getNumberOfOptimalCandidates" => n(OTGrammar_getNumberOfOptimalCandidates(a.o(0), a.i(1)) as f64),
        "OTGrammar_isCandidateGrammatical" => n(OTGrammar_isCandidateGrammatical(a.o(0), a.i(1), a.i(2)) as i32 as f64),
        "OTGrammar_isCandidateSinglyGrammatical" => n(OTGrammar_isCandidateSinglyGrammatical(a.o(0), a.i(1), a.i(2)) as i32 as f64),
        "Net_createAsDeepBeliefNet" => { let v: Vec<i64> = a.a[0].split_whitespace().map(|x| x.parse().unwrap()).collect(); o(Net_createAsDeepBeliefNet(&v, a.b(1))?) }
        "Net_spreadUp" => { semilla(); red!(Net, |x| Net_spreadUp(x, activa(1))?) }
        "Net_spreadDown" => { semilla(); red!(Net, |x| Net_spreadDown(x, activa(1))?) }
        "Net_spreadUp_reconstruction" => red!(Net, |x| Net_spreadUp_reconstruction(x)?),
        "Net_spreadDown_reconstruction" => red!(Net, |x| Net_spreadDown_reconstruction(x)?),
        "Net_sampleInput" => { semilla(); red!(Net, |x| Net_sampleInput(x)?) }
        "Net_sampleOutput" => { semilla(); red!(Net, |x| Net_sampleOutput(x)?) }
        "Net_update" => red!(Net, |x| Net_update(x, a.f(1))?),
        "Net_extractInputActivities" => o(Net_extractInputActivities(a.o(0))?),
        "Net_extractOutputActivities" => o(Net_extractOutputActivities(a.o(0))?),
        "Net_extractInputReconstruction" => o(Net_extractInputReconstruction(a.o(0))?),
        "Net_extractOutputReconstruction" => o(Net_extractOutputReconstruction(a.o(0))?),
        "Net_extractInputBiases" => o(Net_extractInputBiases(a.o(0), a.i(1))?),
        "Net_extractOutputBiases" => o(Net_extractOutputBiases(a.o(0), a.i(1))?),
        "Net_extractWeights" => o(Net_extractWeights(a.o(0), a.i(1))?),
        "Net_getWeights" => l(&Net_getWeights(a.o(0), a.i(1))?.cells),
        "Net_PatternList_applyToInput" => red!(Net, |x| Net_PatternList_applyToInput(x, a.o(1), a.i(2))?),
        "Net_PatternList_applyToOutput" => red!(Net, |x| Net_PatternList_applyToOutput(x, a.o(1), a.i(2))?),
        "Net_PatternList_learn" => { semilla(); red!(Net, |x| Net_PatternList_learn(x, a.o(1), a.f(2))?) }
        "Net_PatternList_learnByLayer" => { semilla(); red!(Net, |x| Net_PatternList_learnByLayer(x, a.o(1), a.f(2))?) }
        "Net_PatternList_learn_twoPhases" => { semilla(); red!(Net, |x| Net_PatternList_learn_twoPhases(x, a.o(1), a.f(2))?) }
        "Net_PatternList_to_ActivationList" => { semilla(); o(Net_PatternList_to_ActivationList(&mut a.o::<Net>(0).clone(), a.o(1), activa(2))?) }
        "NoulliGrid_prueba" => {
            let mut me = NoulliGrid { numberOfCategories: 3, categoryNames: ["a", "b", "c"].iter().map(|x| Some(x.to_string())).collect(), ..Default::default() };
            me.xmax = 5.0;
            for puntos in rejilla(|p: &mut NoulliPoint, i, x, y| { p.xmin = x; p.xmax = y; p.numberOfCategories = 3; p.probabilities = vec![1.0 / (i + 2) as f64, 0.1 * i as f64 / 7.0, 0.3]; }) { let mut t = NoulliTier::default(); t.xmax = 5.0; t.points.at = puntos; me.tiers.at.push(t) }
            o(me)
        }
        "CubeGrid_prueba" => {
            let mut me = CubeGrid::default();
            me.xmax = 5.0;
            for puntos in rejilla(|p: &mut CubePoint, i, x, y| { p.xmin = x; p.xmax = y; p.red = 1.0 / (i + 2) as f64; p.green = 0.1 * i as f64 / 7.0; p.blue = 0.3 }) { let mut t = CubeTier::default(); t.xmax = 5.0; t.points.at = puntos; me.tiers.at.push(t) }
            o(me)
        }
        "NoulliGrid_getAverageProbabilities" => l(&NoulliGrid_getAverageProbabilities(a.o(0), a.i(1), a.f(2), a.f(3))?),
        "CubeGrid_getAverages" => l(&CubeGrid_getAverages(a.o(0), a.i(1), a.f(2), a.f(3))?),
        "Network_create" => o(Network_create(ajustes(), a.f(9), a.f(10), a.f(11), a.f(12), 0, 0)),
        "Network_create_rectangle" => { semilla(); o(Network_create_rectangle(ajustes(), a.i(9), a.i(10), a.b(11), a.f(12), a.f(13))) }
        "Network_create_rectangle_vertical" => { semilla(); o(Network_create_rectangle_vertical(ajustes(), a.i(9), a.i(10), a.b(11), a.f(12), a.f(13))) }
        "Network_nodes_downto_Table" => o(Network_nodes_downto_Table(a.o(0), a.i(1), a.i(2), ColumnasRed { includeNodeNumbers: a.b(3), includeX: a.b(4), includeY: a.b(5), positionDecimals: a.i(6), includeClamped: a.b(7), includeActivity: a.b(8), includeExcitation: a.b(9), activityDecimals: a.i(10) })?),
        "Network_getActivity" => n(Network_getActivity(a.o(0), a.i(1))?),
        "Network_getActivities" => l(&Network_getActivities(a.o(0), a.i(1), a.i(2))?),
        "Network_getWeight" => n(Network_getWeight(a.o(0), a.i(1))?),
        "Network_addConnection" => red!(Network, |x| Network_addConnection(x, a.i(1), a.i(2), a.f(3), a.f(4))),
        "Network_addNode" => red!(Network, |x| Network_addNode(x, a.f(1), a.f(2), a.f(3), a.b(4))),
        "Network_normalizeActivities" => red!(Network, |x| Network_normalizeActivities(x, a.i(1), a.i(2))?),
        "Network_normalizeWeights" => red!(Network, |x| Network_normalizeWeights(x, a.i(1), a.i(2), a.i(3), a.i(4), a.f(5))?),
        "Network_setActivity" => red!(Network, |x| Network_setActivity(x, a.i(1), a.f(2))?),
        "Network_formula_activities" => red!(Network, |x| Network_formula_activities(x, a.i(1), a.i(2), |c, n| Ok((c * 2) as f64 + 1.0 / n as f64))?),
        "Network_setActivityClippingRule" => red!(Network, |x| Network_setActivityClippingRule(x, kNetwork_activityClippingRule::value(&a.a[1]))?),
        "Network_setActivityLeak" => red!(Network, |x| Network_setActivityLeak(x, a.f(1))?),
        "Network_setClamping" => red!(Network, |x| Network_setClamping(x, a.i(1), a.b(2))?),
        "Network_setInstar" => red!(Network, |x| Network_setInstar(x, a.f(1))),
        "Network_setOutstar" => red!(Network, |x| Network_setOutstar(x, a.f(1))),
        "Network_setWeightLeak" => red!(Network, |x| Network_setWeightLeak(x, a.f(1))),
        "Network_setShunting" => red!(Network, |x| Network_setShunting(x, a.f(1))?),
        "Network_setWeight" => red!(Network, |x| Network_setWeight(x, a.i(1), a.f(2))?),
        "Network_spreadActivities" => red!(Network, |x| Network_spreadActivities(x, a.i(1))?),
        "Network_updateWeights" => red!(Network, |x| Network_updateWeights(x)?),
        "Network_zeroActivities" => red!(Network, |x| Network_zeroActivities(x, a.i(1), a.i(2))?),
        _ => panic!("operación desconocida: {nombre}"),
    }
}
