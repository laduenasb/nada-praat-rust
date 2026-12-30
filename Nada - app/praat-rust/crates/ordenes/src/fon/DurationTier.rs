// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/DurationTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn DurationTier_create(tmin: f64, tmax: f64) -> R<DurationTier> {
    (|| -> R<DurationTier> {
        let mut me = DurationTier::default();
        RealTier_init(&mut me, tmin, tmax);
        Ok(me)
    })().context(|| "DurationTier not created.".into())
}
pub fn PointProcess_upto_DurationTier(me: &PointProcess) -> R<DurationTier> {
    (|| -> R<DurationTier> {
        let mut thee = DurationTier_create(me.xmin, me.xmax)?;
        for i in 1..=me.nt {
            RealTier_addPoint(&mut thee, me.t[u(i)], 1.0)?;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to DurationTier.", messageName(me)))
}
pub fn RealTier_to_DurationTier(me: &RealTier) -> R<DurationTier> {
    (|| -> R<DurationTier> {
        let mut thee = DurationTier::default();
        RealTier::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to DurationTier.", messageName(me)))
}

