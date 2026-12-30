// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/EEG_extensions.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn EEG_copyWithoutSound(me: &EEG) -> R<EEG> {
    (|| -> R<EEG> {
        let mut thee = EEG_create(me.xmin, me.xmax)?;
        thee.numberOfChannels = me.numberOfChannels;
        thee.textgrid = me.textgrid.clone();
        thee.channelNames = me.channelNames.to_vec();
        Ok(thee)
    })().context(|| format!("{}: not copied.", messageName(me)))
}
pub fn EEG_channelNames_to_channelNumbers(me: &EEG, channelNames: &[String]) -> R<Vec<i64>> {
    (|| -> R<Vec<i64>> {
        let mut channelNumbers = vec![0; (channelNames.len() as i64) as usize];
        for i in 1..=channelNames.len() as i64 {
            for j in 1..=me.numberOfChannels {
                if &channelNames[u(i)] == s(&me.channelNames[u(j)]) {
                    channelNumbers[u(i)] = j;
                }
            }
            if !(channelNumbers[u(i)] != 0) { return throw(format!("Channel name \"{}\" not found.", channelNames[u(i)])); }
        }
        Ok(channelNumbers)
    })().context(|| format!("{}: channelNames not found.", messageName(me)))
}
// REVISAR: campo .string; función MelderString_append; función MelderString_copy; instrucción: esperaba ; y hay: { autoMelderString name ; const conststring32 zero = U"0" ;; nombre autoMelderString; nombre name
pub fn EEG_setChannelNames_selected(me: &mut EEG, precursor: &str, channelNumbers: &[i64]) {
    for i in 1..=channelNumbers.len() as i64 {
        let ancho = if me.numberOfChannels > 100 { 3 } else { 2 };
        EEG_setChannelName(me, channelNumbers[u(i)], &format!("{precursor}{i:0ancho$}"));
    }
}
pub fn EEG_to_CrossCorrelationTable(me: &EEG, mut startTime: f64, mut endTime: f64, lagStep: f64, channels: &[i64]) -> R<CrossCorrelationTable> {
    (|| -> R<CrossCorrelationTable> {
        if startTime == endTime {
            startTime = me.xmin;
            endTime = me.xmax;
        }
        if startTime < me.xmin {
            startTime = me.xmin;
        }
        if endTime > me.xmax {
            endTime = me.xmax;
        }
        let thee = EEG_extractPart(me, startTime, endTime, true)?;
        let soundPart = Sound_extractChannels(thee.sound.as_ref().unwrap(), channels)?;
        let mut him = Sound_to_CrossCorrelationTable(&soundPart, startTime, endTime, lagStep)?;
        for i in 1..=channels.len() as i64 {
            let ichannel = channels[u(i)];
            let label = s(&me.channelNames[u(ichannel)]);
            TableOfReal_setRowLabel(&mut him, i, label)?;
            TableOfReal_setColumnLabel(&mut him, i, label)?;
        }
        Ok(him)
    })().context(|| format!("{}: no CrossCorrelationTable calculated.", messageName(me)))
}
// REVISAR: campo o:CrossCorrelationTable.structCrossCorrelationTable; instrucción: esperaba ; y hay: ( Covariance ) ; thy structCrossCorrelationTable :: v1_copy ( him . get ( )
pub fn EEG_to_Covariance(me: &EEG, startTime: f64, endTime: f64, channels: &[i64]) -> R<Covariance> {
    (|| -> R<Covariance> {
        let lagStep = 0.0;
        let thee = EEG_to_CrossCorrelationTable(me, startTime, endTime, lagStep, channels)?;
        let mut him = Covariance::default();
        *(&mut *him as &mut SSCP) = (*(&*thee as &SSCP)).clone();
        Ok(him)
    })().context(|| format!("{}: no Covariance calculated.", messageName(me)))
}
pub fn EEG_to_CrossCorrelationTableList(me: &EEG, mut startTime: f64, mut endTime: f64, numberOfCrossCorrelations: i64, lagStep: f64, channels: &[i64]) -> R<CrossCorrelationTableList> {
    (|| -> R<CrossCorrelationTableList> {
        if startTime == endTime {
            startTime = me.xmin;
            endTime = me.xmax;
        }
        if startTime < me.xmin {
            startTime = me.xmin;
        }
        if endTime > me.xmax {
            endTime = me.xmax;
        }
        let thee = EEG_extractPart(me, startTime, endTime, true)?;
        let soundPart = Sound_extractChannels(thee.sound.as_ref().unwrap(), channels)?;
        let him = Sound_to_CrossCorrelationTableList(&soundPart, startTime, endTime, numberOfCrossCorrelations, lagStep)?;
        Ok(him)
    })().context(|| format!("{}: no CrossCorrelationTables calculated.", messageName(me)))
}
pub fn EEG_to_PCA(me: &EEG, startTime: f64, endTime: f64, channels: &[i64], fromCorrelation: i64) -> R<PCA> {
    (|| -> R<PCA> {
        let cov = EEG_to_Covariance(me, startTime, endTime, channels)?;
        let mut him: PCA = Default::default();
        if fromCorrelation != 0 {
            let cor = alg::SSCP_to_Correlation(&cov);
            him = alg::SSCP_to_PCA(&cor)?;
        } else {
            him = alg::SSCP_to_PCA(&cov)?;
        }
        Ok(him)
    })().context(|| format!("{}: no PCA calculated.", messageName(me)))
}
pub fn EEG_PCA_to_EEG_whiten(me: &EEG, thee: &PCA, mut numberOfComponents: i64) -> R<EEG> {
    (|| -> R<EEG> {
        if numberOfComponents <= 0 || numberOfComponents > thee.numberOfEigenvalues {
            numberOfComponents = thee.numberOfEigenvalues;
        }
        numberOfComponents = min(numberOfComponents, me.numberOfChannels);
        let channelNumbers = EEG_channelNames_to_channelNumbers(me, &thee.labels.iter().map(|x| x.clone().unwrap_or_default()).collect::<Vec<_>>())?;
        let mut him = copia(me);
        let white = Sound_PCA_whitenSelectedChannels(me.sound.as_ref().unwrap(), thee, numberOfComponents, &channelNumbers)?;
        for i in 1..=channelNumbers.len() as i64 {
            asigna(him.sound.as_mut().unwrap().z.row_mut(channelNumbers[u(i)] as usize), white.z.row(i as usize));
        }
        EEG_setChannelNames_selected(&mut him, "wh", &channelNumbers);
        Ok(him)
    })().context(|| format!("{}: not whitened with {}", messageName(me), messageName(thee)))
}
pub fn EEG_PCA_to_EEG_principalComponents(me: &EEG, thee: &PCA, mut numberOfComponents: i64) -> R<EEG> {
    (|| -> R<EEG> {
        if numberOfComponents <= 0 || numberOfComponents > thee.numberOfEigenvalues {
            numberOfComponents = thee.numberOfEigenvalues;
        }
        numberOfComponents = min(numberOfComponents, me.numberOfChannels);
        let channelNumbers = EEG_channelNames_to_channelNumbers(me, &thee.labels.iter().map(|x| x.clone().unwrap_or_default()).collect::<Vec<_>>())?;
        let mut him = copia(me);
        let pc = Sound_PCA_to_Sound_pc_selectedChannels(me.sound.as_ref().unwrap(), thee, numberOfComponents, &channelNumbers)?;
        for i in 1..=channelNumbers.len() as i64 {
            asigna(him.sound.as_mut().unwrap().z.row_mut(channelNumbers[u(i)] as usize), pc.z.row(i as usize));
        }
        EEG_setChannelNames_selected(&mut him, "pc", &channelNumbers);
        Ok(him)
    })().context(|| format!("{}: not projected.", messageName(me)))
}
pub fn EEG_to_EEG_bss(me: &EEG, mut startTime: f64, mut endTime: f64, numberOfCrossCorrelations: i64, lagStep: f64, channels: &[i64], whiteningMethod: i64, diagonalizerMethod: i64, maxNumberOfIterations: i64, tol: f64, mut p_resultingMixingMatrix: Option<&mut MixingMatrix>) -> R<EEG> {
    (|| -> R<EEG> {
        if startTime == endTime {
            startTime = me.xmin;
            endTime = me.xmax;
        }
        if startTime < me.xmin {
            startTime = me.xmin;
        }
        if endTime > me.xmax {
            endTime = me.xmax;
        }
        let mut thee = EEG_extractPart(me, startTime, endTime, true)?;
        if whiteningMethod != 0 {
            let fromCorrelation = (whiteningMethod == 2);
            let pca = EEG_to_PCA(&thee, thee.xmin, thee.xmax, channels, fromCorrelation as i64)?;
            let white = EEG_PCA_to_EEG_whiten(&thee, &pca, 0)?;
            thee = white;
        }
        let mm = Sound_to_MixingMatrix(thee.sound.as_ref().unwrap(), startTime, endTime, numberOfCrossCorrelations, lagStep, maxNumberOfIterations, tol, diagonalizerMethod)?;
        let mut him = EEG_copyWithoutSound(me)?;
        him.sound = Some(Box::new(Sound_MixingMatrix_unmix(me.sound.as_ref().unwrap(), &mm)?));
        EEG_setChannelNames_selected(&mut him, "ic", channels);
        if let Some(p_resultingMixingMatrix) = p_resultingMixingMatrix.as_deref_mut() {
            *p_resultingMixingMatrix = mm;
        }
        Ok(thee)
    })().context(|| format!("{}: no independent components determined.", messageName(me)))
}
pub fn EEG_to_Sound_modulated(me: &EEG, baseFrequency: f64, channelBandwidth: f64, channelNumbers: &[i64]) -> R<Sound> {
    (|| -> R<Sound> {
        let maxFreq = fma(me.numberOfChannels as f64, channelBandwidth, baseFrequency);
        let samplingFrequency = max(2.0 * maxFreq, 44100.0);
        let mut thee = Sound_createSimple(1, me.xmax - me.xmin, samplingFrequency)?;
        for i in 1..=channelNumbers.len() as i64 {
            let ichannel = channelNumbers[u(i)];
            let fbase = baseFrequency;
            let si = Sound_extractChannel(me.sound.as_ref().unwrap(), ichannel)?;
            let mut spi = Sound_to_Spectrum(&si, true)?;
            Spectrum_passHannBand(&mut spi, 0.5, channelBandwidth - 0.5, 0.5);
            let spi_shifted = alg::Spectrum_shiftFrequencies(&spi, fbase, samplingFrequency / 2.0, 30)?;
            let resampled = Spectrum_to_Sound(&spi_shifted)?;
            let nx = min(resampled.nx, thee.nx);
            for j in 1..=nx {
                thee.z[p(1, j)] += resampled.z[p(1, j)];
            }
        }
        Vector_scale(&mut thee, 0.99)?;
        Ok(thee)
    })().context(|| format!("{}: no playable sound created.", messageName(me)))
}
pub fn EEG_to_Sound_frequencyShifted(me: &EEG, channel: i64, frequencyShift: f64, samplingFrequency: f64, maxAmp: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let si = Sound_extractChannel(me.sound.as_ref().unwrap(), channel)?;
        let spi = Sound_to_Spectrum(&si, true)?;
        let spi_shifted = alg::Spectrum_shiftFrequencies(&spi, frequencyShift, samplingFrequency / 2.0, 30)?;
        let mut thee = Spectrum_to_Sound(&spi_shifted)?;
        if maxAmp > 0.0 {
            Vector_scale(&mut thee, maxAmp)?;
        }
        Ok(thee)
    })().context(|| format!("{}: channel not converted to sound.", messageName(me)))
}
