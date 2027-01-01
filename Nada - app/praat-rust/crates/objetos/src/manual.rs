// SPDX-License-Identifier: GPL-3.0-or-later
//! Métodos que Praat no genera con los *_def.h, traducidos a mano de los .cpp que se citan.
//! Incluye sys/ManPages.cpp, fon/Label.cpp y dwtools/Categories.cpp.
#![allow(non_snake_case)]
use crate::clases::*;
use crate::enums::*;
use crate::thing::*;
use praat_manual::ManPages::ManPages;
use praat_melder::{abcio::{BinIn, BinOut}, ftoa::{double, integer}, readtext::{is_space, MelderReadText}, tensor::Mat, throw, writefile::TextOut, Context, R};
use praat_numeros::Longchar_nativize;
use std::{borrow::Cow, cell::RefCell, rc::Rc};

// ---------- sys/ManPages.cpp (Paul Boersma) ----------
#[derive(Default)]
pub struct Paginas {
    pub base: Daata,
    pub paginas: Rc<RefCell<ManPages>>,
}

impl std::ops::Deref for Paginas {
    type Target = Daata;
    fn deref(&self) -> &Daata { &self.base }
}
impl std::ops::DerefMut for Paginas {
    fn deref_mut(&mut self) -> &mut Daata { &mut self.base }
}
impl std::fmt::Debug for Paginas {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("ManPages") }
}

#[allow(non_upper_case_globals)]
pub static ManPages_class: ClassInfo = ClassInfo {
    name: "ManPages",
    parent: Some(&Daata_class),
    version: 0,
    create: || Box::new(Paginas::default()),
    collection: None,
};
data_class!(Paginas, ManPages_class);

impl Paginas {
    pub fn v1_copy(&self, thee: &mut Self) { thee.paginas = self.paginas.clone(); }
    pub fn v1_equal(&self, thee: &Self) -> bool { Rc::ptr_eq(&self.paginas, &thee.paginas) }
    pub fn v1_can_write_as_encoding(&self, _: u32) -> bool { true }
    pub fn v1_write_text(&self, _: &mut TextOut) -> R<()> { Ok(()) }
    pub fn v1_read_text(&mut self, text: &mut MelderReadText, _: i32, _: &ClassInfo) -> R<()> {
        let paginas = ManPages::ManPages_createFromText(text, &directory_being_read())?;
        self.paginas = Rc::new(RefCell::new(paginas));
        Ok(())
    }
    pub fn v1_write_binary(&self, _: &mut BinOut) -> R<()> { Ok(()) }
    pub fn v1_read_binary(&mut self, _: &mut BinIn, _: i32, _: &ClassInfo) -> R<()> { Ok(()) }
}

fn quoted(s: &Option<String>) -> String { format!("\"{}\"", s.as_deref().unwrap_or("").replace('"', "\"\"")) }
fn enumerated<T>(t: &mut MelderReadText, value: fn(&str) -> i32, make: fn(i32) -> T) -> R<T> { t.enumerated(value).map(make) }

// ---------- fon/Label.cpp ----------
pub fn Autosegment_copy(me: &Autosegment, thee: &mut Autosegment) {
    me.base.v1_copy(&mut thee.base);
    let name = me.thing().name.clone();
    if name.is_some() { thee.thing_mut().name = name; }
}
pub fn Autosegment_equal(me: &Autosegment, thee: &Autosegment) -> bool { me.base.v1_equal(&thee.base) && me.thing().name == thee.thing().name }

// ---------- dwtools/Categories.cpp ----------
pub fn Categories_write_text(me: &Categories, f: &mut TextOut) -> R<()> {
    f.integer(me.items.len() as i64, &["size"]);
    for (i, x) in me.items.iter().enumerate() {
        f.intro(&["item [", &(i + 1).to_string(), "]:"]);
        x.as_any().downcast_ref::<SimpleString>().unwrap().v1_write_text(f)?;
        f.exdent();
    }
    Ok(())
}
pub fn Categories_read_text(me: &mut Categories, t: &mut MelderReadText, _fv: i32, _ci: &ClassInfo) -> R<()> {
    let size = t.i32()?;
    if size < 0 { return throw("Size cannot be negative."); }
    for _ in 0..size {
        let mut x = SimpleString::default();
        x.v1_read_text(t, 0, &SimpleString_class)?;
        me.items.push(Box::new(x));
    }
    Ok(())
}

