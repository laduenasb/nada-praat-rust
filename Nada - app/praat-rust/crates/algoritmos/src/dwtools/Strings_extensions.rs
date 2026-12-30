// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Strings_extensions.cpp (David Weenink 1993-2012, 2015-2022, Paul Boersma 2015-2021).
use crate::comun::*;
use crate::dwsys::Permutation::{kStrings_sorting, Permutation_createAsSortingIndex};
use praat_objetos::clases::{Permutation, Strings};

pub fn Strings_to_Permutation(me: &Strings, sorting: kStrings_sorting) -> Permutation {
    let labels: Vec<_> = me.strings.iter().map(|s| s.clone().unwrap_or_default()).collect();
    Permutation_createAsSortingIndex(&labels, sorting)
}

pub fn Strings_Permutation_permuteStrings(me: &Strings, thee: &Permutation) -> R<Strings> {
    (|| {
        require(me.numberOfStrings == thee.numberOfElements, || "Strings_Permutation_permuteStrings: The number of strings and the number of elements in the Permutation should be equal.".into())?;
        let mut him = Strings::default();
        him.numberOfStrings = me.numberOfStrings;
        for &index in &thee.p {
            require(index >= 1 && index <= me.numberOfStrings, || "Invalid permutation index.".into())?;
            him.strings.push(me.strings[index as usize - 1].clone());
        }
        Ok(him)
    })().context(|| format!("{}: no permuted Strings created.", messageName(me)))
}
