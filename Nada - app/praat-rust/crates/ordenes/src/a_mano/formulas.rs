// SPDX-License-Identifier: GPL-3.0-or-later
//! Las órdenes con fórmulas: Matrix_formula (fon/Matrix.cpp), RealTier_formula, Pitch_formula, Formant_formula_*, FormantGrid_formula_*,
//! Table_formula, TableOfReal_formula, Sound_filter_formula y common_Sound_create (Paul Boersma, David Weenink).
use super::*;
use praat_objetos::enums::kKlattGridFormantType;
use crate::clases::Clase;
use praat_interprete::formula::{Resultado, EXPRESSION_TYPE_NUMERIC, EXPRESSION_TYPE_UNKNOWN};
pub fn nombre(o: &Obj) -> String { messageName(&**o.borrow()) }
pub fn matriz(c: &mut Ctx, o: &Obj, f: &str) -> R<()> { let i = c.p.interprete(); c.p.Matrix_formula(o, f, Some(&i), None) }
/// Formula_compile y Formula_run con una celda cada vez.
pub fn celda(c: &mut Ctx, fila: i64, col: i64) -> R<f64> { match c.p.Formula_run(fila, col)? { Resultado::Numero(x) => Ok(x), _ => unreachable!() } }
pub fn compila(c: &mut Ctx, o: Option<&Obj>, f: &str, tipo: i32) -> R<()> { let i = c.p.interprete(); c.p.Formula_compile(Some(&i), o.cloned(), f, tipo, true) }
fn RealTier_formula(c: &mut Ctx, o: &Obj, f: &str) -> R<()> {
    (|| {
        compila(c, Some(o), f, EXPRESSION_TYPE_NUMERIC)?;
        let n = ver::<RealTier>(o).points.at.len();
        for i in 0..n {
            let x = celda(c, 0, i as i64 + 1)?;
            if isundef(x) { return throw("Cannot put an undefined value into the tier.") }
            cambia::<RealTier>(o).points.at[i].value = x;
        }
        Ok(())
    })().context(|| format!("{}: formula not completed.", nombre(o)))
}
pub fn TableOfReal_formula(c: &mut Ctx, o: &Obj, f: &str) -> R<()> {
    (|| {
        compila(c, Some(o), f, EXPRESSION_TYPE_NUMERIC)?;
        let (nr, nc) = { let m = ver::<TableOfReal>(o); (m.numberOfRows, m.numberOfColumns) };
        for i in 1..=nr { for j in 1..=nc { let x = celda(c, i, j)?; cambia::<TableOfReal>(o).data[p(i, j)] = x; } }
        Ok(())
    })().context(|| format!("{}: formula not completed.", nombre(o)))
}
fn Table_formula_columnRange(c: &mut Ctx, o: &Obj, desde: i64, hasta: i64, f: &str) -> R<()> {
    (|| {
        Table_checkSpecifiedColumnNumberWithinRange(&ver::<Table>(o), desde)?;
        Table_checkSpecifiedColumnNumberWithinRange(&ver::<Table>(o), hasta)?;
        compila(c, Some(o), f, EXPRESSION_TYPE_UNKNOWN)?;
        let n = ver::<Table>(o).rows.at.len() as i64;
        for i in 1..=n { for j in desde..=hasta {
            match c.p.Formula_run(i, j)? {
                Resultado::Texto(x) => Table_setStringValue(&mut cambia::<Table>(o), i, j, &x)?,
                Resultado::Numero(x) => Table_setNumericValue(&mut cambia::<Table>(o), i, j, x)?,
                Resultado::Vector(_) => return throw(format!("{}: cannot put vectors into cells.", nombre(o))),
                Resultado::Matriz(_) => return throw(format!("{}: cannot put matrices into cells.", nombre(o))),
                Resultado::Textos(_) => return throw(format!("{}: cannot put string arrays into cells.", nombre(o))),
            }
        } }
        Ok(())
    })().context(|| format!("{}: application of formula not completed.", nombre(o)))
}
/// Pasa números a una Matrix, le aplica la fórmula y los devuelve.
fn por_matriz(c: &mut Ctx, o: &Obj, f: &str, m: Matrix, vuelve: impl Fn(&mut dyn Data, &Matrix)) -> R<()> {
    let mut m = m; con_formula(c, &mut m, f)?; vuelve(&mut **o.borrow_mut(), &m); Ok(())
}
fn Pitch_formula(c: &mut Ctx, o: &Obj, f: &str) -> R<()> {
    (|| {
        let m = { let me = ver::<Pitch>(o); let n = me.maxnCandidates as i64;
            let mut m = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, n as f64, n, 1.0, 1.0)?;
            for i in 1..=me.nx { for (j, x) in me.frames[u(i)].candidates.iter().enumerate() { m.z[p(j as i64 + 1, i)] = x.frequency } } m };
        por_matriz(c, o, f, m, |me, m| { let me = me.as_any_mut().downcast_mut::<Pitch>().unwrap(); for i in 1..=me.nx { for (j, x) in me.frames[u(i)].candidates.iter_mut().enumerate() { x.frequency = m.z[p(j as i64 + 1, i)] } } })
    })().context(|| format!("{}: formula not completed.", nombre(o)))
}
fn Formant_formula(c: &mut Ctx, o: &Obj, f: &str, banda: bool) -> R<()> {
    (|| {
        let m = { let me = ver::<Formant>(o); let n = Formant_getMaxNumFormants(&me);
            if n < 1 { return throw("No formants available.") }
            let mut m = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 0.5, n as f64 + 0.5, n, 1.0, 1.0)?;
            for i in 1..=me.nx { for (j, x) in me.frames[u(i)].formant.iter().enumerate() { m.z[p(j as i64 + 1, i)] = if banda { x.bandwidth } else { x.frequency } } } m };
        por_matriz(c, o, f, m, |me, m| { let me = me.as_any_mut().downcast_mut::<Formant>().unwrap(); for i in 1..=me.nx { for (j, x) in me.frames[u(i)].formant.iter_mut().enumerate() { *(if banda { &mut x.bandwidth } else { &mut x.frequency }) = m.z[p(j as i64 + 1, i)] } } })
    })().context(|| format!("{}: {} formula not executed.", nombre(o), if banda { "bandwidth" } else { "frequency" }))
}
/// FormantGrid_formula_*: `row` es el formante y `col` el punto; la fórmula ve el FormantGrid entero.
fn FormantGrid_formula(c: &mut Ctx, o: &Obj, f: &str, banda: bool) -> R<()> {
    (|| {
        compila(c, Some(o), f, EXPRESSION_TYPE_NUMERIC)?;
        let n: Vec<usize> = { let me = ver::<FormantGrid>(o); (if banda { &me.bandwidths } else { &me.formants }).at.iter().map(|t| t.points.at.len()).collect() };
        for (i, n) in n.iter().enumerate() { for j in 0..*n {
            let x = celda(c, i as i64 + 1, j as i64 + 1)?;
            if isundef(x) { return throw("Cannot put an undefined value into the tier.\nFormula not finished.") }
            let mut me = cambia::<FormantGrid>(o); (if banda { &mut me.bandwidths } else { &mut me.formants }).at[i].points.at[j].value = x;
        } }
        Ok(())
    })().context(|| format!("{}: {} formula not completed.", nombre(o), if banda { "bandwidth" } else { "frequency" }))
}
/// KlattGrid_formula_frequencies y _bandwidths (dwtools/KlattGrid.cpp): el FormantGrid de dentro pasa a ser un objeto suelto mientras tanto.
fn KlattGrid_formula(c: &mut Ctx, o: &Obj, k: kKlattGridFormantType, f: &str, banda: bool) -> R<()> {
    let g = std::mem::take(alg::KlattGrid_getAddressOfFormantGrid_mut(&mut cambia::<KlattGrid>(o), k));
    let og: Obj = std::rc::Rc::new(std::cell::RefCell::new(Box::new(g) as Box<dyn Data>));
    let r = FormantGrid_formula(c, &og, f, banda);
    *alg::KlattGrid_getAddressOfFormantGrid_mut(&mut cambia::<KlattGrid>(o), k) = std::mem::take(&mut *cambia::<FormantGrid>(&og));
    r
}
/// KlattGrid_formula_amplitudes (dwtools/KlattGrid.cpp): ninguna orden la llama en Praat. Cada IntensityTier es un objeto suelto mientras se calcula.
pub fn KlattGrid_formula_amplitudes(c: &mut Ctx, o: &Obj, k: kKlattGridFormantType, f: &str) -> R<()> {
    (|| {
        let n = alg::KlattGrid_getAddressOfAmplitudes(&ver::<KlattGrid>(o), k).map_or(0, |a| a.at.len());
        for i in 0..n {
            let mut pone = |t: &mut IntensityTier| std::mem::swap(&mut alg::KlattGrid_getAddressOfAmplitudes_mut(&mut cambia::<KlattGrid>(o), k).expect("amplitudes").at[i], t);
            let mut t = IntensityTier::default();
            pone(&mut t);
            let ot: Obj = std::rc::Rc::new(std::cell::RefCell::new(Box::new(t) as Box<dyn Data>));
            let r = (|| {
                compila(c, Some(&ot), f, EXPRESSION_TYPE_NUMERIC)?;
                let puntos = ver::<IntensityTier>(&ot).points.at.len();
                for j in 0..puntos {
                    let x = celda(c, i as i64 + 1, j as i64 + 1)?;
                    if isundef(x) { return throw("Cannot put an undefined value into the tier.\nFormula not finished.") }
                    cambia::<IntensityTier>(&ot).points.at[j].value = x;
                }
                Ok(())
            })();
            let mut t = std::mem::take(&mut *cambia::<IntensityTier>(&ot));
            pone(&mut t);
            r?;
        }
        Ok(())
    })().context(|| format!("{}: formula not finished on amplitudes.", nombre(o)))
}
pub fn Matrix_formula_part(c: &mut Ctx, o: &Obj, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, f: &str) -> R<()> {
    (|| {
        let (mut a, mut b, mut k, mut l) = (0, 0, 0, 0);
        { let me = ver::<Matrix>(o);
            Function_unidirectionalAutowindow(&me, &mut xmin, &mut xmax);
            if ymax <= ymin { ymin = me.ymin; ymax = me.ymax }
            Matrix_getWindowSamplesX(&me, xmin, xmax, &mut a, &mut b)?;
            Matrix_getWindowSamplesY(&me, ymin, ymax, &mut k, &mut l)?; }
        compila(c, Some(o), f, EXPRESSION_TYPE_NUMERIC)?;
        for i in k..=l { for j in a..=b { let x = celda(c, i, j)?; cambia::<Matrix>(o).z[p(i, j)] = x; } }
        Ok(())
    })().context(|| format!("{}: formula not completed.", nombre(o)))
}
fn Sound_filter_formula(c: &mut Ctx, me: &Sound, f: &str) -> R<Sound> {
    (|| {
        let mut thee = copia(me);
        for canal in 1..=me.ny {
            let mut espectro = if me.ny == 1 { Sound_to_Spectrum(me, true)? } else { Sound_to_Spectrum(&Sound_extractChannel(me, canal)?, true)? };
            con_formula(c, &mut espectro, f)?;
            let him = Spectrum_to_Sound(&espectro)?;
            thee.z.row_mut(canal as usize).copy_from_slice(&him.z.row(1)[..me.nx as usize]);
        }
        Ok(thee)
    })().context(|| format!("{}: not filtered (with formula).", messageName(me)))
}
pub fn common_Sound_create(c: &mut Ctx, numberOfChannels: i64, startTime: f64, endTime: f64, samplingFrequency: f64, formula: &str) -> R<Sound> {
    let n = ((endTime - startTime) * samplingFrequency).round();
    let dos = |a: &str, b: &str| throw(format!("{a}\n{b}"));
    if endTime <= startTime {
        return dos(if endTime == startTime { "A Sound cannot have a duration of zero." } else { "A Sound cannot have a duration less than zero." },
            if startTime == 0.0 { "Please set the end time to something greater than 0 seconds." } else { "Please lower the start time or raise the end time." });
    }
    if samplingFrequency <= 0.0 { return dos("A Sound cannot have a negative sampling frequency.", "Please set the sampling frequency to something greater than zero, e.g. 44100 Hz.") }
    if numberOfChannels < 1 { return throw("A Sound cannot have zero channels.") }
    if n < 1.0 { return dos("A Sound cannot have zero samples.", if startTime == 0.0 { "Please raise the end time." } else { "Please lower the start time or raise the end time." }) }
    if n > 9007199254740991.0 {
        return dos(&format!("A Sound cannot have {} samples; the maximum is {} samples (or less, depending on your computer's memory).", d(n), ftoa::big_integer(9007199254740991)),
            if startTime == 0.0 { "Please lower the end time or the sampling frequency." } else { "Please raise the start time, lower the end time, or lower the sampling frequency." });
    }
    // Diferencia querida: Praat pide la memoria y, si no la hay, lo dice; aquí se prueba antes, para no abortar.
    if Vec::<f64>::new().try_reserve_exact(n as usize * numberOfChannels as usize).is_err() {
        return dos(&format!("There is not enough memory to create a Sound that contains {} samples.", ftoa::big_integer(n as i64)),
            if startTime == 0.0 { "You could lower the end time or the sampling frequency and try again." } else { "You could raise the start time or lower the end time or the sampling frequency, and try again." });
    }
    let mut sound = Sound_create(numberOfChannels, startTime, endTime, n as i64, 1.0 / samplingFrequency, startTime + 0.5 * (endTime - startTime - (n - 1.0) / samplingFrequency))?;
    con_formula(c, &mut sound, formula)?;
    Ok(sound)
}
type EnCada = fn(&mut Ctx, &Obj, &str) -> R<()>;
pub fn cada<T: Clase>(c: &mut Ctx, f: impl Fn(&mut Ctx, &Obj, &str) -> R<()>) -> R<()> {
    let q = c.a.s("formula").to_string();
    c.modifica_cada::<T>(|c, o| f(c, o, &q))
}
pub fn apunta(t: &mut Tabla) {
    for n in ["MODIFY_Matrix_formula", "MODIFY_VocalTract_formula", "MODIFY_Sound_formula", "MODIFY_Cochleagram_formula", "MODIFY_Excitation_formula", "MODIFY_Harmonicity_formula", "MODIFY_Intensity_formula",
        "MODIFY_Ltas_formula", "MODIFY_Spectrogram_formula", "MODIFY_Spectrum_formula"] { t.insert(n, |c| cada::<Matrix>(c, matriz)); }
    for n in ["MODIFY_AmplitudeTier_formula", "MODIFY_DurationTier_formula", "MODIFY_IntensityTier_formula", "MODIFY_PitchTier_formula", "MODIFY_RealTier_formula"] { t.insert(n, |c| cada::<RealTier>(c, RealTier_formula)); }
    t.insert("MODIFY_Pitch_formula", |c| cada::<Pitch>(c, Pitch_formula));
    t.insert("MODIFY_Formant_formula_bandwidths", |c| cada::<Formant>(c, |c, o, f| Formant_formula(c, o, f, true)));
    t.insert("MODIFY_Formant_formula_frequencies", |c| cada::<Formant>(c, |c, o, f| Formant_formula(c, o, f, false)));
    macro_rules! klatt { ($($n:literal $k:ident $b:literal;)*) => { $( t.insert($n, |c| cada::<KlattGrid>(c, |c, o, f| KlattGrid_formula(c, o, kKlattGridFormantType::$k, f, $b))); )* } }
    klatt! {
        "MODIFY_KlattGrid_formulaOralFormantFrequencies" ORAL false; "MODIFY_KlattGrid_formulaOralFormantBandwidths" ORAL true;
        "MODIFY_KlattGrid_formulaNasalFormantFrequencies" NASAL false; "MODIFY_KlattGrid_formulaNasalFormantBandwidths" NASAL true;
        "MODIFY_KlattGrid_formulaNasalAntiFormantFrequencies" NASAL_ANTI false; "MODIFY_KlattGrid_formulaNasalAntiFormantBandwidths" NASAL_ANTI true;
        "MODIFY_KlattGrid_formulaDeltaFormantFrequencies" DELTA false; "MODIFY_KlattGrid_formulaDeltaFormantBandwidths" DELTA true;
        "MODIFY_KlattGrid_formulaTrachealFormantFrequencies" TRACHEAL false; "MODIFY_KlattGrid_formulaTrachealFormantBandwidths" TRACHEAL true;
        "MODIFY_KlattGrid_formulaTrachealAntiFormantFrequencies" TRACHEAL_ANTI false; "MODIFY_KlattGrid_formulaTrachealAntiFormantBandwidths" TRACHEAL_ANTI true;
        "MODIFY_KlattGrid_formulaFricationFormantFrequencies" FRICATION false; "MODIFY_KlattGrid_formulaFricationFormantBandwidths" FRICATION true;
    }
    t.insert("MODIFY_KlattGrid_formula_frequencies", |c| { let k = kKlattGridFormantType(c.a.i("formantType") as i32); cada::<KlattGrid>(c, |c, o, f| KlattGrid_formula(c, o, k, f, false)) });
    t.insert("MODIFY_KlattGrid_formula_bandwidths", |c| { let k = kKlattGridFormantType(c.a.i("formantType") as i32); cada::<KlattGrid>(c, |c, o, f| KlattGrid_formula(c, o, k, f, true)) });
    t.insert("MODIFY_FormantGrid_formula_bandwidths", |c| cada::<FormantGrid>(c, |c, o, f| FormantGrid_formula(c, o, f, true)));
    t.insert("MODIFY_FormantGrid_formula_frequencies", |c| cada::<FormantGrid>(c, |c, o, f| FormantGrid_formula(c, o, f, false)));
    t.insert("MODIFY_TableOfReal_formula", |c| cada::<TableOfReal>(c, TableOfReal_formula));
    t.insert("MODIFY_EACH_WEAK__Table_formula", |c| { let q = c.a.s("columnName").to_string(); cada::<Table>(c, |c, o, f| { let k = Table_columnNameToNumber_e(&ver::<Table>(o), &q)?; Table_formula_columnRange(c, o, k, k, f) }) });
    t.insert("MODIFY_EACH_WEAK__Table_formula_columnRange", |c| {
        let (a, b) = (c.a.s("fromColumn").to_string(), c.a.s("toColumn").to_string());
        cada::<Table>(c, |c, o, f| { let (i, j) = (Table_columnNameToNumber_e(&ver::<Table>(o), &a)?, Table_columnNameToNumber_e(&ver::<Table>(o), &b)?); Table_formula_columnRange(c, o, i, j, f) })
    });
    t.insert("MODIFY_Sound_formula_part", |c| {
        let (a, b, k, l) = (c.a.r("fromTime"), c.a.r("toTime"), c.a.i("fromChannel"), c.a.i("toChannel"));
        cada::<Sound>(c, |c, o, f| Matrix_formula_part(c, o, a, b, k as f64 - 0.5, l as f64 + 0.5, f))
    });
    t.insert("CONVERT_EACH_TO_ONE__Sound_filter_formula", |c| {
        let q = c.a.s("formula").to_string();
        for (o, n) in c.todos::<Sound>() { let x = Sound_filter_formula(c, &ver::<Sound>(&o), &q)?; c.nuevo(x, &format!("{n}_filt"))?; }
        Ok(())
    });
    for n in ["CREATE_ONE__Sound_create", "CREATE_ONE__Sound_createFromFormula"] { t.insert(n, |c| {
        let q = c.a.s("formula").to_string();
        let canales = if c.f.nombre == "CREATE_ONE__Sound_create" { 1 } else { c.a.i("numberOfChannels") };
        let (a, b, f) = (c.a.r("startTime"), c.a.r("endTime"), c.a.r("samplingFrequency"));
        let x = common_Sound_create(c, canales, a, b, f, &q)?;
        let n = c.a.s("name").to_string(); c.nuevo(x, &n)
    }); }
    t.insert("NEW_TableOfReal_extractRowsWhere", |c| por_condicion(c, true));
    t.insert("NEW_TableOfReal_extractColumnsWhere", |c| por_condicion(c, false));
}
fn por_condicion(c: &mut Ctx, filas: bool) -> R<()> {
    let q = c.a.s("condition").to_string();
    for (o, n) in c.todos::<TableOfReal>() {
        let me = copia(&*ver::<TableOfReal>(&o));
        let mut lista = false;
        let mut f = |i: i64, j: i64| { if !lista { compila(c, Some(&o), &q, EXPRESSION_TYPE_NUMERIC)?; lista = true } celda(c, i, j) };
        let x = if filas { TableOfReal_extractRowsWhere(&me, &mut f)? } else { TableOfReal_extractColumnsWhere(&me, &mut f)? };
        c.nuevo(x, &format!("{n}_{}", if filas { "rows" } else { "cols" }))?;
    }
    Ok(())
}
