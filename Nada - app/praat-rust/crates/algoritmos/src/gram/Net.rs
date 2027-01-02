// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/Net.cpp y gram/Layer.cpp (Paul Boersma 2017-2024): redes de creencia profundas.
//! Todas las capas que crea Praat son RBMLayer; con otra clase de capa, aquí se da error (en Praat no hacen nada).
use crate::comun::*;
use crate::dwtools::ActivationList::ActivationList_create;
use crate::fon::Matrix_createSimple;
use praat_numeros::{largo::pairwise, *};
use praat_objetos::clases::*;
use praat_objetos::enums::kLayer_activationType;

fn RBMLayer_create(numberOfInputNodes: integer, numberOfOutputNodes: integer, inputsAreBinary: bool) -> RBMLayer {
    let (ni, no) = (numberOfInputNodes.max(0) as usize, numberOfOutputNodes.max(0) as usize);
    let mut me = RBMLayer { inputBiases: vec![0.0; ni], inputReconstruction: vec![0.0; ni], outputBiases: vec![0.0; no], outputReconstruction: vec![0.0; no], weights: MAT::zero(ni, no), inputsAreBinary, ..Default::default() };
    me.numberOfInputNodes = numberOfInputNodes;
    me.inputActivities = vec![0.0; ni];
    me.numberOfOutputNodes = numberOfOutputNodes;
    me.outputActivities = vec![0.0; no];
    me
}
pub fn Net_initEmpty(me: &mut Net) { me.layers = Some(Box::default()) }
pub fn Net_createEmpty() -> Net { Net::default() }
pub fn Net_initAsDeepBeliefNet(me: &mut Net, numbersOfNodes: &[integer], inputsAreBinary: bool) -> R<()> {
    require(numbersOfNodes.len() >= 2, || "A deep belief net should have at least two levels of nodes.".into())?;
    Net_initEmpty(me);
    let capas = me.layers.as_mut().unwrap();
    for (i, n) in numbersOfNodes.windows(2).enumerate() { capas.items.push(Box::new(RBMLayer_create(n[0], n[1], if i == 0 { inputsAreBinary } else { true }))) }
    Ok(())
}
pub fn Net_createAsDeepBeliefNet(numbersOfNodes: &[integer], inputsAreBinary: bool) -> R<Net> {
    let mut me = Net::default();
    Net_initAsDeepBeliefNet(&mut me, numbersOfNodes, inputsAreBinary).context(|| "Net not created.".into())?;
    Ok(me)
}
/// my layers->size
pub fn capas(me: &Net) -> integer { me.layers.as_ref().map_or(0, |l| l.items.len() as integer) }
fn sin_capa<T>(i: integer) -> R<T> { throw(format!("Net: layer {i} is missing or is not an RBMLayer.")) }
fn capa(me: &Net, i: integer) -> R<&RBMLayer> {
    match me.layers.as_ref().and_then(|l| l.items.get((i - 1) as usize)).and_then(|x| x.as_any().downcast_ref()) { Some(x) => Ok(x), None => sin_capa(i) }
}
fn capa_mut(me: &mut Net, i: integer) -> R<&mut RBMLayer> {
    match me.layers.as_mut().and_then(|l| l.items.get_mut((i - 1) as usize)).and_then(|x| x.as_any_mut().downcast_mut()) { Some(x) => Ok(x), None => sin_capa(i) }
}
fn copyOutputsToInputs(me: &mut Net, de: integer, a: integer) -> R<()> {
    let x = capa(me, de)?.outputActivities.clone();
    capa_mut(me, a)?.inputActivities = x;
    Ok(())
}
fn copyInputsToOutputs(me: &mut Net, de: integer, a: integer) -> R<()> {
    let x = capa(me, de)?.inputActivities.clone();
    capa_mut(me, a)?.outputActivities = x;
    Ok(())
}
fn logistic(excitation: f64) -> f64 { 1.0 / (1.0 + exp(-excitation)) }
/// Nadie la llama en Praat. Como allí, devuelve ln((1 − a) / a): el signo contrario al de la inversa.
pub fn inverseLogistic(activation: f64) -> f64 { log((1.0 - activation) / activation) }
fn Layer_sampleOutput(me: &mut RBMLayer) { for x in &mut me.outputActivities { *x = NUMrandomBernoulli(*x) as i32 as f64 } }
/// Excitación del nodo de salida `j` por la columna `j` de los pesos.
fn hacia_arriba(w: &MAT, entrada: &[f64], j: usize) -> Largo { pairwise(entrada.len(), |i| Largo::producto(entrada[i - 1], w[(i, j + 1)])) }
/// Excitación del nodo de entrada `i` por la fila `i` de los pesos.
fn hacia_abajo(w: &MAT, salida: &[f64], i: usize) -> Largo { let f = w.row(i + 1); pairwise(salida.len(), |j| Largo::producto(f[j - 1], salida[j - 1])) }
fn arriba(me: &RBMLayer, entrada: &[f64]) -> VEC { (0..me.outputBiases.len()).map(|j| { let mut e = hacia_arriba(&me.weights, entrada, j); e += Largo::from(me.outputBiases[j]); logistic(e.f64()) }).collect() }
fn abajo(me: &RBMLayer) -> VEC {
    (0..me.inputBiases.len()).map(|i| {
        let mut e = hacia_abajo(&me.weights, &me.outputActivities, i);
        e += Largo::from(me.inputBiases[i]);
        if me.inputsAreBinary { logistic(e.f64()) } else { e.f64() }
    }).collect()
}
fn v_spreadUp(me: &mut RBMLayer, activationType: kLayer_activationType) {
    me.outputActivities = arriba(me, &me.inputActivities);
    if activationType == kLayer_activationType::STOCHASTIC { Layer_sampleOutput(me) }
}
pub fn Net_spreadUp(me: &mut Net, activationType: kLayer_activationType) -> R<()> {
    for ilayer in 1..=capas(me) {
        if ilayer > 1 { copyOutputsToInputs(me, ilayer - 1, ilayer)? }
        v_spreadUp(capa_mut(me, ilayer)?, activationType);
    }
    Ok(())
}
fn v_sampleInput(me: &mut RBMLayer) {
    let binarias = me.inputsAreBinary;
    for x in &mut me.inputActivities { *x = if binarias { NUMrandomBernoulli(*x) as i32 as f64 } else { NUMrandomGauss(*x, 1.0) } }
}
pub fn Net_sampleInput(me: &mut Net) -> R<()> { v_sampleInput(capa_mut(me, 1)?); Ok(()) }
pub fn Net_sampleOutput(me: &mut Net) -> R<()> { let n = capas(me); Layer_sampleOutput(capa_mut(me, n)?); Ok(()) }
fn v_spreadDown(me: &mut RBMLayer, activationType: kLayer_activationType) {
    me.inputActivities = abajo(me);
    if activationType == kLayer_activationType::STOCHASTIC { v_sampleInput(me) }
}
pub fn Net_spreadDown(me: &mut Net, activationType: kLayer_activationType) -> R<()> {
    let n = capas(me);
    for ilayer in (1..=n).rev() {
        if ilayer < n { copyInputsToOutputs(me, ilayer + 1, ilayer)? }
        v_spreadDown(capa_mut(me, ilayer)?, activationType);
    }
    Ok(())
}
fn v_spreadDown_reconstruction(me: &mut RBMLayer) { me.inputReconstruction = abajo(me) }
fn v_spreadUp_reconstruction(me: &mut RBMLayer) { me.outputReconstruction = arriba(me, &me.inputReconstruction) }
pub fn Net_spreadDown_reconstruction(me: &mut Net) -> R<()> { for i in (1..=capas(me)).rev() { v_spreadDown_reconstruction(capa_mut(me, i)?) } Ok(()) }
pub fn Net_spreadUp_reconstruction(me: &mut Net) -> R<()> { for i in 1..=capas(me) { v_spreadUp_reconstruction(capa_mut(me, i)?) } Ok(()) }
fn v_update(me: &mut RBMLayer, learningRate: f64) {
    let RBMLayer { base, weights, inputBiases, outputBiases, inputReconstruction, outputReconstruction, .. } = me;
    let (e, s) = (&base.inputActivities, &base.outputActivities);
    for (j, b) in outputBiases.iter_mut().enumerate() { *b = fma(learningRate, s[j] - outputReconstruction[j], *b) }
    for (i, b) in inputBiases.iter_mut().enumerate() {
        *b = fma(learningRate, e[i] - inputReconstruction[i], *b);
        for (j, w) in weights.row_mut(i + 1).iter_mut().enumerate() { *w = fma(learningRate, fma(e[i], s[j], -(inputReconstruction[i] * outputReconstruction[j])), *w) }
    }
}
/// v_updateFirstPhase con `ritmo` = learningRate; v_updateSecondPhase con −learningRate.
fn v_updatePhase(me: &mut RBMLayer, ritmo: f64) {
    let RBMLayer { base, weights, inputBiases, outputBiases, .. } = me;
    let (e, s) = (&base.inputActivities, &base.outputActivities);
    for (j, b) in outputBiases.iter_mut().enumerate() { *b = fma(ritmo, s[j], *b) }
    for (i, b) in inputBiases.iter_mut().enumerate() {
        *b = fma(ritmo, e[i], *b);
        for (j, w) in weights.row_mut(i + 1).iter_mut().enumerate() { *w = fma(ritmo * e[i], s[j], *w) }
    }
}
pub fn Net_update(me: &mut Net, learningRate: f64) -> R<()> { for i in 1..=capas(me) { v_update(capa_mut(me, i)?, learningRate) } Ok(()) }
fn fila(thee: &PatternList, rowNumber: integer) -> R<VEC> {
    require(rowNumber >= 1 && rowNumber <= thee.ny, || format!("{}: row number {rowNumber} out of range.", messageName(thee)))?;
    Ok(thee.z.row(rowNumber as usize).to_vec())
}
fn Layer_PatternList_applyToInput(me: &mut RBMLayer, thee: &PatternList, rowNumber: integer) -> R<()> {
    require(me.numberOfInputNodes == thee.nx, || format!("The number of elements in each row of {} ({}) does not match the number of input nodes of {} ({}).", messageName(thee), thee.nx, messageName(me), me.numberOfInputNodes))?;
    me.inputActivities = fila(thee, rowNumber)?;
    Ok(())
}
pub fn Net_PatternList_applyToInput(me: &mut Net, thee: &PatternList, rowNumber: integer) -> R<()> {
    let r = capa_mut(me, 1).and_then(|c| Layer_PatternList_applyToInput(c, thee, rowNumber));
    r.context(|| format!("{} & {}: pattern {rowNumber} not applied to input.", messageName(me), messageName(thee)))
}
fn Layer_PatternList_applyToOutput(me: &mut RBMLayer, thee: &PatternList, rowNumber: integer) -> R<()> {
    require(me.numberOfOutputNodes == thee.nx, || format!("The number of elements in each row of {} ({}) does not match the number of output nodes of {} ({}).", messageName(thee), thee.nx, messageName(me), me.numberOfOutputNodes))?;
    me.outputActivities = fila(thee, rowNumber)?;
    Ok(())
}
pub fn Net_PatternList_applyToOutput(me: &mut Net, thee: &PatternList, rowNumber: integer) -> R<()> { let n = capas(me); Layer_PatternList_applyToOutput(capa_mut(me, n)?, thee, rowNumber) }
fn aprende(me: &mut Net, thee: &PatternList, haz: impl FnOnce(&mut Net) -> R<()>) -> R<()> { let r = haz(me); r.context(|| format!("{} & {}: not learned.", messageName(me), messageName(thee))) }
fn reconstruye_y_corrige(c: &mut RBMLayer, learningRate: f64) { v_spreadDown_reconstruction(c); v_spreadUp_reconstruction(c); v_update(c, learningRate) }
pub fn Net_PatternList_learn(me: &mut Net, thee: &PatternList, learningRate: f64) -> R<()> {
    aprende(me, thee, |me| {
        for ipattern in 1..=thee.ny {
            Net_PatternList_applyToInput(me, thee, ipattern)?;
            Net_spreadUp(me, kLayer_activationType::STOCHASTIC)?;
            for i in 1..=capas(me) { reconstruye_y_corrige(capa_mut(me, i)?, learningRate) }
        }
        Ok(())
    })
}
pub fn Net_PatternList_learnByLayer(me: &mut Net, thee: &PatternList, learningRate: f64) -> R<()> {
    aprende(me, thee, |me| {
        for ilayer in 1..=capas(me) {
            for ipattern in 1..=thee.ny {
                let c = capa_mut(me, 1)?;
                Layer_PatternList_applyToInput(c, thee, ipattern)?;
                v_spreadUp(c, kLayer_activationType::STOCHASTIC);
                for j in 2..=ilayer { copyOutputsToInputs(me, j - 1, j)?; v_spreadUp(capa_mut(me, j)?, kLayer_activationType::STOCHASTIC) }
                reconstruye_y_corrige(capa_mut(me, ilayer)?, learningRate);
            }
        }
        Ok(())
    })
}
fn combineOutputsAndInputs(me: &mut Net) -> R<()> {
    let (yo, tu) = (capa(me, 1)?, capa(me, 2)?);
    let nuevas: VEC = (0..yo.outputBiases.len()).map(|i| {
        let mut suma = hacia_arriba(&yo.weights, &yo.inputActivities, i);
        suma += hacia_abajo(&tu.weights, &tu.outputActivities, i);
        let mut totalExcitation = 0.5 * suma.f64();
        totalExcitation += yo.outputBiases[i];
        logistic(totalExcitation)
    }).collect();
    capa_mut(me, 1)?.outputActivities = nuevas.clone();
    capa_mut(me, 2)?.inputActivities = nuevas;
    Ok(())
}
/// Praat usa siempre las capas 1 y 2, y con una sola lee fuera de la lista: aquí es un error.
pub fn Net_PatternList_learn_twoPhases(me: &mut Net, thee: &PatternList, learningRate: f64) -> R<()> {
    aprende(me, thee, |me| {
        for ipattern in 1..=thee.ny {
            Net_PatternList_applyToInput(me, thee, ipattern)?;
            Net_spreadUp(me, kLayer_activationType::STOCHASTIC)?;
            for i in 1..=2 { v_updatePhase(capa_mut(me, i)?, learningRate) }
            for _ in 1..=10 {
                v_spreadDown(capa_mut(me, 1)?, kLayer_activationType::DETERMINISTIC);
                v_spreadUp(capa_mut(me, 2)?, kLayer_activationType::DETERMINISTIC);
                combineOutputsAndInputs(me)?;
            }
            for i in 1..=2 { v_updatePhase(capa_mut(me, i)?, -learningRate) }
        }
        Ok(())
    })
}
/// Nadie llama a estas dos en Praat: fases sobre todas las capas a la vez, o capa por capa.
pub fn Net_PatternList_learn_twoPhases_old(me: &mut Net, thee: &PatternList, learningRate: f64) -> R<()> {
    aprende(me, thee, |me| {
        for ipattern in 1..=thee.ny {
            Net_PatternList_applyToInput(me, thee, ipattern)?;
            Net_spreadUp(me, kLayer_activationType::STOCHASTIC)?;
            for i in 1..=capas(me) { v_updatePhase(capa_mut(me, i)?, learningRate) }
            for i in 1..=capas(me) {
                let c = capa_mut(me, i)?;
                v_spreadDown(c, kLayer_activationType::DETERMINISTIC);
                v_spreadUp(c, kLayer_activationType::DETERMINISTIC);
            }
            for i in 1..=capas(me) { v_updatePhase(capa_mut(me, i)?, -learningRate) }
        }
        Ok(())
    })
}
pub fn Net_PatternList_learn_twoPhases_old2(me: &mut Net, thee: &PatternList, learningRate: f64) -> R<()> {
    aprende(me, thee, |me| {
        for ipattern in 1..=thee.ny {
            Net_PatternList_applyToInput(me, thee, ipattern)?;
            Net_spreadUp(me, kLayer_activationType::STOCHASTIC)?;
            for i in 1..=capas(me) {
                let c = capa_mut(me, i)?;
                v_updatePhase(c, learningRate);
                v_spreadDown(c, kLayer_activationType::DETERMINISTIC);
                v_spreadUp(c, kLayer_activationType::DETERMINISTIC);
                v_updatePhase(c, -learningRate);
            }
        }
        Ok(())
    })
}
pub fn Net_PatternList_to_ActivationList(me: &mut Net, thee: &PatternList, activationType: kLayer_activationType) -> R<ActivationList> {
    let mut haz = || -> R<ActivationList> {
        let n = capas(me);
        let mut activations = ActivationList_create(thee.ny, capa(me, n)?.numberOfOutputNodes);
        for ipattern in 1..=thee.ny {
            Net_PatternList_applyToInput(me, thee, ipattern)?;
            Net_spreadUp(me, activationType)?;
            activations.z.row_mut(ipattern as usize).copy_from_slice(&capa(me, n)?.outputActivities);
        }
        Ok(activations)
    };
    let r = haz();
    r.context(|| format!("{}{}No ActivationList created.", messageName(me), messageName(thee)))
}
fn fila_unica(v: &[f64]) -> Matrix { let mut thee = Matrix_createSimple(1, v.len() as integer); thee.z.row_mut(1).copy_from_slice(v); thee }
pub fn Net_extractInputActivities(me: &Net) -> R<Matrix> { Ok(fila_unica(&capa(me, 1)?.inputActivities)) }
pub fn Net_extractOutputActivities(me: &Net) -> R<Matrix> { Ok(fila_unica(&capa(me, capas(me))?.outputActivities)) }
pub fn Net_extractInputReconstruction(me: &Net) -> R<Matrix> { Ok(fila_unica(&capa(me, 1)?.inputReconstruction)) }
pub fn Net_extractOutputReconstruction(me: &Net) -> R<Matrix> { Ok(fila_unica(&capa(me, capas(me))?.outputReconstruction)) }
fn Net_checkLayerNumber(me: &Net, layerNumber: integer) -> R<()> {
    require(layerNumber >= 1, || format!("Your layer number ({layerNumber}) should be positive."))?;
    require(layerNumber <= capas(me), || format!("Your layer number ({layerNumber}) should be at most my number of layers ({}).", capas(me)))
}
fn de_la_capa<'a>(me: &'a Net, layerNumber: integer, que: &str) -> R<&'a RBMLayer> { Net_checkLayerNumber(me, layerNumber).and_then(|_| capa(me, layerNumber)).context(|| format!("{}: {que} not extracted from layer ({layerNumber}).", messageName(me))) }
pub fn Net_extractInputBiases(me: &Net, layerNumber: integer) -> R<Matrix> { Ok(fila_unica(&de_la_capa(me, layerNumber, "input biases")?.inputBiases)) }
pub fn Net_extractOutputBiases(me: &Net, layerNumber: integer) -> R<Matrix> { Ok(fila_unica(&de_la_capa(me, layerNumber, "output biases")?.outputBiases)) }
pub fn Net_extractWeights(me: &Net, layerNumber: integer) -> R<Matrix> {
    let c = de_la_capa(me, layerNumber, "weights")?;
    let mut thee = Matrix_createSimple(c.numberOfInputNodes, c.numberOfOutputNodes);
    thee.z = c.weights.clone();
    Ok(thee)
}
/// Praat no comprueba el número de capa; aquí, fuera de la red es un error.
pub fn Net_getWeights(me: &Net, layerNumber: integer) -> R<MAT> { Ok(capa(me, layerNumber)?.weights.clone()) }

