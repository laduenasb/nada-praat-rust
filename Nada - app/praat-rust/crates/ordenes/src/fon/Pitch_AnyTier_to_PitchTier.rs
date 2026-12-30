// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Pitch_AnyTier_to_PitchTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: campo .at; campo .size; campo o:AnyTier.points
pub fn PitchTier_AnyTier_to_PitchTier(pitch: &PitchTier, tier: &dyn PorTiempo) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        if pitch.points.at.len() as i64 == 0 {
            return throw("No pitch points.");
        }
        let mut thee = PitchTier_create(if pitch.xmin < tier.f().xmin { pitch.xmin } else { tier.f().xmin }, if pitch.xmax > tier.f().xmax { pitch.xmax } else { tier.f().xmax })?;
        for ipoint in 1..=tier.n() {
            let time = tier.num(ipoint);
            let frequency = RealTier_getValueAtTime(pitch, time);
            RealTier_addPoint(&mut thee, time, frequency)?;
        }
        Ok(thee)
    })().context(|| format!("{} & {}: not converted to PitchTier.", messageName(pitch), messageName(tier)))
}
// REVISAR: campo .at; campo .size; campo o:AnyTier.points; nombre Pitch_LINEAR
pub fn Pitch_AnyTier_to_PitchTier(pitch: &Pitch, tier: &dyn PorTiempo, checkMethod: i64) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        if checkMethod == 2 {
            let temp = Pitch_to_PitchTier(pitch)?;
            return Ok(PitchTier_AnyTier_to_PitchTier(&temp, tier)?);
        }
        let mut thee = PitchTier_create(if pitch.xmin < tier.f().xmin { pitch.xmin } else { tier.f().xmin }, if pitch.xmax > tier.f().xmax { pitch.xmax } else { tier.f().xmax })?;
        for ipoint in 1..=tier.n() {
            let time = tier.num(ipoint);
            let frequency = Pitch_getValueAtTime(pitch, time, kPitch_unit::HERTZ, Pitch_LINEAR != 0)?;
            if isundef(frequency) && checkMethod != 0 {
                return throw(format!("No periodicity at time {} seconds.", d(time)));
            }
            RealTier_addPoint(&mut thee, time, frequency)?;
        }
        Ok(thee)
    })().context(|| format!("{} & {}: not converted to PitchTier.", messageName(pitch), messageName(tier)))
}

