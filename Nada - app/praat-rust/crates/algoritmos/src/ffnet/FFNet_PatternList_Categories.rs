// SPDX-License-Identifier: GPL-3.0-or-later
//! FFNet/FFNet_PatternList_Categories.cpp (David Weenink 1994-2019).
use crate::comun::*;
use crate::dwsys::Index::{cadena, SimpleString_create};
use crate::dwtools::{Categories::*, Minimizers::Minimizer, PatternList::*};
use crate::ffnet::{FFNet::*, FFNet_ActivationList_Categories::*, FFNet_PatternList_ActivationList::*};
use praat_numeros::undefined;
use praat_objetos::clases::{Categories, FFNet, PatternList};

const ELEMENTOS: &str = "All PatternList elements should be in the interval [0, 1].\nYou could use \"Formula...\" to scale the PatternList values first.";
fn _FFNet_PatternList_Categories_checkDimensions(me: &FFNet, p: &PatternList, c: &Categories) -> R<()> {
    require(me.numberOfInputs == p.nx, || "The PatternList and the FFNet do not match.\nThe number of colums in the PatternList should equal the number of inputs in the FFNet.".into())?;
    require(p.ny == c.items.len() as integer, || "The PatternList and the categories do not match.\nThe number of rows in the PatternList should equal the number of categories.".into())?;
    require(_PatternList_checkElements(p), || ELEMENTOS.into())
}
pub fn FFNet_PatternList_Categories_getCosts_total(me: &mut FFNet, p: &PatternList, c: &Categories, costFunctionType: i32) -> f64 {
    match _FFNet_PatternList_Categories_checkDimensions(me, p, c).and_then(|_| FFNet_Categories_to_ActivationList(me, c)) {
        Ok(a) => FFNet_PatternList_ActivationList_getCosts_total(me, p, &a, costFunctionType),
        Err(_) => undefined,
    }
}
pub fn FFNet_PatternList_Categories_getCosts_average(me: &mut FFNet, p: &PatternList, c: &Categories, costFunctionType: i32) -> f64 { FFNet_PatternList_Categories_getCosts_total(me, p, c, costFunctionType) / p.ny as f64 }
pub fn FFNet_PatternList_Categories_learnSD(me: &mut FFNet, minimizer: &mut Option<Minimizer>, p: &PatternList, c: &Categories, maxNumOfEpochs: integer, tolerance: f64, learningRate: f64, momentum: f64, costFunctionType: i32) -> R<()> {
    _FFNet_PatternList_Categories_checkDimensions(me, p, c)?;
    let a = FFNet_Categories_to_ActivationList(me, c)?;
    FFNet_PatternList_ActivationList_learnSD(me, minimizer, p, &a, maxNumOfEpochs, tolerance, learningRate, momentum, costFunctionType);
    Ok(())
}
pub fn FFNet_PatternList_Categories_learnSM(me: &mut FFNet, minimizer: &mut Option<Minimizer>, p: &PatternList, c: &Categories, maxNumOfEpochs: integer, tolerance: f64, costFunctionType: i32) -> R<()> {
    _FFNet_PatternList_Categories_checkDimensions(me, p, c)?;
    let a = FFNet_Categories_to_ActivationList(me, c)?;
    FFNet_PatternList_ActivationList_learnSM(me, minimizer, p, &a, maxNumOfEpochs, tolerance, costFunctionType);
    Ok(())
}
pub fn FFNet_PatternList_to_Categories(me: &mut FFNet, thee: &PatternList, labeling: i32) -> R<Categories> {
    let nombre = messageName(me);
    (|| {
        require(me.outputCategories.is_some(), || "The FFNet has no output categories.".into())?;
        require(me.numberOfInputs == thee.nx, || format!("The number of colums in the PatternList ({}) should equal the number of inputs in the FFNet ({}).", thee.nx, me.numberOfInputs))?;
        require(_PatternList_checkElements(thee), || ELEMENTOS.into())?;
        let mut him = Categories_create();
        for k in 1..=thee.ny as usize {
            FFNet_propagate(me, thee.z.row(k));
            let index = FFNet_getWinningUnit(me, labeling) as usize;
            let Some(item) = me.outputCategories.as_ref().unwrap().items.get(index - 1) else { return throw(format!("No category for output unit {index}.")) };   // Praat lee fuera de la lista
            him.items.push(SimpleString_create(cadena(&**item)));
        }
        Ok(him)
    })().context(|| format!("{nombre}: no Categories created."))
}
