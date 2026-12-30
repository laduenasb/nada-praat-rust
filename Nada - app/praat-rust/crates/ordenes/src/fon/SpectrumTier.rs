// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/SpectrumTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn SpectrumTier_create(fmin: f64, fmax: f64) -> R<SpectrumTier> {
    (|| -> R<SpectrumTier> {
        let mut me = SpectrumTier::default();
        RealTier_init(&mut me, fmin, fmax);
        Ok(me)
    })().context(|| "SpectrumTier not created.".into())
}
pub fn SpectrumTier_list(me: &SpectrumTier, includeIndexes: bool, includeFrequency: bool, includePowerDensity: bool) -> R<()> {
    (|| -> R<()> {
        let table = SpectrumTier_downto_Table(me, includeIndexes, includeFrequency, includePowerDensity)?;
        Table_list(&table, false);
        Ok(())
    })().context(|| format!("{}: not listed.", messageName(me)))
}
pub fn SpectrumTier_downto_Table(me: &SpectrumTier, includeIndexes: bool, includeFrequency: bool, includePowerDensity: bool) -> R<Table> {
    Ok(RealTier_downto_Table(me, if includeIndexes { Some("index") } else { None }, if includeFrequency { Some("freq(Hz)") } else { None }, if includePowerDensity { Some("pow(dB/Hz)") } else { None })?)
}
pub fn Spectrum_to_SpectrumTier_peaks(me: &Spectrum) -> R<SpectrumTier> {
    (|| -> R<SpectrumTier> {
        let ltas = Spectrum_to_Ltas_1to1(me)?;
        let thee = Ltas_to_SpectrumTier_peaks(&ltas)?;
        Ok(thee)
    })().context(|| format!("{}: peaks not converted to SpectrumTier.", messageName(me)))
}