// ---------- LPC/FormantModelerList.cpp: métodos vacíos ----------
pub fn FormantModelerList_write_binary(_me: &FormantModelerList, _f: &mut BinOut) -> R<()> { Ok(()) }
pub fn FormantModelerList_read_binary(_me: &mut FormantModelerList, _f: &mut BinIn, _fv: i32, _ci: &ClassInfo) -> R<()> { Ok(()) }
pub fn FormantModelerListDrawingSpecification_write_binary(_me: &FormantModelerListDrawingSpecification, _f: &mut BinOut) -> R<()> { Ok(()) }
pub fn FormantModelerListDrawingSpecification_read_binary(_me: &mut FormantModelerListDrawingSpecification, _f: &mut BinIn, _fv: i32, _ci: &ClassInfo) -> R<()> { Ok(()) }

// ---------- fon/Matrix.cpp ----------
pub fn Matrix_read_text(me: &mut Matrix, t: &mut MelderReadText, fv: i32, ci: &ClassInfo) -> R<()> {
    if fv < 0 {
        me.xmin = t.real()?;
        me.xmax = t.real()?;
        me.ymin = t.real()?;
        me.ymax = t.real()?;
        me.nx = t.i32()?;
        me.ny = t.i32()?;
        me.dx = t.real()?;
        me.dy = t.real()?;
        me.x1 = t.real()?;
        me.y1 = t.real()?;
    } else {
        me.base.v1_read_text(t, fv, ci)?;
    }
    require(me.xmin <= me.xmax, "xmin should be less than or equal to xmax.")?;
    require(me.ymin <= me.ymax, "ymin should be less than or equal to ymax.")?;
    require(me.nx >= 1, "nx should be at least 1.")?;
    require(me.ny >= 1, "ny should be at least 1.")?;
    require(me.dx > 0.0, "dx should be greater than 0.0.")?;
    require(me.dy > 0.0, "dy should be greater than 0.0.")?;
    let mut z = Mat::zero(dim(me.ny), dim(me.nx));
    for i in 0..z.cells.len() {
        z.cells[i] = t.real().context(|| format!("Could not read z [{}] [{}].", i / z.ncol + 1, i % z.ncol + 1))?;
    }
    me.z = z;
    Ok(())
}

