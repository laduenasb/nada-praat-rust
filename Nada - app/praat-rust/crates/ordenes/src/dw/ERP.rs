// SPDX-License-Identifier: GPL-3.0-or-later
//! EEG/ERP.cpp (Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn ERP_getChannelNumber(me: &ERP, channelName: &str) -> i64 {
    for ichan in 1..=me.ny {
        if s(&me.channelNames[u(ichan)]) == channelName {
            return ichan;
        }
    }
    0
}
pub fn ERP_tabulate(me: &ERP, includeSampleNumbers: bool, includeTime: bool, timeDecimals: i64, mut voltageDecimals: i64, units: i64) -> R<Table> {
    let mut voltageScaling = 1.0;
    let mut unitText = "(V)";
    if units == 2 {
        voltageDecimals -= 6;
        voltageScaling = 1000000.0;
        unitText = "(uV)";
    }
    (|| -> R<Table> {
        let mut thee = Table_createWithoutColumnNames(me.nx, includeSampleNumbers as i64 + includeTime as i64 + me.ny)?;
        let mut icol = 0;
        if includeSampleNumbers {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "sample")?;
        }
        if includeTime {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "time(s)")?;
        }
        for ichan in 1..=me.ny {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, &format!("{}{}", s(&me.channelNames[u(ichan)]), unitText))?;
        }
        for isamp in 1..=me.nx {
            icol = 0;
            if includeSampleNumbers {
                Table_setNumericValue(&mut thee, isamp, { icol += 1; icol }, isamp as f64)?;
            }
            if includeTime {
                Table_setStringValue(&mut thee, isamp, { icol += 1; icol }, &ftoa::fixed(fma((isamp - 1) as f64, me.dx, me.x1), timeDecimals))?;
            }
            for ichan in 1..=me.ny {
                Table_setStringValue(&mut thee, isamp, { icol += 1; icol }, &ftoa::fixed(voltageScaling * me.z[p(ichan, isamp)], voltageDecimals))?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Table.", messageName(me)))
}
pub fn ERP_downto_Sound(me: &ERP) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound::default();
        Sound::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Sound.", messageName(me)))
}
