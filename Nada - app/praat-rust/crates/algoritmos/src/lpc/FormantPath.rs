// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/FormantPath.cpp (David Weenink 2020-2025), sin el dibujo, y lo que usa de TextGrid (Paul Boersma, David Weenink).
use super::FormantModeler::{FormantModeler_getStress, Formant_to_FormantModeler};
use super::Formant_extensions::*;
use super::LPC::LPC_createCompletelyInitialized;
use super::LPC_and_Formant::{Formant_create, LPC_to_Formant};
use super::Sound_and_LPC::*;
use crate::comun::*;
use crate::fon::*;
use crate::tabla::*;
use praat_melder::ftoa::fixed;
use praat_numeros::largo::Largo;
use praat_numeros::*;
use praat_objetos::clases::{Formant, FormantPath, IntervalTier, Matrix, Sound, Table, TextGrid, TextInterval};

// ---- TextGrid
fn TextInterval_create(tmin: f64, tmax: f64, text: &str) -> TextInterval {
    let mut me = TextInterval::default();
    me.xmin = tmin;
    me.xmax = tmax;
    me.text = Some(text.into());
    me
}
fn texto(t: &TextInterval) -> &str { t.text.as_deref().unwrap_or("") }
fn mete(me: &mut IntervalTier, t: TextInterval) { me.intervals.add_to_sorted_set(t, |t| t.xmin) }
/// LPC/FormantPath_to_IntervalTier.cpp: el último intervalo se parte y el primero lleva el candidato.
fn IntervalTier_addCandidate(me: &mut IntervalTier, splitTime: f64, candidate: integer) {
    let xmax = me.xmax;
    if let Some(last) = me.intervals.at.last_mut() {
        last.xmax = splitTime;
        last.text = Some(candidate.to_string().into());
    }
    mete(me, TextInterval_create(splitTime, xmax, ""));
}
/// En Praat está dentro de `#if 0`: no se compila ni la llama nadie.
pub fn FormantPath_to_IntervalTier(me: &FormantPath, tmin: f64, tmax: f64) -> R<IntervalTier> {
    require(tmin < tmax, || "The start time of the IntervalTier should be less than its end time.".into())?;
    let mut thee = IntervalTier::default();
    (thee.xmin, thee.xmax) = (tmin, tmax);
    mete(&mut thee, TextInterval_create(tmin, tmax, ""));
    let (_, ifmin, ifmax) = Sampled_getWindowSamples(me, tmin, tmax);
    // El original lee el antiguo vector `path`; ahora el candidato de cada cuadro está en el TextGrid.
    let en = |i: integer| -> R<integer> {
        require(i >= 1 && i <= me.nx, || "The time range is outside the path.".into())?;
        Ok(FormantPath_getCandidateInFrame(me, i))
    };
    let startIndex = Sampled_xToNearestIndex(me, tmin)?.max(1);
    let mut candidate = en(startIndex)?;
    for iframe in ifmin..=ifmax {
        if en(iframe)? != candidate {
            let endTime = Sampled_indexToX(me, iframe) - 0.5 * me.dx;
            IntervalTier_addCandidate(&mut thee, endTime, candidate);
            candidate = en(iframe)?;
        }
    }
    let endCandidate = en(Sampled_xToNearestIndex(me, tmax)?.min(me.nx))?;
    if endCandidate != candidate {
        IntervalTier_addCandidate(&mut thee, Sampled_indexToX(me, ifmax) + 0.5 * me.dx, candidate);
        candidate = endCandidate;
    }
    if let Some(last) = thee.intervals.at.last_mut() { last.text = Some(candidate.to_string().into()) }
    Ok(thee)
}
use praat_objetos::formantpath::TextGrid_path;
pub use praat_objetos::formantpath::FormantPath_to_TextGrid_version0;
/// Búsqueda binaria del primer intervalo con `pasa` falso (desde 1).
fn busca(me: &IntervalTier, pasa: impl Fn(f64) -> bool) -> integer { let v = &me.intervals.at; (v[..v.len() - 1].partition_point(|t| pasa(t.xmax)) + 1) as integer }
pub fn IntervalTier_timeToIndex(me: &IntervalTier, t: f64) -> integer { let v = &me.intervals.at; if v.is_empty() || t < v[0].xmin || t > v[v.len() - 1].xmax { 0 } else { busca(me, |x| t >= x) } }
pub fn IntervalTier_timeToLowIndex(me: &IntervalTier, t: f64) -> integer { let v = &me.intervals.at; if v.is_empty() || t < v[0].xmin || t >= v[v.len() - 1].xmax { 0 } else { busca(me, |x| t >= x) } }
pub fn IntervalTier_timeToHighIndex(me: &IntervalTier, t: f64) -> integer { let v = &me.intervals.at; if v.is_empty() || t <= v[0].xmin || t > v[v.len() - 1].xmax { 0 } else { busca(me, |x| t > x) } }
fn IntervalTier_addInterval_force(me: &mut IntervalTier, tmin: f64, tmax: f64, newLabel: &str) -> R<()> {
    require(tmin >= me.xmin && tmax <= me.xmax, || "The interval should not be outside the domain.".into())?;
    require(tmin < tmax, || "The start time of the interval should be smaller than the end time.".into())?;
    let mut ileft = IntervalTier_timeToIndex(me, tmin);
    let left = &mut me.intervals.at[ileft as usize - 1];
    if texto(left) != newLabel {
        if tmin > left.xmin {
            let nuevo = TextInterval_create(tmin, left.xmax, texto(left));
            left.xmax = tmin;
            mete(me, nuevo);
            ileft += 1;
        } else if tmax == left.xmax { left.text = Some(newLabel.into()); return Ok(()) }
    }
    let iright = IntervalTier_timeToHighIndex(me, tmax);
    let right = &mut me.intervals.at[iright as usize - 1];
    if texto(right) != newLabel && tmax < right.xmax {
        let nuevo = TextInterval_create(right.xmin, tmax, texto(right));
        right.xmin = tmax;
        mete(me, nuevo);
    }
    for t in part_mut(&mut me.intervals.at, ileft, iright) { t.text = Some(newLabel.into()) }
    // IntervalTier_removeBoundariesBetweenIdenticallyLabeledIntervals
    for i in (1..me.intervals.at.len()).rev() {
        if texto(&me.intervals.at[i]) == newLabel && texto(&me.intervals.at[i - 1]) == newLabel {
            let t = me.intervals.at.remove(i);
            me.intervals.at[i - 1].xmax = t.xmax;
        }
    }
    Ok(())
}
fn capa(me: &FormantPath) -> &IntervalTier { me.path.as_ref().and_then(|p| p.tiers.as_ref()).and_then(|t| t.items.first()).and_then(|t| t.as_any().downcast_ref()).expect("path") }
fn capa_de(me: &mut TextGrid) -> &mut IntervalTier { me.tiers.as_mut().and_then(|t| t.items.first_mut()).and_then(|t| t.as_any_mut().downcast_mut()).expect("path") }
/// Melder_atoi: el entero del principio, o 0.
pub fn atoi(s: &str) -> integer { let s = s.trim_start(); let n = s.char_indices().take_while(|(i, c)| c.is_ascii_digit() || *i == 0 && matches!(c, '-' | '+')).count(); s[..n].parse().unwrap_or(0) }

