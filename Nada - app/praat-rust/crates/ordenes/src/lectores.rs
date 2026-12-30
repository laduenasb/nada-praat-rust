// SPDX-License-Identifier: GPL-3.0-or-later
//! Lectores de archivos de texto con tablas: Table_readFromTableFile y Table_readFromCharacterSeparatedTextFile (stat/Table.cpp),
//! TableOfReal_readFromHeaderlessSpreadsheetFile (stat/TableOfReal.cpp), Matrix_readFromRawTextFile (fon/Matrix.cpp) y Strings_readFromRawTextFile (sys/Strings.cpp). Paul Boersma.
use crate::{comun::*, contexto::Ctx, fon::*, stat::*, Tabla};
use praat_interprete::Praat;
const BLANCO: [char; 3] = [' ', '\t', '\n'];
/// Columnas de la primera línea y palabras de todo el texto, separadas por espacio, tabulador o salto.
fn palabras(t: &str) -> (i64, Vec<&str>) {
    (t.split('\n').next().unwrap_or("").split([' ', '\t']).filter(|x| !x.is_empty()).count() as i64, t.split(BLANCO).filter(|x| !x.is_empty()).collect())
}
fn hasta_nulo(t: String) -> String { match t.find('\0') { Some(i) => t[..i].into(), None => t } }
pub fn Table_readFromTableFile(p_: &Praat, f: &str) -> R<Table> {
    (|| {
        let t = hasta_nulo(p_.MelderFile_readText(f)?);
        let (nc, v) = palabras(&t);
        if nc < 1 { return throw("No columns.") }
        let n = v.len() as i64;
        if n == 0 || n % nc != 0 { return throw(format!("The number of elements ({n}) is not a multiple of the number of columns ({nc}).")) }
        let nr = n / nc - 1;
        let mut me = Table_createWithoutColumnNames(nr, nc)?;
        for j in 1..=nc { Table_renameColumn_e(&mut me, j, v[u(j)])? }
        for i in 1..=nr { for j in 1..=nc { me.rows.at[u(i)].cells[u(j)].string = Some(v[(i * nc) as usize + u(j)].into()) } }
        Ok(me)
    })().context(|| format!("Table object not read from space-separated text file “{f}”."))
}
pub fn Table_readFromCharacterSeparatedTextFile(p_: &Praat, f: &str, separator: char, interpretQuotes: bool) -> R<Table> {
    (|| {
        let t = hasta_nulo(p_.MelderFile_readText(f)?);
        let t: Vec<char> = t.trim_end_matches('\n').chars().chain(['\0']).collect();
        let (mut nc, mut i) = (1, 0);
        loop { let k = t[i]; i += 1; if k == '\0' { return throw("No rows.") } if k == '\n' { break } if k == separator { nc += 1 } }
        let mut nr = 1; let mut dentro = false;
        loop {
            let Some(&k) = t.get(i) else { return throw("Unmatched double-quote.") };   // Diferencia querida: Praat seguiría leyendo fuera del texto.
            i += 1;
            if interpretQuotes && k == '"' { dentro = !dentro }
            if k == '\0' && (!dentro || i >= t.len()) { break }
            if !dentro && k == '\n' { nr += 1 }
        }
        let mut me = Table_createWithoutColumnNames(nr, nc)?;
        i = 0;
        for j in 1..=nc { let a = i; while t[i] != separator && t[i] != '\n' { i += 1 } let n: String = t[a..i].iter().collect(); i += 1; Table_renameColumn_e(&mut me, j, &n)? }
        for fila in 1..=nr { for j in 1..=nc {
            let mut b = String::new(); let mut dentro = false;
            while t[i] != '\0' && (t[i] != separator && t[i] != '\n' || dentro) { if interpretQuotes && t[i] == '"' { dentro = !dentro } else { b.push(t[i]) } i += 1 }
            if t[i] == '\0' {
                if j != nc { return throw("Last row incomplete.") }
                if dentro { p_.Melder_warning(&if b.contains('\n') { format!("The last cell contains an unmatched double-quote (\") and also multiple lines, so perhaps multiple lines were unintentionally combined into one cell. The problem may be in row {fila}.") }
                    else { format!("The last cell contains an unmatched double-quote (\"), so perhaps multiple cells were unintentionally combined. The problem is in row {fila}.") }) }
            } else if t[i] == '\n' { if j != nc { return throw(format!("Row {fila} incomplete.")) } i += 1 } else { i += 1 }
            me.rows.at[u(fila)].cells[u(j)].string = Some(b);
        } }
        Ok(me)
    })().context(|| format!("Table object not read from character-separated text file “{f}”."))
}
pub fn TableOfReal_readFromHeaderlessSpreadsheetFile(p_: &Praat, f: &str) -> R<TableOfReal> {
    (|| {
        let t = hasta_nulo(p_.MelderFile_readText(f)?);
        let (nc, v) = palabras(&t); let nc = nc - 1;
        if nc < 1 { return throw("No columns.") }
        let n = v.len() as i64;
        if n == 0 || n % (nc + 1) != 0 { return throw(format!("The number of elements ({n}) is not a multiple of the number of columns plus 1 ({}).", nc + 1)) }
        let nr = n / (nc + 1) - 1;
        let mut me = TableOfReal_create(nr, nc)?;
        for j in 1..=nc { TableOfReal_setColumnLabel(&mut me, j, v[j as usize])? }
        for i in 1..=nr {
            let q = (i * (nc + 1)) as usize;
            TableOfReal_setRowLabel(&mut me, i, v[q])?;
            for j in 1..=nc { me.data[p(i, j)] = Melder_atof(v[q + j as usize]) }
        }
        Ok(me)
    })().context(|| format!("TableOfReal: tab-separated file “{f}” not read."))
}
/// fscanf con %lf: salta blancos y toma el número más largo que haya.
fn scanf(b: &[u8], i: &mut usize) -> Option<f64> {
    while b.get(*i).is_some_and(|c| c.is_ascii_whitespace() || *c == 11) { *i += 1 }
    let a = *i; let mut j = a;
    if matches!(b.get(j), Some(b'+' | b'-')) { j += 1 }
    let c = j; let mut cifras = 0;
    let palabra = |q: &str| b[c..].len() >= q.len() && b[c..c + q.len()].eq_ignore_ascii_case(q.as_bytes());
    if palabra("inf") { *i = c + if palabra("infinity") { 8 } else { 3 }; return Some(if b[a] == b'-' { f64::NEG_INFINITY } else { f64::INFINITY }) }
    if palabra("nan") { *i = c + 3; return Some(f64::NAN) }
    while b.get(j).is_some_and(u8::is_ascii_digit) { j += 1; cifras += 1 }
    if b.get(j) == Some(&b'.') { j += 1; while b.get(j).is_some_and(u8::is_ascii_digit) { j += 1; cifras += 1 } }
    if cifras == 0 { return None }
    if matches!(b.get(j), Some(b'e' | b'E')) { let mut k = j + 1; if matches!(b.get(k), Some(b'+' | b'-')) { k += 1 } if b.get(k).is_some_and(u8::is_ascii_digit) { while b.get(k).is_some_and(u8::is_ascii_digit) { k += 1 } j = k } }
    *i = j;
    std::str::from_utf8(&b[a..j]).ok()?.parse().ok()
}
pub fn Matrix_readFromRawTextFile(d: &[u8], f: &str) -> R<Matrix> {
    (|| {
        let linea = d.split(|c| matches!(c, 10..=13)).next().unwrap_or(&[]);
        let nc = linea.split(|c| matches!(c, b' ' | b'\t')).filter(|x| !x.is_empty()).count() as i64;
        if nc == 0 { return throw("File empty") }
        let (mut v, mut i) = (vec![], 0);
        while let Some(x) = scanf(d, &mut i) { v.push(x) }
        let n = v.len() as i64;
        if n == 0 || n % nc != 0 { return throw(format!("The number of elements ({n}) is not a multiple of the number of columns ({nc}).")) }
        let mut me = Matrix_createSimple(n / nc, nc)?;
        me.z.cells.copy_from_slice(&v);
        Ok(me)
    })().context(|| format!("Matrix object not read from raw text file “{f}”."))
}
/// Un lector como los FORM_READ: abre el archivo y pone el objeto en la lista con el nombre del archivo.
fn mete(c: &mut Ctx, lee: impl Fn(&mut Ctx, &str) -> R<Box<dyn Data>>) -> R<()> {
    let f = c.a.s("file").to_string();
    let x = lee(c, &f)?;
    c.h.nuevo(x, Some(&f), &f.rsplit(['\\', '/']).next().unwrap_or(""))?;
    c.devuelve(praat_interprete::interprete::ReturnType::OBJECT_);
    Ok(())
}
pub fn apunta(t: &mut Tabla) {
    use praat_interprete::anfitrion::Anfitrion;
    t.insert("READ_ONE__Table_readFromTableFile", |c| mete(c, |c, f| Ok(Box::new(Table_readFromTableFile(c.p, f)?))));
    t.insert("READ_ONE__Table_readFromTabSeparatedFile", |c| mete(c, |c, f| Ok(Box::new(Table_readFromCharacterSeparatedTextFile(c.p, f, '\t', false)?))));
    t.insert("READ_ONE__Table_readFromCommaSeparatedFile", |c| mete(c, |c, f| Ok(Box::new(Table_readFromCharacterSeparatedTextFile(c.p, f, ',', true)?))));
    t.insert("READ_ONE__Table_readFromSemicolonSeparatedFile", |c| mete(c, |c, f| Ok(Box::new(Table_readFromCharacterSeparatedTextFile(c.p, f, ';', true)?))));
    t.insert("READ_ONE__TableOfReal_readFromHeaderlessSpreadsheetFile", |c| mete(c, |c, f| Ok(Box::new(TableOfReal_readFromHeaderlessSpreadsheetFile(c.p, f)?))));
    t.insert("READ_ONE__FileInMemory_create", |c| mete(c, |c, f| {
        let d = c.h.lee_archivo(f).or_else(|_| throw("File is not readable.")).context(|| format!("FileInMemory not created from file “{f}”."))?;
        Ok(Box::new(crate::dw::FileInMemory_deDatos(&d, f))) }));
    t.insert("READ_ONE__KlattTable_readFromRawTextFile", |c| mete(c, |c, f| {
        let m = (|| Matrix_readFromRawTextFile(&c.h.lee_archivo(f).context(|| format!("Matrix object not read from raw text file “{f}”."))?, f))().context(|| "KlattTable not read from file.".into())?;
        Ok(Box::new(crate::alg::KlattTable_readFromRawTextFile(&m)?)) }));
    t.insert("READ_ONE__Matrix_readAP", |c| mete(c, |c, f| {
        (|| {
            let d = c.h.lee_archivo(f)?;
            Ok(Box::new(crate::audio::Matrix_readAP(&d)?) as Box<dyn Data>)
        })().context(|| format!("Matrix object not read from AP file \u{201c}{f}\u{201d}"))
    }));
    t.insert("READ_ONE__Matrix_readFromRawTextFile", |c| mete(c, |c, f| { let d = c.h.lee_archivo(f).context(|| format!("Matrix object not read from raw text file “{f}”."))?; Ok(Box::new(Matrix_readFromRawTextFile(&d, f)?)) }));
    t.insert("READ_ONE__Strings_readFromRawTextFile", |c| mete(c, |c, f| {
        let mut me = Strings::default();
        me.strings = c.p.readLinesFromFile_STRVEC(f).context(|| format!("Strings not read from raw text file “{f}”."))?.into_iter().map(Some).collect();
        me.numberOfStrings = me.strings.len() as i64; Ok(Box::new(me)) }));
    t.insert("READ_ONE__Sound_readFromRawAlawFile", |c| mete(c, |c, f| {
        let d = c.h.lee_archivo(f)?;
        let mut me = Sound_createSimple(1, d.len() as f64 / 8000.0, 8000.0).context(|| format!("Sound not read from raw A-law file “{f}”."))?;
        for (i, b) in d.iter().enumerate() { me.z.cells[i] = crate::audio::ALAW[*b as usize] as f64 * (1.0 / 32768.0) }
        Ok(Box::new(me)) }));
    // dwtools/Sound_extensions.cpp, Sound_readFromRawFile con 16 bits, con signo y 16000 Hz.
    fn crudo(c: &mut Ctx, f: &str, lee: fn([u8; 2]) -> i16) -> R<Box<dyn Data>> {
        (|| {
            let d = c.h.lee_archivo(f)?;
            let n = d.len() / 2;
            if n < 1 { return throw("No samples left to read.") }
            let mut me = Sound_createSimple(1, n as f64 / 16000.0, 16000.0)?;
            for (x, b) in me.z.cells.iter_mut().zip(d.chunks_exact(2)) { *x = lee([b[0], b[1]]) as f64 / 32768.0 }
            Ok(Box::new(me) as Box<dyn Data>)
        })().context(|| format!("Sound not read from raw audio file “{f}”."))
    }
    // fon/Movie.cpp (Paul Boersma)
    t.insert("READ_ONE__Movie_openFromSoundFile", |c| mete(c, |c, f| (|| {
        let sound = crate::etiquetas::sonido(c, f)?;
        let l = crate::fon::Strings_createAsFileList(&format!("{}*.png", &f[..f.rfind('.').unwrap_or(f.len())]))?;
        let mut me = Movie::default();
        crate::fon::Sampled_init(&mut me, sound.xmin, sound.xmax, l.strings.len() as i64, 0.04, 0.0);
        me.d_sound = Some(Box::new(sound)); me.d_folderName = Some(f[..f.rfind('\\').unwrap_or(0)].into()); me.d_fileNames = Some(Box::new(l));
        Ok(Box::new(me) as Box<dyn Data>)
    })().context(|| format!("Movie object not read from file “{f}”."))));
    t.insert("READ_ONE__Sound_readFromRawFileLE", |c| mete(c, |c, f| crudo(c, f, i16::from_le_bytes)));
    t.insert("READ_ONE__Sound_readFromRawFileBE", |c| mete(c, |c, f| crudo(c, f, i16::from_be_bytes)));
}
