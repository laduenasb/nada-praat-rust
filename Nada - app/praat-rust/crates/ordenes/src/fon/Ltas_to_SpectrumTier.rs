// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Ltas_to_SpectrumTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: nombre classSpectrumTier
pub fn Ltas_to_SpectrumTier_peaks(me: &Ltas) -> R<SpectrumTier> {
    (|| -> R<SpectrumTier> {
        let thee = Vector_to_RealTier_peaks::<SpectrumTier>(me, 1)?;
        Ok(thee)
    })().context(|| format!("{}: peaks not analyzed as SpectrumTier.", messageName(me)))
}