// ---------- gram/OTGrammar.cpp ----------
pub fn OTGrammar_write_text(me: &OTGrammar, f: &mut TextOut) -> R<()> {
    f.write(&format!("\n<{}>\n{} ! leak\n{} constraints", me.decisionStrategy.text(), double(me.leak), me.numberOfConstraints));
    for (i, c) in me.constraints.iter().enumerate() {
        f.write(&format!("\nconstraint [{}]: {} {} {} {} ! ", i + 1, quoted(&c.name), double(c.ranking), double(c.disharmony), double(c.plasticity)));
        f.write(&c.name.as_deref().unwrap_or("").replace('\n', " ").replace("\\s{", "").replace('}', ""));
    }
    f.write(&format!("\n\n{} fixed rankings", me.numberOfFixedRankings));
    for r in &me.fixedRankings { f.write(&format!("\n   {} {}", r.higher, r.lower)); }
    f.write(&format!("\n\n{} tableaus", me.numberOfTableaus));
    for (i, tableau) in me.tableaus.iter().enumerate() {
        f.write(&format!("\ninput [{}]: {} {}", i + 1, quoted(&tableau.input), tableau.numberOfCandidates));
        for (j, c) in tableau.candidates.iter().enumerate() {
            f.write(&format!("\n   candidate [{}]: {}", j + 1, quoted(&c.output)));
            for m in &c.marks { f.write(&format!(" {m}")); }
        }
    }
    Ok(())
}
pub fn OTGrammar_read_text(me: &mut OTGrammar, t: &mut MelderReadText, fv: i32, ci: &ClassInfo) -> R<()> {
    me.base.v1_read_text(t, fv, ci)?;
    let trying = |what: String| move || format!("Trying to read {what}.");
    if fv >= 1 { me.decisionStrategy = enumerated(t, |s| kOTGrammar_decisionStrategy::value(s).0, kOTGrammar_decisionStrategy).context(trying("decision strategy".into()))?; }
    if fv >= 2 { me.leak = t.real().context(trying("leak".into()))?; }
    me.numberOfConstraints = t.i32().context(trying("number of constraints".into()))?;
    if me.numberOfConstraints < 1 { return throw("No constraints."); }
    for i in 1..=me.numberOfConstraints {
        let mut c = OTGrammarConstraint::default();
        c.name = t.string().context(trying(format!("name of constraint {i}")))?;
        c.ranking = t.real().context(trying(format!("ranking of constraint {i}")))?;
        c.disharmony = t.real().context(trying(format!("disharmony of constraint {i}")))?;
        c.plasticity = if fv < 2 { 1.0 } else { t.real().context(trying(format!("plasticity of constraint {i}")))? };
        me.constraints.push(c);
    }
    me.numberOfFixedRankings = t.i32().context(trying("number of fixed rankings".into()))?;
    for i in 1..=me.numberOfFixedRankings {
        let mut r = OTGrammarFixedRanking::default();
        r.higher = t.i32().context(trying(format!("the higher of constraint pair {i}")))?;
        r.lower = t.i32().context(trying(format!("the lower of constraint pair {i}")))?;
        me.fixedRankings.push(r);
    }
    me.numberOfTableaus = t.i32().context(trying("number of tableaus".into()))?;
    if me.numberOfTableaus < 1 { return throw("No tableaus."); }
    let show = |s: &Option<String>| s.clone().unwrap_or_default();
    for i in 1..=me.numberOfTableaus {
        let mut tableau = OTGrammarTableau::default();
        tableau.input = t.string().context(trying(format!("input of tableau {i}")))?;
        tableau.numberOfCandidates = t.i32().context(trying(format!("number of candidates of tableau {i}")))?;
        let input = show(&tableau.input);
        if tableau.numberOfCandidates <= 0 {
            let end = match me.tableaus.last() { None => ".".into(), Some(p) => format!(", or perhaps wrong number of candidates for input «{}».", show(&p.input)) };
            return throw(format!("No candidates in tableau {i} (input: {input}) in line {}{end}", t.line_number()));
        }
        for j in 1..=tableau.numberOfCandidates {
            let mut c = OTGrammarCandidate::default();
            let r = t.string();
            c.output = r.context(|| format!("Trying to read candidate {j} of tableau {i} (input: {input}) in line {}.", t.line_number()))?;
            c.numberOfConstraints = me.numberOfConstraints;   // redundante, pero hace falta al escribir en binario
            for k in 1..=me.numberOfConstraints {
                let r = t.i16();
                c.marks.push(r.context(|| format!("Trying to read number of violations of constraint {k} ({}) of candidate {j} ({}) of tableau {i} (input: {input}) in line {}.",
                    show(&me.constraints[k as usize - 1].name), show(&c.output), t.line_number()))?);
            }
            tableau.candidates.push(c);
        }
        me.tableaus.push(tableau);
    }
    if me.index.is_empty() { me.index = (1..=me.numberOfConstraints).collect(); OTGrammar_sort(me)?; }
    Ok(())
}
/// std::sort no es estable, pero el orden solo depende de disarmonía y nombre; con ambos iguales las restricciones son intercambiables.
macro_rules! sort_constraints {
    ($me:ident) => {{
        let mut index = std::mem::take(&mut $me.index);
        let c = &mut $me.constraints;
        // Praat leería fuera de la memoria con un índice dañado; aquí es un error.
        if index.iter().any(|i| *i < 1 || *i > c.len() as i64) { return throw("Constraint index out of range."); }
        index.sort_by(|i, j| {
            let (a, b) = (&c[*i as usize - 1], &c[*j as usize - 1]);
            b.disharmony.partial_cmp(&a.disharmony).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.name.cmp(&b.name))
        });
        for k in 0..index.len() {
            let tied = |j: usize| c[index[j] as usize - 1].disharmony == c[index[k] as usize - 1].disharmony;
            let (left, right) = (k > 0 && tied(k - 1), k + 1 < index.len() && tied(k + 1));
            let x = &mut c[index[k] as usize - 1];
            x.tiedToTheLeft = left;
            x.tiedToTheRight = right;
        }
        $me.index = index;
        Ok(())
    }};
}
pub fn OTGrammar_sort(me: &mut OTGrammar) -> R<()> { sort_constraints!(me) }