#[cfg(test)]
mod pruebas_sin_llamada {
    use super::*;
    /// Con un sesgo de salida de 1000 la salida es siempre 1 y las dos fases se calculan a mano.
    #[test]
    fn dos_fases_antiguas() {
        let mut p = PatternList::default();
        (p.nx, p.ny) = (1, 1);
        p.z = MAT { nrow: 1, ncol: 1, cells: vec![1.0] };
        for aprende in [Net_PatternList_learn_twoPhases_old, Net_PatternList_learn_twoPhases_old2] {
            let mut me = Net_createAsDeepBeliefNet(&[1, 1], true).unwrap();
            capa_mut(&mut me, 1).unwrap().outputBiases[0] = 1000.0;
            aprende(&mut me, &p, 0.1).unwrap();
            let c = capa(&me, 1).unwrap();
            let v = logistic(0.2);
            assert!((c.weights[(1, 1)] - 0.1 * (1.0 - v)).abs() < 1e-15);
            assert!((c.inputBiases[0] - 0.1 * (1.0 - v)).abs() < 1e-15);
            assert!((c.outputBiases[0] - 1000.0).abs() < 1e-12);
        }
        assert_eq!(inverseLogistic(0.5), 0.0);
        assert!((logistic(-inverseLogistic(0.25)) - 0.25).abs() < 1e-15);
    }
}
