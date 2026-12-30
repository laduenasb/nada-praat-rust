// SPDX-License-Identifier: GPL-3.0-or-later
//! FFNet/FFNet.cpp (David Weenink 1994-2020). `bookkeeping` está en praat_objetos (hace falta al leer).
//! El minimizador, que en Praat es un campo de la red, aquí lo guarda quien llama y se pasa a las funciones de aprendizaje; `FFNet_reset` lo da por perdido.
use crate::comun::*;
use crate::dwsys::Index::*;
use crate::dwtools::{Categories::*, PatternList::*, TableOfReal_extensions::*};
use crate::stat::*;
use praat_numeros::{largo::Largo, *};
use praat_objetos::clases::*;
use praat_objetos::manual::FFNet_bookkeeping;

pub const FFNet_COST_MSE: i32 = 1;
pub const FFNet_COST_CROSS_ENTROPY: i32 = 2;
pub const FFNet_NONLIN_SIGMOID: i32 = 1;

pub fn FFNet_createNameFromTopology(me: &FFNet) -> String { me.numberOfUnitsInLayer.iter().fold(me.numberOfInputs.to_string(), |s, n| format!("{s}-{n}")) }
fn minimumSquaredError(me: &mut FFNet, target: &[f64]) -> f64 {
    let (k, mut cost) = ((me.numberOfNodes - me.numberOfOutputs) as usize, 0.0);
    for (i, t) in target.iter().enumerate() {
        let e = t - me.activity[k + i];
        me.error[k + i] = e;
        cost = fma(e, e, cost);
    }
    0.5 * cost
}
fn minimumCrossEntropy(me: &mut FFNet, target: &[f64]) -> f64 {
    let (k, mut cost) = ((me.numberOfNodes - me.numberOfOutputs) as usize, 0.0);
    for (i, t) in target.iter().enumerate() {
        let act = me.activity[k + i];
        let (t1, o1) = (1.0 - t, 1.0 - act);
        cost -= fma(*t, log(act), t1 * log(o1));
        me.error[k + i] = -t1 / o1 + t / act;
    }
    cost
}
pub fn FFNet_init(me: &mut FFNet, numberOfInputs: integer, nodesInLayer1: integer, nodesInLayer2: integer, numberOfOutputs: integer, outputsAreLinear: bool) -> R<()> {
    require(numberOfInputs > 0, || "Number of inputs should be greater than zero.".into())?;
    require(numberOfOutputs > 0, || "Number of outputs should be greater than zero.".into())?;
    me.numberOfUnitsInLayer = [nodesInLayer1, nodesInLayer2].into_iter().filter(|n| *n > 0).chain([numberOfOutputs]).collect();
    me.numberOfLayers = me.numberOfUnitsInLayer.len() as integer;
    me.numberOfInputs = numberOfInputs;
    me.numberOfOutputs = numberOfOutputs;
    me.outputsAreLinear = outputsAreLinear as i32;
    FFNet_bookkeeping(me)?;
    FFNet_setCostFunction(me, FFNet_COST_MSE);
    FFNet_setNonLinearity(me, FFNet_NONLIN_SIGMOID);
    FFNet_reset(me, 0.1);
    Ok(())
}
pub fn FFNet_setOutputCategories(me: &mut FFNet, thee: &Categories) {
    let uniq = Categories_selectUniqueItems(thee);
    if uniq.items.len() == thee.items.len() { me.outputCategories = Some(Box::new(uniq)) }
}
pub fn FFNet_create(numberOfInputs: integer, numberInLayer1: integer, numberInLayer2: integer, numberOfOutputs: integer, outputsAreLinear: bool) -> R<FFNet> {
    let mut me = FFNet::default();
    FFNet_init(&mut me, numberOfInputs, numberInLayer1, numberInLayer2, numberOfOutputs, outputsAreLinear).context(|| "FFNet not created.".into())?;
    Ok(me)
}
pub fn FFNet_setNonLinearity(me: &mut FFNet, nonLinearityType: i32) { me.nonLinearityType = nonLinearityType }
pub fn FFNet_setCostFunction(me: &mut FFNet, costType: i32) { me.costFunctionType = costType }
fn nodo(me: &FFNet, unit: integer, layer: integer) -> R<usize> {
    let node = FFNet_getNodeNumberFromUnitNumber(me, unit, layer);
    require(node > 0, || "Not a valid unit / layer combination.".into())?;
    Ok(node as usize)
}
/// Praat no comprueba que la unidad sea positiva ni que la capa sea de pesos: lo que se sale de la lista es aquí un error.
fn peso(me: &FFNet, layer: integer, unit: integer, unit_from: integer) -> R<usize> {
    let node = nodo(me, unit, layer)?;
    nodo(me, unit_from, layer - 1)?;
    let i = me.wFirst[node - 1] + unit_from - 1;
    require(i >= 1 && i <= me.numberOfWeights, || "Not a valid unit / layer combination.".into())?;
    Ok(i as usize - 1)
}
pub fn FFNet_getBias(me: &FFNet, layer: integer, unit: integer) -> f64 { nodo(me, unit, layer).ok().and_then(|n| me.w.get((me.wLast[n - 1] - 1) as usize).copied()).unwrap_or(undefined) }
pub fn FFNet_setBias(me: &mut FFNet, layer: integer, unit: integer, value: f64) -> R<()> {
    let i = (me.wLast[nodo(me, unit, layer)? - 1] - 1) as usize;
    require(i < me.w.len(), || "Not a valid unit / layer combination.".into())?;
    me.w[i] = value;
    Ok(())
}
pub fn FFNet_setWeight(me: &mut FFNet, layer: integer, unit: integer, unit_from: integer, value: f64) -> R<()> { let i = peso(me, layer, unit, unit_from)?; me.w[i] = value; Ok(()) }
pub fn FFNet_getWeight(me: &FFNet, layer: integer, unit: integer, unit_from: integer) -> R<f64> { Ok(me.w[peso(me, layer, unit, unit_from)?]) }
/// Quien guarde el minimizador debe olvidarlo.
pub fn FFNet_reset(me: &mut FFNet, weightRange: f64) {
    for (w, s) in me.w.iter_mut().zip(&me.wSelected) { if *s != 0 { *w = NUMrandomUniform(-weightRange, weightRange) } }
    for (a, b) in me.activity.iter_mut().zip(&me.isbias) { *a = if *b != 0 { 1.0 } else { 0.0 } }
    me.accumulatedCost = 0.0;
}
pub fn FFNet_getCategoryOfOutputUnit(me: &FFNet, outputUnit: integer) -> &str {
    me.outputCategories.as_ref().filter(|_| outputUnit >= 1).and_then(|c| c.items.get(outputUnit as usize - 1)).map_or("-- undefined --", |s| cadena(&**s))
}
pub fn FFNet_getOutputUnitOfCategory(me: &FFNet, category: &str) -> integer { me.outputCategories.as_ref().map_or(0, |c| OrderedOfString_indexOfItem(&c.items, category)) }
/// Las salidas quedan en los últimos `numberOfOutputs` nodos de `activity`.
pub fn FFNet_propagate(me: &mut FFNet, input: &[f64]) {
    assert_eq!(me.numberOfInputs as usize, input.len());
    me.activity[..input.len()].copy_from_slice(input);
    let numberOfNodes = (if me.outputsAreLinear != 0 { me.numberOfNodes - me.numberOfOutputs } else { me.numberOfNodes }) as usize;
    let mut k = 0;
    for i in input.len() + 1..me.numberOfNodes as usize {
        if me.isbias[i] != 0 { continue }
        let mut act = Largo::from(0.0);
        for j in me.nodeFirst[i] as usize - 1..me.nodeLast[i] as usize { act += Largo::from(me.w[k] * me.activity[j]); k += 1 }
        let act = act.f64();
        if i < numberOfNodes { let a = NUMsigmoid(act); me.activity[i] = a; me.deriv[i] = a * (1.0 - a) } else { me.activity[i] = act; me.deriv[i] = 1.0 }
    }
}
fn salidas(me: &FFNet) -> &[f64] { &me.activity[(me.numberOfNodes - me.numberOfOutputs) as usize..] }
pub fn FFNet_computeError(me: &mut FFNet, target: &[f64]) -> f64 {
    let cost = if me.costFunctionType == FFNet_COST_CROSS_ENTROPY { minimumCrossEntropy(me, target) } else { minimumSquaredError(me, target) };
    let n = (me.numberOfNodes - me.numberOfOutputs) as usize;
    me.error[..n].fill(0.0);
    for i in (me.numberOfInputs as usize + 1..me.numberOfNodes as usize).rev() {
        if me.isbias[i] != 0 { continue }
        me.error[i] *= me.deriv[i];
        if me.nodeFirst[i] > me.numberOfInputs + 1 {
            let e = me.error[i];
            let w = me.wFirst[i] as usize - 1;
            for (k, j) in (me.nodeFirst[i] as usize - 1..me.nodeLast[i] as usize - 1).enumerate() { me.error[j] = fma(e, me.w[w + k], me.error[j]) }
        }
    }
    cost
}
pub fn FFNet_computeDerivative(me: &mut FFNet) {
    let mut k = 0;
    for i in me.numberOfInputs as usize + 1..me.numberOfNodes as usize {
        if me.isbias[i] == 0 { for node in me.nodeFirst[i] as usize - 1..me.nodeLast[i] as usize { me.dwi[k] = -me.error[i] * me.activity[node]; k += 1 } }
    }
}
/// labeling 2: al azar según las activaciones; si no, la mayor.
pub fn FFNet_getWinningUnit(me: &FFNet, labeling: i32) -> integer {
    let a = salidas(me);
    if labeling == 2 {
        let mut sum = a.iter().fold(0.0, |s, x| s + x);
        let random = NUMrandomUniform(0.0, sum);
        for i in (2..=a.len()).rev() { sum -= a[i - 1]; if random > sum { return i as integer } }
        return 1;
    }
    let (mut max, mut unidad) = (a[0], 1);
    for (i, x) in a.iter().enumerate().skip(1) { if *x > max { max = *x; unidad = i as integer + 1 } }
    unidad
}
pub fn FFNet_propagateToLayer(me: &mut FFNet, input: &[f64], activity: &mut [f64], layer: integer) -> R<()> {
    require(layer > 0, || "Layer must be greater than zero.".into())?;
    FFNet_propagate(me, input);
    let k = primer_nodo(me, layer);
    activity.copy_from_slice(&me.activity[k..k + activity.len()]);
    Ok(())
}
/// Índice (desde 0) del primer nodo de una capa.
pub(crate) fn primer_nodo(me: &FFNet, layer: integer) -> usize { (me.numberOfInputs + 1 + me.numberOfUnitsInLayer[..layer as usize - 1].iter().map(|n| n + 1).sum::<i64>()) as usize }
pub fn FFNet_selectAllWeights(me: &mut FFNet) { me.wSelected.fill(1); me.dimension = me.numberOfWeights }
pub fn FFNet_dimensionOfSearchSpace(me: &FFNet) -> integer { me.wSelected.iter().filter(|x| **x != 0).count() as integer }
pub fn FFNet_selectBiasesInLayer(me: &mut FFNet, layer: integer) {
    if layer < 1 || layer > me.numberOfLayers { return }
    me.wSelected.fill(0);
    let k = primer_nodo(me, layer);
    let n = me.numberOfUnitsInLayer[layer as usize - 1];
    for i in k..k + n as usize { let w = me.wLast[i] as usize - 1; me.wSelected[w] = 1 }
    me.dimension = n;
}
/// (de qué unidad, a qué unidad, capa). El sesgo sale como unidad 0.
pub fn FFNet_weightConnectsUnits(me: &FFNet, mut index: integer) -> (integer, integer, integer) {
    let u = &me.numberOfUnitsInLayer;
    let (mut layer, mut np, mut nw) = (1, 0, u[0] * (me.numberOfInputs + 1));
    while index > nw { layer += 1; np = u[layer - 1] * (u[layer - 2] + 1); nw += np }
    if layer > 1 { index -= nw - np }
    let previa = if layer == 1 { me.numberOfInputs } else { u[layer - 2] };
    (index % (previa + 1), (index - 1) / (previa + 1) + 1, layer as integer)
}
pub fn FFNet_getNodeNumberFromUnitNumber(me: &FFNet, unit: integer, layer: integer) -> integer {
    if layer < 0 || layer > me.numberOfLayers || (layer == 0 && unit > me.numberOfInputs) || (layer > 0 && unit > me.numberOfUnitsInLayer[layer as usize - 1]) { return -1 }
    let node = if layer > 0 { unit + primer_nodo(me, layer) as integer } else { unit };
    if node > me.numberOfNodes { -1 } else { node }
}
pub fn FFNet_getNumberOfWeights(me: &FFNet) -> integer { me.numberOfWeights }
pub fn FFNet_getNumberOfLayers(me: &FFNet) -> integer { me.numberOfLayers }
pub fn FFNet_getNumberOfUnits(me: &FFNet) -> integer { me.numberOfNodes - me.numberOfLayers }
pub fn FFNet_getNumberOfHiddenumberOfLayers(me: &FFNet) -> integer { me.numberOfLayers - 1 }
pub fn FFNet_getNumberOfUnitsInLayer(me: &FFNet, layer: integer) -> integer { if layer < 0 || layer > me.numberOfLayers { 0 } else if layer == 0 { me.numberOfInputs } else { me.numberOfUnitsInLayer[layer as usize - 1] } }
/// De praat_FFNet_init.cpp: pesos (con los sesgos) que llegan a una capa.
pub fn FFNet_getNumberOfWeightsToLayer(me: &FFNet, layer: integer) -> integer { if layer < 1 || layer > me.numberOfLayers { 0 } else { FFNet_getNumberOfUnitsInLayer(me, layer) * (FFNet_getNumberOfUnitsInLayer(me, layer - 1) + 1) } }
pub fn FFNet_createIrisExample(numberOfHidden1: integer, numberOfHidden2: integer) -> R<(FFNet, PatternList, Categories)> {
    (|| {
        let mut me = FFNet_create(4, numberOfHidden1, numberOfHidden2, 3, false)?;
        FFNet_setOutputCategories(&mut me, &Categories_createWithSequentialNumbers(3));
        me.name = Some(FFNet_createNameFromTopology(&me).into());
        let mut iris = TableOfReal_createIrisDataset()?;
        for x in &mut iris.data.cells { *x *= 0.1 }
        let (mut ap, mut ac) = TableOfReal_to_PatternList_and_Categories(&iris, 0, 0, 0, 0)?;
        ap.name = Some("iris".into());
        ac.name = Some("iris".into());
        Ok((me, ap, ac))
    })().context(|| "Iris example not created.".into())
}
pub fn FFNet_extractWeights(me: &FFNet, layer: integer) -> R<TableOfReal> {
    (|| {
        require(layer > 0 && layer <= me.numberOfLayers, || format!("Layer number should be between 1 and {}.", me.numberOfLayers))?;
        let (desde, hasta) = (FFNet_getNumberOfUnitsInLayer(me, layer - 1) + 1, FFNet_getNumberOfUnitsInLayer(me, layer));
        let mut thee = TableOfReal_create(desde, hasta)?;
        for i in 1..desde { TableOfReal_setRowLabel(&mut thee, i, Some(&format!("L{}-{i}", layer - 1))) }
        TableOfReal_setRowLabel(&mut thee, desde, Some("Bias"));
        for i in 1..=hasta { TableOfReal_setColumnLabel(&mut thee, i, Some(&format!("L{layer}-{i}"))) }
        let k = primer_nodo(me, layer);
        for i in 0..hasta as usize { let w = me.wFirst[k + i] as usize - 1; for j in 0..desde as usize { thee.data[(j + 1, i + 1)] = me.w[w + j] } }
        Ok(thee)
    })().context(|| format!("{}: no TableOfReal created.", messageName(me)))
}
pub fn PatternList_Categories_to_FFNet(me: &PatternList, you: &Categories, numberOfUnits1: integer, numberOfUnits2: integer) -> R<FFNet> {
    (|| {
        let uniq = Categories_selectUniqueItems(you);
        require(!uniq.items.is_empty(), || "The Categories should not be empty.".into())?;
        let mut result = FFNet_create(me.nx, numberOfUnits1, numberOfUnits2, uniq.items.len() as integer, false)?;
        FFNet_setOutputCategories(&mut result, &uniq);
        result.name = Some(FFNet_createNameFromTopology(&result).into());
        Ok(result)
    })().context(|| format!("{} & {}: no FFNet created.", messageName(me), messageName(you)))
}
