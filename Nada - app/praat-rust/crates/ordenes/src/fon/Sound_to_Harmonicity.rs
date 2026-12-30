// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_to_Harmonicity.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Sound_to_Harmonicity_ac(me: &Sound, dt: f64, pitchFloor: f64, silenceThreshold: f64, periodsPerWindow: f64) -> R<Harmonicity> {
    (|| -> R<Harmonicity> {
        let pitch = Sound_to_Pitch_any(me, 1, periodsPerWindow, dt, pitchFloor, 0.5 / me.dx, 15, silenceThreshold, 0.0, 0.0, 0.0, 0.0)?;
        let mut thee = Harmonicity_create(me.xmin, me.xmax, pitch.nx, pitch.dx, pitch.x1)?;
        for i in 1..=thee.nx {
            if pitch.frames[u(i)].candidates[u(1)].frequency == 0.0 {
                thee.z[p(1, i)] = -200.0;
            } else {
                let r = pitch.frames[u(i)].candidates[u(1)].strength;
                thee.z[p(1, i)] = (if r <= 1e-15 { -150.0 } else { if r > 1.0 - 1e-15 { 150.0 } else { 10.0 * log10(r / (1.0 - r)) } });
            }
        }
        Ok(thee)
    })().context(|| format!("{}: harmonicity analysis (ac) not performed.", messageName(me)))
}
pub fn Sound_to_Harmonicity_cc(me: &Sound, dt: f64, pitchFloor: f64, silenceThreshold: f64, periodsPerWindow: f64) -> R<Harmonicity> {
    (|| -> R<Harmonicity> {
        let pitch = Sound_to_Pitch_any(me, 3, periodsPerWindow, dt, pitchFloor, 0.5 / me.dx, 15, silenceThreshold, 0.0, 0.0, 0.0, 0.0)?;
        let mut thee = Harmonicity_create(me.xmin, me.xmax, pitch.nx, pitch.dx, pitch.x1)?;
        for i in 1..=thee.nx {
            if pitch.frames[u(i)].candidates[u(1)].frequency == 0.0 {
                thee.z[p(1, i)] = -200.0;
            } else {
                let r = pitch.frames[u(i)].candidates[u(1)].strength;
                thee.z[p(1, i)] = (if r <= 1e-15 { -150.0 } else { if r > 1.0 - 1e-15 { 150.0 } else { 10.0 * log10(r / (1.0 - r)) } });
            }
        }
        Ok(thee)
    })().context(|| format!("{}: harmonicity analysis (cc) not performed.", messageName(me)))
}