// ---------- gram/OTMulti.cpp ----------
pub fn OTMulti_sort(me: &mut OTMulti) -> R<()> { sort_constraints!(me) }
pub fn OTMulti_write_text(me: &OTMulti, f: &mut TextOut) -> R<()> {
    f.write(&format!("\n<{}>\n{} ! leak\n{} constraints", me.decisionStrategy.text(), double(me.leak), me.numberOfConstraints));
    for c in &me.constraints { f.write(&format!("\n\t{} {} {} {}", quoted(&c.name), double(c.ranking), double(c.disharmony), double(c.plasticity))); }
    f.write(&format!("\n\n{} candidates", me.numberOfCandidates));
    for c in &me.candidates {
        f.write(&format!("\n\t{}  ", quoted(&c.string)));
        for m in &c.marks { f.write(&format!(" {m}")); }
    }
    Ok(())
}
pub fn OTMulti_read_text(me: &mut OTMulti, t: &mut MelderReadText, fv: i32, ci: &ClassInfo) -> R<()> {
    me.base.v1_read_text(t, fv, ci)?;
    if fv >= 1 { me.decisionStrategy = enumerated(t, |s| kOTGrammar_decisionStrategy::value(s).0, kOTGrammar_decisionStrategy).context(|| "Decision strategy not read.".into())?; }
    if fv >= 2 { me.leak = t.real().context(|| "Trying to read leak.".into())?; }
    me.numberOfConstraints = t.i32()?;
    if me.numberOfConstraints < 1 { return throw("No constraints."); }
    for i in 1..=me.numberOfConstraints {
        let mut c = OTConstraint { name: t.string()?, ranking: t.real()?, disharmony: t.real()?, ..Default::default() };
        c.plasticity = if fv < 2 { 1.0 } else { t.real().context(|| format!("Plasticity of constraint {i} not read."))? };
        me.constraints.push(c);
    }
    me.numberOfCandidates = t.i32()?;
    if me.numberOfCandidates < 1 { return throw("No candidates."); }
    for _ in 0..me.numberOfCandidates {
        let mut c = OTCandidate { string: t.string()?, numberOfConstraints: me.numberOfConstraints, ..Default::default() };
        for _ in 0..me.numberOfConstraints { c.marks.push(t.i16()?); }
        me.candidates.push(c);
    }
    if me.index.is_empty() { me.index = (1..=me.numberOfConstraints).collect(); OTMulti_sort(me)?; }
    Ok(())
}

// ---------- fon/ParamCurve.cpp ----------
fn param_curve_domain(me: &mut ParamCurve, x: Sound, y: Sound) {
    me.xmin = if x.xmin > y.xmin { x.xmin } else { y.xmin };
    me.xmax = if x.xmax < y.xmax { x.xmax } else { y.xmax };
    me.x = Some(Box::new(x));
    me.y = Some(Box::new(y));
}
pub fn ParamCurve_write_text(me: &ParamCurve, f: &mut TextOut) -> R<()> {
    for s in [&me.x, &me.y].into_iter().flatten() { s.v1_write_text(f)?; }
    Ok(())
}
pub fn ParamCurve_read_text(me: &mut ParamCurve, t: &mut MelderReadText, fv: i32, _ci: &ClassInfo) -> R<()> {
    let (mut x, mut y) = (Sound::default(), Sound::default());
    read_text(&mut x, t, fv)?;
    read_text(&mut y, t, fv)?;
    param_curve_domain(me, x, y);
    Ok(())
}
pub fn ParamCurve_write_binary(me: &ParamCurve, f: &mut BinOut) -> R<()> {
    for s in [&me.x, &me.y].into_iter().flatten() { s.v1_write_binary(f)?; }
    Ok(())
}
pub fn ParamCurve_read_binary(me: &mut ParamCurve, f: &mut BinIn, _fv: i32, _ci: &ClassInfo) -> R<()> {
    let (mut x, mut y) = (Sound::default(), Sound::default());
    read_binary(&mut x, f, 2)?;
    read_binary(&mut y, f, 2)?;
    param_curve_domain(me, x, y);
    Ok(())
}

