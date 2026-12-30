// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/FileInMemory.cpp y parte de dwtools/Table_extensions.cpp (David Weenink), escrito a mano.
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_string, Melder_stringMatchesCriterion, MelderInfo_write, MelderInfo_writeLine, u};
use praat_objetos::{clases::*, enums::*};
fn fim(x: &dyn Data) -> &FileInMemory { x.as_any().downcast_ref().expect("FileInMemory") }
fn texto(x: &dyn Data) -> &str { fim(x).string.as_deref().unwrap_or("") }
/// addItem_move de SortedSetOfString: en orden y sin repetir.
pub fn FileInMemorySet_addItem(me: &mut FileInMemorySet, x: FileInMemory) {
    let q = x.string.clone().unwrap_or_default();
    let i = me.items.partition_point(|y| texto(&**y).chars().lt(q.chars()));
    if i < me.items.len() && texto(&*me.items[i]) == q { return }
    me.items.insert(i, Box::new(x))
}
pub fn FileInMemory_deDatos(d: &[u8], path: &str) -> FileInMemory {
    let mut me = FileInMemory::default();
    me.string = Some(path.into()); me.d_numberOfBytes = d.len() as i64; me.d_data = d.to_vec(); me.d_data.push(0);
    me
}
pub fn FileInMemory_showAsCode(me: &FileInMemory, name: &str, mut numberOfBytesPerLine: i64) {
    if numberOfBytesPerLine < 1 { numberOfBytesPerLine = 20 }
    MelderInfo_write(&format!("\t\tstatic unsigned char {name}_data[{}] = \n\"", me.d_numberOfBytes + 1));
    let n = me.d_numberOfBytes;
    for i in 1..=n {
        let number = me.d_data[u(i)];
        let anterior = if i > 1 { me.d_data[u(i - 1)] } else { 0 };
        let siguiente = if i < n { me.d_data[u(i + 1)] } else { 0 };
        if i % numberOfBytesPerLine == 1 && i > 1 { MelderInfo_write("\"\n\"") }
        let octal = (b'0'..=b'7').contains(&siguiente) && i % numberOfBytesPerLine != 0;
        MelderInfo_write(&match number {
            127.. => format!("\\{}{}{}", number / 64, (number % 64) / 8, number % 8),
            b'"' => "\\\"".into(), b'\\' => "\\\\".into(),
            b'?' => if anterior == b'?' { "\\?" } else { "?" }.into(),
            32.. => (number as char).to_string(),
            14.. => format!("\\{}{}{}", if octal { "0" } else { "" }, number / 8, number % 8),
            7.. => ["\\a", "\\b", "\\t", "\\n", "\\v", "\\f", "\\r"][number as usize - 7].into(),
            _ => format!("\\{}{number}", if octal { "00" } else { "" }),
        });
    }
    MelderInfo_writeLine("\"\n\t\t;");
    MelderInfo_write(&format!("\t\tautoFileInMemory {name} = FileInMemory_createWithData ("));
    MelderInfo_writeLine(&format!("{n}, {name}_data, true, U\"{}\");", me.string.as_deref().unwrap_or("")));
}
pub fn FileInMemorySet_showAsCode(me: &FileInMemorySet, functionName: &str, numberOfBytesPerLine: i64) {
    MelderInfo_writeLine("#include \"FileInMemory.h\"\n");
    MelderInfo_writeLine(&format!("void {functionName} (FileInMemorySet me) {{"));
    MelderInfo_writeLine("\ttry {");
    for (i, x) in me.items.iter().enumerate() {
        let q = format!("fim{}", i + 1);
        FileInMemory_showAsCode(fim(&**x), &q, numberOfBytesPerLine);
        MelderInfo_writeLine(&format!("\t\tmy addItem_move ({q}.move());\n"));
    }
    MelderInfo_writeLine("\t} catch (MelderError) {");
    MelderInfo_writeLine("\t\tMelder_throw (U\"Not everything was added to the FileInMemorySet.\");");
    MelderInfo_writeLine("\t}");
    MelderInfo_writeLine("}\n");
}
pub fn FileInMemorySet_showOneFileAsCode(me: &FileInMemorySet, index: i64, name: &str, numberOfBytesPerLine: i64) {
    if index < 1 || index > me.items.len() as i64 { return }
    MelderInfo_writeLine("#include \"FileInMemory.h\"\n");
    MelderInfo_writeLine("static autoFileInMemory create_new_object () {");
    MelderInfo_writeLine("\ttry {");
    FileInMemory_showAsCode(fim(&*me.items[u(index)]), "me", numberOfBytesPerLine);
    MelderInfo_writeLine("\t\treturn me;");
    MelderInfo_writeLine("\t} catch (MelderError) {");
    MelderInfo_writeLine("\t\tMelder_throw (U\"FileInMemory not created.\");");
    MelderInfo_writeLine("\t}");
    MelderInfo_writeLine("}\n\n");
    MelderInfo_writeLine(&format!("autoFileInMemory {name} = create_new_object ();"));
}
pub fn FileInMemorySet_extractFiles(me: &FileInMemorySet, which: kMelder_string, criterion: &str) -> R<FileInMemorySet> {
    let mut thee = FileInMemorySet::default();
    for x in &me.items { if Melder_stringMatchesCriterion(texto(&**x), which, criterion, true)? { FileInMemorySet_addItem(&mut thee, fim(&**x).clone()) } }
    Ok(thee)
}
/// Como en Praat: tras quitar uno se salta el siguiente.
pub fn FileInMemorySet_removeFiles(me: &mut FileInMemorySet, which: kMelder_string, criterion: &str) -> R<FileInMemorySet> {
    let mut thee = FileInMemorySet::default();
    let mut i = 0;
    while i < me.items.len() {
        if Melder_stringMatchesCriterion(texto(&*me.items[i]), which, criterion, true)? { let x = me.items.remove(i); FileInMemorySet_addItem(&mut thee, fim(&*x).clone()) }
        i += 1;
    }
    Ok(thee)
}
pub fn FileInMemorySet_hasDirectory(me: &FileInMemorySet, name: &str) -> bool { let q = format!("/{name}/"); me.items.iter().any(|x| texto(&**x).contains(&q)) }
pub fn FileInMemorySet_to_Strings_path(me: &FileInMemorySet) -> R<Strings> {
    let mut thee = Strings::default();
    thee.strings = me.items.iter().map(|x| Some(texto(&**x).to_string())).collect(); thee.numberOfStrings = me.items.len() as i64;
    Ok(thee)
}
pub fn FileInMemorySets_merge(l: &[&FileInMemorySet]) -> R<FileInMemorySet> {
    let mut thee = l[0].clone();
    for y in l { for x in &y.items { FileInMemorySet_addItem(&mut thee, fim(&**x).clone()) } }
    Ok(thee)
}
pub fn FilesInMemory_to_FileInMemorySet(l: &[&FileInMemory]) -> R<FileInMemorySet> {
    let mut thee = FileInMemorySet::default();
    for x in l { FileInMemorySet_addItem(&mut thee, (*x).clone()) }
    Ok(thee)
}
pub fn FileInMemorySet_downto_Table(me: &FileInMemorySet, _openFilesOnly: bool) -> R<Table> {
    let mut thee = Table_createWithColumnNames(me.items.len() as i64, &["path".into(), "size".into(), "position".into()])?;
    for (i, x) in me.items.iter().enumerate() {
        let (x, i) = (fim(&**x), i as i64 + 1);
        Table_setStringValue(&mut thee, i, 1, x.string.as_deref().unwrap_or(""))?;
        Table_setNumericValue(&mut thee, i, 2, x.d_numberOfBytes as f64)?; Table_setNumericValue(&mut thee, i, 3, x.d_position as f64)?;
    }
    Ok(thee)
}
