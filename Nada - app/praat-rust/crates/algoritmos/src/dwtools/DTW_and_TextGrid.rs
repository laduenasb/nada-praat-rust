// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/DTW_and_TextGrid.cpp (David Weenink 2016-2023).
use crate::comun::*;
use crate::dwtools::DTW::*;
use crate::fon::*;
use crate::tabla::*;
use praat_numeros::*;
use praat_objetos::clases::{FunctionList, IntervalTier, Table, TextGrid, TextTier, DTW};

/// Hacia dónde se proyecta un objeto con este dominio: (nuevo principio, nuevo final, conversión del tiempo).
fn proyecta<'a>(me: &'a DTW, xmin: f64, xmax: f64, precision: f64) -> Option<(f64, f64, Box<dyn Fn(f64) -> f64 + 'a>)> {
    if fabs(me.ymin - xmin) <= precision && fabs(me.ymax - xmax) <= precision { Some((me.xmin, me.xmax, Box::new(|t| DTW_getXTimeFromYTime(me, t)))) }
    else if fabs(me.xmin - xmin) <= precision && fabs(me.xmax - xmax) <= precision { Some((me.ymin, me.ymax, Box::new(|t| DTW_getYTimeFromXTime(me, t)))) }
    else { None }
}
pub fn DTW_TextTier_to_TextTier(me: &DTW, thee: &TextTier, precision: f64) -> R<TextTier> {
    let Some((a, b, f)) = proyecta(me, thee.xmin, thee.xmax, precision) else { return throw("The domain of the TextTier and one of the domains of the DTW should be equal.").context(|| "TextTier not created from DTW & TextTier.".into()) };
    let mut him = thee.clone();
    (him.xmin, him.xmax) = (a, b);
    for p in &mut him.points.at { p.number = f(p.number) }
    Ok(him)
}
pub fn DTW_IntervalTier_to_IntervalTier(me: &DTW, thee: &IntervalTier, precision: f64) -> R<IntervalTier> {
    (|| {
        let Some((a, b, f)) = proyecta(me, thee.xmin, thee.xmax, precision) else { return throw("The domain of the IntervalTier and one of the domains of the DTW should be equal.") };
        let mut him = thee.clone();
        (him.xmin, him.xmax) = (a, b);
        let mut xmin = a;
        for i in &mut him.intervals.at { i.xmin = xmin; xmin = f(i.xmax); i.xmax = xmin }
        let u = him.intervals.at.last_mut().unwrap();
        u.xmax = b;
        require(u.xmin < u.xmax, || format!("Interval runs from {} to {} seconds.", d(u.xmin), d(u.xmax)))?;
        Ok(him)
    })().context(|| "DTW & IntervalTier: new IntervalTier not created.".into())
}
pub fn DTW_TextGrid_to_TextGrid(me: &DTW, thee: &TextGrid, precision: f64) -> R<TextGrid> {
    (|| {
        let Some((a, b, _)) = proyecta(me, thee.xmin, thee.xmax, precision) else { return throw("The domain of the TextGrid should be equal to one of the domains of the DTW.") };
        let mut him = TextGrid::default();
        (him.xmin, him.xmax) = (a, b);
        let mut l = FunctionList::default();
        for t in thee.tiers.iter().flat_map(|l| &l.items) {
            if let Some(t) = t.as_any().downcast_ref::<IntervalTier>() { l.items.push(Box::new(DTW_IntervalTier_to_IntervalTier(me, t, precision)?)) }
            else if let Some(t) = t.as_any().downcast_ref::<TextTier>() { l.items.push(Box::new(DTW_TextTier_to_TextTier(me, t, precision)?)) }
            else { return throw("Unknown tier.") }
        }
        him.tiers = Some(Box::new(l));
        Ok(him)
    })().context(|| "DTW & TextGrid: new TextGrid not created.".into())
}
pub fn DTW_IntervalTier_to_Table(me: &DTW, thee: &IntervalTier, precision: f64) -> R<Table> {
    (|| {
        let haciaX = fabs(me.ymin - thee.xmin) <= precision && fabs(me.ymax - thee.xmax) <= precision;
        let Some((_, _, f)) = proyecta(me, thee.xmin, thee.xmax, precision) else { return throw("The domain of the IntervalTier and one of the domains of the DTW should be equal.") };
        let mut him = Table_createWithColumnNames(thee.intervals.at.len() as integer, &["tmin", "tmax", "label", "dist"]);
        let mut k = 0;
        for (i, t) in thee.intervals.at.iter().enumerate() {
            let (a, b) = (f(t.xmin), f(t.xmax));
            let (n, _, ultimo) = if haciaX { Matrix_getWindowSamplesX(me, a, b)? } else { Matrix_getWindowSamplesY(me, a, b)? };
            let mut suma = 0.0;
            while k + 1 < me.pathLength as usize {
                let p = &me.path[k];
                if (if haciaX { p.x } else { p.y }) >= ultimo { break }
                suma += me.z[(p.y as usize, p.x as usize)];
                k += 1;
            }
            let i = i as integer + 1;
            Table_setNumericValue(&mut him, i, 1, t.xmin);
            Table_setNumericValue(&mut him, i, 2, t.xmax);
            Table_setStringValue(&mut him, i, 3, t.text.as_deref().unwrap_or(""));
            Table_setNumericValue(&mut him, i, 4, suma / n as f64);
        }
        Ok(him)
    })().context(|| format!("{}: no Table with distances created.", messageName(me)))
}