// ---------- dwsys/Permutation.cpp ----------
pub fn Permutation_read_text(me: &mut Permutation, t: &mut MelderReadText, _fv: i32, _ci: &ClassInfo) -> R<()> {
    me.numberOfElements = t.i32()?;
    let n = me.numberOfElements;
    require(n > 0, "Number of elements should be greater than zero.")?;
    for i in 1..=n { me.p.push(t.i32().context(|| format!("Could not read p [{i}]."))?); }
    let (min, max) = (*me.p.iter().min().unwrap(), *me.p.iter().max().unwrap());
    if min != 1 { return throw(format!("Your minimum number should be 1 (it is {min}).")); }
    if max != n { return throw(format!("Your maximum number ({max}) should not be larger than the number of elements you supplied ({n}).")); }
    let mut count = vec![0; n as usize];
    for x in &me.p { count[*x as usize - 1] += 1; }
    match count.iter().position(|c| *c != 1) {
        Some(i) => throw(format!("All numbers from 1 to {n} should occur exactly once, e.g. the value {} occurs {} times.", i + 1, count[i])),
        None => Ok(()),
    }
}

// ---------- fon/Polygon.cpp ----------
pub fn Polygon_write_text(me: &Polygon, f: &mut TextOut) -> R<()> {
    f.integer(me.numberOfPoints, &["numberOfPoints"]);
    for i in 0..dim(me.numberOfPoints) {
        let n = (i + 1).to_string();
        f.r64(me.x[i], &["x [", &n, "]"]);
        f.r64(me.y[i], &["y [", &n, "]"]);
    }
    Ok(())
}
pub fn Polygon_read_text(me: &mut Polygon, t: &mut MelderReadText, _fv: i32, _ci: &ClassInfo) -> R<()> {
    me.numberOfPoints = t.i32()?;
    if me.numberOfPoints < 1 { return throw(format!("Cannot read a Polygon with only {} points.", me.numberOfPoints)); }
    for _ in 0..me.numberOfPoints {
        me.x.push(t.real()?);
        me.y.push(t.real()?);
    }
    Ok(())
}

// ---------- stat/TableOfReal.cpp ----------
pub fn TableOfReal_write_text(me: &TableOfReal, f: &mut TextOut) -> R<()> {
    f.integer(me.numberOfColumns, &["numberOfColumns"]);
    f.write("\ncolumnLabels []: ");
    if me.numberOfColumns < 1 { f.write("(empty)"); }
    f.write("\n");
    for s in &me.columnLabels { f.write(&quoted(s)); f.write("\t"); }
    f.integer(me.numberOfRows, &["numberOfRows"]);
    for i in 1..=dim(me.numberOfRows) {
        f.write(&format!("\nrow [{i}]: {}", quoted(&me.rowLabels[i - 1])));
        for x in me.data.row(i) { f.write(&format!("\t{}", double(*x))); }
    }
    Ok(())
}
pub fn TableOfReal_read_text(me: &mut TableOfReal, t: &mut MelderReadText, _fv: i32, _ci: &ClassInfo) -> R<()> {
    me.numberOfColumns = t.i32()?;
    for _ in 0..me.numberOfColumns { me.columnLabels.push(t.string()?); }
    me.numberOfRows = t.i32()?;
    let (nrow, ncol) = (dim(me.numberOfRows), dim(me.numberOfColumns));
    me.rowLabels = vec![None; nrow];
    if nrow >= 1 && ncol >= 1 {
        me.data = Mat::zero(nrow, ncol);
        for i in 1..=nrow {
            me.rowLabels[i - 1] = t.string()?;
            for x in me.data.row_mut(i) { *x = t.real()?; }
        }
    }
    Ok(())
}

// ---------- fon/Transition.cpp ----------
pub fn Transition_write_text(me: &Transition, f: &mut TextOut) -> R<()> {
    f.integer(me.numberOfStates, &["numberOfStates"]);
    f.write("\nstateLabels []: ");
    if me.numberOfStates < 1 { f.write("(empty)"); }
    f.write("\n");
    for s in &me.stateLabels { f.write(&format!("\"{}\"\t", s.as_deref().unwrap_or(""))); }   // aquí Praat no duplica las comillas
    for i in 1..=dim(me.numberOfStates) {
        f.write(&format!("\nstate [{}]:", integer(i as i64)));
        for x in me.data.row(i) { f.write(&format!("\t{}", double(*x))); }
    }
    Ok(())
}

