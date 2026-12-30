// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Excitations.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
fn excita(me: &ExcitationList, i: i64) -> &Excitation { me.items[u(i)].as_any().downcast_ref().expect("Excitation") }
// REVISAR: campo o:Function.nx
pub fn ExcitationList_addItem_copy(me: &mut ExcitationList, you: &Excitation) -> R<()> {
    (|| -> R<()> {
        if me.items.len() as i64 > 0 {
            if !(you.nx == excita(me, 1).nx) { return throw(format!("Dimension of {} should agree with the rest.", messageName(you))); }
        }
        let newItem = copia(you);
        me.items.push(Box::new(newItem));
        Ok(())
    })().context(|| format!("{}: item not added.", messageName(me)))
}
// REVISAR: campo o:OrderedOf.at; campo o:OrderedOf.size
pub fn ExcitationList_addItems(me: &mut ExcitationList, list: &[&Excitation]) -> R<()> {
    for x in list {
        ExcitationList_addItem_copy(me, x)?;
    }
    Ok(())
}
// REVISAR: función ExcitationList_create
pub fn Excitations_to_ExcitationList(me: &[&Excitation]) -> R<ExcitationList> {
    (|| -> R<ExcitationList> {
        let mut you = ExcitationList::default();
        ExcitationList_addItems(&mut you, me)?;
        Ok(you)
    })().context(|| "No ExcitationList created from Excitation(s).".into())
}
// REVISAR: campo o:Function.z
pub fn ExcitationList_to_PatternList(me: &ExcitationList, mut join: i64) -> R<PatternList> {
    (|| -> R<PatternList> {
        let excitation = excita(me, 1);
        if join < 1 {
            join = 1;
        }
        if !(me.items.len() as i64 % join == 0) { return throw("Number of rows should be a multiple of the join."); }
        let mut thee = alg::PatternList_create(me.items.len() as i64 / join, join * excitation.nx);
        let mut r = 0;
        let mut c = 1;
        for i in 1..=me.items.len() as i64 {
            let z = excita(me, i).z.row(1);
            if (i - 1) % join == 0 {
                r += 1;
                c = 1;
            }
            for j in 1..=excitation.nx {
                thee.z[p(r, c)] = z[u(j)]; c += 1;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: no PatternList created.", messageName(me)))
}
// REVISAR: campo o:Function.z
pub fn ExcitationList_to_TableOfReal(me: &ExcitationList) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let excitation = excita(me, 1);
        let mut thee = TableOfReal_create(me.items.len() as i64, excitation.nx)?;
        for i in 1..=me.items.len() as i64 {
            let z = excita(me, i).z.row(1);
            for j in 1..=excitation.nx {
                thee.data[p(i, j)] = z[u(j)];
            }
        }
        Ok(thee)
    })().context(|| format!("{}: TableOfReal not created.", messageName(me)))
}
pub fn ExcitationList_extractItem(me: &ExcitationList, item: i64) -> R<Excitation> {
    (|| -> R<Excitation> {
        if !(item > 0 && item <= me.items.len() as i64) { return throw(format!("Item number should be in the range [1, {}].", me.items.len() as i64)); }
        let mut thee = copia(excita(me, item));
        thee.name = excita(me, item).name.clone();
        Ok(thee)
    })().context(|| format!("{}: Excitation not extracted.", messageName(me)))
}
