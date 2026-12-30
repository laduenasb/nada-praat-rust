// SPDX-License-Identifier: GPL-3.0-or-later
//! La zona de un OptimalCeilingTier.
//! Traducido de dwtools/OptimalCeilingTierArea.h y dwtools/OptimalCeilingTierArea.cpp (David Weenink); el aviso de derechos completo está en el original.
use crate::*;

editor! { structOptimalCeilingTierArea as OptimalCeilingTierArea : structRealTierArea => structRealTierArea, structFunctionArea, structDataGui ; {} }
pub fn OptimalCeilingTierArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> OptimalCeilingTierArea { SoundArea_create_de(&cOptimalCeilingTierArea, structOptimalCeilingTierArea::default(), editable, optionalToCopy, boss) }
pub struct claseOptimalCeilingTierArea; pub const cOptimalCeilingTierArea: claseOptimalCeilingTierArea = claseOptimalCeilingTierArea;
impl Clase for claseOptimalCeilingTierArea {
    fn nombre(&self) -> &'static str { "OptimalCeilingTierArea" }
    fn madre(&self) -> &'static dyn Clase { &cRealTierArea }
    fn v_menuTitle(&self, _: DataGui) -> &'static str { "OptimalCeilingTier" }
    fn v_rightTickUnits(&self, _: DataGui) -> &'static str { " Hz" }
    fn v_quantityText(&self, _: DataGui) -> &'static str { "Frequency (Hz)" }
    fn v_setRangeTitle(&self, _: DataGui) -> &'static str { "Set frequency range..." }
    fn v_minimumLabelText(&self, _: DataGui) -> &'static str { "Minimum frequency (Hz)" }
    fn v_maximumLabelText(&self, _: DataGui) -> &'static str { "Maximum frequency (Hz)" }
}
