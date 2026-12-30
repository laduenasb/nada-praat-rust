// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/SoundSet.cpp (Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
fn sonido(me: &SoundSet, i: i64) -> &Sound { me.items[u(i)].as_any().downcast_ref().expect("Sound") }
// REVISAR: campo o:Function.nx
pub fn SoundSet_getMinimumNumberOfSamples(me: &SoundSet) -> i64 {
    let mut result = INTEGER_MAX;
    for isound in 1..=me.items.len() as i64 {
        if sonido(me, isound).nx < result {
            result = sonido(me, isound).nx;
        }
    }
    result
}
pub fn SoundSet_getRandomizedPatterns(me: &SoundSet, numberOfPatterns: i64, patternSize: i64) -> R<MAT> {
    (|| -> R<MAT> {
        let minimumNumberOfSamples = SoundSet_getMinimumNumberOfSamples(me);
        if !(patternSize <= minimumNumberOfSamples) { return throw(format!("The pattern size cannot be {}, because there is a Sound that is only {} samples long.", patternSize, minimumNumberOfSamples)); }
        let mut result = MAT::zero((numberOfPatterns) as usize, (patternSize) as usize);
        for ipattern in 1..=numberOfPatterns {
            let soundNumber = NUMrandomInteger(1, me.items.len() as i64);
            let sound = sonido(me, soundNumber);
            let numberOfSamples = sound.nx;
            let endSample = NUMrandomInteger(patternSize, numberOfSamples);
            let startSample = endSample - (patternSize - 1);
            let samples = sound.z.row(1 as usize);
            asigna(result.row_mut(ipattern as usize), part(&samples, startSample, endSample));
        }
        Ok(result)
    })().context(|| format!("{}: no randomize patterns gotten.", messageName(me)))
}
pub fn SoundSet_Table_getRandomizedPatterns(me: &SoundSet, thee: &mut Table, columnName: &str, numberOfPatterns: i64, inputSize: i64, outputSize: i64, mut out_inputs: Option<&mut PatternList>, mut out_outputs: Option<&mut PatternList>) -> R<()> {
    (|| -> R<()> {
        if !(thee.rows.at.len() as i64 == me.items.len() as i64) { return throw(format!("The number of rows of {} should be equal to the number of elements of {}", messageName(thee), messageName(me))); }
        let columnNumber = Table_columnNameToNumber_e(thee, columnName)?;
        let minimumNumberOfSamples = SoundSet_getMinimumNumberOfSamples(me);
        if !(inputSize <= minimumNumberOfSamples) { return throw(format!("The input size cannot be {}, because there is a Sound that is only {} samples long.", inputSize, minimumNumberOfSamples)); }
        Table_numericize_a(thee, columnNumber);
        let mut inputs = alg::PatternList_create(numberOfPatterns, inputSize);
        let mut outputs = alg::PatternList_create(numberOfPatterns, outputSize);
        for ipattern in 1..=numberOfPatterns {
            let soundNumber = NUMrandomInteger(1, me.items.len() as i64);
            let sound = sonido(me, soundNumber);
            let numberOfSamples = sound.nx;
            let endSample = NUMrandomInteger(inputSize, numberOfSamples);
            let startSample = endSample - (inputSize - 1);
            let samples = sound.z.row(1 as usize);
            asigna(inputs.z.row_mut(ipattern as usize), part(&samples, startSample, endSample));
            let classNumber = Melder_iround(thee.rows.at[u(soundNumber)].cells[u(columnNumber)].number)?;
            if !(classNumber >= 1 && classNumber <= outputSize) { return throw(format!("The class number should be between 1 and {}, not {}.", outputSize, classNumber)); }
            outputs.z[p(ipattern, classNumber)] = 1.0;
        }
        if let Some(out_inputs) = out_inputs.as_deref_mut() {
            *out_inputs = inputs;
        }
        if let Some(out_outputs) = out_outputs.as_deref_mut() {
            *out_outputs = outputs;
        }
        Ok(())
    })().context(|| format!("{} and {}: no randomized patterns gotten.", messageName(me), messageName(thee)))
}
