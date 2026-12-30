// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/ClassificationTable.cpp y dwtools/Confusion.cpp (David Weenink 1993-2023); Strings_to_Distributions (Paul Boersma).
use crate::comun::*;
use crate::dwsys::Index::{cadena, SimpleString_create};
use crate::dwtools::{Categories::*, Correlation::*, TableOfReal_extensions::*};
use crate::stat::*;
use praat_numeros::*;
use praat_objetos::clases::{Categories, ClassificationTable, Confusion, Correlation, Matrix, TableOfReal};

type L = Vec<Option<String>>;
pub fn ClassificationTable_create(numberOfRows: integer, numberOfClasses: integer) -> R<ClassificationTable> {
    let mut me = ClassificationTable::default();
    TableOfReal_init(&mut me, numberOfRows, numberOfClasses).context(|| "ClassificationTable not created.".into())?;
    Ok(me)
}
/// Textos distintos, ordenados, con su cuenta (stat/Distributions_and_Strings.cpp).
pub fn distribucion(v: &[Option<String>]) -> R<TableOfReal> {
    let v: Vec<String> = v.iter().map(|x| x.clone().unwrap_or_default()).collect();
    let mut distintos: Vec<(String, f64)> = vec![];
    for s in v { match distintos.iter_mut().find(|x| x.0 == s) { Some(x) => x.1 += 1.0, None => distintos.push((s, 1.0)) } }
    let mut t = TableOfReal_create(distintos.len() as integer, 1)?;
    for (i, (s, n)) in distintos.into_iter().enumerate() { t.rowLabels[i] = Some(s); t.data.cells[i] = n }
    TableOfReal_sortByLabel(&mut t, 1, 0);
    Ok(t)
}
pub fn ClassificationTable_to_Confusion(me: &ClassificationTable, onlyClassLabels: bool) -> R<Confusion> {
    (|| {
        let estimulos = if onlyClassLabels { me.columnLabels.clone() } else { distribucion(&me.rowLabels)?.rowLabels };
        let mut thee = Confusion_createFromStringses(&estimulos, &me.columnLabels)?;
        Confusion_ClassificationTable_increase(&mut thee, me)?;
        Ok(thee)
    })().context(|| format!("{}: confusions cannot be calculated.", messageName(me)))
}
pub fn Confusion_ClassificationTable_increase(me: &mut Confusion, thee: &ClassificationTable) -> R<()> {
    require(me.numberOfColumns == thee.numberOfColumns, || "The number of columns should be equal.".into())?;
    for i in 1..=thee.numberOfRows {
        let index = TableOfReal_getColumnIndexAtMaximumInRow(thee, i);
        let r = me.columnLabels[index as usize - 1].clone().unwrap_or_default();
        Confusion_increase(me, thee.rowLabels[i as usize - 1].as_deref().unwrap_or(""), &r)?;
    }
    Ok(())
}
pub fn ClassificationTable_to_Strings_maximumProbability(me: &ClassificationTable) -> praat_objetos::clases::Strings {
    let strings: L = (1..=me.data.nrow).map(|i| Some(me.columnLabels[NUMmaxPos(me.data.row(i)) as usize - 1].clone().unwrap_or_default())).collect();
    praat_objetos::clases::Strings { numberOfStrings: me.numberOfRows, strings, ..Default::default() }
}
pub fn ClassificationTable_to_Categories_maximumProbability(me: &ClassificationTable) -> Categories {
    let mut thee = Categories_create();
    for s in ClassificationTable_to_Strings_maximumProbability(me).strings { thee.items.push(SimpleString_create(&s.unwrap_or_default())) }
    thee
}
pub fn ClassificationTable_to_Correlation_columns(me: &ClassificationTable) -> Correlation {
    let mut thee = Correlation_create(me.numberOfColumns);
    thee.rowLabels = me.columnLabels.clone();
    thee.columnLabels = me.columnLabels.clone();
    let c: Vec<VEC> = (1..=me.numberOfColumns).map(|j| crate::comun::columna(&me.data, j)).collect();
    for i in 1..=c.len() {
        thee.data[(i, i)] = 1.0;
        for j in i + 1..=c.len() {
            let n12 = NUMinner(&c[i - 1], &c[j - 1]);
            let n11 = NUMinner(&c[i - 1], &c[i - 1]);
            let n22 = NUMinner(&c[j - 1], &c[j - 1]);
            if n12 > 0.0 && n22 > 0.0 { let x = n12 / (n11 * n22).sqrt(); thee.data[(i, j)] = x; thee.data[(j, i)] = x }
        }
    }
    thee.numberOfObservations = me.numberOfRows as f64;
    thee
}
pub fn Confusion_createFromStringses(me: &[Option<String>], thee: &[Option<String>]) -> R<Confusion> {
    require(!me.is_empty() && !thee.is_empty(), || "Both Strings should not be empty.".into())?;
    let mut him = Confusion_create(me.len() as integer, thee.len() as integer)?;
    let c = |v: &[Option<String>]| v.iter().map(|x| Some(x.clone().unwrap_or_default())).collect();
    him.rowLabels = c(me);
    him.columnLabels = c(thee);
    Ok(him)
}
pub fn Confusion_create(numberOfStimuli: integer, numberOfResponses: integer) -> R<Confusion> {
    let mut me = Confusion::default();
    TableOfReal_init(&mut me, numberOfStimuli, numberOfResponses).context(|| "Confusion not created.".into())?;
    Ok(me)
}
pub fn Confusion_createSimple(labels_string: &str) -> R<Confusion> {
    (|| {
        let labels = splitByWhitespace_STRVEC(labels_string);
        require(!labels.is_empty(), || "There should be at least one label.".into())?;
        for (k, s) in labels.iter().enumerate() { if let Some(i) = labels[..k].iter().position(|x| x == s) { return throw(format!("Label {} and {} should not be equal.", i + 1, k + 1)) } }
        let v: L = labels.into_iter().map(Some).collect();
        Confusion_createFromStringses(&v, &v)
    })().context(|| "Simple Confusion not created.".into())
}
pub fn Categories_to_Confusion(me: &Categories, thee: &Categories) -> R<Confusion> {
    (|| {
        require(me.items.len() == thee.items.len(), || "Both Categories should have the same number of items.".into())?;
        let l = |c: &Categories| -> L { Categories_selectUniqueItems(c).items.iter().map(|x| Some(cadena(&**x).to_string())).collect() };
        let mut him = Confusion_createFromStringses(&l(me), &l(thee))?;
        for (a, b) in me.items.iter().zip(&thee.items) { Confusion_increase(&mut him, cadena(&**a), cadena(&**b))? }
        Ok(him)
    })().context(|| format!("{}: no Confusion created.", messageName(me)))
}
pub fn Confusion_getEntropies(me: &Confusion) -> R<Entropias> { NUMgetEntropies(&me.data) }
fn celda(me: &Confusion, stimulus: &str, response: &str) -> R<(usize, usize)> {
    let i = TableOfReal_rowLabelToIndex(me, stimulus);
    require(i > 0, || "The stimulus name should be valid.".into())?;
    let j = TableOfReal_columnLabelToIndex(me, response);
    require(j > 0, || "The response name should be valid.".into())?;
    Ok((i as usize, j as usize))
}
pub fn Confusion_increase(me: &mut Confusion, stimulus: &str, response: &str) -> R<()> {
    let c = celda(me, stimulus, response).context(|| format!("{}: not increased.", messageName(me)))?;
    me.data[c] += 1.0;
    Ok(())
}
pub fn Confusion_getValue(me: &Confusion, stimulus: &str, response: &str) -> R<f64> { Ok(me.data[celda(me, stimulus, response)?]) }
/// (fracción, número de aciertos)
pub fn Confusion_getFractionCorrect(me: &Confusion) -> R<(f64, integer)> {
    let (mut c, mut ct) = (0.0, 0.0);
    for i in 1..=me.data.nrow {
        for j in 1..=me.data.ncol {
            let (Some(r), Some(k)) = (&me.rowLabels[i - 1], &me.columnLabels[j - 1]) else { return Ok((undefined, -1)) };
            ct += me.data[(i, j)];
            if r == k { c += me.data[(i, j)] }
        }
    }
    Ok((if ct != 0.0 { c / ct } else { undefined }, ifloor(c)?))
}
pub fn Confusion_difference(me: &Confusion, thee: &Confusion) -> R<Matrix> {
    require(me.numberOfColumns == thee.numberOfColumns && me.numberOfRows == thee.numberOfRows, || "The dimensions should be equal.".into()).context(|| "Matrix not created from two Confusions.".into())?;
    let mut him = crate::fon::Matrix_createSimple(me.numberOfRows, me.numberOfColumns);
    for (k, z) in him.z.cells.iter_mut().enumerate() { *z = me.data.cells[k] - thee.data.cells[k] }
    Ok(him)
}
pub fn Confusion_getNumberOfEntries(me: &Confusion) -> R<integer> { ifloor(NUMsum_MAT(&me.data)) }
pub fn Confusion_condense(me: &Confusion, search: &str, replace: &str, maximumNumberOfReplaces: integer, use_regexp: bool) -> R<Confusion> {
    (|| {
        let c = |v: &L| -> R<(L, L)> {
            let t: Vec<String> = v.iter().map(|x| x.clone().unwrap_or_default()).collect();
            let r: L = string32vector_searchAndReplace(&t, search, replace, maximumNumberOfReplaces, use_regexp)?.0.into_iter().map(Some).collect();
            let d = distribucion(&r)?.rowLabels;
            Ok((r, d))
        };
        let (filas, dfilas) = c(&me.rowLabels)?;
        let (cols, dcols) = c(&me.columnLabels)?;
        let mut thee = Confusion_createFromStringses(&dfilas, &dcols)?;
        let busca = |x: &Option<String>, d: &L| d.iter().position(|y| y == x).unwrap() + 1;
        for i in 1..=me.data.nrow { for j in 1..=me.data.ncol { thee.data[(busca(&filas[i - 1], &dfilas), busca(&cols[j - 1], &dcols))] += me.data[(i, j)] } }
        Ok(thee)
    })().context(|| format!("{}: not condensed.", messageName(me)))
}
pub fn TableOfReal_to_Confusion(me: &TableOfReal) -> R<Confusion> {
    require(TableOfReal_isNonNegative(me), || "No cell in the table should be negative.".into()).context(|| format!("{}: not converted to Confusion.", messageName(me)))?;
    Ok(Confusion { base: copia(me), ..Default::default() })
}
pub fn Confusion_group(me: &Confusion, labels: &str, newLabel: &str, newpos: integer) -> R<Confusion> { Confusion_groupStimuli(me, labels, newLabel, newpos).and_then(|s| Confusion_groupResponses(&s, labels, newLabel, newpos)).context(|| format!("{}: not grouped.", messageName(me))) }
/// Posición nueva de cada rótulo y rótulos nuevos.
fn agrupa(rotulos: &L, labels_string: &str, newLabel: &str, newpos: integer, que: &str) -> R<(Vec<usize>, L)> {
    let mut fuera = vec![false; rotulos.len()];
    for token in splitByWhitespace_STRVEC(labels_string) { if let Some(i) = rotulos.iter().position(|x| x.as_deref().unwrap_or("") == token) { fuera[i] = true } }
    let n = fuera.iter().filter(|x| **x).count();
    require(n > 0, || format!("The {que} labels are invalid."))?;
    let nuevos = rotulos.len() - n + 1;
    let newpos = clip(1, newpos, nuevos as integer) as usize;
    let mut l: L = vec![None; nuevos];
    l[newpos - 1] = Some(newLabel.into());
    let mut k = 1;
    let mut pos = vec![];
    for (i, f) in fuera.iter().enumerate() {
        if *f { pos.push(newpos); continue }
        if k == newpos { k += 1 }
        l[k - 1] = rotulos[i].clone();
        pos.push(k);
        k += 1;
    }
    Ok((pos, l))
}
pub fn Confusion_groupStimuli(me: &Confusion, labels: &str, newLabel: &str, newpos: integer) -> R<Confusion> {
    let (pos, l) = agrupa(&me.rowLabels, labels, newLabel, newpos, "stimulus").context(|| format!("{}: stimuli not grouped.", messageName(me)))?;
    let mut thee = Confusion_create(l.len() as integer, me.numberOfColumns)?;
    thee.columnLabels = me.columnLabels.clone();
    thee.rowLabels = l;
    for i in 1..=me.data.nrow { for j in 1..=me.data.ncol { thee.data[(pos[i - 1], j)] += me.data[(i, j)] } }
    Ok(thee)
}
pub fn Confusion_groupResponses(me: &Confusion, labels: &str, newLabel: &str, newpos: integer) -> R<Confusion> {
    let (pos, l) = agrupa(&me.columnLabels, labels, newLabel, newpos, "response").context(|| format!("{}: responses not grouped.", messageName(me)))?;
    let mut thee = Confusion_create(me.numberOfRows, l.len() as integer)?;
    thee.rowLabels = me.rowLabels.clone();
    thee.columnLabels = l;
    for j in 1..=me.data.ncol { for i in 1..=me.data.nrow { thee.data[(i, pos[j - 1])] += me.data[(i, j)] } }
    Ok(thee)
}
pub fn Confusion_to_TableOfReal_marginals(me: &Confusion) -> R<TableOfReal> {
    let (r, c) = (me.data.nrow, me.data.ncol);
    let mut thee = TableOfReal_create(r as integer + 1, c as integer + 1)?;
    let rowSums = rowSums_VEC(&me.data);
    for i in 1..=r { thee.data.row_mut(i)[..c].copy_from_slice(me.data.row(i)); thee.data[(i, c + 1)] = rowSums[i - 1] }
    thee.data.row_mut(r + 1)[..c].copy_from_slice(&columnSums_VEC(&me.data));
    thee.data[(r + 1, c + 1)] = NUMsum(&rowSums);
    thee.rowLabels[..r].clone_from_slice(&me.rowLabels);
    thee.columnLabels[..c].clone_from_slice(&me.columnLabels);
    Ok(thee)
}
