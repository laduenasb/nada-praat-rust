// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/AmplitudeTierArea.h y foned/AmplitudeTierArea.cpp: la zona de un AmplitudeTier.
//! Copyright (C) 1992-2005,2007,2009-2012,2015-2018,2020-2022 Paul Boersma (AmplitudeTierArea.h), 1992-2012,2015,2016,2018,2020-2022 Paul Boersma (AmplitudeTierArea.cpp).
use crate::*;

editor! { structAmplitudeTierArea as AmplitudeTierArea : structRealTierArea => structRealTierArea, structFunctionArea, structDataGui ; {} }
pub fn AmplitudeTierArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> AmplitudeTierArea { SoundArea_create_de(&cAmplitudeTierArea, structAmplitudeTierArea::default(), editable, optionalToCopy, boss) }
pub struct claseAmplitudeTierArea; pub const cAmplitudeTierArea: claseAmplitudeTierArea = claseAmplitudeTierArea;
impl Clase for claseAmplitudeTierArea {
    fn nombre(&self) -> &'static str { "AmplitudeTierArea" }
    fn madre(&self) -> &'static dyn Clase { &cRealTierArea }
    fn v_menuTitle(&self, _: DataGui) -> &'static str { "AmplitudeTier" }
    fn v_rightTickUnits(&self, _: DataGui) -> &'static str { " Pa" }
    fn v_quantityText(&self, _: DataGui) -> &'static str { "Sound pressure (Pa)" }
    fn v_setRangeTitle(&self, _: DataGui) -> &'static str { "Set amplitude range..." }
    fn v_minimumLabelText(&self, _: DataGui) -> &'static str { "Minimum amplitude (Pa)" }
    fn v_maximumLabelText(&self, _: DataGui) -> &'static str { "Maximum amplitude (Pa)" }
}
