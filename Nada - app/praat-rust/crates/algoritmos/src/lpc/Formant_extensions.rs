// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Formant_extensions.cpp (David Weenink 2012-2025) y Formant_downto_Table, de fon/Formant.cpp (Paul Boersma).
use super::LPC_and_Formant::Formant_create;
use crate::comun::*;
use crate::dwtools::DataModeler::*;
use crate::fon::*;
use crate::fon2::RealTier_addPoint;
use crate::tabla::*;
use praat_melder::ftoa::fixed;
use praat_numeros::*;
use praat_objetos::clases::{Formant, IntensityTier, Matrix, Spectrogram, Table};
use praat_objetos::enums::{kDataModelerData, kDataModelerFunction};

crate::opciones!(kSlopeCurve, PARABOLIC, 1 EXPONENTIAL_PLUS_CONSTANT "Exponential plus constant", 2 PARABOLIC "Parabolic", 3 SIGMOID_PLUS_CONSTANT "Sigmoid plus constant");
pub fn Formant_listFormantSlope(me: &Formant, iformant: integer, mut tmin: f64, mut tmax: f64, curveType: kSlopeCurve) -> R<VEC> {
    Function_bidirectionalAutowindow(me, &mut tmin, &mut tmax);
    require(Function_intersectRangeWithDomain(me, &mut tmin, &mut tmax), || "The requested time range should be within the domain of the Formant.".into())?;
    let (np, tipo) = match curveType {
        kSlopeCurve::PARABOLIC => (3, kDataModelerFunction::POLYNOME),
        kSlopeCurve::EXPONENTIAL_PLUS_CONSTANT => (3, kDataModelerFunction::EXPONENTIAL_PLUS_CONSTANT),
        _ => (4, kDataModelerFunction::SIGMOID_PLUS_CONSTANT),
    };
    let (n, itmin, itmax) = Sampled_getWindowSamples(me, tmin, tmax);
    if n < np { return Ok(vec![undefined; np as usize + 4]) }
    let mut dm = DataModeler_create(tmin, tmax, n, np, tipo)?;
    let mut k = 0;
    for i in itmin..=itmax {
        let Some(f) = me.frames[i as usize - 1].formant.get(iformant as usize - 1) else { continue };
        if isundef(f.frequency) || isundef(f.bandwidth) { continue }
        let d = &mut dm.data[k];
        (d.x, d.y, d.sigmaY, d.status) = (Sampled_indexToX(me, i), f.frequency, f.bandwidth, kDataModelerData::VALID);
        k += 1;
    }
    require(k as integer >= np, || "Not enough valid data points.".into())?;
    dm.data.truncate(k);
    dm.numberOfDataPoints = k as integer;
    DataModeler_fit(&mut dm)?;
    let (flocus, ftarget) = (DataModeler_getModelValueAtX(&dm, tmin), DataModeler_getModelValueAtX(&dm, tmax));
    let mut r = vec![(ftarget - flocus) / (tmax - tmin), DataModeler_getCoefficientOfDetermination(&dm)?.0, flocus, ftarget];
    r.extend(DataModeler_listParameterValues(&dm));
    Ok(r)
}
pub fn Matrix_getValueAtXY(me: &Matrix, x: f64, y: f64) -> f64 {
    let (row, col) = ((y - me.y1) / me.dy + 1.0, (x - me.x1) / me.dx + 1.0);
    if !(row >= 0.5 && row <= me.ny as f64 + 0.5 && col >= 0.5 && col <= me.nx as f64 + 0.5) { return undefined }
    let (r, c) = (row.floor(), col.floor());
    let (drow, dcol) = (row - r, col - c);
    let (abajo, arriba) = ((r as integer).max(1) as usize, (r as integer + 1).min(me.ny) as usize);
    let (izq, der) = ((c as integer).max(1) as usize, (c as integer + 1).min(me.nx) as usize);
    let s = fma((1.0 - drow) * (1.0 - dcol), me.z[(abajo, izq)], drow * (1.0 - dcol) * me.z[(arriba, izq)]);
    let s = fma((1.0 - drow) * dcol, me.z[(abajo, der)], s);
    fma(drow * dcol, me.z[(arriba, der)], s)
}
pub fn Formant_Spectrogram_to_IntensityTier(me: &Formant, thee: &Spectrogram, iformant: integer) -> R<IntensityTier> {
    (|| {
        require(me.xmin == thee.xmin && me.xmax == thee.xmax, || "The start and end times of the Formant and the Spectrogram should be equal.".into())?;
        require(iformant > 0 && iformant <= me.maxnFormants as integer, || format!("Formant number should be in the range [1, {}].", me.maxnFormants))?;
        let mut him = IntensityTier::default();
        him.xmin = me.xmin;
        him.xmax = me.xmax;
        let (mut antes_dB, mut antes_t) = (-80000.0, me.xmin);
        for i in 1..=me.nx {
            let time = Sampled_indexToX(me, i);
            let value = me.frames[i as usize - 1].formant.get(iformant as usize - 1).map_or(0.0, |f| Matrix_getValueAtXY(thee, time, f.frequency));
            let value = if isdefined(value) { value } else { 0.0 };
            let dB = 10.0 * log10((value + 1e-30) / 4.0e-10);
            if dB != antes_dB {
                if i > 1 && antes_t < fma(-1.5, me.dx, time) { RealTier_addPoint(&mut him, time - me.dx, antes_dB) }
                RealTier_addPoint(&mut him, time, dB);
                antes_t = time;
            }
            antes_dB = dB;
        }
        Ok(him)
    })().context(|| format!("IntensityTier not created from {} and {}.", messageName(me), messageName(thee)))
}
pub fn Formant_extractPart(me: &Formant, mut tmin: f64, mut tmax: f64) -> R<Formant> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    require(tmin < me.xmax && tmax > me.xmin, || format!("Your start and end time should be between {} and {}.", d(me.xmin), d(me.xmax))).context(|| "Formant part could not be extracted.".into())?;
    let (n, ifmin, ifmax) = Sampled_getWindowSamples(me, tmin, tmax);
    let mut thee = Formant_create(tmin, tmax, n, me.dx, Sampled_indexToX(me, ifmin), me.maxnFormants as integer);
    thee.frames.clone_from_slice(part(&me.frames, ifmin, ifmax));
    Ok(thee)
}
/// Columnas de Formant_downto_Table; los decimales en None quitan la columna.
#[derive(Clone, Copy)]
pub struct Columnas { pub frame: bool, pub time: Option<integer>, pub intensity: Option<integer>, pub numberOfFormants: bool, pub frequencyDecimals: integer, pub bandwidths: bool }
pub fn Formant_downto_Table(me: &Formant, c: Columnas) -> Table {
    let mut nombres: Vec<String> = vec![];
    if c.frame { nombres.push("frame".into()) }
    if c.time.is_some() { nombres.push("time(s)".into()) }
    if c.intensity.is_some() { nombres.push("intensity".into()) }
    if c.numberOfFormants { nombres.push("nformants".into()) }
    for i in 1..=me.maxnFormants { nombres.push(format!("F{i}(Hz)")); if c.bandwidths { nombres.push(format!("B{i}(Hz)")) } }
    let mut thee = Table_createWithColumnNames(me.nx, &nombres.iter().map(|s| &s[..]).collect::<Vec<_>>());
    for (i, f) in me.frames.iter().enumerate() {
        let i = i as integer + 1;
        let mut v: Vec<String> = vec![];
        if c.frame { v.push(d(i as f64)) }
        if let Some(n) = c.time { v.push(fixed(Sampled_indexToX(me, i), n)) }
        if let Some(n) = c.intensity { v.push(fixed(f.intensity, n)) }
        if c.numberOfFormants { v.push(d(f.numberOfFormants as f64)) }
        for q in &f.formant { v.push(fixed(q.frequency, c.frequencyDecimals)); if c.bandwidths { v.push(fixed(q.bandwidth, c.frequencyDecimals)) } }
        v.resize(nombres.len(), d(undefined));
        for (k, s) in v.iter().enumerate() { Table_setStringValue(&mut thee, i, k as integer + 1, s) }
    }
    thee
}