// ---------- fon/WordList.cpp y fon/SpellingChecker ----------
pub fn WordList_read_binary(me: &mut WordList, f: &mut BinIn, fv: i32, _ci: &ClassInfo) -> R<()> {
    if fv > 0 {
        me.string = f.w32()?;
        me.length = me.string.as_deref().unwrap_or("").chars().count() as i64;
        return Ok(());
    }
    me.length = f.i32()?;
    if me.length < 0 { return throw(format!("Wrong length {}.", me.length)); }
    let length = me.length as usize;
    let mut s: Vec<u8> = Vec::new();
    if length > 0 {
        // Cada byte ≥ 128 termina una palabra y dice cuántas letras comparte la siguiente con ella.
        let mut next = |f: &mut BinIn, s: &mut Vec<u8>, kar: &mut usize| -> R<()> {
            while s.len() + 1 < length {
                let Some(b) = f.data.get(f.position) else { return throw("Early end of file.") };
                f.position += 1;
                *kar = *b as usize;
                if *b >= 128 { break; }
                s.push(*b);
            }
            s.push(b'\n');
            Ok(())
        };
        let (mut kar, mut current) = (0, 0);
        next(f, &mut s, &mut kar)?;
        while {
            let Some(same) = kar.checked_sub(128) else { return throw("Early end of file.") };
            if same > s.len() - current { return throw("Early end of file."); }
            let previous = current;
            current = s.len();
            s.extend_from_within(previous..previous + same);
            next(f, &mut s, &mut kar)?;
            s.len() < length
        } {}
    }
    if s.len() != length { return throw(format!("Length in header ({length}) does not match length of string ({}).", s.len())); }
    me.string = Some(String::from_utf8(s).unwrap());
    Ok(())
}
/// WordList_to_Strings, Strings_nativize (versiones antiguas) y Strings_to_WordList.
pub fn SpellingChecker_after_reading(me: &mut SpellingChecker, nativize: bool) -> R<()> {
    let Some(list) = &mut me.wordList else { return throw("SpellingChecker without word list.") };
    let text = list.string.take().unwrap_or_default();
    let mut words: Vec<_> = text.split_inclusive('\n')
        .filter_map(|word| word.strip_suffix('\n'))
        .map(|word| {
            if nativize {
                Cow::Owned(Longchar_nativize(word, false))
            } else {
                Cow::Borrowed(word)
            }
        })
        .collect();
    for (i, w) in words.iter().enumerate() {
        if w.contains(is_space) { return throw(format!("String {} contains a space and can therefore not be included in a WordList.", i + 1)); }
    }
    words.sort();
    words.dedup();
    let all: String = words.iter().flat_map(|w| [w.as_ref(), "\n"]).collect();
    list.length = all.chars().count() as i64;
    list.string = Some(all);
    Ok(())
}

// ---------- fon/TextGrid.cpp ----------
pub fn TextGrid_repair(me: &mut TextGrid) {
    let Some(tiers) = &mut me.tiers else { return };
    for tier in tiers.items.iter_mut().filter_map(|x| x.as_any_mut().downcast_mut::<IntervalTier>()) {
        let mut add = |tier: &mut IntervalTier, xmin: f64, xmax: f64| {
            let mut x = TextInterval::default();
            (x.xmin, x.xmax, x.text) = (xmin, xmax, Some(String::new()));
            tier.intervals.add_to_sorted_set(x, |x| x.xmin);
        };
        if tier.intervals.at.is_empty() {
            let (xmin, xmax) = (tier.xmin, tier.xmax);
            add(tier, xmin, xmax);
        } else {
            let mut i = 0;
            while i + 1 < tier.intervals.at.len() {
                let (end, start) = (tier.intervals.at[i].xmax, tier.intervals.at[i + 1].xmin);
                if end < start { add(tier, end, start); }
                i += 1;
            }
        }
    }
}

