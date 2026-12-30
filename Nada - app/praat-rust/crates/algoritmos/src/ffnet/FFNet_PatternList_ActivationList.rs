// SPDX-License-Identifier: GPL-3.0-or-later
//! FFNet/FFNet_PatternList_ActivationList.cpp (David Weenink 1994-2020).
//! `minimizer` es el campo de ese nombre de la red en Praat: vacío en una red nueva, leída o reiniciada.
use crate::comun::*;
use crate::dwtools::{ActivationList::*, Minimizers::*, PatternList::*};
use crate::ffnet::FFNet::*;
use praat_melder::tensor::Mat;
use praat_numeros::{largo::Largo, *};
use praat_objetos::clases::{ActivationList, FFNet, PatternList};

struct Aprendizaje<'a> { me: &'a mut FFNet, inputPattern: &'a Mat<f64>, targetActivation: &'a Mat<f64> }
impl Funcion for Aprendizaje<'_> {
    /// La red se queda con los últimos pesos probados, que no siempre son los mejores.
    fn func(&mut self, p: &[f64]) -> R<f64> {
        let me = &mut *self.me;
        let mut p = p.iter();
        for (w, s) in me.w.iter_mut().zip(&me.wSelected) { if *s != 0 { if let Some(x) = p.next() { *w = *x } } }
        me.dw.fill(0.0);
        let mut fp = Largo::from(0.0);
        for i in 1..=me.numberOfPatterns as usize {
            FFNet_propagate(me, self.inputPattern.row(i));
            fp += Largo::from(FFNet_computeError(me, self.targetActivation.row(i)));
            FFNet_computeDerivative(me);
            for (a, b) in me.dw.iter_mut().zip(&me.dwi) { *a += b }
        }
        Ok(fp.f64())
    }
    fn dfunc(&mut self, _p: &[f64], dp: &mut [f64]) {
        let elegidos = self.me.dw.iter().zip(&self.me.wSelected).filter(|(_, s)| **s != 0);
        for (d, (x, _)) in dp.iter_mut().zip(elegidos) { *d = *x }
    }
}
fn _FFNet_PatternList_ActivationList_checkDimensions(me: &FFNet, p: &PatternList, a: &ActivationList) -> R<()> {
    require(me.numberOfInputs == p.nx, || "The PatternList and the FFNet do not match.\nThe number of columns in the PatternList must equal the number of inputs in the FFNet.".into())?;
    require(me.numberOfOutputs == a.nx, || "The Activation and the FFNet do not match.\nThe number of columns in the Activation must equal the number of outputs in the FFNet.".into())?;
    require(p.ny == a.ny, || "The PatternList and the ActivationList do not match.\nThe number of rows in the PatternList must equal the number of rows in the Activation.".into())?;
    require(_PatternList_checkElements(p), || "All PatternList elements should be in the interval [0, 1].\nYou could use \"Formula...\" to scale the PatternList values first.".into())?;
    require(_ActivationList_checkElements(a), || "All Activation elements should be in the interval [0, 1].\nYou could use \"Formula...\" to scale the Activation values first.".into())
}
/// Praat se calla los errores: si las dimensiones no casan, no aprende nada. Aquí igual.
fn _FFNet_PatternList_ActivationList_learn(me: &mut FFNet, minimizer: &mut Minimizer, pattern: &PatternList, activation: &ActivationList, maxNumOfEpochs: integer, tolerance: f64, costFunctionType: i32, reset: bool) {
    if _FFNet_PatternList_ActivationList_checkDimensions(me, pattern, activation).is_ok() {
        me.numberOfPatterns = pattern.ny;
        FFNet_setCostFunction(me, costFunctionType);
        if reset {
            let wbuf: Vec<f64> = me.w.iter().zip(&me.wSelected).filter(|(_, s)| **s != 0).map(|(w, _)| *w).collect();
            Minimizer_reset(minimizer, &wbuf);
        }
        Minimizer_minimize(minimizer, &mut Aprendizaje { me: &mut *me, inputPattern: &pattern.z, targetActivation: &activation.z }, maxNumOfEpochs, tolerance);
    }
    me.numberOfPatterns = 0;
}
pub fn FFNet_PatternList_ActivationList_learnSD(me: &mut FFNet, minimizer: &mut Option<Minimizer>, p: &PatternList, a: &ActivationList, maxNumOfEpochs: integer, tolerance: f64, learningRate: f64, momentum: f64, costFunctionType: i32) {
    let reset = !matches!(minimizer, Some(m) if matches!(m.metodo, Metodo::SteepestDescent { .. }));
    if reset { *minimizer = Some(SteepestDescentMinimizer_create(me.dimension as usize)) }
    let m = minimizer.as_mut().unwrap();
    m.metodo = Metodo::SteepestDescent { eta: learningRate, momentum };
    _FFNet_PatternList_ActivationList_learn(me, m, p, a, maxNumOfEpochs, tolerance, costFunctionType, reset);
}
pub fn FFNet_PatternList_ActivationList_learnSM(me: &mut FFNet, minimizer: &mut Option<Minimizer>, p: &PatternList, a: &ActivationList, maxNumOfEpochs: integer, tolerance: f64, costFunctionType: i32) {
    let reset = !matches!(minimizer, Some(m) if matches!(m.metodo, Metodo::VDSmagt(_)));
    if reset { *minimizer = Some(VDSmagtMinimizer_create(me.dimension as usize)) }
    _FFNet_PatternList_ActivationList_learn(me, minimizer.as_mut().unwrap(), p, a, maxNumOfEpochs, tolerance, costFunctionType, reset);
}
pub fn FFNet_getMinimum(minimizer: &Option<Minimizer>) -> f64 { minimizer.as_ref().map_or(undefined, Minimizer_getMinimum) }
/// Deja en la red el tipo de coste pedido, como en Praat.
pub fn FFNet_PatternList_ActivationList_getCosts_total(me: &mut FFNet, p: &PatternList, a: &ActivationList, costFunctionType: i32) -> f64 {
    if _FFNet_PatternList_ActivationList_checkDimensions(me, p, a).is_err() { return undefined }
    FFNet_setCostFunction(me, costFunctionType);
    let mut cost = 0.0;
    for i in 1..=p.ny as usize { FFNet_propagate(me, p.z.row(i)); cost += FFNet_computeError(me, a.z.row(i)) }
    cost
}
pub fn FFNet_PatternList_ActivationList_getCosts_average(me: &mut FFNet, p: &PatternList, a: &ActivationList, costFunctionType: i32) -> f64 { FFNet_PatternList_ActivationList_getCosts_total(me, p, a, costFunctionType) / p.ny as f64 }
pub fn FFNet_PatternList_to_ActivationList(me: &mut FFNet, p: &PatternList, mut layer: integer) -> R<ActivationList> {
    let nombre = messageName(me);
    (|| {
        if layer < 1 || layer > me.numberOfLayers { layer = me.numberOfLayers }
        require(me.numberOfInputs == p.nx, || format!("The number of colums in the PatternList ({}) should equal the number of inputs in the FFNet ({}).", p.nx, me.numberOfInputs))?;
        require(_PatternList_checkElements(p), || "All PatternList elements should be in the interval [0, 1].\nYou could use \"Formula...\" to scale the PatternList values first.".into())?;
        let mut thee = ActivationList_create(p.ny, me.numberOfUnitsInLayer[layer as usize - 1]);
        for i in 1..=p.ny as usize { FFNet_propagateToLayer(me, p.z.row(i), thee.z.row_mut(i), layer)? }
        Ok(thee)
    })().context(|| format!("{nombre}: no ActivationList created."))
}
