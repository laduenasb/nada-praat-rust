// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Corpus.cpp (Paul Boersma) y dwtools/TIMITCorpus.cpp (David Weenink), con sus órdenes de fon/praat_TextGrid_init.cpp.
use crate::{comun::*, contexto::{ver, Ctx}, etiquetas::*, fon::*, stat::*};
use praat_interprete::anfitrion::Anfitrion;
use praat_melder::{throw, Context, R};
use praat_numeros::{lowerCase_STR, splitByWhitespace_STRVEC};
use praat_objetos::{clases::*, thing::Data};

const CODIGOS: [&str; 25] = ["regN1a", "regN1b", "regN1c", "regN2a", "regN2b", "regN2c", "regN2d", "regN2e", "regN2f", "regN3a", "regN3b", "regN3c", "regN3d",
    "regN3e", "regN4a", "regN4b", "regNx", "regV1", "regV2", "regV3", "regV4", "regVx", "regW", "regZ", "regX"];
const ABREVIADAS: [&str; 25] = ["SH", "NH", "WU", "Ze", "EU", "Ge", "Ve", "WF", "Po", "Ac", "Ov", "Dr", "Gr", "Fr", "NB", "EL", "N", "SB", "EV", "WV", "WL", "No", "So", "ot", "un"];
const REGIONES: [&str; 25] = ["sHolland", "nHolland", "wUtrecht", "zeeland", "eUtrecht", "guelders", "veluwe", "wFriesland", "polders", "achterhoek", "overijssel", "drenthe",
    "groningen", "frisia", "nBrabant", "eLimburg", "netherlands", "sBrabant", "eFlanders", "wFlanders", "wLimburg", "nBelgium", "sBelgium", "reg_other", "reg_unknown"];

