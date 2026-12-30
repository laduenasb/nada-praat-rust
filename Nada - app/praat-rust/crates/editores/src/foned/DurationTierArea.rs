// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/DurationTierArea.h y foned/DurationTierArea.cpp: la zona de un DurationTier.
//! Copyright (C) 1992-2005,2007,2009-2012,2014-2018,2020-2022 Paul Boersma (DurationTierArea.h), 1992-2012,2014-2016,2018,2020,2022 Paul Boersma (DurationTierArea.cpp).
use crate::*;

editor! { structDurationTierArea as DurationTierArea : structRealTierArea => structRealTierArea, structFunctionArea, structDataGui ; {} }
pub fn DurationTierArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> DurationTierArea { SoundArea_create_de(&cDurationTierArea, structDurationTierArea::default(), editable, optionalToCopy, boss) }
pub struct claseDurationTierArea; pub const cDurationTierArea: claseDurationTierArea = claseDurationTierArea;
impl Clase for claseDurationTierArea {
    fn nombre(&self) -> &'static str { "DurationTierArea" }
    fn madre(&self) -> &'static dyn Clase { &cRealTierArea }
    fn v_menuTitle(&self, _: DataGui) -> &'static str { "DurationTier" }
    fn v_minimumLegalY(&self, _: DataGui) -> f64 { 0.0 }
    fn v_rightTickUnits(&self, _: DataGui) -> &'static str { "" }
    fn v_quantityText(&self, _: DataGui) -> &'static str { "Relative duration" }
    fn v_setRangeTitle(&self, _: DataGui) -> &'static str { "Set duration range..." }
    fn v_minimumLabelText(&self, _: DataGui) -> &'static str { "Minimum duration" }
    fn v_maximumLabelText(&self, _: DataGui) -> &'static str { "Maximum duration" }
    fn v9_repairPreferences(&self, dg: DataGui) {
        if dg.iR("dataFreeMinimum") > 1.0 { dg.setInstancePref("dataFreeMinimum", praat_melder::ftoa::atof(dg.dS("dataFreeMinimum"))) }
        if dg.iR("dataFreeMaximum") < 1.0 { dg.setInstancePref("dataFreeMaximum", praat_melder::ftoa::atof(dg.dS("dataFreeMaximum"))) }
        Melder_assert(dg.iR("dataFreeMinimum") < dg.iR("dataFreeMaximum"));
        cRealTierArea.v9_repairPreferences(dg);
    }
}
