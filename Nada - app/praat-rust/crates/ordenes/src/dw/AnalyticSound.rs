// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/AnalyticSound.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn AnalyticSound_v_getValueAtSample(me: &AnalyticSound, isamp: i64, which: i64, _nada: i64) -> f64 {
    let mut value = 0.0;
    if which == 0 {
        value = sqrt(sqr(me.z[p(1, isamp)]) + sqr(me.z[p(2, isamp)]));
    } else {
        value = me.z[p(which, isamp)];
    }
    value
}
pub fn AnalyticSound_create(xmin: f64, xmax: f64, nx: i64, dx: f64, x1: f64) -> R<AnalyticSound> {
    (|| -> R<AnalyticSound> {
        let mut me = AnalyticSound::default();
        Matrix_init(&mut me, xmin, xmax, nx, dx, x1, 1.0, 2.0, 2, 1.0, 1.0)?;
        Ok(me)
    })().context(|| "AnalyticSound not created.".into())
}
pub fn Spectrum_into_AnalyticSound(me: &mut Spectrum, thee: &mut AnalyticSound) -> R<()> {
    (|| -> R<()> {
        let mut him = Spectrum_to_Sound(me)?;
        let nx = min(him.nx, thee.nx);
        asigna(part_mut(thee.z.row_mut(1 as usize), 1, nx), part(&him.z.row(1 as usize), 1, nx));
        alg::Spectrum_shiftPhaseBy90Degrees(me);
        him = Spectrum_to_Sound(me)?;
        asigna(part_mut(thee.z.row_mut(2 as usize), 1, nx), part(&him.z.row(1 as usize), 1, nx));
        alg::Spectrum_unshiftPhaseBy90Degrees(me);
        Ok(())
    })().context(|| format!("{}: cannot {}", messageName(me), messageName(thee)))
}
pub fn Sound_into_AnalyticSound(me: &Sound, thee: &mut AnalyticSound) -> R<()> {
    (|| -> R<()> {
        let nx = min(me.nx, thee.nx);
        let mut spectrum = Sound_to_Spectrum(me, false)?;
        alg::Spectrum_shiftPhaseBy90Degrees(&mut spectrum);
        let hilbert = Spectrum_to_Sound(&spectrum)?;
        asigna(part_mut(thee.z.row_mut(1 as usize), 1, nx), part(&me.z.row(1 as usize), 1, nx));
        asigna(part_mut(thee.z.row_mut(2 as usize), 1, nx), part(&hilbert.z.row(1 as usize), 1, nx));
        Ok(())
    })().context(|| format!("{}: could not convert to AnalyticSound {}", messageName(me), messageName(thee)))
}
pub fn Sound_to_AnalyticSound(me: &Sound) -> R<AnalyticSound> {
    (|| -> R<AnalyticSound> {
        let mut thee = AnalyticSound_create(me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        let spectrum = Sound_to_Spectrum(me, false)?;
        Sound_into_AnalyticSound(me, &mut thee)?;
        Ok(thee)
    })().context(|| format!("{}: could not create AnalyticSound.", messageName(me)))
}
pub fn AnalyticSound_to_Sound(me: &AnalyticSound) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound_create(me.ny, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        asigna(thee.z.row_mut(1 as usize), me.z.row(1 as usize));
        asigna(thee.z.row_mut(2 as usize), me.z.row(2 as usize));
        Ok(thee)
    })().context(|| format!("{}: could not create AnalyticSound.", messageName(me)))
}
pub fn AnalyticSound_to_Intensity(me: &AnalyticSound) -> R<Intensity> {
    (|| -> R<Intensity> {
        let mut thee = Intensity_create(me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        for i in 1..=me.nx {
            let power_rehearingThreshold = max(sqr(AnalyticSound_v_getValueAtSample(me, i, 0, 0)) / 4.0e-10, 1e-30);
            thee.z[p(1, i)] = 10.0 * log10(power_rehearingThreshold);
        }
        Ok(thee)
    })().context(|| format!("{}: could not create Intensity.", messageName(me)))
}
