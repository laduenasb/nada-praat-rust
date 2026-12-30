// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Index.cpp, dwsys/Permutation_and_Index.cpp y dwsys/Collection_extensions.cpp (David Weenink 1993-2024).
use crate::comun::*;
use crate::dwsys::Permutation::*;
use praat_objetos::{clases::*, thing::Data};

pub fn cadena(x: &dyn Data) -> &str { x.as_any().downcast_ref::<SimpleString>().and_then(|s| s.string.as_deref()).unwrap_or("") }
pub fn SimpleString_create(s: &str) -> Box<dyn Data> { Box::new(SimpleString { string: Some(s.into()), ..Default::default() }) }
fn clases(me: &Index) -> &[Box<dyn Data>] { me.classes.as_ref().map_or(&[], |c| &c.items) }
pub fn Index_init(me: &mut Index, numberOfItems: integer) -> R<()> {
    require(numberOfItems > 0, || "The index should not be empty.".into())?;
    me.classes = Some(Box::default());
    me.numberOfItems = numberOfItems;
    me.classIndex = vec![0; numberOfItems as usize];
    Ok(())
}
pub fn Index_extractPart<T: Data + Clone>(me: &T, indice: impl Fn(&mut T) -> &mut Index, mut from: integer, mut to: integer) -> R<T> {
    let mut thee = copia(me);
    let i = indice(&mut thee);
    if from == 0 { from = 1 }
    if to == 0 { to = i.numberOfItems }
    require(from <= to && from > 0 && to <= i.numberOfItems, || format!("Range should be in interval [1,{}].", i.numberOfItems)).context(|| format!("{}: part not extracted.", messageName(me)))?;
    i.numberOfItems = to - from + 1;
    i.classIndex = part(&i.classIndex, from, to).to_vec();
    Ok(thee)
}
pub fn StringsIndex_create(numberOfItems: integer) -> R<StringsIndex> {
    let mut me = StringsIndex::default();
    Index_init(&mut me, numberOfItems).context(|| "StringsIndex not created.".into())?;
    Ok(me)
}
pub fn StringsIndex_createFromSTRVEC(strvec: &[String], sorting: kStrings_sorting) -> R<StringsIndex> {
    let mut me = StringsIndex_create(strvec.len() as integer).context(|| "Could not create StringsIndex from STRVEC.".into())?;
    let p = Permutation_createAsSortingIndex(strvec, sorting);
    let (mut clases, mut anterior) = (vec![], None);
    for i in &p.p {
        let s = &strvec[*i as usize - 1];
        if anterior != Some(s) { clases.push(SimpleString_create(s)); anterior = Some(s) }
        me.classIndex[*i as usize - 1] = clases.len() as integer;
    }
    me.classes.as_mut().unwrap().items = clases;
    Ok(me)
}
pub fn Strings_to_StringsIndex(me: &Strings, sorting: kStrings_sorting) -> R<StringsIndex> {
    let v: Vec<String> = me.strings.iter().map(|x| x.clone().unwrap_or_default()).collect();
    StringsIndex_createFromSTRVEC(&v, sorting).context(|| format!("{}: no StringsIndex created.", messageName(me)))
}
pub fn Index_getClassIndexFromItemIndex(me: &Index, i: integer) -> integer { if i >= 1 && i <= me.numberOfItems { me.classIndex[i as usize - 1] } else { 0 } }
pub fn StringsIndex_getClassIndexFromClassLabel(me: &StringsIndex, klasLabel: &str) -> integer { clases(me).iter().position(|x| cadena(&**x) == klasLabel).map_or(0, |i| i as integer + 1) }
pub fn StringsIndex_getClassLabelFromClassIndex(me: &StringsIndex, klasIndex: integer) -> &str { if klasIndex > 0 { clases(me).get(klasIndex as usize - 1).map_or("", |x| cadena(&**x)) } else { "" } }
pub fn StringsIndex_getItemLabelFromItemIndex(me: &StringsIndex, i: integer) -> &str { if i > 0 && i <= me.numberOfItems { StringsIndex_getClassLabelFromClassIndex(me, me.classIndex[i as usize - 1]) } else { "" } }
pub fn StringsIndex_countItems(me: &StringsIndex, iclass: integer) -> integer { me.classIndex.iter().filter(|x| **x == iclass).count() as integer }
pub fn StringsIndex_listAllClasses(me: &StringsIndex) -> Vec<String> { clases(me).iter().map(|x| cadena(&**x).into()).collect() }
/// Strings_extensions.cpp. Las clases salen en orden alfabético, no en el de `classes`; 0: sin clase.
pub fn Stringses_to_StringsIndex(me: &Strings, classes: &Strings) -> R<StringsIndex> {
    let mut him = Strings_to_StringsIndex(classes, kStrings_sorting::ALPHABETICAL).context(|| format!("{}: no StringsIndex created.", messageName(me)))?;
    let c = StringsIndex_listAllClasses(&him);
    him.numberOfItems = me.numberOfStrings;
    him.classIndex = me.strings.iter().map(|s| c.iter().position(|c| c == s.as_deref().unwrap_or("")).map_or(0, |i| i as integer + 1)).collect();
    Ok(him)
}
/// Strings_extensions.cpp
pub fn StringsIndex_to_Strings(me: &StringsIndex) -> Strings {
    Strings { numberOfStrings: me.numberOfItems, strings: (1..=me.numberOfItems).map(|i| Some(StringsIndex_getItemLabelFromItemIndex(me, i).into())).collect(), ..Default::default() }
}

