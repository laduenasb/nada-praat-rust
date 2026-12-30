// SPDX-License-Identifier: GPL-3.0-or-later
//! FFNet/FFNet_ActivationList_Categories.cpp (David Weenink 1997-2019).
use crate::comun::*;
use crate::dwsys::Index::*;
use crate::dwtools::{ActivationList::*, Categories::*};
use praat_numeros::NUMrandomUniform;
use praat_objetos::clases::{ActivationList, Categories, FFNet};

fn winnerTakesAll(activation: &[f64]) -> usize {
    let (mut pos, mut max) = (0, activation[0]);
    for (i, x) in activation.iter().enumerate().skip(1) { if *x > max { max = *x; pos = i } }
    pos
}
fn stochastic(activation: &[f64]) -> usize {
    let number = NUMrandomUniform(0.0, activation.iter().fold(0.0, |s, x| s + x));
    let mut lower = 0.0;
    for (i, x) in activation.iter().enumerate() { lower += x; if number < lower { return i } }
    activation.len()
}
pub fn FFNet_ActivationList_to_Categories(me: &FFNet, activation: &ActivationList, labeling: i32) -> R<Categories> {
    (|| {
        let Some(c) = &me.outputCategories else { return throw("No Categories (has the FFNet been trained yet?).") };
        require(me.numberOfOutputs == activation.nx, || "Number of columns and number of outputs should be equal.".into())?;
        let mut thee = Categories_create();
        for i in 1..=activation.ny as usize {
            let index = if labeling == 2 { stochastic(activation.z.row(i)) } else { winnerTakesAll(activation.z.row(i)) };
            let Some(item) = c.items.get(index) else { return throw(format!("No category for output unit {}.", index + 1)) };   // Praat lee fuera de la lista
            thee.items.push(SimpleString_create(cadena(&**item)));
        }
        Ok(thee)
    })().context(|| format!("{}: no Categories created.", messageName(me)))
}
pub fn FFNet_Categories_to_ActivationList(me: &FFNet, thee: &Categories) -> R<ActivationList> {
    (|| {
        let uniq = Categories_selectUniqueItems(thee);
        let Some(c) = &me.outputCategories else { return throw("The FFNet does not have categories.") };
        require(OrderedOfString_containSameElements(&uniq.items, &c.items), || "The Categories should match the categories of the FFNet.".into())?;
        let mut him = ActivationList_create(thee.items.len() as integer, me.numberOfOutputs);
        for (i, x) in thee.items.iter().enumerate() {
            let pos = OrderedOfString_indexOfItem(&c.items, cadena(&**x));
            require(pos > 0, || format!("The FFNet doesn't know the category {}.", cadena(&**x)))?;
            him.z[(i + 1, pos as usize)] = 1.0;
        }
        Ok(him)
    })().context(|| format!("{}: no ActivationList created.", messageName(me)))
}
