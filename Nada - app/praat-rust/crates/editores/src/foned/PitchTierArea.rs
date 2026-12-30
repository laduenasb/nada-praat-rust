// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/PitchTierArea.h y foned/PitchTierArea.cpp: la zona de un PitchTier.
//! Copyright (C) 1992-2005,2007,2009-2012,2015-2018,2020-2022 Paul Boersma (PitchTierArea.h), 1992-2012,2015,2016,2018,2020-2022 Paul Boersma (PitchTierArea.cpp).
use crate::*;

editor! { structPitchTierArea as PitchTierArea : structRealTierArea => structRealTierArea, structFunctionArea, structDataGui ; {} }
pub fn PitchTierArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> PitchTierArea { SoundArea_create_de(&cPitchTierArea, structPitchTierArea::default(), editable, optionalToCopy, boss) }
pub struct clasePitchTierArea; pub const cPitchTierArea: clasePitchTierArea = clasePitchTierArea;
impl Clase for clasePitchTierArea {
    fn nombre(&self) -> &'static str { "PitchTierArea" }
    fn madre(&self) -> &'static dyn Clase { &cRealTierArea }
    fn v_menuTitle(&self, _: DataGui) -> &'static str { "PitchTier" }
    fn v_minimumLegalY(&self, _: DataGui) -> f64 { 0.0 }
    fn v_rightTickUnits(&self, _: DataGui) -> &'static str { " Hz" }
    fn v_quantityText(&self, _: DataGui) -> &'static str { "Frequency (Hz)" }
    fn v_setRangeTitle(&self, _: DataGui) -> &'static str { "Set frequency range..." }
    fn v_minimumLabelText(&self, _: DataGui) -> &'static str { "Minimum frequency (Hz)" }
    fn v_maximumLabelText(&self, _: DataGui) -> &'static str { "Maximum frequency (Hz)" }
}
