// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/praat_TimeTier.cpp, parte de praat_TimeFunction.cpp, praat_TextGrid_init.cpp y praat_Tiers.cpp (Paul Boersma): lo que el generador no sabe hacer.
use super::*;
/// El objeto como AnyTier (en Praat, una conversión de puntero).
fn tier(x: &dyn Data) -> &dyn PorTiempo {
    let a = x.as_any();
    macro_rules! mira { ($($c:ident)*) => { $(if let Some(y) = a.downcast_ref::<$c>() { return y })* } }
    mira!(RealTier PitchTier IntensityTier DurationTier AmplitudeTier SpectrumTier TextTier FormantTier VocalTractTier ERPTier);
    panic!("{} no tiene puntos", x.class_info().name)
}
fn tier_mut(x: &mut dyn Data) -> &mut dyn PorTiempo {
    let a = x.as_any_mut();
    macro_rules! mira { ($($c:ident)*) => { $(if a.is::<$c>() { return a.downcast_mut::<$c>().unwrap() })* } }
    mira!(RealTier PitchTier IntensityTier DurationTier AmplitudeTier SpectrumTier TextTier FormantTier VocalTractTier ERPTier);
    panic!("no tiene puntos")
}
fn lee<T>(c: &Ctx, f: impl Fn(&dyn PorTiempo) -> T) -> T { let o = c.h.seleccion()[0].1.clone(); let x = o.borrow(); f(tier(&**x)) }
fn cambia_todos<T: crate::clases::Clase>(c: &mut Ctx, f: impl Fn(&mut dyn PorTiempo)) -> R<()> {
    c.modifica_cada::<T>(|_, o| {
        f(tier_mut(&mut **o.borrow_mut()));
        Ok(())
    })
}
fn rejilla(c: &Ctx) -> Obj { c.uno::<TextGrid>().0 }
fn peekTier(me: &TextGrid, n: i64) -> R<&dyn Data> {
    let k = me.tiers.as_ref().map_or(0, |t| t.items.len());
    if n > k as i64 { return throw(format!("Your tier number ({n}) should not be greater than the number of tiers ({k}).")) }
    Ok(&*me.tiers.as_ref().unwrap().items[u(n)])
}
fn peekIntervalTier(me: &TextGrid, n: i64) -> R<&IntervalTier> { peekTier(me, n)?.as_any().downcast_ref().ok_or(MelderError("Your tier should be an interval tier.".into())) }
fn peekTextTier(me: &TextGrid, n: i64) -> R<&TextTier> { peekTier(me, n)?.as_any().downcast_ref().ok_or(MelderError("Your tier should be a point tier (TextTier).".into())) }
fn peekInterval(me: &TextGrid, n: i64, i: i64) -> R<&TextInterval> { let t = peekIntervalTier(me, n)?; if i > t.intervals.at.len() as i64 { throw("Interval number too large.") } else { Ok(&t.intervals.at[u(i)]) } }
fn peekPoint(me: &TextGrid, n: i64, i: i64) -> R<&TextPoint> { let t = peekTextTier(me, n)?; if i > t.points.at.len() as i64 { throw("Point number too large.") } else { Ok(&t.points.at[u(i)]) } }
/// Una pregunta a la TextGrid con número de tier y otro dato.
macro_rules! rejillas { ($t:ident, $($n:literal $como:ident $u:literal |$me:ident, $k:ident, $a:ident| $e:expr;)*) => { $($t.insert($n, |c| {
    let o = rejilla(c); let x = { let $me = &*ver::<TextGrid>(&o); let $a = &c.a; let $k = $a.i("tierNumber"); $e }; c.$como(x, $u); Ok(())
});)* } }
fn no_se(que: &str, k: i64, me: &TextGrid, n: usize) -> String { format!("You cannot remove a {que} from tier {k} of {}, because that TextGrid has only {n} tiers.", messageName(me)) }
fn quita_borde(c: &mut Ctx, izquierda: bool) -> R<()> {
    let (k, i) = (c.a.i("tierNumber"), c.a.i("intervalNumber"));
    c.modifica_cada::<TextGrid>(|_, o| {
        let me = &mut *cambia::<TextGrid>(o); let nombre = messageName(&*me); let n = me.tiers.as_ref().unwrap().items.len();
        if k > n as i64 { return throw(no_se("boundary", k, me, n)) }
        let Some(t) = me.tiers.as_mut().unwrap().items[u(k)].as_any_mut().downcast_mut::<IntervalTier>() else {
            return throw(format!("You cannot remove a boundary from tier {k} of {nombre}, because that tier is a point tier instead of an interval tier.")) };
        let m = t.intervals.at.len() as i64;
        if i > m { return throw(format!("You cannot remove a boundary from interval {i} of tier {k} of {nombre}, because that tier has only {m} intervals.")) }
        if izquierda {
            if i == 1 { return throw(format!("You cannot remove the left boundary from interval 1 of tier {k} of {nombre}, because this is at the left edge of the tier.")) }
            IntervalTier_removeLeftBoundary(t, i)?;
        } else {
            if i == m { return throw(format!("You cannot remove the right boundary from interval {i} of tier {k} of {nombre}, because this is at the right edge of the tier.")) }
            IntervalTier_removeLeftBoundary(t, i + 1)?;
        }
        Ok(())
    })
}
fn mete_tier(c: &mut Ctx, mut haz: impl FnMut(&TextGrid) -> R<Box<dyn Data>>, recorta: bool) -> R<()> {
    let (mut pos, n) = (c.a.i("position"), c.a.s("name").to_string());
    c.modifica_cada::<TextGrid>(|_, o| {
        let me = &mut *cambia::<TextGrid>(o);
        let mut t = haz(me)?;
        let v = &mut me.tiers.as_mut().unwrap().items;
        if recorta { pos = pos.min(v.len() as i64 + 1) }
        t.thing_mut().name = Some(n.clone());
        let q = if pos < 1 || pos > v.len() as i64 { v.len() } else { u(pos) };   // addItemAtPosition_move
        v.insert(q, t);
        Ok(())
    })
}
/// praat_new de una SoundList convertida en Collection: cada sonido va suelto a la lista.
pub fn suelta(c: &mut Ctx, v: Vec<Box<dyn Data>>, nombre: &str) -> R<()> {
    let mut x = Collection::default(); x.items = v; c.nuevo(x, nombre)
}
pub fn apunta(t: &mut Tabla) {
    // Aquí hace falta el objeto entero, no su parte de Function (en Praat son métodos virtuales).
    t.insert("MODIFY_TimeFunction_shiftTimesBy", |c| {
        let x = c.a.r("shift");
        c.modifica_cada::<Function>(|_, o| {
            Function_shiftXBy(&mut **o.borrow_mut(), x);
            Ok(())
        })
    });
    t.insert("MODIFY_TimeFunction_shiftTimesTo", |c| {
        let (k, x) = (c.a.i("shift"), c.a.r("toTime"));
        c.modifica_cada::<Function>(|_, o| {
            let mut m = o.borrow_mut();
            let g = funcion(&**m);
            let de = if k == 1 { g.xmin } else if k == 2 { 0.5 * (g.xmin + g.xmax) } else { g.xmax };
            Function_shiftXTo(&mut **m, de, x);
            Ok(())
        })
    });
    t.insert("MODIFY_TimeFunction_shiftToZero", |c| {
        c.modifica_cada::<Function>(|_, o| {
            let mut m = o.borrow_mut();
            let de = funcion(&**m).xmin;
            Function_shiftXTo(&mut **m, de, 0.0);
            Ok(())
        })
    });
    t.insert("MODIFY_TimeFunction_scaleTimesBy", |c| {
        let x = c.a.r("factor");
        c.modifica_cada::<Function>(|_, o| {
            Function_scaleXBy(&mut **o.borrow_mut(), x);
            Ok(())
        })
    });
    t.insert("MODIFY_TimeFunction_scaleTimesTo", |c| {
        let (a, b) = (c.a.r("newStartTime"), c.a.r("newEndTime"));
        if a >= b { return throw("New end time should be greater than new start time.") }
        c.modifica_cada::<Function>(|_, o| {
            Function_scaleXTo(&mut **o.borrow_mut(), a, b);
            Ok(())
        })
    });
    for n in ["NEW1_TextGrid_Sound_extractAllIntervals", "NEW1_TextGrid_Sound_extractNonemptyIntervals", "NEW1_TextGrid_Sound_extractIntervals", "NEW1_TextGrid_Sound_extractIntervalsWhere"] { t.insert(n, |c| {
        let (g, y) = (c.uno::<TextGrid>().0, c.uno::<Sound>().0);
        let l = { let (me, you, i, q) = (ver::<TextGrid>(&g), ver::<Sound>(&y), c.a.i("tierNumber"), c.a.b("preserveTimes"));
            if c.f.nombre.ends_with("AllIntervals") { TextGrid_Sound_extractAllIntervals(&me, &you, i, q)? } else if c.f.nombre.ends_with("NonemptyIntervals") { TextGrid_Sound_extractNonemptyIntervals(&me, &you, i, q)? }
            else if c.f.nombre.ends_with("Where") { TextGrid_Sound_extractIntervalsWhere(&me, &you, i, kMelder_string(c.a.i("extractEveryIntervalWhoseLabel___") as i32), c.a.s("__theText"), q)? }
            else { TextGrid_Sound_extractIntervalsWhere(&me, &you, i, kMelder_string::EQUAL_TO, c.a.s("labelText"), q)? } };
        suelta(c, l.items.iter().map(|x| x.data_copy()).collect(), "dummy")
    }); }
    t.insert("INTEGER_TimeTier_getNumberOfPoints", |c| { let x = lee(c, |t| t.n()); c.entero(x, " points"); Ok(()) });
    t.insert("INTEGER_TimeTier_getLowIndexFromTime", |c| { let q = c.a.r("time"); let x = lee(c, |t| if t.n() == 0 { undefined } else { AnyTier_timeToLowIndex(t, q) as f64 }); c.real(x, ""); Ok(()) });
    t.insert("INTEGER_TimeTier_getHighIndexFromTime", |c| { let q = c.a.r("time"); let x = lee(c, |t| if t.n() == 0 { undefined } else { AnyTier_timeToHighIndex(t, q) as f64 }); c.real(x, ""); Ok(()) });
    t.insert("INTEGER_TimeTier_getNearestIndexFromTime", |c| { let q = c.a.r("time"); let x = lee(c, |t| if t.n() == 0 { undefined } else { AnyTier_timeToNearestIndex(t, q) as f64 }); c.real(x, ""); Ok(()) });
    t.insert("REAL_TimeTier_getTimeFromIndex", |c| { let q = c.a.i("pointNumber"); let x = lee(c, |t| if q > t.n() { undefined } else { t.num(q) }); c.real(x, " seconds"); Ok(()) });
    // TimeTier trabaja con PorTiempo, que también implementa VocalTractTier.
    t.insert("MODIFY_TimeTier_removePoint", |c| { let q = c.a.i("pointNumber"); cambia_todos::<Function>(c, |t| AnyTier_removePoint(t, q)) });
    t.insert("MODIFY_TimeTier_removePointNear", |c| { let q = c.a.r("time"); cambia_todos::<Function>(c, |t| AnyTier_removePointNear(t, q)) });
    t.insert("MODIFY_ERPTier_removeEventsBetween", |c| { let (a, b) = (c.a.r("fromTime"), c.a.r("toTime")); cambia_todos::<ERPTier>(c, |t| AnyTier_removePointsBetween(t, a, b)) });
    t.insert("MODIFY_TimeTier_removePointsBetween", |c| { let (a, b) = (c.a.r("fromTime"), c.a.r("toTime")); cambia_todos::<Function>(c, |t| AnyTier_removePointsBetween(t, a, b)) });
    for n in ["NEW_TextTier_downto_PointProcess", "NEW_AmplitudeTier_downto_PointProcess", "NEW_DurationTier_downto_PointProcess", "NEW_IntensityTier_downto_PointProcess", "NEW_PitchTier_downto_PointProcess", "NEW_RealTier_downto_PointProcess"] {
        t.insert(n, |c| { for (_, o, n) in c.h.seleccion() { let x = AnyTier_downto_PointProcess(tier(&**o.borrow()))?; c.nuevo(x, &n)? } Ok(()) });
    }
    rejillas!(t,
        "REAL_TextGrid_getStartTimeOfInterval" real " seconds" |me, k, a| peekInterval(me, k, a.i("intervalNumber"))?.xmin;
        "REAL_TextGrid_getEndTimeOfInterval" real " seconds" |me, k, a| peekInterval(me, k, a.i("intervalNumber"))?.xmax;
        "REAL_TextGrid_getTimeOfPoint" real " seconds" |me, k, a| peekPoint(me, k, a.i("pointNumber"))?.number;
        "INTEGER_TextGrid_getNumberOfIntervals" entero " intervals" |me, k, a| peekIntervalTier(me, k)?.intervals.at.len() as i64;
        "INTEGER_TextGrid_getNumberOfPoints" entero " (points" |me, k, a| peekTextTier(me, k)?.points.at.len() as i64;
        "INTEGER_TextGrid_getLowIntervalAtTime" entero " (low interval)" |me, k, a| IntervalTier_timeToHighIndex(peekIntervalTier(me, k)?, a.r("time"));   // Low y High están cambiadas en Praat.
        "INTEGER_TextGrid_getHighIntervalAtTime" entero " (high interval)" |me, k, a| IntervalTier_timeToLowIndex(peekIntervalTier(me, k)?, a.r("time"));
        "INTEGER_TextGrid_getIntervalAtTime" entero " (interval number)" |me, k, a| IntervalTier_timeToIndex(peekIntervalTier(me, k)?, a.r("time"));
        "INTEGER_TextGrid_getIntervalEdgeFromTime" entero " (interval edge)" |me, k, a| IntervalTier_hasTime(peekIntervalTier(me, k)?, a.r("time"));
        "INTEGER_TextGrid_getIntervalBoundaryFromTime" entero " (interval boundary)" |me, k, a| IntervalTier_hasBoundary(peekIntervalTier(me, k)?, a.r("time"));
        "INTEGER_TextGrid_getLowIndexFromTime" entero " (low index)" |me, k, a| AnyTier_timeToLowIndex(peekTextTier(me, k)?, a.r("time"));
        "INTEGER_TextGrid_getHighIndexFromTime" entero " (high index)" |me, k, a| AnyTier_timeToHighIndex(peekTextTier(me, k)?, a.r("time"));
        "INTEGER_TextGrid_getNearestIndexFromTime" entero " (nearest index)" |me, k, a| AnyTier_timeToNearestIndex(peekTextTier(me, k)?, a.r("time"));
    );
    t.insert("STRING_TextGrid_getLabelOfInterval", |c| { let o = rejilla(c); let x = s(&peekInterval(&ver(&o), c.a.i("tierNumber"), c.a.i("intervalNumber"))?.text).to_string(); c.informa(&x); Ok(()) });
    t.insert("STRING_TextGrid_getLabelOfPoint", |c| { let o = rejilla(c); let x = s(&peekPoint(&ver(&o), c.a.i("tierNumber"), c.a.i("pointNumber"))?.mark).to_string(); c.informa(&x); Ok(()) });
    t.insert("STRING_TextGrid_getTierName", |c| { let o = rejilla(c); let x = s(&peekTier(&ver(&o), c.a.i("tierNumber"))?.thing().name).to_string(); c.informa(&x); Ok(()) });
    t.insert("BOOLEAN_TextGrid_isIntervalTier", |c| {
        let o = rejilla(c); let k = c.a.i("tierNumber");
        let si = isa(peekTier(&ver(&o), k)?, "IntervalTier");
        c.logico(si as i64 as f64, &if si { format!(" (yes, tier {k} is an interval tier)") } else { format!(" (no, tier {k} is a point tier)") }); Ok(())
    });
    t.insert("NEW1_TextGrid_extractTier", |c| { let k = c.a.i("tierNumber"); for (o, _) in c.todos::<TextGrid>() { let x = peekTier(&ver(&o), k)?.data_copy(); let n = s(&x.thing().name).to_string(); c.nuevo_caja(x, &n)? } Ok(()) });
    t.insert("NEW1_TextGrid_extractOneTier", |c| {
        let k = c.a.i("tierNumber");
        for (o, _) in c.todos::<TextGrid>() {
            let (g, n) = { let me = &*ver::<TextGrid>(&o); let t = peekTier(me, k)?; let mut g = TextGrid_createWithoutTiers(1e308, -1e308)?; TextGrid_addTier_copy(&mut g, t)?; (g, s(&t.thing().name).to_string()) };
            c.nuevo(g, &n)?;
        }
        Ok(())
    });
    t.insert("NEW1_AnyTier_into_TextGrid", |c| { let mut g = TextGrid_createWithoutTiers(1e308, -1e308)?; for (_, o, _) in c.h.seleccion() { TextGrid_addTier_copy(&mut g, &**o.borrow())? } c.nuevo(g, "grid") });
    t.insert("MODIFY_TextGrid_removeLeftBoundary", |c| quita_borde(c, true));
    t.insert("MODIFY_TextGrid_removeRightBoundary", |c| quita_borde(c, false));
    t.insert("MODIFY_TextGrid_removePoint", |c| {
        let (k, i) = (c.a.i("tierNumber"), c.a.i("pointNumber"));
        c.modifica_cada::<TextGrid>(|_, o| {
            let me = &mut *cambia::<TextGrid>(o); let nombre = messageName(&*me); let n = me.tiers.as_ref().unwrap().items.len();
            if k > n as i64 { return throw(no_se("point", k, me, n)) }
            let Some(t) = me.tiers.as_mut().unwrap().items[u(k)].as_any_mut().downcast_mut::<TextTier>() else { return throw(format!("You cannot remove a point from tier {k} of {nombre}, because that tier is an interval tier instead of a point tier.")) };
            let m = t.points.at.len();
            if i > m as i64 { return throw(format!("You cannot remove point {i} from tier {k} of {nombre}, because that tier has only {m} points.")) }
            t.points.at.remove(u(i));
            Ok(())
        })
    });
    t.insert("MODIFY_TextGrid_removeTier", |c| {
        let mut k = c.a.i("tierNumber");
        c.modifica_cada::<TextGrid>(|_, o| {
            let me = &mut *cambia::<TextGrid>(o);
            let v = &mut me.tiers.as_mut().unwrap().items;
            if v.len() <= 1 { return throw("Sorry, I refuse to remove the last tier.") }
            k = k.min(v.len() as i64);
            v.remove(u(k));
            Ok(())
        })
    });
    t.insert("MODIFY_TextGrid_insertIntervalTier", |c| mete_tier(c, |me| Ok(Box::new(IntervalTier_create(me.xmin, me.xmax)?)), true));
    t.insert("MODIFY_TextGrid_insertPointTier", |c| mete_tier(c, |me| Ok(Box::new(TextTier_create(me.xmin, me.xmax)?)), true));
    t.insert("MODIFY_TextGrid_duplicateTier", |c| {
        let mut k = c.a.i("tierNumber");
        mete_tier(c, |me| {
            let v = &me.tiers.as_ref().unwrap().items;
            // praat_TextGrid_init.cpp: Melder_clipRight cambia el argumento para el resto de la selección.
            k = k.min(v.len() as i64);
            if k < 1 { return throw("No tier to duplicate.") }
            Ok(v[u(k)].data_copy())
        }, false)
    });
    for n in ["CONVERT_EACH_TO_MULTIPLE__SoundList_extractAllSounds", "CONVERT_EACH_TO_MULTIPLE__SoundSet_extractAllSounds"] { t.insert(n, |c| {
        for (_, o, _) in c.h.seleccion() { let v = (match o.borrow().as_any() { x if x.is::<SoundList>() => &x.downcast_ref::<SoundList>().unwrap().items, x => &x.downcast_ref::<SoundSet>().unwrap().items }).iter().map(|x| x.data_copy()).collect(); suelta(c, v, "dummy")? } Ok(()) }); }
    t.insert("MODIFY_FormantTier_addPoint", |c| {
        let x: Vec<f64> = c.a.s("formantBandwidthPairs").split_whitespace().map_while(|x| x.parse().ok()).take(20).collect();   // sscanf con veinte %lf
        let mut q = FormantPoint_create(c.a.r("time"), 10)?;
        for (i, y) in x.iter().enumerate() { if i % 2 == 0 { q.formant[i / 2] = *y } else { q.bandwidth[i / 2] = *y } }
        if x.len() < 2 { return throw("The number of formant-bandwidth pairs must be at least 1.") }
        q.numberOfFormants = x.len() as i64 / 2;
        c.modifica_cada::<FormantTier>(|_, o| {
            agrega(&mut cambia::<FormantTier>(o).points, copia(&q));
            Ok(())
        })
    });
}
