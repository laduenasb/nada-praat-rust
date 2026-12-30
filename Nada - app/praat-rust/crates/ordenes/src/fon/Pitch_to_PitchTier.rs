// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Pitch_to_PitchTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Pitch_to_PitchTier(me: &Pitch) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        let mut you = PitchTier_create(me.xmin, me.xmax)?;
        for i in 1..=me.nx {
            let frequency = me.frames[u(i)].candidates[u(1)].frequency;
            if Pitch_util_frequencyIsVoiced(frequency, me.ceiling) {
                let time = Sampled_indexToX(me, i);
                RealTier_addPoint(&mut you, time, frequency)?;
            }
        }
        Ok(you)
    })().context(|| format!("{}: not converted to PitchTier.", messageName(me)))
}
pub fn Pitch_PitchTier_to_Pitch(me: &Pitch, tier: &PitchTier) -> R<Pitch> {
    (|| -> R<Pitch> {
        if tier.points.at.len() as i64 == 0 {
            return throw("No pitch points.");
        }
        let mut you = copia(me);
        for iframe in 1..=me.nx {
            let frame = &mut you.frames[u(iframe)];
            let candidate = &mut frame.candidates[u(1)];
            if Pitch_util_frequencyIsVoiced(candidate.frequency, me.ceiling) {
                candidate.frequency = RealTier_getValueAtTime(tier, Sampled_indexToX(me, iframe));
            }
            candidate.strength = 0.9;
            frame.candidates.resize({ frame.nCandidates = 1; frame.nCandidates } as usize, Default::default());
        }
        Ok(you)
    })().context(|| format!("{} & {}: not converted to Pitch.", messageName(me), messageName(tier)))
}

