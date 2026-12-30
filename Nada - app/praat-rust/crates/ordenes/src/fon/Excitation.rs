// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Excitation.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Excitation_create(frequencyStep: f64, numberOfFrequencies: i64) -> R<Excitation> {
    (|| -> R<Excitation> {
        let mut me = Excitation::default();
        Matrix_init(&mut me, 0.0, numberOfFrequencies as f64 * frequencyStep, numberOfFrequencies, frequencyStep, 0.5 * frequencyStep, 1.0, 1.0, 1, 1.0, 1.0)?;
        Ok(me)
    })().context(|| "Excitation not created.".into())
}
pub fn Excitation_getDistance(me: &Excitation, thee: &Excitation) -> f64 {
    let mut distance = Largo::from(0.0);
    let mut mean = Largo::from(0.0);
    for i in 1..=me.nx {
        let dper = me.z[p(1, i)] - thee.z[p(1, i)];
        mean += Largo::from(dper);
        distance += Largo::from(dper * dper);
    }
    mean /= Largo::from(me.nx as f64);
    distance /= Largo::from(me.nx as f64);
    sqrt(distance.f64())
}
pub fn Excitation_getLoudness(me: &Excitation) -> f64 {
    let mut loudness = Largo::from(0.0);
    for i in 1..=me.nx {
        loudness += Largo::from(pow(2.0, (me.z[p(1, i)] - 40.0) / 10.0));
    }
    me.dx * loudness.f64()
}
pub fn Excitation_to_Matrix(me: &Excitation) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix::default();
        Matrix::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}
pub fn Matrix_to_Excitation(me: &Matrix) -> R<Excitation> {
    (|| -> R<Excitation> {
        let mut thee = Excitation::default();
        Matrix::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Excitation.", messageName(me)))
}