/// LPC/Formant_extensions.cpp y fon/Matrix.cpp (Matrix_formula_part).
/// El contexto conserva las variables y los objetos disponibles en el guion.
pub fn Formant_formula(me: &mut Formant, mut tmin: f64, mut tmax: f64, mut formantmin: integer, mut formantmax: integer, interpreter: &mut praat_interprete::Praat, expression: &str) -> R<()> {
    use praat_interprete::{formula::{Resultado, EXPRESSION_TYPE_NUMERIC}, Obj};
    use std::{cell::RefCell, rc::Rc};
    (|| {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let n = me.maxnFormants as i64;
        // Esta desigualdad esta asi en Praat 7.0.04.
        if formantmax >= formantmin { formantmin = 1; formantmax = n; }
        formantmin = formantmin.max(1);
        formantmax = formantmax.min(n);
        require(n > 0 && formantmax >= 0 && formantmin <= n + 1, || "Invalid formant range.".into())?;
        let mut fb = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, (2*n) as f64, 2*n, 1.0, 1.0);
        for (i, frame) in me.frames.iter().enumerate() {
            for (j, f) in frame.formant.iter().take(frame.numberOfFormants.min(n) as usize).enumerate() {
                fb.z[(2*j+1, i+1)] = f.frequency;
                fb.z[(2*j+2, i+1)] = f.bandwidth;
            }
        }
        let (_, first, last) = Matrix_getWindowSamplesX(&fb, tmin, tmax)?;
        let (mut low, mut high) = ((2*formantmin-1) as f64, (2*formantmax) as f64);
        SampledXY_unidirectionalAutowindowY(&fb, &mut low, &mut high);
        let (_, bottom, top) = Matrix_getWindowSamplesY(&fb, low, high)?;
        let matrix_name = messageName(&fb);
        let source: Obj = Rc::new(RefCell::new(Box::new(fb)));
        let scope = interpreter.theInterpreter.clone().or_else(|| interpreter.interpretes.last().cloned());
        (|| -> R<()> {
            interpreter.Formula_compile(scope.as_ref(), Some(source.clone()), expression, EXPRESSION_TYPE_NUMERIC, true)?;
            for row in bottom..=top {
                for col in first..=last {
                    let Resultado::Numero(value) = interpreter.Formula_run(row, col)? else { unreachable!() };
                    source.borrow_mut().as_any_mut().downcast_mut::<Matrix>().unwrap().z[(row as usize,col as usize)] = value;
                }
            }
            Ok(())
        })().context(|| format!("{matrix_name}: formula not completed."))?;
        let obj = source.borrow();
        let fb = obj.as_any().downcast_ref::<Matrix>().unwrap();
        for col in first..=last {
            let frame = &mut me.frames[col as usize - 1];
            let mut to = formantmin as usize - 1;
            let count = frame.numberOfFormants;
            require(count <= n && to <= frame.formant.len(), || "Invalid formant range.".into())?;
            for j in (formantmin..=count.min(formantmax)).chain(formantmax+1..=count) {
                let frequency = fb.z[(2*j as usize-1,col as usize)];
                let bandwidth = fb.z[(2*j as usize,col as usize)];
                if frequency > 0.0 && bandwidth > 0.0 {
                    require(to < frame.formant.len(), || "Invalid formant range.".into())?;
                    frame.formant[to].frequency = frequency;
                    frame.formant[to].bandwidth = bandwidth;
                    to += 1;
                } else {
                    frame.formant[j as usize - 1].frequency = 0.0;
                    frame.formant[j as usize - 1].bandwidth = 0.0;
                }
            }
            frame.numberOfFormants = to as i64;
            frame.formant.truncate(to);
        }
        Ok(())
    })().context(|| format!("{}: not filtered.", messageName(me)))
}
