// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/IntensityTierArea.h y foned/IntensityTierArea.cpp: la zona de un IntensityTier.
//! Copyright (C) 1992-2005,2007,2009-2012,2015-2018,2020-2022 Paul Boersma (IntensityTierArea.h), 1992-2012,2015,2016,2018,2020-2022 Paul Boersma (IntensityTierArea.cpp).
use crate::*;

editor! { structIntensityTierArea as IntensityTierArea : structRealTierArea => structRealTierArea, structFunctionArea, structDataGui ; {} }
pub fn IntensityTierArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> IntensityTierArea { SoundArea_create_de(&cIntensityTierArea, structIntensityTierArea::default(), editable, optionalToCopy, boss) }
pub struct claseIntensityTierArea; pub const cIntensityTierArea: claseIntensityTierArea = claseIntensityTierArea;
impl Clase for claseIntensityTierArea {
    fn nombre(&self) -> &'static str { "IntensityTierArea" }
    fn madre(&self) -> &'static dyn Clase { &cRealTierArea }
    fn v_menuTitle(&self, _: DataGui) -> &'static str { "IntensityTier" }
    fn v_rightTickUnits(&self, _: DataGui) -> &'static str { " dB" }
    fn v_quantityText(&self, _: DataGui) -> &'static str { "Intensity (dB)" }
    fn v_setRangeTitle(&self, _: DataGui) -> &'static str { "Set intensity range..." }
    fn v_minimumLabelText(&self, _: DataGui) -> &'static str { "Minimum intensity (dB)" }
    fn v_maximumLabelText(&self, _: DataGui) -> &'static str { "Maximum intensity (dB)" }
}