// ---------- fragmentos de oo_READING ----------
pub fn Eigen2_version0(me: &mut Eigen2, mut real: impl FnMut() -> R<f64>) -> R<()> {
    let (n, d) = (dim(me.numberOfEigenvalues), dim(me.dimension));
    me.eigenvalues = (0..n).map(|_| Ok((real()?, 0.0))).collect::<R<_>>()?;
    me.eigenvectors = Mat::zero(n, d);
    for x in &mut me.eigenvectors.cells { x.0 = real()?; }
    me.onlyReals = true;
    Ok(())
}
pub fn HMM_version0(me: &mut HMM) {
    let n = dim(me.numberOfStates);
    if me.transitionProbs.nrow < n + 1 { return; }
    me.initialStateProbs = me.transitionProbs.row(1)[..n].to_vec();
    let band = Mat { nrow: n, ncol: n + 1, cells: me.transitionProbs.cells[n + 1..].to_vec() };
    me.transitionProbs = band;
}
pub fn FFNet_bookkeeping(me: &mut FFNet) -> R<()> {
    let units: Vec<usize> = me.numberOfUnitsInLayer.iter().map(|n| dim(*n)).collect();
    let mut previous = dim(me.numberOfInputs);
    let (mut nodes, mut weights) = (previous, 0);
    for n in &units {
        nodes += n + 1;
        weights += n * (previous + 1);
        previous = *n;
    }
    require(me.numberOfWeights == 0 || me.numberOfWeights == weights as i64, "Number of weights is incorrect.")?;
    let Some(outputs) = units.last() else { return throw("No layers.") };
    me.numberOfNodes = nodes as i64;
    me.numberOfWeights = weights as i64;
    if me.w.is_empty() { me.w = vec![0.0; weights]; }
    for v in [&mut me.activity, &mut me.error, &mut me.deriv] { *v = vec![0.0; nodes]; }
    for v in [&mut me.isbias, &mut me.nodeFirst, &mut me.nodeLast, &mut me.wFirst, &mut me.wLast] { *v = vec![0; nodes]; }
    me.dwi = vec![0.0; weights];
    me.dw = vec![0.0; weights];
    me.numberOfOutputs = *outputs as i64;
    let mut previous = dim(me.numberOfInputs);
    me.isbias[previous] = 1;
    me.activity[previous] = 1.0;
    let mut n = previous + 1;   // desde 0
    let (mut first_node, mut last_weight) = (1i64, 0i64);
    for (j, count) in units.iter().enumerate() {
        for i in 0..*count {
            me.nodeFirst[n] = first_node;
            me.nodeLast[n] = first_node + previous as i64;
            me.wFirst[n] = last_weight + (i * (previous + 1)) as i64 + 1;
            me.wLast[n] = me.wFirst[n] + previous as i64;
            n += 1;
        }
        if j + 1 < units.len() { me.isbias[n] = 1; me.activity[n] = 1.0; }
        last_weight = me.wLast[n - 1];
        first_node += previous as i64 + 1;
        previous = *count;
        n += 1;
    }
    // FFNet_selectAllWeights; las funciones de no linealidad y coste se eligen por su tipo al usarlas.
    me.wSelected = vec![1; weights];
    me.dimension = me.numberOfWeights;
    Ok(())
}
/// DTW_Path_Query_init y DTW_Path_recode (dwtools/DTW.cpp).
pub fn DTW_after_reading(me: &mut DTW) -> R<()> {
    if me.path.is_empty() { return throw("DTW without path."); }
    let (x1, y1, dx, dy) = (me.x1, me.y1, me.dx, me.dy);
    let (sx, sy) = (me.path[0].x, me.path[0].y);
    let mut p = vec![(me.xmin, me.ymin), (x1 + ((sx - 1) as f64 - 0.5) * dx, y1 + ((sy - 1) as f64 - 0.5) * dy)];
    let (mut nsc_x, mut nsc_y, mut nd) = (sx, sy, 0);   // Praat reutiliza aquí la primera celda como contador inicial
    let (mut ixp, mut iyp) = (sx - 1, sy - 1);
    let (mut x_direction, mut y_direction) = (false, false);
    let mut nxy = 2;
    let mut set = |p: &mut Vec<(f64, f64)>, index: usize, v: (f64, f64)| { if p.len() < index { p.resize(index, (0.0, 0.0)); } p[index - 1] = v; };
    for c in &me.path {
        let (ix, iy) = (c.x, c.y);
        let right = x1 + ((ix - 1) as f64 + 0.5) * dx;
        let top = y1 + ((iy - 1) as f64 + 0.5) * dy;
        if iy == iyp {
            x_direction = true;
            if y_direction { nsc_x = 1; y_direction = false; }
            nsc_x += 1;
            if nsc_y > 1 || nd > 1 {
                let f = (nsc_y as f64 - 1.0) / (nsc_x * nsc_y - 1) as f64;
                let n = nsc_x as f64;
                let v = (right - n * dx + n * dx * f, top - dy + dy * f);
                let index = if nsc_x == 2 { nxy += 1; nxy - 1 } else { nxy - 1 };
                set(&mut p, index, v);
            }
            nd = 0;
        } else if ix == ixp {
            y_direction = true;
            if x_direction { nsc_y = 1; x_direction = false; }
            nsc_y += 1;
            if nsc_x > 1 || nd > 1 {
                let f = (nsc_x as f64 - 1.0) / (nsc_x * nsc_y - 1) as f64;
                let n = nsc_y as f64;
                let v = (right - dx + dx * f, top - n * dy + n * dy * f);
                let index = if nsc_y == 2 { nxy += 1; nxy - 1 } else { nxy - 1 };
                set(&mut p, index, v);
            }
            nd = 0;
        } else if ix == ixp + 1 && iy == iyp + 1 {
            nd += 1;
            if nd == 1 { nxy += 1; }
            nsc_x = 1;
            nsc_y = 1;
        } else {
            return throw("The path goes back in time.\nDTW: not recoded.");
        }
        set(&mut p, nxy, (right, top));
        (ixp, iyp) = (ix, iy);
    }
    if me.xmax > p[nxy - 1].0 || me.ymax > p[nxy - 1].1 { nxy += 1; let end = (me.xmax, me.ymax); set(&mut p, nxy, end); }
    let tier = |xmin: f64, xmax: f64, points: Vec<(f64, f64)>| {
        let mut t = RealTier::default();
        (t.xmin, t.xmax) = (xmin, xmax);
        for (x, y) in points {
            let mut q = RealPoint::default();
            (q.number, q.value) = (x, y);
            t.points.add_to_sorted_set(q, |q| q.number);
        }
        Some(Box::new(t))
    };
    let (xr, yr) = ((me.xmin, me.xmax), (me.ymin, me.ymax));
    (me.pathQuery.nx, me.pathQuery.ny, me.pathQuery.nxy) = (me.nx, me.ny, nxy as i64);
    me.pathQuery.yfromx = tier(xr.0, xr.1, p[..nxy].to_vec());
    me.pathQuery.xfromy = tier(yr.0, yr.1, p[..nxy].iter().map(|q| (q.1, q.0)).collect());
    Ok(())
}

// ---------- dwtools/KlattGrid.cpp ----------
macro_rules! set_names { ($me:ident, $($f:ident)*) => { $(if let Some(x) = &mut $me.$f { x.thing_mut().name = Some(stringify!($f).into()); })* } }
pub fn PhonationGrid_setNames(me: &mut PhonationGrid) {
    set_names!(me, pitch voicingAmplitude openPhase collisionPhase power1 power2 flutter doublePulsing spectralTilt aspirationAmplitude breathinessAmplitude);
}
pub fn VocalTractGrid_setNames(me: &mut VocalTractGrid) { set_names!(me, oral_formants nasal_formants nasal_antiformants); }
pub fn CouplingGrid_after_reading(me: &mut CouplingGrid) {
    let mut glottis = PhonationTier::default();
    (glottis.xmin, glottis.xmax) = (me.xmin, me.xmax);
    me.glottis = Some(Box::new(glottis));
    set_names!(me, tracheal_formants tracheal_antiformants delta_formants glottis);
}
pub fn FricationGrid_setNames(me: &mut FricationGrid) { set_names!(me, fricationAmplitude frication_formants bypass); }
pub fn KlattGrid_setNames(me: &mut KlattGrid) { set_names!(me, phonation vocalTract coupling frication gain); }
