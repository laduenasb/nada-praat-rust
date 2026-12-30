// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Art_Speaker_to_VocalTract.cpp. Copyright (C) 1992-2005,2008,2011,2015-2017,2019 Paul Boersma
use super::*;
use praat_objetos::clases::{Speaker};
pub fn Art_Speaker_to_VocalTract(art: &Art, speaker: &Speaker) -> R<VocalTract> {
    let mut T = Speaker_to_Delta(speaker);
    Art_Speaker_intoDelta(art, speaker, &mut T);
    let sectionLength = 0.001;
    let mut area = vec![];
    for t in &T[38..=64] { for _ in 0..Melder_iround(t.Dxeq / sectionLength)?.max(0) { area.push(t.Dyeq * t.Dzeq) } }
    let mut thee = VocalTract_create(area.len() as i64, sectionLength);
    for (i, x) in area.iter().enumerate() { thee.z[(1, i + 1)] = *x }
    Ok(thee)
}
