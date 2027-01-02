// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/FormantModelerList.cpp (David Weenink 2020). Nada de Praat la llama. El dibujo está en praat-graficos,
//! que tiene también los colores (ColoresModeler: no están en la clase de `objetos` y no se guardan).
use super::FormantModeler::{Formant_to_FormantModeler, FormantModeler_getStress};
use crate::comun::*;
use praat_melder::ftoa;
use praat_objetos::thing::Data;
use praat_objetos::clases::{FormantModelerList, FormantModelerListDrawingSpecification, FormantPath};

pub fn FormantPath_to_FormantModelerList(me: &FormantPath, startTime: f64, endTime: f64, numberOfParametersPerTrack: &[integer]) -> R<FormantModelerList> {
    (|| {
        let mut thee = FormantModelerList::default();
        thee.xmin = startTime;
        thee.xmax = endTime;
        require(!numberOfParametersPerTrack.is_empty(), || "The number of items in the parameter list should be larger than zero.".into())?;
        for value in numberOfParametersPerTrack { require(*value >= 0, || "Numbers in the 'Number of parameter list' should be positive.".into())? }
        thee.numberOfParametersPerTrack = numberOfParametersPerTrack.to_vec();
        thee.numberOfTracksPerModel = numberOfParametersPerTrack.len() as integer;
        thee.numberOfModelers = me.formantCandidates.at.len() as integer;
        for (formanti, ceiling) in me.formantCandidates.at.iter().zip(&me.ceilings) {
            let mut fm = Formant_to_FormantModeler(formanti, startTime, endTime, &thee.numberOfParametersPerTrack)?;
            fm.thing_mut().name = Some(ftoa::fixed(*ceiling, 0));
            thee.formantModelers.at.push(fm);
        }
        thee.drawingSpecification = Some(Box::new(FormantModelerList_to_FormantModelerListDrawingSpecification(&thee)));
        Ok(thee)
    })().context(|| format!("{}: FormantModelerList not created.", messageName(me)))
}
fn dibujo(me: &mut FormantModelerList) -> R<&mut FormantModelerListDrawingSpecification> {
    me.drawingSpecification.as_deref_mut().ok_or_else(|| MelderError("FormantModelerList without drawing specification.".into()))
}
pub fn FormantModelerList_showBest3(me: &mut FormantModelerList) -> R<()> {
    let best3 = FormantModelerList_getBest3(me)?;
    let d = dibujo(me)?;
    // Con menos de tres modelos Praat escribe fuera del vector.
    require(d.drawingOrder.len() >= 3, || "There should be at least three models.".into())?;
    d.drawingOrder[..3].copy_from_slice(&best3);
    d.numberOfModelersToDraw = 3;
    Ok(())
}
/// 3: el F1 más suave; 2: F1 y F2; 1: F1, F2 y F3.
pub fn FormantModelerList_markBest3(me: &mut FormantModelerList) -> R<()> {
    let best3 = FormantModelerList_getBest3(me)?;
    let n = me.numberOfModelers;
    let d = dibujo(me)?;
    for imodel in 1..=n {
        let mut best = String::new();
        if imodel == best3[0] { best += "F123" }
        if imodel == best3[1] { best += if best.is_empty() { "F12" } else { "&F12" } }
        if imodel == best3[2] { best += if best.is_empty() { "F1" } else { "&F1" } }
        d.midTopText[imodel as usize - 1] = (!best.is_empty()).then_some(best);
    }
    Ok(())
}
fn estres(me: &FormantModelerList, imodel: usize, fromTrack: integer, toTrack: integer) -> R<f64> {
    FormantModeler_getStress(&me.formantModelers.at[imodel - 1], fromTrack, toTrack, 0, me.varianceExponent)
}
pub fn FormantModelerList_getBestModelIndex(me: &FormantModelerList, fromTrack: integer, toTrack: integer) -> R<integer> {
    let (mut wmin, mut best) = (f64::MAX, 0);
    for imodel in 1..=me.numberOfModelers as usize {
        let w = estres(me, imodel, fromTrack, toTrack)?;
        if w < wmin { wmin = w; best = imodel as integer }
    }
    Ok(best)
}
/// [1] menor estrés sumado de F1 a F3, [2] de F1 y F2, [3] de F1. Sin ningún estrés definido Praat deja basura: aquí 0.
pub fn FormantModelerList_getBest3(me: &FormantModelerList) -> R<[integer; 3]> {
    let mut best = [0; 3];
    let mut minimos = [f64::MAX; 3];
    for imodel in 1..=me.numberOfModelers as usize {
        for track in 1..=3 {
            let stress = estres(me, imodel, 1, track)?;
            let k = 3 - track as usize;
            if stress < minimos[k] { minimos[k] = stress; best[k] = imodel as integer }
        }
    }
    Ok(best)
}
pub fn FormantModelerListDrawingSpecification_showAll(me: &mut FormantModelerListDrawingSpecification) {
    me.numberOfModelersToDraw = me.numberOfModelers;
    for (i, x) in me.drawingOrder.iter_mut().enumerate() { *x = i as integer + 1 }
}
pub fn FormantModelerListDrawingSpecification_getNumberOfShown(me: &FormantModelerListDrawingSpecification) -> integer { me.numberOfModelersToDraw }
pub fn FormantModelerList_to_FormantModelerListDrawingSpecification(me: &FormantModelerList) -> FormantModelerListDrawingSpecification {
    let n = me.numberOfModelers;
    FormantModelerListDrawingSpecification {
        numberOfModelers: n,
        drawingOrder: (1..=n).collect(),
        numberOfModelersToDraw: n,
        boxLineWidth: 4.0,
        midTopText: vec![Some(String::new()); n as usize],
        ..Default::default()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::lpc::LPC_and_Formant::Formant_create;
    /// Tres candidatos con tres formantes rectos; al segundo se le añade ruido en F3 y al tercero en F1.
    #[test]
    fn el_mejor_de_cada_clase() {
        let candidato = |ruido: [f64; 3]| {
            let mut f = Formant_create(0.0, 1.0, 10, 0.1, 0.05, 3);
            for (i, fr) in f.frames.iter_mut().enumerate() {
                fr.numberOfFormants = 3;
                fr.formant = (0..3).map(|k| {
                    let mut q = praat_objetos::clases::Formant_Formant::default();
                    q.frequency = 500.0 * (2 * k + 1) as f64 + 10.0 * i as f64 + ruido[k] * if i % 2 == 0 { 1.0 } else { -1.0 };
                    q.bandwidth = 50.0;
                    q
                }).collect();
            }
            f
        };
        let mut path = FormantPath::default();
        (path.xmin, path.xmax) = (0.0, 1.0);
        for (ruido, techo) in [([1.0, 1.0, 1.0], 5000.0), ([0.5, 0.5, 400.0], 5250.5), ([300.0, 1.0, 1.0], 5500.0)] {
            path.formantCandidates.at.push(candidato(ruido));
            path.ceilings.push(techo);
        }
        let mut me = FormantPath_to_FormantModelerList(&path, 0.0, 1.0, &[3, 3, 3]).unwrap();
        assert_eq!((me.numberOfModelers, me.numberOfTracksPerModel), (3, 3));
        assert_eq!(me.formantModelers.at[1].thing().name.as_deref(), Some("5250"));
        assert_eq!(FormantModelerList_getBest3(&me).unwrap(), [1, 2, 2]);
        assert_eq!(FormantModelerList_getBestModelIndex(&me, 1, 1).unwrap(), 2);
        FormantModelerList_markBest3(&mut me).unwrap();
        let d = me.drawingSpecification.as_ref().unwrap();
        assert_eq!(d.midTopText, [Some("F123".to_string()), Some("F12&F1".to_string()), None]);
        FormantModelerList_showBest3(&mut me).unwrap();
        let d = me.drawingSpecification.as_deref_mut().unwrap();
        assert_eq!((d.drawingOrder.clone(), FormantModelerListDrawingSpecification_getNumberOfShown(d)), (vec![1, 2, 2], 3));
        FormantModelerListDrawingSpecification_showAll(d);
        assert_eq!(d.drawingOrder, [1, 2, 3]);
        assert!(FormantPath_to_FormantModelerList(&path, 0.0, 1.0, &[]).is_err());
    }
}
