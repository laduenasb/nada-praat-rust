// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_quantity.cpp (Copyright (C) 2015-2018,2023 Paul Boersma).

const TEXTOS: [[&str; 4]; 5] = [
    ["", "", "", ""],
    ["Time", "Time (s)", "seconds", "s"],
    ["Frequency", "Frequency (Hz)", "Hertz", "Hz"],
    ["Frequency", "Frequency (Bark)", "Bark", "Bark"],
    ["Distance from glottis", "Distance from glottis (m)", "metres", "m"],
];

pub fn MelderQuantity_getText(quantity: usize) -> &'static str { TEXTOS[quantity][0] }
pub fn MelderQuantity_getWithUnitText(quantity: usize) -> &'static str { TEXTOS[quantity][1] }
pub fn MelderQuantity_getLongUnitText(quantity: usize) -> &'static str { TEXTOS[quantity][2] }
pub fn MelderQuantity_getShortUnitText(quantity: usize) -> &'static str { TEXTOS[quantity][3] }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn textos() {
        assert_eq!([MelderQuantity_getText(1), MelderQuantity_getWithUnitText(2), MelderQuantity_getLongUnitText(4), MelderQuantity_getShortUnitText(3)], ["Time", "Frequency (Hz)", "metres", "Bark"]);
    }
}
