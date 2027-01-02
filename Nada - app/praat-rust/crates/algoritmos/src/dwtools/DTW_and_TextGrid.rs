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

// Las tres versiones antiguas: siempre de X (dominio del TextGrid) a Y, y con el dominio exacto. En Praat no las llama nadie.
pub fn DTW_TextTier_to_TextTier_old(me: &DTW, thee: &TextTier) -> R<TextTier> {
    (|| {
        require(me.xmin == thee.xmin && me.xmax == thee.xmax, || "The domain of the TextTier and the DTW should be equal.".into())?;
        let mut him = thee.clone();
        (him.xmin, him.xmax) = (me.ymin, me.ymax);
        for p in &mut him.points.at { p.number = DTW_getYTimeFromXTime(me, p.number) }
        Ok(him)
    })().context(|| "TextTier not created.".into())
}
pub fn DTW_IntervalTier_to_IntervalTier_old(me: &DTW, thee: &IntervalTier) -> R<IntervalTier> {
    (|| {
        require(me.xmin == thee.xmin && me.xmax == thee.xmax, || "The domain of the IntervalTier and the DTW should be equal.".into())?;
        let mut him = thee.clone();
        (him.xmin, him.xmax) = (me.ymin, me.ymax);
        for i in &mut him.intervals.at { i.xmin = DTW_getYTimeFromXTime(me, i.xmin); i.xmax = DTW_getYTimeFromXTime(me, i.xmax) }
        Ok(him)
    })().context(|| "IntervalTier not created.".into())
}
pub fn DTW_TextGrid_to_TextGrid_old(me: &DTW, thee: &TextGrid) -> R<TextGrid> {
    (|| {
        require(me.xmin == thee.xmin && me.xmax == thee.xmax, || "The domain of the TextGrid and the y-domain of the DTW should be equal.".into())?;
        let mut him = TextGrid::default();
        (him.xmin, him.xmax) = (me.ymin, me.ymax);
        let mut l = FunctionList::default();
        for t in thee.tiers.iter().flat_map(|l| &l.items) {
            if let Some(t) = t.as_any().downcast_ref::<IntervalTier>() { l.items.push(Box::new(DTW_IntervalTier_to_IntervalTier_old(me, t)?)) }
            else if let Some(t) = t.as_any().downcast_ref::<TextTier>() { l.items.push(Box::new(DTW_TextTier_to_TextTier_old(me, t)?)) }
            else { return throw("Unknown tier.") }
        }
        him.tiers = Some(Box::new(l));
        Ok(him)
    })().context(|| "TextGrid not created.".into())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// En los extremos del dominio la conversión de tiempos devuelve el mismo tiempo.
    #[test]
    fn versiones_antiguas() {
        let dtw = DTW_create(0.0, 2.0, 2, 1.0, 0.5, 0.0, 1.0, 2, 0.5, 0.25);
        let mut t = IntervalTier::default();
        (t.xmin, t.xmax) = (dtw.xmin, dtw.xmax);
        let mut i = praat_objetos::clases::TextInterval::default();
        (i.xmin, i.xmax) = (dtw.xmin, dtw.xmax);
        t.intervals.at.push(i);
        let r = DTW_IntervalTier_to_IntervalTier_old(&dtw, &t).unwrap();
        assert_eq!((r.xmin, r.xmax, r.intervals.at[0].xmin, r.intervals.at[0].xmax), (dtw.ymin, dtw.ymax, dtw.xmin, dtw.xmax));
        let mut p = TextTier::default();
        (p.xmin, p.xmax) = (dtw.xmin, dtw.xmax);
        assert_eq!(DTW_TextTier_to_TextTier_old(&dtw, &p).unwrap().xmax, dtw.ymax);
        let mut g = TextGrid::default();
        (g.xmin, g.xmax) = (dtw.xmin, dtw.xmax);
        let mut l = FunctionList::default();
        l.items.push(Box::new(t.clone()));
        l.items.push(Box::new(p.clone()));
        g.tiers = Some(Box::new(l));
        let h = DTW_TextGrid_to_TextGrid_old(&dtw, &g).unwrap();
        assert_eq!((h.xmax, h.tiers.unwrap().items.len()), (dtw.ymax, 2));
        t.xmax += 1.0;
        assert!(DTW_IntervalTier_to_IntervalTier_old(&dtw, &t).is_err());
    }
}