fn columnas(n: &[&str]) -> Vec<String> { n.iter().map(|x| x.to_string()).collect() }
use praat_melder::files::MelderFolder_getSubfolder as dentro;
fn hay(c: &Ctx, que: &str, a: &str) -> R<()> { if c.p.anfitrion.carpeta_existe(a) { Ok(()) } else { throw(format!("{que} folder “{a}” does not exist.")) } }
fn casilla(t: &Option<Box<Table>>, fila: i64, col: i64) -> String { t.as_ref().map_or(String::new(), |t| Table_getStringValue_a(t, fila, col).to_string()) }
fn fila(t: &mut Table, v: &[&str]) -> R<()> {
    Table_appendRow(t)?;
    let n = t.rows.at.len() as i64;
    for (i, x) in v.iter().enumerate() { Table_setStringValue(t, n, i as i64 + 1, x)? }
    Ok(())
}
fn Corpus_create(c: &Ctx, sonidos: &str, ext: &str, anotaciones: &str, ext2: &str) -> R<Corpus> {
    let anotaciones = if anotaciones.is_empty() { sonidos } else { anotaciones };
    let mut me = Corpus { folderWithSoundFiles: Some(sonidos.into()), folderWithAnnotationFiles: Some(anotaciones.into()), ..Default::default() };
    let l = fileNames_STRVEC(&format!("{sonidos}/*.{ext}"))?;
    let mut t = Table_createWithColumnNames(l.len() as i64, &columnas(&["Sound", "Annotation"]))?;
    for (i, f) in l.iter().enumerate() {
        Table_setStringValue(&mut t, i as i64 + 1, 1, f)?;
        let Some(p) = f.rfind('.') else { return throw("Assertion failed: !! dotLocation") };   // aquí Praat se cierra
        let g = format!("{}{ext2}", &f[..=p]);
        if c.p.anfitrion.archivo_legible(&format!("{anotaciones}/{g}")) { Table_setStringValue(&mut t, i as i64 + 1, 2, &g)? }
    }
    me.recordings = Some(Box::new(t));
    me.speakers = Some(Box::new(Table_createWithColumnNames(0, &columnas(&["ID"]))?));
    Ok(me)
}
fn Corpus_importFromCGN(c: &mut Ctx, carpeta: &str) -> R<CGNCorpus> {
    let mut t = Table_createWithColumnNames(0, &columnas(&["component", "region", "recording"]))?;
    let raiz = c.p.relativePathToFolder(carpeta)?;
    let datos = dentro(&raiz, "data"); let audio = dentro(&datos, "audio"); let wav = dentro(&audio, "wav");
    for x in [&raiz, &datos, &audio, &wav] { hay(c, "CGN", x)? }
    let mut me = CGNCorpus::default();
    me.folderWithSoundFiles = Some(wav.clone());
    let comp = folderNames_STRVEC(&format!("{wav}/comp-*"))?;
    if comp.is_empty() { return throw(format!("The folder “{raiz}” contains no folders whose names start with “comp-”.")) }
    for k in &comp { for r in ["vl", "nl"] {
        let region = dentro(&dentro(&wav, k), r);
        if !c.p.anfitrion.carpeta_existe(&region) { continue }
        for f in &fileNames_STRVEC(&format!("{region}/*.wav"))? {
            // Los archivos que fallan se saltan sin decir nada.
            if let Ok((_, g)) = TextGrid_Sound_readFromCorpusGesprokenNederlands(c, &dentro(&region, f), false) { fila(&mut t, &[k, r, f])?; me.textGrids.at.push(g) }
        }
    } }
    me.recordings = Some(Box::new(t));
    let meta = dentro(&datos, "meta"); hay(c, "CGN", &meta)?;
    let texto = dentro(&meta, "text"); hay(c, "CGN", &texto)?;
    let f = dentro(&texto, "speakers.txt");
    if !c.p.anfitrion.archivo_legible(&f) { return throw(format!("CGN file “{f}” does not exist.")) }
    me.speakers = Some(Box::new(crate::lectores::Table_readFromCharacterSeparatedTextFile(c.p, &f, '\t', false)?));
    Ok(me)
}
fn Table_readSpeakerInfoFromTIMITTextFile(c: &Ctx, f: &str) -> R<Table> {
    (|| {
        let mut me = Table_createWithColumnNames(0, &columnas(&["ID", "Sex", "DR", "Use", "RecDate", "BirthDate", "Ht", "Race", "Edu", "Comments"]))?;
        let n = me.numberOfColumns as usize;
        let l = c.p.readLinesFromFile_STRVEC(f)?;
        if l.len() <= 1 { return throw("Not enough lines.") }
        for (i, l) in l.iter().enumerate() {
            if l.starts_with(';') { continue }
            let mut v = splitByWhitespace_STRVEC(&lowerCase_STR(l));
            if v.len() < n - 1 { return throw(format!("There should be at least {} items in line {}.", n - 1, i + 1)) }
            for x in &mut v[4..6] {
                let q: Vec<char> = x.chars().collect();
                if q.len() != 8 { return throw("Assertion failed: Melder_length (date) == 8") }   // aquí Praat se cierra
                *x = ['1', '9', q[6], q[7], q[0], q[1], q[3], q[4]].iter().collect();
            }
            let q: Vec<i64> = v[6].chars().map(|x| x as i64 - '0' as i64).collect();
            let q = |i: usize| q.get(i).copied().unwrap_or(-('0' as i64));
            let pulgadas = if q(3) != '"' as i64 - '0' as i64 { q(2) * 10 + q(3) } else { q(2) };
            v[6] = praat_melder::ftoa::fixed(fma(q(0) as f64, 30.38, pulgadas as f64 * 2.54) / 100.0, 2);   // 30.38, así en Praat
            let resto = v.split_off(n - 1).join(" ");
            let mut w: Vec<&str> = v.iter().map(|x| x.as_str()).collect();
            if !resto.is_empty() { w.push(&resto) }
            fila(&mut me, &w)?;
        }
        Ok(me)
    })().context(|| format!("Cannot read speaker information from file “{f}”"))
}
fn TIMITCorpus_import(c: &mut Ctx, carpeta: &str) -> R<TIMITCorpus> {
    let mut me = TIMITCorpus::default();
    let raiz = c.p.relativePathToFolder(carpeta)?; hay(c, "TIMIT", &raiz)?;
    me.folderWithSoundFiles = Some(raiz.clone()); me.folderWithAnnotationFiles = Some(raiz.clone());
    for x in ["train", "test", "doc"] { hay(c, "TIMIT", &dentro(&raiz, x))? }
    let mut t = Table_createWithColumnNames(0, &columnas(&["number", "use", "dr", "speaker", "sound"]))?;
    let mut n = 0;
    for uso in ["train", "test"] {
        let u = dentro(&raiz, uso);
        for r in &folderNames_STRVEC(&format!("{u}/dr*"))? { let region = dentro(&u, r); for h in &folderNames_STRVEC(&format!("{region}/*"))? {
            let quien = dentro(&region, h);
            for f in &fileNames_STRVEC(&format!("{quien}/*wav"))? {
                n += 1;
                if let Ok((_, g)) = Sound_readWithAdjacentAnnotationFiles_timit(c, &dentro(&quien, f)) {
                    fila(&mut t, &[&n.to_string(), uso, r, h, &f[..f.rfind('.').unwrap_or(f.len())]])?; me.textGrids.at.push(g);
                }
            }
        } }
    }
    me.recordings = Some(Box::new(t));
    let f = dentro(&dentro(&raiz, "doc"), "spkrinfo.txt");
    if !c.p.anfitrion.archivo_legible(&f) { return throw(format!("TIMIT file “{f}” does not exist.")) }
    me.speakers = Some(Box::new(Table_readSpeakerInfoFromTIMITTextFile(c, &f)?));
    Ok(me)
}
/// dwtools/Corpus_extensions.cpp. No la llama nadie (la orden usa `TIMITCorpus_import`): da un Corpus corriente,
/// con la ruta del sonido desde la carpeta raíz en la quinta columna.
pub fn Corpus_importFromTIMIT(c: &mut Ctx, carpeta: &str) -> R<Corpus> {
    let mut me = Corpus::default();
    let raiz = c.p.relativePathToFolder(carpeta)?; hay(c, "TIMIT", &raiz)?;
    me.folderWithSoundFiles = Some(raiz.clone()); me.folderWithAnnotationFiles = Some(raiz.clone());
    for x in ["train", "test", "doc"] { hay(c, "TIMIT", &dentro(&raiz, x))? }
    let mut t = Table_createWithColumnNames(0, &columnas(&["use", "dr", "speaker", "sound", "file"]))?;
    for uso in ["train", "test"] {
        let u = dentro(&raiz, uso);
        for r in &folderNames_STRVEC(&format!("{u}/dr*"))? { let region = dentro(&u, r); for h in &folderNames_STRVEC(&format!("{region}/*"))? {
            let quien = dentro(&region, h);
            for f in &fileNames_STRVEC(&format!("{quien}/*wav"))? {
                let ruta = dentro(&quien, f);
                if let Ok((_, g)) = Sound_readWithAdjacentAnnotationFiles_timit(c, &ruta) {
                    let desde_raiz: String = ruta.chars().skip(raiz.chars().count() + 1).collect();
                    fila(&mut t, &[uso, r, h, &f[..f.rfind('.').unwrap_or(f.len())], &desde_raiz])?; me.textGrids.at.push(g);
                }
            }
        } }
    }
    me.recordings = Some(Box::new(t));
    let f = dentro(&dentro(&raiz, "doc"), "spkrinfo.txt");
    if !c.p.anfitrion.archivo_legible(&f) { return throw(format!("TIMIT file “{f}” does not exist.")) }
    me.speakers = Some(Box::new(Table_readSpeakerInfoFromTIMITTextFile(c, &f)?));
    Ok(me)
}
fn comprueba(me: &Corpus, n: i64) -> R<()> {
    let k = me.recordings.as_ref().map_or(0, |t| t.rows.at.len() as i64);
    if n < 1 { return throw(format!("The recording number ({n}) should be at least 1.")) }
    if n > k { return throw(format!("The recording number ({n}) should be at most the number of recordings ({k}).")) }
    Ok(())
}
/// El nombre que lleva cada grabación, según la clase.
fn nombre_de(me: &Corpus, timit: bool, n: i64) -> String { if timit { format!("{}_{}", casilla(&me.recordings, n, 4), casilla(&me.recordings, n, 5)) } else { casilla(&me.recordings, n, 3) } }
fn extrae(c: &mut Ctx, sonido: bool) -> R<()> {
    let n = c.a.i("recordingNumber");
    for (o, nombre) in c.todos::<Corpus>() {
        let clase = o.borrow().class_info().name;
        let me = ver::<Corpus>(&o); comprueba(&me, n)?;
        let timit = clase == "TIMITCorpus";
        if clase == "Corpus" && sonido { return throw("This corpus cannot give its sounds.") }   // aquí Praat se cierra
        if !sonido && me.textGrids.at.is_empty() { return throw("This corpus has no TextGrids.") }
        let x = format!("{nombre}_{}", nombre_de(&me, timit, n));
        if !sonido { let g = me.textGrids.at[u(n)].clone(); drop(me); c.nuevo(g, &x)?; continue }
        let k = |i| casilla(&me.recordings, n, i); let d = s(&me.folderWithSoundFiles).to_string();
        let f = if timit { format!("{d}/{}/{}/{}/{}.wav", k(2), k(3), k(4), k(5)) } else { dentro(&dentro(&dentro(&d, &k(1)), &k(2)), &k(3)) };
        drop(me);
        let y = crate::etiquetas::sonido(c, &f)?; c.nuevo(y, &x)?;
    }
    Ok(())
}
fn quita(me: &mut Corpus, n: i64) -> R<()> { me.textGrids.at.remove(u(n)); Table_removeRow(me.recordings.as_mut().unwrap(), n) }
fn CGNCorpus_extractComponents(me: &CGNCorpus, si: &[bool]) -> R<CGNCorpus> {
    let mut thee = copia(me);
    for n in (1..=thee.textGrids.at.len() as i64).rev() {
        let k = casilla(&thee.recordings, n, 1);
        if !k.starts_with("comp-") { return throw(format!("Component {k} does't start with “comp-”.")) }
        let l = k.chars().nth(5).unwrap_or('\0');
        if !('a'..='o').contains(&l) { return throw(format!("The sixth character of component {k} should have been between “a” and “o”.")) }
        if !si[l as usize - 'a' as usize] { quita(&mut thee, n)? }
    }
    Ok(thee)
}
fn CGNCorpus_extractSpeakerEducationRegions(me: &CGNCorpus, si: &[bool]) -> R<CGNCorpus> {
    let mut thee = copia(me);
    for n in (1..=thee.textGrids.at.len() as i64).rev() {
        let mut vale = false;
        let g = &thee.textGrids.at[u(n)];
        let nombres: Vec<String> = g.tiers.as_ref().unwrap().items.iter().map(|x| s(&x.thing().name).to_string()).collect();
        for x in &nombres {
            let Some(quien) = x.strip_prefix("ort/") else { continue };
            let h = Table_searchColumn(thee.speakers.as_ref().unwrap(), 5, quien);
            if h == 0 {
                if !["BACKGROUND", "COMMENT", "UNKNOWN", "N00383"].contains(&quien) { return throw(format!("<<{quien}>> <<{x}>>")) }   // aquí Praat se cierra
                continue;
            }
            let codigo = casilla(&thee.speakers, h, 17);
            let k = match CODIGOS.iter().position(|c| *c == codigo) { Some(k) => k, None if codigo == "regB" => 24, None => return throw(format!("25 <<{codigo}>>")) };   // y aquí
            if si[k] {
                vale = true;
                for y in &mut thee.textGrids.at[u(n)].tiers.as_mut().unwrap().items {
                    let z = s(&y.thing().name).to_string();
                    if z.contains(quien) { y.thing_mut().name = Some(format!("{z}({})", ABREVIADAS[k])) }
                }
                break;
            }
        }
        if !vale { quita(&mut thee, n)? }
    }
    Ok(thee)
}
pub fn apunta(t: &mut crate::Tabla) {
    t.insert("NEW1_Corpus_create", |c| {
        let v = |x: &str| c.a.s(x).to_string();
        let r = Corpus_create(c, &v("folderWithSoundFiles"), &v("soundFileExtension"), &v("folderWithAnnotationFiles"), &v("annotationFileExtension"))?;
        let n = v("name"); c.nuevo(r, &n)
    });
    t.insert("NEW_Corpus_importFromCGN", |c| { let f = c.a.s("folderName").to_string(); let r = Corpus_importFromCGN(c, &f)?; c.nuevo(r, "CGN") });
    t.insert("NEW_Corpus_importFromTIMIT", |c| { let f = c.a.s("folderName").to_string(); let r = TIMITCorpus_import(c, &f)?; c.nuevo(r, "TIMIT") });
    t.insert("NEW_Corpus_extractTextGrid_number", |c| extrae(c, false));
    t.insert("NEW_Corpus_extractSound_number", |c| extrae(c, true));
    t.insert("NEW_CGNCorpus_extractComponents", |c| {
        let l = "abcdefghijklmno"; let si: Vec<bool> = l.chars().map(|x| c.a.b(&format!("comp_{x}"))).collect();
        let n: String = l.chars().zip(&si).filter(|x| *x.1).map(|x| x.0).collect();
        for (o, nombre) in c.todos::<CGNCorpus>() { let r = CGNCorpus_extractComponents(&ver::<CGNCorpus>(&o), &si)?; c.nuevo(r, &format!("{nombre}_{n}"))? }
        Ok(())
    });
    t.insert("NEW_CGNCorpus_extractSpeakerEducationRegions", |c| {
        let si: Vec<bool> = REGIONES.iter().map(|x| c.a.b(x)).collect();
        let n: String = ABREVIADAS.iter().zip(&si).filter(|x| *x.1).map(|x| if *x.0 == "N" { "_Nl".into() } else { format!("_{}", x.0) }).collect();
        for (o, nombre) in c.todos::<CGNCorpus>() { let r = CGNCorpus_extractSpeakerEducationRegions(&ver::<CGNCorpus>(&o), &si)?; c.nuevo(r, &format!("{nombre}{n}"))? }
        Ok(())
    });
}
