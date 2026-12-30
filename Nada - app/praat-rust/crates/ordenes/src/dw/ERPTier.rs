// SPDX-License-Identifier: GPL-3.0-or-later
//! EEG/ERPTier.cpp (Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn ERPTier_getChannelNumber(me: &ERPTier, channelName: &str) -> i64 {
    for ichan in 1..=me.numberOfChannels {
        if s(&me.channelNames[u(ichan)]) == channelName {
            return ichan;
        }
    }
    0
}
pub fn ERPTier_getMean(me: &ERPTier, pointNumber: i64, channelNumber: i64, tmin: f64, tmax: f64) -> R<f64> {
    if pointNumber < 1 || pointNumber > me.points.at.len() as i64 {
        return Ok(undefined);
    }
    if channelNumber < 1 || channelNumber > me.numberOfChannels {
        return Ok(undefined);
    }
    let point = &me.points.at[u(pointNumber)];
    Ok(Vector_getMean(point.erp.as_ref().unwrap(), tmin, tmax, channelNumber)?)
}
pub fn ERPTier_getMean_bis(me: &ERPTier, pointNumber: i64, channelName: &str, tmin: f64, tmax: f64) -> R<f64> {
    Ok(ERPTier_getMean(me, pointNumber, ERPTier_getChannelNumber(me, channelName), tmin, tmax)?)
}
// REVISAR: función EEG_getNumberOfExtraSensors
pub fn EEG_PointProcess_to_ERPTier(me: &EEG, events: &PointProcess, fromTime: f64, toTime: f64) -> R<ERPTier> {
    (|| -> R<ERPTier> {
        let mut thee = ERPTier::default();
        Function_init(&mut thee, fromTime, toTime);
        thee.numberOfChannels = me.numberOfChannels - EEG_getNumberOfExtraSensors(me);
        thee.channelNames = part(&me.channelNames, 1, thee.numberOfChannels).to_vec().to_vec();
        let numberOfEvents = events.nt;
        let soundDuration = toTime - fromTime;
        let samplingPeriod = me.sound.as_ref().unwrap().dx;
        let numberOfSamples = Melder_ifloor(soundDuration / samplingPeriod)? + 1;
        if numberOfSamples < 1 {
            return throw("Time window too short.");
        }
        let midTime = 0.5 * (fromTime + toTime);
        let soundPhysicalDuration = numberOfSamples as f64 * samplingPeriod;
        let firstTime = fma(0.5, samplingPeriod, fma(-0.5, soundPhysicalDuration, midTime));
        for ievent in 1..=numberOfEvents {
            let eegEventTime = events.t[u(ievent)];
            let mut event = ERPPoint::default();
            event.number = eegEventTime;
            event.erp = Some(Box::new(Sound_create(thee.numberOfChannels, fromTime, toTime, numberOfSamples, samplingPeriod, firstTime)?));
            let erpEventTime = 0.0;
            let eegSample = 1.0 + (eegEventTime - me.sound.as_ref().unwrap().x1) / samplingPeriod;
            let erpSample = 1.0 + (erpEventTime - firstTime) / samplingPeriod;
            let sampleDifference = Melder_iround(eegSample - erpSample)?;
            for ichannel in 1..=thee.numberOfChannels {
                for isample in 1..=numberOfSamples {
                    let jsample = isample + sampleDifference;
                    event.erp.as_mut().unwrap().z[p(ichannel, isample)] = if jsample < 1 || jsample > me.sound.as_ref().unwrap().nx { 0.0 } else { me.sound.as_ref().unwrap().z[p(ichannel, jsample)] };
                }
            }
            thee.points.at.push(event);
        }
        Ok(thee)
    })().context(|| format!("{}: ERP analysis not performed.", messageName(me)))
}
pub fn EEG_to_ERPTier_bit(me: &EEG, fromTime: f64, toTime: f64, markerBit: i64) -> R<ERPTier> {
    (|| -> R<ERPTier> {
        let events = TextGrid_getStartingPoints(me.textgrid.as_ref().unwrap(), markerBit, kMelder_string::EQUAL_TO, "1")?;
        let thee = EEG_PointProcess_to_ERPTier(me, &events, fromTime, toTime)?;
        Ok(thee)
    })().context(|| format!("{}: ERPTier not created.", messageName(me)))
}
pub fn TextGrid_getStartingPoints_multiNumeric(me: &TextGrid, number: u16) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut thee: Option<PointProcess> = None;
        let numberOfBits = me.tiers.as_ref().unwrap().items.len() as i64;
        // En C un desplazamiento de más de 31 bits se reduce módulo 32.
        let puesto = |ibit: i64| number as i32 & 1i32.wrapping_shl(ibit as u32) != 0;
        for ibit in 0..numberOfBits {
            TextGrid_checkSpecifiedTierIsIntervalTier(me, ibit + 1)?;
            if puesto(ibit) {
                let bitEvents = TextGrid_getStartingPoints(me, ibit + 1, kMelder_string::EQUAL_TO, "1")?;
                thee = Some(match &thee { Some(x) => PointProcesses_intersection(x, &bitEvents)?, None => bitEvents });
            }
        }
        for ibit in 0..numberOfBits {
            let bitEvents = TextGrid_getStartingPoints(me, ibit + 1, kMelder_string::EQUAL_TO, "1")?;
            if !puesto(ibit) {
                thee = Some(match &thee { Some(x) => PointProcesses_difference(x, &bitEvents)?, None => PointProcess_create(me.xmin, me.xmax, 10)? });
            }
        }
        Ok(thee.unwrap_or_default())
    })().context(|| format!("{}: starting points not converted to PointProcess.", messageName(me)))
}
pub fn EEG_to_ERPTier_marker(me: &EEG, fromTime: f64, toTime: f64, marker: u16) -> R<ERPTier> {
    (|| -> R<ERPTier> {
        let events = TextGrid_getStartingPoints_multiNumeric(me.textgrid.as_ref().unwrap(), marker)?;
        let thee = EEG_PointProcess_to_ERPTier(me, &events, fromTime, toTime)?;
        Ok(thee)
    })().context(|| format!("{}: ERPTier not created.", messageName(me)))
}
pub fn EEG_to_ERPTier_triggers(me: &EEG, fromTime: f64, toTime: f64, which: kMelder_string, criterion: &str) -> R<ERPTier> {
    (|| -> R<ERPTier> {
        let events = TextGrid_getPoints(me.textgrid.as_ref().unwrap(), 2, which, criterion)?;
        let thee = EEG_PointProcess_to_ERPTier(me, &events, fromTime, toTime)?;
        Ok(thee)
    })().context(|| format!("{}: ERPTier not created.", messageName(me)))
}
pub fn EEG_to_ERPTier_triggers_preceded(me: &EEG, fromTime: f64, toTime: f64, which: kMelder_string, criterion: &str, precededBy: kMelder_string, criterion_precededBy: &str) -> R<ERPTier> {
    (|| -> R<ERPTier> {
        let events = TextGrid_getPoints_preceded(me.textgrid.as_ref().unwrap(), 2, which, criterion, precededBy, criterion_precededBy)?;
        let thee = EEG_PointProcess_to_ERPTier(me, &events, fromTime, toTime)?;
        Ok(thee)
    })().context(|| format!("{}: ERPTier not created.", messageName(me)))
}
pub fn ERPTier_subtractBaseline(me: &mut ERPTier, tmin: f64, tmax: f64) -> R<()> {
    let numberOfEvents = me.points.at.len() as i64;
    if numberOfEvents < 1 {
        return Ok(());
    }
    let firstEvent = &me.points.at[u(1)];
    let numberOfChannels = firstEvent.erp.as_ref().unwrap().ny;
    let numberOfSamples = firstEvent.erp.as_ref().unwrap().nx;
    for ievent in 1..=numberOfEvents {
        let event = &mut me.points.at[u(ievent)];
        for ichannel in 1..=numberOfChannels {
            let mean = Vector_getMean(event.erp.as_ref().unwrap(), tmin, tmax, ichannel)?;
            let channel = event.erp.as_mut().unwrap().z.row_mut(ichannel as usize);
            for isample in 1..=numberOfSamples {
                channel[u(isample)] -= mean;
            }
        }
    }
    Ok(())
}
pub fn ERPTier_rejectArtefacts(me: &mut ERPTier, threshold: f64) {
    let numberOfEvents = me.points.at.len() as i64;
    if numberOfEvents < 1 {
        return;
    }
    let firstEvent = &me.points.at[u(1)];
    let numberOfChannels = firstEvent.erp.as_ref().unwrap().ny;
    let numberOfSamples = firstEvent.erp.as_ref().unwrap().nx;
    if numberOfSamples < 1 {
        return;
    }
    for ievent in (1..=numberOfEvents).rev() {
        let event = &me.points.at[u(ievent)];
        let mut minimum = event.erp.as_ref().unwrap().z[p(1, 1)];
        let mut maximum = minimum;
        for ichannel in 1..=(numberOfChannels & !15) {
            let channel = event.erp.as_ref().unwrap().z.row(ichannel as usize);
            for isample in 1..=numberOfSamples {
                let value = channel[u(isample)];
                if value < minimum {
                    minimum = value;
                }
                if value > maximum {
                    maximum = value;
                }
            }
        }
        if minimum < -threshold || maximum > threshold {
            me.points.at.remove(u(ievent));
        }
    }
}
// REVISAR: campo o:Sound.structSound; función ERPTier_checkEventNumber; instrucción: esperaba ; y hay: ; event -> erp -> structSound :: v1_copy ( thee . get ( )
pub fn ERPTier_extractERP(me: &ERPTier, eventNumber: i64) -> R<ERP> {
    (|| -> R<ERP> {
        let numberOfEvents = me.points.at.len() as i64;
        if numberOfEvents < 1 {
            return throw("No events.");
        }
        if eventNumber < 1 { return throw(format!("The specified event number is {} but should have been positive.", eventNumber)) }
        if eventNumber > numberOfEvents { return throw(format!("The specified event number ({}) exceeds the number of events ({}).", eventNumber, numberOfEvents)) }
        let event = &me.points.at[u(eventNumber)];
        let mut thee = ERP::default();
        *(&mut *thee as &mut Sound) = (*(&**event.erp.as_ref().unwrap() as &Sound)).clone();
        thee.channelNames = me.channelNames.to_vec();
        Ok(thee)
    })().context(|| format!("{}: ERP not extracted.", messageName(me)))
}
// REVISAR: campo o:Sound.structSound; instrucción: esperaba ; y hay: ; firstEvent -> erp -> structSound :: v1_copy ( mean . get ( )
pub fn ERPTier_to_ERP_mean(me: &ERPTier) -> R<ERP> {
    (|| -> R<ERP> {
        let numberOfEvents = me.points.at.len() as i64;
        if numberOfEvents < 1 {
            return throw("No events.");
        }
        let firstEvent = &me.points.at[u(1)];
        let mut mean = ERP::default();
        *(&mut *mean as &mut Sound) = (*(&**firstEvent.erp.as_ref().unwrap() as &Sound)).clone();
        for ievent in 2..=numberOfEvents {
            let event = &me.points.at[u(ievent)];
            for (a, b) in mean.z.cells.iter_mut().zip(&event.erp.as_ref().unwrap().z.cells) { *a += b }
        }
        for v_ in &mut mean.z.cells.iter_mut() { *v_ *= 1.0 / numberOfEvents as f64; }
        mean.channelNames = me.channelNames.to_vec();
        Ok(mean)
    })().context(|| format!("{}: mean not computed.", messageName(me)))
}
pub fn ERPTier_extractEventsWhereColumn_number(me: &ERPTier, table: &mut Table, columnNumber: i64, which: kMelder_number, criterion: f64) -> R<ERPTier> {
    (|| -> R<ERPTier> {
        Table_checkSpecifiedColumnNumberWithinRange(table, columnNumber)?;
        Table_numericize_a(table, columnNumber);
        if me.points.at.len() as i64 != table.rows.at.len() as i64 {
            return throw(format!("{} & {}: the number of rows in the table ({}) doesn't match the number of events ({}).", messageName(me), messageName(table), table.rows.at.len() as i64, me.points.at.len() as i64));
        }
        let mut thee = ERPTier::default();
        Function_init(&mut thee, me.xmin, me.xmax);
        thee.numberOfChannels = me.numberOfChannels;
        thee.channelNames = me.channelNames.to_vec();
        for ievent in 1..=me.points.at.len() as i64 {
            let oldEvent = &me.points.at[u(ievent)];
            let row = &table.rows.at[u(ievent)];
            if Melder_numberMatchesCriterion(row.cells[u(columnNumber)].number, which, criterion) {
                let mut newEvent = copia(oldEvent);
                thee.points.at.push(std::mem::take(&mut newEvent));
            }
        }
        if thee.points.at.len() as i64 == 0 {
            Melder_warning("No event matches criterion.");
        }
        Ok(thee)
    })().context(|| format!("{}: events not extracted.", messageName(me)))
}
pub fn ERPTier_extractEventsWhereColumn_string(me: &ERPTier, table: &Table, columnNumber: i64, which: kMelder_string, criterion: &str) -> R<ERPTier> {
    (|| -> R<ERPTier> {
        Table_checkSpecifiedColumnNumberWithinRange(table, columnNumber)?;
        if me.points.at.len() as i64 != table.rows.at.len() as i64 {
            return throw(format!("{} & {}: the number of rows in the table ({}) doesn't match the number of events ({}).", messageName(me), messageName(table), table.rows.at.len() as i64, me.points.at.len() as i64));
        }
        let mut thee = ERPTier::default();
        Function_init(&mut thee, me.xmin, me.xmax);
        thee.numberOfChannels = me.numberOfChannels;
        thee.channelNames = me.channelNames.to_vec();
        for ievent in 1..=me.points.at.len() as i64 {
            let oldEvent = &me.points.at[u(ievent)];
            let row = &table.rows.at[u(ievent)];
            if Melder_stringMatchesCriterion(s(&row.cells[u(columnNumber)].string), which, criterion, true)? {
                let mut newEvent = copia(oldEvent);
                thee.points.at.push(std::mem::take(&mut newEvent));
            }
        }
        if thee.points.at.len() as i64 == 0 {
            Melder_warning("No event matches criterion.");
        }
        Ok(thee)
    })().context(|| format!("{}: events not extracted.", messageName(me)))
}
