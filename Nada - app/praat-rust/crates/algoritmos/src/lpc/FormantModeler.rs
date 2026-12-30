// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/FormantModeler.cpp (David Weenink 2014-2025). Sin el dibujo.
use super::Formant_extensions::Formant_extractPart;
use super::LPC_and_Formant::{Formant_create, LPC_to_Formant};
use super::Sound_and_LPC::Sound_to_LPC_burg;
use super::Sound_to_Formant_mt::Sound_to_Formant_robust;
use crate::comun::*;
use crate::dwtools::DataModeler::*;
use crate::fon::*;
use crate::fon2::{RealTier_addPoint, Sound_extractPart_rectangular};
use crate::tabla::*;
use praat_numeros::*;
use praat_objetos::clases::{Covariance, DataModeler, Formant, Formant_Formant, FormantModeler, OptimalCeilingTier, Sound, Table};
use praat_objetos::enums::{kDataModelerData, kDataModelerFunction, kDataModelerParameterStatus, kDataModelerWeights, kFormantModelerWeights};

fn checkTrackAutoRange(me: &FormantModeler, fromTrack: integer, toTrack: integer) -> R<(integer, integer)> {
    let n = me.trackmodelers.at.len() as integer;
    if fromTrack == 0 && toTrack == 0 { return Ok((1, n)) }
    let toTrack = if toTrack == 0 { n } else { toTrack };
    require(fromTrack <= toTrack, || "\"FromTrack\" should not exceed \"toTrack\".".into())?;
    let toTrack = toTrack.min(n);
    require(fromTrack >= 1, || format!("1 \\=< \"fromTrack\" \\=< \"toTrack\" \\=< {n}."))?;
    Ok((fromTrack, toTrack))
}
fn pista(me: &FormantModeler, i: integer) -> Option<&DataModeler> { if i > 0 { me.trackmodelers.at.get(i as usize - 1) } else { None } }
fn pista_mut(me: &mut FormantModeler, i: integer) -> Option<&mut DataModeler> { if i > 0 { me.trackmodelers.at.get_mut(i as usize - 1) } else { None } }
fn numero(me: &FormantModeler, i: integer, f: impl Fn(&DataModeler) -> f64) -> f64 { pista(me, i).map_or(undefined, f) }
pub fn FormantModeler_getStandardDeviation(me: &FormantModeler, itrack: integer) -> f64 { numero(me, itrack, DataModeler_getDataStandardDeviation) }
pub fn FormantModeler_getDataPointValue(me: &FormantModeler, itrack: integer, index: integer) -> f64 { numero(me, itrack, |f| DataModeler_getDataPointYValue(f, index)) }
pub fn FormantModeler_getDataPointSigma(me: &FormantModeler, itrack: integer, index: integer) -> f64 { numero(me, itrack, |f| DataModeler_getDataPointYSigma(f, index)) }
pub fn FormantModeler_getDataPointStatus(me: &FormantModeler, itrack: integer, index: integer) -> kDataModelerData { pista(me, itrack).map_or(kDataModelerData::INVALID, |f| DataModeler_getDataPointStatus(f, index)) }
pub fn FormantModeler_setDataPointValue(me: &mut FormantModeler, itrack: integer, index: integer, value: f64) { if let Some(f) = pista_mut(me, itrack) { DataModeler_setDataPointYValue(f, index, value) } }
pub fn FormantModeler_setDataPointSigma(me: &mut FormantModeler, itrack: integer, index: integer, sigma: f64) { if let Some(f) = pista_mut(me, itrack) { DataModeler_setDataPointYSigma(f, index, sigma) } }
pub fn FormantModeler_setDataPointStatus(me: &mut FormantModeler, itrack: integer, index: integer, status: kDataModelerData) -> R<()> { pista_mut(me, itrack).map_or(Ok(()), |f| DataModeler_setDataPointStatus(f, index, status)) }
fn FormantModeler_setDataPointValueAndStatus(me: &mut FormantModeler, itrack: integer, index: integer, value: f64, s: kDataModelerData) { if let Some(f) = pista_mut(me, itrack) { DataModeler_setDataPointValueAndStatus(f, index, value, s) } }
pub fn FormantModeler_setParameterValueFixed(me: &mut FormantModeler, itrack: integer, index: integer, value: f64) -> R<()> { pista_mut(me, itrack).map_or(Ok(()), |f| DataModeler_setParameterValueFixed(f, index, value)) }
fn en_pistas(me: &mut FormantModeler, fromTrack: integer, toTrack: integer, mut f: impl FnMut(&mut DataModeler) -> R<()>) -> R<()> {
    let (a, z) = checkTrackAutoRange(me, fromTrack, toTrack)?;
    me.trackmodelers.at[a as usize - 1..z as usize].iter_mut().try_for_each(|x| f(x))
}
pub fn FormantModeler_setParametersFree(me: &mut FormantModeler, fromTrack: integer, toTrack: integer, fromIndex: integer, toIndex: integer) -> R<()> { en_pistas(me, fromTrack, toTrack, |f| DataModeler_setParametersFree(f, fromIndex, toIndex)) }
pub fn FormantModeler_setDataWeighing(me: &mut FormantModeler, fromTrack: integer, toTrack: integer, weighFormants: kFormantModelerWeights) -> R<()> {
    let w = match weighFormants { kFormantModelerWeights::ONE_OVER_BANDWIDTH => kDataModelerWeights::ONE_OVER_SIGMA, kFormantModelerWeights::ONE_OVER_SQRTBANDWIDTH => kDataModelerWeights::ONE_OVER_SQRTSIGMA, _ => kDataModelerWeights::RELATIVE_ };
    en_pistas(me, fromTrack, toTrack, |f| { DataModeler_setDataWeighing(f, w); Ok(()) })
}
pub fn FormantModeler_fit(me: &mut FormantModeler) -> R<()> { me.trackmodelers.at.iter_mut().try_for_each(DataModeler_fit) }
pub fn FormantModeler_create(tmin: f64, tmax: f64, numberOfDataPoints: integer, numberOfParameters: &[integer]) -> R<FormantModeler> {
    let mut me = FormantModeler { weighFormants: kFormantModelerWeights(0), ..Default::default() };
    me.xmin = tmin;
    me.xmax = tmax;
    for n in numberOfParameters { me.trackmodelers.at.push(DataModeler_create(tmin, tmax, numberOfDataPoints, *n, kDataModelerFunction::LEGENDRE).context(|| "FormantModeler not created.".into())?) }
    Ok(me)
}
pub fn FormantModeler_getModelValueAtTime(me: &FormantModeler, itrack: integer, time: f64) -> f64 { numero(me, itrack, |f| DataModeler_getModelValueAtX(f, time)) }
pub fn FormantModeler_getModelValueAtIndex(me: &FormantModeler, itrack: integer, index: integer) -> f64 { numero(me, itrack, |f| DataModeler_getModelValueAtIndex(f, index)) }
pub fn FormantModeler_getWeightedMean(me: &FormantModeler, itrack: integer) -> R<f64> { pista(me, itrack).map_or(Ok(undefined), DataModeler_getWeightedMean) }
pub fn FormantModeler_getNumberOfTracks(me: &FormantModeler) -> integer { me.trackmodelers.at.len() as integer }
pub fn FormantModeler_getNumberOfParameters(me: &FormantModeler, itrack: integer) -> integer { pista(me, itrack).map_or(0, |f| f.numberOfParameters) }
pub fn FormantModeler_getNumberOfFixedParameters(me: &FormantModeler, itrack: integer) -> integer { pista(me, itrack).map_or(0, DataModeler_getNumberOfFixedParameters) }
pub fn FormantModeler_getNumberOfInvalidDataPoints(me: &FormantModeler, itrack: integer) -> integer { pista(me, itrack).map_or(0, DataModeler_getNumberOfInvalidDataPoints) }
pub fn FormantModeler_getParameterValue(me: &FormantModeler, itrack: integer, i: integer) -> f64 { numero(me, itrack, |f| DataModeler_getParameterValue(f, i)) }
pub fn FormantModeler_getParameterStatus(me: &FormantModeler, itrack: integer, i: integer) -> kDataModelerParameterStatus { pista(me, itrack).map_or(kDataModelerParameterStatus::NOT_DEFINED, |f| DataModeler_getParameterStatus(f, i)) }
pub fn FormantModeler_getParameterStandardDeviation(me: &FormantModeler, itrack: integer, i: integer) -> f64 { numero(me, itrack, |f| DataModeler_getParameterStandardDeviation(f, i)) }
pub fn FormantModeler_getDegreesOfFreedom(me: &FormantModeler, itrack: integer) -> f64 { pista(me, itrack).map_or(0.0, DataModeler_getDegreesOfFreedom) }
/// (varianza, número de parámetros libres)
pub fn FormantModeler_getVarianceOfParameters(me: &FormantModeler, fromTrack: integer, toTrack: integer, fromIndex: integer, toIndex: integer) -> R<(f64, integer)> {
    let (a, z) = checkTrackAutoRange(me, fromTrack, toTrack)?;
    let (mut variance, mut n) = (0.0, 0);
    for f in part(&me.trackmodelers.at, a, z) { let (v, k) = DataModeler_getVarianceOfParameters(f, fromIndex, toIndex)?; variance += v; n += k; }
    Ok((variance, n))
}
pub fn FormantModeler_getNumberOfDataPoints(me: &FormantModeler) -> integer { me.trackmodelers.at.first().map_or(0, |f| f.numberOfDataPoints) }
pub fn FormantModeler_to_Table_zscores(me: &FormantModeler) -> R<Table> {
    let mut t = Table_createWithoutColumnNames(FormantModeler_getNumberOfDataPoints(me), me.trackmodelers.at.len() as integer + 1);
    Table_renameColumn_e(&mut t, 1, "time");
    for (k, f) in me.trackmodelers.at.iter().enumerate() {
        let c = k as integer + 2;
        Table_renameColumn_e(&mut t, c, &format!("z{}", k + 1));
        if k == 0 { for (i, d) in f.data.iter().enumerate() { Table_setNumericValue(&mut t, i as integer + 1, 1, d.x) } }
        for (i, z) in DataModeler_getZScores(f).context(|| "Table not created.".into())?.iter().enumerate() { Table_setNumericValue(&mut t, i as integer + 1, c, *z) }
    }
    Ok(t)
}
fn exige(me: &FormantModeler, itrack: integer) -> R<&DataModeler> { match pista(me, itrack) { Some(f) => Ok(f), None => throw(format!("The formant should be greater than zero and smaller than or equal to {}", me.trackmodelers.at.len())) } }
pub fn FormantModeler_extractDataModeler(me: &FormantModeler, itrack: integer) -> R<DataModeler> { exige(me, itrack).map(copia).context(|| "DataModeler not created.".into()) }
pub fn FormantModeler_to_Covariance_parameters(me: &FormantModeler, itrack: integer) -> R<Covariance> { exige(me, itrack).and_then(DataModeler_to_Covariance_parameters).context(|| "Covariance not created.".into()) }
pub fn FormantModeler_setTolerance(me: &mut FormantModeler, tolerance: f64) { for f in &mut me.trackmodelers.at { DataModeler_setTolerance(f, tolerance) } }
pub fn FormantModeler_indexToTime(me: &FormantModeler, index: integer) -> f64 { numero(me, 1, |f| if index > 0 { f.data.get(index as usize - 1).map_or(undefined, |d| d.x) } else { undefined }) }
pub fn Formant_to_FormantModeler(me: &Formant, mut tmin: f64, mut tmax: f64, numberOfParametersPerTrack: &[integer]) -> R<FormantModeler> {
    (|| {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let (n, ifmin, ifmax) = Sampled_getWindowSamples(me, tmin, tmax);
        require(n > 0, || "There are no formant frames in the selection.".into())?;
        let mut thee = FormantModeler_create(tmin, tmax, n, numberOfParametersPerTrack)?;
        for (k, f) in thee.trackmodelers.at.iter_mut().enumerate() {
            for (d, i) in f.data.iter_mut().zip(ifmin..=ifmax) {
                d.x = Sampled_indexToX(me, i);
                d.status = kDataModelerData::INVALID;
                if let Some(q) = me.frames[i as usize - 1].formant.get(k).filter(|q| isdefined(q.frequency)) { d.y = q.frequency; d.sigmaY = q.bandwidth; d.status = kDataModelerData::VALID; }
            }
            f.weighData = kDataModelerWeights::ONE_OVER_SIGMA;
            f.tolerance = 1e-5;
        }
        FormantModeler_fit(&mut thee)?;
        Ok(thee)
    })().context(|| "FormantModeler not created.".into())
}
/// Ninguna orden de Praat lo usa. Como en Praat, el ancho de banda copiado es siempre el del primer formante.
pub fn FormantModeler_to_Formant(me: &FormantModeler, useEstimates: bool, estimateUndefineds: bool) -> R<Formant> {
    let n = me.trackmodelers.at.len() as integer;
    require(n > 0 && me.trackmodelers.at[0].data.len() > 1, || "Cannot create Formant from FormantModeler.".into())?;
    let ff = &me.trackmodelers.at[0];
    let t1 = ff.data[0].x;
    let mut thee = Formant_create(me.xmin, me.xmax, ff.numberOfDataPoints, ff.data[1].x - t1, t1, n);
    for (i, q) in thee.frames.iter_mut().enumerate() {
        q.intensity = 1.0;
        q.numberOfFormants = n;
        q.formant = me.trackmodelers.at.iter().map(|f| {
            let d = &f.data[i];
            let (frequency, bandwidth) = if d.status != kDataModelerData::INVALID { (if useEstimates { DataModeler_getModelValueAtX(f, d.x) } else { d.y }, ff.data[i].sigmaY) }
                else if estimateUndefineds { (DataModeler_getModelValueAtX(f, d.x), DataModeler_getDataStandardDeviation(f)) } else { (undefined, undefined) };
            Formant_Formant { frequency, bandwidth }
        }).collect();
    }
    Ok(thee)
}
/// (chi cuadrado, probabilidad, grados de libertad); los dos últimos sin definir si lo está alguna pista.
pub fn FormantModeler_getChiSquaredQ(me: &FormantModeler, fromTrack: integer, toTrack: integer) -> R<(f64, f64, f64)> {
    let (a, z) = checkTrackAutoRange(me, fromTrack, toTrack)?;
    let (mut chisq, mut ndfTotal, mut definidas) = (0.0, 0.0, 0);
    for f in part(&me.trackmodelers.at, a, z) {
        let (c, _, df) = DataModeler_getChiSquaredQ(f)?;
        if isdefined(c) { chisq = fma(df, c, chisq); ndfTotal += df; definidas += 1; }
    }
    if definidas != z - a + 1 { return Ok((undefined, undefined, undefined)) }
    chisq /= ndfTotal;
    Ok((chisq, NUMchiSquareQ(chisq, ndfTotal), ndfTotal))
}
pub fn FormantModeler_getCoefficientOfDetermination(me: &FormantModeler, fromTrack: integer, toTrack: integer) -> R<f64> {
    let (a, z) = checkTrackAutoRange(me, fromTrack, toTrack)?;
    let (mut ssreg, mut sstot) = (0.0, 0.0);
    for f in part(&me.trackmodelers.at, a, z) { let (_, r, t) = DataModeler_getCoefficientOfDetermination(f)?; sstot += t; ssreg += r; }
    Ok(if sstot > 0.0 { ssreg / sstot } else { 1.0 })
}
pub fn FormantModeler_getResidualSumOfSquares(me: &FormantModeler, itrack: integer) -> f64 { numero(me, itrack, |f| DataModeler_getResidualSumOfSquares(f).0) }
pub fn FormantModeler_setParameterValuesToZero(me: &mut FormantModeler, fromTrack: integer, toTrack: integer, numberOfSigmas: f64) -> R<()> { en_pistas(me, fromTrack, toTrack, |f| DataModeler_setParameterValuesToZero(f, numberOfSigmas)) }
/// Como en Praat, basta con que z1 y z3 estén definidos y solo cuentan las desviaciones positivas.
pub fn FormantModeler_processOutliers(me: &FormantModeler, numberOfSigmas: f64) -> R<FormantModeler> {
    (|| {
        require(me.trackmodelers.at.len() > 2, || "We need at least three formants to process outliers.".into())?;
        let z = me.trackmodelers.at.iter().map(DataModeler_getZScores).collect::<R<Vec<VEC>>>()?;
        let mut thee = copia(me);
        for i in 0..me.trackmodelers.at[0].data.len() {
            if z[..3].iter().all(|z| z[i] > numberOfSigmas) {
                let k = i as integer + 1;
                let (f2, f3) = (FormantModeler_getDataPointValue(me, 1, k), FormantModeler_getDataPointValue(me, 2, k));
                FormantModeler_setDataPointStatus(&mut thee, 1, k, kDataModelerData::INVALID)?;
                FormantModeler_setDataPointValueAndStatus(&mut thee, 2, k, f2, kDataModelerData::VALID);
                FormantModeler_setDataPointValueAndStatus(&mut thee, 3, k, f3, kDataModelerData::VALID);
            }
        }
        FormantModeler_fit(&mut thee)?;
        Ok(thee)
    })().context(|| "Cannot calculate track discontinuities".into())
}
pub fn FormantModeler_getStress(me: &FormantModeler, fromTrack: integer, toTrack: integer, numberOfParametersPerTrack: integer, power: f64) -> R<f64> {
    let (var, libres) = FormantModeler_getVarianceOfParameters(me, fromTrack, toTrack, 1, numberOfParametersPerTrack)?;
    let (chisq, _, df) = FormantModeler_getChiSquaredQ(me, fromTrack, toTrack)?;
    Ok(if isdefined(var) && isdefined(chisq) && libres > 0 && df >= 0.0 { sqrt(pow(var / libres as f64, power) * (chisq / df)) } else { undefined })
}
/// `tipo` 0: los datos; otro: los modelos.
pub fn FormantModeler_getAverageDistanceBetweenTracks(me: &FormantModeler, track1: integer, track2: integer, tipo: i32) -> f64 {
    if track1 == track2 { return 0.0 }
    let (Some(fi), Some(fj)) = (pista(me, track1), pista(me, track2)) else { return undefined };
    let (mut diff, mut n) = (0.0, 0);
    for (a, b) in fi.data.iter().zip(&fj.data) {
        if tipo != 0 { diff += fabs(f_evaluate(fi, a.x, &fi.parameters) - f_evaluate(fj, b.x, &fj.parameters)); n += 1 }
        else if a.status != kDataModelerData::INVALID && b.status != kDataModelerData::INVALID { diff += fabs(a.y - b.y); n += 1 }
    }
    diff / n as f64
}
pub fn FormantModeler_getFormantsConstraintsFactor(me: &FormantModeler, minF1: f64, maxF1: f64, minF2: f64, maxF2: f64, minF3: f64) -> f64 {
    let p = |i| FormantModeler_getParameterValue(me, i, 1);
    let bajo = |f: f64, min: f64| if f > min { 1.0 } else { sqrt(min - f + 1.0) };
    let alto = |f: f64, max: f64| if f < max { 1.0 } else { sqrt(f - max + 1.0) };
    bajo(p(1), minF1) * alto(p(1), maxF1) * bajo(p(2), minF2) * alto(p(2), maxF2) * bajo(p(3), minF3)
}
/// Límites de F1, F2 y F3: (minF1, maxF1, minF2, maxF2, minF3).
pub type Limites = (f64, f64, f64, f64, f64);
fn Formant_getMaxNumFormants(me: &Formant) -> integer { me.frames.iter().map(|f| f.numberOfFormants).max().unwrap_or(0) }
fn dureza(fm: &mut FormantModeler, pistas: integer, np: integer, sigmas: f64, power: f64, limites: Option<Limites>) -> R<f64> {
    FormantModeler_setParameterValuesToZero(fm, 1, pistas, sigmas)?;
    let cf = limites.map_or(1.0, |(a, b, c, d, e)| FormantModeler_getFormantsConstraintsFactor(fm, a, b, c, d, e));
    Ok(cf * FormantModeler_getStress(fm, 1, pistas, np, power)?)
}
/// Número (desde 1) del Formant más liso. Praat devuelve 0 si no hay ninguno y luego se cierra; aquí es un error. No usa los pesos.
pub fn Formants_getSmoothestInInterval(me: &[&Formant], mut tmin: f64, mut tmax: f64, mut numberOfFormantTracks: integer, numberOfParametersPerTrack: integer, numberOfSigmas: f64, power: f64, limites: Option<Limites>) -> R<integer> {
    (|| {
        if me.len() == 1 { return Ok(1) }
        let (a, z) = me.first().map_or((0.0, 0.0), |f| (f.xmin, f.xmax));
        require(me.iter().all(|f| f.xmin == a && f.xmax == z), || "All Formant objects must have the same starting and finishing times.".into())?;
        let n: Vec<_> = me.iter().map(|f| Formant_getMaxNumFormants(f)).collect();
        let minimo = n.iter().copied().min().unwrap_or(0);
        if numberOfFormantTracks == 0 { numberOfFormantTracks = minimo }
        require(n.iter().any(|n| *n >= numberOfFormantTracks), || "None of the Formants has enough formant tracks. Please, lower your upper formant number.".into())?;
        if tmax <= tmin { tmin = a; tmax = z }
        require(tmin >= a && tmax <= z, || "The selected interval should be within the Formant object's domain.".into())?;
        let (mut minimo, mut index) = (1e308, 0);
        for (i, f) in me.iter().enumerate().filter(|(i, _)| n[*i] >= numberOfFormantTracks) {
            let mut fs = Formant_to_FormantModeler(f, tmin, tmax, &vec![numberOfParametersPerTrack; numberOfFormantTracks as usize])?;
            let c = dureza(&mut fs, numberOfFormantTracks, numberOfParametersPerTrack, numberOfSigmas, power, limites)?;
            if isdefined(c) && c < minimo { minimo = c; index = i as integer + 1 }
        }
        require(index > 0, || "None of the Formants could be modelled.".into())?;
        Ok(index)
    })().context(|| "No Formant object could be selected.".into())
}
pub fn Formants_extractSmoothestPart(me: &[&Formant], tmin: f64, tmax: f64, numberOfFormantTracks: integer, numberOfParametersPerTrack: integer, numberOfSigmas: f64, power: f64, limites: Option<Limites>) -> R<Formant> {
    let i = Formants_getSmoothestInInterval(me, tmin, tmax, numberOfFormantTracks, numberOfParametersPerTrack, numberOfSigmas, power, limites)?;
    Formant_extractPart(me[i as usize - 1], tmin, tmax)
}
/// En Praat 7.0.04 esta función se cierra siempre (usa el sonido remuestreado antes de asignarlo): aquí, lo que pretende hacer.
pub fn Sound_to_Formant_burg_mt(me: &Sound, dt: f64, numberOfFormants: f64, maximumFrequency: f64, effectiveAnalysisWidth: f64, preEmphasisFrequency: f64, safetyMargin: f64) -> R<Formant> {
    let sound = Sound_resampleAndOrPreemphasize(me, maximumFrequency, 50, preEmphasisFrequency)?;
    let lpc = Sound_to_LPC_burg(&sound, (2.0 * numberOfFormants) as integer, effectiveAnalysisWidth, if dt <= 0.0 { effectiveAnalysisWidth / 4.0 } else { dt }, 0.0)?;
    LPC_to_Formant(&lpc, safetyMargin).context(|| "Could not create Formant (burg).".into())
}
/// Devuelve (formantes del intervalo, techo óptimo). Sin comparar: las órdenes que la usan cierran Praat 7.0.04.
pub fn Sound_to_Formant_interval(me: &Sound, mut startTime: f64, mut endTime: f64, windowLength: f64, timeStep: f64, minFreq: f64, maxFreq: f64, numberOfFrequencySteps: integer, preemphasisFrequency: f64,
    numberOfFormantTracks: integer, numberOfParametersPerTrack: integer, numberOfSigmas: f64, power: f64, limites: Option<Limites>, robust: bool) -> R<(Formant, f64)> {
    (|| {
        Function_unidirectionalAutowindow(me, &mut startTime, &mut endTime);
        require(maxFreq <= 0.5 / me.dx, || "The upper value of the maximum frequency range should not exceed the Nyquist frequency of the sound.".into())?;
        let (n, df) = if minFreq >= maxFreq { (1, 0.0) } else { (numberOfFrequencySteps, (maxFreq - minFreq) / (numberOfFrequencySteps - 1) as f64) };
        let part = Sound_extractPart_rectangular(me, startTime - windowLength + timeStep / 2.0, endTime + windowLength + timeStep / 2.0)?;
        let resampled = Sound_resample(&part, 2.0 * maxFreq, 50)?;
        let mut mejor: Option<(f64, f64, Formant)> = None;
        for i in 0..n {
            let techo = fma(i as f64, df, minFreq);
            let formant = if robust { Sound_to_Formant_robust(&resampled, timeStep, 5.0, techo, windowLength, preemphasisFrequency, 50.0, 1.5, 3, 1e-7, true)? }
                else { Sound_to_Formant_burg_mt(&resampled, timeStep, 5.0, techo, windowLength, preemphasisFrequency, 50.0)? };
            let mut fm = Formant_to_FormantModeler(&formant, startTime, endTime, &vec![numberOfParametersPerTrack; numberOfFormantTracks as usize])?;
            let c = dureza(&mut fm, numberOfFormantTracks, numberOfParametersPerTrack, numberOfSigmas, power, limites)?;
            if isdefined(c) && c < mejor.as_ref().map_or(1e28, |m| m.0) { mejor = Some((c, techo, formant)) }
        }
        let Some((_, techo, formant)) = mejor else { return throw("No optimal ceiling found.") };
        Ok((Formant_extractPart(&formant, startTime, endTime)?, techo))
    })().context(|| "No Formant object created.".into())
}
pub fn Sound_getOptimalFormantCeiling(me: &Sound, startTime: f64, endTime: f64, windowLength: f64, timeStep: f64, minFreq: f64, maxFreq: f64, numberOfFrequencySteps: integer, preemphasisFrequency: f64,
    numberOfFormantTracks: integer, numberOfParametersPerTrack: integer, numberOfSigmas: f64, power: f64) -> R<f64> {
    Ok(Sound_to_Formant_interval(me, startTime, endTime, windowLength, timeStep, minFreq, maxFreq, numberOfFrequencySteps, preemphasisFrequency, numberOfFormantTracks, numberOfParametersPerTrack, numberOfSigmas, power, None, false)?.1)
}
/// Sin comparar: cierra Praat 7.0.04.
pub fn Sound_to_OptimalCeilingTier(me: &Sound, windowLength: f64, timeStep: f64, minCeiling: f64, maxCeiling: f64, numberOfFrequencySteps: integer, preemphasisFrequency: f64, smoothingWindow: f64,
    numberOfFormantTracks: integer, numberOfParametersPerTrack: integer, numberOfSigmas: f64, power: f64) -> R<OptimalCeilingTier> {
    (|| {
        let paso = if numberOfFrequencySteps > 1 { (maxCeiling - minCeiling) / (numberOfFrequencySteps - 1) as f64 } else { 0.0 };
        let formants = (0..numberOfFrequencySteps).map(|i| Sound_to_Formant_burg_mt(me, timeStep, 5.0, fma(i as f64, paso, minCeiling), windowLength, preemphasisFrequency, 50.0)).collect::<R<Vec<_>>>()?;
        let lista: Vec<&Formant> = formants.iter().collect();
        let mut octier = OptimalCeilingTier::default();
        octier.xmin = me.xmin;
        octier.xmax = me.xmax;
        let (n, t1) = Sampled_shortTermAnalysis(me, &messageName(me), smoothingWindow, timeStep)?;
        for i in 0..n {
            let time = fma(i as f64, timeStep, t1);
            let tmin = time - smoothingWindow / 2.0;
            let index = Formants_getSmoothestInInterval(&lista, tmin, tmin + smoothingWindow, numberOfFormantTracks, numberOfParametersPerTrack, numberOfSigmas, power, None)?;
            RealTier_addPoint(&mut octier, time, fma((index - 1) as f64, paso, minCeiling));
        }
        Ok(octier)
    })().context(|| format!("{} no OptimalCeilingTier calculated.", messageName(me)))
}
