// SPDX-License-Identifier: GPL-3.0-or-later
//! EEG/EEG.cpp (Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
// EEG.h
pub fn EEG_getNumberOfCapElectrodes(me: &EEG) -> i64 { (me.numberOfChannels - 1) & !15 }
pub fn EEG_getNumberOfExtraSensors(me: &EEG) -> i64 { if me.numberOfChannels == 1 { 0 } else if me.numberOfChannels & 1 != 0 { 1 } else { 8 } }
pub fn EEG_getNumberOfExternalElectrodes(me: &EEG) -> i64 { me.numberOfChannels - EEG_getNumberOfCapElectrodes(me) - EEG_getNumberOfExtraSensors(me) }
pub fn EEG_extractSound(me: &EEG) -> R<Sound> { Ok(copia(me.sound.as_deref().unwrap())) }
pub fn EEG_extractTextGrid(me: &EEG) -> R<TextGrid> { Ok(copia(me.textgrid.as_deref().unwrap())) }
pub fn EEG_init(me: &mut EEG, tmin: f64, tmax: f64) {
    me.xmin = tmin;
    me.xmax = tmax;
}
pub fn EEG_create(tmin: f64, tmax: f64) -> R<EEG> {
    (|| -> R<EEG> {
        let mut me = EEG::default();
        EEG_init(&mut me, tmin, tmax);
        Ok(me)
    })().context(|| "EEG object not created.".into())
}
pub fn EEG_getChannelNumber(me: &EEG, channelName: &str) -> i64 {
    for ichan in 1..=me.numberOfChannels {
        if s(&me.channelNames[u(ichan)]) == channelName {
            return ichan;
        }
    }
    0
}
pub fn detrend(channel: &mut [f64]) {
    let firstValue = channel[u(1)];
    let lastValue = channel[u(channel.len() as i64)];
    channel[u(channel.len() as i64)] = 0.0;
    channel[u(1)] = channel[u(channel.len() as i64)];
    for isamp in 2..channel.len() as i64 {
        channel[u(isamp)] -= fma((isamp as f64 - 1.0), lastValue, (channel.len() as i64 - isamp) as f64 * firstValue) / (channel.len() as i64 - 1) as f64;
    }
}
// REVISAR: función EEG_getNumberOfExtraSensors
pub fn EEG_detrend(me: &mut EEG) {
    for ichan in 1..=me.numberOfChannels - EEG_getNumberOfExtraSensors(me) {
        detrend(me.sound.as_mut().unwrap().z.row_mut(ichan as usize));
    }
}
// REVISAR: función EEG_getNumberOfExtraSensors
pub fn EEG_filter(me: &mut EEG, lowFrequency: f64, lowWidth: f64, highFrequency: f64, highWidth: f64, doNotch50Hz: bool) -> R<()> {
    (|| -> R<()> {
        for ichan in 1..=me.numberOfChannels - EEG_getNumberOfExtraSensors(me) {
            let channel = Sound_extractChannel(me.sound.as_ref().unwrap(), ichan)?;
            let mut spec = Sound_to_Spectrum(&channel, true)?;
            Spectrum_passHannBand(&mut spec, lowFrequency, 0.0, lowWidth);
            Spectrum_passHannBand(&mut spec, 0.0, highFrequency, highWidth);
            if doNotch50Hz {
                Spectrum_stopHannBand(&mut spec, 48.0, 52.0, 1.0);
            }
            let him = Spectrum_to_Sound(&spec)?;
            { let nx = me.sound.as_ref().unwrap().nx; asigna(me.sound.as_mut().unwrap().z.row_mut(ichan as usize), part(&him.z.row(1 as usize), 1, nx)); }
        }
        Ok(())
    })().context(|| format!("{}: not filtered.", messageName(me)))
}
pub fn EEG_setChannelName(me: &mut EEG, channelNumber: i64, newName: &str) {
    me.channelNames[u(channelNumber)] = Some(newName.to_string());
}
// REVISAR: función EEG_getNumberOfCapElectrodes; función EEG_getNumberOfExternalElectrodes
pub fn EEG_setExternalElectrodeNames(me: &mut EEG, nameExg1: &str, nameExg2: &str, nameExg3: &str, nameExg4: &str, nameExg5: &str, nameExg6: &str, nameExg7: &str, nameExg8: &str) -> R<()> {
    if EEG_getNumberOfExternalElectrodes(me) != 8 {
        return throw("There aren't 8 external electrodes.");
    }
    let firstExternalElectrode = EEG_getNumberOfCapElectrodes(me) + 1;
    EEG_setChannelName(me, firstExternalElectrode, nameExg1);
    EEG_setChannelName(me, firstExternalElectrode + 1, nameExg2);
    EEG_setChannelName(me, firstExternalElectrode + 2, nameExg3);
    EEG_setChannelName(me, firstExternalElectrode + 3, nameExg4);
    EEG_setChannelName(me, firstExternalElectrode + 4, nameExg5);
    EEG_setChannelName(me, firstExternalElectrode + 5, nameExg6);
    EEG_setChannelName(me, firstExternalElectrode + 6, nameExg7);
    EEG_setChannelName(me, firstExternalElectrode + 7, nameExg8);
    Ok(())
}
// REVISAR: función EEG_getNumberOfExtraSensors
pub fn EEG_subtractReference(me: &mut EEG, channelName1: &str, channelName2: &str) -> R<()> {
    let channelNumber1 = EEG_getChannelNumber(me, channelName1);
    if channelNumber1 == 0 {
        return throw(format!("{}: no channel named “{}”.", messageName(me), channelName1));
    }
    let channelNumber2 = EEG_getChannelNumber(me, channelName2);
    if channelNumber2 == 0 && car(channelName2, 0) != '\0' {
        return throw(format!("{}: no channel named “{}”.", messageName(me), channelName2));
    }
    let numberOfElectrodeChannels = me.numberOfChannels - EEG_getNumberOfExtraSensors(me);
    for isamp in 1..=me.sound.as_ref().unwrap().nx {
        let referenceValue = (if channelNumber2 == 0 { me.sound.as_ref().unwrap().z[p(channelNumber1, isamp)] } else { 0.5 * (me.sound.as_ref().unwrap().z[p(channelNumber1, isamp)] + me.sound.as_ref().unwrap().z[p(channelNumber2, isamp)]) });
        for i in 1..=numberOfElectrodeChannels { me.sound.as_mut().unwrap().z[p(i, isamp)] -= referenceValue }
    }
    Ok(())
}
// REVISAR: función EEG_getNumberOfExtraSensors
pub fn EEG_subtractMeanChannel(me: &mut EEG, fromChannel: i64, toChannel: i64) -> R<()> {
    if fromChannel < 1 || fromChannel > me.numberOfChannels {
        return throw(format!("No channel {}.", fromChannel));
    }
    if toChannel < 1 || toChannel > me.numberOfChannels {
        return throw(format!("No channel {}.", toChannel));
    }
    if fromChannel > toChannel {
        return throw(format!("Channel range cannot run from {} to {}. Please reverse.", fromChannel, toChannel));
    }
    let numberOfElectrodeChannels = me.numberOfChannels - EEG_getNumberOfExtraSensors(me);
    for isamp in 1..=me.sound.as_ref().unwrap().nx {
        let referenceValue = NUMmean(part(&columna(&me.sound.as_ref().unwrap().z, isamp as usize).vec(), fromChannel, toChannel));
        for i in 1..=numberOfElectrodeChannels { me.sound.as_mut().unwrap().z[p(i, isamp)] -= referenceValue }
    }
    Ok(())
}
pub fn EEG_setChannelToZero(me: &mut EEG, channelNumber: i64) -> R<()> {
    (|| -> R<()> {
        if channelNumber < 1 || channelNumber > me.numberOfChannels {
            return throw(format!("No channel {}.", channelNumber));
        }
        llena(me.sound.as_mut().unwrap().z.row_mut(channelNumber as usize), 0.0);
        Ok(())
    })().context(|| format!("{}: channel {} not set to zero.", messageName(me), channelNumber))
}
pub fn EEG_setChannelToZero_bis(me: &mut EEG, channelName: &str) -> R<()> {
    (|| -> R<()> {
        let channelNumber = EEG_getChannelNumber(me, channelName);
        if channelNumber == 0 {
            return throw(format!("No channel named “{}”.", channelName));
        }
        EEG_setChannelToZero(me, channelNumber)?;
        Ok(())
    })().context(|| format!("{}: channel {} not set to zero.", messageName(me), channelName))
}
pub fn EEG_removeTriggers(me: &mut EEG, which: kMelder_string, criterion: &str) -> R<()> {
    (|| -> R<()> {
        if (me.textgrid.as_ref().unwrap().tiers.as_ref().unwrap().items.len() as i64) < 2 || !(s(&funcion(&*me.textgrid.as_ref().unwrap().tiers.as_ref().unwrap().items[u(2)]).name) == "Trigger") {
            return throw(format!("{} does not have a Trigger channel.", messageName(me)));
        }
        TextGrid_removePoints(me.textgrid.as_mut().unwrap(), 2, which, criterion)?;
        Ok(())
    })().context(|| format!("{}: triggers not removed.", messageName(me)))
}
pub fn EEG_extractChannel(me: &EEG, channelNumber: i64) -> R<EEG> {
    (|| -> R<EEG> {
        if channelNumber < 1 || channelNumber > me.numberOfChannels {
            return throw(format!("No channel {}.", channelNumber));
        }
        let mut thee = EEG_create(me.xmin, me.xmax)?;
        thee.numberOfChannels = 1;
        thee.channelNames = vec![None; (1) as usize];
        thee.channelNames[u(1)] = me.channelNames[u(1)].clone();
        thee.sound = Some(Box::new(Sound_extractChannel(me.sound.as_ref().unwrap(), channelNumber)?));
        thee.textgrid = me.textgrid.clone();
        Ok(thee)
    })().context(|| format!("{}: channel {} not extracted.", messageName(me), channelNumber))
}
pub fn EEG_extractChannel_bis(me: &EEG, channelName: &str) -> R<EEG> {
    (|| -> R<EEG> {
        let channelNumber = EEG_getChannelNumber(me, channelName);
        if channelNumber == 0 {
            return throw(format!("No channel named “{}”.", channelName));
        }
        Ok(EEG_extractChannel(me, channelNumber)?)
    })().context(|| format!("{}: channel {} not extracted.", messageName(me), channelName))
}
pub fn EEG_extractChannels(me: &EEG, channelNumbers: &[i64]) -> R<EEG> {
    (|| -> R<EEG> {
        let numberOfChannels = channelNumbers.len() as i64;
        if !(numberOfChannels > 0) { return throw("The number of channels should be greater than 0."); }
        let mut you = EEG_create(me.xmin, me.xmax)?;
        you.sound = Some(Box::new(Sound_extractChannels(me.sound.as_ref().unwrap(), channelNumbers)?));
        you.numberOfChannels = numberOfChannels;
        you.channelNames = vec![None; (numberOfChannels) as usize];
        for ichan in 1..=numberOfChannels {
            let originalChannelNumber = channelNumbers[u(ichan)];
            you.channelNames[u(ichan)] = me.channelNames[u(originalChannelNumber)].clone();
        }
        you.textgrid = me.textgrid.clone();
        Ok(you)
    })().context(|| format!("{}: channels not extracted.", messageName(me)))
}
pub fn Sound_removeChannel(me: &mut Sound, channelNumber: i64) -> R<()> {
    (|| -> R<()> {
        if !(channelNumber >= 1 && channelNumber <= me.ny) { return throw(format!("No channel {}.", channelNumber)); }
        if !(me.ny > 1) { return throw("Cannot remove last remaining channel."); }
        for ichan in channelNumber..me.ny {
            { let v = me.z.row((ichan + 1) as usize).to_vec(); asigna(me.z.row_mut(ichan as usize), &v) }
        }
        me.ymax -= 1.0;
        me.ny -= 1;
        Ok(())
    })().context(|| format!("{}: channel {} not removed.", messageName(me), channelNumber))
}
pub fn EEG_removeChannel(me: &mut EEG, channelNumber: i64) -> R<()> {
    (|| -> R<()> {
        if channelNumber < 1 || channelNumber > me.numberOfChannels {
            return throw(format!("No channel {}.", channelNumber));
        }
        for ichan in channelNumber..me.numberOfChannels {
            me.channelNames[u(ichan)] = me.channelNames[u(ichan + 1)].clone();
        }
        me.channelNames[u(me.numberOfChannels)] = Default::default();
        me.numberOfChannels -= 1;
        Sound_removeChannel(me.sound.as_mut().unwrap(), channelNumber)?;
        Ok(())
    })().context(|| format!("{}: channel {} not removed.", messageName(me), channelNumber))
}
pub fn EEG_removeChannel_bis(me: &mut EEG, channelName: &str) -> R<()> {
    (|| -> R<()> {
        let channelNumber = EEG_getChannelNumber(me, channelName);
        if channelNumber == 0 {
            return throw(format!("No channel named \"{}\".", channelName));
        }
        EEG_removeChannel(me, channelNumber)?;
        Ok(())
    })().context(|| format!("{}: channel {} not removed.", messageName(me), channelName))
}
// REVISAR: campo o:OrderedOf.at; campo o:OrderedOf.size; función SoundList_create; nombre OrderedOf; nombre structTextGrid; nombre textgridList
pub fn EEGs_concatenate(me: &[&EEG]) -> R<EEG> {
    (|| -> R<EEG> {
        if me.is_empty() {
            return throw("Cannot concatenate zero EEG objects.");
        }
        let first = me[u(1)];
        let numberOfChannels = first.numberOfChannels;
        let mut channelNames = first.channelNames.to_vec();
        for ieeg in 2..=me.len() as i64 {
            let other = me[u(ieeg)];
            if other.numberOfChannels != numberOfChannels {
                return throw(format!("The number of channels of {} does not match the number of channels of {}.", messageName(other), messageName(first)));
            }
            for ichan in 1..=numberOfChannels {
                if !(s(&other.channelNames[u(ichan)]) == s(&channelNames[u(ichan)])) {
                    return throw(format!("Channel {} has a different name in {} ({}) than in {} ({}).", ichan, messageName(other), s(&other.channelNames[u(ichan)]), messageName(first), s(&channelNames[u(ichan)])));
                }
            }
        }
        let soundList: Vec<&Sound> = me.iter().map(|x| x.sound.as_deref().unwrap()).collect();
        let textgridList: Vec<&TextGrid> = me.iter().map(|x| x.textgrid.as_deref().unwrap()).collect();
        let mut thee = EEG::default();
        thee.numberOfChannels = numberOfChannels;
        thee.channelNames = std::mem::take(&mut channelNames);
        thee.sound = Some(Box::new(Sounds_concatenate(&soundList, 0.0)?));
        thee.textgrid = Some(Box::new(TextGrids_concatenate(&textgridList)?));
        thee.xmin = thee.textgrid.as_ref().unwrap().xmin;
        thee.xmax = thee.textgrid.as_ref().unwrap().xmax;
        Ok(thee)
    })().context(|| "TextGrids not concatenated.".into())
}
pub fn EEG_extractPart(me: &EEG, tmin: f64, tmax: f64, preserveTimes: bool) -> R<EEG> {
    (|| -> R<EEG> {
        let mut thee = EEG::default();
        thee.numberOfChannels = me.numberOfChannels;
        thee.channelNames = me.channelNames.to_vec();
        thee.sound = Some(Box::new(Sound_extractPart(me.sound.as_ref().unwrap(), tmin, tmax, kSound_windowShape::RECTANGULAR, 1.0, preserveTimes)?));
        thee.textgrid = Some(Box::new(TextGrid_extractPart(me.textgrid.as_ref().unwrap(), tmin, tmax, preserveTimes)?));
        thee.xmin = thee.textgrid.as_ref().unwrap().xmin;
        thee.xmax = thee.textgrid.as_ref().unwrap().xmax;
        Ok(thee)
    })().context(|| format!("{}: part not extracted.", messageName(me)))
}
pub fn EEG_replaceTextGrid(me: &mut EEG, textgrid: &TextGrid) -> R<Option<Box<TextGrid>>> {
    (|| -> R<Option<Box<TextGrid>>> {
        Ok(me.textgrid.replace(Box::new(copia(textgrid))))
    })().context(|| format!("{}: TextGrid not replaced with {}.", messageName(me), messageName(textgrid)))
}
pub fn EEG_to_MixingMatrix(me: &EEG, startTime: f64, endTime: f64, numberOfCrossCorrelations: i64, lagStep: f64, maxNumberOfIterations: i64, tol: f64, method: i64) -> R<MixingMatrix> {
    (|| -> R<MixingMatrix> {
        let tables = Sound_to_CrossCorrelationTableList(me.sound.as_ref().unwrap(), startTime, endTime, numberOfCrossCorrelations, lagStep)?;
        let mut thee = alg::MixingMatrix_create(me.sound.as_ref().unwrap().ny, me.sound.as_ref().unwrap().ny)?;
        alg::MixingMatrix_setRandomGauss(&mut thee, 0.0, 1.0);
        for ichan in 1..=me.numberOfChannels {
            TableOfReal_setRowLabel(&mut thee, ichan, s(&me.channelNames[u(ichan)]))?;
            TableOfReal_setColumnLabel(&mut thee, ichan, &format!("ic{}", ichan))?;
        }
        MixingMatrix_CrossCorrelationTableList_improveUnmixing(&mut thee, &tables, maxNumberOfIterations, tol, method)?;
        Ok(thee)
    })().context(|| format!("{}: no MixingMatrix created.", messageName(me)))
}
pub fn EEG_MixingMatrix_to_EEG_unmix(me: &EEG, you: &MixingMatrix) -> R<EEG> {
    if !(me.numberOfChannels == you.numberOfRows) { return throw(format!("To be able to unmix, the number of channels in {} ({}) should be equal to the number of rows in {} ({}).", messageName(me), me.numberOfChannels, messageName(you), you.numberOfRows)); }
    for ichan in 1..=you.numberOfRows {
        if !(s(&me.channelNames[u(ichan)]) == s(&you.rowLabels[u(ichan)])) { return throw(format!("To be able to unmix, the name of channel {} should be the same in {} (where it is {}) as in {} (where it is {}).", ichan, messageName(me), s(&me.channelNames[u(ichan)]), messageName(you), s(&you.rowLabels[u(ichan)]))); }
    }
    let mut him = EEG_create(me.xmin, me.xmax)?;
    him.sound = Some(Box::new(Sound_MixingMatrix_unmix(me.sound.as_ref().unwrap(), you)?));
    him.textgrid = me.textgrid.clone();
    him.numberOfChannels = you.numberOfColumns;
    him.channelNames = you.columnLabels.to_vec();
    Ok(him)
}
pub fn EEG_MixingMatrix_to_EEG_mix(me: &EEG, you: &MixingMatrix) -> R<EEG> {
    if !(me.numberOfChannels == you.numberOfColumns) { return throw(format!("To be able to mix, the number of channels in {} ({}) should be equal to the number of columns in {} ({}).", messageName(me), me.numberOfChannels, messageName(you), you.numberOfColumns)); }
    for ichan in 1..=you.numberOfColumns {
        if !(s(&me.channelNames[u(ichan)]) == s(&you.columnLabels[u(ichan)])) { return throw(format!("To be able to mix, the name of channel {} should be the same in {} (where it is {}) as in {} (where it is {}).", ichan, messageName(me), s(&me.channelNames[u(ichan)]), messageName(you), s(&you.columnLabels[u(ichan)]))); }
    }
    let mut him = EEG_create(me.xmin, me.xmax)?;
    him.sound = Some(Box::new(Sound_MixingMatrix_mix(me.sound.as_ref().unwrap(), you)?));
    him.textgrid = me.textgrid.clone();
    him.numberOfChannels = you.numberOfRows;
    him.channelNames = you.rowLabels.to_vec();
    Ok(him)
}
