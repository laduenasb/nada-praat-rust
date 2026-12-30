// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Pitch_extensions.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
// REVISAR: instrucción: esperaba ] y hay: weakest = my candidates [ pos = i ] . strength ; if (
pub fn Pitch_Frame_addPitch(me: &mut Pitch_Frame, f: f64, strength: f64, maxnCandidates: i64) {
    let mut pos = 0;
    let mut weakest = 1e308;
    if me.nCandidates < maxnCandidates {
        me.candidates.resize({ me.nCandidates += 1; me.nCandidates } as usize, Default::default());
        pos = me.nCandidates;
    } else {
        for i in 1..=maxnCandidates {
            if me.candidates[u(i)].strength < weakest && me.candidates[u(i)].frequency > 0.0 {
                pos = i; weakest = me.candidates[u(i)].strength;
            }
        }
        if strength < weakest {
            pos = 0;
        }
    }
    if pos > 0 {
        me.candidates[u(pos)].frequency = f;
        me.candidates[u(pos)].strength = strength;
    }
}
// REVISAR: instrucción: esperaba ] y hay: strength = my candidates [ pos = i ] . strength ; if (
pub fn Pitch_Frame_getPitch(me: &Pitch_Frame, mut out_f: Option<&mut f64>, mut out_strength: Option<&mut f64>) {
    let mut pos = 1;
    let mut strength = -1.0;
    for i in 1..=me.nCandidates {
        if me.candidates[u(i)].strength > strength && me.candidates[u(i)].frequency > 0.0 {
            pos = i; strength = me.candidates[u(i)].strength;
        }
    }
    if let Some(out_f) = out_f.as_deref_mut() {
        *out_f = me.candidates[u(pos)].frequency;
    }
    if let Some(out_strength) = out_strength.as_deref_mut() {
        *out_strength = strength;
    }
}
// REVISAR: instrucción: esperaba ] y hay: strongest = my candidates [ pos = i ] . strength ; if (
pub fn Pitch_Frame_resizeStrengths(me: &mut Pitch_Frame, maxStrength: f64, unvoicedCriterium: f64) {
    let mut pos = 1;
    let mut strongest = me.candidates[u(1)].strength;
    for i in 2..=me.nCandidates {
        if me.candidates[u(i)].strength > strongest {
            pos = i; strongest = me.candidates[u(i)].strength;
        }
    }
    if strongest != 0.0 {
        for i in 1..=me.nCandidates {
            me.candidates[u(i)].strength *= maxStrength / strongest;
        }
    }
    if maxStrength < unvoicedCriterium {
        for i in 1..=me.nCandidates {
            if me.candidates[u(i)].frequency == 0.0 {
                pos = i;
                break;
            }
        }
    }
    if pos != 1 {
        let (a, b) = me.candidates.split_at_mut(u(pos));
        std::mem::swap(&mut a[0].frequency, &mut b[0].frequency);
        std::mem::swap(&mut a[0].strength, &mut b[0].strength);
    }
}
pub fn Pitch_scaleTime(me: &Pitch, scaleFactor: f64) -> R<Pitch> {
    (|| -> R<Pitch> {
        let mut dx = me.dx;
        let mut x1 = me.x1;
        let mut xmax = me.xmax;
        if scaleFactor != 1.0 {
            dx = me.dx * scaleFactor;
            x1 = fma(0.5, dx, me.xmin);
            xmax = fma(me.nx as f64, dx, me.xmin);
        }
        let mut thee = Pitch_create(me.xmin, xmax, me.nx, dx, x1, me.ceiling, 2)?;
        for i in 1..=me.nx {
            let mut f = me.frames[u(i)].candidates[u(1)].frequency;
            thee.frames[u(i)].candidates[u(1)].strength = me.frames[u(i)].candidates[u(1)].strength;
            f /= scaleFactor;
            if f < me.ceiling {
                thee.frames[u(i)].candidates[u(1)].frequency = f;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not scaled.", messageName(me)))
}
pub fn HertzToSpecial(value: f64, pitchUnit: kPitch_unit) -> f64 {
    (if pitchUnit == kPitch_unit::HERTZ { value } else { (if pitchUnit == kPitch_unit::HERTZ_LOGARITHMIC { (if value <= 0.0 { undefined } else { log10(value) }) } else { (if pitchUnit == kPitch_unit::MEL { NUMhertzToMel(value) } else { (if pitchUnit == kPitch_unit::LOG_HERTZ { (if value <= 0.0 { undefined } else { log10(value) }) } else { (if pitchUnit == kPitch_unit::SEMITONES_1 { (if value <= 0.0 { undefined } else { 12.0 * log(value / 1.0) / NUMln2 }) } else { (if pitchUnit == kPitch_unit::SEMITONES_100 { (if value <= 0.0 { undefined } else { 12.0 * log(value / 100.0) / NUMln2 }) } else { (if pitchUnit == kPitch_unit::SEMITONES_200 { (if value <= 0.0 { undefined } else { 12.0 * log(value / 200.0) / NUMln2 }) } else { (if pitchUnit == kPitch_unit::SEMITONES_440 { (if value <= 0.0 { undefined } else { 12.0 * log(value / 440.0) / NUMln2 }) } else { (if pitchUnit == kPitch_unit::ERB { NUMhertzToErb(value) } else { undefined }) }) }) }) }) }) }) }) })
}
pub fn SpecialToHertz(value: f64, pitchUnit: kPitch_unit) -> f64 {
    (if pitchUnit == kPitch_unit::HERTZ { value } else { (if pitchUnit == kPitch_unit::HERTZ_LOGARITHMIC { pow(10.0, value) } else { (if pitchUnit == kPitch_unit::MEL { NUMmelToHertz(value) } else { (if pitchUnit == kPitch_unit::LOG_HERTZ { pow(10.0, value) } else { (if pitchUnit == kPitch_unit::SEMITONES_1 { 1.0 * exp(value * (NUMln2 / 12.0)) } else { (if pitchUnit == kPitch_unit::SEMITONES_100 { 100.0 * exp(value * (NUMln2 / 12.0)) } else { (if pitchUnit == kPitch_unit::SEMITONES_200 { 200.0 * exp(value * (NUMln2 / 12.0)) } else { (if pitchUnit == kPitch_unit::SEMITONES_440 { 440.0 * exp(value * (NUMln2 / 12.0)) } else { (if pitchUnit == kPitch_unit::ERB { NUMerbToHertz(value) } else { undefined }) }) }) }) }) }) }) }) })
}
pub fn PitchTier_normalizePitchRange(me: &PitchTier, pitchMin_ref_Hz: f64, pitchMax_ref_Hz: f64, pitchMin_Hz: f64, pitchMax_Hz: f64, pitchUnit: kPitch_unit) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        let fminr = HertzToSpecial(pitchMin_ref_Hz, pitchUnit);
        let fmaxr = HertzToSpecial(pitchMax_ref_Hz, pitchUnit);
        let fmin = HertzToSpecial(pitchMin_Hz, pitchUnit);
        let fmax = HertzToSpecial(pitchMax_Hz, pitchUnit);
        if (isundef(fminr) || isundef(fmaxr) || isundef(fmin) || isundef(fmax)) { return throw("The conversion of a pitch value is not defined."); }
        let ranger = fmaxr - fminr;
        let range = fmax - fmin;
        if !(ranger >= 0.01 && range >= 0.01) { return throw("Pitch range too small."); }
        let fmidr = fminr + ranger / 2.0;
        let factor = ranger / range;
        let mut thee = copia(me);
        for i in 1..=me.points.at.len() as i64 {
            let point = &mut thee.points.at[u(i)];
            let mut f = HertzToSpecial(point.value, pitchUnit);
            f = factor * (f - fmidr);
            f = SpecialToHertz(f, pitchUnit);
            point.value = f;
        }
        Ok(thee)
    })().context(|| format!("{}: no PitchTier created.", messageName(me)))
}
pub fn PitchTier_to_Pitch(me: &PitchTier, dt: f64, pitchFloor: f64, pitchCeiling: f64) -> R<Pitch> {
    (|| -> R<Pitch> {
        if !(me.points.at.len() as i64 > 0) { return throw("The PitchTier is empty."); }
        if !(dt > 0.0) { return throw("The time step should be a positive number."); }
        if !(pitchFloor < pitchCeiling) { return throw("The pitch floor should be lower than the pitch ceiling."); }
        let tmin = me.xmin;
        let tmax = me.xmax;
        let t1 = me.xmin + dt / 2.0;
        let mut nt = Melder_ifloor((tmax - tmin - t1) / dt)?;
        if fma(nt as f64, dt, t1) < tmax {
            nt += 1;
        }
        if !(nt > 0) { return throw("Duration is too short."); }
        let mut thee = Pitch_create(tmin, tmax, nt, dt, t1, pitchCeiling, 1)?;
        for i in 1..=nt {
            let frame = &mut thee.frames[u(i)];
            let candidate = &mut frame.candidates[u(1)];
            let t = fma((i - 1) as f64, dt, t1);
            let mut f = RealTier_getValueAtTime(me, t);
            if f < pitchFloor || f > pitchCeiling {
                f = 0.0;
            }
            candidate.frequency = f;
        }
        Ok(thee)
    })().context(|| format!("{}: no Pitch created.", messageName(me)))
}
