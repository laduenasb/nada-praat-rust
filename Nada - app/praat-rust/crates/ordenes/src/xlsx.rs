// SPDX-License-Identifier: GPL-3.0-or-later
//! external/xlsxio/xlsxio_read.c y xlsxio_read_sharedstrings.c (Brecht Sanders, MIT; cambios de David Weenink) con lo justo de zip y XML,
//! y Table_readFromXLSXFile de dwtools/Table_extensions.cpp (David Weenink).
use crate::{comun::*, stat::*};
use praat_melder::{throw, Context, R};
use praat_objetos::clases::Table;

enum Suceso { Abre(String, Vec<(String, String)>), Cierra(String), Texto(String) }
use Suceso::*;
/// Los nombres se comparan sin mayúsculas y sin el espacio de nombres.
fn es(x: &str, n: &str) -> bool { let x = if x.len() > n.len() { x.rsplit(':').next().unwrap() } else { x }; x.eq_ignore_ascii_case(n) }
fn atributo<'a>(a: &'a [(String, String)], n: &str) -> Option<&'a str> { a.iter().find(|x| x.0.eq_ignore_ascii_case(n) || es(&x.0, n)).map(|x| x.1.as_str()) }
fn entidades(t: &str) -> Option<String> {
    let mut r = String::new(); let mut t = t;
    while let Some(p) = t.find('&') {
        r.push_str(&t[..p]); let q = p + t[p..].find(';')?; let e = &t[p + 1..q];
        r.push(match e { "lt" => '<', "gt" => '>', "amp" => '&', "quot" => '"', "apos" => '\'', _ => { let n = e.strip_prefix('#')?; char::from_u32(match n.strip_prefix('x') { Some(h) => u32::from_str_radix(h, 16).ok()?, None => n.parse().ok()? })? } });
        t = &t[q + 1..];
    }
    r.push_str(t); Some(r)
}
/// Lo que expat iría entregando; `false` si el XML está mal formado (vale lo leído hasta ahí).
fn sucesos(d: &[u8]) -> (Vec<Suceso>, bool) {
    let t = String::from_utf8_lossy(d).replace("\r\n", "\n").replace('\r', "\n");
    let mut t = t.trim_start_matches('\u{feff}'); let mut r = vec![]; let mut pila: Vec<String> = vec![];
    let bien = (|| -> Option<()> { while !t.is_empty() {
        if let Some(x) = t.strip_prefix("<![CDATA[") { let p = x.find("]]>")?; r.push(Texto(x[..p].into())); t = &x[p + 3..]; }
        else if t.starts_with("<!--") { t = &t[4 + t[4..].find("-->")? + 3..]; }
        else if t.starts_with("<?") { t = &t[t.find("?>")? + 2..]; }
        else if t.starts_with("<!") { t = &t[t.find('>')? + 1..]; }
        else if let Some(x) = t.strip_prefix("</") { let p = x.find('>')?; let n = x[..p].trim_end(); if pila.pop()? != n { return None } r.push(Cierra(n.into())); t = &x[p + 1..]; }
        else if let Some(x) = t.strip_prefix('<') {
            let p = x.find(|c: char| c.is_whitespace() || c == '>' || c == '/')?; let n = x[..p].to_string(); let mut x = x[p..].trim_start(); let mut a = vec![];
            while !x.starts_with(['>', '/']) {
                let p = x.find('=')?; let k = x[..p].trim().to_string(); x = x[p + 1..].trim_start();
                let q = x.chars().next().filter(|c| *c == '"' || *c == '\'')?; let f = 1 + x[1..].find(q)?;
                a.push((k, entidades(&x[1..f].replace(['\n', '\t'], " "))?)); x = x[f + 1..].trim_start();
            }
            r.push(Abre(n.clone(), a));
            if let Some(y) = x.strip_prefix('/') { x = y; r.push(Cierra(n)) } else { pila.push(n) }
            t = x.strip_prefix('>')?;
        } else { let p = t.find('<').unwrap_or(t.len()); if !pila.is_empty() { r.push(Texto(entidades(&t[..p])?)) } t = &t[p..]; }
    } if pila.is_empty() { Some(()) } else { None } })().is_some();
    (r, bien)
}
/// Los archivos de un zip, por su directorio central.
struct Zip<'a> { d: &'a [u8], a: Vec<(String, usize, usize, u16)> }
impl Zip<'_> {
    fn abre(d: &[u8]) -> Option<Zip<'_>> {
        let n2 = |p: usize| d.get(p..p + 2).map(|x| u16::from_le_bytes(x.try_into().unwrap()));
        let n4 = |p: usize| d.get(p..p + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize);
        let fin = d.windows(4).rposition(|w| w == b"PK\x05\x06")?;
        let mut p = n4(fin + 16)?; let mut a = vec![];
        for _ in 0..n2(fin + 10)? {
            if d.get(p..p + 4)? != b"PK\x01\x02" { break }
            let (l, e, k) = (n2(p + 28)? as usize, n2(p + 30)? as usize, n2(p + 32)? as usize);
            a.push((String::from_utf8_lossy(d.get(p + 46..p + 46 + l)?).into_owned(), n4(p + 42)?, n4(p + 20)?, n2(p + 10)?));
            p += 46 + l + e + k;
        }
        Some(Zip { d, a })
    }
    fn lee(&self, n: &str) -> Option<Vec<u8>> {
        let (_, p, largo, metodo) = self.a.iter().find(|x| x.0 == n)?;
        let n2 = |p: usize| self.d.get(p..p + 2).map(|x| u16::from_le_bytes(x.try_into().unwrap()) as usize);
        let p = p + 30 + n2(p + 26)? + n2(p + 28)?;
        let x = self.d.get(p..p + largo)?;
        if *metodo == 0 { return Some(x.to_vec()) }
        let mut g = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0]; g.extend_from_slice(x); g.extend([0; 8]);   // el mismo deflate, vestido de gzip
        praat_melder::gzip::gunzip(&g).ok()
    }
}
fn cadenas(l: &[Suceso]) -> Vec<Option<String>> {
    let (mut r, mut texto, mut en_si, mut en_t, mut salta) = (vec![], None::<String>, false, false, 0);
    for x in l { match x {
        Abre(n, _) if salta > 0 => if es(n, "rPh") { salta += 1 },
        Cierra(n) if salta > 0 => if es(n, "rPh") { salta -= 1 },
        Abre(n, _) if n.eq_ignore_ascii_case("si") => { en_si = true; texto = None }
        Abre(n, _) if en_si && n.eq_ignore_ascii_case("t") => en_t = true,
        Abre(n, _) if en_si && n.eq_ignore_ascii_case("rPh") => salta = 1,
        Cierra(n) if n.eq_ignore_ascii_case("t") => en_t = false,
        Cierra(n) if n.eq_ignore_ascii_case("si") => { r.push(texto.take()); en_si = false }
        Texto(x) if en_t => texto.get_or_insert_with(String::new).push_str(x),
        _ => {}
    } }
    r
}
#[derive(Clone, Copy, PartialEq)]
enum Busca { Hoja, Datos, Fila, Celda, Valor, FinValor }
/// data_sheet_callback_data con las opciones SKIP_EMPTY_ROWS y NO_CALLBACK: cada `sigue` llega hasta la siguiente pausa.
struct Hoja { l: std::vec::IntoIter<Suceso>, bien: bool, k: Busca, fila: usize, col: usize, llenas: usize, celda: Option<String>, clase: u8, salta: usize, comunes: Vec<Option<String>>, ultima: usize }
fn columna(r: Option<&str>) -> usize {
    let mut n = 0;
    for (i, c) in r.unwrap_or("").chars().enumerate() { if c.is_ascii_alphabetic() { n = n * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize) + 1 } else if c.is_ascii_digit() && i > 0 { return n } else { break } }
    0
}
fn numero_de_fila(r: Option<&str>) -> usize {
    let mut n = 0;
    for (i, c) in r.unwrap_or("").chars().enumerate() { if c.is_ascii_alphabetic() {} else if c.is_ascii_digit() && i > 0 { n = n * 10 + (c as usize - '0' as usize) } else { return 0 } }
    n
}
impl Hoja {
    fn sigue(&mut self) -> bool {
        use Busca::*;
        while let Some(x) = self.l.next() { match x {
            Abre(n, a) => {
                if self.salta > 0 { if es(&n, "rPh") { self.salta += 1 } continue }
                match self.k {
                    Hoja if es(&n, "worksheet") => self.k = Datos,
                    Datos if es(&n, "sheetData") => self.k = Fila,
                    Fila if es(&n, "row") => {
                        let vacia = self.fila != 0 && self.llenas == 0;
                        self.fila += 1; self.col = 0; self.llenas = 0; self.k = Celda;
                        if !vacia { return true }
                    }
                    Celda if es(&n, "c") => {
                        let r = atributo(&a, "r");
                        if self.col == 0 { let f = numero_de_fila(r); if f != 0 { self.fila = f } }
                        let c = columna(r); if c != 0 { self.col = c - 1 }
                        self.clase = if atributo(&a, "t").is_some_and(|t| t.eq_ignore_ascii_case("s")) { 2 } else { 1 };
                        self.celda = None; self.k = Valor;
                    }
                    Valor if es(&n, "v") || es(&n, "t") => self.k = FinValor,
                    Valor if es(&n, "is") => self.clase = 1,
                    Valor if es(&n, "rPh") => self.salta = 1,
                    _ => {}
                }
            }
            Cierra(n) => {
                if self.salta > 0 { if es(&n, "rPh") { self.salta -= 1 } continue }
                if self.k == FinValor { if es(&n, "v") || es(&n, "t") { self.k = Valor } else if es(&n, "is") { self.clase = 0 } else if self.fin_de_fila(&n) { return true } continue }
                if self.k == Valor && es(&n, "c") {
                    if self.clase == 2 { if let Some(j) = self.celda.as_ref().and_then(|x| x.trim_start().parse::<i64>().ok()) { self.celda = self.comunes.get(j as usize).cloned().flatten() } }
                    self.col += 1; self.k = Celda;
                    if self.celda.is_some() || self.llenas != 0 { self.celda.get_or_insert_with(String::new); self.llenas += 1; return true }
                } else if matches!(self.k, Valor | Celda) { if self.fin_de_fila(&n) { return true } }
                else { self.fin_de_datos(&n) }
            }
            Texto(t) => if self.k == FinValor && self.salta == 0 && self.clase != 0 { self.celda.get_or_insert_with(String::new).push_str(&t) },
        } }
        false
    }
    fn fin_de_fila(&mut self, n: &str) -> bool { if es(n, "row") { self.celda = None; self.k = Busca::Fila; self.llenas != 0 } else { self.fin_de_datos(n); false } }
    fn fin_de_datos(&mut self, n: &str) { if es(n, "sheetData") { if self.k != Busca::Hoja { self.k = Busca::Datos } } else if es(n, "worksheet") { self.k = Busca::Hoja } }
    fn otra_fila(&mut self) -> bool { self.ultima = 0; loop { if !self.sigue() { return false } if self.col == 0 { return true } } }
    fn otra_celda(&mut self) -> Option<String> {
        if self.celda.is_none() { self.sigue(); }
        if self.ultima + 1 < self.col { self.ultima += 1; return Some(String::new()) }
        self.ultima = self.col; self.celda.take()
    }
}
/// xlsxioread_sheet_open con la primera hoja.
fn abre_hoja(z: &Zip) -> Hoja {
    const TIPOS: [&str; 4] = ["application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml", "application/vnd.ms-excel.sheet.macroEnabled.main+xml",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.template.main+xml", "application/vnd.ms-excel.template.macroEnabled.main+xml"];
    let lee = |n: &str| z.lee(n).map(|d| sucesos(&d)).unwrap_or((vec![], true));
    let abiertos = |l: Vec<Suceso>| l.into_iter().filter_map(|x| if let Abre(n, a) = x { Some((n, a)) } else { None }).collect::<Vec<_>>();
    let tipos = abiertos(lee("[Content_Types].xml").0);
    let (mut id, mut hoja, mut comunes) = (None::<String>, None, None);
    for t in TIPOS {
        for (_, a) in tipos.iter().filter(|x| es(&x.0, "Override") && atributo(&x.1, "ContentType").is_some_and(|y| y.eq_ignore_ascii_case(t))) {
            let Some(f) = atributo(a, "PartName") else { continue }; let f = f.strip_prefix('/').unwrap_or(f);
            if id.is_none() { id = abiertos(lee(f).0).iter().filter(|x| es(&x.0, "sheet") && atributo(&x.1, "name").is_some()).find_map(|x| x.1.iter().find(|y| y.0.eq_ignore_ascii_case("r:id")).map(|y| y.1.clone()).filter(|y| !y.is_empty())) }
            let Some(id) = &id else { continue };
            let p = f.rfind('/').map_or(0, |p| p + 1);
            for (n, a) in abiertos(lee(&format!("{}_rels/{}.rels", &f[..p], &f[p..])).0) {
                if !es(&n, "Relationship") { continue }
                let Some(g) = atributo(&a, "Target").filter(|g| !g.is_empty()) else { continue };
                let g = if g.len() > 1 && g.starts_with('/') { g[1..].to_string() } else { format!("{}{g}", &f[..p]) };
                match atributo(&a, "Type").unwrap_or("").to_lowercase().strip_prefix("http://schemas.openxmlformats.org/officedocument/2006/relationships/") {
                    Some("worksheet") if atributo(&a, "Id").is_some_and(|x| x.eq_ignore_ascii_case(id)) => hoja = Some(g),
                    Some("sharedstrings") => comunes = Some(g),
                    _ => {}
                }
            }
        }
        if id.is_some() { break }
    }
    let comunes = comunes.map_or(vec![], |g| cadenas(&lee(&g).0));
    let (l, bien) = hoja.map_or((vec![], true), |g| lee(&g));
    Hoja { l: l.into_iter(), bien, k: Busca::Hoja, fila: 0, col: 0, llenas: 0, celda: None, clase: 0, salta: 0, comunes, ultima: 0 }
}
pub fn Table_readFromXLSXFile(f: &str, d: &[u8]) -> R<Table> {
    (|| {
        let mut me = Table::default();
        let Some(z) = Zip::abre(d) else { return throw(format!("Cannot open xlsx file “{f}”")) };
        let mut h = abre_hoja(&z);
        let (mut irow, mut ncol, mut header) = (-1, 0, Vec::<String>::new());
        while h.otra_fila() {
            let mut icol = 1;
            if irow > 0 { Table_appendRow(&mut me)? } else if irow == 0 { ncol = header.len() as i64; if ncol < 1 { return Ok(me) } me = Table_createWithColumnNames(1, &header)?; }
            irow += 1;
            while let Some(v) = h.otra_celda() {
                if irow == 0 { header.push(v.trim_end_matches(|c| praat_numeros::Melder_isHorizontalSpace(c as u32)).to_string()) }
                else {
                    if icol > ncol { return throw(format!("In row {irow} the number of cells is larger than the number of columns ({ncol}).")) }
                    Table_setStringValue(&mut me, irow, icol, &v)?; icol += 1;
                }
            }
        }
        if !h.bien { return throw(format!("Error after row {irow}.\nXML error in \"worksheet\".")) }
        Ok(me)
    })().context(|| "Cannot read a Table from an Excel file.".into())
}