// Permutation_and_Index.cpp
pub fn Index_to_Permutation_permuteRandomly(me: &Index, permuteWithinClasses: bool) -> R<Permutation> {
    let n = clases(me).len();
    let mut thee = Permutation_create(me.numberOfItems, true);
    let classes = Permutation_create(n as integer, false);
    let inv = Permutation_invert(&classes);
    // Praat cuenta los elementos por el número de clase, no por la posición tras barajar las clases (columna 2).
    let mut cuantos = vec![0; n];
    for c in &me.classIndex { cuantos[*c as usize - 1] += 1 }
    let mut inicio = vec![0; n];
    for i in 1..n { inicio[i] = inicio[i - 1] + cuantos[i - 1] }
    let mut puestos = vec![0; n];
    for (i, c) in me.classIndex.iter().enumerate() {
        let k = inv.p[*c as usize - 1] as usize - 1;
        puestos[k] += 1;
        let pos = (inicio[k] + puestos[k]) as usize;
// Praat escribe fuera de la permutación si las clases no tienen el mismo tamaño; aquí se descarta.
        if pos > thee.p.len() { continue }
        thee.p[pos - 1] = i as integer + 1;
    }
    if permuteWithinClasses {
        for i in 0..n {
            let from = inicio[i] + 1;
            let to = from + cuantos[i] - 1;
            if to > from { Permutation_permuteRandomly_inplace(&mut thee, from, to)? }
        }
    }
    Ok(thee)
}

// Collection_extensions.cpp, sobre la lista de elementos.
type Lista = Vec<Box<dyn Data>>;
pub fn Collection_Permutation_permuteItems_inplace(me: &mut Lista, him: &Permutation) -> R<()> {
    require(me.len() as integer == him.numberOfElements, || "The number of elements must be equal.".into())?;
    let mut viejos: Vec<_> = std::mem::take(me).into_iter().map(Some).collect();
    *me = him.p.iter().map(|i| viejos[*i as usize - 1].take().expect("permutación")).collect();
    Ok(())
}
pub fn Collection_permuteItems_inplace(me: &mut Lista) -> R<()> { let p = Permutation_create(me.len() as integer, false); Collection_Permutation_permuteItems_inplace(me, &p) }
pub fn OrderedOfString_append(me: &mut Lista, append: &str) { me.push(SimpleString_create(append)) }
fn iguales(me: &Lista, thee: &Lista, texto: &str) -> R<()> { require(me.len() == thee.len(), || texto.into()) }
pub fn OrderedOfString_joinItems(me: &Lista, thee: &Lista) -> R<Lista> {
    iguales(me, thee, "sizes should be equal.").context(|| "Items not joined.".into())?;
    Ok(me.iter().zip(thee).map(|(a, b)| SimpleString_create(&format!("{}{}", cadena(&**a), cadena(&**b)))).collect())
}
/// Los elementos ordenados y sin repetir.
pub fn StringList_to_StringSet(me: &Lista) -> StringSet {
    let mut v: Vec<&str> = me.iter().map(|x| cadena(&**x)).collect();
    v.sort();
    v.dedup();
    let mut s = StringSet::default();
    s.items = v.into_iter().map(SimpleString_create).collect();
    s
}
pub fn OrderedOfString_getNumberOfDifferences(me: &Lista, thee: &Lista) -> R<integer> {
    iguales(me, thee, "The two lists should have equal sizes.")?;
    Ok(me.iter().zip(thee).filter(|(a, b)| cadena(&***a) != cadena(&***b)).count() as integer)
}
pub fn OrderedOfString_getFractionDifferent(me: &Lista, thee: &Lista) -> R<f64> { let n = OrderedOfString_getNumberOfDifferences(me, thee)?; Ok(if me.is_empty() { 0.0 } else { n as f64 / me.len() as f64 }) }
pub fn OrderedOfString_indexOfItem(me: &Lista, s: &str) -> integer { me.iter().position(|x| cadena(&**x) == s).map_or(0, |i| i as integer + 1) }
pub fn OrderedOfString_initWithSequentialNumbers(me: &mut Lista, n: integer) { me.extend((1..=n).map(|i| SimpleString_create(&i.to_string()))) }
pub fn OrderedOfString_containSameElements(me: &Lista, thee: &Lista) -> bool { praat_objetos::thing::data_equal(&StringList_to_StringSet(me), &StringList_to_StringSet(thee)) }