// ---- FormantPath
/// (tmin, tmax, candidato)
pub fn FormantPath_getCandidateAtTime(me: &FormantPath, time: f64) -> (f64, f64, integer) {
    let c = capa(me);
    match IntervalTier_timeToIndex(c, time) { 0 => (undefined, undefined, 0), i => { let t = &c.intervals.at[i as usize - 1]; (t.xmin, t.xmax, atoi(texto(t))) } }
}
pub fn FormantPath_getCandidateInFrame(me: &FormantPath, iframe: integer) -> integer { FormantPath_getCandidateAtTime(me, Sampled_indexToX(me, iframe)).2 }
pub fn FormantPath_getUniqueCandidateInInterval(me: &FormantPath, tmin: f64, tmax: f64) -> integer {
    let c = capa(me);
    match IntervalTier_timeToLowIndex(c, tmin) { 0 => 0, i => { let t = &c.intervals.at[i as usize - 1]; if tmin >= t.xmin && tmax <= t.xmax { atoi(texto(t)) } else { 0 } } }
}
pub fn FormantPath_create(xmin: f64, xmax: f64, nx: integer, dx: f64, x1: f64, numberOfCandidates: integer) -> FormantPath {
    let mut me = FormantPath::default();
    Sampled_init(&mut me, xmin, xmax, nx, dx, x1);
    me.ceilings = vec![0.0; numberOfCandidates as usize];
    me.path = Some(Box::new(TextGrid_path(xmin, xmax, "")));
    me
}
#[derive(Clone, Copy)]
pub struct Pesos { pub q: f64, pub frequencyChange: f64, pub stress: f64, pub ceilingChange: f64 }
pub fn FormantPath_pathFinder(me: &mut FormantPath, w: Pesos, intensityModulationStepSize: f64, windowLength: f64, parameters: &[integer], powerf: f64) -> R<()> {
    let (path, _) = FormantPath_getOptimumPath(me, w, intensityModulationStepSize, windowLength, parameters, powerf)?;
    me.path = Some(Box::new(FormantPath_to_TextGrid_version0(me, &path)?));
    Ok(())
}
fn matriz(me: &FormantPath) -> Matrix { let n = me.formantCandidates.at.len() as integer; Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 0.5, n as f64 + 0.5, n, 1.0, 1.0) }
/// std::min
fn smin(a: f64, b: f64) -> f64 { if b < a { b } else { a } }
/// MelderExtremaWithInit: (mínimo, máximo)
fn extremos(v: impl Iterator<Item = f64>) -> (f64, f64) { v.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, z), x| (if x < a { x } else { a }, if x > z { x } else { z })) }
/// Devuelve el camino y la matriz delta.
pub fn FormantPath_getOptimumPath(me: &FormantPath, w: Pesos, intensityModulationStepSize: f64, windowLength: f64, parameters: &[integer], powerf: f64) -> R<(Vec<integer>, Matrix)> {
    const qCutoff: f64 = 20.0;
    const stressCutoff: f64 = 100.0;
    let (cs, n, nx) = (&me.formantCandidates.at, me.formantCandidates.at.len(), me.nx as usize);
    (|| {
        let (imin, imax) = if intensityModulationStepSize > 0.0 { extremos(cs[(n + 1) / 2 - 1].frames.iter().map(|f| f.intensity)) } else { extremos([].into_iter()) };
        let hasIntensityDifference = imax - imin > 0.0;
        let dbMid = 0.5 * 10.0 * log10(imax * imin);
        let numberOfTracks = (cs[0].maxnFormants as usize).min(parameters.len());
        let qsums = if w.q > 0.0 { Some(FormantPath_to_Matrix_qSums(me, numberOfTracks as integer)) } else { None };
        let stresses = if w.stress > 0.0 { Some(FormantPath_to_Matrix_stress(me, windowLength, parameters, powerf)?) } else { None };
        // Las dos penas de un cuadro, sumadas a `x`.
        let penas = |mut x: f64, c: usize, t: usize| {
            if let Some(s) = &stresses { if isdefined(s.z[(c, t)]) { x = fma(w.stress, smin(s.z[(c, t)] / stressCutoff, 1.0), x) } }
            if let Some(q) = &qsums { x = fma(-w.q, smin(q.z[(c, t)] / qCutoff, 1.0), x) }
            x
        };
        let mut psi = vec![vec![0usize; nx + 1]; n + 1];
        let mut thee = matriz(me);
        for t in 1..=nx {
            for c in 1..=n {
                let intensity = cs[c - 1].frames[t - 1].intensity;
                let wIntensity = if hasIntensityDifference && intensityModulationStepSize > 0.0 {
                    if intensity > 0.0 { NUMsigmoid((10.0 * log10(intensity / 2e-5) - dbMid) / intensityModulationStepSize) } else { 0.0 }
                } else { 1.0 };
                thee.z[(c, t)] = fma(wIntensity, penas(0.0, c, t), thee.z[(c, t)]);
            }
        }
        let ceilingsRange = me.ceilings[n - 1] - me.ceilings[0];
        for t in 2..=nx {
            for c in 1..=n {
                let ffi = &cs[c - 1].frames[t - 1];
                let (mut deltamin, mut minPos) = (1e100, 0);
                for j in 1..=n {
                    let ffj = &cs[j - 1].frames[t - 2];
                    let ntracks = numberOfTracks.min(ffi.formant.len()).min(ffj.formant.len());
                    let mut costs = thee.z[(j, t - 1)];
                    if w.frequencyChange > 0.0 {
                        let mut fcost = 0.0;
                        for (a, b) in ffi.formant[..ntracks].iter().zip(&ffj.formant) { fcost += sqrt(a.bandwidth * b.bandwidth) * fabs(a.frequency - b.frequency) / (a.frequency + b.frequency) }
                        fcost /= ntracks as f64;
                        costs = fma(w.frequencyChange, smin(fcost / 100.0, 1.0), costs);
                    }
                    if w.ceilingChange > 0.0 { let c = fabs(me.ceilings[c - 1] - me.ceilings[j - 1]) / ceilingsRange; costs = fma(w.ceilingChange, c, costs) }
                    if costs < deltamin { deltamin = costs; minPos = j }
                }
                thee.z[(c, t)] += penas(deltamin, c, t);
                psi[c][t] = minPos;
            }
        }
        // Como en Praat: el camino acaba en el candidato con el coste mayor, no el menor.
        let ultima: VEC = (1..=n).map(|c| thee.z[(c, nx)]).collect();
        let mut path = vec![0; nx];
        path[nx - 1] = NUMmaxPos(&ultima);
        for t in (2..=nx).rev() {
            require(path[t - 1] > 0, || "No candidate with defined costs.".into())?;   // Praat lee fuera de la matriz
            path[t - 2] = psi[path[t - 1] as usize][t] as integer;
        }
        Ok((path, thee))
    })().context(|| format!("{}: cannot find path.", messageName(me)))
}
/// Tras FormantPath_setPath el texto del intervalo es la frecuencia del techo y no el número del candidato: Praat lee entonces fuera de la lista; aquí es un error.
pub fn FormantPath_extractFormant(me: &FormantPath) -> R<Formant> {
    let cs = &me.formantCandidates.at;
    let mut thee = Formant_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, cs[0].maxnFormants as integer);
    for i in 1..=me.nx {
        let c = FormantPath_getCandidateInFrame(me, i);
        require(c > 0 && c <= cs.len() as integer, || format!("There is no candidate {c}."))?;
        thee.frames[i as usize - 1] = cs[c as usize - 1].frames[i as usize - 1].clone();
    }
    Ok(thee)
}
fn getCeilings(middle: f64, step: f64, n: integer) -> VEC { (-n..=n).map(|i| match i { 0 => middle, i if i < 0 => middle * exp(-step * -i as f64), i => middle * exp(step * i as f64) }).collect() }
crate::opciones!(kLPC_Analysis, ROBUST, 1 AUTOCORRELATION "Autocorrelation", 2 COVARIANCE "Covariance", 3 BURG "Burg", 4 MARPLE "Marple", 5 ROBUST "Robust");
/// Lo propio de Marple y del método robusto.
#[derive(Clone, Copy)]
pub struct Ajustes { pub marple_tol1: f64, pub marple_tol2: f64, pub huber_numberOfStdDev: f64, pub huber_tol: f64, pub huber_maximumNumberOfIterations: integer }
/// Devuelve también, si se piden, las fuentes de todos los candidatos en un sonido de varios canales.
pub fn Sound_to_FormantPath_any(me: &Sound, lpcType: kLPC_Analysis, timeStep: f64, maximumNumberOfFormants: f64, middleCeiling: f64, analysisWidth: f64, preemphasisFrequency: f64, ceilingStepSize: f64,
    numberOfStepsUpDown: integer, a: Ajustes, fuentes: bool) -> R<(FormantPath, Option<Sound>)> {
    (|| {
        require(timeStep > 0.0, || "The timeStep needs to be larger than zero seconds.".into())?;
        require(ceilingStepSize > 0.0, || "The ceiling step size should be larger than 0.0.".into())?;
        let ceilings = getCeilings(middleCeiling, ceilingStepSize, numberOfStepsUpDown);
        let nyquist = 0.5 / me.dx;
        require(ceilings[ceilings.len() - 1] <= nyquist, || format!("The calculated maximum ceiling is higher than the Nyquist frequency of the sound ({} Hz). Decrease the 'ceiling step size' or the 'number of steps' or both.", d(nyquist)))?;
        let duracion = me.dx * me.nx as f64;
        let physicalAnalysisWidth = (2.0 * analysisWidth).min(duracion);
        let dxLowest = 1.0 / (2.0 * ceilings[0]);
        let nxLowest = ifloor(duracion / dxLowest)?;
        let predictionOrder = iround(2.0 * maximumNumberOfFormants)?;
        checkLPCAnalysisParameters_e(dxLowest, nxLowest, physicalAnalysisWidth, predictionOrder)?;
        let medio = Sound_resampleAndOrPreemphasize(me, middleCeiling, 50, preemphasisFrequency)?;
        let (nt, t1) = Sampled_shortTermAnalysis(&medio, &messageName(&medio), physicalAnalysisWidth, timeStep)?;
        let mut thee = FormantPath_create(me.xmin, me.xmax, nt, timeStep, t1, ceilings.len() as integer);
        let mut multi = if fuentes { Some(Sound_create(ceilings.len() as integer, medio.xmin, medio.xmax, medio.nx, medio.dx, medio.x1)) } else { None };
        for (k, techo) in ceilings.iter().enumerate() {
            let sound = if k as integer == numberOfStepsUpDown { medio.clone() } else { Sound_resampleAndOrPreemphasize(me, *techo, 50, preemphasisFrequency)? };
            let mut lpc = LPC_createCompletelyInitialized(me.xmin, me.xmax, nt, timeStep, t1, predictionOrder, sound.dx);
            match lpcType {
                kLPC_Analysis::BURG => Sound_into_LPC_burg(&sound, &mut lpc, analysisWidth)?,
                kLPC_Analysis::COVARIANCE => Sound_into_LPC_covar(&sound, &mut lpc, analysisWidth)?,
                kLPC_Analysis::MARPLE => Sound_into_LPC_marple(&sound, &mut lpc, analysisWidth, a.marple_tol1, a.marple_tol2)?,
                _ => Sound_into_LPC_auto(&sound, &mut lpc, analysisWidth)?,
            }
            if lpcType == kLPC_Analysis::ROBUST { lpc = LPC_and_Sound_to_LPC_robust(&lpc, &sound, analysisWidth, preemphasisFrequency, a.huber_numberOfStdDev, a.huber_maximumNumberOfIterations, a.huber_tol, true)? }
            thee.formantCandidates.at.push(LPC_to_Formant(&lpc, 50.0)?);
            if let Some(m) = &mut multi {
                let source = Sound_resample(&LPC_Sound_filterInverse(&lpc, &sound)?, 2.0 * middleCeiling, 50)?;
                let n = medio.nx.min(source.nx) as usize;
                m.z.row_mut(k + 1)[..n].copy_from_slice(&source.z.row(1)[..n]);
            }
        }
        thee.ceilings = ceilings;
        capa_de(thee.path.as_mut().expect("path")).intervals.at[0].text = Some((numberOfStepsUpDown + 1).to_string());
        Ok((thee, multi))
    })().context(|| format!("{}: FormantPath not created.", messageName(me)))
}
pub fn FormantPath_getNumberOfFormantTracks(me: &FormantPath) -> integer { me.formantCandidates.at.first().map_or(0, |f| f.maxnFormants as integer) }
pub fn FormantPath_to_Matrix_qSums(me: &FormantPath, numberOfTracks: integer) -> Matrix {
    let pistas = if numberOfTracks == 0 { FormantPath_getNumberOfFormantTracks(me) } else { numberOfTracks } as usize;
    let mut thee = matriz(me);
    for (c, f) in me.formantCandidates.at.iter().enumerate() {
        for (t, f) in f.frames.iter().enumerate() {
            let v = &f.formant[..pistas.min(f.formant.len())];
            let q = v.iter().fold(Largo::from(0.0), |s, q| s + Largo::from(q.frequency / q.bandwidth));
            thee.z[(c + 1, t + 1)] = if v.is_empty() { 0.0 } else { (q / Largo::from(v.len() as f64)).into() };
        }
    }
    thee
}
pub fn FormantPath_to_Matrix_transition(me: &FormantPath, numberOfTracks: integer, maximumCosts: bool) -> Matrix {
    let pistas = if numberOfTracks == 0 { FormantPath_getNumberOfFormantTracks(me) } else { numberOfTracks } as usize;
    let mut thee = matriz(me);
    let cs = &me.formantCandidates.at;
    for t in 1..me.nx as usize {
        for c in 0..cs.len() {
            let ffi = &cs[c].frames[t].formant;
            let (a, z) = extremos(cs.iter().map(|f| {
                let ffj = &f.frames[t - 1].formant;
                let n = pistas.min(ffi.len()).min(ffj.len());
                let s = ffi[..n].iter().zip(ffj).fold(Largo::from(0.0), |s, (a, b)| s + Largo::from(sqrt(a.bandwidth * b.bandwidth) * fabs(a.frequency - b.frequency) / (a.frequency + b.frequency)));
                (s / Largo::from(n as f64)).into()
            }));
            thee.z[(c + 1, t + 1)] = if maximumCosts { z } else { a };
        }
    }
    thee
}
pub fn FormantPath_to_Matrix_stress(me: &FormantPath, windowLength: f64, parameters: &[integer], powerf: f64) -> R<Matrix> {
    (|| {
        let maxn = FormantPath_getNumberOfFormantTracks(me);
        require(!parameters.is_empty() && parameters.len() as integer <= maxn, || format!("The number of parameters should be between 1 and {maxn}."))?;
        let coeficientes = parameters.iter().copied().max().unwrap_or(0);
        require((fma(0.5, me.dx, windowLength) / me.dx) as integer >= coeficientes, || format!("The window length is too short for the number of coefficients you use in the stress determination ({coeficientes}). Either increase your window length or decrease the number of coefficients per track."))?;
        let (Some(a), Some(z)) = (parameters.iter().position(|p| *p > 0), parameters.iter().rposition(|p| *p > 0)) else { return throw("Not all parameter values should equal zero.") };
        let mut thee = matriz(me);
        for (c, f) in me.formantCandidates.at.iter().enumerate() {
            for t in 1..=me.nx {
                let time = Sampled_indexToX(me, t);
                let fm = Formant_to_FormantModeler(f, fma(-0.5, windowLength, time), fma(0.5, windowLength, time), parameters)?;
                thee.z[(c + 1, t as usize)] = FormantModeler_getStress(&fm, a as integer + 1, z as integer + 1, 0, powerf)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: cannot create stress Matrix", messageName(me)))
}
fn exige_candidato(me: &FormantPath, candidate: integer) -> R<usize> {
    let n = me.formantCandidates.at.len();
    require(candidate > 0 && candidate <= n as integer, || format!("The candidate number should be between 1 and {n}."))?;
    Ok(candidate as usize - 1)
}
pub fn FormantPath_getStressOfCandidate(me: &FormantPath, tmin: f64, tmax: f64, fromFormant: integer, toFormant: integer, parameters: &[integer], powerf: f64, candidate: integer) -> R<f64> {
    let fm = Formant_to_FormantModeler(&me.formantCandidates.at[exige_candidato(me, candidate)?], tmin, tmax, parameters)?;
    FormantModeler_getStress(&fm, fromFormant, toFormant, 0, powerf)
}
pub fn FormantPath_getStressOfCandidates(me: &FormantPath, tmin: f64, tmax: f64, fromFormant: integer, toFormant: integer, parameters: &[integer], powerf: f64) -> R<VEC> {
    (1..=me.formantCandidates.at.len() as integer).map(|c| FormantPath_getStressOfCandidate(me, tmin, tmax, fromFormant, toFormant, parameters, powerf, c)).collect()
}
fn mejor(me: &FormantPath, tmin: f64, tmax: f64, parameters: &[integer], powerf: f64) -> R<(integer, VEC)> { let s = FormantPath_getStressOfCandidates(me, tmin, tmax, 0, 0, parameters, powerf)?; Ok((NUMminPos(&s), s)) }
pub fn FormantPath_getOptimalCeiling(me: &FormantPath, tmin: f64, tmax: f64, parameters: &[integer], powerf: f64) -> R<f64> { let (i, _) = mejor(me, tmin, tmax, parameters, powerf)?; Ok(me.ceilings[exige_candidato(me, i)?]) }
pub fn FormantPath_setPath(me: &mut FormantPath, mut tmin: f64, mut tmax: f64, selectedCandidate: integer) -> R<()> {
    let k = exige_candidato(me, selectedCandidate)?;
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    Function_intersectRangeWithDomain(me, &mut tmin, &mut tmax);
    let texto = d(me.ceilings[k]);
    IntervalTier_addInterval_force(capa_de(me.path.as_mut().expect("path")), tmin, tmax, &texto)
}
pub fn FormantPath_setOptimalPath(me: &mut FormantPath, tmin: f64, tmax: f64, parameters: &[integer], powerf: f64) -> R<()> { let (i, _) = mejor(me, tmin, tmax, parameters, powerf)?; FormantPath_setPath(me, tmin, tmax, i) }
/// `numberOfTimeDecimals`: None si no se quieren los tiempos del intervalo.
pub fn FormantPath_downTo_Table_stresses(me: &FormantPath, tmin: f64, tmax: f64, parameters: &[integer], powerf: f64, numberOfStressDecimals: integer, numberOfTimeDecimals: Option<integer>) -> R<Table> {
    (|| {
        mejor(me, tmin, tmax, parameters, powerf)?;
        let n = me.ceilings.len();
        let mut cols: Vec<(String, Vec<String>)> = vec![];
        if let Some(k) = numberOfTimeDecimals { cols.push(("Start(s)".into(), vec![fixed(tmin, k); n])); cols.push(("End(s)".into(), vec![fixed(tmax, k); n])) }
        cols.push(("Ceiling(Hz)".into(), me.ceilings.iter().map(|c| fixed(*c, 1)).collect()));
        let np = parameters.len() as integer;
        for (a, z, nombre) in (1..=np).map(|i| (i, i, format!("Stress{i}"))).chain((2..=np).map(|i| (1, i, format!("Stress1{i}")))) {
            cols.push((nombre, FormantPath_getStressOfCandidates(me, tmin, tmax, a, z, parameters, powerf)?.iter().map(|s| fixed(*s, numberOfStressDecimals)).collect()));
        }
        let mut thee = Table_createWithColumnNames(n as integer, &cols.iter().map(|c| &c.0[..]).collect::<Vec<_>>());
        for (c, (_, v)) in cols.iter().enumerate() { for (r, s) in v.iter().enumerate() { Table_setStringValue(&mut thee, r as integer + 1, c as integer + 1, s) } }
        Ok(thee)
    })().context(|| format!("{}: cannot create Table with stresses of fit.", messageName(me)))
}
pub fn FormantPath_downTo_Table_optimalInterval(me: &FormantPath, tmin: f64, tmax: f64, parameters: &[integer], powerf: f64, c: Columnas, includeOptimumCeiling: bool, includeMinimumStress: bool) -> R<Table> {
    (|| {
        let (i, stresses) = mejor(me, tmin, tmax, parameters, powerf)?;
        let k = if i != 0 { i as usize } else { stresses.len() / 2 };
        let formant = &me.formantCandidates.at[k - 1];
        let (_, ifmin, _) = Sampled_getWindowSamples(formant, tmin, tmax);
        let mut him = Formant_downto_Table(&Formant_extractPart(formant, tmin, tmax)?, c);
        let n = him.rows.at.len() as integer;
        if c.frame { for r in 1..=n { Table_setNumericValue(&mut him, r, 1, (ifmin + r - 1) as f64) } }
        for (pon, nombre, valor) in [(includeOptimumCeiling, "Ceiling(Hz)", fixed(me.ceilings[k - 1], 1)), (includeMinimumStress, "Stress", fixed(stresses[k - 1], 2))] {
            if pon { Table_appendColumn(&mut him, nombre); let c = him.numberOfColumns; for r in 1..=n { Table_setStringValue(&mut him, r, c, &valor) } }
        }
        Ok(him)
    })().context(|| format!("{}could not list as Table.", messageName(me)))
}

#[cfg(test)]
mod pruebas_intervalos {
    use super::*;
    #[test]
    fn candidatos_por_tramos() {
        let mut me = FormantPath::default();
        (me.xmin, me.xmax, me.nx, me.dx, me.x1) = (0.0, 0.5, 5, 0.1, 0.05);
        me.path = Some(Box::new(FormantPath_to_TextGrid_version0(&me, &[2, 2, 3, 3, 3]).unwrap()));
        let t = FormantPath_to_IntervalTier(&me, 0.0, 0.5).unwrap();
        let v: Vec<(f64, f64, &str)> = t.intervals.at.iter().map(|x| (x.xmin, x.xmax, texto(x))).collect();
        assert_eq!(v.len(), 2);
        assert!((v[0].1 - 0.2).abs() < 1e-15 && v[0].2 == "2" && v[1].2 == "3" && v[1].1 == 0.5);
    }
}
