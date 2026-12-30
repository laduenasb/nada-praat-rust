// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Cochleagram_and_Excitation.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Cochleagram_to_Excitation(me: &Cochleagram, t: f64) -> R<Excitation> {
    (|| -> R<Excitation> {
        let mut column = Matrix_xToNearestColumn(me, t)?;
        if column < 1 {
            column = 1;
        }
        if column > me.nx {
            column = me.nx;
        }
        let mut thee = Excitation_create(me.dy, me.ny)?;
        for ifreq in 1..=me.ny {
            thee.z[p(1, ifreq)] = me.z[p(ifreq, column)];
        }
        Ok(thee)
    })().context(|| format!("{}: slice at time {} seconds not extracted to Excitation.", messageName(me), d(t)))
}

