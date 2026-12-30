// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Matrix_and_Pitch.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Pitch_to_Matrix(me: &Pitch) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut you = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, 1.0, 1, 1.0, 1.0)?;
        for i in 1..=me.nx {
            let value = me.frames[u(i)].candidates[u(1)].frequency;
            you.z[p(1, i)] = if Pitch_util_frequencyIsVoiced(value, me.ceiling) { me.frames[u(i)].candidates[u(1)].frequency } else { 0.0 };
        }
        Ok(you)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}
pub fn Matrix_to_Pitch(me: &Matrix) -> R<Pitch> {
    (|| -> R<Pitch> {
        let mut you = Pitch_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 5000.0, 2)?;
        for i in 1..=me.nx {
            let frame = &mut you.frames[u(i)];
            if me.z[p(1, i)] == 0.0 {
                Pitch_Frame_init(frame, 1);
                frame.candidates[u(1)].frequency = 0.0;
                frame.candidates[u(1)].strength = 0.4;
            } else {
                Pitch_Frame_init(frame, 2);
                frame.intensity = 1.0;
                frame.candidates[u(1)].frequency = me.z[p(1, i)];
                frame.candidates[u(1)].strength = 0.9;
                frame.candidates[u(2)].frequency = 0.0;
                frame.candidates[u(2)].strength = 0.4;
            }
        }
        Ok(you)
    })().context(|| format!("{}: not converted to Pitch.", messageName(me)))
}

