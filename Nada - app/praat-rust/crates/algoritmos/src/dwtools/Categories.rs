// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Categories.cpp y dwtools/Categories_and_Strings.cpp (David Weenink 1993-2023).
use crate::comun::*;
use crate::dwsys::Index::*;
use praat_objetos::clases::{Categories, Strings, TableOfReal};

fn de<'a>(v: impl IntoIterator<Item = &'a str>) -> Categories { let mut t = Categories::default(); t.items = v.into_iter().map(SimpleString_create).collect(); t }
pub fn Categories_create() -> Categories { Categories::default() }
pub fn Categories_createWithSequentialNumbers(n: integer) -> Categories { let mut me = Categories_create(); OrderedOfString_initWithSequentialNumbers(&mut me.items, n); me }
pub fn Categories_selectUniqueItems(me: &Categories) -> Categories { let mut t = Categories_create(); t.items = std::mem::take(&mut StringList_to_StringSet(&me.items).items); t }
pub fn TableOfReal_to_CategoriesRow(me: &TableOfReal) -> Categories { de(me.rowLabels.iter().flatten().map(|x| &x[..])) }
pub fn TableOfReal_to_CategoriesColumn(me: &TableOfReal) -> Categories { de(me.columnLabels.iter().flatten().map(|x| &x[..])) }
pub fn Categories_to_Strings(me: &Categories) -> R<Strings> {
    require(!me.items.is_empty(), || "There should be at least one category present.".into()).context(|| format!("{}: not converted to Strings.", messageName(me)))?;
    Ok(Strings { numberOfStrings: me.items.len() as integer, strings: me.items.iter().map(|x| Some(cadena(&**x).into())).collect(), ..Default::default() })
}
pub fn Strings_to_Categories(me: &Strings) -> R<Categories> {
    require(me.numberOfStrings > 0, || "Empty strings.".into()).context(|| format!("{}: not converted.", messageName(me)))?;
    Ok(de(me.strings.iter().map(|x| x.as_deref().unwrap_or(""))))
}
